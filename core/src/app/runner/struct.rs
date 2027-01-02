use super::*;

/// Top-level cross-platform application configuration.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct AppConfig {
    /// Primary window creation settings.
    pub(crate) window: WindowConfig,
    /// Clear background color drawn beneath the root scene node.
    #[get(type(copy))]
    pub(crate) clear_color: Color,
    /// Preserves persistent user preferences across app uninstall and reinstall cycles where supported by the OS.
    #[get(type(copy))]
    pub(crate) retain_data_on_uninstall: bool,
    /// Execution mode selecting native windowed presentation (`AppMode::Windowed`, default) or offscreen `HeadlessPlatform` (`AppMode::Headless`).
    #[get(type(copy))]
    pub(crate) mode: AppMode,
}

/// Opt-in per-phase microsecond breakdown for a single `App::step_frame` execution.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct FramePhaseMetrics {
    /// Window command flushing, event polling, and input dispatch duration in microseconds.
    #[get(type(copy))]
    pub(crate) input_us: u64,
    /// Reactive effect flushing, animation/gesture/scroll ticking, and damage collection duration in microseconds.
    #[get(type(copy))]
    pub(crate) reactive_us: u64,
    /// `LayoutEngine::compute` pass duration in microseconds.
    #[get(type(copy))]
    pub(crate) layout_us: u64,
    /// Display-list compilation duration in microseconds when timed separately (`0` when combined into `raster_us`).
    #[get(type(copy))]
    pub(crate) paint_list_us: u64,
    /// Unified render pass (`Renderer::render_frame`) duration in microseconds.
    #[get(type(copy))]
    pub(crate) raster_us: u64,
    /// Native surface / framebuffer region presentation duration in microseconds.
    #[get(type(copy))]
    pub(crate) present_us: u64,
}

/// Unified per-frame diagnostic telemetry covering phase timings, damage ratio, redraw cause, and idle-aware FPS.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct FrameTelemetry {
    /// Monotonic frame identifier matching `FrameStats::get_frame_index()`.
    #[get(type(copy))]
    pub(crate) frame_id: u64,
    /// Microsecond breakdown across pipeline phases (zeroed when telemetry timing is disabled).
    #[get(type(copy))]
    pub(crate) phases: FramePhaseMetrics,
    /// Fraction of physical viewport area rasterized (`0.0` when idle, `(0.0..=1.0]` when rendered).
    #[get(type(copy))]
    pub(crate) dirty_area_ratio: f32,
    /// Diagnostic reason when the frame promoted to full-viewport redraw (`FullRedrawReason::None` for partial or idle).
    #[get(type(copy))]
    pub(crate) full_redraw_reason: FullRedrawReason,
    /// Effective target cadence in Hertz (`min(fps_limit, display_refresh_rate_hz)` or `display_refresh_rate_hz`).
    #[get(type(copy))]
    pub(crate) target_hz: f32,
    /// Active presented frames per second (`0.0` while idle, smoothed active present cadence while rendering).
    #[get(type(copy))]
    pub(crate) present_fps: f32,
    /// Whether this frame skipped rendering because the scene was clean or rate-capped.
    #[get(type(copy))]
    pub(crate) is_idle: bool,
    /// Number of scene nodes recomputed during layout.
    #[get(type(copy))]
    pub(crate) layout_nodes: usize,
    /// Number of display-list draw commands executed.
    #[get(type(copy))]
    pub(crate) draw_commands: usize,
    /// Number of physical pixels shaded.
    #[get(type(copy))]
    pub(crate) pixels_shaded: usize,
    /// Native display target refresh mode in Hertz (distinct from callback and completed frame rates).
    #[get(type(copy))]
    pub(crate) target_refresh_mode_hz: f32,
    /// Measured host frame-callback tick rate in Hertz when `has_callback_sample` is `true`.
    #[get(type(copy))]
    pub(crate) callback_rate_hz: f32,
    /// True when `callback_rate_hz` reflects an active measured sample rather than idle no-sample.
    #[get(type(copy))]
    pub(crate) has_callback_sample: bool,
    /// Measured completed & presented frame rate in Hertz when `has_completed_sample` is `true` (`0.0` / idle when skipped).
    #[get(type(copy))]
    pub(crate) completed_frame_rate_hz: f32,
    /// True when `completed_frame_rate_hz` holds a live non-idle completed frame sample.
    #[get(type(copy))]
    pub(crate) has_completed_sample: bool,
    /// Monotonic presentation timestamp in nanoseconds when `has_present_timestamp` is `true`.
    #[get(type(copy))]
    pub(crate) present_timestamp_ns: u64,
    /// True when this frame completed submission with a valid monotonic presentation timestamp.
    #[get(type(copy))]
    pub(crate) has_present_timestamp: bool,
    /// Explicit frame submission outcome separating idle skip, submitted, and retryable submit failure.
    #[get(type(copy))]
    pub(crate) submit_outcome: FrameSubmitOutcome,
    /// True when this frame took the composite-only fast path without layout or full repaint.
    #[get(type(copy))]
    pub(crate) composite_only: bool,
    /// Cumulative layout telemetry snapshot (`invalidations`, `passes`, `changed_passes`, `changed_nodes_total`).
    #[get(type(copy))]
    pub(crate) layout_telemetry: LayoutTelemetry,
}

