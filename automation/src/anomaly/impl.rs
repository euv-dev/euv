use super::*;

/// Machine-readable rule codes for `UiAnomalyRule`.
impl UiAnomalyRule {
    /// Complete ordered catalog of all UI anomaly rules.
    pub const ALL: [Self; 16] = [
        Self::EdgeFlushInset,
        Self::ClippedOrOverflowingContent,
        Self::SafeAreaCollision,
        Self::SiblingOverlap,
        Self::ContrastFloor,
        Self::SiblingControlHeightParity,
        Self::ScrollTrapWithoutChaining,
        Self::ReactiveRenderCoherency,
        Self::DisplayListZOrder,
        Self::DualScrollRegion,
        Self::PaintedTextOverlap,
        Self::ViewportHorizontalOverflow,
        Self::RowControlAlignmentDrift,
        Self::TextNativeBoxOverflow,
        Self::IdleLayoutJitter,
        Self::ExcessiveBlankVoid,
    ];
    /// Returns the stable snake_case machine code for this anomaly rule.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rule reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Stable snake_case rule code.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::EdgeFlushInset => RULE_CODE_EDGE_FLUSH_INSET,
            Self::ClippedOrOverflowingContent => RULE_CODE_CLIPPED_OR_OVERFLOWING_CONTENT,
            Self::SafeAreaCollision => RULE_CODE_SAFE_AREA_COLLISION,
            Self::SiblingOverlap => RULE_CODE_SIBLING_OVERLAP,
            Self::ContrastFloor => RULE_CODE_CONTRAST_FLOOR,
            Self::SiblingControlHeightParity => RULE_CODE_SIBLING_CONTROL_HEIGHT_PARITY,
            Self::ScrollTrapWithoutChaining => RULE_CODE_SCROLL_TRAP_WITHOUT_CHAINING,
            Self::ReactiveRenderCoherency => RULE_CODE_REACTIVE_RENDER_COHERENCY,
            Self::DisplayListZOrder => RULE_CODE_DISPLAY_LIST_Z_ORDER,
            Self::DualScrollRegion => RULE_CODE_DUAL_SCROLL_REGION,
            Self::PaintedTextOverlap => RULE_CODE_PAINTED_TEXT_OVERLAP,
            Self::ViewportHorizontalOverflow => RULE_CODE_VIEWPORT_HORIZONTAL_OVERFLOW,
            Self::RowControlAlignmentDrift => RULE_CODE_ROW_CONTROL_ALIGNMENT_DRIFT,
            Self::TextNativeBoxOverflow => RULE_CODE_TEXT_NATIVE_BOX_OVERFLOW,
            Self::IdleLayoutJitter => RULE_CODE_IDLE_LAYOUT_JITTER,
            Self::ExcessiveBlankVoid => RULE_CODE_EXCESSIVE_BLANK_VOID,
        }
    }
}

/// Human-readable formatting for `UiAnomalyRule`.
impl fmt::Display for UiAnomalyRule {
    /// Writes the snake_case rule code to `f`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Rule reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        factor_val.write_str(self.code())
    }
}

/// Label helpers for `UiAnomalySeverity`.
impl UiAnomalySeverity {
    /// Returns the uppercase diagnostic label for this severity level.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Severity reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Uppercase severity label.
    #[must_use]
    pub fn label(&self) -> &'static str {
        match self {
            Self::Warning => SEVERITY_LABEL_WARNING,
            Self::Error => SEVERITY_LABEL_ERROR,
        }
    }
}

/// Human-readable formatting for `UiAnomalySeverity`.
impl fmt::Display for UiAnomalySeverity {
    /// Writes the uppercase severity label to `f`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Severity reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        factor_val.write_str(self.label())
    }
}

/// Optional node-index accessors for `UiAnomalyFinding`.
impl UiAnomalyFinding {
    /// Returns the optional primary offending scene node or draw-command index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Finding reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Primary offending index if present.
    #[must_use]
    pub fn node_index(&self) -> Option<u32> {
        let Self { node_index, .. } = self;
        *node_index
    }

    /// Returns the optional related ancestor, sibling, or occluding draw-command index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Finding reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Related node or command index if present.
    #[must_use]
    pub fn related_node_index(&self) -> Option<u32> {
        let Self {
            related_node_index, ..
        } = self;
        *related_node_index
    }
}

/// Human-readable diagnostic formatting for `UiAnomalyFinding`.
impl fmt::Display for UiAnomalyFinding {
    /// Formats `UiAnomalyFinding` as a single actionable diagnostic line.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Finding reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        let rect_bounds: AiRect = self.get_bounds();
        match (self.node_index(), self.related_node_index()) {
            (Some(nid), Some(rid)) => write!(
                factor_val,
                "[{}] {} (node #{}, related #{}, rect=({:.1},{:.1},{:.1}x{:.1})): {}",
                self.get_severity(),
                self.get_rule(),
                nid,
                rid,
                rect_bounds.get_x(),
                rect_bounds.get_y(),
                rect_bounds.get_width(),
                rect_bounds.get_height(),
                self.get_message()
            ),
            (Some(nid), None) => write!(
                factor_val,
                "[{}] {} (node #{}, rect=({:.1},{:.1},{:.1}x{:.1})): {}",
                self.get_severity(),
                self.get_rule(),
                nid,
                rect_bounds.get_x(),
                rect_bounds.get_y(),
                rect_bounds.get_width(),
                rect_bounds.get_height(),
                self.get_message()
            ),
            (None, _) => write!(
                factor_val,
                "[{}] {} (rect=({:.1},{:.1},{:.1}x{:.1})): {}",
                self.get_severity(),
                self.get_rule(),
                rect_bounds.get_x(),
                rect_bounds.get_y(),
                rect_bounds.get_width(),
                rect_bounds.get_height(),
                self.get_message()
            ),
        }
    }
}

/// Default canonical audit configuration enabling all static and display-list rules.
impl Default for UiAnomalyAuditConfig {
    /// Returns the default `UiAnomalyAuditConfig` with canonical UI quality thresholds.
    ///
    /// # Returns
    ///
    /// - `Self` - Default audit configuration.
    fn default() -> Self {
        Self {
            min_nested_inset: ANOMALY_DEFAULT_MIN_NESTED_INSET,
            edge_protrusion_tolerance: ANOMALY_DEFAULT_EDGE_PROTRUSION_TOLERANCE,
            clip_overflow_tolerance: ANOMALY_DEFAULT_CLIP_OVERFLOW_TOLERANCE,
            safe_area_tolerance: ANOMALY_DEFAULT_SAFE_AREA_TOLERANCE,
            sibling_overlap_tolerance: ANOMALY_DEFAULT_SIBLING_OVERLAP_TOLERANCE,
            painted_text_overlap_tolerance: ANOMALY_DEFAULT_PAINTED_TEXT_OVERLAP_TOLERANCE,
            min_contrast_error: ANOMALY_DEFAULT_MIN_CONTRAST_ERROR,
            min_contrast_normal_text: ANOMALY_DEFAULT_MIN_CONTRAST_NORMAL_TEXT,
            max_control_height_delta: ANOMALY_DEFAULT_MAX_CONTROL_HEIGHT_DELTA,
            max_row_alignment_drift: ANOMALY_DEFAULT_MAX_ROW_ALIGNMENT_DRIFT,
            max_top_blank_void: ANOMALY_DEFAULT_MAX_TOP_BLANK_VOID,
            check_edge_flush_inset: true,
            check_clipped_overflow: true,
            check_safe_area_collision: true,
            check_sibling_overlap: true,
            check_contrast_floor: true,
            check_sibling_control_height_parity: true,
            check_scroll_trap_without_chaining: true,
            check_display_list_z_order: true,
            check_dual_scroll_region: true,
            check_painted_text_overlap: true,
            check_viewport_horizontal_overflow: true,
            check_row_control_alignment_drift: true,
            check_text_native_box_overflow: true,
            check_excessive_blank_void: false,
            fail_on_warnings: false,
        }
    }
}

/// Fluent builder helpers for `UiAnomalyAuditConfig`.
impl UiAnomalyAuditConfig {
    /// Returns a strict audit configuration that also fails assertions on warnings.
    ///
    /// # Returns
    ///
    /// - `Self` - Strict audit configuration.
    #[must_use]
    pub fn strict() -> Self {
        let mut config_spec: Self = Self::default();
        config_spec.set_fail_on_warnings(true);
        config_spec.set_check_excessive_blank_void(true);
        config_spec
    }

    /// Overrides the minimum nested card inset threshold for Rule 1 (`EdgeFlushInset`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `f32` - Minimum inset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_min_nested_inset(mut self, inset: f32) -> Self {
        self.set_min_nested_inset(inset);
        self
    }

    /// Overrides the maximum height delta threshold for Rule 6 (`SiblingControlHeightParity`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `f32` - Maximum allowed height delta in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_max_control_height_delta(mut self, delta: f32) -> Self {
        self.set_max_control_height_delta(delta);
        self
    }

    /// Configures whether warnings fail `UiAnomalyReport::assert_clean_for`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether warnings are fatal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_fail_on_warnings(mut self, fail_on_warnings: bool) -> Self {
        self.set_fail_on_warnings(fail_on_warnings);
        self
    }

    /// Enables or disables automatic Rule 9 (`DisplayListZOrder`) checking during `audit_app`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit display-list text Z-order.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_display_list_z_order(mut self, enabled: bool) -> Self {
        self.set_check_display_list_z_order(enabled);
        self
    }

    /// Enables or disables automatic `PaintedTextOverlap` display-list auditing during `audit_app`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit native-painted `TextRun` overlaps.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_painted_text_overlap(mut self, enabled: bool) -> Self {
        self.set_check_painted_text_overlap(enabled);
        self
    }

    /// Enables or disables `ViewportHorizontalOverflow` auditing during tree walks.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit horizontal viewport overflow.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_viewport_horizontal_overflow(mut self, enabled: bool) -> Self {
        self.set_check_viewport_horizontal_overflow(enabled);
        self
    }

    /// Enables or disables `RowControlAlignmentDrift` auditing during tree walks.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit single-line horizontal row vertical alignment drift.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_row_control_alignment_drift(mut self, enabled: bool) -> Self {
        self.set_check_row_control_alignment_drift(enabled);
        self
    }

    /// Overrides the vertical center drift threshold for `RowControlAlignmentDrift`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `f32` - Maximum vertical center drift in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_max_row_alignment_drift(mut self, drift: f32) -> Self {
        self.set_max_row_alignment_drift(drift);
        self
    }

    /// Enables or disables automatic `TextNativeBoxOverflow` display-list auditing during `audit_app`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit native `TextRun` layout box fit.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_text_native_box_overflow(mut self, enabled: bool) -> Self {
        self.set_check_text_native_box_overflow(enabled);
        self
    }

    /// Enables or disables `ExcessiveBlankVoid` top-gap auditing during tree walks.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `bool` - Whether to audit unexpected top blank voids.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_excessive_blank_void(mut self, enabled: bool) -> Self {
        self.set_check_excessive_blank_void(enabled);
        self
    }

    /// Overrides the maximum allowed top blank void in logical pixels for `ExcessiveBlankVoid`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `f32` - Maximum top blank void in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_max_top_blank_void(mut self, void_px: f32) -> Self {
        self.set_max_top_blank_void(void_px);
        self
    }
}

/// Inspection, assertion, and JSON reporting helpers for `UiAnomalyReport`.
impl UiAnomalyReport {
    /// Builds a `UiAnomalyReport` and computes summary error/warning counts from `findings`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Active rendered frame index.
    /// - `u64` - Active scene revision.
    /// - `Size` - Logical viewport size.
    /// - `usize` - Total scene nodes scanned.
    /// - `Vec<UiAnomalyFinding>` - Collected findings.
    ///
    /// # Returns
    ///
    /// - `Self` - Aggregated report.
    #[must_use]
    pub fn from_findings(
        frame_id: u64,
        scene_revision: u64,
        viewport: Size,
        nodes_scanned: usize,
        findings: Vec<UiAnomalyFinding>,
    ) -> Self {
        let mut error_count: usize = 0;
        let mut warning_count: usize = 0;
        for finding in &findings {
            match finding.get_severity() {
                UiAnomalySeverity::Error => {
                    error_count = error_count.saturating_add(1);
                }
                UiAnomalySeverity::Warning => {
                    warning_count = warning_count.saturating_add(1);
                }
            }
        }
        Self {
            frame_id,
            scene_revision,
            viewport_width: viewport.get_width(),
            viewport_height: viewport.get_height(),
            nodes_scanned,
            error_count,
            warning_count,
            findings,
        }
    }

    /// Returns `true` when zero `UiAnomalySeverity::Error` findings were detected.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Clean status ignoring warnings.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.get_error_count() == 0
    }

    /// Returns `true` when neither errors nor warnings were detected.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Strictly clean status.
    #[must_use]
    pub fn is_strictly_clean(&self) -> bool {
        self.get_findings().is_empty()
    }

    /// Returns `true` when at least one finding matches `rule`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    /// - `UiAnomalyRule` - Rule to query.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `rule` produced a finding.
    #[must_use]
    pub fn has_rule(&self, rule: UiAnomalyRule) -> bool {
        self.get_findings()
            .iter()
            .any(|factor_val: &UiAnomalyFinding| factor_val.get_rule() == rule)
    }

    /// Returns all findings belonging to `rule`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    /// - `UiAnomalyRule` - Rule filter.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - Matching findings.
    #[must_use]
    pub fn findings_for_rule(&self, rule: UiAnomalyRule) -> Vec<UiAnomalyFinding> {
        self.get_findings()
            .iter()
            .filter(|factor_val: &&UiAnomalyFinding| factor_val.get_rule() == rule)
            .cloned()
            .collect()
    }

    /// Asserts that zero `UiAnomalySeverity::Error` findings exist.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - `Ok(())` when clean, or `AssertionFailed` listing all error findings.
    pub fn assert_clean(&self) -> Result<(), AutomationError> {
        if self.is_clean() {
            return Ok(());
        }
        let details: Vec<String> = self
            .get_findings()
            .iter()
            .filter(|factor_val: &&UiAnomalyFinding| {
                factor_val.get_severity() == UiAnomalySeverity::Error
            })
            .map(ToString::to_string)
            .collect();
        Err(AutomationError::AssertionFailed(format!(
            "UI anomaly audit failed with {} error(s) (frame={}, rev={}, viewport={:.0}x{:.0}):\n{}",
            self.get_error_count(),
            self.get_frame_id(),
            self.get_scene_revision(),
            self.get_viewport_width(),
            self.get_viewport_height(),
            details.join("\n")
        )))
    }

    /// Asserts that zero error AND zero warning findings exist.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - `Ok(())` when strictly clean, or `AssertionFailed`.
    pub fn assert_strictly_clean(&self) -> Result<(), AutomationError> {
        if self.is_strictly_clean() {
            return Ok(());
        }
        let details: Vec<String> = self
            .get_findings()
            .iter()
            .map(ToString::to_string)
            .collect();
        Err(AutomationError::AssertionFailed(format!(
            "Strict UI anomaly audit failed with {} error(s) and {} warning(s) (frame={}, rev={}):\n{}",
            self.get_error_count(),
            self.get_warning_count(),
            self.get_frame_id(),
            self.get_scene_revision(),
            details.join("\n")
        )))
    }

    /// Asserts cleanliness according to `config.get_fail_on_warnings()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    /// - `&UiAnomalyAuditConfig` - Audit configuration specifying warning policy.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - `Ok(())` when passing policy, or `AssertionFailed`.
    pub fn assert_clean_for(&self, config: &UiAnomalyAuditConfig) -> Result<(), AutomationError> {
        if config.get_fail_on_warnings() {
            self.assert_strictly_clean()
        } else {
            self.assert_clean()
        }
    }

    /// Serializes this report into pretty-printed JSON for CI logs and AI agents.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `Result<String, AutomationError>` - Pretty-printed JSON payload.
    pub fn to_json(&self) -> Result<String, AutomationError> {
        to_string_pretty(self).map_err(|err: Error| AutomationError::RuntimeError(err.to_string()))
    }

    /// Returns a concise human-readable summary of counts and findings.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted report summary.
    #[must_use]
    pub fn summary(&self) -> String {
        if self.get_findings().is_empty() {
            return format!(
                "UI anomaly audit clean (frame={}, rev={}, nodes={}, viewport={:.0}x{:.0})",
                self.get_frame_id(),
                self.get_scene_revision(),
                self.get_nodes_scanned(),
                self.get_viewport_width(),
                self.get_viewport_height()
            );
        }
        let lines: Vec<String> = self
            .get_findings()
            .iter()
            .map(ToString::to_string)
            .collect();
        format!(
            "UI anomaly audit: {} error(s), {} warning(s) across {} node(s) (frame={}, rev={}):\n{}",
            self.get_error_count(),
            self.get_warning_count(),
            self.get_nodes_scanned(),
            self.get_frame_id(),
            self.get_scene_revision(),
            lines.join("\n")
        )
    }
}

