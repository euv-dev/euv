use super::*;

/// Machine-readable rule codes for `UiAnomalyRule`.
impl UiAnomalyRule {
    /// Complete ordered catalog of all UI anomaly rules.
    pub const ALL: [Self; 24] = [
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
        Self::StaleGhostPixels,
        Self::OrphanInputActionButton,
        Self::InteriorBlankVoid,
        Self::FullscreenStateParity,
        Self::ExcessiveBackdropBlur,
        Self::OccludedInteractiveControl,
        Self::ContinuousDirtyFrames,
        Self::ScrollbarAlignmentDrift,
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
            Self::StaleGhostPixels => RULE_CODE_STALE_GHOST_PIXELS,
            Self::OrphanInputActionButton => RULE_CODE_ORPHAN_INPUT_ACTION_BUTTON,
            Self::InteriorBlankVoid => RULE_CODE_INTERIOR_BLANK_VOID,
            Self::FullscreenStateParity => RULE_CODE_FULLSCREEN_STATE_PARITY,
            Self::ExcessiveBackdropBlur => RULE_CODE_EXCESSIVE_BACKDROP_BLUR,
            Self::OccludedInteractiveControl => RULE_CODE_OCCLUDED_INTERACTIVE_CONTROL,
            Self::ContinuousDirtyFrames => RULE_CODE_CONTINUOUS_DIRTY_FRAMES,
            Self::ScrollbarAlignmentDrift => RULE_CODE_SCROLLBAR_ALIGNMENT_DRIFT,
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
            max_interior_blank_void: ANOMALY_DEFAULT_MAX_INTERIOR_BLANK_VOID,
            min_interior_void_ratio: ANOMALY_DEFAULT_MIN_INTERIOR_VOID_RATIO,
            max_orphan_input_button_gap: ANOMALY_DEFAULT_MAX_ORPHAN_INPUT_BTN_GAP,
            ghost_channel_tolerance: ANOMALY_DEFAULT_GHOST_CHANNEL_TOLERANCE,
            max_portal_blur_area_ratio: ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO,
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
            check_stale_ghost_pixels: false,
            check_orphan_input_action_button: true,
            check_interior_blank_void: true,
            check_fullscreen_state_parity: true,
            check_excessive_backdrop_blur: true,
            check_occluded_interactive_control: true,
            check_continuous_dirty_frames: true,
            check_scrollbar_alignment_drift: true,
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
        let _: &mut Self = config_spec
            .set_fail_on_warnings(true)
            .set_check_excessive_blank_void(true)
            .set_check_orphan_input_action_button(true)
            .set_check_interior_blank_void(true);
        config_spec
    }
}

/// Optional node-index accessor for `GhostDiffRegion`.
impl GhostDiffRegion {
    /// Returns the optional originating scene node index for this inspected region.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - Originating node arena index if tied to a node.
    #[must_use]
    pub fn node_index(&self) -> Option<u32> {
        let Self { node_index, .. } = self;
        *node_index
    }
}