/// Unified cross-platform application runtime orchestrating platform events, reactivity, layout, and rendering.
#[derive(CustomDebug, Data)]
pub struct App {
    /// Application configuration.
    pub(crate) config: AppConfig,
    /// Active direct OS or headless platform backend.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) platform: Box<dyn PlatformBackend>,
    /// Primary window live state.
    #[get(type(copy))]
    pub(crate) window_state: WindowState,
    /// Shared scene tree handle.
    pub(crate) scene: SceneHandle,
    /// Framework context carrying reactive breakpoint, theme, gesture, and safe-area signals.
    pub(crate) context: Context,
    /// Deterministic cross-platform layout engine.
    pub(crate) layout_engine: LayoutEngine,
    /// Multi-mode rendering pipeline (`Auto`, `Software`, `Hardware`, `Hybrid`).
    pub(crate) renderer: Renderer,
    /// Queued imperative window commands awaiting dispatch.
    pub(crate) command_queue: WindowCommandQueue,
    /// Local key-value storage service.
    pub(crate) storage: StorageStore,
    /// Flag indicating whether the application loop should keep running.
    #[get(type(copy))]
    pub(crate) running: bool,
    /// Pending damage region for the next rendered frame.
    #[get(type(copy))]
    pub(crate) pending_damage: DamageRegion,
    /// Real-time polled keyboard, pointer, and scroll state for game loops and interactive viewports.
    pub(crate) input_state: InputState,
    /// Fixed-timestep accumulator and FPS telemetry clock for real-time game rendering.
    #[get(type(copy))]
    pub(crate) frame_clock: FrameClock,
    /// Platform-native services hub (permissions, protocol registration, Dynamic Island, haptics, tray, A11y).
    pub(crate) services: PlatformServiceHub,
    /// Shared dynamic update hub for live component-level and page-level OTA updates.
    pub(crate) dynamic_hub: DynamicUpdateHub,
    /// Last scene revision that was rasterized and presented, enabling zero-cost idle frame skipping.
    #[get(type(copy))]
    pub(crate) last_rendered_revision: u64,
    /// Most recently submitted OS/Web cursor icon to avoid redundant platform cursor calls.
    #[get(type(copy))]
    pub(crate) last_cursor: CursorIcon,
    /// Whether the primary pointer was last observed inside the active window viewport bounds.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pointer_inside_window: bool,
    /// Attached real-time game engine hosts receiving automatic OS input forwarding.
    #[debug(skip)]
    pub(crate) game_hosts: Vec<GameEngineHost>,
    /// Active touch pointer identifier currently driving single-finger pan scrolling.
    #[get(skip)]
    pub(crate) touch_drag_pointer_id: Option<u64>,
    /// Starting touch coordinate for mobile pan-to-scroll detection.
    #[get(skip)]
    pub(crate) touch_drag_origin: Option<Point>,
    /// Previous touch coordinate for incremental mobile scroll deltas.
    #[get(skip)]
    pub(crate) touch_drag_last: Option<Point>,
    /// Whether the active touch gesture has crossed tap slop into pan-scrolling.
    #[get(type(copy))]
    pub(crate) touch_dragging: bool,
    /// Cumulative post-slop drag displacement in logical pixels for the active touch scroll gesture.
    #[get(type(copy))]
    pub(crate) touch_drag_travel: f32,
    /// Locked scroll axis for the active touch drag (`0` = unlocked, `1` = vertical, `2` = horizontal, `3` = free).
    #[get(type(copy))]
    pub(crate) touch_scroll_axis: u8,
    /// Touch pan displacement accumulated during the current frame for jitter-free velocity estimation.
    #[get(type(copy))]
    pub(crate) touch_vel_accum_delta: Point,
    /// Fixed 8-entry stack ring buffer of `(dt_secs, dx, dy)` frame samples preventing thumb-lift backward fling reversals.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) touch_vel_ring: [(f32, f32, f32); 8],
    /// Ring buffer index of the oldest live velocity sample in `0..8`.
    #[get(type(copy))]
    pub(crate) touch_vel_head: usize,
    /// Number of live samples currently stored in `touch_vel_ring` (`0..=8`).
    #[get(type(copy))]
    pub(crate) touch_vel_len: usize,
    /// Elapsed idle seconds since the last touch pan movement while a finger remains held down.
    #[get(type(copy))]
    pub(crate) touch_vel_idle_secs: f32,
    /// Whether the active pointer press grabbed a scrollbar track for thumb dragging.
    #[get(type(copy))]
    pub(crate) scrollbar_dragging: bool,
    /// Active scrollbar thumb drag axis (`0` = none, `1` = vertical, `2` = horizontal).
    #[get(type(copy))]
    pub(crate) scrollbar_drag_axis: u8,
    /// Pointer offset from the grabbed scrollbar thumb's leading edge in logical pixels, ensuring zero-jump dragging.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) scrollbar_grab_offset: f32,
    /// Active selectable `NodeKind::Text` node currently undergoing pointer drag selection.
    #[get(skip)]
    pub(crate) text_selecting_node: Option<NodeId>,
    /// Starting character index anchored at pointer-down for drag text selection.
    #[get(type(copy))]
    pub(crate) text_select_anchor_char: usize,
    /// Consecutive click count on the same selectable text node (`1` = caret, `2` = word, `3` = full node).
    #[get(type(copy))]
    pub(crate) text_click_count: u8,
    /// Most recently clicked selectable text node for multi-click detection.
    #[get(skip)]
    pub(crate) text_last_click_node: Option<NodeId>,
    /// Coordinates of the most recent click on a selectable text node.
    #[get(skip)]
    pub(crate) text_last_click_pos: Option<Point>,
    /// Elapsed seconds since the most recent click on a selectable text node.
    #[get(type(copy))]
    pub(crate) text_last_click_age_secs: f32,
    /// Active mobile touch-selection teardrop handle currently being dragged (`Start` or `End`).
    #[get(skip)]
    pub(crate) touch_sel_drag_handle: Option<TouchSelectionHandleKind>,
    /// Pointer identifier currently driving a mobile selection handle drag or floating toolbar press.
    #[get(skip)]
    pub(crate) touch_sel_drag_pointer_id: Option<u64>,
    /// Stationary opposite endpoint node anchored during a mobile selection handle drag.
    #[get(skip)]
    pub(crate) touch_sel_fixed_node: Option<NodeId>,
    /// Stationary opposite endpoint character index anchored during a mobile selection handle drag.
    #[get(type(copy))]
    pub(crate) touch_sel_fixed_char: usize,
    /// Vertical offset from the grabbed teardrop handle to the text line midpoint for drift-free dragging.
    #[get(type(copy))]
    pub(crate) touch_sel_grab_offset_y: f32,
    /// Floating mobile selection toolbar button currently pressed awaiting release.
    #[get(skip)]
    pub(crate) touch_sel_toolbar_pressed: Option<TouchSelectionToolbarAction>,
    /// Active multi-touch / pointer contact map keyed by `pointer_id` for pinch & swipe recognition.
    pub(crate) active_pointers: SmallPointerMap<Point>,
    /// Device kind recorded per active `pointer_id` for deterministic touch vs mouse separation.
    pub(crate) active_pointer_devices: SmallPointerMap<PointerDevice>,
    /// Initial contact point of the active single-pointer gesture stroke.
    #[get(skip)]
    pub(crate) gesture_origin: Option<Point>,
    /// Baseline two-finger distance recorded when a pinch gesture starts.
    #[get(type(copy))]
    pub(crate) pinch_base_dist: f32,
    /// Accumulated hold duration in seconds for long-press gesture detection.
    #[get(type(copy))]
    pub(crate) gesture_hold_secs: f32,
    /// Whether `GestureEventKind::LongPress` has already fired for the current press.
    #[get(type(copy))]
    pub(crate) long_press_fired: bool,
    /// Coordinates of the most recent completed clean tap for double-tap detection.
    #[get(skip)]
    pub(crate) last_tap_pos: Option<Point>,
    /// Elapsed seconds since the most recent completed clean tap.
    #[get(type(copy))]
    pub(crate) last_tap_age_secs: f32,
    /// Monotonic gesture event sequence counter.
    #[get(type(copy))]
    pub(crate) gesture_seq: u64,
    /// Inertial touch-scroll fling velocity in logical pixels per second.
    #[get(type(copy))]
    pub(crate) scroll_velocity: Point,
    /// Pointer coordinates where inertial touch-scroll fling originated for hit-target resolution.
    #[get(type(copy))]
    pub(crate) scroll_fling_pos: Point,
    /// Locked innermost scrollable node captured at touch-down to prevent nested scroll penetration.
    #[get(skip)]
    pub(crate) touch_scroll_target: Option<NodeId>,
    /// Remaining smooth-scroll interpolation delta for discrete mouse-wheel notches.
    #[get(type(copy))]
    pub(crate) smooth_scroll_pending: Point,
    /// Current critically-damped velocity in logical pixels per second for C1-continuous smooth scrolling.
    #[get(pub(crate), type(copy))]
    #[get_mut(skip)]
    #[set(pub(crate))]
    pub(crate) smooth_scroll_velocity: Point,
    /// Pointer coordinates captured when smooth wheel scrolling started.
    #[get(type(copy))]
    pub(crate) smooth_scroll_pos: Point,
    /// Locked scroll container target for active smooth wheel interpolation.
    #[get(skip)]
    pub(crate) smooth_scroll_target: Option<NodeId>,
    /// Re-entrancy guard preventing nested `step_frame` execution during macOS live-resize callbacks.
    #[get(type(copy))]
    pub(crate) in_step_frame: bool,
    /// Accumulated blink phase timer in seconds for the focused `NodeKind::Input` caret.
    #[get(type(copy))]
    pub(crate) caret_blink_secs: f32,
    /// When `true`, global swipe gestures are suppressed because the active stroke started in a canvas, slider, or isolated region.
    #[get(type(copy))]
    pub(crate) gesture_suppressed: bool,
    /// Elapsed seconds accumulated for smoothed live FPS telemetry publication.
    #[get(type(copy))]
    pub(crate) fps_accum_secs: f32,
    /// Rendered frame count accumulated inside the current FPS sampling window.
    #[get(type(copy))]
    pub(crate) fps_accum_frames: u32,
    /// Accumulated frame time in seconds used to pace frames when an explicit FPS cap is configured.
    #[get(type(copy))]
    pub(crate) fps_budget_accum: f32,
    /// Whether an editable `NodeKind::Input` currently holds focus and requests the system IME keyboard.
    #[get(type(copy))]
    pub(crate) last_ime_active: bool,
    /// Handle of the `NodeKind::Input` that most recently activated the system IME keyboard.
    #[get(skip)]
    pub(crate) last_ime_node: Option<NodeId>,
    /// Most recently submitted logical screen-space IME anchor rectangle used to emit updates whenever the caret moves or scrolls.
    #[get(type(copy))]
    pub(crate) last_ime_rect: Rect,
    /// Fingerprint `(text_hash, sel_utf16_start, sel_utf16_len)` of the most recently synced OS IME text context.
    #[get(type(copy))]
    pub(crate) last_ime_context_sig: (u64, usize, usize),
    /// Most recently synced native window/layer background color avoiding redundant OS surface updates.
    #[get(skip)]
    pub(crate) last_synced_window_bg: Option<Color>,
    /// Most recently persisted OS launch-background color dispatched via `NATIVE_ACTION_LAUNCH_BG`.
    #[get(skip)]
    pub(crate) last_synced_launch_bg: Option<Color>,
    /// Whether an explicit native live-resize bracket (`Begin..End` or deferred modal command) is currently active.
    #[get(type(copy))]
    pub(crate) live_resize_active: bool,
    /// Preserved horizontal goal coordinate `(node_id, x_px)` across consecutive soft-wrapped vertical caret moves.
    #[get(skip)]
    pub(crate) input_caret_goal_x: Option<(NodeId, f32)>,
    /// Damage region rasterized during the most recent rendered frame for partial native surface presentation.
    #[get(type(copy))]
    pub(crate) last_frame_damage: DamageRegion,
    /// Detected native hardware display refresh rate in Hertz (`60.0` fallback, `120.0`/`144.0`/`180.0`+ on high-refresh screens).
    #[get(type(copy))]
    pub(crate) display_refresh_rate_hz: f32,
    /// Active swapchain presentation synchronization policy (`PresentMode::VSync` device-max-refresh default).
    #[get(type(copy))]
    pub(crate) active_present_mode: PresentMode,
    /// Whether motion animations, smooth scrolling, inertia, or active games were running on the previous frame.
    #[get(type(copy))]
    pub(crate) was_animating: bool,
    /// Cross-platform lifecycle and system event normalizer deduplicating OS notifications.
    pub(crate) system_event_normalizer: SystemEventNormalizer,
    /// Opt-in flag enabling per-phase microsecond timing instrumentation inside `step_frame` (zero syscall overhead when `false`).
    #[get(type(copy))]
    #[set(skip)]
    pub(crate) telemetry_enabled: bool,
    /// Most recently recorded `FrameTelemetry` snapshot.
    #[get(type(copy))]
    pub(crate) last_frame_telemetry: FrameTelemetry,
    /// Pending diagnostic reason associated with `pending_damage` when full-viewport damage was queued before `step_frame`.
    #[get(type(copy))]
    pub(crate) pending_full_redraw_reason: FullRedrawReason,
    /// Logical viewport size rasterized during the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) last_rendered_viewport: Size,
    /// Display DPI scale factor rasterized during the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) last_rendered_scale: f32,
    /// Whether native OS system font metrics were active during the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) last_native_text_metrics: bool,
    /// Active presented frames-per-second rate (`0.0` once idle beyond the sampling window).
    #[get(type(copy))]
    pub(crate) active_present_fps: f32,
    /// Continuous idle seconds elapsed since the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) idle_secs_since_present: f32,
    /// Whether the most recent `step_frame` call skipped rendering due to a clean idle scene.
    #[get(type(copy))]
    pub(crate) is_idle_frame: bool,
    /// True when the only pending paint was triggered by transitioning the HUD into idle state (prevents `Idle <-> FPS` wakeup ping-pong).
    #[get(type(copy))]
    pub(crate) idle_badge_paint_pending: bool,
    /// Monotonic wall-clock timestamp of the most recent active (non-idle-badge) frame presentation.
    #[cfg(not(target_arch = "wasm32"))]
    #[get(type(copy))]
    pub(crate) last_active_present_at: Option<Instant>,
    /// Toggle enabling surgical pre/post-layout conservative bounds diffing instead of full-screen layout fallback (default `true`).
    #[get(type(copy))]
    #[set(skip)]
    pub(crate) partial_layout_damage: bool,
    /// Optional opaque owner tag for the root mount scope created by `App::mount`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) mount_owner_tag: Option<u64>,
    /// Optional disposal cleanup for the root mount scope created by `App::mount`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) mount_cleanup: Option<Box<dyn FnOnce()>>,
    /// True while the application is frozen in background (zero CPU ticks, zero layout/paint/GPU work).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) background_frozen: bool,
    /// True on the first frame after returning from background so elapsed sleep time clamps to `dt = 0.0`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) resume_zero_dt_pending: bool,
    /// Opaque owner tags frozen exclusively by background entry (leaving pre-frozen router pages untouched).
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) background_frozen_tags: Vec<u64>,
    /// Deterministic gesture arbitration arena enforcing priority tiers and touch-slop disambiguation.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) gesture_arena: GestureArena,
    /// Last immersive fullscreen state synchronized with the platform backend.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_immersive_fullscreen: bool,
    /// Whether the active Full-App WASM guest currently holds host OS immersive fullscreen.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) guest_immersive_fullscreen: bool,
    /// Most recently observed input pointer device kind (`Mouse`, `Touch`, or `Pen`).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_pointer_device: PointerDevice,
    /// Monotonic frame timestamp in nanoseconds of the most recent active touch contact or touch fling step.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_touch_event_ns: u64,
    /// Surface presentation generation and automatic same-generation submit-failure retry tracker.
    pub(crate) surface_present: SurfacePresentState,
    /// Bounded, cancellable, context-validated route pre-warming pipeline.
    pub(crate) route_prewarmer: RoutePrewarmer,
    /// Unified deterministic page lifecycle controller (`Freeze`, `Resume`, `Evict`, `Destroy`, generation guards).
    pub(crate) page_lifecycle: PageLifecycleController,
    /// Low-overhead single-owner framework resource ownership and leak accountant.
    pub(crate) resource_accountant: ResourceAccountant,
    /// Accumulated elapsed seconds inside the current callback-rate measurement window.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) callback_accum_secs: f32,
    /// Callback invocations counted inside the current callback-rate measurement window.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) callback_accum_ticks: u32,
    /// Most recently measured host callback cadence in Hertz.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_callback_rate_hz: f32,
    /// Whether `last_callback_rate_hz` holds a fresh measured callback rate sample.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) has_callback_rate_sample: bool,
    /// Monotonic application clock in nanoseconds used for deterministic present timestamps and accounting grace periods.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) monotonic_clock_ns: u64,
    /// Persistent per-frame scratch buffers reused across `step_frame` and input dispatch for zero steady-state heap allocations.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) frame_arena: AppFrameArena,
    /// Fixed 4-sample monotonic input timestamp ring `(ts_ns, x, y)` for phase-aligned resampling toward `target_present_time_ns`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) input_resample_ring: [(u64, f32, f32); 4],
    /// Next write index into `input_resample_ring` in `0..4`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) input_resample_head: usize,
    /// Number of valid monotonic samples currently stored in `input_resample_ring` (`0..=4`).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) input_resample_len: usize,
    /// Monotonic timestamp in nanoseconds of the previous scroll event for precision-trackpad vs discrete-wheel classification.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_scroll_ts_ns: u64,
    /// Bounded multi-rect dirty set computed during the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) last_dirty_rect_set: DirtyRectSet,
    /// Adaptive dirty-region submission strategy selected for the most recent rendered frame.
    #[get(type(copy))]
    pub(crate) last_dirty_strategy: DirtyRectStrategy,
    /// Bounded retained page/scroll layer registry preserving scroll offsets, focus, and animation timelines across route switches.
    pub(crate) retained_layers: RetainedLayerRegistry,
    /// Boxed hysteresis-guarded EWMA + p95 frame-budget stabilizer scaling only internal 3D/water offscreen workload under sustained frame-miss risk while preserving 100% lossless UI/text/vector 1:1 physical pixels.
    #[get(skip)]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) frame_budget_stabilizer: Box<FrameBudgetStabilizer>,
    /// Optional Full-App Dynamic WASM hot-swap orchestrator bound to this application host.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) guest_hot_swap: Option<Rc<RefCell<GuestHotSwapManager>>>,
    /// Optional callback capturing built-in native UI state before transitioning to a hot-loaded guest module.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) native_state_snapshot: Option<NativeStateSnapshotHook>,
    /// Optional callback restoring state back into the built-in native UI when rolling back from a guest module.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) native_state_restore: Option<NativeStateRestoreHook>,
    /// Last verified state envelope captured from native or guest runtime for instant fallback restoration.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) last_guest_envelope: Option<GuestSwapEnvelope>,
    /// True when a newly delivered event or swap requires invoking `GuestHotSwapManager::render_into` on the next frame.
    #[get(type(copy))]
    pub(crate) guest_needs_redraw: bool,
    /// Tracks whether the previous frame was driven by an active guest runtime so external detaches force a clean native redraw.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_guest_was_active: bool,
    /// Optional custom host HTTP callback forwarded into every `AppGuestHostBridge` created for active WASM guests.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) guest_http_handler: Option<ReleaseHttpHandler>,
    /// Optional host callback handling `GuestUpdaterCommand` requests emitted by an active Full-App WASM guest.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) guest_updater_handler: Option<GuestUpdaterCommandHook>,
    /// Last compiled accessibility tree snapshot synchronized to the active `PlatformBackend`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) last_a11y_tree: Option<A11yTree>,
    /// Flag indicating scene or focus mutations occurred since the last accessibility sync.
    #[get(type(copy))]
    pub(crate) a11y_dirty: bool,
    /// Last detected host OS/browser accessibility preferences snapshot.
    #[get(type(copy))]
    pub(crate) last_a11y_prefs: A11yPreferences,
    /// Cached steady-state hover pointer-move hit `(tree_rev, hit_node, cursor, has_move_handler)` to skip redundant hover/cursor/ancestor walks at 480Hz.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) last_pointer_move_cache: Option<(u64, Option<NodeId>, CursorIcon, bool)>,
    /// Node that held keyboard focus immediately before the topmost modal dialog opened, restored upon modal close.
    #[get(skip)]
    pub(crate) pre_modal_focus: Option<NodeId>,
    /// Currently tracked topmost visible modal dialog root node, if any.
    #[get(skip)]
    pub(crate) last_active_modal: Option<NodeId>,
}

