use super::*;

/// Human-readable error formatting for `AutomationError`.
impl fmt::Display for AutomationError {
    /// Formats `AutomationError` into a concise diagnostic string.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting status.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::NodeNotFound(msg) => write!(factor_val, "NodeNotFound: {msg}"),
            Self::AssertionFailed(msg) => write!(factor_val, "AssertionFailed: {msg}"),
            Self::RuntimeError(msg) => write!(factor_val, "RuntimeError: {msg}"),
            Self::Timeout(msg) => write!(factor_val, "Timeout: {msg}"),
        }
    }
}

/// High-level querying, pointer/keyboard/scroll interaction, assertions, and script execution for `UiAutomator`.
impl<'a> UiAutomator<'a> {
    /// Creates a `UiAutomator` attached to `app`.
    ///
    /// # Arguments
    ///
    /// - `&'a mut App` - Mutable application under test.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready UI automation driver.
    #[must_use]
    pub fn new(app: &'a mut App) -> Self {
        Self { app }
    }

    /// Returns a shared reference to the wrapped `App`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `&App` - Wrapped application reference.
    #[must_use]
    pub fn app_ref(&self) -> &App {
        let Self { app } = self;
        app
    }

    /// Returns a mutable reference to the wrapped `App`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator reference.
    ///
    /// # Returns
    ///
    /// - `&mut App` - Wrapped mutable application reference.
    pub fn app_mut(&mut self) -> &mut App {
        let Self { app } = self;
        app
    }

    /// Returns the currently focused `NodeId` in the live `SceneTree`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Option<NodeId>` - Currently focused scene node handle.
    #[must_use]
    pub fn focused_node(&self) -> Option<NodeId> {
        self.app_ref()
            .get_scene()
            .with_read(|tree: &SceneTree| tree.get_focus().focused_node(), None)
    }

    /// Captures the deterministic FNV-1a 64-bit digest of the current rendered RGBA8 framebuffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Framebuffer pixel hash when a software/readback buffer is active.
    #[must_use]
    pub fn capture_frame_hash(&self) -> Option<u64> {
        self.app_ref()
            .get_renderer()
            .framebuffer()
            .map(Framebuffer::fnv1a_hash)
    }

    /// Captures a full `(physical_width, physical_height, rgba8_bytes)` snapshot of the active framebuffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Option<(u32, u32, Vec<u8>)>` - Physical dimensions and cloned RGBA8 pixel buffer.
    #[must_use]
    pub fn capture_rgba_snapshot(&self) -> Option<(u32, u32, Vec<u8>)> {
        self.app_ref()
            .get_renderer()
            .framebuffer()
            .map(|fb: &Framebuffer| (fb.get_width(), fb.get_height(), fb.get_pixels().clone()))
    }