/// Convenience predicates for `GhostPixelDiffReport`.
impl GhostPixelDiffReport {
    /// Returns `true` when zero mismatched pixels and zero `StaleGhostPixels` findings occurred.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the live framebuffer matched the fresh reference within tolerance.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.get_total_mismatched_pixels() == 0 && self.get_findings().is_empty()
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
    /// Resolves the logical viewport size and merged window/signal safe-area insets for `app`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active application runtime.
    ///
    /// # Returns
    ///
    /// - `(Size, SafeAreaInsets)` - Logical viewport size paired with effective safe-area insets.
    #[must_use]
    pub(crate) fn effective_viewport_and_safe_area(app: &App) -> (Size, SafeAreaInsets) {
        let ws: WindowState = app.get_window_state();
        let viewport: Size = Size::new(ws.get_logical_width(), ws.get_logical_height());
        let ws_sa: SafeAreaInsets = ws.get_safe_area();
        let sig_sa: SafeAreaInsets = app.get_context().safe_area();
        let safe_area: SafeAreaInsets = SafeAreaInsets::new(
            ws_sa.get_top().max(sig_sa.get_top()),
            ws_sa.get_right().max(sig_sa.get_right()),
            ws_sa.get_bottom().max(sig_sa.get_bottom()),
            ws_sa.get_left().max(sig_sa.get_left()),
        );
        (viewport, safe_area)
    }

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
        let (viewport, safe_area): (Size, SafeAreaInsets) =
            Self::effective_viewport_and_safe_area(app);
        let clear_color: Color = app.get_config().get_clear_color();
        let frame_id: u64 = app.get_renderer().get_frame_index();
        let use_native: bool = app.uses_native_text_metrics();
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
        if config.get_check_fullscreen_state_parity() {
            let fs_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
                |tree: &SceneTree| Self::audit_fullscreen_state_parity(app, tree, viewport),
                Vec::new(),
            );
            findings.extend(fs_findings);
        }
        if config.get_check_display_list_z_order()
            || config.get_check_painted_text_overlap()
            || config.get_check_text_native_box_overflow()
            || config.get_check_excessive_backdrop_blur()
            || config.get_check_scrollbar_alignment_drift()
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
                    if config.get_check_excessive_backdrop_blur() {
                        let excess_blur: Vec<UiAnomalyFinding> =
                            Self::audit_excessive_backdrop_blur(
                                draw_commands,
                                viewport,
                                config.get_max_portal_blur_area_ratio(),
                            );
                        findings.extend(excess_blur);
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
                    if config.get_check_scrollbar_alignment_drift()
                        && !Self::is_scrollbar_suppressed_platform(app.platform_kind())
                    {
                        let sb_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::audit_scrollbar_alignment(tree, draw_commands, viewport)
                            },
                            Vec::new(),
                        );
                        findings.extend(sb_findings);
                    }
                });
            }
        }
        if config.get_check_occluded_interactive_control() {
            let occluded_findings: Vec<UiAnomalyFinding> =
                Self::audit_occluded_portal_controls(app);
            findings.extend(occluded_findings);
        }
        if config.get_check_stale_ghost_pixels()
            && let Ok(ghost_report) =
                Self::audit_framebuffer_ghost_pixels(app, config.get_ghost_channel_tolerance())
        {
            findings.extend(ghost_report.findings);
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
            (AiSchemaProtocol::fnv1a_bytes_64(px), px.to_vec())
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
            (AiSchemaProtocol::fnv1a_bytes_64(px), diff)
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
        if let Some(shaped_w) =
            SystemFontInfo::measure_complex_shaped_line_width(line_text, style, scale, use_native)
        {
            return shaped_w;
        }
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
                }
                | DrawCommand::DashedLine {
                    from,
                    to,
                    color,
                    width,
                    ..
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
        if config.get_check_orphan_input_action_button() {
            let orphan_findings: Vec<UiAnomalyFinding> = Self::audit_orphan_input_action_buttons(
                tree,
                config.get_max_orphan_input_button_gap(),
            );
            findings.extend(orphan_findings);
        }
        if config.get_check_interior_blank_void() {
            let interior_findings: Vec<UiAnomalyFinding> = Self::audit_interior_blank_voids(
                tree,
                base_bg,
                config.get_max_interior_blank_void(),
                config.get_min_interior_void_ratio(),
            );
            findings.extend(interior_findings);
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
            DrawCommand::RadialGradientRect { rect, gradient, .. }
                if gradient
                    .get_inner_color()
                    .get_alpha()
                    .max(gradient.get_outer_color().get_alpha())
                    >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                Some((*rect, CMD_LABEL_RADIAL_GRADIENT_RECT))
            }
            DrawCommand::ConicGradientRect { rect, gradient, .. }
                if gradient
                    .get_start_color()
                    .get_alpha()
                    .max(gradient.get_end_color().get_alpha())
                    >= ANOMALY_OPAQUE_FILL_ALPHA =>
            {
                Some((*rect, CMD_LABEL_CONIC_GRADIENT_RECT))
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
            }
            | DrawCommand::DashedLine {
                from,
                to,
                color,
                width,
                ..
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

    /// Renders a fresh full-redraw software reference `Framebuffer` from `app`'s current `SceneTree` bypassing incremental fragment caches and prior frame pixels.
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime after layout/render.
    ///
    /// # Returns
    ///
    /// - `Option<Framebuffer>` - Freshly rasterized RGBA8 framebuffer matching `app`'s physical backing size, or `None` when dimensions are zero or scene read fails.
    #[must_use]
    pub fn render_fresh_reference_framebuffer(app: &App) -> Option<Framebuffer> {
        let ws: WindowState = app.get_window_state();
        let (phys_w, phys_h): (u32, u32) = match app.get_renderer().framebuffer() {
            Some(fb) if fb.get_width() > 0 && fb.get_height() > 0 => {
                (fb.get_width(), fb.get_height())
            }
            _ => (ws.get_physical_width(), ws.get_physical_height()),
        };
        if phys_w == 0 || phys_h == 0 {
            return None;
        }
        let scale: f32 = ws.get_scale_factor();
        let safe_scale: f32 = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let viewport: Size = Size::new(ws.get_logical_width(), ws.get_logical_height());
        let clear_color: Color = app.get_config().get_clear_color();
        let use_native: bool = app.uses_native_text_metrics();
        let mut sw_cfg: RenderConfig = app.get_renderer().get_config();
        let _: &mut RenderConfig = sw_cfg
            .set_mode(RenderMode::Software)
            .set_direct_gpu_present(false);
        let font_provider: NativeSystemFont = app
            .get_renderer()
            .get_font_service()
            .get_font_provider()
            .clone();
        SystemFontInfo::with_native_text_metrics(use_native, safe_scale, || {
            let dl_opt: Option<DisplayList> = app.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut dl: DisplayList = DisplayList::default();
                    PaintPass::build(tree, viewport, safe_scale, clear_color, &mut dl);
                    Some(dl)
                },
                None,
            );
            let dl: DisplayList = dl_opt?;
            let mut sw: SoftwareRenderer =
                SoftwareRenderer::with_font_provider(phys_w, phys_h, sw_cfg, font_provider);
            let (_, _): (usize, usize) =
                sw.render_with_physical_size(&dl, DamageRegion::full(), Some((phys_w, phys_h)));
            Some(sw.get_framebuffer().clone())
        })
    }

    /// Collects visible logical screen rectangles for all `Text` and `Input` nodes in `app`.
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime to inspect.
    ///
    /// # Returns
    ///
    /// - `Vec<(Option<u32>, String, Rect)>` - Tuple `(node_index, label_preview, screen_rect)` entries.
    #[must_use]
    pub(crate) fn collect_text_watch_rects(app: &App) -> Vec<(Option<u32>, String, Rect)> {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<(Option<u32>, String, Rect)> = Vec::new();
                Self::collect_text_watch_rects_node(
                    tree,
                    tree.get_root(),
                    Point::new(0.0, 0.0),
                    &mut out,
                );
                out
            },
            Vec::new(),
        )
    }

    /// Recursively gathers visible `Text` and `Input` screen rectangles for ghost-pixel inspection.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current scene node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `&mut Vec<(Option<u32>, String, Rect)>` - Output list of watched rectangles.
    fn collect_text_watch_rects_node(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        out: &mut Vec<(Option<u32>, String, Rect)>,
    ) {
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
        if screen.get_width() > 0.0 && screen.get_height() > 0.0 {
            match node.get_kind() {
                NodeKind::Text(content) => {
                    out.push((
                        Some(node_id.get_index()),
                        Self::truncate_preview(content),
                        screen,
                    ));
                }
                NodeKind::Input(input_state) => {
                    let preview: String = if input_state.get_password() {
                        AI_SCHEMA_REDACTED_VALUE.to_string()
                    } else {
                        Self::truncate_preview(input_state.get_value())
                    };
                    out.push((Some(node_id.get_index()), preview, screen));
                }
                _ => {}
            }
        }
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        for child_id in tree.children_iter(node_id) {
            Self::collect_text_watch_rects_node(tree, child_id, child_scroll, out);
        }
    }

    /// Computes `(mismatched_pixels, stale_from_before_pixels, max_channel_delta)` over physical pixel bounds `[x0..x1, y0..y1)`.
    ///
    /// # Arguments
    ///
    /// - `Option<&[u8]>` - Optional pre-update RGBA8 pixel slice.
    /// - `&[u8]` - Actual post-update RGBA8 pixel slice.
    /// - `&[u8]` - Expected fresh-reference RGBA8 pixel slice.
    /// - `(u32, u32, u32, u32, u32)` - Tuple `(stride_w, x0, y0, x1, y1)` clamped to framebuffer bounds.
    /// - `u8` - Maximum allowed per-channel absolute difference.
    ///
    /// # Returns
    ///
    /// - `(usize, usize, u8)` - Tuple `(mismatched_pixels, stale_from_before_pixels, max_channel_delta)`.
    #[must_use]
    fn diff_rgba_physical_rect(
        before: Option<&[u8]>,
        actual: &[u8],
        expected: &[u8],
        span: (u32, u32, u32, u32, u32),
        channel_tolerance: u8,
    ) -> (usize, usize, u8) {
        let (stride_w, x0, y0, x1, y1): (u32, u32, u32, u32, u32) = span;
        let mut mismatched: usize = 0;
        let mut stale: usize = 0;
        let mut max_delta: u8 = 0;
        let has_before: bool = before
            .map(|buf: &[u8]| buf.len() == actual.len())
            .unwrap_or(false);
        let before_slice: &[u8] = if has_before {
            before.unwrap_or(&[])
        } else {
            &[]
        };
        let row_stride: usize = (stride_w as usize).saturating_mul(4);
        for py in y0..y1 {
            let row_off: usize = (py as usize).saturating_mul(row_stride);
            for px in x0..x1 {
                let off: usize = row_off.saturating_add((px as usize).saturating_mul(4));
                if off + 4 > actual.len() || off + 4 > expected.len() {
                    continue;
                }
                let d0: u8 = actual[off].abs_diff(expected[off]);
                let d1: u8 = actual[off + 1].abs_diff(expected[off + 1]);
                let d2: u8 = actual[off + 2].abs_diff(expected[off + 2]);
                let d3: u8 = actual[off + 3].abs_diff(expected[off + 3]);
                let delta: u8 = d0.max(d1).max(d2).max(d3);
                if delta > max_delta {
                    max_delta = delta;
                }
                if delta > channel_tolerance {
                    mismatched = mismatched.saturating_add(1);
                    if has_before {
                        let b0: u8 = actual[off].abs_diff(before_slice[off]);
                        let b1: u8 = actual[off + 1].abs_diff(before_slice[off + 1]);
                        let b2: u8 = actual[off + 2].abs_diff(before_slice[off + 2]);
                        let b3: u8 = actual[off + 3].abs_diff(before_slice[off + 3]);
                        let before_delta: u8 = b0.max(b1).max(b2).max(b3);
                        if before_delta <= channel_tolerance || before_delta < delta {
                            stale = stale.saturating_add(1);
                        }
                    }
                }
            }
        }
        (mismatched, stale, max_delta)
    }

    /// Compares `actual` against a fresh `expected` framebuffer across `watch_rects` and the full surface to detect stale ghost pixels.
    ///
    /// # Arguments
    ///
    /// - `Option<&Framebuffer>` - Optional pre-update framebuffer used to prove mismatched pixels retained prior ink.
    /// - `&Framebuffer` - Live rendered framebuffer under verification.
    /// - `&Framebuffer` - Expected fresh full-redraw reference framebuffer.
    /// - `&[(Option<u32>, String, Rect)]` - Watched logical `(node_index, label, bounds)` rectangles.
    /// - `(f32, u8, u64)` - Tuple `(scale_factor, channel_tolerance, frame_id)`.
    ///
    /// # Returns
    ///
    /// - `GhostPixelDiffReport` - Per-region and full-frame ghost-pixel diagnostic report.
    #[must_use]
    pub fn compare_framebuffers_for_ghost_pixels(
        before: Option<&Framebuffer>,
        actual: &Framebuffer,
        expected: &Framebuffer,
        watch_rects: &[(Option<u32>, String, Rect)],
        opts: (f32, u8, u64),
    ) -> GhostPixelDiffReport {
        let (raw_scale, channel_tolerance, frame_id): (f32, u8, u64) = opts;
        let scale: f32 = if raw_scale.is_finite() && raw_scale > 0.0 {
            raw_scale
        } else {
            1.0
        };
        let aw: u32 = actual.get_width();
        let ah: u32 = actual.get_height();
        let ew: u32 = expected.get_width();
        let eh: u32 = expected.get_height();
        let mut regions: Vec<GhostDiffRegion> = Vec::new();
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        if aw != ew || ah != eh {
            let total_px: usize = (aw.max(ew) as usize).saturating_mul(ah.max(eh) as usize);
            let bounds: AiRect = AiRect::new(
                0.0,
                0.0,
                (aw.max(ew) as f32) / scale,
                (ah.max(eh) as f32) / scale,
            );
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::StaleGhostPixels,
                UiAnomalySeverity::Error,
                None,
                None,
                bounds,
                format!(
                    "Framebuffer dimensions diverged from fresh reference: actual={aw}x{ah} expected={ew}x{eh}"
                ),
            ));
            return GhostPixelDiffReport {
                frame_id,
                physical_width: aw,
                physical_height: ah,
                scale_factor: scale,
                inspected_rects: watch_rects.len(),
                total_mismatched_pixels: total_px,
                total_stale_pixels: 0,
                max_channel_delta: u8::MAX,
                regions,
                findings,
            };
        }
        let before_px: Option<&[u8]> = before.and_then(|fb: &Framebuffer| {
            if fb.get_width() == aw && fb.get_height() == ah {
                Some(fb.get_pixels().as_slice())
            } else {
                None
            }
        });
        let actual_px: &[u8] = actual.get_pixels().as_slice();
        let expected_px: &[u8] = expected.get_pixels().as_slice();
        let mut flagged_region_diff: bool = false;
        for (node_idx, label, rect) in watch_rects.iter() {
            let pad: f32 = 2.0;
            let x0: u32 = (((rect.get_x() - pad) * scale).floor().max(0.0) as u32).min(aw);
            let y0: u32 = (((rect.get_y() - pad) * scale).floor().max(0.0) as u32).min(ah);
            let x1: u32 = (((rect.right() + pad) * scale).ceil().max(0.0) as u32).min(aw);
            let y1: u32 = (((rect.bottom() + pad) * scale).ceil().max(0.0) as u32).min(ah);
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let (mismatched, stale, max_delta): (usize, usize, u8) = Self::diff_rgba_physical_rect(
                before_px,
                actual_px,
                expected_px,
                (aw, x0, y0, x1, y1),
                channel_tolerance,
            );
            let ai_rect: AiRect = AiRect::from_rect(*rect);
            if mismatched > 0 {
                flagged_region_diff = true;
                regions.push(GhostDiffRegion::new(
                    *node_idx,
                    label.clone(),
                    ai_rect,
                    mismatched,
                    stale,
                    max_delta,
                ));
                findings.push(UiAnomalyFinding::new(
                    UiAnomalyRule::StaleGhostPixels,
                    UiAnomalySeverity::Error,
                    *node_idx,
                    None,
                    ai_rect,
                    format!(
                        "Stale/ghost pixels detected in region '{}': mismatched_pixels={mismatched} stale_from_before={stale} max_channel_delta={max_delta} (tol={channel_tolerance})",
                        label
                    ),
                ));
            }
        }
        let (full_mismatched, full_stale, full_max_delta): (usize, usize, u8) =
            Self::diff_rgba_physical_rect(
                before_px,
                actual_px,
                expected_px,
                (aw, 0, 0, aw, ah),
                channel_tolerance,
            );
        if full_mismatched > 0 && !flagged_region_diff {
            let full_bounds: AiRect =
                AiRect::new(0.0, 0.0, (aw as f32) / scale, (ah as f32) / scale);
            regions.push(GhostDiffRegion::new(
                None,
                ANOMALY_GHOST_FULL_VIEWPORT_LABEL.to_string(),
                full_bounds,
                full_mismatched,
                full_stale,
                full_max_delta,
            ));
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::StaleGhostPixels,
                UiAnomalySeverity::Error,
                None,
                None,
                full_bounds,
                format!(
                    "Stale/ghost pixels detected outside watched text rects: mismatched_pixels={full_mismatched} stale_from_before={full_stale} max_channel_delta={full_max_delta} (tol={channel_tolerance})"
                ),
            ));
        }
        GhostPixelDiffReport {
            frame_id,
            physical_width: aw,
            physical_height: ah,
            scale_factor: scale,
            inspected_rects: watch_rects.len(),
            total_mismatched_pixels: full_mismatched,
            total_stale_pixels: full_stale,
            max_channel_delta: full_max_delta,
            regions,
            findings,
        }
    }

    /// Compares `app`'s current software/readback framebuffer against a fresh full-redraw reference framebuffer.
    ///
    /// # Arguments
    ///
    /// - `&App` - Application runtime after rendering.
    /// - `u8` - Maximum allowed per-channel RGBA8 difference.
    ///
    /// # Returns
    ///
    /// - `Result<GhostPixelDiffReport, AutomationError>` - Ghost-pixel diff report or runtime error when no framebuffer is attached.
    pub fn audit_framebuffer_ghost_pixels(
        app: &App,
        channel_tolerance: u8,
    ) -> Result<GhostPixelDiffReport, AutomationError> {
        let Some(actual) = app.get_renderer().framebuffer() else {
            return Err(AutomationError::RuntimeError(
                ERR_NO_FRAMEBUFFER.to_string(),
            ));
        };
        let Some(expected) = Self::render_fresh_reference_framebuffer(app) else {
            return Err(AutomationError::RuntimeError(
                ERR_NO_FRAMEBUFFER.to_string(),
            ));
        };
        let watch_rects: Vec<(Option<u32>, String, Rect)> = Self::collect_text_watch_rects(app);
        let scale: f32 = app.get_window_state().get_scale_factor();
        let frame_id: u64 = app.get_renderer().get_frame_index();
        Ok(Self::compare_framebuffers_for_ghost_pixels(
            None,
            actual,
            &expected,
            &watch_rects,
            (scale, channel_tolerance, frame_id),
        ))
    }

    /// Snapshots pre-update text bounds and framebuffer, runs `mutate`, steps one frame, and verifies zero stale ghost pixels remain relative to a fresh full redraw.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Mutable application runtime with a software/readback framebuffer.
    /// - `u8` - Maximum allowed per-channel RGBA8 difference.
    /// - `MutateFn` - Closure updating reactive state or scene content.
    ///
    /// # Returns
    ///
    /// - `Result<GhostPixelDiffReport, AutomationError>` - Diff report inspecting union of pre- and post-update text rects plus full viewport.
    pub fn audit_update_no_ghost_pixels<MutateFn>(
        app: &mut App,
        channel_tolerance: u8,
        mutate: MutateFn,
    ) -> Result<GhostPixelDiffReport, AutomationError>
    where
        MutateFn: FnOnce(&mut App),
    {
        let Some(before_fb) = app.get_renderer().framebuffer().cloned() else {
            return Err(AutomationError::RuntimeError(
                ERR_NO_FRAMEBUFFER.to_string(),
            ));
        };
        let mut watch_rects: Vec<(Option<u32>, String, Rect)> = Self::collect_text_watch_rects(app);
        mutate(app);
        let _: FrameStats = app
            .step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        let Some(after_fb) = app.get_renderer().framebuffer().cloned() else {
            return Err(AutomationError::RuntimeError(
                ERR_NO_FRAMEBUFFER.to_string(),
            ));
        };
        let Some(expected_fb) = Self::render_fresh_reference_framebuffer(app) else {
            return Err(AutomationError::RuntimeError(
                ERR_NO_FRAMEBUFFER.to_string(),
            ));
        };
        let after_rects: Vec<(Option<u32>, String, Rect)> = Self::collect_text_watch_rects(app);
        for (node_idx, label, rect) in after_rects.into_iter() {
            let duplicate: bool =
                watch_rects
                    .iter()
                    .any(|(prev_idx, _, prev_rect): &(Option<u32>, String, Rect)| {
                        *prev_idx == node_idx
                            && (prev_rect.get_x() - rect.get_x()).abs() <= 0.5
                            && (prev_rect.get_y() - rect.get_y()).abs() <= 0.5
                            && (prev_rect.get_width() - rect.get_width()).abs() <= 0.5
                            && (prev_rect.get_height() - rect.get_height()).abs() <= 0.5
                    });
            if !duplicate {
                watch_rects.push((node_idx, label, rect));
            }
        }
        let scale: f32 = app.get_window_state().get_scale_factor();
        let frame_id: u64 = app.get_renderer().get_frame_index();
        Ok(Self::compare_framebuffers_for_ghost_pixels(
            Some(&before_fb),
            &after_fb,
            &expected_fb,
            &watch_rects,
            (scale, channel_tolerance, frame_id),
        ))
    }

    /// Returns `true` when `node_id` is a single-line input control or compact single-line wrapper containing one.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate child node handle.
    /// - `Rect` - Screen-space bounding rectangle of `node_id`.
    /// - `usize` - Remaining recursion depth bound.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node_id` represents a single-line input control.
    #[must_use]
    fn is_single_line_input_control(
        tree: &SceneTree,
        node_id: NodeId,
        screen: Rect,
        depth: usize,
    ) -> bool {
        let Some(node) = tree.get_node(node_id) else {
            return false;
        };
        if screen.get_width() <= 0.0 || screen.get_height() <= 0.0 {
            return false;
        }
        match node.get_kind() {
            NodeKind::Input(input_state) => !input_state.get_multiline(),
            NodeKind::View if depth > 0 && screen.get_height() <= ANOMALY_ORPHAN_MAX_INPUT_H => {
                let mut found_input: usize = 0;
                for child_id in tree.children_iter(node_id) {
                    let Some(child) = tree.get_node(child_id) else {
                        continue;
                    };
                    let cb: Rect = child.get_layout_box().get_bounds();
                    if Self::is_single_line_input_control(tree, child_id, cb, depth - 1) {
                        found_input = found_input.saturating_add(1);
                    }
                }
                found_input == 1
            }
            _ => false,
        }
    }

    /// Returns `true` when `node_id` is a compact single action button eligible for inline input trailing-slot placement.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Candidate sibling node handle.
    /// - `Rect` - Screen-space bounding rectangle of `node_id`.
    /// - `usize` - Remaining wrapper depth bound.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether `node_id` represents a single compact action button.
    #[must_use]
    fn is_compact_action_button(
        tree: &SceneTree,
        node_id: NodeId,
        screen: Rect,
        depth: usize,
    ) -> bool {
        let Some(node) = tree.get_node(node_id) else {
            return false;
        };
        if screen.get_width() < 16.0
            || screen.get_height() < 16.0
            || screen.get_height() > ANOMALY_ORPHAN_MAX_BUTTON_H
        {
            return false;
        }
        if matches!(
            node.get_kind(),
            NodeKind::Input(_) | NodeKind::ScrollView | NodeKind::Portal | NodeKind::Fragment
        ) {
            return false;
        }
        if let Some(a11y) = node.a11y_props_ref() {
            match a11y.get_role() {
                A11yRole::Button => return true,
                A11yRole::Checkbox
                | A11yRole::Switch
                | A11yRole::Slider
                | A11yRole::TextInput
                | A11yRole::Link
                | A11yRole::Tab => return false,
                _ => {}
            }
        }
        let paint: &PaintStyle = node.style_ref().paint_ref();
        let clickable: bool = paint.get_cursor() == CursorIcon::Pointer
            || node
                .get_handlers()
                .handler_for(&EventKind::Click(Point::default()))
                .is_some();
        if clickable && matches!(node.get_kind(), NodeKind::View) {
            let mut inner_buttons: usize = 0;
            for cid in tree.children_iter(node_id) {
                if let Some(cn) = tree.get_node(cid)
                    && Self::is_interactive_node(cn)
                {
                    inner_buttons = inner_buttons.saturating_add(1);
                }
            }
            return inner_buttons == 0;
        }
        if depth > 0
            && matches!(node.get_kind(), NodeKind::View)
            && tree.child_count(node_id) == 1
            && let Some(only_child) = tree.first_child(node_id)
            && let Some(cn) = tree.get_node(only_child)
        {
            return Self::is_compact_action_button(
                tree,
                only_child,
                cn.get_layout_box().get_bounds(),
                depth - 1,
            );
        }
        false
    }

    /// Audits a laid-out `SceneTree` for wrapped or stacked orphan action buttons placed on a separate line directly below a single-line input.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `f32` - Maximum vertical gap in logical pixels between input bottom and button top.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - Detected `OrphanInputActionButton` findings.
    #[must_use]
    pub fn audit_orphan_input_action_buttons(
        tree: &SceneTree,
        max_gap_px: f32,
    ) -> Vec<UiAnomalyFinding> {
        let gap_limit: f32 = if max_gap_px.is_finite() && max_gap_px > 0.0 {
            max_gap_px
        } else {
            ANOMALY_DEFAULT_MAX_ORPHAN_INPUT_BTN_GAP
        };
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        Self::scan_orphan_input_buttons(
            tree,
            tree.get_root(),
            Point::new(0.0, 0.0),
            gap_limit,
            &mut findings,
        );
        findings
    }

    /// Recursively inspects sibling containers for action buttons dropped onto a line directly below a single-line input.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Container node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `f32` - Maximum vertical gap in logical pixels.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn scan_orphan_input_buttons(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        max_gap_px: f32,
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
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
        let eff_scroll: Point = if is_top {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        let is_row: bool = layout.get_display() == Display::Flex
            && matches!(
                layout.get_flex_direction(),
                FlexDirection::Row | FlexDirection::RowReverse
            );
        if tree.child_count(node_id) >= 2 {
            let mut visible_children: Vec<(NodeId, Rect, bool, bool)> = Vec::new();
            let mut input_count: usize = 0;
            for cid in tree.children_iter(node_id) {
                let Some(cn) = tree.get_node(cid) else {
                    continue;
                };
                let c_lay: LayoutStyle = cn.style_ref().get_layout();
                let c_paint: PaintStyle = cn.style_ref().get_paint();
                if c_lay.get_display() == Display::None
                    || c_paint.get_opacity() <= 0.0
                    || c_lay.get_position() != Position::Relative
                {
                    continue;
                }
                let raw: Rect = cn.get_layout_box().get_bounds();
                if raw.get_width() <= 0.0 || raw.get_height() <= 0.0 {
                    continue;
                }
                let screen: Rect = Rect::new(
                    raw.get_x() - child_scroll.get_x(),
                    raw.get_y() - child_scroll.get_y(),
                    raw.get_width(),
                    raw.get_height(),
                );
                let is_input: bool = Self::is_single_line_input_control(tree, cid, screen, 2);
                let is_any_input: bool = is_input || matches!(cn.get_kind(), NodeKind::Input(_));
                if is_any_input {
                    input_count = input_count.saturating_add(1);
                }
                let is_btn: bool =
                    !is_any_input && Self::is_compact_action_button(tree, cid, screen, 1);
                visible_children.push((cid, screen, is_input, is_btn));
            }
            if input_count > 0 && (is_row || input_count == 1) {
                for pair in visible_children.windows(2) {
                    let (inp_id, inp_rect, inp_ok, _): (NodeId, Rect, bool, bool) = pair[0];
                    let (btn_id, btn_rect, _, btn_ok): (NodeId, Rect, bool, bool) = pair[1];
                    if !inp_ok || !btn_ok {
                        continue;
                    }
                    let v_gap: f32 = btn_rect.get_y() - inp_rect.bottom();
                    let below_input: bool = v_gap >= -2.0 && v_gap <= max_gap_px;
                    let horiz_overlap: bool = btn_rect.right() > inp_rect.get_x() - 4.0
                        && btn_rect.get_x() < inp_rect.right() + 4.0;
                    let compact_width: bool = is_row || btn_rect.get_width() < 240.0;
                    if below_input && horiz_overlap && compact_width {
                        let parent_kind: &str = if is_row {
                            ANOMALY_CONTAINER_ROW
                        } else {
                            ANOMALY_CONTAINER_COLUMN
                        };
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::OrphanInputActionButton,
                            UiAnomalySeverity::Error,
                            Some(btn_id.get_index()),
                            Some(inp_id.get_index()),
                            AiRect::from_rect(btn_rect),
                            format!(
                                "Orphan action button #{} sits on a separate line {:.1}px directly below single-line input #{} inside {} container #{}; move it into the input's inline trailing slot",
                                btn_id.get_index(),
                                v_gap.max(0.0),
                                inp_id.get_index(),
                                parent_kind,
                                node_id.get_index()
                            ),
                        ));
                    }
                }
            }
        }
        for child_id in tree.children_iter(node_id) {
            Self::scan_orphan_input_buttons(tree, child_id, child_scroll, max_gap_px, findings);
        }
    }

    /// Collects vertical `[y0, y1]` intervals of visible leaf content descendants inside a card's inner rectangle.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current descendant node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `(f32, f32)` - Card inner vertical clamp `(inner_top, inner_bottom)`.
    /// - `Color` - Card effective background color used to ignore invisible same-color spacers.
    /// - `&mut Vec<(f32, f32)>` - Output interval buffer.
    fn collect_card_content_y_spans(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        inner_y: (f32, f32),
        card_bg: Color,
        spans: &mut Vec<(f32, f32)>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        let layout: LayoutStyle = node.style_ref().get_layout();
        let paint: PaintStyle = node.style_ref().get_paint();
        if layout.get_display() == Display::None
            || paint.get_opacity() <= 0.0
            || matches!(node.get_kind(), NodeKind::Portal)
            || layout.get_position() == Position::Fixed
        {
            return;
        }
        let layout_box: LayoutBox = node.get_layout_box();
        let raw: Rect = layout_box.get_bounds();
        let y0: f32 = raw.get_y() - scroll_offset.get_y();
        let y1: f32 = y0 + raw.get_height();
        let child_count: usize = tree.child_count(node_id);
        let is_leaf_content: bool = match node.get_kind() {
            NodeKind::Text(txt) => !txt.trim().is_empty(),
            NodeKind::Input(_) | NodeKind::Image(_) | NodeKind::Canvas(_) => true,
            NodeKind::View => {
                let border: Border = paint.get_border();
                child_count == 0
                    && ((border.get_width() > 0.0 && border.get_color().get_alpha() > 0)
                        || paint
                            .background_color()
                            .map(|col: Color| {
                                col.get_alpha() >= ANOMALY_INTERIOR_VOID_MIN_BG_ALPHA
                                    && Self::composite_node_background(
                                        &paint,
                                        paint.get_opacity(),
                                        card_bg,
                                    ) != card_bg
                            })
                            .unwrap_or(false))
            }
            _ => false,
        };
        if is_leaf_content && raw.get_width() > 0.0 && raw.get_height() > 0.0 {
            let cy0: f32 = y0.max(inner_y.0).min(inner_y.1);
            let cy1: f32 = y1.max(inner_y.0).min(inner_y.1);
            if cy1 > cy0 {
                spans.push((cy0, cy1));
            }
        }
        if child_count == 0 {
            return;
        }
        let child_scroll: Point = Point::new(
            scroll_offset.get_x() + layout_box.get_scroll_offset().get_x(),
            scroll_offset.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        for cid in tree.children_iter(node_id) {
            Self::collect_card_content_y_spans(tree, cid, child_scroll, inner_y, card_bg, spans);
        }
    }

    /// Returns `true` when `node` carries an accessibility role for a structural shell, overlay, list, or viewport container exempt from `InteriorBlankVoid`.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Candidate container node.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node role is exempt from card interior blank-void checks.
    #[must_use]
    fn is_exempt_interior_void_role(node: &SceneNode) -> bool {
        let Some(a11y) = node.a11y_props_ref() else {
            return false;
        };
        ANOMALY_INTERIOR_VOID_EXEMPT_ROLES.contains(&a11y.get_role())
    }

    /// Returns `true` when `node` itself is a scroll viewport, a large media `Image`/`Canvas` surface (excluding small icons), or a tall multiline `Input` editor.
    ///
    /// # Arguments
    ///
    /// - `&SceneNode` - Visible candidate node.
    /// - `Overflow` - Node overflow clipping policy.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the node itself is an exempt media, editor, or scroll surface.
    #[must_use]
    fn is_exempt_media_or_scroll_node(node: &SceneNode, overflow: Overflow) -> bool {
        let bounds: Rect = node.get_layout_box().get_bounds();
        let width: f32 = bounds.get_width();
        let height: f32 = bounds.get_height();
        let is_large_media: bool = width.min(height) >= ANOMALY_INTERIOR_VOID_MEDIA_MIN_SIDE
            && width.max(height) >= ANOMALY_INTERIOR_VOID_MEDIA_MAJOR_SIDE;
        match node.get_kind() {
            NodeKind::ScrollView => true,
            NodeKind::Canvas(_) | NodeKind::Image(_) => is_large_media,
            NodeKind::Input(input_state) => {
                input_state.get_multiline() && height >= ANOMALY_INTERIOR_VOID_EDITOR_MIN_H
            }
            _ => overflow == Overflow::Scroll,
        }
    }

    /// Returns `true` when `root` contains a visible scroll viewport, a large media `Image`/`Canvas` surface (excluding small icons), or a tall multiline `Input` editor.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Card node handle whose descendants are inspected.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a dynamic media, editor, or scroll surface fills or manages this subtree.
    #[must_use]
    fn subtree_has_media_or_scroll(tree: &SceneTree, root: NodeId) -> bool {
        let mut stack: Vec<NodeId> = tree.children_iter(root).collect();
        while let Some(cid) = stack.pop() {
            let Some(node) = tree.get_node(cid) else {
                continue;
            };
            let layout: LayoutStyle = node.style_ref().get_layout();
            if layout.get_display() == Display::None
                || node.style_ref().get_paint().get_opacity() <= 0.0
            {
                continue;
            }
            if Self::is_exempt_media_or_scroll_node(node, layout.get_overflow()) {
                return true;
            }
            stack.extend(tree.children_iter(cid));
        }
        false
    }

    /// Returns `true` when `row_pair.1` shares an auto-height horizontal flex row (`row_pair.0`) with at least one other same-height sibling whose own content or media fills the row height.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `(NodeId, NodeId)` - Enclosing auto-height row container and the card's direct row item `(row_id, item_id)`.
    /// - `f32` - Candidate card laid-out outer height in logical pixels.
    /// - `Color` - Effective background color of the enclosing row container.
    /// - `(f32, f32)` - Thresholds `(max_void_px, min_ratio)`.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a filled horizontal sibling explains the card's stretched trailing height.
    #[must_use]
    fn is_stretched_by_filled_row_sibling(
        tree: &SceneTree,
        row_pair: (NodeId, NodeId),
        card_h: f32,
        row_bg: Color,
        thresholds: (f32, f32),
    ) -> bool {
        let (row_id, item_id): (NodeId, NodeId) = row_pair;
        let (max_void_px, min_ratio): (f32, f32) = thresholds;
        let Some(item_node) = tree.get_node(item_id) else {
            return false;
        };
        let item_raw: Rect = item_node.get_layout_box().get_bounds();
        if (item_raw.get_height() - card_h).abs() > ANOMALY_INTERIOR_VOID_ROW_ALIGN_TOL {
            return false;
        }
        for sib_id in tree.children_iter(row_id) {
            if sib_id == item_id {
                continue;
            }
            let Some(sib_node) = tree.get_node(sib_id) else {
                continue;
            };
            let sib_layout: LayoutStyle = sib_node.style_ref().get_layout();
            let sib_paint: PaintStyle = sib_node.style_ref().get_paint();
            let sib_pos: Position = sib_layout.get_position();
            if sib_layout.get_display() == Display::None
                || sib_paint.get_opacity() <= 0.0
                || matches!(sib_node.get_kind(), NodeKind::Portal)
                || sib_pos == Position::Fixed
                || sib_pos == Position::Absolute
            {
                continue;
            }
            let sib_raw: Rect = sib_node.get_layout_box().get_bounds();
            let sib_h: f32 = sib_raw.get_height();
            if sib_raw.get_width() <= 0.0
                || sib_h < item_raw.get_height() - ANOMALY_INTERIOR_VOID_ROW_ALIGN_TOL
                || (sib_raw.get_y() - item_raw.get_y()).abs() > ANOMALY_INTERIOR_VOID_ROW_ALIGN_TOL
            {
                continue;
            }
            if Self::is_exempt_media_or_scroll_node(sib_node, sib_layout.get_overflow())
                || Self::subtree_has_media_or_scroll(tree, sib_id)
            {
                return true;
            }
            let sib_bg: Color =
                Self::composite_node_background(&sib_paint, sib_paint.get_opacity(), row_bg);
            let sib_top: f32 = sib_raw.get_y();
            let sib_bottom: f32 = sib_top + sib_h;
            let mut sib_spans: Vec<(f32, f32)> = Vec::new();
            for cid in tree.children_iter(sib_id) {
                Self::collect_card_content_y_spans(
                    tree,
                    cid,
                    Point::new(0.0, 0.0),
                    (sib_top, sib_bottom),
                    sib_bg,
                    &mut sib_spans,
                );
            }
            if sib_spans.is_empty() {
                continue;
            }
            let sib_max_y: f32 = sib_spans
                .iter()
                .map(|span: &(f32, f32)| span.1)
                .fold(sib_top, f32::max);
            let sib_trail: f32 = (sib_bottom - sib_max_y).max(0.0);
            if sib_trail <= max_void_px || sib_trail < sib_h * min_ratio {
                return true;
            }
        }
        false
    }

    /// Audits a laid-out `SceneTree` for large unexplained interior vertical blank voids inside styled container cards.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `Color` - Opaque surface clear color for ancestor background compositing.
    /// - `f32` - Maximum allowed empty vertical interior gap in logical pixels.
    /// - `f32` - Minimum fraction of card inner height occupied by the gap before flagging.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - Detected `InteriorBlankVoid` findings.
    #[must_use]
    pub fn audit_interior_blank_voids(
        tree: &SceneTree,
        base_bg: Color,
        max_void_px: f32,
        min_ratio: f32,
    ) -> Vec<UiAnomalyFinding> {
        let void_limit: f32 = if max_void_px.is_finite() && max_void_px > 0.0 {
            max_void_px
        } else {
            ANOMALY_DEFAULT_MAX_INTERIOR_BLANK_VOID
        };
        let ratio_limit: f32 = if min_ratio.is_finite() && min_ratio > 0.0 && min_ratio <= 1.0 {
            min_ratio
        } else {
            ANOMALY_DEFAULT_MIN_INTERIOR_VOID_RATIO
        };
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        Self::scan_interior_blank_voids(
            tree,
            tree.get_root(),
            Point::new(0.0, 0.0),
            base_bg,
            None,
            (void_limit, ratio_limit),
            &mut findings,
        );
        findings
    }

    /// Recursively evaluates styled card nodes for oversized leading, between-item, or trailing vertical blank voids.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current scene node handle.
    /// - `Point` - Accumulated ancestor scroll offset.
    /// - `Color` - Effective inherited background color.
    /// - `Option<(NodeId, NodeId, Color)>` - Enclosing auto-height horizontal row context `(row_id, item_id, row_bg)`.
    /// - `(f32, f32)` - Thresholds `(max_void_px, min_ratio)`.
    /// - `&mut Vec<UiAnomalyFinding>` - Output findings buffer.
    fn scan_interior_blank_voids(
        tree: &SceneTree,
        node_id: NodeId,
        scroll_offset: Point,
        parent_bg: Color,
        row_ctx: Option<(NodeId, NodeId, Color)>,
        thresholds: (f32, f32),
        findings: &mut Vec<UiAnomalyFinding>,
    ) {
        let (max_void_px, min_ratio): (f32, f32) = thresholds;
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
        let eff_scroll: Point = if is_top {
            Point::new(0.0, 0.0)
        } else {
            scroll_offset
        };
        let layout_box: LayoutBox = node.get_layout_box();
        let raw: Rect = layout_box.get_bounds();
        let screen: Rect = Rect::new(
            raw.get_x() - eff_scroll.get_x(),
            raw.get_y() - eff_scroll.get_y(),
            raw.get_width(),
            raw.get_height(),
        );
        let eff_bg: Color = Self::composite_node_background(&paint, paint.get_opacity(), parent_bg);
        let child_scroll: Point = Point::new(
            eff_scroll.get_x() + layout_box.get_scroll_offset().get_x(),
            eff_scroll.get_y() + layout_box.get_scroll_offset().get_y(),
        );
        let has_distinct_bg: bool = paint
            .background_color()
            .map(|col: Color| {
                col.get_alpha() >= ANOMALY_INTERIOR_VOID_MIN_BG_ALPHA && eff_bg != parent_bg
            })
            .unwrap_or(false);
        let border: Border = paint.get_border();
        let has_visible_border: bool =
            border.get_width() > 0.0 && border.get_color().get_alpha() > 0;
        let rad: CornerRadius = paint.get_radius();
        let has_radius: bool = rad
            .get_top_left()
            .max(rad.get_top_right())
            .max(rad.get_bottom_right())
            .max(rad.get_bottom_left())
            > 0.0;
        let is_view: bool = matches!(node.get_kind(), NodeKind::View);
        let is_auto_height: bool = matches!(layout.get_height(), Length::Auto);
        let dir: FlexDirection = layout.get_flex_direction();
        let eff_row_ctx: Option<(NodeId, NodeId, Color)> =
            if is_top || layout.get_position() == Position::Absolute {
                None
            } else {
                row_ctx
            };
        let is_row_container: bool = is_view
            && layout.get_overflow() != Overflow::Scroll
            && is_auto_height
            && (dir == FlexDirection::Row || dir == FlexDirection::RowReverse);
        let is_card: bool = node_id != tree.get_root()
            && is_view
            && layout.get_overflow() != Overflow::Scroll
            && screen.get_width() >= ANOMALY_INTERIOR_VOID_MIN_CARD_W
            && screen.get_height() >= max_void_px + ANOMALY_INTERIOR_VOID_EXTRA_H
            && (has_visible_border || (has_distinct_bg && has_radius))
            && !Self::is_exempt_interior_void_role(node)
            && tree.child_count(node_id) > 0
            && !Self::subtree_has_media_or_scroll(tree, node_id);
        let mut flagged_here: bool = false;
        if is_card {
            let bw: f32 = paint.get_border().get_width().max(0.0);
            let pad: Edges = layout.get_padding();
            let inner_x: f32 = screen.get_x() + bw + pad.get_left().max(0.0);
            let inner_top: f32 = screen.get_y() + bw + pad.get_top().max(0.0);
            let inner_w: f32 = (screen.get_width()
                - bw * 2.0
                - pad.get_left().max(0.0)
                - pad.get_right().max(0.0))
            .max(0.0);
            let inner_h: f32 = (screen.get_height()
                - bw * 2.0
                - pad.get_top().max(0.0)
                - pad.get_bottom().max(0.0))
            .max(0.0);
            let inner_bottom: f32 = inner_top + inner_h;
            if inner_w > 0.0 && inner_h > max_void_px {
                let mut spans: Vec<(f32, f32)> = Vec::new();
                for cid in tree.children_iter(node_id) {
                    Self::collect_card_content_y_spans(
                        tree,
                        cid,
                        child_scroll,
                        (inner_top, inner_bottom),
                        eff_bg,
                        &mut spans,
                    );
                }
                if !spans.is_empty() {
                    spans.sort_by(|lhs: &(f32, f32), rhs: &(f32, f32)| lhs.0.total_cmp(&rhs.0));
                    let mut merged: Vec<(f32, f32)> = Vec::with_capacity(spans.len());
                    for (s0, s1) in spans.into_iter() {
                        if let Some(last) = merged.last_mut()
                            && s0 <= last.1 + 1.0
                        {
                            last.1 = last.1.max(s1);
                        } else {
                            merged.push((s0, s1));
                        }
                    }
                    let mut best: (f32, f32, &'static str) =
                        (0.0, inner_top, ANOMALY_VOID_LABEL_TRAILING);
                    let lead_h: f32 = (merged[0].0 - inner_top).max(0.0);
                    if lead_h > best.0 {
                        best = (lead_h, inner_top, ANOMALY_VOID_LABEL_LEADING);
                    }
                    for pair in merged.windows(2) {
                        let gap_h: f32 = (pair[1].0 - pair[0].1).max(0.0);
                        if gap_h > best.0 {
                            best = (gap_h, pair[0].1, ANOMALY_VOID_LABEL_BETWEEN);
                        }
                    }
                    let last_end: f32 = merged[merged.len() - 1].1;
                    let trail_h: f32 = (inner_bottom - last_end).max(0.0);
                    if trail_h > best.0 {
                        best = (trail_h, last_end, ANOMALY_VOID_LABEL_TRAILING);
                    }
                    let ratio: f32 = best.0 / inner_h;
                    let stretched_by_sibling: bool = best.2 == ANOMALY_VOID_LABEL_TRAILING
                        && is_auto_height
                        && eff_row_ctx
                            .map(|row_info: (NodeId, NodeId, Color)| {
                                Self::is_stretched_by_filled_row_sibling(
                                    tree,
                                    (row_info.0, row_info.1),
                                    screen.get_height(),
                                    row_info.2,
                                    thresholds,
                                )
                            })
                            .unwrap_or(false);
                    if best.0 > max_void_px && ratio >= min_ratio && !stretched_by_sibling {
                        flagged_here = true;
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::InteriorBlankVoid,
                            UiAnomalySeverity::Error,
                            Some(node_id.get_index()),
                            None,
                            AiRect::new(inner_x, best.1, inner_w, best.0),
                            format!(
                                "Card #{} contains an oversized {} interior blank void of {:.1}px ({:.0}% of {:.1}px inner height; max {:.1}px, min_ratio {:.2})",
                                node_id.get_index(),
                                best.2,
                                best.0,
                                ratio * 100.0,
                                inner_h,
                                max_void_px,
                                min_ratio
                            ),
                        ));
                    }
                }
            }
        }
        if !flagged_here {
            let pass_through_row: Option<(NodeId, NodeId, Color)> = if !is_row_container
                && is_view
                && is_auto_height
                && layout.get_overflow() != Overflow::Scroll
                && tree.child_count(node_id) == 1
                && (dir == FlexDirection::Column || dir == FlexDirection::ColumnReverse)
            {
                eff_row_ctx
            } else {
                None
            };
            for cid in tree.children_iter(node_id) {
                let child_row_ctx: Option<(NodeId, NodeId, Color)> = if is_row_container {
                    Some((node_id, cid, eff_bg))
                } else {
                    pass_through_row
                };
                Self::scan_interior_blank_voids(
                    tree,
                    cid,
                    child_scroll,
                    eff_bg,
                    child_row_ctx,
                    thresholds,
                    findings,
                );
            }
        }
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

    /// Audits 1:1 fullscreen state parity between `app.is_immersive_fullscreen()`, `WindowState::fullscreen`, and visible active `Z_INDEX_FULLSCREEN` portals.
    ///
    /// # Arguments
    ///
    /// - `&App` - Live application runtime.
    /// - `&SceneTree` - Retained scene tree.
    /// - `Size` - Logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - `FullscreenStateParity` findings when state disagrees.
    #[must_use]
    pub fn audit_fullscreen_state_parity(
        app: &App,
        tree: &SceneTree,
        viewport: Size,
    ) -> Vec<UiAnomalyFinding> {
        let immersive: bool = app.is_immersive_fullscreen();
        let window_mode: FullscreenMode = app.get_window_state().get_fullscreen();
        let window_fs: bool = window_mode != FullscreenMode::Windowed;
        let visible_portals: usize = AiSchemaProtocol::count_visible_fullscreen_portals(tree);
        let has_portal: bool = visible_portals > 0;
        if immersive == has_portal && window_fs == has_portal && immersive == window_fs {
            return Vec::new();
        }
        let first_portal_idx: Option<u32> =
            tree.get_nodes()
                .iter()
                .enumerate()
                .find_map(|(idx, node): (usize, &SceneNode)| {
                    if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Portal) {
                        return None;
                    }
                    let st: &Style = node.style_ref();
                    if st.get_layout().get_z_index() < Z_INDEX_FULLSCREEN
                        || st.get_paint().get_pointer_events() == PointerEvents::None
                    {
                        return None;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if EuvFullscreenContext::is_portal_visible(tree, nid) {
                        Some(idx as u32)
                    } else {
                        None
                    }
                });
        vec![UiAnomalyFinding::new(
            UiAnomalyRule::FullscreenStateParity,
            UiAnomalySeverity::Error,
            first_portal_idx,
            None,
            AiRect::new(0.0, 0.0, viewport.get_width(), viewport.get_height()),
            format!(
                "Fullscreen state parity mismatch: immersive_fullscreen={immersive}, window_fullscreen={window_mode:?}, visible_fullscreen_portals={visible_portals}"
            ),
        )]
    }

    /// Inspects the full `DisplayList` (including the portal/overlay slice `split..cmds.len()`) and flags any portal/overlay `DrawCommand::BackdropBlur` covering at least `max_area_ratio` of the viewport.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled frame display list.
    /// - `Size` - Logical viewport dimensions.
    /// - `f32` - Maximum permitted viewport area fraction (`0.25` by default).
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `ExcessiveBackdropBlur` error findings.
    #[must_use]
    pub fn audit_excessive_backdrop_blur(
        display_list: &DisplayList,
        viewport: Size,
        max_area_ratio: f32,
    ) -> Vec<UiAnomalyFinding> {
        let cmds: &[DrawCommand] = display_list.get_commands();
        let vp_area: f32 = viewport.get_width() * viewport.get_height();
        if cmds.is_empty() || vp_area <= 1.0 {
            return Vec::new();
        }
        let region: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let split: usize = display_list.get_portal_split_index().min(cmds.len());
        let threshold: f32 = max_area_ratio.clamp(0.01, 1.0);
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        for (idx, cmd) in cmds.iter().enumerate() {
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
                DrawCommand::BackdropBlur {
                    rect, blur_radius, ..
                } if idx >= split && *blur_radius > 0.0 => {
                    let Some(blur_vis) =
                        Self::clip_rect_with_region(*rect, clip_stack.last().copied(), region)
                    else {
                        continue;
                    };
                    let area_ratio: f32 = (blur_vis.get_width() * blur_vis.get_height()) / vp_area;
                    if area_ratio >= threshold {
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::ExcessiveBackdropBlur,
                            UiAnomalySeverity::Error,
                            Some(idx as u32),
                            None,
                            AiRect::from_rect(blur_vis),
                            format!(
                                "Portal/overlay BackdropBlur #{idx} covers {:.1}% of viewport ({:.1}x{:.1}px, radius={:.1}px), exceeding {:.0}% limit",
                                area_ratio * 100.0,
                                blur_vis.get_width(),
                                blur_vis.get_height(),
                                blur_radius,
                                threshold * 100.0
                            ),
                        ));
                    }
                }
                _ => {}
            }
        }
        findings
    }

    /// Runs `AiSchemaProtocol::check_actionable` on visible enabled buttons inside active portals (especially `Z_INDEX_FULLSCREEN` exit/close controls) and flags `OccludedInteractiveControl` when center hit-testing hits an unrelated occluder.
    ///
    /// # Arguments
    ///
    /// - `&App` - Live application runtime after layout/render.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `OccludedInteractiveControl` error findings.
    #[must_use]
    pub fn audit_occluded_portal_controls(app: &App) -> Vec<UiAnomalyFinding> {
        let (viewport, _): (Size, SafeAreaInsets) = Self::effective_viewport_and_safe_area(app);
        let vp_rect: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let portal_buttons: Vec<(u32, i32, String, Rect)> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut active_portals: Vec<(NodeId, i32)> = Vec::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Portal) {
                        continue;
                    }
                    let st: &Style = node.style_ref();
                    if st.get_layout().get_display() == Display::None
                        || st.get_paint().get_opacity() <= 0.001
                        || st.get_paint().get_pointer_events() == PointerEvents::None
                    {
                        continue;
                    }
                    let pid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if tree.is_node_visible(pid) && tree.has_children(pid) {
                        active_portals.push((pid, st.get_layout().get_z_index()));
                    }
                }
                if active_portals.is_empty() {
                    return Vec::new();
                }
                let max_z: i32 = active_portals
                    .iter()
                    .map(|&(_, z): &(NodeId, i32)| z)
                    .max()
                    .unwrap_or(0);
                let mut collected: Vec<(u32, i32, String, Rect)> = Vec::new();
                for (pid, portal_z) in active_portals.into_iter() {
                    if portal_z < Z_INDEX_FULLSCREEN && portal_z < max_z {
                        continue;
                    }
                    Self::collect_portal_buttons(
                        tree,
                        pid,
                        portal_z,
                        Some(vp_rect),
                        &mut collected,
                    );
                }
                collected
            },
            Vec::new(),
        );
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        for (btn_idx, portal_z, btn_label, btn_rect) in portal_buttons.into_iter() {
            let act: AiActionabilityReport =
                AiSchemaProtocol::check_actionable(app, &UiSelector::ByNodeIndex(btn_idx));
            if !act.get_occluded() {
                continue;
            }
            let occluded_by_higher_dialog: bool =
                act.hit_node_index_value().is_some_and(|hit_idx: u32| {
                    app.get_scene().with_read(
                        |tree: &SceneTree| {
                            Self::is_node_in_higher_dialog_portal(tree, hit_idx, portal_z)
                        },
                        false,
                    )
                });
            if occluded_by_higher_dialog {
                continue;
            }
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::OccludedInteractiveControl,
                UiAnomalySeverity::Error,
                Some(btn_idx),
                act.hit_node_index_value(),
                AiRect::from_rect(btn_rect),
                format!(
                    "Portal interactive button #{btn_idx} ('{btn_label}', z={portal_z}) is occluded at ({:.1},{:.1}) by node #{:?}: {}",
                    act.get_center_x(),
                    act.get_center_y(),
                    act.hit_node_index_value(),
                    act.get_detail()
                ),
            ));
        }
        findings
    }

    /// Recursively collects visible, enabled, unclipped `A11yRole::Button` descendants inside an active portal subtree.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Current subtree node handle.
    /// - `i32` - Enclosing portal z-index.
    /// - `Option<Rect>` - Effective visible clip rectangle intersected with viewport.
    /// - `&mut Vec<(u32, i32, String, Rect)>` - Output list of `(node_index, portal_z, label, screen_bounds)`.
    fn collect_portal_buttons(
        tree: &SceneTree,
        node_id: NodeId,
        portal_z: i32,
        clip_rect: Option<Rect>,
        out: &mut Vec<(u32, i32, String, Rect)>,
    ) {
        let Some(node) = tree.get_node(node_id) else {
            return;
        };
        if !node.get_alive() {
            return;
        }
        let st: &Style = node.style_ref();
        if st.get_layout().get_display() == Display::None
            || st.get_paint().get_opacity() <= 0.001
            || st.get_paint().get_pointer_events() == PointerEvents::None
        {
            return;
        }
        let bounds: Rect = tree.node_screen_bounds(node_id).unwrap_or_default();
        let next_clip: Option<Rect> = if matches!(node.get_kind(), NodeKind::ScrollView)
            || st.get_layout().get_overflow() == Overflow::Hidden
        {
            match clip_rect {
                Some(prev) => prev.intersect(bounds),
                None => Some(bounds),
            }
        } else {
            clip_rect
        };
        if let Some(a11y) = node.a11y_props_ref()
            && a11y.get_role() == A11yRole::Button
            && !a11y.get_disabled()
            && bounds.get_width() >= 2.0
            && bounds.get_height() >= 2.0
        {
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            let center_visible: bool = match clip_rect {
                Some(clip) => {
                    cx >= clip.get_x()
                        && cx <= clip.right()
                        && cy >= clip.get_y()
                        && cy <= clip.bottom()
                }
                None => true,
            };
            if center_visible {
                out.push((
                    node_id.get_index(),
                    portal_z,
                    a11y.get_label().clone(),
                    bounds,
                ));
            }
        }
        for child_id in tree.children_iter(node_id) {
            Self::collect_portal_buttons(tree, child_id, portal_z, next_clip, out);
        }
    }

    /// Returns `true` when `node_idx` descends from an active dialog or menu portal whose stacking z-index exceeds `base_portal_z`.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `u32` - Arena index of the occluding hit node.
    /// - `i32` - Stacking z-index of the audited portal.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` iff `node_idx` lives inside a strictly higher-Z dialog or menu portal.
    #[must_use]
    fn is_node_in_higher_dialog_portal(
        tree: &SceneTree,
        node_idx: u32,
        base_portal_z: i32,
    ) -> bool {
        let Some(start_node) = tree.get_nodes().get(node_idx as usize) else {
            return false;
        };
        if !start_node.get_alive() {
            return false;
        }
        let mut saw_dialog_or_menu: bool = false;
        let mut cur: Option<NodeId> = Some(NodeId::new(node_idx, start_node.get_generation()));
        while let Some(nid) = cur {
            let Some(node) = tree.get_node(nid) else {
                break;
            };
            if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                matches!(props.get_role(), A11yRole::Dialog | A11yRole::Menu)
            }) {
                saw_dialog_or_menu = true;
            }
            if matches!(node.get_kind(), NodeKind::Portal) {
                let pz: i32 = node.style_ref().get_layout().get_z_index();
                return pz > base_portal_z && saw_dialog_or_menu;
            }
            cur = node.parent_id();
        }
        false
    }

    /// Steps `settle_frames` fixed-timestep frames to settle animations, transitions to idle, then observes `observe_frames` frames and flags `ContinuousDirtyFrames` if dirty-frame ratio exceeds `max_dirty_ratio`.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Live mutable application runtime.
    /// - `usize` - Number of fixed-timestep frames (`16ms`) stepped before idle observation.
    /// - `usize` - Number of post-settle idle frames to observe (clamped to `>= 1`).
    /// - `f32` - Maximum allowed dirty-frame ratio in `[0.0, 1.0]` (e.g. `0.0` for strictly static surfaces).
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report containing a `ContinuousDirtyFrames` finding on violation.
    #[must_use]
    pub fn audit_idle_settle(
        app: &mut App,
        settle_frames: usize,
        observe_frames: usize,
        max_dirty_ratio: f32,
    ) -> UiAnomalyReport {
        let observe_count: usize = observe_frames.max(1);
        let ratio_limit: f32 = max_dirty_ratio.clamp(0.0, 1.0);
        for _ in 0..settle_frames {
            let _: Result<FrameStats, PlatformError> = app.step_game_frame(HEADLESS_SETTLE_DT_SECS);
            ReactiveRuntime::flush_effects();
        }
        let _: bool = Context::take_frame_needed();
        let _: bool = app.transition_to_idle_if_settled();
        let _: Result<FrameStats, PlatformError> = app.step_frame();
        let _: bool = Context::take_frame_needed();
        let mut dirty_frames: usize = 0;
        for _ in 0..observe_count {
            let had_pending: bool = app.has_pending_work();
            let shaded_pixels: usize = app
                .step_frame()
                .map(|stats: FrameStats| stats.get_pixels_shaded())
                .unwrap_or(0);
            if had_pending || shaded_pixels > 0 {
                dirty_frames += 1;
            }
        }
        let dirty_ratio: f32 = (dirty_frames as f32) / (observe_count as f32);
        let (viewport, _): (Size, SafeAreaInsets) = Self::effective_viewport_and_safe_area(app);
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        if dirty_ratio > ratio_limit {
            findings.push(UiAnomalyFinding::new(
                UiAnomalyRule::ContinuousDirtyFrames,
                UiAnomalySeverity::Error,
                None,
                None,
                AiRect::new(0.0, 0.0, viewport.get_width(), viewport.get_height()),
                format!(
                    "Static surface produced {dirty_frames}/{observe_count} dirty frames after {settle_frames} settle frames (dirty_ratio={dirty_ratio:.2}, max={ratio_limit:.2})"
                ),
            ));
        }
        let frame_id: u64 = app.get_renderer().get_frame_index();
        let scene_rev: u64 = app.get_last_rendered_revision();
        UiAnomalyReport::from_findings(frame_id, scene_rev, viewport, 0, findings)
    }

    /// Scans `display_list` across base and portal slices to extract all painted desktop scrollbar thumb primitives along with their clip-survived visible bounds.
    ///
    /// # Arguments
    ///
    /// - `&DisplayList` - Compiled display list for the active frame.
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Vec<RenderedScrollbarThumb>` - Ordered list of rendered scrollbar thumb candidates.
    #[must_use]
    fn collect_rendered_scrollbar_thumbs(
        display_list: &DisplayList,
        viewport: Size,
    ) -> Vec<RenderedScrollbarThumb> {
        let cmds: &[DrawCommand] = display_list.get_commands();
        let split: usize = display_list.get_portal_split_index().min(cmds.len());
        let vp_rect: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let mut clip_stack: Vec<Rect> = Vec::new();
        let mut thumbs: Vec<RenderedScrollbarThumb> = Vec::new();
        for (idx, cmd) in cmds.iter().enumerate() {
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
                DrawCommand::FillRoundedRect {
                    rect,
                    color,
                    border,
                    ..
                } if border.get_width() <= 0.001
                    && color.get_red() == ANOMALY_SCROLLBAR_RGB_R
                    && color.get_green() == ANOMALY_SCROLLBAR_RGB_G
                    && color.get_blue() == ANOMALY_SCROLLBAR_RGB_B
                    && color.get_alpha() >= ANOMALY_SCROLLBAR_MIN_THUMB_ALPHA =>
                {
                    let w: f32 = rect.get_width();
                    let h: f32 = rect.get_height();
                    let is_vertical: bool = (1.0..=6.0).contains(&w) && h >= 6.0 && h > w;
                    let is_horizontal: bool = (1.0..=8.0).contains(&h) && w >= 6.0 && w > h;
                    if is_vertical || is_horizontal {
                        let clipped_rect: Option<Rect> =
                            Self::clip_rect_with_region(*rect, clip_stack.last().copied(), vp_rect);
                        thumbs.push(RenderedScrollbarThumb {
                            in_portal_layer: idx >= split,
                            raw_rect: *rect,
                            clipped_rect,
                            is_vertical,
                            is_horizontal,
                        });
                    }
                }
                _ => {}
            }
        }
        thumbs
    }

    /// Resolves whether `node_id` paints in the deferred top-layer portal pass and returns its enclosing top-layer root handle and stacking z-index.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target scene node handle.
    ///
    /// # Returns
    ///
    /// - `(bool, Option<NodeId>, i32)` - Tuple `(in_portal_layer, top_layer_root, top_layer_z)`.
    #[must_use]
    fn scrollbar_top_layer_info(tree: &SceneTree, node_id: NodeId) -> (bool, Option<NodeId>, i32) {
        let mut cur: Option<NodeId> = Some(node_id);
        while let Some(nid) = cur {
            let Some(node) = tree.get_node(nid) else {
                break;
            };
            let layout: &LayoutStyle = node.style_ref().layout_ref();
            let is_portal_or_fixed: bool = matches!(node.get_kind(), NodeKind::Portal)
                || layout.get_position() == Position::Fixed;
            if is_portal_or_fixed {
                return (true, Some(nid), layout.get_z_index());
            }
            cur = node.parent_id();
        }
        (false, None, 0)
    }

    /// Identifies the highest-z opaque fullscreen portal covering `viewport` when base-layer display-list emission was skipped (`portal_split_index == 0`).
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `Size` - Active logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Option<(i32, NodeId)>` - Tuple `(z_index, portal_id)` of the occluding opaque fullscreen portal if active.
    #[must_use]
    fn opaque_fullscreen_occluder_portal(
        tree: &SceneTree,
        viewport: Size,
    ) -> Option<(i32, NodeId)> {
        let mut best: Option<(i32, usize, NodeId)> = None;
        for (order_idx, &pid) in tree.portal_nodes().iter().enumerate() {
            let Some(node) = tree.get_node(pid) else {
                continue;
            };
            let style: &Style = node.style_ref();
            let layout: &LayoutStyle = style.layout_ref();
            let is_top: bool = matches!(node.get_kind(), NodeKind::Portal)
                || layout.get_position() == Position::Fixed;
            if !is_top
                || layout.get_z_index() < 140
                || !tree.is_node_visible(pid)
                || tree.node_effective_opacity(pid) < 0.999
            {
                continue;
            }
            let paint: &PaintStyle = style.paint_ref();
            let opaque_bg: bool = paint
                .background_color()
                .is_some_and(|bg: Color| bg.get_alpha() == 255);
            let bounds: Rect = node.get_layout_box().get_bounds();
            let covers: bool = bounds.get_x() <= 0.5
                && bounds.get_y() <= 0.5
                && bounds.right() >= viewport.get_width() - 0.5
                && bounds.bottom() >= viewport.get_height() - 0.5;
            let rounded: bool = paint.get_radius().max_radius() > 0.25;
            if !(opaque_bg && covers) || rounded {
                continue;
            }
            let cand: (i32, usize, NodeId) = (layout.get_z_index(), order_idx, pid);
            if best.is_none_or(|(bz, bo, _): (i32, usize, NodeId)| {
                cand.0 > bz || (cand.0 == bz && cand.1 > bo)
            }) {
                best = Some(cand);
            }
        }
        best.map(|(z, _, pid): (i32, usize, NodeId)| (z, pid))
    }

    /// Independently computes the top-layer-safe visible screen-space clip rectangle for a scroll container, clamping `inner_rect` to `viewport` and same-layer clipping ancestors without crossing `Portal` or `Position::Fixed` barriers.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target scroll container handle.
    /// - `Rect` - Inner screen-space rectangle of the scroll container.
    /// - `Size` - Active logical viewport size.
    ///
    /// # Returns
    ///
    /// - `Rect` - Clamped visible clip rectangle in logical coordinates.
    #[must_use]
    fn independent_scrollbar_visible_clip(
        tree: &SceneTree,
        node_id: NodeId,
        inner_rect: Rect,
        viewport: Size,
    ) -> Rect {
        let mut vis_left: f32 = inner_rect.get_x().max(0.0);
        let mut vis_top: f32 = inner_rect.get_y().max(0.0);
        let mut vis_right: f32 = inner_rect.right().min(viewport.get_width().max(0.0));
        let mut vis_bottom: f32 = inner_rect.bottom().min(viewport.get_height().max(0.0));
        let Some(node) = tree.get_node(node_id) else {
            return Rect::new(
                vis_left,
                vis_top,
                (vis_right - vis_left).max(0.0),
                (vis_bottom - vis_top).max(0.0),
            );
        };
        let self_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
            || node.style_ref().layout_ref().get_position() == Position::Fixed;
        if !self_barrier {
            let mut cur: Option<NodeId> = node.parent_id();
            while let Some(anc_id) = cur {
                let Some(anc) = tree.get_node(anc_id) else {
                    break;
                };
                if matches!(
                    anc.style_ref().layout_ref().get_overflow(),
                    Overflow::Hidden | Overflow::Scroll
                ) && let Some(anc_rect) = tree.node_painted_bounds(anc_id)
                {
                    let anc_bw: f32 = anc.style_ref().paint_ref().get_border().get_width();
                    vis_left = vis_left.max(anc_rect.get_x() + anc_bw);
                    vis_top = vis_top.max(anc_rect.get_y() + anc_bw);
                    vis_right = vis_right.min(anc_rect.right() - anc_bw);
                    vis_bottom = vis_bottom.min(anc_rect.bottom() - anc_bw);
                }
                let anc_barrier: bool = matches!(anc.get_kind(), NodeKind::Portal)
                    || anc.style_ref().layout_ref().get_position() == Position::Fixed;
                if anc_barrier {
                    break;
                }
                cur = anc.parent_id();
            }
        }
        Rect::new(
            vis_left,
            vis_top,
            (vis_right - vis_left).max(0.0),
            (vis_bottom - vis_top).max(0.0),
        )
    }

    /// Resolves the enclosing V-scrolling container's inner bottom edge when `node_id` is the primary nested H-only horizontal scroller of a fullscreen portal or fill-height body container.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree.
    /// - `NodeId` - Target horizontal-only `Overflow::Scroll` node handle.
    /// - `Size` - Active logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Option<(u32, f32)>` - Tuple `(ancestor_node_index, ancestor_inner_bottom)` when `node_id` must anchor flush to its enclosing V-scroll body bottom.
    #[must_use]
    fn primary_v_scroll_ancestor_bottom(
        tree: &SceneTree,
        node_id: NodeId,
        viewport: Size,
    ) -> Option<(u32, f32)> {
        let node: &SceneNode = tree.get_node(node_id)?;
        let mut child_on_path: NodeId = node_id;
        let mut cur: Option<NodeId> = node.parent_id();
        while let Some(anc_id) = cur {
            let anc: &SceneNode = tree.get_node(anc_id)?;
            let anc_style: &Style = anc.style_ref();
            let anc_layout: &LayoutStyle = anc_style.layout_ref();
            if anc_layout.get_overflow() == Overflow::Scroll {
                let mut visible_children: Vec<NodeId> = Vec::new();
                for cid in tree.children_iter(anc_id) {
                    if tree.get_node(cid).is_some_and(|cn: &SceneNode| {
                        cn.get_alive() && cn.style_ref().layout_ref().get_display() != Display::None
                    }) {
                        visible_children.push(cid);
                    }
                }
                let is_primary_body_child: bool = visible_children.len() <= 2
                    && visible_children.last().copied() == Some(child_on_path);
                if !is_primary_body_child {
                    return None;
                }
                let anc_rect: Rect = tree.node_screen_bounds(anc_id)?;
                let anc_bw: f32 = anc_style.paint_ref().get_border().get_width();
                let anc_inner_bottom: f32 = (anc_rect.bottom() - anc_bw).min(viewport.get_height());
                let (in_portal, top_root, top_z): (bool, Option<NodeId>, i32) =
                    Self::scrollbar_top_layer_info(tree, anc_id);
                let portal_covers_vp: bool = top_root.is_some_and(|pid: NodeId| {
                    tree.node_screen_bounds(pid).is_some_and(|pr: Rect| {
                        pr.get_width() >= viewport.get_width() * 0.9
                            && pr.get_height() >= viewport.get_height() * 0.9
                    })
                });
                let in_fullscreen_portal: bool =
                    in_portal && (top_z >= Z_INDEX_FULLSCREEN || portal_covers_vp);
                let fills_body_height: bool = anc_rect.get_height() >= 200.0
                    && (anc_layout.get_flex_grow() > 0.0
                        || anc_layout.get_height() == Length::Percent(100.0));
                if in_fullscreen_portal || fills_body_height {
                    return Some((anc_id.get_index(), anc_inner_bottom));
                }
                return None;
            }
            if anc_style.paint_ref().get_border().get_width() > 0.0 {
                return None;
            }
            let is_barrier: bool = matches!(anc.get_kind(), NodeKind::Portal)
                || anc_layout.get_position() == Position::Fixed;
            if is_barrier {
                return None;
            }
            child_on_path = anc_id;
            cur = anc.parent_id();
        }
        None
    }

    /// Selects the closest matching rendered scrollbar thumb inside `eff_clip` on the requested layer and orientation.
    ///
    /// # Arguments
    ///
    /// - `&[RenderedScrollbarThumb]` - Candidate thumbs extracted from the display list.
    /// - `bool` - Required display-list layer (`true` for portal slice, `false` for base slice).
    /// - `Rect` - Expected visible clip rectangle of the scroll container.
    /// - `bool` - `true` to match vertical thumbs; `false` to match horizontal thumbs.
    /// - `f32` - Expected right edge (vertical) or bottom edge (horizontal) coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<RenderedScrollbarThumb>` - Best matching rendered scrollbar thumb if present.
    #[must_use]
    fn match_rendered_thumb(
        thumbs: &[RenderedScrollbarThumb],
        in_portal_layer: bool,
        eff_clip: Rect,
        is_vertical: bool,
        expected_edge: f32,
    ) -> Option<RenderedScrollbarThumb> {
        let mut best: Option<(bool, f32, RenderedScrollbarThumb)> = None;
        for &thumb in thumbs.iter() {
            if thumb.in_portal_layer != in_portal_layer {
                continue;
            }
            if is_vertical && !thumb.is_vertical {
                continue;
            }
            if !is_vertical && !thumb.is_horizontal {
                continue;
            }
            let raw: Rect = thumb.raw_rect;
            if raw.get_x() < eff_clip.get_x() - 2.5
                || raw.right() > eff_clip.right() + 2.5
                || raw.get_y() < eff_clip.get_y() - 2.5
                || raw.bottom() > eff_clip.bottom() + 2.5
            {
                continue;
            }
            let edge_delta: f32 = if is_vertical {
                (raw.right() - expected_edge).abs()
            } else {
                (raw.bottom() - expected_edge).abs()
            };
            let survived_clip: bool = thumb.clipped_rect.is_some_and(|cr: Rect| {
                cr.get_width() >= raw.get_width() - 1.5 && cr.get_height() >= raw.get_height() - 1.5
            });
            let better: bool = match best {
                None => true,
                Some((best_ok, best_delta, _)) => {
                    (survived_clip && !best_ok)
                        || (survived_clip == best_ok && edge_delta < best_delta)
                }
            };
            if better {
                best = Some((survived_clip, edge_delta, thumb));
            }
        }
        best.map(|(_, _, thumb): (bool, f32, RenderedScrollbarThumb)| thumb)
    }

    /// Returns `true` when `kind` is a touch-first mobile, tablet, wearable, or mini-container platform that suppresses desktop scrollbars.
    ///
    /// # Arguments
    ///
    /// - `PlatformKind` - Active host platform kind.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when desktop scrollbars are suppressed on `kind`.
    #[must_use]
    fn is_scrollbar_suppressed_platform(kind: PlatformKind) -> bool {
        kind.is_mobile_or_tablet() || kind.is_wearable() || kind.is_mini_container()
    }

    /// Audits every visible desktop `Overflow::Scroll` container against `display_list` to verify horizontal and vertical scrollbar thumb presence, clip survival, visible-edge pinning, fullscreen bottom anchoring, and V/H corner non-overlap.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Laid-out retained scene tree.
    /// - `&DisplayList` - Compiled display list for the active frame.
    /// - `Size` - Active logical viewport dimensions.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `ScrollbarAlignmentDrift` error findings.
    #[must_use]
    pub fn audit_scrollbar_alignment(
        tree: &SceneTree,
        display_list: &DisplayList,
        viewport: Size,
    ) -> Vec<UiAnomalyFinding> {
        if viewport.get_width() < ANOMALY_SCROLLBAR_MIN_VP_W
            || viewport.get_height() < ANOMALY_SCROLLBAR_MIN_VP_H
            || display_list.is_empty()
        {
            return Vec::new();
        }
        let thumbs: Vec<RenderedScrollbarThumb> =
            Self::collect_rendered_scrollbar_thumbs(display_list, viewport);
        let split: usize = display_list
            .get_portal_split_index()
            .min(display_list.get_commands().len());
        let base_layer_culled: bool = split == 0;
        let opaque_occluder: Option<(i32, NodeId)> = if base_layer_culled {
            Self::opaque_fullscreen_occluder_portal(tree, viewport)
        } else {
            None
        };
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        let mut matched_v_thumbs: Vec<(u32, bool, Rect)> = Vec::new();
        let mut matched_h_thumbs: Vec<(u32, bool, Rect)> = Vec::new();
        for (idx, node) in tree.get_nodes().iter().enumerate() {
            if !node.get_alive() || node.style_ref().layout_ref().get_overflow() != Overflow::Scroll
            {
                continue;
            }
            let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
            if !tree.is_node_visible(nid) || tree.node_effective_opacity(nid) <= 0.001 {
                continue;
            }
            let (in_portal_layer, top_root, top_z): (bool, Option<NodeId>, i32) =
                Self::scrollbar_top_layer_info(tree, nid);
            if base_layer_culled {
                if !in_portal_layer {
                    continue;
                }
                if let Some((occ_z, occ_id)) = opaque_occluder
                    && top_root != Some(occ_id)
                    && top_z < occ_z
                {
                    continue;
                }
            }
            let Some(screen_bounds) = tree.node_painted_bounds(nid) else {
                continue;
            };
            if screen_bounds.get_width() <= 0.0 || screen_bounds.get_height() <= 0.0 {
                continue;
            }
            let layout_box: LayoutBox = node.get_layout_box();
            let border_w: f32 = node.style_ref().paint_ref().get_border().get_width();
            let inner_rect: Rect = Rect::new(
                screen_bounds.get_x() + border_w,
                screen_bounds.get_y() + border_w,
                (screen_bounds.get_width() - border_w * 2.0).max(1.0),
                (screen_bounds.get_height() - border_w * 2.0).max(1.0),
            );
            let eff_clip: Rect =
                Self::independent_scrollbar_visible_clip(tree, nid, inner_rect, viewport);
            let view_w: f32 = layout_box.get_content_bounds().get_width().max(1.0);
            let view_h: f32 = layout_box.get_content_bounds().get_height().max(1.0);
            let total_h: f32 = node
                .virtual_scroll_metrics()
                .map(|(_, vh): (f32, f32)| vh)
                .unwrap_or_else(|| layout_box.get_content_size().get_height());
            let total_w: f32 = layout_box.get_content_size().get_width();
            let max_scroll_y: f32 = (total_h - view_h).max(0.0);
            let max_scroll_x: f32 = (total_w - view_w).max(0.0);
            let has_v_bar: bool = max_scroll_y > 1.0 && screen_bounds.get_height() > 24.0;
            let has_h_bar: bool = max_scroll_x > 1.0
                && screen_bounds.get_width() > 24.0
                && screen_bounds.get_height() >= 16.0;
            if !has_v_bar && !has_h_bar {
                continue;
            }
            if has_h_bar {
                let h_only: bool = !has_v_bar;
                let h_track_margin: f32 = if h_only { 4.0 } else { 3.0 };
                let h_edge_inset: f32 = if h_only { 2.0 } else { 1.0 };
                let h_corner_est: f32 = if has_v_bar { 6.0 } else { 0.0 };
                let h_track_w_est: f32 = eff_clip.get_width() - h_track_margin * 2.0 - h_corner_est;
                if h_only
                    && eff_clip.get_width() > 24.0
                    && eff_clip.get_height() > 12.0
                    && let Some((v_anc_idx, v_anc_inner_bottom)) =
                        Self::primary_v_scroll_ancestor_bottom(tree, nid, viewport)
                {
                    let bottom_gap: f32 = (eff_clip.bottom() - v_anc_inner_bottom).abs();
                    if bottom_gap > ANOMALY_DEFAULT_MAX_SCROLLBAR_DRIFT {
                        findings.push(UiAnomalyFinding::new(
                            UiAnomalyRule::ScrollbarAlignmentDrift,
                            UiAnomalySeverity::Error,
                            Some(idx as u32),
                            Some(v_anc_idx),
                            AiRect::from_rect(eff_clip),
                            format!(
                                "Nested horizontal scroll node #{idx} visible bottom ({:.1}) drifts {:.1}dp from enclosing V-scroll body #{v_anc_idx} inner bottom ({:.1})",
                                eff_clip.bottom(),
                                bottom_gap,
                                v_anc_inner_bottom
                            ),
                        ));
                    }
                }
                if eff_clip.bottom() > eff_clip.get_y() + 12.0 && h_track_w_est >= 8.0 {
                    let expected_bottom: f32 = eff_clip.bottom() - h_edge_inset;
                    match Self::match_rendered_thumb(
                        thumbs.as_slice(),
                        in_portal_layer,
                        eff_clip,
                        false,
                        expected_bottom,
                    ) {
                        None => {
                            findings.push(UiAnomalyFinding::new(
                                UiAnomalyRule::ScrollbarAlignmentDrift,
                                UiAnomalySeverity::Error,
                                Some(idx as u32),
                                None,
                                AiRect::from_rect(eff_clip),
                                format!(
                                    "Horizontal scrollbar thumb missing or clipped out for scroll node #{idx} (eff_clip=({:.1},{:.1},{:.1}x{:.1}), portal={in_portal_layer})",
                                    eff_clip.get_x(),
                                    eff_clip.get_y(),
                                    eff_clip.get_width(),
                                    eff_clip.get_height()
                                ),
                            ));
                        }
                        Some(thumb) => {
                            let clipped_ok: bool = thumb.clipped_rect.is_some_and(|cr: Rect| {
                                cr.get_width() >= thumb.raw_rect.get_width() - 1.5
                                    && cr.get_height() >= thumb.raw_rect.get_height() - 1.5
                            });
                            if !clipped_ok {
                                findings.push(UiAnomalyFinding::new(
                                    UiAnomalyRule::ScrollbarAlignmentDrift,
                                    UiAnomalySeverity::Error,
                                    Some(idx as u32),
                                    None,
                                    AiRect::from_rect(thumb.raw_rect),
                                    format!(
                                        "Horizontal scrollbar thumb clipped away for scroll node #{idx} (raw=({:.1},{:.1},{:.1}x{:.1}), clipped={:?})",
                                        thumb.raw_rect.get_x(),
                                        thumb.raw_rect.get_y(),
                                        thumb.raw_rect.get_width(),
                                        thumb.raw_rect.get_height(),
                                        thumb.clipped_rect
                                    ),
                                ));
                            } else {
                                let drift: f32 = (thumb.raw_rect.bottom() - expected_bottom).abs();
                                if drift > ANOMALY_DEFAULT_MAX_SCROLLBAR_DRIFT {
                                    findings.push(UiAnomalyFinding::new(
                                        UiAnomalyRule::ScrollbarAlignmentDrift,
                                        UiAnomalySeverity::Error,
                                        Some(idx as u32),
                                        None,
                                        AiRect::from_rect(thumb.raw_rect),
                                        format!(
                                            "Horizontal scrollbar thumb bottom ({:.1}) drifts {:.1}dp from visible clip edge ({:.1}) on scroll node #{idx}",
                                            thumb.raw_rect.bottom(),
                                            drift,
                                            expected_bottom
                                        ),
                                    ));
                                }
                                matched_h_thumbs.push((
                                    idx as u32,
                                    in_portal_layer,
                                    thumb.raw_rect,
                                ));
                            }
                        }
                    }
                }
            }
            if has_v_bar {
                let v_track_margin: f32 = 3.0;
                let v_edge_inset: f32 = 1.0;
                let v_corner_est: f32 = if has_h_bar { 6.0 } else { 0.0 };
                let v_track_h_est: f32 =
                    eff_clip.get_height() - v_track_margin * 2.0 - v_corner_est;
                if eff_clip.right() > eff_clip.get_x() + 12.0 && v_track_h_est >= 8.0 {
                    let expected_right: f32 = eff_clip.right() - v_edge_inset;
                    match Self::match_rendered_thumb(
                        thumbs.as_slice(),
                        in_portal_layer,
                        eff_clip,
                        true,
                        expected_right,
                    ) {
                        None => {
                            findings.push(UiAnomalyFinding::new(
                                UiAnomalyRule::ScrollbarAlignmentDrift,
                                UiAnomalySeverity::Error,
                                Some(idx as u32),
                                None,
                                AiRect::from_rect(eff_clip),
                                format!(
                                    "Vertical scrollbar thumb missing or clipped out for scroll node #{idx} (eff_clip=({:.1},{:.1},{:.1}x{:.1}), portal={in_portal_layer})",
                                    eff_clip.get_x(),
                                    eff_clip.get_y(),
                                    eff_clip.get_width(),
                                    eff_clip.get_height()
                                ),
                            ));
                        }
                        Some(thumb) => {
                            let clipped_ok: bool = thumb.clipped_rect.is_some_and(|cr: Rect| {
                                cr.get_width() >= thumb.raw_rect.get_width() - 1.5
                                    && cr.get_height() >= thumb.raw_rect.get_height() - 1.5
                            });
                            if !clipped_ok {
                                findings.push(UiAnomalyFinding::new(
                                    UiAnomalyRule::ScrollbarAlignmentDrift,
                                    UiAnomalySeverity::Error,
                                    Some(idx as u32),
                                    None,
                                    AiRect::from_rect(thumb.raw_rect),
                                    format!(
                                        "Vertical scrollbar thumb clipped away for scroll node #{idx} (raw=({:.1},{:.1},{:.1}x{:.1}), clipped={:?})",
                                        thumb.raw_rect.get_x(),
                                        thumb.raw_rect.get_y(),
                                        thumb.raw_rect.get_width(),
                                        thumb.raw_rect.get_height(),
                                        thumb.clipped_rect
                                    ),
                                ));
                            } else {
                                let right_drift: f32 =
                                    (thumb.raw_rect.right() - expected_right).abs();
                                let out_of_v_span: bool = thumb.raw_rect.get_y()
                                    < eff_clip.get_y() - 1.0
                                    || thumb.raw_rect.bottom() > eff_clip.bottom() + 1.0;
                                if right_drift > ANOMALY_DEFAULT_MAX_SCROLLBAR_DRIFT
                                    || out_of_v_span
                                {
                                    findings.push(UiAnomalyFinding::new(
                                        UiAnomalyRule::ScrollbarAlignmentDrift,
                                        UiAnomalySeverity::Error,
                                        Some(idx as u32),
                                        None,
                                        AiRect::from_rect(thumb.raw_rect),
                                        format!(
                                            "Vertical scrollbar thumb ({:.1}..{:.1}, right={:.1}) drifts from visible clip ({:.1}..{:.1}, expected_right={:.1}) on scroll node #{idx}",
                                            thumb.raw_rect.get_y(),
                                            thumb.raw_rect.bottom(),
                                            thumb.raw_rect.right(),
                                            eff_clip.get_y(),
                                            eff_clip.bottom(),
                                            expected_right
                                        ),
                                    ));
                                }
                                matched_v_thumbs.push((
                                    idx as u32,
                                    in_portal_layer,
                                    thumb.raw_rect,
                                ));
                            }
                        }
                    }
                }
            }
        }
        for &(v_idx, v_layer, v_rect) in matched_v_thumbs.iter() {
            for &(h_idx, h_layer, h_rect) in matched_h_thumbs.iter() {
                if v_layer == h_layer
                    && let Some(ov) = v_rect.intersect(h_rect)
                    && ov.get_width() > 0.5
                    && ov.get_height() > 0.5
                {
                    findings.push(UiAnomalyFinding::new(
                        UiAnomalyRule::ScrollbarAlignmentDrift,
                        UiAnomalySeverity::Error,
                        Some(v_idx),
                        Some(h_idx),
                        AiRect::from_rect(ov),
                        format!(
                            "Vertical scrollbar thumb (node #{v_idx}) overlaps horizontal scrollbar thumb (node #{h_idx}) by {:.1}x{:.1}dp at bottom-right corner",
                            ov.get_width(),
                            ov.get_height()
                        ),
                    ));
                }
            }
        }
        findings
    }

    /// Reads the rendered scrollbar thumb coordinate (top `y` for horizontal scrollbar, left `x` for vertical scrollbar) for `node_id` from the latest display list.
    ///
    /// # Arguments
    ///
    /// - `&App` - Live application runtime after frame render.
    /// - `NodeId` - Target scroll container handle.
    /// - `bool` - `true` to query the vertical scrollbar thumb; `false` to query the horizontal scrollbar thumb.
    ///
    /// # Returns
    ///
    /// - `Option<(Rect, Rect)>` - Tuple `(eff_clip, thumb_rect)` when a matching unclipped scrollbar thumb was painted.
    #[must_use]
    fn sample_rendered_scrollbar_thumb(
        app: &App,
        node_id: NodeId,
        is_vertical: bool,
    ) -> Option<(Rect, Rect)> {
        let (viewport, _): (Size, SafeAreaInsets) = Self::effective_viewport_and_safe_area(app);
        let dl: &DisplayList = app.get_renderer().get_display_list();
        let thumbs: Vec<RenderedScrollbarThumb> =
            Self::collect_rendered_scrollbar_thumbs(dl, viewport);
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let node: &SceneNode = tree.get_node(node_id)?;
                let screen_bounds: Rect = tree.node_screen_bounds(node_id)?;
                let border_w: f32 = node.style_ref().paint_ref().get_border().get_width();
                let inner_rect: Rect = Rect::new(
                    screen_bounds.get_x() + border_w,
                    screen_bounds.get_y() + border_w,
                    (screen_bounds.get_width() - border_w * 2.0).max(1.0),
                    (screen_bounds.get_height() - border_w * 2.0).max(1.0),
                );
                let eff_clip: Rect =
                    Self::independent_scrollbar_visible_clip(tree, node_id, inner_rect, viewport);
                let (in_portal_layer, _, _): (bool, Option<NodeId>, i32) =
                    Self::scrollbar_top_layer_info(tree, node_id);
                let layout_box: LayoutBox = node.get_layout_box();
                let view_h: f32 = layout_box.get_content_bounds().get_height().max(1.0);
                let total_h: f32 = node
                    .virtual_scroll_metrics()
                    .map(|(_, vh): (f32, f32)| vh)
                    .unwrap_or_else(|| layout_box.get_content_size().get_height());
                let has_v_bar: bool =
                    (total_h - view_h).max(0.0) > 1.0 && screen_bounds.get_height() > 24.0;
                let expected_edge: f32 = if is_vertical {
                    eff_clip.right() - 1.0
                } else if has_v_bar {
                    eff_clip.bottom() - 1.0
                } else {
                    eff_clip.bottom() - 2.0
                };
                let thumb: RenderedScrollbarThumb = Self::match_rendered_thumb(
                    thumbs.as_slice(),
                    in_portal_layer,
                    eff_clip,
                    is_vertical,
                    expected_edge,
                )?;
                let survived: bool = thumb.clipped_rect.is_some_and(|cr: Rect| {
                    cr.get_width() >= thumb.raw_rect.get_width() - 1.5
                        && cr.get_height() >= thumb.raw_rect.get_height() - 1.5
                });
                if survived {
                    Some((eff_clip, thumb.raw_rect))
                } else {
                    None
                }
            },
            None,
        )
    }

    /// Drives every visible desktop scrollable container (and its enclosing same-layer V/H scroll parent when nested) through `0`, `mid`, and `max` scroll positions, re-rendering at each step to verify horizontal scrollbar `y` invariance across vertical scroll and vertical scrollbar `x` invariance across horizontal scroll.
    ///
    /// # Arguments
    ///
    /// - `&mut App` - Live mutable application runtime after initial frame render.
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report containing any `ScrollbarAlignmentDrift` violations discovered across scroll positions.
    #[must_use]
    pub fn audit_scrollbar_scroll_invariance(app: &mut App) -> UiAnomalyReport {
        let (viewport, _): (Size, SafeAreaInsets) = Self::effective_viewport_and_safe_area(app);
        if Self::is_scrollbar_suppressed_platform(app.platform_kind())
            || viewport.get_width() < ANOMALY_SCROLLBAR_MIN_VP_W
            || viewport.get_height() < ANOMALY_SCROLLBAR_MIN_VP_H
        {
            let frame_id: u64 = app.get_renderer().get_frame_index();
            let scene_rev: u64 = app.get_last_rendered_revision();
            return UiAnomalyReport::from_findings(frame_id, scene_rev, viewport, 0, Vec::new());
        }
        let split: usize = app
            .get_renderer()
            .get_display_list()
            .get_portal_split_index();
        let base_layer_culled: bool = split == 0;
        let targets: Vec<ScrollInvarianceTarget> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let opaque_occ: Option<(i32, NodeId)> = if base_layer_culled {
                    Self::opaque_fullscreen_occluder_portal(tree, viewport)
                } else {
                    None
                };
                let mut out: Vec<ScrollInvarianceTarget> = Vec::new();
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive()
                        || node.style_ref().layout_ref().get_overflow() != Overflow::Scroll
                    {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) || tree.node_effective_opacity(nid) <= 0.001 {
                        continue;
                    }
                    let (in_portal, top_root, top_z): (bool, Option<NodeId>, i32) =
                        Self::scrollbar_top_layer_info(tree, nid);
                    if base_layer_culled {
                        if !in_portal {
                            continue;
                        }
                        if let Some((occ_z, occ_id)) = opaque_occ
                            && top_root != Some(occ_id)
                            && top_z < occ_z
                        {
                            continue;
                        }
                    }
                    let Some(sb) = tree.node_screen_bounds(nid) else {
                        continue;
                    };
                    let lb: LayoutBox = node.get_layout_box();
                    let view_w: f32 = lb.get_content_bounds().get_width().max(1.0);
                    let view_h: f32 = lb.get_content_bounds().get_height().max(1.0);
                    let total_w: f32 = lb.get_content_size().get_width();
                    let total_h: f32 = node
                        .virtual_scroll_metrics()
                        .map(|(_, vh): (f32, f32)| vh)
                        .unwrap_or_else(|| lb.get_content_size().get_height());
                    let max_x: f32 = (total_w - view_w).max(0.0);
                    let max_y: f32 = (total_h - view_h).max(0.0);
                    if max_x <= 1.0 && max_y <= 1.0 {
                        continue;
                    }
                    let mut enc_v: Option<(NodeId, Point, f32)> = None;
                    let mut enc_h: Option<(NodeId, Point, f32)> = None;
                    let self_barrier: bool = matches!(node.get_kind(), NodeKind::Portal)
                        || node.style_ref().layout_ref().get_position() == Position::Fixed;
                    if !self_barrier {
                        let mut cur: Option<NodeId> = node.parent_id();
                        while let Some(aid) = cur {
                            let Some(anc) = tree.get_node(aid) else {
                                break;
                            };
                            if anc.style_ref().layout_ref().get_overflow() == Overflow::Scroll
                                && let Some(anc_b) = tree.node_screen_bounds(aid)
                            {
                                let anc_bw: f32 =
                                    anc.style_ref().paint_ref().get_border().get_width();
                                let anc_lb: LayoutBox = anc.get_layout_box();
                                let anc_vh: f32 = anc_lb.get_content_bounds().get_height().max(1.0);
                                let anc_vw: f32 = anc_lb.get_content_bounds().get_width().max(1.0);
                                let anc_th: f32 = anc
                                    .virtual_scroll_metrics()
                                    .map(|(_, vh): (f32, f32)| vh)
                                    .unwrap_or_else(|| anc_lb.get_content_size().get_height());
                                let anc_tw: f32 = anc_lb.get_content_size().get_width();
                                let anc_max_y: f32 = (anc_th - anc_vh).max(0.0);
                                let anc_max_x: f32 = (anc_tw - anc_vw).max(0.0);
                                let anc_inner_h: f32 = (anc_b.get_height() - anc_bw * 2.0).max(1.0);
                                let anc_inner_w: f32 = (anc_b.get_width() - anc_bw * 2.0).max(1.0);
                                if enc_v.is_none()
                                    && anc_max_y > 1.0
                                    && sb.get_height() >= anc_inner_h - 4.0
                                {
                                    enc_v = Some((aid, anc_lb.get_scroll_offset(), anc_max_y));
                                }
                                if enc_h.is_none()
                                    && anc_max_x > 1.0
                                    && sb.get_width() >= anc_inner_w - 4.0
                                {
                                    enc_h = Some((aid, anc_lb.get_scroll_offset(), anc_max_x));
                                }
                            }
                            let anc_barrier: bool = matches!(anc.get_kind(), NodeKind::Portal)
                                || anc.style_ref().layout_ref().get_position() == Position::Fixed;
                            if anc_barrier {
                                break;
                            }
                            cur = anc.parent_id();
                        }
                    }
                    out.push(ScrollInvarianceTarget {
                        node_id: nid,
                        orig_offset: lb.get_scroll_offset(),
                        max_scroll_x: max_x,
                        max_scroll_y: max_y,
                        enclosing_v: enc_v,
                        enclosing_h: enc_h,
                    });
                }
                out
            },
            Vec::new(),
        );
        let mut findings: Vec<UiAnomalyFinding> = Vec::new();
        for target in targets.into_iter() {
            let ScrollInvarianceTarget {
                node_id: nid,
                orig_offset: orig_off,
                max_scroll_x: max_x,
                max_scroll_y: max_y,
                enclosing_v: enc_v,
                enclosing_h: enc_h,
            } = target;
            if max_x > 1.0 {
                let v_driver: Option<(NodeId, Point, f32)> = if max_y > 1.0 {
                    Some((nid, orig_off, max_y))
                } else {
                    enc_v
                };
                if let Some((v_node, v_orig, v_max)) = v_driver {
                    let steps: [f32; 3] = [0.0, v_max * 0.5, v_max];
                    let mut baseline_h_y: Option<f32> = None;
                    for &sy in steps.iter() {
                        app.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                tree.set_scroll_offset(v_node, Point::new(v_orig.get_x(), sy));
                            },
                            (),
                        );
                        let _: Result<FrameStats, PlatformError> = app.step_frame();
                        let step_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::audit_scrollbar_alignment(
                                    tree,
                                    app.get_renderer().get_display_list(),
                                    viewport,
                                )
                            },
                            Vec::new(),
                        );
                        findings.extend(step_findings);
                        if let Some((_, h_thumb)) =
                            Self::sample_rendered_scrollbar_thumb(app, nid, false)
                        {
                            let cur_y: f32 = h_thumb.get_y();
                            if let Some(base_y) = baseline_h_y {
                                let delta_y: f32 = (cur_y - base_y).abs();
                                if delta_y > ANOMALY_DEFAULT_MAX_SCROLLBAR_INVARIANCE_DRIFT {
                                    findings.push(UiAnomalyFinding::new(
                                        UiAnomalyRule::ScrollbarAlignmentDrift,
                                        UiAnomalySeverity::Error,
                                        Some(nid.get_index()),
                                        Some(v_node.get_index()),
                                        AiRect::from_rect(h_thumb),
                                        format!(
                                            "Horizontal scrollbar y shifted by {:.2}dp (baseline={:.1}, at scroll_y={:.1} got {:.1}) on node #{} driven by node #{}",
                                            delta_y,
                                            base_y,
                                            sy,
                                            cur_y,
                                            nid.get_index(),
                                            v_node.get_index()
                                        ),
                                    ));
                                }
                            } else {
                                baseline_h_y = Some(cur_y);
                            }
                        }
                    }
                    app.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            tree.set_scroll_offset(v_node, v_orig);
                        },
                        (),
                    );
                    let _: Result<FrameStats, PlatformError> = app.step_frame();
                }
            }
            if max_y > 1.0 {
                let h_driver: Option<(NodeId, Point, f32)> = if max_x > 1.0 {
                    Some((nid, orig_off, max_x))
                } else {
                    enc_h
                };
                if let Some((h_node, h_orig, h_max)) = h_driver {
                    let steps: [f32; 3] = [0.0, h_max * 0.5, h_max];
                    let mut baseline_v_x: Option<f32> = None;
                    for &sx in steps.iter() {
                        app.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                tree.set_scroll_offset(h_node, Point::new(sx, h_orig.get_y()));
                            },
                            (),
                        );
                        let _: Result<FrameStats, PlatformError> = app.step_frame();
                        let step_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
                            |tree: &SceneTree| {
                                Self::audit_scrollbar_alignment(
                                    tree,
                                    app.get_renderer().get_display_list(),
                                    viewport,
                                )
                            },
                            Vec::new(),
                        );
                        findings.extend(step_findings);
                        if let Some((_, v_thumb)) =
                            Self::sample_rendered_scrollbar_thumb(app, nid, true)
                        {
                            let cur_x: f32 = v_thumb.get_x();
                            if let Some(base_x) = baseline_v_x {
                                let delta_x: f32 = (cur_x - base_x).abs();
                                if delta_x > ANOMALY_DEFAULT_MAX_SCROLLBAR_INVARIANCE_DRIFT {
                                    findings.push(UiAnomalyFinding::new(
                                        UiAnomalyRule::ScrollbarAlignmentDrift,
                                        UiAnomalySeverity::Error,
                                        Some(nid.get_index()),
                                        Some(h_node.get_index()),
                                        AiRect::from_rect(v_thumb),
                                        format!(
                                            "Vertical scrollbar x shifted by {:.2}dp (baseline={:.1}, at scroll_x={:.1} got {:.1}) on node #{} driven by node #{}",
                                            delta_x,
                                            base_x,
                                            sx,
                                            cur_x,
                                            nid.get_index(),
                                            h_node.get_index()
                                        ),
                                    ));
                                }
                            } else {
                                baseline_v_x = Some(cur_x);
                            }
                        }
                    }
                    app.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            tree.set_scroll_offset(h_node, h_orig);
                        },
                        (),
                    );
                    let _: Result<FrameStats, PlatformError> = app.step_frame();
                }
            }
        }
        let frame_id: u64 = app.get_renderer().get_frame_index();
        let scene_rev: u64 = app.get_last_rendered_revision();
        UiAnomalyReport::from_findings(frame_id, scene_rev, viewport, 0, findings)
    }
}