/// Native host capability bridge connecting `"euv_host"` WebAssembly guest imports to `App` platform services.
#[derive(Clone, CustomDebug)]
pub struct AppGuestHostBridge {
    /// Monotonic handle allocator for guest-registered RGBA8 textures.
    pub(crate) next_image_id: u64,
    /// Registered RGBA8 image textures keyed by `HostImageId` for zero-copy per-frame `DisplayList` decoding.
    pub(crate) images: HashMap<u64, ImageBuffer>,
    /// Stateful PRNG accumulator backing `random_fill`.
    pub(crate) prng_state: u64,
    /// Monotonic host start instant used to compute nanosecond timestamps across native and WebAssembly targets.
    pub(crate) started_at: MonotonicInstant,
    /// Whether `measure_text` delegates to real host `NativeSystemFont` metrics via `with_native_text_metrics`.
    pub(crate) use_native_text_metrics: bool,
    /// Active DPI scale factor forwarded to `with_native_text_metrics` during `measure_text`.
    pub(crate) scale_factor: f32,
    /// Shared host persistent key-value storage handle backing `storage_op`.
    pub(crate) storage: PlatformStorageHandle,
    /// Monotonic handle allocator for asynchronous host storage and HTTP operations.
    pub(crate) next_async_op_id: u64,
    /// Active HTTP request cooperative cancellation flags keyed by `request_id`.
    pub(crate) active_http_requests: GuestHttpCancelMap,
    /// Latest cached guest UTF-16 IME context `(text, sel_utf16_start, sel_utf16_len)` while a guest input is focused.
    pub(crate) guest_ime_context: Arc<RwLock<Option<GuestImeContext>>>,
    /// Latest cached guest logical IME cursor rectangle while a guest input is focused.
    pub(crate) guest_ime_rect: Arc<RwLock<Option<Rect>>>,
    /// Pending guest IME context update (`Some(Some(...))` to sync, `Some(None)` to clear) forwarded to the host `PlatformBackend`.
    pub(crate) pending_ime_context: PendingGuestImeContextSlot,
    /// Completed asynchronous host events (`StorageResult`, `HttpChunk`, `HttpError`, `ClipboardData`, `AudioEvent`) queued for host/guest delivery.
    pub(crate) pending_host_events: GuestHostEventQueue,
    /// Queued host `WindowCommand` entries emitted by guest `set_cursor`, `set_ime_rect`, and `push_window_command` imports.
    pub(crate) pending_window_commands: Arc<RwLock<Vec<WindowCommand>>>,
    /// Queued `GuestUpdaterCommand` entries emitted by guest updater UI over `push_window_command`.
    pub(crate) pending_updater_commands: Arc<RwLock<Vec<GuestUpdaterCommand>>>,
    /// Optional custom host HTTP transport callback invoked by `http_start` before falling back to native desktop `curl`.
    #[debug(skip)]
    pub(crate) http_handler: Option<ReleaseHttpHandler>,
}