    /// Steps one frame and converts any `PlatformError` into `AutomationError::RuntimeError`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Frame telemetry.
    pub fn step(&mut self) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.step_frame()
            .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))
    }

    /// Queries all currently visible layout nodes matching `selector` directly over `SceneTree` without building a full snapshot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `Vec<AiLayoutNode>` - Matching inspected nodes.
    #[must_use]
    pub fn query_all(&self, selector: &UiSelector) -> Vec<AiLayoutNode> {
        AiSchemaProtocol::query_nodes_direct(self.app_ref(), selector)
    }

    /// Captures a deterministic same-frame AI Schema v2 diagnostic bundle `(frame_id, scene_revision, snapshot, optional_rgba_fnv1a)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `bool` - Whether to include the full recursive `layout_tree`.
    /// - `bool` - Whether to compute a deterministic FNV-1a digest of the matching frame's RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `AiSameFrameCapture` - Synchronized same-frame diagnostic capture.
    #[must_use]
    pub fn capture_same_frame(
        &self,
        include_layout_tree: bool,
        include_rgba_hash: bool,
    ) -> AiSameFrameCapture {
        AiSchemaProtocol::capture_same_frame(
            self.app_ref(),
            include_layout_tree,
            include_rgba_hash,
            None,
        )
    }

    /// Queries the first visible layout node matching `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `Result<AiLayoutNode, AutomationError>` - First matching node or `NodeNotFound`.
    pub fn query(&self, selector: &UiSelector) -> Result<AiLayoutNode, AutomationError> {
        AiSchemaProtocol::query_first_direct(self.app_ref(), selector)
            .ok_or_else(|| AutomationError::NodeNotFound(format!("{selector:?}")))
    }

    /// Returns `true` when at least one visible node matches `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Semantic UI selector.
    ///
    /// # Returns
    ///
    /// - `bool` - Existence flag.
    #[must_use]
    pub fn exists(&self, selector: &UiSelector) -> bool {
        AiSchemaProtocol::exists_direct(self.app_ref(), selector)
    }

    /// Waits up to `max_frames` ticks until `selector` becomes visible.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target selector.
    /// - `usize` - Maximum frames to step before timing out.
    ///
    /// # Returns
    ///
    /// - `Result<AiLayoutNode, AutomationError>` - Matched node or `Timeout`.
    pub fn wait_until(
        &mut self,
        selector: &UiSelector,
        max_frames: usize,
    ) -> Result<AiLayoutNode, AutomationError> {
        for _ in 0..=max_frames {
            if let Ok(node) = self.query(selector) {
                return Ok(node);
            }
            let _: FrameStats = self.step()?;
        }
        Err(AutomationError::Timeout(format!("{selector:?}")))
    }

    /// Waits up to `max_frames` ticks until no visible node matches `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Selector expected to disappear.
    /// - `usize` - Maximum frames to step before timing out.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - `Ok(())` once absent, or `Timeout`.
    pub fn wait_until_not_visible(
        &mut self,
        selector: &UiSelector,
        max_frames: usize,
    ) -> Result<(), AutomationError> {
        for _ in 0..=max_frames {
            if !self.exists(selector) {
                return Ok(());
            }
            let _: FrameStats = self.step()?;
        }
        Err(AutomationError::Timeout(format!(
            "Timed out waiting for node to disappear: {selector:?}"
        )))
    }

    /// Moves the pointer over the center of `selector` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn hover(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        let target: AiLayoutNode = self.query(selector)?;
        let center: Point = target.get_screen_bounds().center();
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        self.step()
    }

    /// Clicks exact logical coordinates `(x, y)` (move + down + up) and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn click_at(&mut self, pos_x: f32, pos_y: f32) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        let point_coords: PointerEvent = PointerEvent::mouse(pos_x, pos_y);
        app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
        self.step()
    }

    /// Clicks the center of `selector` (move + down + up) and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn click(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        let target: AiLayoutNode = self.query(selector)?;
        let center: Point = target.get_screen_bounds().center();
        self.click_at(center.get_x(), center.get_y())
    }

    /// Secondary (right-button) clicks exact logical coordinates `(x, y)` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn right_click_at(
        &mut self,
        pos_x: f32,
        pos_y: f32,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        let secondary_ev: PointerEvent = Self::make_secondary_mouse_event(pos_x, pos_y);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(pos_x, pos_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(wid, secondary_ev));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, secondary_ev));
        self.step()
    }

    /// Secondary (right-button) clicks the center of `selector` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn right_click(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        let target: AiLayoutNode = self.query(selector)?;
        let center: Point = target.get_screen_bounds().center();
        self.right_click_at(center.get_x(), center.get_y())
    }

    /// Dispatches `WindowEvent::PointerLeave` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn pointer_leave(&mut self) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerLeave(wid));
        self.step()
    }

    /// Dispatches `WindowEvent::PointerCancel` for `pointer_id` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `u64` - Cancelled pointer contact identifier.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn pointer_cancel(&mut self, pointer_id: u64) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerCancel(wid, pointer_id));
        self.step()
    }

    /// Moves focus onto the first visible node matching `selector` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target focusable node selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn focus(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        self.click(selector)
    }

    /// Performs two consecutive clicks on `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry after the second click.
    pub fn double_click(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        let _: FrameStats = self.click(selector)?;
        self.click(selector)
    }

    /// Clicks `selector` to focus it, injects `text`, and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target input selector.
    /// - `&str` - UTF-8 text string to type.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn type_text(
        &mut self,
        selector: &UiSelector,
        text: &str,
    ) -> Result<FrameStats, AutomationError> {
        let _: FrameStats = self.click(selector)?;
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
        self.step()
    }

    /// Clicks `selector` to focus it, clears all existing characters via Backspace, and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target input selector.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn clear_input(&mut self, selector: &UiSelector) -> Result<FrameStats, AutomationError> {
        let target: AiLayoutNode = self.query(selector)?;
        let node_id: NodeId = NodeId::new(target.get_node_index(), target.get_generation());
        let char_count: usize = self.app_ref().get_scene().with_read(
            |tree: &SceneTree| match tree.get_node(node_id).map(SceneNode::get_kind) {
                Some(NodeKind::Input(input_state)) => input_state.get_value().chars().count(),
                _ => target
                    .input_value()
                    .map(|label_str: &str| label_str.chars().count())
                    .unwrap_or(0),
            },
            target
                .input_value()
                .map(|content_text: &str| content_text.chars().count())
                .unwrap_or(0),
        );
        let _: FrameStats = self.click(selector)?;
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        for _ in 0..char_count {
            app.dispatch_window_event(WindowEvent::KeyDown(
                wid,
                KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
            ));
            app.dispatch_window_event(WindowEvent::KeyUp(
                wid,
                KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
            ));
        }
        self.step()
    }

    /// Drags between explicit logical coordinates `(from_x, from_y) -> (to_x, to_y)` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `f32` - Start X coordinate.
    /// - `f32` - Start Y coordinate.
    /// - `f32` - End X coordinate.
    /// - `f32` - End Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn drag_points(
        &mut self,
        from_x: f32,
        from_y: f32,
        to_x: f32,
        to_y: f32,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(from_x, from_y),
        ));
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(from_x, from_y),
        ));
        for step_idx in 1..=4 {
            let blend_factor: f32 = (step_idx as f32) * 0.25;
            let px: f32 = from_x + (to_x - from_x) * blend_factor;
            let py: f32 = from_y + (to_y - from_y) * blend_factor;
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
        }
        app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(to_x, to_y)));
        self.step()
    }

    /// Drags from the center of `from` to the center of `to` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Drag start locator.
    /// - `&UiSelector` - Drag end locator.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn drag(
        &mut self,
        from: &UiSelector,
        to: &UiSelector,
    ) -> Result<FrameStats, AutomationError> {
        let start_pt: Point = self.query(from)?.get_screen_bounds().center();
        let end_pt: Point = self.query(to)?.get_screen_bounds().center();
        self.drag_points(
            start_pt.get_x(),
            start_pt.get_y(),
            end_pt.get_x(),
            end_pt.get_y(),
        )
    }

    /// Synthesizes a cross-platform touch or multi-touch gesture at `(x, y)` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `AiGestureKind` - Gesture kind (`Tap`, `DoubleTap`, `Swipe`, `Pinch`, `LongPress`).
    /// - `f32` - Anchor X coordinate.
    /// - `f32` - Anchor Y coordinate.
    /// - `f32` - Swipe X displacement.
    /// - `f32` - Swipe Y displacement.
    /// - `f32` - Pinch scale factor (`<= 0.0` defaults to `1.25`).
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn gesture(
        &mut self,
        kind: AiGestureKind,
        pos_x: f32,
        pos_y: f32,
        dx: f32,
        dy: f32,
        scale: f32,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        match kind {
            AiGestureKind::Tap => {
                let point_coords: PointerEvent = Self::make_touch_event(1, pos_x, pos_y);
                app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
                app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
                self.step()
            }
            AiGestureKind::DoubleTap => {
                let cursor_point: PointerEvent = Self::make_touch_event(1, pos_x, pos_y);
                app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
                app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
                app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
                app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
                self.step()
            }
            AiGestureKind::Swipe => {
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    Self::make_touch_event(1, pos_x, pos_y),
                ));
                for step_idx in 1..=4 {
                    let blend_factor: f32 = (step_idx as f32) * 0.25;
                    app.dispatch_window_event(WindowEvent::PointerMove(
                        wid,
                        Self::make_touch_event(
                            1,
                            pos_x + dx * blend_factor,
                            pos_y + dy * blend_factor,
                        ),
                    ));
                }
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    Self::make_touch_event(1, pos_x + dx, pos_y + dy),
                ));
                self.step()
            }
            AiGestureKind::Pinch => {
                let factor: f32 = if scale > 0.05 { scale } else { 1.25 };
                let half_start: f32 = 40.0;
                let half_end: f32 = (half_start * factor).clamp(8.0, 240.0);
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    Self::make_touch_event(1, pos_x - half_start, pos_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    Self::make_touch_event(2, pos_x + half_start, pos_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    Self::make_touch_event(1, pos_x - half_end, pos_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerMove(
                    wid,
                    Self::make_touch_event(2, pos_x + half_end, pos_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    Self::make_touch_event(1, pos_x - half_end, pos_y),
                ));
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    Self::make_touch_event(2, pos_x + half_end, pos_y),
                ));
                self.step()
            }
            AiGestureKind::LongPress => {
                let sample_point: PointerEvent = Self::make_touch_event(1, pos_x, pos_y);
                app.dispatch_window_event(WindowEvent::PointerDown(wid, sample_point));
                let _: FrameStats = app
                    .step_game_frame(0.5)
                    .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
                app.dispatch_window_event(WindowEvent::PointerUp(wid, sample_point));
                self.step()
            }
        }
    }

    /// Advances `count` UI render frames (`1..=120`) and returns the latest frame telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `usize` - Number of frames to render.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Latest rendered frame telemetry.
    pub fn step_frames(&mut self, count: usize) -> Result<FrameStats, AutomationError> {
        let clamped: usize = count.clamp(1, 120);
        let mut last: FrameStats = FrameStats::default();
        for _ in 0..clamped {
            last = self.step()?;
        }
        Ok(last)
    }

    /// Advances game physics and animation simulation for `frames` ticks of `dt_secs`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `f32` - Per-frame delta time in seconds.
    /// - `usize` - Number of simulation frames (`1..=120`).
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Latest rendered frame telemetry.
    pub fn step_game(
        &mut self,
        dt_secs: f32,
        frames: usize,
    ) -> Result<FrameStats, AutomationError> {
        let clamped: usize = frames.clamp(1, 120);
        let dt: f32 = dt_secs.clamp(0.001, 0.1);
        let Self { app } = self;
        let mut last: FrameStats = FrameStats::default();
        for _ in 0..clamped {
            last = app
                .step_game_frame(dt)
                .map_err(|err: PlatformError| AutomationError::RuntimeError(err.to_string()))?;
        }
        Ok(last)
    }

    /// Advances fixed-timestep frames (`0.016s`) until all scene transitions and scroll inertia settle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `usize` - Maximum number of frames to step (`1..=240`).
    ///
    /// # Returns
    ///
    /// - `Result<usize, AutomationError>` - Total frames stepped before settling (or `max_frames` if still active).
    pub fn settle_animations(&mut self, max_frames: usize) -> Result<usize, AutomationError> {
        let budget: usize = max_frames.clamp(1, HEADLESS_SETTLE_MAX_FRAMES);
        let mut stepped: usize = 0;
        while stepped < budget && self.has_active_motion() {
            let _: FrameStats = self.step_game(HEADLESS_SETTLE_DT_SECS, 1)?;
            stepped += 1;
        }
        Ok(stepped)
    }

    /// Configures the active runtime FPS cap (`None` = unlimited) and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `Option<u32>` - Target FPS cap.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn set_fps_limit(&mut self, fps: Option<u32>) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.set_fps_limit(fps);
        self.step()
    }

    /// Dispatches a keyboard press by key name (`"Enter"`, `"Backspace"`, `"Space"`, `"ArrowRight"`, `"Home"`, `"End"`, `"PageUp"`, `"PageDown"`, `"Back"`, or single char).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&str` - Key name string.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn press_key_name(&mut self, key: &str) -> Result<FrameStats, AutomationError> {
        self.press_key_name_with_modifiers(key, Modifiers::default())
    }

    /// Dispatches a keyboard press by key name with explicit `modifiers` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&str` - Key name string.
    /// - `Modifiers` - Active modifier keys (`shift`, `ctrl`, `alt`, `meta`).
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn press_key_name_with_modifiers(
        &mut self,
        key: &str,
        modifiers: Modifiers,
    ) -> Result<FrameStats, AutomationError> {
        let code: KeyCode = Self::resolve_key_code(key);
        self.press_key_with_modifiers(code, modifiers)
    }

    /// Dispatches a `KeyDown` and `KeyUp` pair for `code` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `KeyCode` - Normalized key code.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn press_key(&mut self, code: KeyCode) -> Result<FrameStats, AutomationError> {
        self.press_key_with_modifiers(code, Modifiers::default())
    }

    /// Dispatches a `KeyDown` and `KeyUp` pair for `code` with explicit `modifiers` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `KeyCode` - Normalized key code.
    /// - `Modifiers` - Active modifier keys.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn press_key_with_modifiers(
        &mut self,
        code: KeyCode,
        modifiers: Modifiers,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(code, modifiers, false),
        ));
        app.dispatch_window_event(WindowEvent::KeyUp(
            wid,
            KeyEvent::new(code, modifiers, false),
        ));
        self.step()
    }

    /// Dispatches direct UTF-8 `TextInput` to the currently focused node without altering focus and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&str` - UTF-8 text payload.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn send_text_input(&mut self, text: &str) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::TextInput(wid, text.to_string()));
        self.step()
    }

    /// Dispatches an `ImeEvent` composition event to the active window and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `ImeEvent` - IME lifecycle, pre-edit, or commit payload.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn dispatch_ime(&mut self, ime: ImeEvent) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Ime(wid, ime));
        self.step()
    }

    /// Scrolls at the center of `selector` by `(dx, dy)` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target scrollable node or descendant.
    /// - `f32` - Horizontal scroll delta.
    /// - `f32` - Vertical scroll delta.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn scroll(
        &mut self,
        selector: &UiSelector,
        dx: f32,
        dy: f32,
    ) -> Result<FrameStats, AutomationError> {
        let center: Point = self.query(selector)?.get_screen_bounds().center();
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(center.get_x(), center.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
        self.step()
    }

    /// Resizes the window to `(width, height, scale)` immediately and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `u32` - Target logical width.
    /// - `u32` - Target logical height.
    /// - `f32` - Target display scale factor.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn resize(
        &mut self,
        width: u32,
        height: u32,
        scale: f32,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.queue_window_command(WindowCommand::SetSize(wid, width, height));
        app.dispatch_window_event(WindowEvent::Resized(wid, width, height, scale));
        self.step()
    }

    /// Updates safe-area insets via `WindowEvent::SafeAreaChanged` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `SafeAreaInsets` - Target logical safe-area insets.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn set_safe_area(&mut self, insets: SafeAreaInsets) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, insets));
        self.step()
    }

    /// Switches OS/system theme via `WindowEvent::ThemeChanged` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `ThemeMode` - Target light or dark system appearance.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn set_theme(&mut self, mode: ThemeMode) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, mode));
        self.step()
    }

    /// Updates window OS focus state via `WindowEvent::Focused` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `bool` - Whether the window has OS input focus.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn set_window_focused(&mut self, focused: bool) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::Focused(wid, focused));
        self.step()
    }

    /// Dispatches `WindowEvent::CloseRequested` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn request_close(&mut self) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::CloseRequested(wid));
        self.step()
    }

    /// Dispatches `WindowEvent::Lifecycle` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `LifecycleEvent` - Application lifecycle state transition.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn dispatch_lifecycle(
        &mut self,
        lifecycle: LifecycleEvent,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.dispatch_window_event(WindowEvent::Lifecycle(lifecycle));
        self.step()
    }

    /// Dispatches `WindowEvent::DeepLink` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `DeepLinkEvent` - Incoming deep-link URI payload.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn dispatch_deep_link(
        &mut self,
        deep_link: DeepLinkEvent,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.dispatch_window_event(WindowEvent::DeepLink(deep_link));
        self.step()
    }

    /// Dispatches `WindowEvent::System` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `SystemEvent` - Normalized cross-platform system event.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn dispatch_system_event(
        &mut self,
        event: SystemEvent,
    ) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.dispatch_window_event(WindowEvent::System(event));
        self.step()
    }

    /// Dispatches any raw `WindowEvent` directly to the wrapped `App` and steps a frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `WindowEvent` - Platform window event to dispatch.
    ///
    /// # Returns
    ///
    /// - `Result<FrameStats, AutomationError>` - Rendered frame telemetry.
    pub fn dispatch_event(&mut self, event: WindowEvent) -> Result<FrameStats, AutomationError> {
        let Self { app } = self;
        app.dispatch_window_event(event);
        self.step()
    }

    /// Asserts that at least one visible node matches `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Expected visible selector.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when visible, `AssertionFailed` otherwise.
    pub fn assert_visible(&self, selector: &UiSelector) -> Result<(), AutomationError> {
        if self.exists(selector) {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected visible node matching {selector:?}"
            )))
        }
    }

    /// Asserts that no visible node overflows the viewport right edge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when zero horizontal overflows exist.
    pub fn assert_no_horizontal_overflow(&self) -> Result<(), AutomationError> {
        let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(self.app_ref(), false);
        let overflow: Option<&AiLayoutAnomaly> =
            snap.get_anomalies()
                .iter()
                .find(|alpha_val: &&AiLayoutAnomaly| {
                    alpha_val.get_kind() == AiAnomalyKind::HorizontalOverflow
                });
        match overflow {
            Some(first_val) => Err(AutomationError::AssertionFailed(
                first_val.get_message().clone(),
            )),
            None => Ok(()),
        }
    }

    /// Asserts that no visible sibling text nodes overlap each other.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when zero sibling text overlaps exist.
    pub fn assert_no_text_overlap(&self) -> Result<(), AutomationError> {
        let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(self.app_ref(), false);
        let overlap: Option<&AiLayoutAnomaly> =
            snap.get_anomalies()
                .iter()
                .find(|alpha_val: &&AiLayoutAnomaly| {
                    alpha_val.get_kind() == AiAnomalyKind::TextOverlap
                });
        match overlap {
            Some(first_val) => Err(AutomationError::AssertionFailed(
                first_val.get_message().clone(),
            )),
            None => Ok(()),
        }
    }

    /// Asserts that no visible node matches `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Selector expected to be absent.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when absent, `AssertionFailed` otherwise.
    pub fn assert_not_visible(&self, selector: &UiSelector) -> Result<(), AutomationError> {
        if !self.exists(selector) {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected no visible node matching {selector:?}"
            )))
        }
    }

    /// Asserts that the first visible node matching `selector` has text or input value equal to `expected`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Target node selector.
    /// - `&str` - Expected exact string value.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when text matches, `AssertionFailed` otherwise.
    pub fn assert_text_equals(
        &self,
        selector: &UiSelector,
        expected: &str,
    ) -> Result<(), AutomationError> {
        let node: AiLayoutNode = self.query(selector)?;
        let actual: Option<&str> = node.text_value().or_else(|| node.input_value());
        if actual == Some(expected) {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected text {:?}, got {:?}",
                expected, actual
            )))
        }
    }

    /// Asserts that the first visible node matching `selector` has text or input value containing `expected_substring`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Target node selector.
    /// - `&str` - Expected substring.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when substring is present, `AssertionFailed` otherwise.
    pub fn assert_text_contains(
        &self,
        selector: &UiSelector,
        expected_substring: &str,
    ) -> Result<(), AutomationError> {
        let node: AiLayoutNode = self.query(selector)?;
        let actual: Option<&str> = node.text_value().or_else(|| node.input_value());
        if actual.is_some_and(|val: &str| val.contains(expected_substring)) {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected text containing {:?}, got {:?}",
                expected_substring, actual
            )))
        }
    }

    /// Asserts that the first visible node matching `selector` currently holds keyboard focus.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Expected focused node selector.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when focused, `AssertionFailed` otherwise.
    pub fn assert_focused(&self, selector: &UiSelector) -> Result<(), AutomationError> {
        let node: AiLayoutNode = self.query(selector)?;
        let expected_id: NodeId = NodeId::new(node.get_node_index(), node.get_generation());
        let actual_id: Option<NodeId> = self.focused_node();
        if actual_id == Some(expected_id) {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected focused node {expected_id:?}, got {actual_id:?}"
            )))
        }
    }

    /// Asserts that exactly `expected_count` visible nodes match `selector`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Target selector.
    /// - `usize` - Expected count of visible matching nodes.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when count matches, `AssertionFailed` otherwise.
    pub fn assert_node_count(
        &self,
        selector: &UiSelector,
        expected_count: usize,
    ) -> Result<(), AutomationError> {
        let actual_count: usize = self.query_all(selector).len();
        if actual_count == expected_count {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Expected {expected_count} nodes matching {selector:?}, got {actual_count}"
            )))
        }
    }

    /// Asserts that zero active scene transitions or scroll inertia animations are running.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when settled, `AssertionFailed` otherwise.
    pub fn assert_no_active_animations(&self) -> Result<(), AutomationError> {
        if !self.has_active_motion() {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Active animations still running (transitions={}, scroll={})",
                self.app_ref().get_scene().has_active_transitions(),
                self.app_ref().has_active_scroll_motion()
            )))
        }
    }

    /// Asserts that the first matching node has non-zero bounds completely inside the current logical viewport.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiSelector` - Target selector.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - Ok when fully within viewport, `AssertionFailed` otherwise.
    pub fn assert_within_viewport(&self, selector: &UiSelector) -> Result<(), AutomationError> {
        let node: AiLayoutNode = self.query(selector)?;
        let bounds: AiRect = node.get_screen_bounds();
        let win: WindowState = self.app_ref().get_window_state();
        let vw: f32 = win.get_logical_width();
        let vh: f32 = win.get_logical_height();
        let tol: f32 = HEADLESS_VIEWPORT_TOLERANCE_PX;
        let inside: bool = bounds.get_width() > 0.0
            && bounds.get_height() > 0.0
            && bounds.get_x() >= -tol
            && bounds.get_y() >= -tol
            && bounds.right() <= vw + tol
            && bounds.bottom() <= vh + tol;
        if inside {
            Ok(())
        } else {
            Err(AutomationError::AssertionFailed(format!(
                "Node {selector:?} bounds ({}, {}, {}x{}) outside viewport ({vw}x{vh})",
                bounds.get_x(),
                bounds.get_y(),
                bounds.get_width(),
                bounds.get_height()
            )))
        }
    }

    /// Runs the unified `UiAnomalyAuditor` across the current live `App` scene tree and active `DisplayList`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiAnomalyAuditConfig` - Audit thresholds and enabled rule toggles.
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report of all detected UI logic anomalies.
    #[must_use]
    pub fn audit_ui_anomalies(&self, config: &UiAnomalyAuditConfig) -> UiAnomalyReport {
        UiAnomalyAuditor::audit_app(self.app_ref(), config)
    }

    /// Runs the unified `UiAnomalyAuditor` with `UiAnomalyAuditConfig::default()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `UiAnomalyReport` - Structured report of all detected UI logic anomalies.
    #[must_use]
    pub fn audit_ui_anomalies_default(&self) -> UiAnomalyReport {
        let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
        UiAnomalyAuditor::audit_app(self.app_ref(), &config_spec)
    }

    /// Runs `audit_ui_anomalies` and asserts cleanliness per `config` (`assert_clean_for`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `&UiAnomalyAuditConfig` - Audit thresholds and warning policy.
    ///
    /// # Returns
    ///
    /// - `Result<(), AutomationError>` - `Ok(())` when clean, or `AssertionFailed` listing all findings.
    pub fn assert_no_ui_anomalies(
        &self,
        config: &UiAnomalyAuditConfig,
    ) -> Result<(), AutomationError> {
        self.audit_ui_anomalies(config).assert_clean_for(config)
    }

    /// Active Rule 7 probe: dispatches wheel events over `inner_scroll_node` at its boundaries and checks `outer_scroll_node` scroll chaining.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `NodeId` - Inner `ScrollView` handle.
    /// - `NodeId` - Enclosing outer `ScrollView` handle.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<UiAnomalyFinding>, AutomationError>` - Empty vector when scroll chaining succeeds, or `ScrollTrapWithoutChaining` findings.
    pub fn audit_scroll_chaining(
        &mut self,
        inner_scroll_node: NodeId,
        outer_scroll_node: NodeId,
    ) -> Result<Vec<UiAnomalyFinding>, AutomationError> {
        let Self { app } = self;
        UiAnomalyAuditor::audit_scroll_chaining(app, inner_scroll_node, outer_scroll_node)
    }

    /// Active Rule 8 probe: clicks `click_pt`, steps 1 frame, and verifies rendered RGBA framebuffer pixels change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `Point` - Logical screen coordinates of the interactive control to click.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<UiAnomalyFinding>, AutomationError>` - Empty vector when RGBA pixels repaint, or a `ReactiveRenderCoherency` finding.
    pub fn audit_click_repaints(
        &mut self,
        click_pt: Point,
    ) -> Result<Vec<UiAnomalyFinding>, AutomationError> {
        let Self { app } = self;
        UiAnomalyAuditor::audit_click_repaints(app, click_pt)
    }

    /// Active Rule 8 probe: locates `selector`, clicks its center, steps 1 frame, and verifies rendered RGBA framebuffer pixels change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiSelector` - Target interactive control selector.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<UiAnomalyFinding>, AutomationError>` - Empty vector when RGBA pixels repaint, or a `ReactiveRenderCoherency` finding.
    pub fn audit_selector_click_repaints(
        &mut self,
        selector: &UiSelector,
    ) -> Result<Vec<UiAnomalyFinding>, AutomationError> {
        let target: AiLayoutNode = self.query(selector)?;
        let center: Point = target.get_screen_bounds().center();
        self.audit_click_repaints(center)
    }

    /// Rule 9 helper: inspects the active frame `DisplayList` within `region` for text occluded by later opaque fills.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `Rect` - Region of interest in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - All `DisplayListZOrder` findings inside `region`.
    #[must_use]
    pub fn audit_display_list_z_order(&self, region: Rect) -> Vec<UiAnomalyFinding> {
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(
            self.app_ref().get_renderer().get_display_list(),
            region,
        )
    }

    /// Active multi-frame stability probe: steps `frames` idle frames and flags nodes whose bounds oscillate beyond `max_bounds_drift_px`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `usize` - Number of idle frames to step (minimum `2`).
    /// - `f32` - Maximum allowed logical pixel drift before flagging `IdleLayoutJitter`.
    ///
    /// # Returns
    ///
    /// - `Result<UiAnomalyReport, AutomationError>` - Stability audit report containing any `IdleLayoutJitter` findings.
    pub fn audit_idle_layout_stability(
        &mut self,
        frames: usize,
        max_bounds_drift_px: f32,
    ) -> Result<UiAnomalyReport, AutomationError> {
        let Self { app } = self;
        UiAnomalyAuditor::audit_idle_layout_stability(app, frames, max_bounds_drift_px)
    }

    /// Audits the active scene tree for unexpectedly large top blank voids above primary content.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    /// - `f32` - Maximum allowed empty top gap in logical pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<UiAnomalyFinding>` - `ExcessiveBlankVoid` findings when content starts below the allowed top gap.
    #[must_use]
    pub fn audit_excessive_blank_void(&self, max_top_void_px: f32) -> Vec<UiAnomalyFinding> {
        let app: &App = self.app_ref();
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
        app.get_scene().with_read(
            |tree: &SceneTree| {
                UiAnomalyAuditor::audit_excessive_blank_void(
                    tree,
                    viewport,
                    safe_area,
                    max_top_void_px,
                )
            },
            Vec::new(),
        )
    }

    /// Executes every step in `script` sequentially and produces a structured `UiTestReport`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable automator.
    /// - `&UiTestScript` - Declarative automation test script.
    ///
    /// # Returns
    ///
    /// - `UiTestReport` - Full pass/fail execution report and final anomaly list.
    pub fn run_script(&mut self, script: &UiTestScript) -> UiTestReport {
        let mut results: Vec<UiStepResult> = Vec::with_capacity(script.get_steps().len());
        let mut passed_steps: usize = 0;
        let mut failed_steps: usize = 0;
        for (idx, step) in script.get_steps().iter().enumerate() {
            #[cfg(not(target_arch = "wasm32"))]
            let started: Instant = Instant::now();
            let outcome: Result<(), AutomationError> = match step {
                UiTestStep::Click { selector } => self.click(selector).map(|_: FrameStats| ()),
                UiTestStep::ClickAt { x: pos_x, y: pos_y } => {
                    self.click_at(*pos_x, *pos_y).map(|_: FrameStats| ())
                }
                UiTestStep::RightClick { selector } => {
                    self.right_click(selector).map(|_: FrameStats| ())
                }
                UiTestStep::RightClickAt { x: pos_x, y: pos_y } => {
                    self.right_click_at(*pos_x, *pos_y).map(|_: FrameStats| ())
                }
                UiTestStep::PointerLeave => self.pointer_leave().map(|_: FrameStats| ()),
                UiTestStep::DoubleClick { selector } => {
                    self.double_click(selector).map(|_: FrameStats| ())
                }
                UiTestStep::Hover { selector } => self.hover(selector).map(|_: FrameStats| ()),
                UiTestStep::Focus { selector } => self.focus(selector).map(|_: FrameStats| ()),
                UiTestStep::TypeText { selector, text } => {
                    self.type_text(selector, text).map(|_: FrameStats| ())
                }
                UiTestStep::ClearInput { selector } => {
                    self.clear_input(selector).map(|_: FrameStats| ())
                }
                UiTestStep::Drag { from, to } => self.drag(from, to).map(|_: FrameStats| ()),
                UiTestStep::Gesture {
                    gesture,
                    x: coord_x,
                    y: coord_y,
                    dx,
                    dy,
                    scale,
                } => self
                    .gesture(*gesture, *coord_x, *coord_y, *dx, *dy, *scale)
                    .map(|_: FrameStats| ()),
                UiTestStep::PressKey { key } => self.press_key_name(key).map(|_: FrameStats| ()),
                UiTestStep::PressKeyWithModifiers {
                    key,
                    shift,
                    ctrl,
                    alt,
                    meta,
                } => self
                    .press_key_name_with_modifiers(key, Modifiers::new(*shift, *ctrl, *alt, *meta))
                    .map(|_: FrameStats| ()),
                UiTestStep::SendTextInput { text } => {
                    self.send_text_input(text).map(|_: FrameStats| ())
                }
                UiTestStep::Scroll { selector, dx, dy } => {
                    self.scroll(selector, *dx, *dy).map(|_: FrameStats| ())
                }
                UiTestStep::Resize {
                    width,
                    height,
                    scale,
                } => self.resize(*width, *height, *scale).map(|_: FrameStats| ()),
                UiTestStep::SetSafeArea {
                    top,
                    right,
                    bottom,
                    left,
                } => self
                    .set_safe_area(SafeAreaInsets::new(*top, *right, *bottom, *left))
                    .map(|_: FrameStats| ()),
                UiTestStep::SetTheme { dark } => {
                    let mode: ThemeMode = if *dark {
                        ThemeMode::Dark
                    } else {
                        ThemeMode::Light
                    };
                    self.set_theme(mode).map(|_: FrameStats| ())
                }
                UiTestStep::SetWindowFocused { focused } => {
                    self.set_window_focused(*focused).map(|_: FrameStats| ())
                }
                UiTestStep::StepFrames { count } => {
                    self.step_frames(*count).map(|_: FrameStats| ())
                }
                UiTestStep::SettleAnimations { max_frames } => {
                    self.settle_animations(*max_frames).map(|_: usize| ())
                }
                UiTestStep::StepGame { dt_secs, frames } => {
                    self.step_game(*dt_secs, *frames).map(|_: FrameStats| ())
                }
                UiTestStep::SetFpsLimit { fps } => self.set_fps_limit(*fps).map(|_: FrameStats| ()),
                UiTestStep::AssertVisible { selector } => self.assert_visible(selector),
                UiTestStep::AssertNotVisible { selector } => self.assert_not_visible(selector),
                UiTestStep::AssertTextEquals { selector, expected } => {
                    self.assert_text_equals(selector, expected)
                }
                UiTestStep::AssertTextContains { selector, expected } => {
                    self.assert_text_contains(selector, expected)
                }
                UiTestStep::AssertFocused { selector } => self.assert_focused(selector),
                UiTestStep::AssertNodeCount { selector, expected } => {
                    self.assert_node_count(selector, *expected)
                }
                UiTestStep::AssertNoActiveAnimations => self.assert_no_active_animations(),
                UiTestStep::AssertWithinViewport { selector } => {
                    self.assert_within_viewport(selector)
                }
                UiTestStep::AssertNoHorizontalOverflow => self.assert_no_horizontal_overflow(),
                UiTestStep::AssertNoTextOverlap => self.assert_no_text_overlap(),
                UiTestStep::AssertNoUiAnomalies => {
                    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
                    self.assert_no_ui_anomalies(&cfg)
                }
            };
            #[cfg(not(target_arch = "wasm32"))]
            let elapsed_us: u64 = started.elapsed().as_micros() as u64;
            #[cfg(target_arch = "wasm32")]
            let elapsed_us: u64 = 0;
            let (ok, err_msg): (bool, Option<String>) = match outcome {
                Ok(()) => {
                    passed_steps += 1;
                    (true, None)
                }
                Err(err) => {
                    failed_steps += 1;
                    (false, Some(err.to_string()))
                }
            };
            results.push(UiStepResult::new(
                idx,
                format!("{step:?}"),
                ok,
                elapsed_us,
                err_msg,
            ));
        }
        let final_snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(self.app_ref(), false);
        UiTestReport::new(
            script.get_name().clone(),
            failed_steps == 0,
            passed_steps,
            failed_steps,
            results,
            final_snap.get_anomalies().clone(),
        )
    }

    /// Returns whether active transitions or scroll inertia are currently running.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Automator reference.
    ///
    /// # Returns
    ///
    /// - `bool` - True while transitions or scroll motion remain active.
    #[must_use]
    fn has_active_motion(&self) -> bool {
        self.app_ref().get_scene().has_active_transitions()
            || self.app_ref().has_active_scroll_motion()
    }

    /// Resolves a symbolic key name into a normalized `KeyCode`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Symbolic key name or single character.
    ///
    /// # Returns
    ///
    /// - `KeyCode` - Resolved key code.
    #[must_use]
    fn resolve_key_code(key: &str) -> KeyCode {
        match key {
            KEY_NAME_ENTER => KeyCode::Enter,
            KEY_NAME_BACKSPACE => KeyCode::Backspace,
            KEY_NAME_DELETE => KeyCode::Delete,
            KEY_NAME_ESCAPE => KeyCode::Escape,
            KEY_NAME_BACK => KeyCode::Back,
            KEY_NAME_TAB => KeyCode::Tab,
            KEY_NAME_SPACE | " " => KeyCode::Space,
            KEY_NAME_ARROW_LEFT => KeyCode::ArrowLeft,
            KEY_NAME_ARROW_RIGHT => KeyCode::ArrowRight,
            KEY_NAME_ARROW_UP => KeyCode::ArrowUp,
            KEY_NAME_ARROW_DOWN => KeyCode::ArrowDown,
            KEY_NAME_HOME => KeyCode::Home,
            KEY_NAME_END => KeyCode::End,
            KEY_NAME_PAGE_UP => KeyCode::PageUp,
            KEY_NAME_PAGE_DOWN => KeyCode::PageDown,
            other => other
                .chars()
                .next()
                .map(KeyCode::Character)
                .unwrap_or(KeyCode::Unknown),
        }
    }

    /// Builds a touch `PointerEvent` for gesture synthesis.
    ///
    /// # Arguments
    ///
    /// - `u64` - Stable touch pointer identifier.
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `PointerEvent` - Constructed touch pointer event.
    #[must_use]
    fn make_touch_event(pid: u64, px: f32, py: f32) -> PointerEvent {
        PointerEvent::new(
            pid,
            PointerDevice::Touch,
            Point::new(px, py),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        )
    }

    /// Builds a secondary (right-button) mouse `PointerEvent`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical X coordinate.
    /// - `f32` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `PointerEvent` - Constructed secondary mouse pointer event.
    #[must_use]
    fn make_secondary_mouse_event(px: f32, py: f32) -> PointerEvent {
        PointerEvent::new(
            0,
            PointerDevice::Mouse,
            Point::new(px, py),
            PointerButton::Secondary,
            1.0,
            Modifiers::default(),
        )
    }
}