/// Human-readable formatting for `UiAnomalyReport`.
impl fmt::Display for UiAnomalyReport {
    /// Writes `UiAnomalyReport::summary()` into `f`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Report reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        factor_val.write_str(&self.summary())
    }
}

/// Unified UI logic anomaly audit engine across `App`, `SceneTree`, `DisplayList`, and `Framebuffer`.
impl UiAnomalyAuditor {
    /// Audits a live `App` across all enabled scene-tree rules (Rules 1-7) and active `DisplayList` Z-order (Rule 9).
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime after layout/render.
    /// - `&UiAnomalyAuditConfig` - Audit thresholds and enabled rule toggles.
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report containing all detected findings.
    #[must_use]
    pub fn audit_app(app: &App, config: &UiAnomalyAuditConfig) -> UiAnomalyReport {
        let ws: WindowState = app.get_window_state();
        let viewport: Size = Size::new(ws.get_logical_width(), ws.get_logical_height());
        let ws_sa: SafeAreaInsets = ws.get_safe_area();
        let sig_sa: SafeAreaInsets = app.safe_area_signal().get_untracked();
        let safe_area: SafeAreaInsets = SafeAreaInsets::new(
            ws_sa.get_top().max(sig_sa.get_top()),
            ws_sa.get_right().max(sig_sa.get_right()),
            ws_sa.get_bottom().max(sig_sa.get_bottom()),
            ws_sa.get_left().max(sig_sa.get_left()),
        );
        let clear_color: Color = app.get_config().get_clear_color();
        let frame_id: u64 = app.get_renderer().get_frame_index();
        let use_native: bool = app.platform_kind() != PlatformKind::Headless;
        let window_scale: f32 = ws.get_scale_factor();
        let (scene_rev, nodes_scanned, mut findings): (u64, usize, Vec<UiAnomalyFinding>) =
            SystemFontInfo::with_native_text_metrics(use_native, window_scale, || {
                app.get_scene().with_read(
                    |tree: &SceneTree| {
                        let mut scanned: usize = 0;
                        let mut out: Vec<UiAnomalyFinding> = Vec::new();
                        Self::audit_tree_into(
                            tree,
                            viewport,
                            safe_area,
                            clear_color,
                            config,
                            &mut scanned,
                            &mut out,
                        );
                        (tree.get_revision(), scanned, out)
                    },
                    (app.get_last_rendered_revision(), 0, Vec::new()),
                )
            });
        if config.get_check_display_list_z_order()
            || config.get_check_painted_text_overlap()
            || config.get_check_text_native_box_overflow()
        {
            let draw_commands: &DisplayList = app.get_renderer().get_display_list();
            if !draw_commands.is_empty() {
                let dl_scale: f32 = draw_commands.get_scale_factor();
                let region: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
                SystemFontInfo::with_native_text_metrics(use_native, dl_scale, || {
                    if config.get_check_display_list_z_order() {
                        let z_findings: Vec<UiAnomalyFinding> =
                            Self::audit_text_not_occluded_by_later_fills(draw_commands, region);
                        findings.extend(z_findings);
                        let blur_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::audit_backdrop_blur_layering(tree, draw_commands, viewport)
                            },
                            Vec::new(),
                        );
                        findings.extend(blur_findings);
                    }
                    if config.get_check_painted_text_overlap() {
                        let text_findings: Vec<UiAnomalyFinding> =
                            Self::audit_painted_text_overlaps_with_mode(
                                draw_commands,
                                region,
                                dl_scale,
                                config.get_painted_text_overlap_tolerance(),
                                use_native,
                            );
                        findings.extend(text_findings);
                    }
                    if config.get_check_text_native_box_overflow() {
                        let box_fit_findings: Vec<UiAnomalyFinding> =
                            Self::audit_text_native_box_fit_with_mode(
                                draw_commands,
                                region,
                                dl_scale,
                                config.get_painted_text_overlap_tolerance(),
                                use_native,
                            );
                        findings.extend(box_fit_findings);
                    }
                });
            }
        }
        UiAnomalyReport::from_findings(frame_id, scene_rev, viewport, nodes_scanned, findings)
    }

    /// Audits a standalone laid-out `SceneTree` across all enabled scene-tree rules (Rules 1-7).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `Size` - Logical viewport dimensions.
    /// - `SafeAreaInsets` - Active safe-area insets to validate against.
    /// - `Color` - Opaque surface clear color used as base background for WCAG contrast compositing.
    /// - `&UiAnomalyAuditConfig` - Audit thresholds and enabled rule toggles.
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report containing all detected scene-tree findings.
    #[must_use]
    pub fn audit_scene_tree(
        tree: &SceneTree,
        viewport: Size,
        safe_area: SafeAreaInsets,
        clear_color: Color,
        config: &UiAnomalyAuditConfig,
    ) -> UiAnomalyReport {
        let mut nodes_scanned: usize = 0;
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        Self::audit_tree_into(
            tree,
            viewport,
            safe_area,
            clear_color,
            config,
            &mut nodes_scanned,
            &mut findings,
        );
        UiAnomalyReport::from_findings(0, tree.get_revision(), viewport, nodes_scanned, findings)
    }

    /// Active Rule 7 behavioral probe: dispatches wheel events over `inner_scroll_node` at its boundaries and verifies `outer_scroll_node` scrolls.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application under test.
    /// - `NodeId` - Inner `ScrollView` node to probe at top and bottom scroll boundaries.
    /// - `NodeId` - Enclosing outer `ScrollView` expected to receive chained scroll deltas.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<UiAnomalyFinding>, AutomationError>` - Empty vector when scroll chaining succeeds, or `ScrollTrapWithoutChaining` finding(s) when trapped.
    pub fn audit_scroll_chaining(
        app: &mut App,
        inner_scroll_node: NodeId,
        outer_scroll_node: NodeId,
    ) -> Result<Vec<UiAnomalyFinding>, AutomationError> {
        if app.get_renderer().get_frame_index() == 0 {
            let _: FrameStats = app
                .step_frame()
                .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        }
        let initial_state: Option<(Point, f32, Point, f32)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let inner: &SceneNode = tree.get_node(inner_scroll_node)?;
                let outer: &SceneNode = tree.get_node(outer_scroll_node)?;
                let inner_box: LayoutBox = inner.get_layout_box();
                let outer_box: LayoutBox = outer.get_layout_box();
                let inner_max_y: f32 = Self::node_max_scroll_y(inner);
                let outer_max_y: f32 = Self::node_max_scroll_y(outer);
                Some((
                    inner_box.get_scroll_offset(),
                    inner_max_y,
                    outer_box.get_scroll_offset(),
                    outer_max_y,
                ))
            },
            None,
        );
        let Some((orig_inner_off, inner_max_y, orig_outer_off, outer_max_y)) = initial_state else {
            return Err(AutomationError::NodeNotFound(format!(
                "Scroll chaining probe nodes missing (inner=#{}, outer=#{})",
                inner_scroll_node.get_index(),
                outer_scroll_node.get_index()
            )));
        };
        if outer_max_y <= ANOMALY_SCROLL_MOVED_EPS {
            return Ok(Vec::new());
        }
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let wid: WindowId = app.get_window_state().get_id();
        let rect_bounds: Rect = Rect::new(
            0.0,
            0.0,
            app.get_window_state().get_logical_width(),
            app.get_window_state().get_logical_height(),
        );
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(
                    inner_scroll_node,
                    Point::new(orig_inner_off.get_x(), inner_max_y),
                );
                tree.set_scroll_offset(outer_scroll_node, Point::new(orig_outer_off.get_x(), 0.0));
            },
            (),
        );
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        let probe_down_rect: Option<Rect> =
            Self::visible_node_probe_rect(app, inner_scroll_node, outer_scroll_node, rect_bounds);
        if let Some(vis_rect) = probe_down_rect {
            let cx: f32 = vis_rect.get_x() + vis_rect.get_width() * 0.5;
            let cy: f32 = vis_rect.get_y() + vis_rect.get_height() * 0.5;
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
            app.dispatch_window_event(WindowEvent::Scroll(
                wid,
                Point::new(0.0, ANOMALY_SCROLL_PROBE_DELTA),
            ));
            let _: FrameStats = app
                .step_frame()
                .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
            let after_down_y: f32 = Self::read_scroll_y(app, outer_scroll_node);
            if after_down_y <= ANOMALY_SCROLL_MOVED_EPS {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::ScrollTrapWithoutChaining,
                    UiAnomalySeverity::Error,
                    Some(inner_scroll_node.get_index()),
                    Some(outer_scroll_node.get_index()),
                    AiRect::from_rect(vis_rect),
                    format!(
                        "Inner ScrollView #{} trapped downward wheel delta ({:.1}px) at bottom boundary (max_y={:.1}); outer ScrollView #{} stayed at scroll_y={:.1}",
                        inner_scroll_node.get_index(),
                        ANOMALY_SCROLL_PROBE_DELTA,
                        inner_max_y,
                        outer_scroll_node.get_index(),
                        after_down_y
                    ),
                ));
            }
        }
        let up_start_outer_y: f32 = outer_max_y.min(40.0);
        if up_start_outer_y > ANOMALY_SCROLL_MOVED_EPS {
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(
                        inner_scroll_node,
                        Point::new(orig_inner_off.get_x(), 0.0),
                    );
                    tree.set_scroll_offset(
                        outer_scroll_node,
                        Point::new(orig_outer_off.get_x(), up_start_outer_y),
                    );
                },
                (),
            );
            let _: FrameStats = app
                .step_frame()
                .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
            let probe_up_rect: Option<Rect> = Self::visible_node_probe_rect(
                app,
                inner_scroll_node,
                outer_scroll_node,
                rect_bounds,
            );
            if let Some(vis_rect) = probe_up_rect {
                let cx: f32 = vis_rect.get_x() + vis_rect.get_width() * 0.5;
                let cy: f32 = vis_rect.get_y() + vis_rect.get_height() * 0.5;
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    PointerEvent::mouse(cx, cy),
                ));
                app.dispatch_window_event(WindowEvent::Scroll(
                    wid,
                    Point::new(0.0, -ANOMALY_SCROLL_PROBE_DELTA),
                ));
                let _: FrameStats = app
                    .step_frame()
                    .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
                let after_up_y: f32 = Self::read_scroll_y(app, outer_scroll_node);
                if after_up_y >= up_start_outer_y - ANOMALY_SCROLL_MOVED_EPS {
                    findings.push(UiAnomalyFinding::new(
                        UiAnomalyRule::ScrollTrapWithoutChaining,
                        UiAnomalySeverity::Error,
                        Some(inner_scroll_node.get_index()),
                        Some(outer_scroll_node.get_index()),
                        AiRect::from_rect(vis_rect),
                        format!(
                            "Inner ScrollView #{} trapped upward wheel delta (-{:.1}px) at top boundary; outer ScrollView #{} stayed at scroll_y={:.1} (started at {:.1})",
                            inner_scroll_node.get_index(),
                            ANOMALY_SCROLL_PROBE_DELTA,
                            outer_scroll_node.get_index(),
                            after_up_y,
                            up_start_outer_y
                        ),
                    ));
                }
            }
        }
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(inner_scroll_node, orig_inner_off);
                tree.set_scroll_offset(outer_scroll_node, orig_outer_off);
            },
            (),
        );
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        Ok(findings)
    }

    /// Active Rule 8 behavioral probe: clicks `click_pt`, steps 1 frame, and verifies rendered RGBA framebuffer pixels actually change.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application under test (with software/readback framebuffer).
    /// - `Point` - Logical screen coordinates of the interactive control to click.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<UiAnomalyFinding>, AutomationError>` - Empty vector when RGBA pixels repaint, or a `ReactiveRenderCoherency` finding when pixels stay stale.
    pub fn audit_click_repaints(
        app: &mut App,
        click_pt: Point,
    ) -> Result<Vec<UiAnomalyFinding>, AutomationError> {
        let wid: WindowId = app.get_window_state().get_id();
        let point_coords: PointerEvent = PointerEvent::mouse(click_pt.get_x(), click_pt.get_y());
        app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        let (before_hash, before_pixels): (u64, Vec<u8>) = {
            let Some(frame_pixels) = app.get_renderer().framebuffer() else {
                return Err(AutomationError::RuntimeError(
                    ERR_NO_FRAMEBUFFER.to_string(),
                ));
            };
            let px: &[u8] = frame_pixels.get_pixels();
            (Self::fnv1a_bytes(px), px.to_vec())
        };
        let before_rev: u64 = app
            .get_scene()
            .with_read(SceneTree::get_revision, app.get_last_rendered_revision());
        let hit_info: (Option<u32>, AiRect) = app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(hit_id) = LayoutEngine::hit_test_tree(tree, click_pt) {
                    let rect: Rect = tree
                        .node_screen_bounds(hit_id)
                        .unwrap_or_else(|| Rect::new(click_pt.get_x(), click_pt.get_y(), 1.0, 1.0));
                    (Some(hit_id.get_index()), AiRect::from_rect(rect))
                } else {
                    (
                        None,
                        AiRect::new(click_pt.get_x(), click_pt.get_y(), 1.0, 1.0),
                    )
                }
            },
            (
                None,
                AiRect::new(click_pt.get_x(), click_pt.get_y(), 1.0, 1.0),
            ),
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        let (after_hash, changed_pixels): (u64, usize) = {
            let Some(framebuffer_primary) = app.get_renderer().framebuffer() else {
                return Err(AutomationError::RuntimeError(
                    ERR_NO_FRAMEBUFFER.to_string(),
                ));
            };
            let px: &[u8] = framebuffer_primary.get_pixels();
            let diff: usize = Self::count_changed_rgba_pixels(&before_pixels, px);
            (Self::fnv1a_bytes(px), diff)
        };
        let after_rev: u64 = app
            .get_scene()
            .with_read(SceneTree::get_revision, app.get_last_rendered_revision());
        if before_hash != after_hash && changed_pixels > 0 {
            return Ok(Vec::new());
        }
        let (hit_node_idx, hit_bounds): (Option<u32>, AiRect) = hit_info;
        let msg: String = if after_rev != before_rev {
            format!(
                "Click at ({:.1}, {:.1}) mutated scene revision ({} -> {}) but rendered RGBA framebuffer did not repaint (hash=0x{:016x}, changed_pixels={})",
                click_pt.get_x(),
                click_pt.get_y(),
                before_rev,
                after_rev,
                after_hash,
                changed_pixels
            )
        } else {
            format!(
                "Click at ({:.1}, {:.1}) produced no scene revision change (rev={}) and no RGBA framebuffer repaint (hash=0x{:016x})",
                click_pt.get_x(),
                click_pt.get_y(),
                after_rev,
                after_hash
            )
        };
        Ok(vec![UiAnomalyFinding::new(
            UiAnomalyRule::ReactiveRenderCoherency,
            UiAnomalySeverity::Error,
            hit_node_idx,
            None,
            hit_bounds,
            msg,
        )])
    }

    /// Verifies that no two unshielded `DrawCommand::TextRun` painted lines collide visually in the same display-list layer using real native OS font glyph advances.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Rect` - Logical audit region in viewport coordinates.
    /// - `f32` - Physical DPI scale factor used for native glyph rasterization.
    /// - `f32` - Overlap intersection tolerance in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `PaintedTextOverlap` findings within `region`.
    #[must_use]
    pub fn audit_painted_text_overlaps(
        display_list: &DisplayList,
        region: Rect,
        scale: f32,
        tolerance: f32,
    ) -> Vec<UiAnomalyFinding> {
        Self::audit_painted_text_overlaps_with_mode(display_list, region, scale, tolerance, true)
    }

    /// Verifies that no two unshielded `DrawCommand::TextRun` painted lines collide visually in the same display-list layer using the active native or deterministic font metrics.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Rect` - Logical audit region in viewport coordinates.
    /// - `f32` - Physical DPI scale factor used for glyph rasterization.
    /// - `f32` - Overlap intersection tolerance in logical pixels.
    /// - `bool` - `true` to measure with native OS font advances, `false` to match deterministic headless rendering.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `PaintedTextOverlap` findings within `region`.
    #[must_use]
    pub fn audit_painted_text_overlaps_with_mode(
        display_list: &DisplayList,
        region: Rect,
        scale: f32,
        tolerance: f32,
        use_native: bool,
    ) -> Vec<UiAnomalyFinding> {
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let safe_scale: f32 = if scale.is_finite() && scale > 0.25 {
            scale
        } else {
            1.0
        };
        let safe_tol: f32 = if tolerance.is_finite() && tolerance >= 0.0 {
            tolerance
        } else {
            ANOMALY_DEFAULT_PAINTED_TEXT_OVERLAP_TOLERANCE
        };
        let font_provider: NativeSystemFont = if use_native {
            NativeSystemFont::system()
        } else {
            NativeSystemFont::deterministic()
        };
        let mut advance_cache: HashMap<(char, u16, bool, bool, bool), f32> = HashMap::new();
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut lines: Vec<PaintedTextLineRecord> = Vec::new();
        let mut shields: Vec<(usize, usize, Rect)> = Vec::new();
        let portal_split: usize = display_list.get_portal_split_index();
        for (idx, cmd) in display_list.get_commands().iter().enumerate() {
            let layer: usize = if portal_split > 0 && idx >= portal_split {
                1
            } else {
                0
            };
            match cmd {
                DrawCommand::PushClip(clip_rect) => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*clip_rect).unwrap_or_default(),
                        None => *clip_rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PushRoundedClip { rect, .. } => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PopClip => {
                    let _: Option<Rect> = clip_stack.pop();
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.trim().is_empty() || style.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let max_w: Option<f32> = match style.get_overflow() {
                        TextOverflow::Wrap | TextOverflow::Ellipsis => {
                            Some(rect.get_width().max(1.0))
                        }
                        TextOverflow::Clip => None,
                    };
                    let layout: TextLayoutResult =
                        SystemFontInfo::with_native_text_metrics(use_native, safe_scale, || {
                            DeterministicTextMeasurer.measure(text, *style, max_w)
                        });
                    let line_h: f32 = layout.get_line_height_px().max(1.0);
                    let effective_clip: Option<Rect> = if matches!(
                        style.get_overflow(),
                        TextOverflow::Clip | TextOverflow::Ellipsis
                    ) {
                        match clip_stack.last().copied() {
                            Some(top) => Some(top.intersect(*rect).unwrap_or_default()),
                            None => Some(*rect),
                        }
                    } else {
                        clip_stack.last().copied()
                    };
                    for (line_idx, line) in layout.get_lines().iter().enumerate() {
                        let line_text: &str = line.get_text().as_str();
                        if line_text.trim().is_empty() {
                            continue;
                        }
                        let native_w: f32 = Self::measure_line_painted_width(
                            line_text,
                            *style,
                            safe_scale,
                            use_native,
                            &font_provider,
                            &mut advance_cache,
                        );
                        let align_x: f32 = match style.get_align() {
                            TextAlign::Left => 0.0,
                            TextAlign::Center => ((rect.get_width() - native_w) * 0.5).max(0.0),
                            TextAlign::Right => (rect.get_width() - native_w).max(0.0),
                        };
                        let line_rect: Rect = Rect::new(
                            rect.get_x() + align_x,
                            rect.get_y() + (line_idx as f32) * line_h,
                            native_w.max(1.0),
                            line_h,
                        );
                        if let Some(vis) =
                            Self::clip_rect_with_region(line_rect, effective_clip, region)
                            && vis.get_width() > safe_tol
                            && vis.get_height() > safe_tol
                        {
                            lines.push(PaintedTextLineRecord {
                                layer,
                                cmd_index: idx,
                                visible_rect: vis,
                                text_preview: Self::truncate_preview(line_text),
                                native_width: native_w,
                                box_width: rect.get_width(),
                                flagged: false,
                            });
                        }
                    }
                }
                other => {
                    if let Some((fill_rect, _)) = Self::opaque_occluder_bounds(other)
                        && let Some(fill_vis) = Self::clip_rect_with_region(
                            fill_rect,
                            clip_stack.last().copied(),
                            region,
                        )
                    {
                        shields.push((layer, idx, fill_vis));
                    }
                }
            }
        }
        let line_count: usize = lines.len();
        for first_idx in 0..line_count {
            for second_idx in (first_idx + 1)..line_count {
                if lines[first_idx].flagged && lines[second_idx].flagged {
                    continue;
                }
                if lines[first_idx].layer != lines[second_idx].layer
                    || lines[first_idx].cmd_index == lines[second_idx].cmd_index
                {
                    continue;
                }
                let Some(inter) = lines[first_idx]
                    .visible_rect
                    .intersect(lines[second_idx].visible_rect)
                else {
                    continue;
                };
                if inter.get_width() <= safe_tol || inter.get_height() <= safe_tol {
                    continue;
                }
                let cmd_a: usize = lines[first_idx].cmd_index;
                let cmd_b: usize = lines[second_idx].cmd_index;
                let active_layer: usize = lines[first_idx].layer;
                let shielded: bool = shields.iter().any(|&(s_layer, s_idx, s_rect)| {
                    if s_layer != active_layer || s_idx <= cmd_a || s_idx >= cmd_b {
                        return false;
                    }
                    match s_rect.intersect(inter) {
                        Some(cov) => {
                            cov.get_width() >= inter.get_width() * 0.75
                                && cov.get_height() >= inter.get_height() * 0.75
                        }
                        None => false,
                    }
                });
                if shielded {
                    continue;
                }
                lines[first_idx].flagged = true;
                lines[second_idx].flagged = true;
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::PaintedTextOverlap,
                    UiAnomalySeverity::Error,
                    Some(cmd_a as u32),
                    Some(cmd_b as u32),
                    AiRect::from_rect(inter),
                    format!(
                        "Painted TextRun #{} ({:?}, native_w={:.1}px/box_w={:.1}px) overlaps TextRun #{} ({:?}, native_w={:.1}px/box_w={:.1}px) by {:.1}x{:.1}px",
                        cmd_a,
                        lines[first_idx].text_preview,
                        lines[first_idx].native_width,
                        lines[first_idx].box_width,
                        cmd_b,
                        lines[second_idx].text_preview,
                        lines[second_idx].native_width,
                        lines[second_idx].box_width,
                        inter.get_width(),
                        inter.get_height()
                    ),
                ));
            }
        }
        findings
    }

    /// Checks whether any unclipped `DrawCommand::TextRun` line overflows its declared layout box width when measured with real native OS font glyph advances.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Rect` - Logical audit region in viewport coordinates.
    /// - `f32` - Physical DPI scale factor used for native glyph rasterization.
    /// - `f32` - Maximum permitted logical pixel overflow beyond `rect.get_width()`.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `TextNativeBoxOverflow` findings where native painted text exceeds its layout box.
    #[must_use]
    pub fn audit_text_native_box_fit(
        display_list: &DisplayList,
        region: Rect,
        scale: f32,
        max_overflow_px: f32,
    ) -> Vec<UiAnomalyFinding> {
        Self::audit_text_native_box_fit_with_mode(
            display_list,
            region,
            scale,
            max_overflow_px,
            true,
        )
    }

    /// Checks whether any unclipped `DrawCommand::TextRun` line overflows its declared layout box width under native or deterministic text metrics.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Rect` - Logical audit region in viewport coordinates.
    /// - `f32` - Physical DPI scale factor used for text measurement.
    /// - `f32` - Maximum permitted logical pixel overflow beyond `rect.get_width()`.
    /// - `bool` - Whether native OS font glyph advances are active.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `TextNativeBoxOverflow` findings where painted text exceeds its layout box.
    #[must_use]
    pub fn audit_text_native_box_fit_with_mode(
        display_list: &DisplayList,
        region: Rect,
        scale: f32,
        max_overflow_px: f32,
        use_native: bool,
    ) -> Vec<UiAnomalyFinding> {
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let safe_scale: f32 = if scale.is_finite() && scale > 0.25 {
            scale
        } else {
            1.0
        };
        let safe_tol: f32 = if max_overflow_px.is_finite() && max_overflow_px >= 0.0 {
            max_overflow_px
        } else {
            ANOMALY_DEFAULT_PAINTED_TEXT_OVERLAP_TOLERANCE
        };
        let font_provider: NativeSystemFont = NativeSystemFont::system();
        let mut advance_cache: HashMap<(char, u16, bool, bool, bool), f32> = HashMap::new();
        let mut clip_stack: Vec<Rect> = Vec::new();
        for (idx, cmd) in display_list.get_commands().iter().enumerate() {
            match cmd {
                DrawCommand::PushClip(clip_rect) => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*clip_rect).unwrap_or_default(),
                        None => *clip_rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PushRoundedClip { rect, .. } => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PopClip => {
                    let _: Option<Rect> = clip_stack.pop();
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.trim().is_empty()
                        || style.get_color().get_alpha() == 0
                        || matches!(
                            style.get_overflow(),
                            TextOverflow::Clip | TextOverflow::Ellipsis
                        )
                    {
                        continue;
                    }
                    if Self::clip_rect_with_region(*rect, clip_stack.last().copied(), region)
                        .is_none()
                    {
                        continue;
                    }
                    let max_w: Option<f32> = match style.get_overflow() {
                        TextOverflow::Wrap | TextOverflow::Ellipsis => {
                            Some(rect.get_width().max(1.0))
                        }
                        TextOverflow::Clip => None,
                    };
                    let layout: TextLayoutResult =
                        SystemFontInfo::with_native_text_metrics(use_native, safe_scale, || {
                            DeterministicTextMeasurer.measure(text, *style, max_w)
                        });
                    let mut worst_native_w: f32 = 0.0;
                    for line in layout.get_lines().iter() {
                        let line_text: &str = line.get_text().as_str();
                        if line_text.trim().is_empty() {
                            continue;
                        }
                        let native_w: f32 = Self::measure_line_painted_width(
                            line_text,
                            *style,
                            safe_scale,
                            use_native,
                            &font_provider,
                            &mut advance_cache,
                        );
                        worst_native_w = worst_native_w.max(native_w);
                    }
                    if worst_native_w > rect.get_width() + safe_tol {
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::TextNativeBoxOverflow,
                            UiAnomalySeverity::Error,
                            Some(idx as u32),
                            None,
                            AiRect::from_rect(*rect),
                            format!(
                                "TextRun #{} ({:?}) native painted width {:.1}px overflows layout box {:.1}px by +{:.1}px",
                                idx,
                                Self::truncate_preview(text),
                                worst_native_w,
                                rect.get_width(),
                                worst_native_w - rect.get_width()
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        findings
    }

    /// Steps an idle `App` across `frames` consecutive frames and flags any visible node whose layout bounds oscillate or drift.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime.
    /// - `usize` - Number of consecutive idle frames to step (clamped to at least `2`).
    /// - `f32` - Maximum tolerated bounds drift in logical pixels before flagging `IdleLayoutJitter`.
    ///
    /// # Returns
    ///
    /// - `Result<UiAnomalyReport, AutomationError>` - Audit report containing any `IdleLayoutJitter` findings.
    pub fn audit_idle_layout_stability(
        app: &mut App,
        frames: usize,
        max_bounds_drift_px: f32,
    ) -> Result<UiAnomalyReport, AutomationError> {
        let safe_tol: f32 = if max_bounds_drift_px.is_finite() && max_bounds_drift_px >= 0.0 {
            max_bounds_drift_px
        } else {
            ANOMALY_DEFAULT_IDLE_JITTER_TOLERANCE
        };
        let step_count: usize = frames.max(2);
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        let baseline: HashMap<u32, Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut map: HashMap<u32, Rect> = HashMap::new();
                Self::collect_visible_node_bounds(
                    tree,
                    tree.get_root(),
                    Point::new(0.0, 0.0),
                    &mut map,
                );
                map
            },
            HashMap::new(),
        );
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let mut flagged: HashSet<u32> = HashSet::new();
        for frame_step in 1..step_count {
            let _: FrameStats = app
                .step_frame()
                .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
            let current: HashMap<u32, Rect> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut map: HashMap<u32, Rect> = HashMap::new();
                    Self::collect_visible_node_bounds(
                        tree,
                        tree.get_root(),
                        Point::new(0.0, 0.0),
                        &mut map,
                    );
                    map
                },
                HashMap::new(),
            );
            for (node_idx, base_rect) in baseline.iter() {
                if flagged.contains(node_idx) {
                    continue;
                }
                let Some(cur_rect) = current.get(node_idx) else {
                    continue;
                };
                let dx: f32 = (cur_rect.get_x() - base_rect.get_x()).abs();
                let dy: f32 = (cur_rect.get_y() - base_rect.get_y()).abs();
                let dw: f32 = (cur_rect.get_width() - base_rect.get_width()).abs();
                let dh: f32 = (cur_rect.get_height() - base_rect.get_height()).abs();
                let max_drift: f32 = dx.max(dy).max(dw).max(dh);
                if max_drift > safe_tol {
                    let _: bool = flagged.insert(*node_idx);
                    findings.push(UiAnomalyFinding::new(
                        UiAnomalyRule::IdleLayoutJitter,
                        UiAnomalySeverity::Error,
                        Some(*node_idx),
                        None,
                        AiRect::from_rect(*cur_rect),
                        format!(
                            "Node #{} drifted by {:.2}px on idle frame #{} (dx={:.2}, dy={:.2}, dw={:.2}, dh={:.2} > tol {:.2}px)",
                            node_idx, max_drift, frame_step, dx, dy, dw, dh, safe_tol
                        ),
                    ));
                }
            }
        }
        let ws: WindowState = app.get_window_state();
        let viewport: Size = Size::new(ws.get_logical_width(), ws.get_logical_height());
        let frame_id: u64 = app.get_renderer().get_frame_index();
        let scene_rev: u64 = app.get_scene().with_read(
            |tree: &SceneTree| tree.get_revision(),
            app.get_last_rendered_revision(),
        );
        Ok(UiAnomalyReport::from_findings(
            frame_id,
            scene_rev,
            viewport,
            baseline.len(),
            findings,
        ))
    }

    /// Audits a laid-out `SceneTree` for an unexpectedly large empty top blank void above primary body content.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `Size` - Logical viewport size.
    /// - `SafeAreaInsets` - Active safe-area insets.
    /// - `f32` - Maximum allowed empty top gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - `ExcessiveBlankVoid` findings when primary content begins too far below top chrome.
    #[must_use]
    pub fn audit_excessive_blank_void(
        tree: &SceneTree,
        viewport: Size,
        safe_area: SafeAreaInsets,
        max_top_void_px: f32,
    ) -> Vec<UiAnomalyFinding> {
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        if viewport.get_width() <= 0.0 || viewport.get_height() <= 0.0 || max_top_void_px <= 0.0 {
            return findings;
        }
        let mut chrome_bottom: f32 = safe_area.get_top().max(0.0);
        let mut first_body: Option<(u32, Rect)> = None;
        Self::scan_top_void_bounds(
            tree,
            tree.get_root(),
            Point::new(0.0, 0.0),
            false,
            viewport,
            (&mut chrome_bottom, &mut first_body),
        );
        if let Some((node_idx, body_rect)) = first_body {
            let void_h: f32 = body_rect.get_y() - chrome_bottom;
            if void_h > max_top_void_px {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::ExcessiveBlankVoid,
                    UiAnomalySeverity::Error,
                    Some(node_idx),
                    None,
                    AiRect::from_rect(Rect::new(0.0, chrome_bottom, viewport.get_width(), void_h)),
                    format!(
                        "Primary content node #{} starts at y={:.1}px leaving {:.1}px empty top void below y={:.1}px (> max {:.1}px)",
                        node_idx,
                        body_rect.get_y(),
                        void_h,
                        chrome_bottom,
                        max_top_void_px
                    ),
                ));
            }
        }
        findings
    }

    /// Measures a single wrapped line's logical width using active native or deterministic glyph advances matching renderer pen progression.
    ///
    /// # Arguments
    ///
    /// - `&str` - Wrapped single-line text slice.
    /// - `TextStyle` - Active typography style.
    /// - `f32` - Physical DPI scale factor.
    /// - `bool` - Whether native OS font metrics are active (`false` uses deterministic metrics).
    /// - `&NativeSystemFont` - Active font provider.
    /// - `&mut HashMap<(char, u16, bool, bool, bool), f32>` - Reusable per-audit single-scalar advance cache.
    ///
    /// # Returns
    ///
    /// - `f32` - Total logical painted line width in pixels.
    #[must_use]
    fn measure_line_painted_width(
        line_text: &str,
        style: TextStyle,
        scale: f32,
        use_native: bool,
        font_provider: &NativeSystemFont,
        advance_cache: &mut HashMap<(char, u16, bool, bool, bool), f32>,
    ) -> f32 {
        let phys_fs: f32 = style.get_font_size() * scale;
        let size_tenths: u16 = (phys_fs.clamp(6.0, 256.0) * 10.0 + 0.5) as u16;
        let bold: bool = style.get_weight().is_bold();
        let monospace: bool = style.get_family() == FontFamily::Monospace;
        let italic: bool = style.get_italic();
        let letter_sp: f32 = style.get_letter_spacing() * scale;
        let space_step: f32 = SystemFontInfo::with_native_text_metrics(use_native, scale, || {
            SystemFontInfo::measure_effective_glyph_advance_phys(' ', style, scale)
        });
        let tab_step: f32 = SystemFontInfo::with_native_text_metrics(use_native, scale, || {
            SystemFontInfo::measure_effective_glyph_advance_phys('\t', style, scale)
        });
        let mut line_w_phys: f32 = 0.0;
        let mut byte_idx: usize = 0;
        let total_len: usize = line_text.len();
        while byte_idx < total_len {
            let next_idx: usize = GlyphKey::next_grapheme_boundary(line_text, byte_idx);
            let cluster: &str = &line_text[byte_idx..next_idx];
            byte_idx = next_idx;
            if cluster == " " || cluster == "\t" {
                let step: f32 = if cluster == "\t" {
                    tab_step
                } else {
                    space_step
                };
                line_w_phys += step;
                continue;
            }
            let Some(first_ch) = cluster.chars().next() else {
                continue;
            };
            let is_single: bool = cluster.len() == first_ch.len_utf8();
            if is_single && GlyphKey::is_zero_width_or_combining(first_ch) {
                continue;
            }
            let adv_phys: f32 = if is_single {
                let cache_key: (char, u16, bool, bool, bool) =
                    (first_ch, size_tenths, bold, monospace, italic);
                if let Some(&cached_adv) = advance_cache.get(&cache_key) {
                    cached_adv
                } else {
                    let measured: f32 = if use_native {
                        let glyph_key: GlyphKey =
                            GlyphKey::from_text_style(first_ch, phys_fs, style);
                        font_provider
                            .rasterize(glyph_key)
                            .map(|glyph: RasterizedGlyph| glyph.advance_px().max(1.0))
                            .unwrap_or_else(|| {
                                (GlyphKey::measure_char_advance(first_ch, style) * scale).max(1.0)
                            })
                    } else {
                        (GlyphKey::measure_char_advance(first_ch, style) * scale).max(1.0)
                    };
                    let _: Option<f32> = advance_cache.insert(cache_key, measured);
                    measured
                }
            } else if use_native {
                font_provider
                    .rasterize_cluster(cluster, phys_fs, style)
                    .map(|glyph: RasterizedGlyph| glyph.advance_px().max(1.0))
                    .unwrap_or_else(|| {
                        (GlyphKey::measure_grapheme_advance(cluster, style) * scale).max(1.0)
                    })
            } else {
                (GlyphKey::measure_grapheme_advance(cluster, style) * scale).max(1.0)
            };
            line_w_phys += adv_phys + letter_sp;
        }
        line_w_phys / scale
    }

    /// Rule 9 display-list verifier: detects any `DrawCommand::TextRun` inside `region` occluded by a subsequent opaque fill primitive in the same display-list layer.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame or chart display list.
    /// - `Rect` - Region of interest in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `DisplayListZOrder` occlusion findings within `region`.
    #[must_use]
    pub fn audit_text_not_occluded_by_later_fills(
        display_list: &DisplayList,
        region: Rect,
    ) -> Vec<UiAnomalyFinding> {
        let cmds: &[DrawCommand] = display_list.get_commands();
        if cmds.is_empty() || region.get_width() <= 0.0 || region.get_height() <= 0.0 {
            return Vec::new();
        }
        let split: usize = display_list.get_portal_split_index();
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        if split > 0 && split < cmds.len() {
            Self::audit_display_list_slice(cmds, 0, split, region, &mut findings);
            Self::audit_display_list_slice(cmds, split, cmds.len(), region, &mut findings);
        } else {
            Self::audit_display_list_slice(cmds, 0, cmds.len(), region, &mut findings);
        }
        findings
    }

    /// Detects unshielded canvas vector primitives (`Line`, `Circle`, `Triangle`, or partial non-enclosing `FillRoundedRect`) colliding with a `TextRun` inside the same clip scope.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Rect` - Region of interest in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `DisplayListZOrder` canvas graphic-vs-text overlap findings within `region`.
    #[must_use]
    pub fn audit_canvas_graphic_text_overlaps(
        display_list: &DisplayList,
        region: Rect,
    ) -> Vec<UiAnomalyFinding> {
        let cmds: &[DrawCommand] = display_list.get_commands();
        if cmds.is_empty() || region.get_width() <= 0.0 || region.get_height() <= 0.0 {
            return Vec::new();
        }
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let mut clip_stack: Vec<(usize, Rect)> = Vec::new();
        let mut next_scope_id: usize = 1;
        let mut shapes: Vec<CanvasShapeRecord> = Vec::new();
        let mut shields: Vec<(usize, usize, Rect)> = Vec::new();
        let mut active_tri_fan: Option<(usize, Color, usize, Option<usize>)> = None;
        for (idx, cmd) in cmds.iter().enumerate() {
            if !matches!(cmd, DrawCommand::Triangle { .. }) {
                active_tri_fan = None;
            }
            match cmd {
                DrawCommand::PushClip(rect) => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some((_, top)) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push((next_scope_id, next_clip));
                    next_scope_id = next_scope_id.saturating_add(1);
                }
                DrawCommand::PushRoundedClip { rect, .. } => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some((_, top)) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push((next_scope_id, next_clip));
                    next_scope_id = next_scope_id.saturating_add(1);
                }
                DrawCommand::PopClip => {
                    if let Some((popped_scope, _)) = clip_stack.pop() {
                        shapes.retain(|item: &CanvasShapeRecord| item.scope_id != popped_scope);
                        shields.retain(|item: &(usize, usize, Rect)| item.0 != popped_scope);
                    }
                }
                DrawCommand::FillRoundedRect { rect, color, .. } => {
                    let Some((scope_id, active_clip)) = clip_stack.last().copied() else {
                        continue;
                    };
                    let Some(vis) = Self::clip_rect_with_region(*rect, Some(active_clip), region)
                    else {
                        continue;
                    };
                    if color.get_alpha() >= ANOMALY_SHIELD_FILL_ALPHA {
                        shields.push((scope_id, idx, vis));
                    }
                    if color.get_alpha() >= ANOMALY_CANVAS_LINE_MIN_ALPHA {
                        shapes.push(CanvasShapeRecord {
                            scope_id,
                            cmd_index: idx,
                            bounds: vis,
                            label: CMD_LABEL_FILL_ROUNDED_RECT,
                            line_segment: None,
                        });
                    }
                }
                DrawCommand::Circle {
                    center,
                    radius,
                    color,
                } if *radius > 0.0 && color.get_alpha() >= ANOMALY_CANVAS_LINE_MIN_ALPHA => {
                    let Some((scope_id, active_clip)) = clip_stack.last().copied() else {
                        continue;
                    };
                    let raw: Rect = Rect::new(
                        center.get_x() - *radius,
                        center.get_y() - *radius,
                        *radius * 2.0,
                        *radius * 2.0,
                    );
                    if let Some(vis) = Self::clip_rect_with_region(raw, Some(active_clip), region) {
                        shapes.push(CanvasShapeRecord {
                            scope_id,
                            cmd_index: idx,
                            bounds: vis,
                            label: CMD_LABEL_CIRCLE,
                            line_segment: None,
                        });
                    }
                }
                DrawCommand::Triangle { p0, p1, p2, color }
                    if color.get_alpha() >= ANOMALY_CANVAS_LINE_MIN_ALPHA =>
                {
                    let Some((scope_id, active_clip)) = clip_stack.last().copied() else {
                        active_tri_fan = None;
                        continue;
                    };
                    let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x());
                    let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y());
                    let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x());
                    let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y());
                    let raw: Rect = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y);
                    if let Some(vis) = Self::clip_rect_with_region(raw, Some(active_clip), region) {
                        if let Some((fan_scope, fan_color, shape_pos, shield_pos)) = active_tri_fan
                            && fan_scope == scope_id
                            && fan_color == *color
                            && shape_pos < shapes.len()
                        {
                            let cur: Rect = shapes[shape_pos].bounds;
                            let ux0: f32 = cur.get_x().min(vis.get_x());
                            let uy0: f32 = cur.get_y().min(vis.get_y());
                            let ux1: f32 = cur.right().max(vis.right());
                            let uy1: f32 = cur.bottom().max(vis.bottom());
                            let merged: Rect = Rect::new(ux0, uy0, ux1 - ux0, uy1 - uy0);
                            shapes[shape_pos].bounds = merged;
                            if let Some(s_pos) = shield_pos
                                && s_pos < shields.len()
                            {
                                shields[s_pos].2 = merged;
                            }
                        } else {
                            let shape_pos: usize = shapes.len();
                            shapes.push(CanvasShapeRecord {
                                scope_id,
                                cmd_index: idx,
                                bounds: vis,
                                label: CMD_LABEL_TRIANGLE,
                                line_segment: None,
                            });
                            let shield_pos: Option<usize> =
                                if color.get_alpha() >= ANOMALY_SHIELD_FILL_ALPHA {
                                    let s_pos: usize = shields.len();
                                    shields.push((scope_id, idx, vis));
                                    Some(s_pos)
                                } else {
                                    None
                                };
                            active_tri_fan = Some((scope_id, *color, shape_pos, shield_pos));
                        }
                    } else {
                        active_tri_fan = None;
                    }
                }
                DrawCommand::Line {
                    from,
                    to,
                    color,
                    width,
                } if *width > 0.0 && color.get_alpha() >= ANOMALY_CANVAS_LINE_MIN_ALPHA => {
                    let Some((scope_id, active_clip)) = clip_stack.last().copied() else {
                        continue;
                    };
                    let half: f32 = (*width * 0.5).max(0.5);
                    let min_x: f32 = from.get_x().min(to.get_x()) - half;
                    let min_y: f32 = from.get_y().min(to.get_y()) - half;
                    let max_x: f32 = from.get_x().max(to.get_x()) + half;
                    let max_y: f32 = from.get_y().max(to.get_y()) + half;
                    let raw: Rect = Rect::new(min_x, min_y, max_x - min_x, max_y - min_y);
                    if let Some(vis) = Self::clip_rect_with_region(raw, Some(active_clip), region) {
                        shapes.push(CanvasShapeRecord {
                            scope_id,
                            cmd_index: idx,
                            bounds: vis,
                            label: CMD_LABEL_LINE,
                            line_segment: Some((*from, *to, half)),
                        });
                    }
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.trim().is_empty() || style.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let Some((scope_id, active_clip)) = clip_stack.last().copied() else {
                        continue;
                    };
                    let effective_rect: Rect = Self::effective_text_ink_rect(*rect, text, *style);
                    let Some(txt_vis) =
                        Self::clip_rect_with_region(effective_rect, Some(active_clip), region)
                    else {
                        continue;
                    };
                    let txt_area: f32 = (txt_vis.get_width() * txt_vis.get_height()).max(1.0);
                    let mut flagged_here: bool = false;
                    for shape_rec in shapes.iter().copied() {
                        if flagged_here || shape_rec.scope_id != scope_id {
                            continue;
                        }
                        let sh_idx: usize = shape_rec.cmd_index;
                        let sh_rect: Rect = shape_rec.bounds;
                        let sh_label: &'static str = shape_rec.label;
                        let line_seg: Option<(Point, Point, f32)> = shape_rec.line_segment;
                        let Some(inter) = txt_vis.intersect(sh_rect) else {
                            continue;
                        };
                        let hits_interior: bool = if let Some((seg_from, seg_to, half_w)) = line_seg
                        {
                            Self::segment_overlaps_rect(seg_from, seg_to, half_w, txt_vis)
                        } else {
                            inter.get_width() > ANOMALY_Z_ORDER_OVERLAP_TOL
                                && inter.get_height() > ANOMALY_Z_ORDER_OVERLAP_TOL
                        };
                        if !hits_interior {
                            continue;
                        }
                        let inter_area: f32 = inter.get_width() * inter.get_height();
                        if line_seg.is_none() && (inter_area / txt_area) >= 0.85 {
                            continue;
                        }
                        let shielded: bool = shields.iter().any(|&(sd_scope, sd_idx, sd_rect)| {
                            sd_scope == scope_id
                                && sd_idx > sh_idx
                                && sd_rect.intersect(txt_vis).is_some_and(|cov: Rect| {
                                    (cov.get_width() * cov.get_height()) / txt_area >= 0.85
                                })
                        });
                        if shielded {
                            continue;
                        }
                        flagged_here = true;
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::DisplayListZOrder,
                            UiAnomalySeverity::Error,
                            Some(idx as u32),
                            Some(sh_idx as u32),
                            AiRect::from_rect(txt_vis),
                            format!(
                                "Canvas TextRun #{} ({:?}) collides with unshielded {} #{} in same clip scope (overlap {:.1}x{:.1}px)",
                                idx,
                                Self::truncate_preview(text),
                                sh_label,
                                sh_idx,
                                inter.get_width(),
                                inter.get_height()
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        findings
    }

    /// Verifies that no base-layer `DrawCommand::BackdropBlur` executes after or leaks over a higher-Z navigation chrome surface (`z_index >= 50`).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `DisplayListZOrder` blur-vs-chrome layering violations.
    #[must_use]
    pub fn audit_backdrop_blur_layering(
        tree: &SceneTree,
        display_list: &DisplayList,
        viewport: Size,
    ) -> Vec<UiAnomalyFinding> {
        let cmds: &[DrawCommand] = display_list.get_commands();
        if cmds.is_empty() {
            return Vec::new();
        }
        let region: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let mut chrome_rects: Vec<(u32, Rect)> = Vec::new();
        for (node_idx, node) in tree.get_nodes().iter().enumerate() {
            let layout: &LayoutStyle = node.layout_ref();
            if layout.get_display() == Display::None
                || layout.get_z_index() < ANOMALY_CHROME_MIN_Z_INDEX
            {
                continue;
            }
            if node.style_ref().get_paint().get_opacity() <= 0.001 {
                continue;
            }
            let raw_b: Rect = node.get_layout_box().get_bounds();
            if raw_b.get_width() < 24.0 || raw_b.get_height() < 24.0 {
                continue;
            }
            let full_vp_cover: bool = raw_b.get_width() >= viewport.get_width() - 2.0
                && raw_b.get_height() >= viewport.get_height() - 2.0;
            if full_vp_cover {
                continue;
            }
            let Some(vis) = raw_b.intersect(region) else {
                continue;
            };
            chrome_rects.push((node_idx as u32, vis));
        }
        if chrome_rects.is_empty() {
            return Vec::new();
        }
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut seen_chrome_draws: Vec<(usize, u32, Rect)> = Vec::new();
        let split: usize = display_list.get_portal_split_index();
        let base_end: usize = if split > 0 && split <= cmds.len() {
            split
        } else {
            cmds.len()
        };
        for (idx, cmd) in cmds.iter().enumerate().take(base_end) {
            match cmd {
                DrawCommand::PushClip(rect) => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PushRoundedClip { rect, .. } => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PopClip => {
                    let _: Option<Rect> = clip_stack.pop();
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.trim().is_empty() || style.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let Some(vis) =
                        Self::clip_rect_with_region(*rect, clip_stack.last().copied(), region)
                    else {
                        continue;
                    };
                    for &(chrome_nid, chrome_rect) in chrome_rects.iter() {
                        if let Some(inter) = vis.intersect(chrome_rect)
                            && inter.get_width() > ANOMALY_Z_ORDER_OVERLAP_TOL
                            && inter.get_height() > ANOMALY_Z_ORDER_OVERLAP_TOL
                        {
                            seen_chrome_draws.push((idx, chrome_nid, inter));
                            break;
                        }
                    }
                }
                DrawCommand::BackdropBlur {
                    rect, blur_radius, ..
                } if *blur_radius > 0.0 => {
                    let Some(blur_vis) =
                        Self::clip_rect_with_region(*rect, clip_stack.last().copied(), region)
                    else {
                        continue;
                    };
                    for &(chrome_cmd_idx, chrome_nid, chrome_vis) in seen_chrome_draws.iter() {
                        if let Some(inter) = blur_vis.intersect(chrome_vis)
                            && inter.get_width() > ANOMALY_Z_ORDER_OVERLAP_TOL
                            && inter.get_height() > ANOMALY_Z_ORDER_OVERLAP_TOL
                        {
                            findings.push(UiAnomalyFinding::new(
                                UiAnomalyRule::DisplayListZOrder,
                                UiAnomalySeverity::Error,
                                Some(idx as u32),
                                Some(chrome_nid),
                                AiRect::from_rect(inter),
                                format!(
                                    "BackdropBlur #{} executes after higher-Z chrome node #{} (text cmd #{}) with overlap {:.1}x{:.1}px",
                                    idx,
                                    chrome_nid,
                                    chrome_cmd_idx,
                                    inter.get_width(),
                                    inter.get_height()
                                ),
                            ));
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        findings
    }

    /// Computes the alpha-composited effective background color behind `node_id` by walking up its ancestor chain to `clear_color`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target node handle.
    /// - `Color` - Surface clear color at the base of the composition stack.
    ///
    /// # Returns
    ///
    /// - `Color` - Effective composited opaque background color behind `node_id`.
    #[must_use]
    pub fn effective_background_color(
        tree: &SceneTree,
        node_id: NodeId,
        clear_color: Color,
    ) -> Color {
        let mut chain: Vec<NodeId> = Vec::new();
        let mut cur: Option<NodeId> = Some(node_id);
        while let Some(id) = cur {
            chain.push(id);
            cur = tree
                .get_node(id)
                .and_then(|node: &SceneNode| node.parent_id());
        }
        let mut eff_bg: Color = if clear_color.get_alpha() == 0 {
            COLOR_WHITE
        } else {
            clear_color.with_alpha(255)
        };
        let mut eff_opacity: f32 = 1.0;
        for &id in chain.iter().rev() {
            let Some(node) = tree.get_node(id) else {
                continue;
            };
            let paint: &PaintStyle = node.style_ref().paint_ref();
            eff_opacity *= paint.get_opacity().clamp(0.0, 1.0);
            eff_bg = Self::composite_node_background(paint, eff_opacity, eff_bg);
        }
        eff_bg
    }

    /// Computes the exact WCAG 2.1 contrast ratio (`1.0..=21.0`) between `fg` and `bg` (compositing semi-transparent `fg` over `bg`).
    ///
    /// # Arguments
    ///
    /// - `Color` - Foreground text color.
    /// - `Color` - Effective opaque background color.
    ///
    /// # Returns
    ///
    /// - `f32` - WCAG 2.1 contrast ratio in `[1.0, 21.0]`.
    #[must_use]
    pub fn wcag_contrast_ratio(fg: Color, bg: Color) -> f32 {
        let opaque_bg: Color = if bg.get_alpha() == 255 {
            bg
        } else {
            bg.blend_over(COLOR_WHITE)
        };
        fg.blend_over(opaque_bg).wcag_contrast_ratio(opaque_bg)
    }

    /// Runs the full recursive scene-tree audit (Rules 1-7) into `findings`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out scene tree.
    /// - `Size` - Logical viewport size.
    /// - `SafeAreaInsets` - Active safe-area insets.
    /// - `Color` - Surface clear color.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut usize` - Running live node scan counter.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn audit_tree_into(
        tree: &SceneTree,
        viewport: Size,
        safe_area: SafeAreaInsets,
        clear_color: Color,
        config: &UiAnomalyAuditConfig,
        nodes_scanned: &mut usize,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let base_bg: Color = if clear_color.get_alpha() == 0 {
            COLOR_WHITE
        } else {
            clear_color.with_alpha(255)
        };
        let init_state: AuditWalkState = AuditWalkState {
            scroll_offset: Point::new(0.0, 0.0),
            ancestor_max_scroll_x: 0.0,
            ancestor_max_scroll_y: 0.0,
            ancestor_displayed: true,
            ancestor_opacity: 1.0,
            ancestor_disabled: false,
            in_overlay_layer: false,
            effective_bg: base_bg,
            parent_card: None,
            non_scroll_clip: None,
            visible_clip: None,
            ancestor_scroll: None,
        };
        Self::walk_node(
            tree,
            tree.get_root(),
            viewport,
            safe_area,
            config,
            init_state,
            (nodes_scanned, findings),
        );
        if config.get_check_excessive_blank_void() {
            let void_findings: Vec<UiAnomalyFinding> = Self::audit_excessive_blank_void(
                tree,
                viewport,
                safe_area,
                config.get_max_top_blank_void(),
            );
            findings.extend(void_findings);
        }
    }

    /// Recursively traverses `node_id` and evaluates Rules 1 through 7.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current scene node handle.
    /// - `Size` - Logical viewport size.
    /// - `SafeAreaInsets` - Active safe-area insets.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `AuditWalkState` - Inherited ancestor traversal context.
    /// - `(&mut usize, &mut Vec<UiAnomalyFinding>)` - Mutable scan counter and output findings vector.
    fn walk_node(
        tree: &SceneTree,
        node_id: NodeId,
        viewport: Size,
        safe_area: SafeAreaInsets,
        config: &UiAnomalyAuditConfig,
        state: AuditWalkState,
        out: (&mut usize, &mut Vec<UiAnomalyFinding>),
    ) {
        let (nodes_scanned, findings): (&mut usize, &mut Vec<UiAnomalyFinding>) = out;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        *nodes_scanned = nodes_scanned.saturating_add(1);
        let style: &Style = node.style_ref();
        let layout: LayoutStyle = style.get_layout();
        let paint: PaintStyle = style.get_paint();
        let displayed: bool = state.ancestor_displayed
            && layout.get_display() != Display::None
            && paint.get_opacity() > 0.0;
        if !displayed {
            return;
        }
        let is_top_layer: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let a11y_opt: Option<&A11yProps> = node.a11y_props_ref();
        let is_dialog_role: bool = a11y_opt
            .map(|alpha_val: &A11yProps| {
                matches!(alpha_val.get_role(), A11yRole::Dialog | A11yRole::Alert)
            })
            .unwrap_or(false);
        let overlay_flags: [bool; 3] = [state.in_overlay_layer, is_top_layer, is_dialog_role];
        let node_in_overlay: bool = overlay_flags.into_iter().any(|flag: bool| flag);
        let eff_scroll: Point = if is_top_layer {
            Point::new(0.0, 0.0)
        } else {
            state.scroll_offset
        };
        let eff_ancestor_max_scroll_x: f32 = if is_top_layer {
            0.0
        } else {
            state.ancestor_max_scroll_x
        };
        let eff_ancestor_max_scroll_y: f32 = if is_top_layer {
            0.0
        } else {
            state.ancestor_max_scroll_y
        };
        let eff_non_scroll_clip: Option<AncestorClipContext> = if is_top_layer {
            None
        } else {
            state.non_scroll_clip
        };
        let eff_visible_clip: Option<Rect> = if is_top_layer {
            None
        } else {
            state.visible_clip
        };
        let eff_parent_card: Option<ParentCardContext> = if is_top_layer {
            None
        } else {
            state.parent_card
        };
        let eff_ancestor_scroll: Option<AncestorScrollContext> = if is_top_layer {
            None
        } else {
            state.ancestor_scroll
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let screen: Rect = Rect::new(
            raw_b.get_x() - eff_scroll.get_x(),
            raw_b.get_y() - eff_scroll.get_y(),
            raw_b.get_width(),
            raw_b.get_height(),
        );
        let visible: bool = screen.get_width() > 0.0 && screen.get_height() > 0.0;
        let node_opacity: f32 = state.ancestor_opacity * paint.get_opacity().clamp(0.0, 1.0);
        let node_eff_bg: Color =
            Self::composite_node_background(&paint, node_opacity, state.effective_bg);
        let node_disabled: bool = state.ancestor_disabled
            || a11y_opt.map(A11yProps::get_disabled).unwrap_or(false)
            || match node.get_kind() {
                NodeKind::Input(input_state) => input_state.get_disabled(),
                _ => false,
            };
        let is_scroll_view: bool = matches!(node.get_kind(), NodeKind::ScrollView)
            || layout.get_overflow() == Overflow::Scroll;
        if visible {
            if config.get_check_edge_flush_inset()
                && layout.get_position() == Position::Relative
                && let Some(parent_card) = eff_parent_card
            {
                Self::check_edge_flush_inset(node_id, node, screen, parent_card, config, findings);
            }
            if config.get_check_clipped_overflow()
                && let Some(clip_ctx) = eff_non_scroll_clip
            {
                Self::check_clipped_overflow(node_id, node, screen, clip_ctx, config, findings);
            }
            if config.get_check_viewport_horizontal_overflow()
                && !node_in_overlay
                && eff_ancestor_max_scroll_x <= ANOMALY_SCROLL_MOVED_EPS
                && viewport.get_width() > 0.0
            {
                Self::check_viewport_horizontal_overflow(
                    node_id,
                    node,
                    screen,
                    layout.get_position(),
                    viewport,
                    config,
                    findings,
                );
            }
            if config.get_check_safe_area_collision() {
                Self::check_safe_area_top(
                    node_id,
                    node,
                    screen,
                    eff_visible_clip,
                    safe_area,
                    config,
                    findings,
                );
                if is_scroll_view && safe_area.get_bottom() > 0.0 {
                    Self::check_safe_area_scroll_bottom(
                        tree,
                        node_id,
                        node,
                        (screen, eff_scroll, eff_ancestor_max_scroll_y),
                        (viewport.get_height(), safe_area.get_bottom()),
                        config,
                        findings,
                    );
                }
            }
            if config.get_check_contrast_floor() && !node_disabled {
                Self::check_contrast_floor(
                    node_id,
                    node,
                    screen,
                    node_opacity,
                    node_eff_bg,
                    config,
                    findings,
                );
            }
            if config.get_check_scroll_trap_without_chaining()
                && is_scroll_view
                && !node_in_overlay
                && paint.get_stop_scroll_propagation()
            {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::ScrollTrapWithoutChaining,
                    UiAnomalySeverity::Error,
                    Some(node_id.get_index()),
                    None,
                    AiRect::from_rect(screen),
                    format!(
                        "Non-overlay ScrollView #{} sets stop_scroll_propagation=true, trapping outer page scroll when non-scrollable or at boundaries",
                        node_id.get_index()
                    ),
                ));
            }
            if config.get_check_dual_scroll_region() && is_scroll_view {
                let cur_max_x: f32 = Self::node_max_scroll_x(node);
                let cur_max_y: f32 = Self::node_max_scroll_y(node);
                if let Some(anc) = eff_ancestor_scroll {
                    let dup_x: bool = anc.get_max_scroll_x() > ANOMALY_SCROLL_MOVED_EPS
                        && cur_max_x > ANOMALY_SCROLL_MOVED_EPS;
                    let dup_y: bool = anc.get_bounded_widget_scroll()
                        && anc.get_max_scroll_y() > ANOMALY_SCROLL_MOVED_EPS
                        && cur_max_y > ANOMALY_SCROLL_MOVED_EPS;
                    if dup_x || dup_y {
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::DualScrollRegion,
                            UiAnomalySeverity::Error,
                            Some(node_id.get_index()),
                            Some(anc.get_node_index()),
                            AiRect::from_rect(screen),
                            format!(
                                "Nested ScrollView #{} duplicates active scroll axis inside enclosing ScrollView #{}",
                                node_id.get_index(),
                                anc.get_node_index()
                            ),
                        ));
                    }
                }
            }
        }
        let child_count: usize = tree.child_count(node_id);
        if child_count == 0 {
            return;
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        if child_count >= 2 && visible {
            if config.get_check_sibling_overlap() {
                Self::check_sibling_overlaps(tree, node_id, child_scroll, config, findings);
            }
            if (config.get_check_sibling_control_height_parity()
                || config.get_check_row_control_alignment_drift())
                && layout.get_display() == Display::Flex
                && matches!(
                    layout.get_flex_direction(),
                    FlexDirection::Row | FlexDirection::RowReverse
                )
            {
                let controls: Vec<SiblingAuditEntry> =
                    Self::collect_row_toolbar_controls(tree, node_id, child_scroll);
                if config.get_check_sibling_control_height_parity() {
                    Self::check_sibling_control_height_parity(&controls, config, findings);
                }
                if config.get_check_row_control_alignment_drift()
                    && layout.get_flex_wrap() == FlexWrap::NoWrap
                {
                    Self::check_row_control_alignment_drift(&controls, config, findings);
                }
            }
            if config.get_check_dual_scroll_region()
                && !is_scroll_view
                && screen.get_height() <= 560.0
            {
                Self::check_sibling_dual_scroll_regions(tree, node_id, child_scroll, findings);
            }
        }
        let child_parent_card: Option<ParentCardContext> = if is_scroll_view {
            None
        } else if visible && Self::is_bordered_rounded_card(node, &paint, screen) {
            let border_width: f32 = paint.get_border().get_width();
            let inner_w: f32 = (screen.get_width() - border_width * 2.0).max(0.0);
            let inner_h: f32 = (screen.get_height() - border_width * 2.0).max(0.0);
            Some(ParentCardContext {
                node_index: node_id.get_index(),
                inner_rect: Rect::new(
                    screen.get_x() + border_width,
                    screen.get_y() + border_width,
                    inner_w,
                    inner_h,
                ),
            })
        } else {
            eff_parent_card
        };
        let child_non_scroll_clip: Option<AncestorClipContext> = if is_scroll_view {
            None
        } else if visible && layout.get_overflow() == Overflow::Hidden {
            let merged: Rect = match eff_non_scroll_clip {
                Some(prev) => prev.clip_rect.intersect(screen).unwrap_or(screen),
                None => screen,
            };
            Some(AncestorClipContext {
                node_index: node_id.get_index(),
                clip_rect: merged,
            })
        } else {
            eff_non_scroll_clip
        };
        let child_visible_clip: Option<Rect> =
            if visible && (is_scroll_view || layout.get_overflow() == Overflow::Hidden) {
                match eff_visible_clip {
                    Some(prev) => prev.intersect(screen).or(Some(Rect::default())),
                    None => Some(screen),
                }
            } else {
                eff_visible_clip
            };
        let child_max_scroll_x: f32 = if is_scroll_view {
            eff_ancestor_max_scroll_x + Self::node_max_scroll_x(node)
        } else {
            eff_ancestor_max_scroll_x
        };
        let child_max_scroll_y: f32 = if is_scroll_view {
            eff_ancestor_max_scroll_y + Self::node_max_scroll_y(node)
        } else {
            eff_ancestor_max_scroll_y
        };
        let child_ancestor_scroll: Option<AncestorScrollContext> = if is_scroll_view && visible {
            Some(AncestorScrollContext::new(
                node_id.get_index(),
                Self::node_max_scroll_x(node),
                Self::node_max_scroll_y(node),
                screen.get_height() < viewport.get_height() * 0.65,
            ))
        } else {
            eff_ancestor_scroll
        };
        let mut positioned_backdrops: Vec<(NodeId, i32, Rect, Color)> = Vec::new();
        for cid in tree.children_iter(node_id) {
            let Some(cn) = tree.get_node(cid) else {
                continue;
            };
            let c_lay: LayoutStyle = cn.style_ref().get_layout();
            let c_paint: PaintStyle = cn.style_ref().get_paint();
            if c_lay.get_display() == Display::None
                || c_lay.get_position() != Position::Absolute
                || c_paint.get_opacity() <= 0.0
            {
                continue;
            }
            Self::collect_positioned_backdrops(
                tree,
                (cid, cid, c_lay.get_z_index()),
                (child_scroll, node_opacity, node_eff_bg),
                &mut positioned_backdrops,
            );
        }
        let next_state: AuditWalkState = AuditWalkState {
            scroll_offset: child_scroll,
            ancestor_max_scroll_x: child_max_scroll_x,
            ancestor_max_scroll_y: child_max_scroll_y,
            ancestor_displayed: true,
            ancestor_opacity: node_opacity,
            ancestor_disabled: node_disabled,
            in_overlay_layer: node_in_overlay,
            effective_bg: node_eff_bg,
            parent_card: child_parent_card,
            non_scroll_clip: child_non_scroll_clip,
            visible_clip: child_visible_clip,
            ancestor_scroll: child_ancestor_scroll,
        };
        for child_id in tree.children_iter(node_id) {
            let mut child_state: AuditWalkState = next_state;
            if !positioned_backdrops.is_empty()
                && let Some(cn) = tree.get_node(child_id)
            {
                let c_lay: LayoutStyle = cn.style_ref().get_layout();
                let c_z: i32 = c_lay.get_z_index();
                let rect_bounds: Rect = cn.get_layout_box().get_bounds();
                let cx: f32 =
                    rect_bounds.get_x() - child_scroll.get_x() + rect_bounds.get_width() * 0.5;
                let cy: f32 =
                    rect_bounds.get_y() - child_scroll.get_y() + rect_bounds.get_height() * 0.5;
                for &(bd_id, bd_z, bd_rect, bd_bg) in positioned_backdrops.iter() {
                    if bd_id != child_id
                        && bd_z < c_z
                        && cx >= bd_rect.get_x()
                        && cx <= bd_rect.right()
                        && cy >= bd_rect.get_y()
                        && cy <= bd_rect.bottom()
                    {
                        child_state.effective_bg = bd_bg;
                    }
                }
            }
            Self::walk_node(
                tree,
                child_id,
                viewport,
                safe_area,
                config,
                child_state,
                (nodes_scanned, findings),
            );
        }
    }

    /// Recursively collects painted background rectangles inside a `Position::Absolute` sibling subtree (such as sliding active-pill indicators) so higher-`z_index` siblings composite contrast against the actual visible pill behind them.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `(NodeId, NodeId, i32)` - `(owner_sibling_id, current_node_id, owner_z_index)`.
    /// - `(Point, f32, Color)` - `(scroll_offset, parent_opacity, parent_bg)`.
    /// - `&mut Vec<(NodeId, i32, Rect, Color)>` - Collected positioned backdrop rectangles.
    fn collect_positioned_backdrops(
        tree: &SceneTree,
        ids: (NodeId, NodeId, i32),
        ctx: (Point, f32, Color),
        out: &mut Vec<(NodeId, i32, Rect, Color)>,
    ) {
        let (owner_id, cur_id, owner_z): (NodeId, NodeId, i32) = ids;
        let (scroll, parent_opacity, parent_bg): (Point, f32, Color) = ctx;
        let Some(node) = tree.get_node(cur_id) else {
            return;
        };
        let lay: LayoutStyle = node.style_ref().get_layout();
        let paint: PaintStyle = node.style_ref().get_paint();
        if lay.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return;
        }
        let eff_opacity: f32 = parent_opacity * paint.get_opacity().clamp(0.0, 1.0);
        let eff_bg: Color = Self::composite_node_background(&paint, eff_opacity, parent_bg);
        let transform_val: Transform2D = paint.get_transform();
        let child_scroll: Point = Point::new(
            scroll.get_x() - transform_val.get_translate_x(),
            scroll.get_y() - transform_val.get_translate_y(),
        );
        if let Some(bg) = paint.background_color()
            && bg.get_alpha() > 0
        {
            let rect_bounds: Rect = node.get_layout_box().get_bounds();
            let screen: Rect = Rect::new(
                rect_bounds.get_x() - child_scroll.get_x(),
                rect_bounds.get_y() - child_scroll.get_y(),
                rect_bounds.get_width(),
                rect_bounds.get_height(),
            );
            if screen.get_width() > 0.0 && screen.get_height() > 0.0 {
                out.push((owner_id, owner_z, screen, eff_bg));
            }
        }
        for next_id in tree.children_iter(cur_id) {
            Self::collect_positioned_backdrops(
                tree,
                (owner_id, next_id, owner_z),
                (child_scroll, eff_opacity, eff_bg),
                out,
            );
        }
    }

    /// Rule 1 (`EdgeFlushInset`): checks whether a nested bordered panel/card/table sits flush against or protrudes beyond a bordered rounded parent card.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate nested child node handle.
    /// - `&SceneNode` - Candidate nested child node.
    /// - `Rect` - Child screen-space rectangle.
    /// - `ParentCardContext` - Nearest enclosing bordered rounded parent card inner bounds.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_edge_flush_inset(
        node_id: NodeId,
        node: &SceneNode,
        screen: Rect,
        parent_card: ParentCardContext,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if !matches!(node.get_kind(), NodeKind::View | NodeKind::ScrollView) {
            return;
        }
        let paint: &PaintStyle = node.style_ref().paint_ref();
        if paint.get_border().get_width() <= 0.0 {
            return;
        }
        if screen.get_width() < ANOMALY_MIN_CHILD_PANEL_W
            || screen.get_height() < ANOMALY_MIN_CHILD_PANEL_H
        {
            return;
        }
        let inner: Rect = parent_card.inner_rect;
        let gap_left: f32 = screen.get_x() - inner.get_x();
        let gap_right: f32 = inner.right() - screen.right();
        let gap_top: f32 = screen.get_y() - inner.get_y();
        let gap_bottom: f32 = inner.bottom() - screen.bottom();
        let protr_tol: f32 = config.get_edge_protrusion_tolerance();
        let min_inset: f32 = config.get_min_nested_inset();
        let protrudes: bool = gap_left < -protr_tol
            || gap_right < -protr_tol
            || gap_top < -protr_tol
            || gap_bottom < -protr_tol;
        let min_edge_gap: f32 = gap_left.min(gap_right).min(gap_bottom);
        let flush: bool = min_edge_gap < min_inset;
        if protrudes {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::EdgeFlushInset,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                Some(parent_card.node_index),
                AiRect::from_rect(screen),
                format!(
                    "Bordered child #{} protrudes outside bordered parent card #{} (gaps L={:.1}, R={:.1}, T={:.1}, B={:.1}px)",
                    node_id.get_index(),
                    parent_card.node_index,
                    gap_left,
                    gap_right,
                    gap_top,
                    gap_bottom
                ),
            ));
        } else if flush {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::EdgeFlushInset,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                Some(parent_card.node_index),
                AiRect::from_rect(screen),
                format!(
                    "Bordered child #{} sits flush against bordered parent card #{} (gaps L={:.1}, R={:.1}, B={:.1}px < min_nested_inset {:.1}px)",
                    node_id.get_index(),
                    parent_card.node_index,
                    gap_left,
                    gap_right,
                    gap_bottom,
                    min_inset
                ),
            ));
        }
    }

    /// Rule 2 (`ClippedOrOverflowingContent`): checks whether a visible content/control node overflows a non-`ScrollView` `Overflow::Hidden` ancestor.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate child node handle.
    /// - `&SceneNode` - Candidate child node.
    /// - `Rect` - Child screen-space rectangle.
    /// - `AncestorClipContext` - Enclosing non-`ScrollView` `Overflow::Hidden` clip rectangle.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_clipped_overflow(
        node_id: NodeId,
        node: &SceneNode,
        screen: Rect,
        clip_ctx: AncestorClipContext,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if !Self::is_auditable_content_or_control(node) {
            return;
        }
        let clip: Rect = clip_ctx.clip_rect;
        let tol: f32 = config.get_clip_overflow_tolerance();
        let over_left: f32 = clip.get_x() - screen.get_x();
        let over_right: f32 = screen.right() - clip.right();
        let over_top: f32 = clip.get_y() - screen.get_y();
        let over_bottom: f32 = screen.bottom() - clip.bottom();
        let max_over: f32 = over_left.max(over_right).max(over_top).max(over_bottom);
        if max_over > tol {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::ClippedOrOverflowingContent,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                Some(clip_ctx.node_index),
                AiRect::from_rect(screen),
                format!(
                    "Node #{} overflows non-ScrollView Overflow::Hidden ancestor #{} (L={:.1}, R={:.1}, T={:.1}, B={:.1}px > tol {:.1}px)",
                    node_id.get_index(),
                    clip_ctx.node_index,
                    over_left.max(0.0),
                    over_right.max(0.0),
                    over_top.max(0.0),
                    over_bottom.max(0.0),
                    tol
                ),
            ));
        }
    }

    /// Rule 3 (top half): checks whether a visible interactive control or text node intersects `y < safe_area.top`.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate node handle.
    /// - `&SceneNode` - Candidate node.
    /// - `Rect` - Node screen-space rectangle.
    /// - `Option<Rect>` - Effective ancestor clip rectangle.
    /// - `SafeAreaInsets` - Active safe-area insets.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_safe_area_top(
        node_id: NodeId,
        node: &SceneNode,
        screen: Rect,
        visible_clip: Option<Rect>,
        safe_area: SafeAreaInsets,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if safe_area.get_top() <= 0.0 {
            return;
        }
        let is_text: bool = match node.get_kind() {
            NodeKind::Text(blend_factor) => !blend_factor.trim().is_empty(),
            _ => false,
        };
        if !is_text && !Self::is_interactive_node(node) {
            return;
        }
        let eff_rect: Rect = match visible_clip {
            Some(clip) => match clip.intersect(screen) {
                Some(red_val) => red_val,
                None => return,
            },
            None => screen,
        };
        let tol: f32 = config.get_safe_area_tolerance();
        if eff_rect.get_y() < safe_area.get_top() - tol {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::SafeAreaCollision,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                None,
                AiRect::from_rect(eff_rect),
                format!(
                    "Visible control/text #{} collides with top safe area (y={:.1} < safe_area.top={:.1})",
                    node_id.get_index(),
                    eff_rect.get_y(),
                    safe_area.get_top()
                ),
            ));
        }
    }

    /// Rule 3 (bottom half): verifies bottom-most visible text/interactive content inside a `ScrollView` can reach above `vp_h - safe_area.bottom`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - `ScrollView` node handle.
    /// - `&SceneNode` - `ScrollView` node.
    /// - `(Rect, Point, f32)` - `(scroll_screen_rect, ancestor_scroll_offset_excluding_self, ancestor_max_scroll_y)`.
    /// - `(f32, f32)` - `(viewport_height, safe_area_bottom)`.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_safe_area_scroll_bottom(
        tree: &SceneTree,
        scroll_id: NodeId,
        scroll_node: &SceneNode,
        geom: (Rect, Point, f32),
        vp_metrics: (f32, f32),
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let (scroll_screen, ancestor_scroll, ancestor_max_scroll_y): (Rect, Point, f32) = geom;
        let (vp_h, safe_bottom): (f32, f32) = vp_metrics;
        let safe_limit_y: f32 = vp_h - safe_bottom;
        let tol: f32 = config.get_safe_area_tolerance();
        if scroll_screen.bottom() <= safe_limit_y + tol {
            return;
        }
        let max_scroll_y: f32 = Self::node_max_scroll_y(scroll_node);
        let total_max_scroll_y: f32 = ancestor_max_scroll_y + max_scroll_y;
        let mut deepest: Option<(u32, f32, Rect)> = None;
        for child_id in tree.children_iter(scroll_id) {
            Self::find_deepest_content_raw_bottom(tree, child_id, &mut deepest);
        }
        if let Some((deep_idx, raw_bottom, raw_rect)) = deepest {
            let min_reachable_bottom: f32 =
                raw_bottom - ancestor_scroll.get_y() - total_max_scroll_y;
            if min_reachable_bottom > safe_limit_y + tol {
                let reachable_rect: Rect = Rect::new(
                    raw_rect.get_x() - ancestor_scroll.get_x(),
                    raw_rect.get_y() - ancestor_scroll.get_y() - total_max_scroll_y,
                    raw_rect.get_width(),
                    raw_rect.get_height(),
                );
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::SafeAreaCollision,
                    UiAnomalySeverity::Error,
                    Some(deep_idx),
                    Some(scroll_id.get_index()),
                    AiRect::from_rect(reachable_rect),
                    format!(
                        "Bottom-most scrollable content #{} inside ScrollView #{} cannot clear bottom safe area even at max_scroll_y={:.1} (min_bottom={:.1} > vp_h-safe_bottom={:.1})",
                        deep_idx,
                        scroll_id.get_index(),
                        max_scroll_y,
                        min_reachable_bottom,
                        safe_limit_y
                    ),
                ));
            }
        }
    }

    /// Recursively finds the descendant interactive/text node with the largest raw bottom Y coordinate inside a `ScrollView`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Descendant node handle.
    /// - `&mut Option<(u32, f32, Rect)>` - Running deepest `(node_index, raw_bottom, raw_bounds)`.
    fn find_deepest_content_raw_bottom(
        tree: &SceneTree,
        node_id: NodeId,
        deepest: &mut Option<(u32, f32, Rect)>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout: LayoutStyle = node.style_ref().get_layout();
        let paint: PaintStyle = node.style_ref().get_paint();
        if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return;
        }
        if matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed {
            return;
        }
        let raw_b: Rect = node.get_layout_box().get_bounds();
        let is_text: bool = match node.get_kind() {
            NodeKind::Text(blend_factor) => !blend_factor.trim().is_empty(),
            _ => false,
        };
        if raw_b.get_width() > 0.0
            && raw_b.get_height() > 0.0
            && (is_text || Self::is_interactive_node(node))
        {
            let cand_bottom: f32 = raw_b.bottom();
            let replace: bool = match *deepest {
                Some((_, best_y, _)) => cand_bottom > best_y,
                None => true,
            };
            if replace {
                *deepest = Some((node_id.get_index(), cand_bottom, raw_b));
            }
        }
        if matches!(node.get_kind(), NodeKind::ScrollView)
            || layout.get_overflow() == Overflow::Scroll
        {
            return;
        }
        for child_id in tree.children_iter(node_id) {
            Self::find_deepest_content_raw_bottom(tree, child_id, deepest);
        }
    }

    /// Rule 4 (`SiblingOverlap`): checks visible in-flow siblings under `parent_id` for pairwise intersections exceeding tolerance.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Parent container handle.
    /// - `Point` - Scroll offset applied to children of `parent_id`.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_sibling_overlaps(
        tree: &SceneTree,
        parent_id: NodeId,
        child_scroll: Point,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let mut entries: Vec<SiblingAuditEntry> = Vec::new();
        for child_id in tree.children_iter(parent_id) {
            let Some(child) = tree.get_node(child_id) else {
                continue;
            };
            let layout: LayoutStyle = child.style_ref().get_layout();
            let paint: PaintStyle = child.style_ref().get_paint();
            if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
                continue;
            }
            let is_non_flow_kind: bool =
                matches!(child.get_kind(), NodeKind::Portal | NodeKind::Fragment);
            if layout.get_position() != Position::Relative || is_non_flow_kind {
                continue;
            }
            if !Self::is_auditable_content_or_control(child) {
                continue;
            }
            let raw_b: Rect = child.get_layout_box().get_bounds();
            let screen: Rect = Rect::new(
                raw_b.get_x() - child_scroll.get_x(),
                raw_b.get_y() - child_scroll.get_y(),
                raw_b.get_width(),
                raw_b.get_height(),
            );
            if screen.get_width() > 0.0 && screen.get_height() > 0.0 {
                entries.push(SiblingAuditEntry {
                    node_index: child_id.get_index(),
                    rect: screen,
                });
            }
        }
        let tol: f32 = config.get_sibling_overlap_tolerance();
        let count: usize = entries.len();
        for item_index in 0..count {
            let alpha_val: SiblingAuditEntry = entries[item_index];
            for blue_val in entries.iter().skip(item_index + 1) {
                if let Some(overflow_mode) = alpha_val.rect.intersect(blue_val.rect)
                    && overflow_mode.get_width() > tol
                    && overflow_mode.get_height() > tol
                {
                    findings.push(UiAnomalyFinding::new(
                        UiAnomalyRule::SiblingOverlap,
                        UiAnomalySeverity::Error,
                        Some(blue_val.node_index),
                        Some(alpha_val.node_index),
                        AiRect::from_rect(blue_val.rect),
                        format!(
                            "In-flow siblings #{} and #{} overlap by {:.1}x{:.1}px (tolerance {:.1}px)",
                            alpha_val.node_index,
                            blue_val.node_index,
                            overflow_mode.get_width(),
                            overflow_mode.get_height(),
                            tol
                        ),
                    ));
                }
            }
        }
    }

    /// Rule 5 (`ContrastFloor`): verifies WCAG 2.1 contrast ratio of visible `NodeKind::Text` against its alpha-composited ancestor background.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Text node handle.
    /// - `&SceneNode` - Candidate scene node.
    /// - `Rect` - Screen-space bounds.
    /// - `f32` - Accumulated ancestor opacity in `[0.0, 1.0]`.
    /// - `Color` - Effective composited ancestor background color.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_contrast_floor(
        node_id: NodeId,
        node: &SceneNode,
        screen: Rect,
        node_opacity: f32,
        eff_bg: Color,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let NodeKind::Text(content) = node.get_kind() else {
            return;
        };
        if content.trim().is_empty() || CodeThemePalette::is_eva_editor_surface(eff_bg) {
            return;
        }
        let text_style: TextStyle = node.style_ref().get_text();
        let fg: Color = text_style.get_color().multiply_alpha(node_opacity);
        let ratio: f32 = Self::wcag_contrast_ratio(fg, eff_bg);
        let font_px: f32 = text_style.get_font_size();
        let is_large_text: bool = font_px >= ANOMALY_LARGE_TEXT_MIN_PX
            || (font_px >= ANOMALY_LARGE_BOLD_MIN_PX
                && matches!(
                    text_style.get_weight(),
                    FontWeight::Bold | FontWeight::SemiBold
                ));
        if ratio < config.get_min_contrast_error() {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::ContrastFloor,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                None,
                AiRect::from_rect(screen),
                format!(
                    "Text #{} ({:?}) fails WCAG 2.1 contrast floor: {:.2}:1 < {:.1}:1 (fg=#{:02x}{:02x}{:02x}, bg=#{:02x}{:02x}{:02x})",
                    node_id.get_index(),
                    Self::truncate_preview(content),
                    ratio,
                    config.get_min_contrast_error(),
                    fg.get_red(),
                    fg.get_green(),
                    fg.get_blue(),
                    eff_bg.get_red(),
                    eff_bg.get_green(),
                    eff_bg.get_blue()
                ),
            ));
        } else if !is_large_text && ratio < config.get_min_contrast_normal_text() {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::ContrastFloor,
                UiAnomalySeverity::Warning,
                Some(node_id.get_index()),
                None,
                AiRect::from_rect(screen),
                format!(
                    "Normal body text #{} ({:?}) below WCAG 2.1 AA contrast: {:.2}:1 < {:.1}:1 (fg=#{:02x}{:02x}{:02x}, bg=#{:02x}{:02x}{:02x})",
                    node_id.get_index(),
                    Self::truncate_preview(content),
                    ratio,
                    config.get_min_contrast_normal_text(),
                    fg.get_red(),
                    fg.get_green(),
                    fg.get_blue(),
                    eff_bg.get_red(),
                    eff_bg.get_green(),
                    eff_bg.get_blue()
                ),
            ));
        }
    }

    /// Collects visible in-flow toolbar/header interactive controls under `parent_id`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Horizontal `FlexDirection::Row` parent container.
    /// - `Point` - Accumulated scroll offset for children.
    ///
    /// # Returns
    ///
    /// - `Vec<SiblingAuditEntry>` - Visible toolbar control entries in sibling order.
    #[must_use]
    fn collect_row_toolbar_controls(
        tree: &SceneTree,
        parent_id: NodeId,
        child_scroll: Point,
    ) -> Vec<SiblingAuditEntry> {
        let mut controls: Vec<SiblingAuditEntry> = Vec::new();
        for child_id in tree.children_iter(parent_id) {
            let Some(child) = tree.get_node(child_id) else {
                continue;
            };
            let layout: LayoutStyle = child.style_ref().get_layout();
            let paint: PaintStyle = child.style_ref().get_paint();
            if layout.get_display() == Display::None
                || paint.get_opacity() <= 0.0
                || layout.get_position() != Position::Relative
            {
                continue;
            }
            let raw_b: Rect = child.get_layout_box().get_bounds();
            let screen: Rect = Rect::new(
                raw_b.get_x() - child_scroll.get_x(),
                raw_b.get_y() - child_scroll.get_y(),
                raw_b.get_width(),
                raw_b.get_height(),
            );
            if screen.get_width() > 0.0
                && screen.get_height() > 0.0
                && Self::is_toolbar_control(child, screen.get_height())
            {
                controls.push(SiblingAuditEntry {
                    node_index: child_id.get_index(),
                    rect: screen,
                });
            }
        }
        controls
    }

    /// Checks whether a visible non-overlay content/control node overflows the viewport horizontally without horizontal scrolling.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Candidate node handle.
    /// - `&SceneNode` - Candidate node.
    /// - `Rect` - Screen-space bounds.
    /// - `Position` - Node CSS positioning mode.
    /// - `Size` - Logical viewport size.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_viewport_horizontal_overflow(
        node_id: NodeId,
        node: &SceneNode,
        screen: Rect,
        position: Position,
        viewport: Size,
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if !Self::is_auditable_content_or_control(node)
            || screen.bottom() <= 0.0
            || screen.get_y() >= viewport.get_height()
        {
            return;
        }
        let completely_offscreen_x: bool =
            screen.right() <= 0.0 || screen.get_x() >= viewport.get_width();
        if position != Position::Relative && completely_offscreen_x {
            return;
        }
        let tol: f32 = config.get_clip_overflow_tolerance();
        let over_left: f32 = -screen.get_x();
        let over_right: f32 = screen.right() - viewport.get_width();
        if over_left > tol || over_right > tol {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::ViewportHorizontalOverflow,
                UiAnomalySeverity::Error,
                Some(node_id.get_index()),
                None,
                AiRect::from_rect(screen),
                format!(
                    "Node #{} overflows viewport width {:.1}px horizontally (L={:.1}px, R={:.1}px > tol {:.1}px) without horizontal ScrollView",
                    node_id.get_index(),
                    viewport.get_width(),
                    over_left.max(0.0),
                    over_right.max(0.0),
                    tol
                ),
            ));
        }
    }

    /// Checks whether sibling toolbar controls in a single-line horizontal row diverge in vertical center alignment.
    ///
    /// # Arguments
    ///
    /// - `&[SiblingAuditEntry]` - Collected visible row toolbar controls.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_row_control_alignment_drift(
        controls: &[SiblingAuditEntry],
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if controls.len() < 2 {
            return;
        }
        let max_drift: f32 = config.get_max_row_alignment_drift();
        let mut sorted: Vec<(f32, SiblingAuditEntry)> = controls
            .iter()
            .copied()
            .map(|entry: SiblingAuditEntry| {
                (entry.rect.get_y() + entry.rect.get_height() * 0.5, entry)
            })
            .collect();
        sorted.sort_by(
            |lhs: &(f32, SiblingAuditEntry), rhs: &(f32, SiblingAuditEntry)| {
                lhs.0
                    .total_cmp(&rhs.0)
                    .then_with(|| lhs.1.node_index.cmp(&rhs.1.node_index))
            },
        );
        let (ref_cy, ref_ctrl): (f32, SiblingAuditEntry) = sorted[sorted.len() / 2];
        for ctrl in controls.iter().copied() {
            let cy: f32 = ctrl.rect.get_y() + ctrl.rect.get_height() * 0.5;
            let drift: f32 = (cy - ref_cy).abs();
            if drift > max_drift {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::RowControlAlignmentDrift,
                    UiAnomalySeverity::Error,
                    Some(ctrl.node_index),
                    Some(ref_ctrl.node_index),
                    AiRect::from_rect(ctrl.rect),
                    format!(
                        "Row control #{} vertical center ({:.1}px) drifts from sibling reference #{} ({:.1}px) by {:.1}px > {:.1}px",
                        ctrl.node_index, cy, ref_ctrl.node_index, ref_cy, drift, max_drift
                    ),
                ));
            }
        }
    }

    /// Recursively snapshots screen-space bounds of all visible scene nodes for `IdleLayoutJitter` auditing.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current node handle.
    /// - `Point` - Accumulated scroll offset.
    /// - `&mut HashMap<u32, Rect>` - Output bounds map keyed by node index.
    fn collect_visible_node_bounds(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        out: &mut HashMap<u32, Rect>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout: LayoutStyle = node.style_ref().get_layout();
        let paint: PaintStyle = node.style_ref().get_paint();
        if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return;
        }
        let eff_scroll: Point = if matches!(node.get_kind(), NodeKind::Portal)
            || layout.get_position() == Position::Fixed
        {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let screen: Rect = Rect::new(
            raw_b.get_x() - eff_scroll.get_x(),
            raw_b.get_y() - eff_scroll.get_y(),
            raw_b.get_width(),
            raw_b.get_height(),
        );
        if screen.get_width() > 0.0 && screen.get_height() > 0.0 {
            let _: Option<Rect> = out.insert(node_id.get_index(), screen);
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        for child_id in tree.children_iter(node_id) {
            Self::collect_visible_node_bounds(tree, child_id, child_scroll, out);
        }
    }

    /// Scans visible fixed top chrome and primary body content to measure top blank void height.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current node handle.
    /// - `Point` - Accumulated scroll offset.
    /// - `bool` - Whether this subtree is inside a fixed/portal overlay layer.
    /// - `Size` - Logical viewport size.
    /// - `(&mut f32, &mut Option<(u32, Rect)>)` - Mutable top chrome bottom Y and earliest primary content node.
    fn scan_top_void_bounds(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        in_top_layer: bool,
        viewport: Size,
        acc: (&mut f32, &mut Option<(u32, Rect)>),
    ) {
        let (chrome_bottom, first_body): (&mut f32, &mut Option<(u32, Rect)>) = acc;
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout: LayoutStyle = node.style_ref().get_layout();
        let paint: PaintStyle = node.style_ref().get_paint();
        if layout.get_display() == Display::None || paint.get_opacity() <= 0.0 {
            return;
        }
        let is_top: bool =
            matches!(node.get_kind(), NodeKind::Portal) || layout.get_position() == Position::Fixed;
        let eff_top: bool = in_top_layer || is_top;
        let eff_scroll: Point = if is_top {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw_b: Rect = layout_box.get_bounds();
        let screen: Rect = Rect::new(
            raw_b.get_x() - eff_scroll.get_x(),
            raw_b.get_y() - eff_scroll.get_y(),
            raw_b.get_width(),
            raw_b.get_height(),
        );
        let visible_in_vp: bool = screen.get_width() > 0.0
            && screen.get_height() > 0.0
            && screen.right() > 0.0
            && screen.get_x() < viewport.get_width()
            && screen.bottom() > 0.0
            && screen.get_y() < viewport.get_height();
        if visible_in_vp {
            if is_top
                && screen.get_y() <= *chrome_bottom + 8.0
                && screen.get_height() <= viewport.get_height() * 0.25
                && screen.get_width() >= viewport.get_width() * 0.5
            {
                *chrome_bottom = chrome_bottom.max(screen.bottom());
            } else if !eff_top
                && node_id != tree.get_root()
                && matches!(
                    node.get_kind(),
                    NodeKind::Text(_)
                        | NodeKind::Input(_)
                        | NodeKind::Image(_)
                        | NodeKind::Canvas(_)
                )
            {
                let replace: bool = match *first_body {
                    Some((_, cur)) => screen.get_y() < cur.get_y(),
                    None => true,
                };
                if replace {
                    *first_body = Some((node_id.get_index(), screen));
                }
            }
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        for child_id in tree.children_iter(node_id) {
            Self::scan_top_void_bounds(
                tree,
                child_id,
                child_scroll,
                eff_top,
                viewport,
                (chrome_bottom, first_body),
            );
        }
    }

    /// Rule 6 (`SiblingControlHeightParity`): detects height divergence among sibling interactive controls inside a horizontal `FlexDirection::Row` bar.
    ///
    /// # Arguments
    ///
    /// - `&[SiblingAuditEntry]` - Collected visible row toolbar controls.
    /// - `&UiAnomalyAuditConfig` - Audit configuration.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn check_sibling_control_height_parity(
        controls: &[SiblingAuditEntry],
        config: &UiAnomalyAuditConfig,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        if controls.len() < 2 {
            return;
        }
        let max_delta: f32 = config.get_max_control_height_delta();
        if controls.len() == 2 {
            let alpha_val: SiblingAuditEntry = controls[0];
            let blue_val: SiblingAuditEntry = controls[1];
            let diff: f32 = (alpha_val.rect.get_height() - blue_val.rect.get_height()).abs();
            if diff > max_delta {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::SiblingControlHeightParity,
                    UiAnomalySeverity::Error,
                    Some(blue_val.node_index),
                    Some(alpha_val.node_index),
                    AiRect::from_rect(blue_val.rect),
                    format!(
                        "Sibling row controls #{} ({:.1}px) and #{} ({:.1}px) diverge by {:.1}px > {:.1}px",
                        alpha_val.node_index,
                        alpha_val.rect.get_height(),
                        blue_val.node_index,
                        blue_val.rect.get_height(),
                        diff,
                        max_delta
                    ),
                ));
            }
            return;
        }
        let mut sorted: Vec<SiblingAuditEntry> = controls.to_vec();
        sorted.sort_by(|lhs: &SiblingAuditEntry, rhs: &SiblingAuditEntry| {
            lhs.rect
                .get_height()
                .total_cmp(&rhs.rect.get_height())
                .then_with(|| lhs.node_index.cmp(&rhs.node_index))
        });
        let ref_ctrl: SiblingAuditEntry = sorted[sorted.len() / 2];
        let ref_h: f32 = ref_ctrl.rect.get_height();
        for ctrl in controls {
            let diff: f32 = (ctrl.rect.get_height() - ref_h).abs();
            if diff > max_delta {
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::SiblingControlHeightParity,
                    UiAnomalySeverity::Error,
                    Some(ctrl.node_index),
                    Some(ref_ctrl.node_index),
                    AiRect::from_rect(ctrl.rect),
                    format!(
                        "Row control #{} height ({:.1}px) diverges from sibling reference #{} ({:.1}px) by {:.1}px > {:.1}px",
                        ctrl.node_index,
                        ctrl.rect.get_height(),
                        ref_ctrl.node_index,
                        ref_h,
                        diff,
                        max_delta
                    ),
                ));
            }
        }
    }

    /// Audits a single Z-layer command slice `cmds[start..end]` for text runs occluded by later opaque fills.
    ///
    /// # Arguments
    ///
    /// - `&[DrawCommand]` - Full display-list command buffer.
    /// - `usize` - Inclusive layer start index.
    /// - `usize` - Exclusive layer end index.
    /// - `Rect` - Region of interest in logical pixels.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn audit_display_list_slice(
        cmds: &[DrawCommand],
        start: usize,
        end: usize,
        region: Rect,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut texts: Vec<RecordedTextRun> = Vec::new();
        for (idx, cmd) in cmds.iter().enumerate().take(end).skip(start) {
            match cmd {
                DrawCommand::PushClip(red_val) => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*red_val).unwrap_or_default(),
                        None => *red_val,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PushRoundedClip { rect, .. } => {
                    let next_clip: Rect = match clip_stack.last().copied() {
                        Some(top) => top.intersect(*rect).unwrap_or_default(),
                        None => *rect,
                    };
                    clip_stack.push(next_clip);
                }
                DrawCommand::PopClip => {
                    let _: Option<Rect> = clip_stack.pop();
                }
                DrawCommand::TextRun { rect, text, style } => {
                    if text.trim().is_empty() || style.get_color().get_alpha() == 0 {
                        continue;
                    }
                    let effective_rect: Rect = Self::effective_text_ink_rect(*rect, text, *style);
                    let clipped: Option<Rect> = Self::clip_rect_with_region(
                        effective_rect,
                        clip_stack.last().copied(),
                        region,
                    );
                    if let Some(vis) = clipped {
                        texts.push(RecordedTextRun {
                            cmd_index: idx,
                            visible_rect: vis,
                            text_preview: Self::truncate_preview(text),
                            flagged: false,
                        });
                    }
                }
                other => {
                    let Some((fill_rect, fill_label)) = Self::opaque_occluder_bounds(other) else {
                        continue;
                    };
                    let Some(fill_vis) =
                        Self::clip_rect_with_region(fill_rect, clip_stack.last().copied(), region)
                    else {
                        continue;
                    };
                    for txt in &mut texts {
                        if txt.flagged {
                            continue;
                        }
                        if let Some(overflow_mode) = txt.visible_rect.intersect(fill_vis)
                            && overflow_mode.get_width() > ANOMALY_Z_ORDER_OVERLAP_TOL
                            && overflow_mode.get_height() > ANOMALY_Z_ORDER_OVERLAP_TOL
                        {
                            txt.flagged = true;
                            findings.push(UiAnomalyFinding::new(
                                UiAnomalyRule::DisplayListZOrder,
                                UiAnomalySeverity::Error,
                                Some(txt.cmd_index as u32),
                                Some(idx as u32),
                                AiRect::from_rect(txt.visible_rect),
                                format!(
                                    "TextRun #{} ({:?}) is occluded by later opaque {} command #{} (overlap {:.1}x{:.1}px)",
                                    txt.cmd_index,
                                    txt.text_preview,
                                    fill_label,
                                    idx,
                                    overflow_mode.get_width(),
                                    overflow_mode.get_height()
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }

    /// Computes the tight glyph-ink bounding rectangle for `TextRun`, clamping wide single-line containers to actual measured text width while honoring alignment.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Declared `TextRun` box.
    /// - `&str` - UTF-8 text string.
    /// - `TextStyle` - Resolved text style.
    ///
    /// # Returns
    ///
    /// - `Rect` - Tight glyph-ink bounding rectangle.
    #[must_use]
    fn effective_text_ink_rect(rect: Rect, text: &str, style: TextStyle) -> Rect {
        if rect.get_width() <= 1.0 {
            return rect;
        }
        let max_w: Option<f32> = if style.get_overflow() == TextOverflow::Wrap {
            Some(rect.get_width().max(1.0))
        } else {
            None
        };
        let measured: Size = DeterministicTextMeasurer.measure_size(text, style, max_w);
        let ink_w: f32 = SafeSync::clamp_f32(measured.get_width(), 1.0, rect.get_width());
        let ink_h: f32 = if style.get_overflow() == TextOverflow::Wrap {
            measured.get_height().max(rect.get_height())
        } else {
            rect.get_height()
                .max(measured.get_height().min(style.get_font_size() * 1.4))
        };
        let ink_x: f32 = match style.get_align() {
            TextAlign::Left => rect.get_x(),
            TextAlign::Center => rect.get_x() + ((rect.get_width() - ink_w) * 0.5).max(0.0),
            TextAlign::Right => rect.get_x() + (rect.get_width() - ink_w).max(0.0),
        };
        Rect::new(ink_x, rect.get_y(), ink_w, ink_h)
    }

    /// Tests whether the stroked line segment `from -> to` (half-width `half_w`) intersects the interior of `rect` by more than `ANOMALY_Z_ORDER_OVERLAP_TOL` via Liang-Barsky clipping.
    ///
    /// # Arguments
    ///
    /// - `Point` - Segment start point.
    /// - `Point` - Segment end point.
    /// - `f32` - Half stroke width in logical pixels.
    /// - `Rect` - Target text ink bounding rectangle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the stroked segment crosses into `rect` beyond tolerance.
    #[must_use]
    fn segment_overlaps_rect(from: Point, to: Point, half_w: f32, rect: Rect) -> bool {
        let min_x: f32 = rect.get_x() - half_w;
        let min_y: f32 = rect.get_y() - half_w;
        let max_x: f32 = rect.right() + half_w;
        let max_y: f32 = rect.bottom() + half_w;
        let dx: f32 = to.get_x() - from.get_x();
        let dy: f32 = to.get_y() - from.get_y();
        let mut t_enter: f32 = 0.0;
        let mut t_leave: f32 = 1.0;
        let clip_pairs: [(f32, f32); 4] = [
            (-dx, from.get_x() - min_x),
            (dx, max_x - from.get_x()),
            (-dy, from.get_y() - min_y),
            (dy, max_y - from.get_y()),
        ];
        for (denom, numer) in clip_pairs {
            if denom.abs() <= 1e-6 {
                if numer < 0.0 {
                    return false;
                }
            } else {
                let ratio: f32 = numer / denom;
                if denom < 0.0 {
                    if ratio > t_leave {
                        return false;
                    }
                    if ratio > t_enter {
                        t_enter = ratio;
                    }
                } else {
                    if ratio < t_enter {
                        return false;
                    }
                    if ratio < t_leave {
                        t_leave = ratio;
                    }
                }
            }
        }
        if t_leave < t_enter {
            return false;
        }
        let seg_len: f32 = (dx * dx + dy * dy).sqrt();
        let clipped_len: f32 = (t_leave - t_enter) * seg_len;
        clipped_len > ANOMALY_Z_ORDER_OVERLAP_TOL
    }

    /// Extracts bounding rectangle and command label when `cmd` is an opaque fill/primitive capable of occluding earlier text.
    ///
    /// # Arguments
    ///
    /// - `&DrawCommand` - Display-list draw command.
    ///
    /// # Returns
    ///
    /// - `Option<(Rect, &'static str)>` - Bounding rect and command label when `cmd` is an opaque occluder.
    #[must_use]
    fn opaque_occluder_bounds(cmd: &DrawCommand) -> Option<(Rect, &'static str)> {
        match cmd {
            DrawCommand::FillRoundedRect { rect, color, .. }
                if color.get_alpha() >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                Some((*rect, CMD_LABEL_FILL_ROUNDED_RECT))
            }
            DrawCommand::LinearGradientRect { rect, gradient, .. }
                if gradient
                    .get_start_color()
                    .get_alpha()
                    .max(gradient.get_end_color().get_alpha())
                    >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                Some((*rect, CMD_LABEL_LINEAR_GRADIENT_RECT))
            }
            DrawCommand::Circle {
                center,
                radius,
                color,
            } if *radius > 0.0 && color.get_alpha() >= ANOMALY_OPAQUE_FILL_ALPHA => Some((
                Rect::new(
                    center.get_x() - *radius,
                    center.get_y() - *radius,
                    *radius * 2.0,
                    *radius * 2.0,
                ),
                CMD_LABEL_CIRCLE,
            )),
            DrawCommand::Triangle { p0, p1, p2, color }
                if color.get_alpha() >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                let min_x: f32 = p0.get_x().min(p1.get_x()).min(p2.get_x());
                let min_y: f32 = p0.get_y().min(p1.get_y()).min(p2.get_y());
                let max_x: f32 = p0.get_x().max(p1.get_x()).max(p2.get_x());
                let max_y: f32 = p0.get_y().max(p1.get_y()).max(p2.get_y());
                Some((
                    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y),
                    CMD_LABEL_TRIANGLE,
                ))
            }
            DrawCommand::Line {
                from,
                to,
                color,
                width,
            } if *width >= ANOMALY_OPAQUE_LINE_MIN_WIDTH
                && color.get_alpha() >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                let half: f32 = *width * 0.5;
                let min_x: f32 = from.get_x().min(to.get_x()) - half;
                let min_y: f32 = from.get_y().min(to.get_y()) - half;
                let max_x: f32 = from.get_x().max(to.get_x()) + half;
                let max_y: f32 = from.get_y().max(to.get_y()) + half;
                Some((
                    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y),
                    CMD_LABEL_LINE,
                ))
            }
            DrawCommand::BackdropBlur {
                rect, blur_radius, ..
            } if *blur_radius > 0.0 => Some((*rect, CMD_LABEL_BACKDROP_BLUR)),
            DrawCommand::Image { rect, .. } => Some((*rect, CMD_LABEL_IMAGE)),
            DrawCommand::SharedImage { rect, .. } | DrawCommand::ExternalSurface { rect, .. } => {
                Some((*rect, CMD_LABEL_SHARED_IMAGE))
            }
            DrawCommand::SpriteRegion { rect, .. } => Some((*rect, CMD_LABEL_SPRITE_REGION)),
            _ => None,
        }
    }

    /// Intersects `rect` with the active clip stack rectangle (if any) and the target audit `region`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Primitive bounds.
    /// - `Option<Rect>` - Active clip stack top rectangle.
    /// - `Rect` - Audit region of interest.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Visible intersection rectangle when non-empty.
    #[must_use]
    fn clip_rect_with_region(rect: Rect, active_clip: Option<Rect>, region: Rect) -> Option<Rect> {
        let clipped: Rect = match active_clip {
            Some(char_item) => rect.intersect(char_item)?,
            None => rect,
        };
        clipped.intersect(region)
    }

    /// Returns `true` when `node` qualifies as a bordered rounded parent card for Rule 1.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate container node.
    /// - `&PaintStyle` - Node paint style.
    /// - `Rect` - Node screen-space bounds.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node` is a bordered rounded parent card.
    #[must_use]
    fn is_bordered_rounded_card(node: &SceneNode, paint: &PaintStyle, screen: Rect) -> bool {
        if !matches!(node.get_kind(), NodeKind::View) {
            return false;
        }
        if paint.get_border().get_width() <= 0.0 {
            return false;
        }
        let rad: CornerRadius = paint.get_radius();
        let max_rad: f32 = rad
            .get_top_left()
            .max(rad.get_top_right())
            .max(rad.get_bottom_right())
            .max(rad.get_bottom_left());
        max_rad > 0.0
            && screen.get_width() >= ANOMALY_MIN_PARENT_CARD_W
            && screen.get_height() >= ANOMALY_MIN_PARENT_CARD_H
    }

    /// Returns `true` when `node` is an interactive control via cursor, focusability, input kind, click handler, or interactive A11y role.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - Interactive classification flag.
    #[must_use]
    fn is_interactive_node(node: &SceneNode) -> bool {
        let paint: &PaintStyle = node.style_ref().paint_ref();
        let role_interactive: bool = node
            .a11y_props_ref()
            .map(|alpha_val: &A11yProps| {
                matches!(
                    alpha_val.get_role(),
                    A11yRole::Button
                        | A11yRole::TextInput
                        | A11yRole::Checkbox
                        | A11yRole::Switch
                        | A11yRole::Slider
                        | A11yRole::Tab
                )
            })
            .unwrap_or(false);
        role_interactive
            || paint.get_cursor() == CursorIcon::Pointer
            || node.get_interaction().get_focusable()
            || matches!(node.get_kind(), NodeKind::Input(_))
            || node
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some()
    }

    /// Returns `true` when `node` represents visible content, an interactive control, or a styled card/panel.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate scene node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node` participates in clipping and sibling-overlap checks.
    #[must_use]
    fn is_auditable_content_or_control(node: &SceneNode) -> bool {
        match node.get_kind() {
            NodeKind::Text(blend_factor) => !blend_factor.trim().is_empty(),
            NodeKind::Input(_) | NodeKind::Image(_) | NodeKind::Canvas(_) => true,
            NodeKind::View | NodeKind::ScrollView => {
                let paint: &PaintStyle = node.style_ref().paint_ref();
                Self::is_interactive_node(node)
                    || paint.background_color().is_some()
                    || paint.background_gradient().is_some()
                    || paint.get_border().get_width() > 0.0
            }
            NodeKind::Portal | NodeKind::Fragment => false,
        }
    }

    /// Returns `true` when `node` qualifies as a toolbar/header interactive control for Rule 6 height parity.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Sibling child inside a horizontal `FlexDirection::Row`.
    /// - `f32` - Measured logical height of the sibling.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node` is a button/pill/input toolbar control.
    #[must_use]
    fn is_toolbar_control(node: &SceneNode, height: f32) -> bool {
        let explicit_role: bool = node
            .a11y_props_ref()
            .map(|alpha_val: &A11yProps| {
                matches!(
                    alpha_val.get_role(),
                    A11yRole::Button | A11yRole::Tab | A11yRole::Switch | A11yRole::Checkbox
                )
            })
            .unwrap_or(false);
        if explicit_role {
            return true;
        }
        if !Self::is_interactive_node(node) || height > ANOMALY_MAX_PILL_CONTROL_H {
            return false;
        }
        match node.get_kind() {
            NodeKind::Input(_) => true,
            NodeKind::View => {
                let paint: &PaintStyle = node.style_ref().paint_ref();
                paint.background_color().is_some()
                    || paint.background_gradient().is_some()
                    || paint.get_border().get_width() > 0.0
            }
            _ => false,
        }
    }

    /// Alpha-composites a node's solid or gradient background over `dst_bg` scaled by `opacity`.
    ///
    /// # Arguments
    ///
    /// - `&PaintStyle` - Node paint style.
    /// - `f32` - Effective opacity multiplier in `[0.0, 1.0]`.
    /// - `Color` - Existing opaque ancestor background color.
    ///
    /// # Returns
    ///
    /// - `Color` - Composited background color.
    #[must_use]
    fn composite_node_background(paint: &PaintStyle, opacity: f32, dst_bg: Color) -> Color {
        if let Some(bg) = paint.background_color()
            && bg.get_alpha() > 0
        {
            return bg.multiply_alpha(opacity).blend_over(dst_bg);
        }
        if let Some(grad) = paint.background_gradient() {
            let mid: Color = grad
                .get_start_color()
                .lerp(grad.get_end_color(), 0.5)
                .multiply_alpha(opacity);
            if mid.get_alpha() > 0 {
                return mid.blend_over(dst_bg);
            }
        }
        dst_bg
    }

    /// Computes maximum vertical scroll offset for `node` across standard and virtual scroll boxes.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Scroll container node.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum vertical scroll distance (`>= 0.0`).
    #[must_use]
    fn node_max_scroll_y(node: &SceneNode) -> f32 {
        let layout_box: LayoutBox = node.get_layout_box();
        let std_max: f32 = (layout_box.get_content_size().get_height()
            - layout_box.get_content_bounds().get_height())
        .max(0.0);
        if let Some((_, v_content_h)) = node.virtual_scroll_metrics() {
            let v_max: f32 = (v_content_h - layout_box.get_content_bounds().get_height()).max(0.0);
            std_max.max(v_max)
        } else {
            std_max
        }
    }

    /// Reads the current vertical scroll offset of `node_id` from `app`'s scene tree.
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime.
    /// - `NodeId` - Scroll container handle.
    ///
    /// # Returns
    ///
    /// - `f32` - Current vertical scroll offset (`0.0` if missing).
    #[must_use]
    fn read_scroll_y(app: &App, node_id: NodeId) -> f32 {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(node_id)
                    .map(|scene_node: &SceneNode| {
                        scene_node.get_layout_box().get_scroll_offset().get_y()
                    })
                    .unwrap_or(0.0)
            },
            0.0,
        )
    }

    /// Resolves the visible on-screen rectangle of `inner_id` intersected with `outer_id` and viewport `vp`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime.
    /// - `NodeId` - Inner scroll container handle.
    /// - `NodeId` - Outer scroll container handle.
    /// - `Rect` - Logical viewport rectangle.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Visible clickable/scrollable target rectangle when on screen.
    #[must_use]
    fn visible_node_probe_rect(
        app: &App,
        inner_id: NodeId,
        outer_id: NodeId,
        rect_bounds: Rect,
    ) -> Option<Rect> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let inner_r: Rect = tree.node_screen_bounds(inner_id)?;
                let outer_r: Rect = tree.node_screen_bounds(outer_id)?;
                inner_r.intersect(outer_r)?.intersect(rect_bounds)
            },
            None,
        )
    }

    /// Computes a deterministic 64-bit FNV-1a digest over `bytes`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Input byte slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic FNV-1a hash.
    #[must_use]
    fn fnv1a_bytes(bytes: &[u8]) -> u64 {
        let mut hash: u64 = ANOMALY_FNV1A_OFFSET_BASIS;
        for &byte in bytes {
            hash ^= byte as u64;
            hash = hash.wrapping_mul(ANOMALY_FNV1A_PRIME);
        }
        hash
    }

    /// Counts how many RGBA8 pixels differ between `before` and `after`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Baseline RGBA8 pixel buffer.
    /// - `&[u8]` - Post-action RGBA8 pixel buffer.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of differing pixels.
    #[must_use]
    fn count_changed_rgba_pixels(before: &[u8], after: &[u8]) -> usize {
        if before.len() != after.len() {
            return before.len().max(after.len()) / 4;
        }
        let mut changed: usize = 0;
        for (lhs, rhs) in before
            .as_chunks::<4>()
            .0
            .iter()
            .zip(after.as_chunks::<4>().0.iter())
        {
            if lhs != rhs {
                changed = changed.saturating_add(1);
            }
        }
        changed
    }

    /// Truncates a text label to at most 40 chars for concise diagnostic output.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 text.
    ///
    /// # Returns
    ///
    /// - `String` - Concise preview string.
    #[must_use]
    fn truncate_preview(text: &str) -> String {
        let trimmed: &str = text.trim();
        let mut out: String = String::new();
        for (idx, ch) in trimmed.chars().enumerate() {
            if idx >= 40 {
                out.push_str("...");
                break;
            }
            out.push(ch);
        }
        out
    }

    /// Computes the maximum horizontal scroll travel of `node` in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Scrollable scene node reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Maximum horizontal scroll travel (`>= 0.0`).
    #[must_use]
    fn node_max_scroll_x(node: &SceneNode) -> f32 {
        let layout_box: LayoutBox = node.get_layout_box();
        (layout_box.get_content_size().get_width() - layout_box.get_content_bounds().get_width())
            .max(0.0)
    }

    /// Returns whether `root` or any visible direct/nested child renders a `NodeKind::Canvas` (such as a chart viewport).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Subtree root handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a visible canvas node exists inside `root`.
    #[must_use]
    fn subtree_has_visible_canvas(tree: &SceneTree, root: NodeId) -> bool {
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(cur) = stack.pop() {
            let Some(item_count) = tree.get_node(cur) else {
                continue;
            };
            let lay: LayoutStyle = item_count.style_ref().get_layout();
            let pnt: PaintStyle = item_count.style_ref().get_paint();
            if lay.get_display() == Display::None || pnt.get_opacity() <= 0.0 {
                continue;
            }
            if matches!(item_count.get_kind(), NodeKind::Canvas(_)) {
                return true;
            }
            for cid in tree.children_iter(cur) {
                stack.push(cid);
            }
        }
        false
    }

    /// Flags compact widget containers whose direct visible `ScrollView` children expose competing scroll regions simultaneously.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Enclosing non-scroll widget container.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings vector.
    fn check_sibling_dual_scroll_regions(
        tree: &SceneTree,
        parent_id: NodeId,
        scroll_off: Point,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let mut scrollers: Vec<(u32, Rect, f32, f32, bool)> = Vec::new();
        for cid in tree.children_iter(parent_id) {
            let Some(cn) = tree.get_node(cid) else {
                continue;
            };
            let lay: LayoutStyle = cn.style_ref().get_layout();
            let pnt: PaintStyle = cn.style_ref().get_paint();
            if lay.get_display() == Display::None
                || lay.get_position() != Position::Relative
                || pnt.get_opacity() <= 0.0
            {
                continue;
            }
            let is_sv: bool = matches!(cn.get_kind(), NodeKind::ScrollView)
                || lay.get_overflow() == Overflow::Scroll;
            if !is_sv {
                continue;
            }
            let raw: Rect = cn.get_layout_box().get_bounds();
            let screen: Rect = Rect::new(
                raw.get_x() - scroll_off.get_x(),
                raw.get_y() - scroll_off.get_y(),
                raw.get_width(),
                raw.get_height(),
            );
            if screen.get_width() <= 1.0 || screen.get_height() <= 1.0 {
                continue;
            }
            scrollers.push((
                cid.get_index(),
                screen,
                Self::node_max_scroll_x(cn),
                Self::node_max_scroll_y(cn),
                Self::subtree_has_visible_canvas(tree, cid),
            ));
        }
        if scrollers.len() < 2 {
            return;
        }
        for item_index in 0..scrollers.len() {
            for inner_index in (item_index + 1)..scrollers.len() {
                let (id_a, rect_a, mx_a, my_a, canvas_a): (u32, Rect, f32, f32, bool) =
                    scrollers[item_index];
                let (id_b, rect_b, mx_b, my_b, canvas_b): (u32, Rect, f32, f32, bool) =
                    scrollers[inner_index];
                let x_overlap: f32 =
                    rect_a.right().min(rect_b.right()) - rect_a.get_x().max(rect_b.get_x());
                if x_overlap <= 8.0 {
                    continue;
                }
                let both_v_scroll: bool =
                    my_a > ANOMALY_SCROLL_MOVED_EPS && my_b > ANOMALY_SCROLL_MOVED_EPS;
                let canvas_plus_sibling_scroll: bool = (canvas_a
                    && (mx_a > ANOMALY_SCROLL_MOVED_EPS
                        || my_a > ANOMALY_SCROLL_MOVED_EPS
                        || my_b > ANOMALY_SCROLL_MOVED_EPS))
                    || (canvas_b
                        && (mx_b > ANOMALY_SCROLL_MOVED_EPS
                            || my_b > ANOMALY_SCROLL_MOVED_EPS
                            || my_a > ANOMALY_SCROLL_MOVED_EPS));
                if both_v_scroll || canvas_plus_sibling_scroll {
                    findings.push(UiAnomalyFinding::new(
                        UiAnomalyRule::DualScrollRegion,
                        UiAnomalySeverity::Error,
                        Some(id_b),
                        Some(id_a),
                        AiRect::from_rect(rect_b),
                        format!(
                            "Widget #{} simultaneously displays two ScrollView regions (#{} and #{})",
                            parent_id.get_index(),
                            id_a,
                            id_b
                        ),
                    ));
                }
            }
        }
    }
}