/// Persistent reusable scratch vectors owned by `App` so steady-state frames allocate zero heap buffers.
#[derive(CustomDebug, Default)]
pub(crate) struct AppFrameArena {
    /// Reusable visible portal and backdrop-blur descriptor scratch list.
    pub(crate) visible_portals: Vec<PortalBackdropRegion>,
    /// Reusable overflow backdrop-region scratch buffer for `SceneTree::effect_dependency_damage_with_scratch`.
    pub(crate) effect_regions_scratch: Vec<PortalBackdropRegion>,
    /// Reusable active game viewport dirty rect scratch list.
    pub(crate) game_damage_rects: Vec<Rect>,
    /// Reusable active `GameEngineHost` index scratch list.
    pub(crate) active_host_indices: Vec<usize>,
    /// Reusable clipped scroll container `(node_id, old_bounds)` list whose `DIRTY_SUBTREE_LAYOUT` bit is temporarily stashed during paint-damage collection.
    pub(crate) stashed_scroll_nodes: Vec<(NodeId, Rect)>,
    /// Reusable pre-layout scroll anchor snapshots preserving scrolled viewports across dynamic content height changes.
    pub(crate) scroll_anchors: Vec<ScrollAnchorSnapshot>,
    /// Reusable UI event callback queue avoiding per-pointer-move and per-scroll `Vec` allocations.
    #[debug(skip)]
    pub(crate) callbacks: Vec<(EventHandler, Event)>,
    /// One-frame oscillation breaker suppressing clamp-emitted `EventKind::Scroll` callbacks immediately after a clamp callback mutated layout.
    pub(crate) suppress_clamp_scroll_events: bool,
}

