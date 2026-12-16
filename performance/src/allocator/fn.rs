use super::*;

/// Returns `true` when the `allocation-tracking` global allocator feature is compiled in.
///
/// # Returns
///
/// - `bool` - `true` if `COUNTING_ALLOCATOR` is active as the process `#[global_allocator]`.
#[must_use]
pub(crate) const fn allocation_tracking_active() -> bool {
    cfg!(feature = "allocation-tracking")
}

/// Captures a lock-free point-in-time snapshot of all `CountingAllocator` atomic counters.
///
/// # Returns
///
/// - `RawAllocCounters` - Current monotonic counter values.
#[must_use]
pub(crate) fn snapshot_raw_alloc_counters() -> RawAllocCounters {
    RawAllocCounters::new(
        ALLOC_COUNT.load(Ordering::Relaxed),
        FREE_COUNT.load(Ordering::Relaxed),
        BYTES_ALLOCATED.load(Ordering::Relaxed),
        BYTES_FREED.load(Ordering::Relaxed),
        LIVE_BYTES_DELTA.load(Ordering::Relaxed),
        LIVE_ALLOCS_DELTA.load(Ordering::Relaxed),
        PEAK_LIVE_BYTES.load(Ordering::Relaxed),
    )
}

/// Executes `operation` inside an active `CountingAllocator` scope and returns both its output and exact heap delta.
///
/// # Arguments
///
/// - `CallbackFn` - Closure representing the measured steady-state frame or workload.
///
/// # Returns
///
/// - `(ValueType, AllocationSnapshot)` - Closure output paired with exact allocation counts and bytes.
#[must_use]
pub(crate) fn measure_allocations<ValueType, CallbackFn>(
    operation: CallbackFn,
) -> (ValueType, AllocationSnapshot)
where
    CallbackFn: FnOnce() -> ValueType,
{
    let guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let result: ValueType = operation();
    let snapshot: AllocationSnapshot = guard.elapsed_snapshot();
    drop(guard);
    (result, snapshot)
}

/// Executes one deterministic mount, layout, and full reactive/scene disposal cycle for native heap retention probing.
///
/// # Arguments
///
/// - `&SceneHandle` - Retained scene tree handle reused across probe cycles.
/// - `&mut LayoutEngine` - Layout engine reused across probe cycles.
/// - `ThemeTokens` - Resolved UI theme tokens.
fn run_native_heap_probe_cycle(
    scene: &SceneHandle,
    engine: &mut LayoutEngine,
    tokens: ThemeTokens,
) {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let (scope, root_node): (Scope, NodeId) = Context::with(ctx, || {
        Scope::run(|_: Scope| {
            let tick: Signal<u32> = Signal::new(1);
            let derived: Memo<u32> = Memo::new(move || tick.get().wrapping_mul(3));
            let caption_fn: Box<dyn Fn() -> String> =
                Box::new(move || format!("{BENCH_BADGE} {}", derived.get()));
            let column_style: Style = style! {
                Width::Size(Length::Number(640.0))
                Space::Padding(Edges::all(SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
            };
            let text_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(palette.get_foreground())
            };
            view! {
                column {
                    style: column_style
                    text {
                        style: text_style
                        { caption_fn }
                    }
                    EuvProgress {
                        value: 0.65
                        tokens: tokens
                    }
                }
            }
        })
    });
    let _: LayoutStats = scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![root_node]);
            engine.compute(tree, Size::new(640.0, 360.0))
        },
        LayoutStats::default(),
    );
    scope.dispose();
    scene.with_write(
        |tree: &mut SceneTree| {
            tree.dispose_subtree(root_node);
            let root: NodeId = tree.get_root();
            tree.replace_children(root, Vec::new());
        },
        (),
    );
}

/// Runs a deterministic warmup + multi-cycle mount/layout/dispose probe under `CountingAllocator` to measure real native heap retention.
///
/// # Arguments
///
/// - `u64` - Number of post-warmup lifecycle cycles to execute and drain.
///
/// # Returns
///
/// - `NativeHeapLifecycleProbe` - Measured baseline, post-drain live bytes, per-cycle slope, and peak heap usage.
#[must_use]
pub(crate) fn probe_native_heap_lifecycle(cycles: u64) -> NativeHeapLifecycleProbe {
    let cycle_count: u64 = cycles.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    ReactiveRuntime::reset();
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut engine: LayoutEngine = LayoutEngine::default();
    for _ in 0..2u64 {
        run_native_heap_probe_cycle(&scene, &mut engine, tokens);
    }
    let guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let baseline_raw: RawAllocCounters = snapshot_raw_alloc_counters();
    let baseline_live_bytes: u64 = if baseline_raw.get_live_bytes_delta() > 0 {
        baseline_raw.get_live_bytes_delta() as u64
    } else {
        0
    };
    let baseline_live_allocations: u64 = if baseline_raw.get_live_allocs_delta() > 0 {
        baseline_raw.get_live_allocs_delta() as u64
    } else {
        0
    };
    for _ in 0..cycle_count {
        run_native_heap_probe_cycle(&scene, &mut engine, tokens);
    }
    let after_raw: RawAllocCounters = snapshot_raw_alloc_counters();
    let delta: AllocationSnapshot = after_raw.delta_since(baseline_raw);
    let after_drain_live_bytes: u64 = if after_raw.get_live_bytes_delta() > 0 {
        after_raw.get_live_bytes_delta() as u64
    } else {
        0
    };
    let after_drain_live_allocations: u64 = if after_raw.get_live_allocs_delta() > 0 {
        after_raw.get_live_allocs_delta() as u64
    } else {
        0
    };
    let live_bytes_slope_per_cycle: f64 =
        ((after_drain_live_bytes as f64) - (baseline_live_bytes as f64)) / (cycle_count as f64);
    let live_allocations_slope_per_cycle: f64 = ((after_drain_live_allocations as f64)
        - (baseline_live_allocations as f64))
        / (cycle_count as f64);
    let peak_live_bytes: u64 = delta.get_peak_live_bytes().max(after_drain_live_bytes);
    drop(guard);
    NativeHeapLifecycleProbe {
        cycles: cycle_count,
        baseline_live_bytes,
        after_drain_live_bytes,
        live_bytes_slope_per_cycle,
        baseline_live_allocations,
        after_drain_live_allocations,
        live_allocations_slope_per_cycle,
        peak_live_bytes,
        total_alloc_count: delta.get_alloc_count(),
        total_free_count: delta.get_free_count(),
        total_bytes_allocated: delta.get_bytes_allocated(),
    }
}
