use super::*;

/// Context-family and CPU-mirror helpers for `ShowcaseWebPresentationPath`.
impl ShowcaseWebPresentationPath {
    /// Returns the locked HTML5 `<canvas>` context family required by this presentation path.
    ///
    /// # Returns
    ///
    /// - `ShowcaseWebCanvasContextFamily` - `WebGl2` for `GpuDirect`/`GpuUpload`, or `Canvas2d` for `Canvas2d`.
    #[must_use]
    pub fn context_family(self) -> ShowcaseWebCanvasContextFamily {
        match self {
            Self::GpuDirect | Self::GpuUpload => ShowcaseWebCanvasContextFamily::WebGl2,
            Self::Canvas2d => ShowcaseWebCanvasContextFamily::Canvas2d,
        }
    }

    /// Returns whether this presentation path maintains a CPU software framebuffer mirror.
    ///
    /// # Returns
    ///
    /// - `bool` - `false` for `GpuDirect`; `true` for `GpuUpload` and `Canvas2d`.
    #[must_use]
    pub fn uses_cpu_mirror(self) -> bool {
        self != Self::GpuDirect
    }
}

/// Default initialization for `ShowcaseWebDualCanvasCoordinator` starting on WebGL2 `GpuUpload`.
impl Default for ShowcaseWebDualCanvasCoordinator {
    /// Creates a dual-canvas coordinator with a single visible WebGL2 foreground canvas.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized coordinator with honest `SubmissionProxy` timing.
    fn default() -> Self {
        Self::with_initial_path(ShowcaseWebPresentationPath::GpuUpload, 1200, 800)
    }
}

/// Independent-canvas pre-warming, atomic frame-boundary handoff, and proxy telemetry methods for `ShowcaseWebDualCanvasCoordinator`.
impl ShowcaseWebDualCanvasCoordinator {
    /// Creates a coordinator starting with `initial_path` on canvas ID `1` (`z_index = 1`, `visible = true`).
    ///
    /// # Arguments
    ///
    /// - `ShowcaseWebPresentationPath` - Initial presentation path.
    /// - `u32` - Initial physical width in pixels.
    /// - `u32` - Initial physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized dual-canvas coordinator.
    #[must_use]
    pub fn with_initial_path(
        initial_path: ShowcaseWebPresentationPath,
        width: u32,
        height: u32,
    ) -> Self {
        let active: ShowcaseWebCanvasSlot = ShowcaseWebCanvasSlot {
            canvas_id: 1,
            context_family: initial_path.context_family(),
            path: initial_path,
            visible: true,
            z_index: 1,
            width: width.max(1),
            height: height.max(1),
            scene_version: 0,
            ready: true,
        };
        Self {
            active,
            standby: None,
            cpu_mirror_active: initial_path.uses_cpu_mirror(),
            timing_source: ShowcaseWebTimingSource::SubmissionProxy,
            next_canvas_id: 2,
            completed_swaps: 0,
            aborted_swaps: 0,
            raf_proxy_ticks: 0,
            last_upload_bytes: 0,
            retired_canvas_ids: Vec::new(),
        }
    }

    /// Returns the currently pending hidden standby `<canvas>` slot, if any.
    ///
    /// # Returns
    ///
    /// - `Option<ShowcaseWebCanvasSlot>` - Pending hidden standby slot.
    #[must_use]
    pub fn standby_slot(&self) -> Option<ShowcaseWebCanvasSlot> {
        let Self { standby, .. } = self;
        *standby
    }

    /// Begins switching to `target_path`, allocating an independent hidden sibling `<canvas>` whenever switching context families (`WebGl2` <-> `Canvas2d`).
    ///
    /// # Arguments
    ///
    /// - `ShowcaseWebPresentationPath` - Candidate presentation path.
    /// - `u32` - Target physical width in pixels.
    /// - `u32` - Target physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an independent hidden standby `<canvas>` was created; `false` when switched in-place within the same context family.
    pub fn begin_switch(
        &mut self,
        target_path: ShowcaseWebPresentationPath,
        width: u32,
        height: u32,
    ) -> bool {
        let target_family: ShowcaseWebCanvasContextFamily = target_path.context_family();
        if self.get_active().get_context_family() == target_family {
            let mut active: ShowcaseWebCanvasSlot = self.get_active();
            active.set_path(target_path);
            active.set_width(width.max(1));
            active.set_height(height.max(1));
            self.set_active(active);
            self.set_cpu_mirror_active(target_path.uses_cpu_mirror());
            if !target_path.uses_cpu_mirror() {
                self.set_last_upload_bytes(0);
            }
            return false;
        }
        let next_id: u64 = self.get_next_canvas_id();
        self.set_next_canvas_id(next_id.saturating_add(1));
        let slot: ShowcaseWebCanvasSlot = ShowcaseWebCanvasSlot {
            canvas_id: next_id,
            context_family: target_family,
            path: target_path,
            visible: false,
            z_index: 0,
            width: width.max(1),
            height: height.max(1),
            scene_version: 0,
            ready: false,
        };
        let Self {
            standby,
            retired_canvas_ids,
            ..
        } = self;
        if let Some(prev_standby) = standby.replace(slot) {
            retired_canvas_ids.push(prev_standby.get_canvas_id());
        }
        true
    }