/// Per-node scroll-chain evaluation step separating standard scroll, virtual scroll, parent traversal, and chaining blocks.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ScrollStepOutcome {
    /// Standard scroll update `(next_offset, consumed_x, consumed_y)`.
    pub(crate) std_update: Option<(Point, f32, f32)>,
    /// Virtual scroll update `(next_virtual_y, total_virtual_h, consumed_y)`.
    pub(crate) virtual_update: Option<(f32, f32, f32)>,
    /// True when `next_parent_id` holds a valid ancestor along the scroll chain.
    pub(crate) has_next_parent: bool,
    /// Next ancestor node handle along the scroll chain when `has_next_parent` is `true`.
    pub(crate) next_parent_id: NodeId,
    /// True when this node blocks scroll chaining to outer ancestors.
    pub(crate) blocks_scroll: bool,
}

/// Fused single-borrow pre-tick snapshot collected at the start of `App::step_frame`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FramePreTick {
    /// Whether a live `NodeKind::Input` currently holds keyboard focus.
    pub(crate) has_focused_input: bool,
    /// Whether `ime_node_id` holds a visible non-disabled input node requesting OS IME presentation.
    pub(crate) has_ime_node: bool,
    /// Focused input node handle requesting OS IME presentation when `has_ime_node` is `true`.
    pub(crate) ime_node_id: NodeId,
    /// Screen-space logical bounds of `ime_node_id`.
    pub(crate) ime_rect: Rect,
    /// Resolved frame animation timestep in seconds.
    pub(crate) step_dt: f32,
    /// Whether one or more `NodeTransition`s ticked inside the fused borrow.
    pub(crate) anim_ticked: bool,
    /// Whether active transitions were deferred until after `GameEngineHost::step`.
    pub(crate) pending_game_transitions: bool,
}

/// Stack-first ancestor chain buffer avoiding heap allocations up to 32 tree levels deep.
#[derive(Debug)]
pub(crate) struct AncestorChain {
    /// Inline stack buffer holding the first 32 ancestors (leaf first).
    pub(crate) inline: [NodeId; 32],
    /// Number of valid entries in `inline` when `spill` is empty.
    pub(crate) len: usize,
    /// Heap overflow buffer used only when ancestor depth exceeds 32.
    pub(crate) spill: Vec<NodeId>,
}