    /// Marks the hidden standby `<canvas>` as pre-warmed and ready for atomic swap at `(width, height, scene_version)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Rendered candidate physical width.
    /// - `u32` - Rendered candidate physical height.
    /// - `u64` - Rendered candidate scene revision.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if a standby slot was present and marked ready.
    pub fn mark_standby_ready(&mut self, width: u32, height: u32, scene_version: u64) -> bool {
        let Self { standby, .. } = self;
        if let Some(slot) = standby.as_mut() {
            slot.set_width(width.max(1));
            slot.set_height(height.max(1));
            slot.set_scene_version(scene_version);
            slot.set_ready(true);
            true
        } else {
            false
        }
    }

    /// Atomically swaps visibility and `z_index` at a frame boundary once the standby `<canvas>` matches `(expected_width, expected_height, expected_scene_version)`, retiring the old canvas only after commit.
    ///
    /// # Arguments
    ///
    /// - `u32` - Expected physical width in pixels.
    /// - `u32` - Expected physical height in pixels.
    /// - `u64` - Expected scene revision.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when swap committed; `false` when standby was missing or stale (aborting handoff and keeping old canvas active).
    pub fn commit_at_frame_boundary(
        &mut self,
        expected_width: u32,
        expected_height: u32,
        expected_scene_version: u64,
    ) -> bool {
        let matches_frame: bool = self
            .standby_slot()
            .map(|source_val: ShowcaseWebCanvasSlot| {
                source_val.get_ready()
                    && source_val.get_width() == expected_width.max(1)
                    && source_val.get_height() == expected_height.max(1)
                    && source_val.get_scene_version() == expected_scene_version
            })
            .unwrap_or(false);
        if !matches_frame {
            self.abort_switch();
            return false;
        }
        let Some(mut next_active) = ({
            let Self { standby, .. } = self;
            standby.take()
        }) else {
            return false;
        };
        let old_id: u64 = self.get_active().get_canvas_id();
        next_active.set_visible(true);
        next_active.set_z_index(1);
        let uses_mirror: bool = next_active.get_path().uses_cpu_mirror();
        self.set_active(next_active);
        self.set_cpu_mirror_active(uses_mirror);
        self.set_timing_source(ShowcaseWebTimingSource::SubmissionProxy);
        if !uses_mirror {
            self.set_last_upload_bytes(0);
        }
        self.set_completed_swaps(self.get_completed_swaps().saturating_add(1));
        self.get_mut_retired_canvas_ids().push(old_id);
        true
    }

    /// Aborts any pending standby handoff without disturbing the visible active `<canvas>`.
    pub fn abort_switch(&mut self) {
        let prev_standby: Option<ShowcaseWebCanvasSlot> = {
            let Self { standby, .. } = self;
            standby.take()
        };
        if let Some(dropped) = prev_standby {
            self.get_mut_retired_canvas_ids()
                .push(dropped.get_canvas_id());
            self.set_aborted_swaps(self.get_aborted_swaps().saturating_add(1));
        }
    }

    /// Records a browser `requestAnimationFrame` callback strictly as `ShowcaseWebTimingSource::SubmissionProxy`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Framebuffer bytes uploaded on this tick (`0` for `GpuDirect`).
    pub fn record_raf_proxy_tick(&mut self, upload_bytes: u64) {
        self.set_timing_source(ShowcaseWebTimingSource::SubmissionProxy);
        self.set_raf_proxy_ticks(self.get_raf_proxy_ticks().saturating_add(1));
        if self.get_cpu_mirror_active() {
            self.set_last_upload_bytes(upload_bytes);
        } else {
            self.set_last_upload_bytes(0);
        }
    }
}

/// Zero-allocation adaptive telemetry digest builders for `ShowcaseAdaptiveSyncKey`.
impl ShowcaseAdaptiveSyncKey {
    /// Captures a stack-only telemetry digest from `app` and `auto_switch` for native showcase change detection.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active showcase application.
    /// - `bool` - Active `/settings` adaptive auto-switch preference.
    ///
    /// # Returns
    ///
    /// - `Self` - Comparable stack telemetry snapshot.
    #[must_use]
    pub fn capture_app(app: &App, auto_switch: bool) -> Self {
        let metrics: AdaptiveFrameMetrics = app.adaptive_frame_metrics();
        let snap: AdaptiveRouterSnapshot = metrics.get_adaptive_router();
        Self {
            auto_switch,
            active_backend: app.get_renderer().get_active_backend(),
            active_candidate: snap.get_active_candidate(),
            recommended_candidate: snap.get_recommended_candidate(),
            cpu_mirror_active: metrics.get_cpu_mirror_active(),
            timing_source: metrics.get_present_timing_source(),
            upload_strategy: metrics.get_upload_strategy(),
            handoff_successes: snap.get_seamless_handoff_successes(),
            handoff_aborts: snap.get_handoff_aborts(),
            web_path: ShowcaseWebPresentationPath::Canvas2d,
            web_timing: ShowcaseWebTimingSource::Unobservable,
            web_cpu_mirror: false,
            web_completed_swaps: 0,
            web_aborted_swaps: 0,
        }
    }

    /// Captures a stack-only telemetry digest combining `app` and the Web dual-canvas coordinator.
    ///
    /// # Arguments
    ///
    /// - `&App` - Active WebAssembly showcase application.
    /// - `bool` - Active `/settings` adaptive auto-switch preference.
    /// - `&ShowcaseWebDualCanvasCoordinator` - Active dual-canvas coordinator snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Comparable stack telemetry snapshot.
    #[must_use]
    pub fn capture_web(
        app: &App,
        auto_switch: bool,
        coord: &ShowcaseWebDualCanvasCoordinator,
    ) -> Self {
        let base: Self = Self::capture_app(app, auto_switch);
        Self {
            web_path: coord.get_active().get_path(),
            web_timing: coord.get_timing_source(),
            web_cpu_mirror: coord.get_cpu_mirror_active(),
            web_completed_swaps: coord.get_completed_swaps(),
            web_aborted_swaps: coord.get_aborted_swaps(),
            ..base
        }
    }
}

/// Bounded non-reentrant queue operations for `WebDeferredEventQueue`.
impl WebDeferredEventQueue {
    /// Enqueues `event` at the back of the FIFO queue, evicting the oldest entry if the queue reached `WEB_DEFERRED_EVENT_CAP`.
    ///
    /// # Arguments
    ///
    /// - `WebDeferredEvent` - Browser DOM event to buffer.
    pub fn push(&mut self, event: WebDeferredEvent) {
        if self.get_events().len() >= WEB_DEFERRED_EVENT_CAP {
            let _: Option<WebDeferredEvent> = self.get_mut_events().pop_front();
            let next_dropped: u64 = self.get_dropped_overflow().saturating_add(1);
            let _: &mut Self = self.set_dropped_overflow(next_dropped);
        }
        self.get_mut_events().push_back(event);
    }

    /// Drains all currently buffered events in FIFO order into `out` so the queue borrow can be released before dispatching into `App`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<WebDeferredEvent>` - Caller-owned destination vector.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of drained events.
    pub fn drain_into(&mut self, out: &mut Vec<WebDeferredEvent>) -> usize {
        let count: usize = self.get_events().len();
        out.extend(self.get_mut_events().drain(..));
        count
    }

    /// Returns the number of currently buffered deferred events.
    ///
    /// # Returns
    ///
    /// - `usize` - Buffered event count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.get_events().len()
    }

    /// Returns `true` when no deferred events are buffered.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_events().is_empty()
    }

    /// Returns how many oldest events were evicted due to exceeding `WEB_DEFERRED_EVENT_CAP`.
    ///
    /// # Returns
    ///
    /// - `u64` - Total overflow evictions.
    #[must_use]
    pub fn dropped_overflow_count(&self) -> u64 {
        self.get_dropped_overflow()
    }
}
