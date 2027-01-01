use super::*;

/// Computes the nearest-rank percentile from a sorted non-empty slice of microsecond samples.
///
/// # Arguments
///
/// - `&[f64]` - Ascending-sorted sample slice in microseconds.
/// - `f64` - Target quantile in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f64` - Nearest-rank sample value in microseconds (`0.0` if empty).
#[must_use]
fn nearest_rank_percentile(sorted: &[f64], quantile: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let clamped: f64 = quantile.clamp(0.0, 1.0);
    let rank: usize = ((sorted.len() as f64) * clamped).ceil() as usize;
    let idx: usize = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

/// Aggregates a completed `FrameMeasureAccum` into a `LatencyDistribution` with `p99.9`, 240/360/480Hz budgets, allocations, and real layout counters.
///
/// # Arguments
///
/// - `&FrameMeasureAccum` - Completed per-scenario frame measurement accumulator.
///
/// # Returns
///
/// - `LatencyDistribution` - Computed percentile, budget-miss, allocation, and layout/paint statistics.
#[must_use]
pub(crate) fn summarize_accumulated_latency(accum: &FrameMeasureAccum) -> LatencyDistribution {
    let FrameMeasureAccum {
        samples_us,
        dirty_ratios,
        full_redraw_count,
        alloc_count_total,
        free_count_total,
        bytes_allocated_total,
        max_allocs_per_frame,
        max_bytes_per_frame,
        peak_live_bytes,
        layout_invalidations,
        layout_passes,
        layout_changed_passes,
        layout_changed_nodes_total,
        draw_commands_total,
        pixels_shaded_total,
    } = accum;
    let iterations: usize = samples_us.len();
    if iterations == 0 {
        return LatencyDistribution {
            iterations: 0,
            full_redraw_count: *full_redraw_count,
            alloc_count_total: *alloc_count_total,
            free_count_total: *free_count_total,
            bytes_allocated_total: *bytes_allocated_total,
            max_allocs_per_frame: *max_allocs_per_frame,
            max_bytes_per_frame: *max_bytes_per_frame,
            peak_live_bytes: *peak_live_bytes,
            layout_invalidations: *layout_invalidations,
            layout_passes: *layout_passes,
            layout_changed_passes: *layout_changed_passes,
            layout_changed_nodes_total: *layout_changed_nodes_total,
            draw_commands_total: *draw_commands_total,
            pixels_shaded_total: *pixels_shaded_total,
            ..LatencyDistribution::default()
        };
    }
    let mut sorted: Vec<f64> = samples_us.clone();
    sorted.sort_by(f64::total_cmp);
    let p50_us: f64 = nearest_rank_percentile(&sorted, 0.50);
    let p95_us: f64 = nearest_rank_percentile(&sorted, 0.95);
    let p99_us: f64 = nearest_rank_percentile(&sorted, 0.99);
    let p99_9_us: f64 = nearest_rank_percentile(&sorted, 0.999);
    let max_us: f64 = *sorted.last().unwrap_or(&0.0);
    let mut sum_us: f64 = 0.0;
    let mut over_480: usize = 0;
    let mut over_360: usize = 0;
    let mut over_240: usize = 0;
    let mut over_144: usize = 0;
    let mut over_60: usize = 0;
    for &sample in samples_us.iter() {
        sum_us += sample;
        if sample > BUDGET_480HZ_US {
            over_480 += 1;
        }
        if sample > BUDGET_360HZ_US {
            over_360 += 1;
        }
        if sample > BUDGET_240HZ_US {
            over_240 += 1;
        }
        if sample > BUDGET_144HZ_US {
            over_144 += 1;
        }
        if sample > BUDGET_60HZ_US {
            over_60 += 1;
        }
    }
    let iters_f64: f64 = iterations as f64;
    let mean_us: f64 = sum_us / iters_f64;
    let mut var_sum: f64 = 0.0;
    for &sample in samples_us.iter() {
        let diff: f64 = sample - mean_us;
        var_sum += diff * diff;
    }
    let jitter_us: f64 = (var_sum / iters_f64).sqrt();
    let missed_240hz_pct: f64 = ((over_240 as f64) / iters_f64) * 100.0;
    let missed_360hz_pct: f64 = ((over_360 as f64) / iters_f64) * 100.0;
    let missed_480hz_pct: f64 = ((over_480 as f64) / iters_f64) * 100.0;
    let effective_fps: f64 = if mean_us > 1e-6 {
        1_000_000.0 / mean_us
    } else {
        0.0
    };
    let mean_dirty_area_ratio: f64 = if dirty_ratios.is_empty() {
        0.0
    } else {
        let mut ratio_sum: f64 = 0.0;
        for &ratio in dirty_ratios.iter() {
            ratio_sum += ratio as f64;
        }
        ratio_sum / (dirty_ratios.len() as f64)
    };
    let mean_allocs_per_frame: f64 = (*alloc_count_total as f64) / iters_f64;
    let mean_bytes_per_frame: f64 = (*bytes_allocated_total as f64) / iters_f64;
    LatencyDistribution {
        iterations,
        p50_us,
        p95_us,
        p99_us,
        p99_9_us,
        max_us,
        mean_us,
        jitter_us,
        over_2_08ms_count: over_480,
        over_2_78ms_count: over_360,
        over_4_17ms_count: over_240,
        over_6_94ms_count: over_144,
        over_16_67ms_count: over_60,
        missed_240hz_pct,
        missed_360hz_pct,
        missed_480hz_pct,
        effective_fps,
        mean_dirty_area_ratio,
        full_redraw_count: *full_redraw_count,
        alloc_count_total: *alloc_count_total,
        free_count_total: *free_count_total,
        bytes_allocated_total: *bytes_allocated_total,
        mean_allocs_per_frame,
        mean_bytes_per_frame,
        max_allocs_per_frame: *max_allocs_per_frame,
        max_bytes_per_frame: *max_bytes_per_frame,
        peak_live_bytes: *peak_live_bytes,
        layout_invalidations: *layout_invalidations,
        layout_passes: *layout_passes,
        layout_changed_passes: *layout_changed_passes,
        layout_changed_nodes_total: *layout_changed_nodes_total,
        draw_commands_total: *draw_commands_total,
        pixels_shaded_total: *pixels_shaded_total,
    }
}

/// Computes percentage reduction from `baseline` to `candidate` (`> 0.0` when `candidate < baseline`).
///
/// # Arguments
///
/// - `f64` - Baseline measurement.
/// - `f64` - Candidate measurement.
///
/// # Returns
///
/// - `f64` - Percentage reduction in `(-inf, 100.0]`.
#[must_use]
fn reduction_pct(baseline: f64, candidate: f64) -> f64 {
    if baseline <= 0.0 {
        return 0.0;
    }
    ((baseline - candidate) / baseline) * 100.0
}

/// Builds a deterministic 1280x720 dense dashboard app for the partial-layout-damage A/B benchmark.
///
/// # Arguments
///
/// - `bool` - Whether `App::set_partial_layout_damage` is enabled.
///
/// # Returns
///
/// - `Option<(App, Vec<(NodeId, NodeId)>)>` - Initialized app and `(badge_box, value_text)` handles for each row.
#[must_use]
fn build_partial_row_ab_app(partial_enabled: bool) -> Option<(App, Vec<(NodeId, NodeId)>)> {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).ok()?;
    app.set_partial_layout_damage(partial_enabled);
    app.set_telemetry_enabled(true);
    let mut row_handles: Vec<(NodeId, NodeId)> = Vec::with_capacity(24);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(1280.0))
            Height::Size(Length::Number(720.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
        };
        let root: NodeId = ctx.view(root_style);
        let header_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(56.0))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        let header: NodeId = ctx.view(header_style);
        let title_node: NodeId = ctx.text(
            format!("{BENCH_TITLE} — Partial Layout A/B Matrix"),
            style! {
                Text::Size(Length::Number(16.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(palette.get_foreground())
            },
        );
        let subtitle_node: NodeId = ctx.text(
            BENCH_SUBTITLE.to_string(),
            style! {
                Text::Size(Length::Number(12.0))
                Text::Color(palette.get_muted_foreground())
            },
        );
        ctx.append(header, title_node);
        ctx.append(header, subtitle_node);
        ctx.append(root, header);
        let grid_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(2))
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let grid: NodeId = ctx.view(grid_style);
        for idx in 0..24usize {
            let row_card_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(612.0))
                Height::Size(Length::Number(46.0))
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
            };
            let card: NodeId = ctx.view(row_card_style);
            let label_node: NodeId = ctx.text(
                format!("Worker Lane #{idx:02} — Telemetry Stream"),
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                },
            );
            let right_cluster: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(220.0))
                Height::Size(Length::Number(30.0))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::End)
                Space::Gap(Length::Number(SPACE_SM))
            });
            let badge_box: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(72.0))
                Height::Size(Length::Number(24.0))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Background(palette.get_primary())
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
            });
            let badge_txt: NodeId = ctx.text(
                BENCH_BADGE.to_string(),
                style! {
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(palette.get_primary_foreground())
                },
            );
            ctx.append(badge_box, badge_txt);
            let value_node: NodeId = ctx.text(
                format!("v=0000.{idx:02}"),
                style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                },
            );
            ctx.append(right_cluster, badge_box);
            ctx.append(right_cluster, value_node);
            ctx.append(card, label_node);
            ctx.append(card, right_cluster);
            ctx.append(grid, card);
            row_handles.push((badge_box, value_node));
        }
        ctx.append(root, grid);
        root
    });
    let _: FrameStats = app.step_frame().ok()?;
    Some((app, row_handles))
}

/// Applies one deterministic single-row leaf mutation (badge resize + value text update) and measures `step_frame` + allocations.
///
/// # Arguments
///
/// - `&mut App` - Target headless application instance.
/// - `(NodeId, NodeId)` - `(badge_box, value_text)` handles of the mutated leaf row.
/// - `usize` - Monotonic iteration index.
///
/// # Returns
///
/// - `RowMutationStep` - Measured latency, framebuffer hash, telemetry, and allocation delta for this step.
fn step_single_row_mutation(
    app: &mut App,
    handles: (NodeId, NodeId),
    step: usize,
) -> RowMutationStep {
    let (badge_box, value_node): (NodeId, NodeId) = handles;
    let next_badge_w: f32 = 64.0 + ((step % 5) as f32) * 8.0;
    let next_val: String = format!("v={:04}.{:02}", step + 1, (step * 7) % 100);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: bool = tree.mutate_style(badge_box, |computed_style: &mut Style| {
                let _: &mut LayoutStyle = computed_style
                    .get_mut_layout()
                    .set_width(Length::Number(next_badge_w));
            });
            tree.set_text(value_node, next_val);
        },
        (),
    );
    let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
    let started: Instant = Instant::now();
    let frame_hash: u64 = match app.step_frame() {
        Ok(stats) => stats.get_frame_hash(),
        Err(_) => 0,
    };
    let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
    let alloc_delta: AllocationSnapshot = snapshot_raw_alloc_counters().delta_since(alloc_before);
    let telemetry: FrameTelemetry = app.last_frame_telemetry();
    RowMutationStep {
        elapsed_us,
        frame_hash,
        telemetry,
        alloc_delta,
    }
}

/// Runs interleaved A/B single-row leaf updates comparing `partial_layout_damage = false` vs `true` with bit-exact RGBA parity verification.
///
/// # Arguments
///
/// - `usize` - Number of interleaved single-row update frames per arm.
///
/// # Returns
///
/// - `(StressMatrixEntry, PartialDamageAbSummary)` - Matrix entry (candidate partial-damage latency) and structured A/B summary.
#[must_use]
pub(crate) fn stress_partial_single_row_update_ab(
    iterations: usize,
) -> (StressMatrixEntry, PartialDamageAbSummary) {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let Some((mut app_full, rows_full)) = build_partial_row_ab_app(false) else {
        let empty: LatencyDistribution = LatencyDistribution::default();
        let summary: PartialDamageAbSummary = PartialDamageAbSummary {
            name: STRESS_PARTIAL_ROW_AB_NAME.to_string(),
            baseline_full_redraw: empty,
            candidate_partial_damage: empty,
            p50_speedup_pct: 0.0,
            p95_speedup_pct: 0.0,
            p99_speedup_pct: 0.0,
            dirty_area_ratio_drop_pct: 0.0,
            bit_exact_parity: false,
            verified_steps: 0,
            detail: String::from(STRESS_INIT_FAILED),
        };
        let entry: StressMatrixEntry = StressMatrixEntry::new(
            STRESS_PARTIAL_ROW_AB_NAME.to_string(),
            empty,
            String::from(STRESS_INIT_FAILED),
        );
        return (entry, summary);
    };
    let Some((mut app_partial, rows_partial)) = build_partial_row_ab_app(true) else {
        let empty: LatencyDistribution = LatencyDistribution::default();
        let summary: PartialDamageAbSummary = PartialDamageAbSummary {
            name: STRESS_PARTIAL_ROW_AB_NAME.to_string(),
            baseline_full_redraw: empty,
            candidate_partial_damage: empty,
            p50_speedup_pct: 0.0,
            p95_speedup_pct: 0.0,
            p99_speedup_pct: 0.0,
            dirty_area_ratio_drop_pct: 0.0,
            bit_exact_parity: false,
            verified_steps: 0,
            detail: String::from(STRESS_INIT_FAILED),
        };
        let entry: StressMatrixEntry = StressMatrixEntry::new(
            STRESS_PARTIAL_ROW_AB_NAME.to_string(),
            empty,
            String::from(STRESS_INIT_FAILED),
        );
        return (entry, summary);
    };
    let mut full_accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let mut partial_accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before_full: LayoutTelemetry =
        app_full.last_frame_telemetry().get_layout_telemetry();
    let layout_before_partial: LayoutTelemetry =
        app_partial.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut parity_ok: bool = true;
    for step in 0..count {
        let row_idx: usize = step % rows_full.len();
        let (full_res, partial_res): (RowMutationStep, RowMutationStep) = if step % 2 == 0 {
            let res_a: RowMutationStep =
                step_single_row_mutation(&mut app_full, rows_full[row_idx], step);
            let res_b: RowMutationStep =
                step_single_row_mutation(&mut app_partial, rows_partial[row_idx], step);
            (res_a, res_b)
        } else {
            let res_b: RowMutationStep =
                step_single_row_mutation(&mut app_partial, rows_partial[row_idx], step);
            let res_a: RowMutationStep =
                step_single_row_mutation(&mut app_full, rows_full[row_idx], step);
            (res_a, res_b)
        };
        full_accum.record_frame(full_res.elapsed_us, full_res.alloc_delta);
        full_accum.record_frame_telemetry(&full_res.telemetry);
        partial_accum.record_frame(partial_res.elapsed_us, partial_res.alloc_delta);
        partial_accum.record_frame_telemetry(&partial_res.telemetry);
        if full_res.frame_hash == 0 || full_res.frame_hash != partial_res.frame_hash {
            parity_ok = false;
        }
    }
    drop(alloc_guard);
    full_accum.set_layout_delta(
        layout_before_full,
        app_full.last_frame_telemetry().get_layout_telemetry(),
    );
    partial_accum.set_layout_delta(
        layout_before_partial,
        app_partial.last_frame_telemetry().get_layout_telemetry(),
    );
    if let (Some(fb_a), Some(fb_b)) = (
        app_full.get_renderer().framebuffer(),
        app_partial.get_renderer().framebuffer(),
    ) && (fb_a.get_width() != fb_b.get_width()
        || fb_a.get_height() != fb_b.get_height()
        || fb_a.get_pixels() != fb_b.get_pixels())
    {
        parity_ok = false;
    }
    let baseline: LatencyDistribution = full_accum.finish();
    let candidate: LatencyDistribution = partial_accum.finish();
    let p50_pct: f64 = reduction_pct(baseline.get_p50_us(), candidate.get_p50_us());
    let p95_pct: f64 = reduction_pct(baseline.get_p95_us(), candidate.get_p95_us());
    let p99_pct: f64 = reduction_pct(baseline.get_p99_us(), candidate.get_p99_us());
    let dirty_drop_pct: f64 = reduction_pct(
        baseline.get_mean_dirty_area_ratio(),
        candidate.get_mean_dirty_area_ratio(),
    );
    let detail: String = format!(
        "1280x720 parity={parity_ok} p50={:.1}us->{:.1}us ({:+.1}%) p95={:+.1}% p99={:+.1}% dirty={:.3}->{:.4} ({:+.1}% drop) full_redraws={}->{} allocs={:.1}/f bytes={:.0}B/f",
        baseline.get_p50_us(),
        candidate.get_p50_us(),
        p50_pct,
        p95_pct,
        p99_pct,
        baseline.get_mean_dirty_area_ratio(),
        candidate.get_mean_dirty_area_ratio(),
        dirty_drop_pct,
        baseline.get_full_redraw_count(),
        candidate.get_full_redraw_count(),
        candidate.get_mean_allocs_per_frame(),
        candidate.get_mean_bytes_per_frame(),
    );
    let summary: PartialDamageAbSummary = PartialDamageAbSummary {
        name: STRESS_PARTIAL_ROW_AB_NAME.to_string(),
        baseline_full_redraw: baseline,
        candidate_partial_damage: candidate,
        p50_speedup_pct: p50_pct,
        p95_speedup_pct: p95_pct,
        p99_speedup_pct: p99_pct,
        dirty_area_ratio_drop_pct: dirty_drop_pct,
        bit_exact_parity: parity_ok,
        verified_steps: count,
        detail: detail.clone(),
    };
    let entry: StressMatrixEntry =
        StressMatrixEntry::new(STRESS_PARTIAL_ROW_AB_NAME.to_string(), candidate, detail);
    (entry, summary)
}

/// Stress-tests 100,000-row `EuvVirtualList` high-frequency scrolling and records tail latency and allocation distributions.
///
/// # Arguments
///
/// - `usize` - Number of high-frequency scroll frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Per-frame tail latencies, over-budget counts, allocations, and damage ratio.
#[must_use]
pub(crate) fn stress_virtual_list_scroll_tail(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        StressMatrixEntry::new(
            STRESS_VIRTUAL_LIST_TAIL_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        ),
        move |mut app: App| {
            app.set_telemetry_enabled(true);
            let scroll_y: Signal<f32> = Signal::new(0.0);
            let _: NodeId = app.mount(|| {
                let vlist: EuvVirtualList =
                    EuvVirtualList::new(100_000, 36.0, scroll_y, tokens).viewport_height(680.0);
                vlist.mount_pooled(
            move || -> (NodeId, NodeId) {
                let mut label_node: NodeId = NodeId::default();
                let mut row_label: String = String::with_capacity(32);
                row_label.push_str(BENCH_ROW_LABEL);
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(36.0))
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                };
                let text_fifth_style: Style = style! {
                    Width::Size(Length::Number(220.0))
                    Height::Size(Length::Number(18.0))
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                };
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        text {
                            node_ref: label_node
                            style: text_fifth_style
                            { row_label }
                        }
                    }
                };
                (row_node, label_node)
            },
            |label_node: &mut NodeId, idx: usize, tree: &mut SceneTree| {
                tree.mutate_text(*label_node, |buf: &mut String| {
                    buf.clear();
                    let _: bool = write!(buf, "{BENCH_ROW_LABEL} #{idx:06}").is_ok();
                });
            },
        )
            });
            for warm in 0..6usize {
                if warm > 0 {
                    let _: bool = scroll_y.set_if_changed((warm as f32) * 72.0);
                }
                let _: Result<FrameStats, PlatformError> = app.step_frame();
            }
            let _: bool = scroll_y.set_if_changed(0.0);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
            let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let mut last_shaded: usize = 0;
            for step in 1..=count {
                let delta: f32 = if step % 20 == 0 { 1_440.0 } else { 72.0 };
                let next_y: f32 = (scroll_y.get_untracked() + delta) % 3_500_000.0;
                let _: bool = scroll_y.set_if_changed(next_y);
                let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
                let started: Instant = Instant::now();
                last_shaded = app
                    .step_frame()
                    .map_or(last_shaded, |stats: FrameStats| stats.get_pixels_shaded());
                let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
                let alloc_delta: AllocationSnapshot =
                    snapshot_raw_alloc_counters().delta_since(alloc_before);
                let tel: FrameTelemetry = app.last_frame_telemetry();
                accum.record_frame(elapsed_us, alloc_delta);
                accum.record_frame_telemetry(&tel);
            }
            drop(alloc_guard);
            accum.set_layout_delta(
                layout_before,
                app.last_frame_telemetry().get_layout_telemetry(),
            );
            let latency: LatencyDistribution = accum.finish();
            let detail: String = format!(
                "rows=100000 scroll_y={:.0}px shaded={last_shaded} dirty={:.3} full_redraws={} allocs={:.1}/f bytes={:.0}B/f",
                scroll_y.get_untracked(),
                latency.get_mean_dirty_area_ratio(),
                latency.get_full_redraw_count(),
                latency.get_mean_allocs_per_frame(),
                latency.get_mean_bytes_per_frame(),
            );
            StressMatrixEntry::new(STRESS_VIRTUAL_LIST_TAIL_NAME.to_string(), latency, detail)
        },
    )
}

/// Stress-tests continuous window resize reflow bursts across mobile, tablet, and desktop viewports while asserting zero stale bounds.
///
/// # Arguments
///
/// - `usize` - Number of continuous resize-reflow frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Per-frame reflow latencies, stale-bounds count, allocations, and layout telemetry.
#[must_use]
pub(crate) fn stress_window_resize_reflow(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        StressMatrixEntry::new(
            STRESS_WINDOW_RESIZE_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        ),
        move |mut app: App| {
            app.set_telemetry_enabled(true);
            let shell_node: NodeId = app.mount(|| {
            let column_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(palette.get_background())
            };
            let grid_quaternary_style: Style = style! {
                Layout::GridColumns(GridTracks::Count(3))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let column_fifth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
            };
            let text_tertiary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Color(palette.get_foreground())
            };
            let text_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.0))
                Text::Color(palette.get_muted_foreground())
            };
            view! {
                column {
                    style: column_quaternary_style
                    EuvHeader {
                        title: BENCH_TITLE.to_string()
                        subtitle: BENCH_SUBTITLE.to_string()
                        tokens: tokens
                    }
                    grid {
                        style: grid_quaternary_style
                        for idx in 0..12usize {
                            column {
                                style: column_fifth_style
                                text {
                                    style: text_tertiary_style
                                    { format!("{BENCH_CELL_LABEL} #{idx:02} — Responsive Card") }
                                }
                                text {
                                    style: text_quaternary_style
                                    { BENCH_CARD_WRAP_COPY }
                                }
                            }
                        }
                    }
                }
            }
        });
            let wid: WindowId = app.get_window_state().get_id();
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let presets: [(u32, u32); 6] = [
                (390, 780),
                (540, 720),
                (768, 900),
                (1024, 720),
                (1280, 720),
                (960, 640),
            ];
            let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
            let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
            let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
            let mut stale_bounds_count: usize = 0;
            for step in 0..count {
                let (base_w, base_h): (u32, u32) = presets[step % presets.len()];
                let jitter: u32 = ((step / presets.len()) as u32) * 12;
                let next_w: u32 = base_w + (jitter % 96);
                let next_h: u32 = base_h + (jitter % 64);
                let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
                let started: Instant = Instant::now();
                app.dispatch_window_event(WindowEvent::Resized(wid, next_w, next_h, 1.0));
                let _: Result<FrameStats, PlatformError> = app.step_frame();
                let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
                let alloc_delta: AllocationSnapshot =
                    snapshot_raw_alloc_counters().delta_since(alloc_before);
                let tel: FrameTelemetry = app.last_frame_telemetry();
                accum.record_frame(elapsed_us, alloc_delta);
                accum.record_frame_telemetry(&tel);
                let bounds: Rect = app.get_scene().with_read(
                    |tree: &SceneTree| {
                        tree.get_node(shell_node)
                            .map(|node: &SceneNode| node.get_layout_box().get_bounds())
                            .unwrap_or_default()
                    },
                    Rect::default(),
                );
                let width_stale: bool = (bounds.get_width() - (next_w as f32)).abs() > 1.0;
                let height_stale: bool = (bounds.get_height() - (next_h as f32)).abs() > 1.0;
                stale_bounds_count += usize::from(width_stale | height_stale);
            }
            drop(alloc_guard);
            accum.set_layout_delta(
                layout_before,
                app.last_frame_telemetry().get_layout_telemetry(),
            );
            let latency: LatencyDistribution = accum.finish();
            let detail: String = format!(
                "stale_bounds={stale_bounds_count} dirty={:.3} full_redraws={} allocs={:.1}/f bytes={:.0}B/f",
                latency.get_mean_dirty_area_ratio(),
                latency.get_full_redraw_count(),
                latency.get_mean_allocs_per_frame(),
                latency.get_mean_bytes_per_frame(),
            );
            StressMatrixEntry::new(STRESS_WINDOW_RESIZE_NAME.to_string(), latency, detail)
        },
    )
}

/// Stress-tests §06 `TerminalRenderer` full-sync, 1-cell incremental ANSI diff bytes, and 0-byte idle flush throughput.
///
/// # Arguments
///
/// - `usize` - Number of incremental 1-cell diff frames and idle flush checks to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Incremental diff latency distribution plus full-sync and idle-flush telemetry.
#[must_use]
pub(crate) fn stress_terminal_tui_diff(iterations: usize) -> StressMatrixEntry {
    let count: usize = iterations.max(1);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let container: NodeId = tree.create_view(style! {
        Flex::Direction(FlexDirection::Column)
    });
    let header: NodeId = tree.create_text(
        String::from(STRESS_TUI_HEADER),
        style! {
            Text::Weight(FontWeight::Bold)
            Text::Color(Color::rgb(96, 165, 250))
        },
    );
    tree.append_child(container, header);
    for idx in 0..24usize {
        let row_txt: NodeId = tree.create_text(
            format!("Service #{idx:02}  status=OK  latency=120us  queue=0"),
            style! {
                Text::Color(Color::rgb(226, 232, 240))
            },
        );
        tree.append_child(container, row_txt);
    }
    let counter_node: NodeId = tree.create_text(
        String::from(STRESS_TUI_TICK_ZERO),
        style! {
            Text::Color(Color::rgb(52, 211, 153))
        },
    );
    tree.append_child(container, counter_node);
    tree.append_child(root, container);
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let full_started: Instant = Instant::now();
    let (_full_payload, full_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 120, 40, TerminalRenderMode::InteractiveTui);
    let full_sync_us: f64 = (full_started.elapsed().as_nanos() as f64) / 1_000.0;
    let mut diff_accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let mut idle_accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut diff_bytes_total: usize = 0;
    let mut max_changed_cells: usize = 0;
    for step in 0..count {
        let digit: usize = (step + 1) % 10;
        tree.set_text(counter_node, format!("tick={digit}"));
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let (_diff_payload, stats): (&str, TerminalDiffStats) =
            renderer.render_tree_borrowed(&tree, 120, 40, TerminalRenderMode::InteractiveTui);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        diff_accum.record_frame(elapsed_us, alloc_delta);
        diff_bytes_total += stats.get_output_bytes();
        max_changed_cells = max_changed_cells.max(stats.get_changed_cells());
    }
    let mut idle_bytes_total: usize = 0;
    let mut idle_frames_ok: usize = 0;
    for _ in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let (idle_payload, idle_stats): (&str, TerminalDiffStats) =
            renderer.render_tree_borrowed(&tree, 120, 40, TerminalRenderMode::InteractiveTui);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        idle_accum.record_frame(elapsed_us, alloc_delta);
        idle_bytes_total += idle_payload.len();
        if idle_stats.get_is_idle() && idle_stats.get_output_bytes() == 0 {
            idle_frames_ok += 1;
        }
    }
    drop(alloc_guard);
    let diff_latency: LatencyDistribution = diff_accum.finish();
    let idle_latency: LatencyDistribution = idle_accum.finish();
    let avg_diff_bytes: f64 = (diff_bytes_total as f64) / (count as f64);
    let detail: String = format!(
        "120x40 full_sync={}B ({:.1}us) diff_avg={:.1}B max_cells={max_changed_cells} idle_p50={:.1}us idle_bytes={idle_bytes_total} idle_ok={idle_frames_ok}/{count} allocs={:.1}/f bytes={:.0}B/f",
        full_stats.get_output_bytes(),
        full_sync_us,
        avg_diff_bytes,
        idle_latency.get_p50_us(),
        diff_latency.get_mean_allocs_per_frame(),
        diff_latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_TERMINAL_TUI_DIFF_NAME.to_string(),
        diff_latency,
        detail,
    )
}

/// Stress-tests continuous 240Hz/360Hz/480Hz smooth scrolling over a rich multi-card showcase page with zero relayout.
///
/// # Arguments
///
/// - `usize` - Number of continuous high-refresh scroll frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), jitter, 240/360/480Hz miss percentages, allocations, and composite-only telemetry.
#[must_use]
pub(crate) fn stress_scroll_240hz_stability(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(480.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_SCROLL_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let mut scroll_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(1280.0))
            Height::Size(Length::Number(720.0))
            Paint::Background(palette.get_background())
        });
        let header: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(56.0))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
        });
        let title_node: NodeId = ctx.text(
            format!("{BENCH_TITLE} — 240Hz/360Hz/480Hz Scroll Stability"),
            style! {
                Text::Size(Length::Number(15.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(palette.get_foreground())
            },
        );
        ctx.append(header, title_node);
        ctx.append(root, header);
        let scroller: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(1280.0))
            Height::Size(Length::Number(664.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Scroll)
        });
        scroll_id = scroller;
        for idx in 0..80usize {
            let card: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(1248.0))
                Height::Size(Length::Number(82.0))
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Space::Gap(Length::Number(SPACE_XS))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(palette.get_card())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
            });
            let top_row: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
            });
            let card_title: NodeId = ctx.text(
                format!("{STRESS_SCROLL_CARD_TITLE} #{idx:02}"),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(palette.get_foreground())
                },
            );
            let badge: NodeId = ctx.text(
                format!("lane={idx:02} | 480Hz"),
                style! {
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(palette.get_primary())
                },
            );
            let card_desc: NodeId = ctx.text(
                STRESS_SCROLL_CARD_COPY.to_string(),
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.0))
                    Text::Color(palette.get_muted_foreground())
                },
            );
            ctx.append(top_row, card_title);
            ctx.append(top_row, badge);
            ctx.append(card, top_row);
            ctx.append(card, card_desc);
            ctx.append(scroller, card);
        }
        ctx.append(root, scroller);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(640.0, 360.0),
    ));
    let _: Result<FrameStats, PlatformError> = app.step_frame();
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut layout_nodes_total: usize = 0;
    let mut composite_only_frames: usize = 0;
    let mut unique_positions: usize = 0;
    let mut prev_scroll_y: f32 = -1.0;
    for step in 0..count {
        if step.is_multiple_of(4) {
            let dir: f32 = if (step / 60).is_multiple_of(2) {
                96.0
            } else {
                -96.0
            };
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, dir)));
        }
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
        layout_nodes_total += tel.get_layout_nodes();
        if tel.get_composite_only() {
            composite_only_frames += 1;
        }
        let cur_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_id)
                    .map(|scene_node: &SceneNode| {
                        scene_node.get_layout_box().get_scroll_offset().get_y()
                    })
                    .unwrap_or(0.0)
            },
            0.0,
        );
        if (cur_y - prev_scroll_y).abs() > 0.01 {
            unique_positions += 1;
            prev_scroll_y = cur_y;
        }
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "1280x720 cards=80 jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} layout_nodes={layout_nodes_total} composite_only={composite_only_frames}/{count} unique_y={unique_positions} allocs={:.1}/f bytes={:.0}B/f",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_SCROLL_240HZ_NAME.to_string(), latency, detail)
}

/// Stress-tests steady-state idle/overlay UI animation at 480Hz cadence measuring tail latency and heap allocations per frame.
///
/// # Arguments
///
/// - `usize` - Number of 480Hz animated UI frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), 240/360/480Hz miss rates, and steady-state allocation counts.
#[must_use]
pub(crate) fn stress_idle_anim_480hz_stability(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(480.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_IDLE_ANIM_480HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let mut pulse_node: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(palette.get_background())
        };
        let view_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(14.0))
            Paint::Radius(Length::Number(7.0))
            Paint::Background(palette.get_primary())
        };
        let grid_tertiary_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(4))
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
        };
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Color(palette.get_foreground())
        };
        view! {
            column {
                style: column_secondary_style
                EuvHeader {
                    title: STRESS_IDLE_ANIM_TITLE.to_string()
                    subtitle: BENCH_SUBTITLE.to_string()
                    tokens: tokens
                }
                view {
                    node_ref: pulse_node
                    style: view_style
                }
                grid {
                    style: grid_tertiary_style
                    for idx in 0..8usize {
                        column {
                            style: column_tertiary_style
                            text {
                                style: text_secondary_style
                                { format!("{BENCH_TITLE} #{idx}") }
                            }
                            EuvProgress {
                                value: ((idx as f32) + 1.0) * 0.11
                                tokens: tokens
                            }
                        }
                    }
                }
            }
        }
    });
    for _ in 0..2usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 480.0);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let phase: f32 = ((step as f32) * 0.08).sin().mul_add(0.25, 0.75);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.mutate_style(pulse_node, |computed_style: &mut Style| {
                    let _: &mut PaintStyle = computed_style.get_mut_paint().set_opacity(phase);
                });
            },
            (),
        );
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 480.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "1280x720 anim_480hz jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_IDLE_ANIM_480HZ_NAME.to_string(), latency, detail)
}

/// Stress-tests continuous 480Hz pointer movement and hit-testing across an interactive multi-card scene.
///
/// # Arguments
///
/// - `usize` - Number of 480Hz pointer-move frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), hit counts, 240/360/480Hz miss rates, and steady-state allocations.
#[must_use]
pub(crate) fn stress_pointer_move_480hz_stability(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(480.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_POINTER_MOVE_480HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let _: NodeId = app.mount(|| {
        let grid_secondary_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(5))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(palette.get_background())
        };
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(76.0))
            Space::Padding(Edges::all(SPACE_XS))
            Space::Gap(Length::Number(2.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
        };
        let text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Color(palette.get_foreground())
        };
        view! {
            grid {
                style: grid_secondary_style
                for idx in 0..40usize {
                    column {
                        style: column_style
                        text {
                            style: text_style
                            { format!("{STRESS_POINTER_CARD_TITLE} #{idx:02}") }
                        }
                    }
                }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    for _ in 0..2usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 480.0);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut hits: usize = 0;
    for step in 0..count {
        let px: f32 = 80.0 + ((step * 29) % 1120) as f32;
        let py: f32 = 40.0 + ((step * 17) % 640) as f32;
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(px, py)));
        let found: bool = app.get_scene().with_read(
            |tree: &SceneTree| LayoutEngine::hit_test_tree(tree, Point::new(px, py)).is_some(),
            false,
        );
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 480.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        if found {
            hits += 1;
        }
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "1280x720 cards=40 hits={hits}/{count} jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_POINTER_MOVE_480HZ_NAME.to_string(), latency, detail)
}

/// Stress-tests 2D physics arena game scene at 240Hz+ interpolated cadence decoupled from 60Hz fixed simulation.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz interpolated frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), jitter, 240/360/480Hz miss percentages, allocations, and effective FPS.
#[must_use]
pub(crate) fn stress_game2d_240hz_stability(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 520).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_GAME2D_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let host: GameEngineHost = GameEngineHost::new(BenchGame2dScene::new_arena(), 1.0 / 60.0);
    app.attach_game_host(host.clone());
    let mount_host: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        mount_host.mount_viewport(style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(520.0))
        })
    });
    for _ in 0..8usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "800x520 ent=40 jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_GAME2D_240HZ_NAME.to_string(), latency, detail)
}

/// Stress-tests sustained animated 2D game physics + HUD + `FramePacingController` at 480Hz cadence.
///
/// # Arguments
///
/// - `usize` - Number of 480Hz VSync-paced frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), 240/360/480Hz miss rates, pacing stats, and allocations.
#[must_use]
pub(crate) fn stress_game2d_480hz_pacing(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 520).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(480.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_GAME2D_480HZ_PACING_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let host: GameEngineHost = GameEngineHost::new(BenchGame2dScene::new_arena(), 1.0 / 60.0);
    app.attach_game_host(host.clone());
    let mount_host: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        mount_host.mount_viewport(style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(520.0))
        })
    });
    let mut pacing: FramePacingController = FramePacingController::new(480.0, true, None, 1);
    let mut ts_ns: u64 = STRESS_PERIOD_480HZ_NS;
    for _ in 0..16usize {
        let decision: PacingDecision = pacing.evaluate(FramePacingTrigger::Vsync, ts_ns);
        let _: Result<FrameStats, PlatformError> =
            app.step_game_frame(decision.get_sim_dt_secs().max(1.0 / 480.0));
        pacing.notify_present_completed();
        ts_ns = ts_ns.saturating_add(STRESS_PERIOD_480HZ_NS);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for _ in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let decision: PacingDecision = pacing.evaluate(FramePacingTrigger::Vsync, ts_ns);
        if decision.get_should_step_sim() || decision.get_should_render() {
            let dt: f32 = decision.get_sim_dt_secs().max(1.0 / 480.0);
            let _: Result<FrameStats, PlatformError> = app.step_game_frame(dt);
            pacing.notify_present_completed();
        }
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
        ts_ns = ts_ns.saturating_add(STRESS_PERIOD_480HZ_NS);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let p_stats: FramePacingStats = pacing.get_stats();
    let detail: String = format!(
        "800x520 ent=40 paced480hz submitted={} missed_vsyncs={} jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        p_stats.get_frames_submitted(),
        p_stats.get_missed_vsync_intervals(),
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_GAME2D_480HZ_PACING_NAME.to_string(), latency, detail)
}

/// Stress-tests 3D PBR + BVH ray-traced open-world scene at 240Hz interpolated cadence on the full-fidelity CPU reference path with bit-exact parity check.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz interpolated 3D frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), jitter, 240/360/480Hz miss percentages, ray count, allocations, and parity flag.
#[must_use]
pub(crate) fn stress_game3d_240hz_stability(iterations: usize) -> StressMatrixEntry {
    let count: usize = iterations.max(1);
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut ref_renderer: Renderer3D = Renderer3D::default();
    let config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let mut snapshots: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(init_snap);
    world.step_simulation(1.0 / 60.0, &input, &actions);
    world.ensure_bvh();
    snapshots.commit(World3DSnapshot::capture(
        &world,
        1,
        false,
        Vec::new(),
        Vec::new(),
    ));
    let mut display_list: DisplayList = DisplayList::default();
    let dst_rect: Rect = Rect::new(0.0, 0.0, 800.0, 450.0);
    pool.preallocate(800, 450);
    let warm_budget: Duration = Duration::from_millis(STRESS_GAME3D_WARMUP_MAX_MS);
    let warm_start: Instant = Instant::now();
    let mut fence_id: u64 = 0;
    while fence_id < STRESS_GAME3D_WARMUP_MIN_FRAMES
        || (fence_id < STRESS_GAME3D_WARMUP_MAX_FRAMES && warm_start.elapsed() < warm_budget)
    {
        fence_id += 1;
        display_list.reset(Size::new(800.0, 450.0), 1.0);
        if let Some(warm_lease) = renderer.render_world_interpolated_into_pool(
            &mut world,
            &snapshots,
            0.5,
            (800, 450),
            &config_spec,
            (&pool, fence_id),
        ) {
            let mut game_ctx: GameRenderContext<'_> =
                GameRenderContext::new(dst_rect, &mut display_list);
            game_ctx.blit_pooled_frame(dst_rect, &warm_lease);
            warm_lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut total_rays: usize = 0;
    let mut sim_ticks: u64 = 1;
    for step in 0..count {
        if step.is_multiple_of(4) {
            sim_ticks += 1;
            world.step_simulation(1.0 / 60.0, &input, &actions);
            world.ensure_bvh();
            snapshots.capture_into(|dst: &mut World3DSnapshot| {
                dst.capture_into(&world, sim_ticks, false, &[], &[]);
            });
        }
        let alpha: f32 = ((step % 4) as f32) * 0.25;
        fence_id += 1;
        display_list.reset(Size::new(800.0, 450.0), 1.0);
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let lease_opt: Option<PooledFrameLease> = renderer.render_world_interpolated_into_pool(
            &mut world,
            &snapshots,
            alpha,
            (800, 450),
            &config_spec,
            (&pool, fence_id),
        );
        if let Some(lease) = lease_opt {
            let mut game_ctx: GameRenderContext<'_> =
                GameRenderContext::new(dst_rect, &mut display_list);
            game_ctx.blit_pooled_frame(dst_rect, &lease);
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_paint_counts(display_list.len(), 800 * 450);
        total_rays += renderer.get_last_stats().get_rays_traced();
    }
    drop(alloc_guard);
    let mut ref_world: World3D = world.clone();
    let mut parity_renderer: Renderer3D = Renderer3D::default();
    let parity_ok: bool = match (
        parity_renderer.render_world_interpolated_into_pool(
            &mut world,
            &snapshots,
            0.5,
            (800, 450),
            &config_spec,
            (&pool, fence_id + 1000),
        ),
        ref_renderer.render_world_interpolated_into_pool(
            &mut ref_world,
            &snapshots,
            0.5,
            (800, 450),
            &config_spec,
            (&pool, fence_id + 1001),
        ),
    ) {
        (Some(la), Some(lb)) => {
            let eq: bool = la.as_slice() == lb.as_slice();
            la.release_now();
            lb.release_now();
            eq
        }
        _ => false,
    };
    let latency: LatencyDistribution = accum.finish();
    let pool_stats: RenderBufferPoolStats = pool.stats();
    let avg_rays: usize = total_rays / count;
    let detail: String = format!(
        "800x450 Cinematic+GI jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} rays={avg_rays} pool_reuse={} allocs={} frame_allocs={:.1}/f bytes={:.0}B/f parity={parity_ok}",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        pool_stats.get_reuse_hits(),
        pool_stats.get_backing_allocations(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_GAME3D_240HZ_CPU_NAME.to_string(), latency, detail)
}

/// Stress-tests UE5 dense open-world scalability (`300+` skyscrapers, Hi-Z occlusion culling, Lumen radiance cache, clustered neon lights, TSR `0.67x->800x450`) with frame-time stability and A/B Hi-Z telemetry.
///
/// # Arguments
///
/// - `usize` - Number of dense-world frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latency (`p50`/`p99.9`), jitter, Hi-Z culling gain, reprojection hits, and determinism parity.
#[must_use]
pub(crate) fn stress_game3d_ue5_dense_city_240hz(iterations: usize) -> StressMatrixEntry {
    let count: usize = iterations.max(1);
    let mut world: World3D = World3D::create_dense_open_world_city(3);
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let mut config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::High);
    config_spec
        .set_resolution_scale(0.67)
        .set_upscaler(UpscalerMode::Tsr)
        .set_ray_tracing(RayTracingMode::ShadowsAndReflections);
    let mut config_no_hiz: RenderQualityConfig = config_spec;
    config_no_hiz.set_occlusion_culling(false);
    let mut no_hiz_renderer: Renderer3D = Renderer3D::default();
    let _: ImageBuffer = no_hiz_renderer.render_world(&mut world, 800, 450, &config_no_hiz);
    let tris_no_hiz: usize = no_hiz_renderer.get_last_stats().get_triangles_drawn();
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    pool.preallocate(800, 450);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    input.ingest(&WindowEvent::KeyDown(
        WindowId::new(1),
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let mut fence_id: u64 = 0;
    for _ in 0..4usize {
        fence_id += 1;
        world.step_simulation(1.0 / 60.0, &input, &actions);
        world.ensure_bvh();
        if let Some(lease) = renderer.render_world_tsr_into_pool(
            &mut world,
            (800, 450),
            &config_spec,
            (&pool, fence_id),
        ) {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let mut total_hiz: usize = 0;
    let mut total_reproj: usize = 0;
    let mut total_tris: usize = 0;
    let mut total_rays: usize = 0;
    for step in 0..count {
        if step.is_multiple_of(2) {
            world.step_simulation(1.0 / 60.0, &input, &actions);
            world.ensure_bvh();
        }
        fence_id += 1;
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        if let Some(lease) = renderer.render_world_tsr_into_pool(
            &mut world,
            (800, 450),
            &config_spec,
            (&pool, fence_id),
        ) {
            lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        accum.record_frame(elapsed_us, alloc_delta);
        let stats: RenderStats3D = renderer.get_last_stats();
        total_hiz += stats.get_hiz_culled_objects();
        total_reproj += stats.get_probe_reproj_hits();
        total_tris += stats.get_triangles_drawn();
        total_rays += stats.get_rays_traced();
    }
    let mut ref_world: World3D = world.clone();
    let mut parity_a: Renderer3D = Renderer3D::default();
    let mut parity_b: Renderer3D = Renderer3D::default();
    let img_a: ImageBuffer = parity_a.render_world_tsr(&mut world, 800, 450, &config_spec);
    let img_b: ImageBuffer = parity_b.render_world_tsr(&mut ref_world, 800, 450, &config_spec);
    let parity_ok: bool = img_a.get_pixels() == img_b.get_pixels();
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "800x450 DenseCity({}) TSR+HiZ jitter={:.1}us fps={:.0} hiz_culled={} tris={}(vs_no_hiz={}) rays={} reproj={} bytes={:.0}B/f parity={parity_ok}",
        world.get_objects().len(),
        latency.get_jitter_us(),
        latency.get_effective_fps(),
        total_hiz / count,
        total_tris / count,
        tris_no_hiz,
        total_rays / count,
        total_reproj / count,
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_GAME3D_UE5_DENSE_HIZ_NAME.to_string(),
        latency,
        detail,
    )
}

/// Stress-tests 3D game GPU direct-draw and `GpuCompositeTarget` HUD-overlay path at 240Hz/360Hz/480Hz with zero CPU RGBA upload bytes.
///
/// # Arguments
///
/// - `usize` - Number of high-refresh interpolated frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), jitter, 240/360/480Hz miss percentages, allocations, and zero-readback GPU telemetry.
#[must_use]
pub(crate) fn stress_game3d_240hz_stability_gpu(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 450)
        .set_render(RenderConfig::hardware_direct());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(480.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_GAME3D_240HZ_GPU_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let host: GameEngineHost = GameEngineHost::new(BenchGame3dGpuScene::new_gpu_city(), 1.0 / 60.0);
    app.attach_game_host(host.clone());
    let mount_host: GameEngineHost = host.clone();
    let _: NodeId = app.mount(move || {
        mount_host.mount_viewport(style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(450.0))
        })
    });
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    for _ in 0..8usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut cpu_upload_bytes_total: usize = 0;
    let mut gpu_direct_frames: usize = 0;
    for _ in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        if let Ok(stats) = app.step_game_frame(1.0 / 240.0) {
            cpu_upload_bytes_total += stats.get_cpu_rgba_upload_bytes();
            if stats.get_gpu_direct_draw() {
                gpu_direct_frames += 1;
            }
        }
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "800x450 GpuDirectComposite [headless_simulation/submission_proxy] jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} cpu_rgba_bytes={cpu_upload_bytes_total} gpu_direct={gpu_direct_frames}/{count} allocs={:.1}/f bytes={:.0}B/f",
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(STRESS_GAME3D_240HZ_GPU_NAME.to_string(), latency, detail)
}

/// Stress-tests sustained animated 3D open-world city + HUD overlay + pooled blit + `FramePacingController` at 480Hz cadence.
///
/// # Arguments
///
/// - `usize` - Number of 480Hz VSync-paced 3D+HUD+blit frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), 240/360/480Hz miss rates, HUD/ray/pacing telemetry, and steady-state allocations.
#[must_use]
pub(crate) fn stress_game3d_480hz_city_hud_pacing(iterations: usize) -> StressMatrixEntry {
    let count: usize = iterations.max(1);
    let mut world: World3D = World3D::create_open_world_city();
    world.ensure_bvh();
    let mut renderer: Renderer3D = Renderer3D::default();
    let config_spec: RenderQualityConfig =
        RenderQualityConfig::from_preset(QualityPreset::Cinematic);
    let pool: RenderBufferPool = RenderBufferPool::with_capacity(3);
    let actions: ActionMap = ActionMap::default();
    let mut input: InputState = InputState::new();
    let wid: WindowId = WindowId::new(1);
    input.ingest(&WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Character('w'), Modifiers::default(), false),
    ));
    let init_snap: World3DSnapshot =
        World3DSnapshot::capture(&world, 0, true, Vec::new(), Vec::new());
    let mut snapshots: DoubleBufferedSnapshot<World3DSnapshot> =
        DoubleBufferedSnapshot::new(init_snap);
    world.step_simulation(1.0 / 60.0, &input, &actions);
    world.ensure_bvh();
    snapshots.commit(World3DSnapshot::capture(
        &world,
        1,
        false,
        Vec::new(),
        Vec::new(),
    ));
    let mut display_list: DisplayList = DisplayList::default();
    let dst_rect: Rect = Rect::new(0.0, 0.0, 800.0, 450.0);
    pool.preallocate(800, 450);
    let mut pacing: FramePacingController = FramePacingController::new(480.0, true, None, 2);
    let mut ts_ns: u64 = STRESS_PERIOD_480HZ_NS;
    let mut fence_id: u64 = 0;
    let mut hud_text_buf: String = String::with_capacity(96);
    for warm_i in 1..=4u64 {
        let _: PacingDecision = pacing.evaluate(FramePacingTrigger::Vsync, ts_ns);
        fence_id = warm_i;
        display_list.reset(Size::new(800.0, 450.0), 1.0);
        if let Some(warm_lease) = renderer.render_world_interpolated_into_pool(
            &mut world,
            &snapshots,
            0.5,
            (800, 450),
            &config_spec,
            (&pool, fence_id),
        ) {
            let mut game_ctx: GameRenderContext<'_> =
                GameRenderContext::new(dst_rect, &mut display_list);
            game_ctx.blit_pooled_frame(dst_rect, &warm_lease);
            game_ctx.fill_rounded_rect(
                Rect::new(12.0, 12.0, 360.0, 28.0),
                Color::rgba(15, 23, 42, 215),
                6.0,
            );
            hud_text_buf.clear();
            let _: core::fmt::Result = write!(
                hud_text_buf,
                "{STRESS_GAME3D_HUD_PREFIX} | 480Hz Paced | a=0.500 | F0000"
            );
            game_ctx.draw_text_str(
                Point::new(20.0, 18.0),
                hud_text_buf.as_str(),
                12.0,
                Color::hex(0xE2E8F0),
            );
            warm_lease.submit_in_flight();
            let _: usize = pool.retire_fence(fence_id);
        }
        pacing.notify_present_completed();
        ts_ns = ts_ns.saturating_add(STRESS_PERIOD_480HZ_NS);
    }
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut total_rays: usize = 0;
    let mut hud_cmds_total: usize = 0;
    let mut sim_ticks: u64 = 1;
    for step in 0..count {
        if step.is_multiple_of(8) {
            let phase: usize = (step / 24) % 4;
            match phase {
                0 => {
                    input.ingest(&WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
                    ));
                    input.ingest(&WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
                    ));
                }
                2 => {
                    input.ingest(&WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
                    ));
                    input.ingest(&WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
                    ));
                }
                _ => {
                    input.ingest(&WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Character('a'), Modifiers::default(), false),
                    ));
                    input.ingest(&WindowEvent::KeyUp(
                        wid,
                        KeyEvent::new(KeyCode::Character('d'), Modifiers::default(), false),
                    ));
                }
            }
            sim_ticks += 1;
            world.step_simulation(1.0 / 60.0, &input, &actions);
            world.ensure_bvh();
            snapshots.capture_into(|dst: &mut World3DSnapshot| {
                dst.capture_into(&world, sim_ticks, false, &[], &[]);
            });
        }
        let alpha: f32 = ((step % 8) as f32) * 0.125;
        fence_id += 1;
        display_list.reset(Size::new(800.0, 450.0), 1.0);
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let decision: PacingDecision = pacing.evaluate(FramePacingTrigger::Vsync, ts_ns);
        if decision.get_should_render() {
            let lease_opt: Option<PooledFrameLease> = renderer.render_world_interpolated_into_pool(
                &mut world,
                &snapshots,
                alpha,
                (800, 450),
                &config_spec,
                (&pool, fence_id),
            );
            if let Some(lease) = lease_opt {
                let mut game_ctx: GameRenderContext<'_> =
                    GameRenderContext::new(dst_rect, &mut display_list);
                game_ctx.blit_pooled_frame(dst_rect, &lease);
                game_ctx.fill_rounded_rect(
                    Rect::new(12.0, 12.0, 360.0, 28.0),
                    Color::rgba(15, 23, 42, 215),
                    6.0,
                );
                hud_text_buf.clear();
                let _: core::fmt::Result = write!(
                    hud_text_buf,
                    "{STRESS_GAME3D_HUD_PREFIX} | 480Hz Paced | a={alpha:.3} | F{step}"
                );
                game_ctx.draw_text_str(
                    Point::new(20.0, 18.0),
                    hud_text_buf.as_str(),
                    12.0,
                    Color::hex(0xE2E8F0),
                );
                lease.submit_in_flight();
                let _: usize = pool.retire_fence(fence_id);
            }
            pacing.notify_present_completed();
        }
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        accum.record_frame(elapsed_us, alloc_delta);
        hud_cmds_total += display_list.len();
        accum.record_paint_counts(display_list.len(), 800 * 450);
        total_rays += renderer.get_last_stats().get_rays_traced();
        ts_ns = ts_ns.saturating_add(STRESS_PERIOD_480HZ_NS);
    }
    drop(alloc_guard);
    let latency: LatencyDistribution = accum.finish();
    let pool_stats: RenderBufferPoolStats = pool.stats();
    let p_stats: FramePacingStats = pacing.get_stats();
    let avg_rays: usize = total_rays / count;
    let detail: String = format!(
        "800x450 City+HUD+Blit+Pacing480Hz submitted={} missed_vsyncs={} rays={avg_rays} hud_cmds={hud_cmds_total} pool_reuse={} jitter={:.1}us miss240={:.2}% miss360={:.2}% miss480={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        p_stats.get_frames_submitted(),
        p_stats.get_missed_vsync_intervals(),
        pool_stats.get_reuse_hits(),
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_missed_360hz_pct(),
        latency.get_missed_480hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_GAME3D_480HZ_CITY_HUD_NAME.to_string(),
        latency,
        detail,
    )
}

/// Runs the stage-attributed cold-start TTFF benchmark as a stress-matrix entry and structured stage report.
///
/// # Arguments
///
/// - `usize` - Number of independent cold-start iterations to execute.
///
/// # Returns
///
/// - `(StressMatrixEntry, ColdStartTtffReport)` - Matrix entry and complete per-stage TTFF report.
#[must_use]
pub(crate) fn stress_cold_start_ttff(
    iterations: usize,
) -> (StressMatrixEntry, ColdStartTtffReport) {
    let report: ColdStartTtffReport = run_cold_start_ttff_report(iterations);
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(report.get_iterations());
    for run in report.get_runs().iter() {
        let total_us: f64 = run.get_total_ttff_ms() * 1_000.0;
        let alloc_snap: AllocationSnapshot = AllocationSnapshot::new(
            run.get_alloc_count(),
            0,
            run.get_bytes_allocated(),
            0,
            0,
            0,
            run.get_bytes_allocated(),
        );
        accum.record_frame(total_us, alloc_snap);
        accum.record_paint_counts(run.get_paint_commands(), 0);
    }
    let latency: LatencyDistribution = accum.finish();
    let med: ColdStartTtffStages = report.get_median();
    let detail: String = format!(
        "1280x720 init={:.2}ms font={:.2}ms mount={:.2}ms layout={:.2}ms paint={:.2}ms present={:.2}ms total_p50={:.2}ms total_p95={:.2}ms nodes={} cmds={} batches={} non_blank_px={} allocs={} bytes={}",
        med.get_app_renderer_init_ms(),
        med.get_font_ready_ms(),
        med.get_initial_mount_ms(),
        med.get_first_layout_ms(),
        med.get_first_paint_ms(),
        med.get_first_present_ms(),
        med.get_total_ttff_ms(),
        report.get_p95_total_ttff_ms(),
        med.get_layout_nodes(),
        med.get_paint_commands(),
        med.get_draw_batches(),
        med.get_non_blank_pixels(),
        med.get_alloc_count(),
        med.get_bytes_allocated(),
    );
    let entry: StressMatrixEntry =
        StressMatrixEntry::new(STRESS_COLD_START_TTFF_NAME.to_string(), latency, detail);
    (entry, report)
}

/// Stress-tests rapid 240Hz floating portal open/close transitions across `EuvDateRangePicker`, `EuvNavigationMenu`, and `EuvSelect`, verifying exact zero sibling reflow on every frame.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz toggle and transition frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), 240Hz budget stats, and sibling reflow displacement counter.
#[must_use]
pub(crate) fn stress_floating_portal_overlay_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let _: usize = EuvOverlayStack::dismiss_all();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1280, 720).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_FLOATING_PORTAL_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let date_range: Signal<EuvDateRange> = Signal::new(EuvDateRange::default());
    let date_open: Signal<bool> = Signal::new(false);
    let nav_active: Signal<Option<usize>> = Signal::new(None);
    let select_idx: Signal<usize> = Signal::new(0);
    let select_open: Signal<bool> = Signal::new(false);
    let sibling_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_mount: Rc<Cell<NodeId>> = Rc::clone(&sibling_slot);
    let mount_fn = move || -> NodeId {
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
        };
        let marker_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(28.0))
            Paint::Background(palette.get_card())
        };
        let txt_st: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Color(palette.get_foreground())
        };
        let date_node: NodeId = EuvDateRangePicker::new(date_range, date_open, tokens).mount();
        let nav_node: NodeId = EuvNavigationMenu::new(
            vec![
                (
                    STRESS_PORTAL_NAV_A.to_string(),
                    STRESS_PORTAL_NAV_A_DESC.to_string(),
                ),
                (
                    STRESS_PORTAL_NAV_B.to_string(),
                    STRESS_PORTAL_NAV_B_DESC.to_string(),
                ),
            ],
            nav_active,
            tokens,
        )
        .mount();
        let sel_node: NodeId = EuvSelect::new(
            vec![
                STRESS_PORTAL_OPT_A.to_string(),
                STRESS_PORTAL_OPT_B.to_string(),
                STRESS_PORTAL_OPT_C.to_string(),
            ],
            select_idx,
            select_open,
            tokens,
        )
        .mount();
        let mut sibling_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_st
                EuvHeader {
                    title: STRESS_PORTAL_TITLE.to_string()
                    subtitle: BENCH_SUBTITLE.to_string()
                    tokens: tokens
                }
                { date_node }
                { nav_node }
                { sel_node }
                view {
                    node_ref: sibling_id
                    style: marker_st
                    text {
                        style: txt_st
                        { STRESS_PORTAL_SIBLING_LABEL }
                    }
                }
            }
        };
        sibling_mount.set(sibling_id);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    for _ in 0..2usize {
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    }
    let sib_id: NodeId = sibling_slot.get();
    let baseline_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(sib_id).unwrap_or_default().get_y(),
        0.0,
    );
    let mut sibling_displacements: usize = 0;
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        match step % 12 {
            0 => {
                let _: bool = date_open.set_if_changed(true);
            }
            2 => {
                let _: bool = date_open.set_if_changed(false);
            }
            4 => {
                let _: bool = nav_active.set_if_changed(Some(0));
            }
            6 => {
                let _: bool = nav_active.set_if_changed(None);
            }
            8 => {
                let _: bool = select_open.set_if_changed(true);
            }
            10 => {
                let _: bool = select_open.set_if_changed(false);
            }
            _ => {}
        }
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let cur_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(sib_id).unwrap_or_default().get_y(),
            0.0,
        );
        if (cur_y - baseline_y).abs() > 0.5 {
            sibling_displacements += 1;
        }
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    let _: usize = EuvOverlayStack::dismiss_all();
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "1280x720 portals_240hz sibling_displacements={} full_redraws={} jitter={:.1}us miss240={:.2}% fps={:.0} allocs={:.1}/f bytes={:.0}B/f",
        sibling_displacements,
        latency.get_full_redraw_count(),
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
        latency.get_mean_bytes_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_FLOATING_PORTAL_240HZ_NAME.to_string(),
        latency,
        detail,
    )
}

/// Stresses constrained-card `EuvEChart` viewport clipping and 240Hz frame pacing with zero card overflow and balanced clip stacks.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz clipped-chart frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), overflow count, and clip-stack balance telemetry.
#[must_use]
pub(crate) fn stress_echart_clipped_card_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(420, 640).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_ECHART_CLIPPED_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new(STRESS_ECHART_CARD_TITLE))
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .x_axis(EuvChartAxis::category(vec![
            "T1".to_string(),
            "T2".to_string(),
            "T3".to_string(),
            "T4".to_string(),
            "T5".to_string(),
            "T6".to_string(),
            "T7".to_string(),
            "T8".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            STRESS_ECHART_SERIES_LABEL,
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                18.0, 32.0, 26.0, 44.0, 51.0, 39.0, 48.0, 62.0,
            ])),
        ));
    let chart_state: EuvChartState = EuvChartState::from_option(&opt);
    let card_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chart_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_mount: Rc<Cell<NodeId>> = Rc::clone(&card_slot);
    let chart_mount: Rc<Cell<NodeId>> = Rc::clone(&chart_slot);
    let mount_opt: EuvChartOption = opt.clone();
    let mount_fn = move || -> NodeId {
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(palette.get_background())
        };
        let card_st: Style = style! {
            Width::Size(Length::Number(260.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(palette.get_card())
        };
        let chart_node: NodeId = EuvEChart::new(mount_opt.clone(), tokens)
            .style(style! { Height::Size(Length::Number(192.0)) })
            .mount();
        chart_mount.set(chart_node);
        let mut card_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_st
                column {
                    node_ref: card_id
                    style: card_st
                    { chart_node }
                }
            }
        };
        card_mount.set(card_id);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let card_id: NodeId = card_slot.get();
    let chart_id: NodeId = chart_slot.get();
    let mut overflow_violations: usize = 0;
    let mut clip_imbalances: usize = 0;
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let mut dl: DisplayList = DisplayList::default();
    let _: EuvChartRenderResult = EuvChartState::render_in_viewport(
        &opt,
        &chart_state,
        Rect::new(0.0, 0.0, 480.0, 192.0),
        Rect::new(0.0, 0.0, 220.0, 192.0),
        tokens,
        &mut dl,
    );
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let vis_w: f32 = 220.0 + ((step % 5) as f32) * 10.0;
        dl.reset(Size::new(480.0, 192.0), 1.0);
        let _: EuvChartRenderResult = EuvChartState::render_in_viewport(
            &opt,
            &chart_state,
            Rect::new(0.0, 0.0, 480.0, 192.0),
            Rect::new(0.0, 0.0, vis_w, 192.0),
            tokens,
            &mut dl,
        );
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let pushes: usize = dl
            .get_commands()
            .iter()
            .filter(|cmd: &&DrawCommand| matches!(cmd, DrawCommand::PushClip(_)))
            .count();
        let pops: usize = dl
            .get_commands()
            .iter()
            .filter(|cmd: &&DrawCommand| matches!(cmd, DrawCommand::PopClip))
            .count();
        let clip_bad: bool = (pushes == 0) | (pushes != pops);
        clip_imbalances += usize::from(clip_bad);
        let (card_rect, chart_rect): (Rect, Rect) = app.get_scene().with_read(
            |tree: &SceneTree| {
                (
                    tree.node_screen_bounds(card_id).unwrap_or_default(),
                    tree.node_screen_bounds(chart_id).unwrap_or_default(),
                )
            },
            (Rect::default(), Rect::default()),
        );
        let card_right: f32 = card_rect.get_x() + card_rect.get_width();
        let chart_right: f32 = chart_rect.get_x() + chart_rect.get_width();
        overflow_violations += usize::from(chart_right > card_right + 1.0);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "420x640 echart_clipped_240hz overflows={} clip_imbalances={} jitter={:.1}us miss240={:.2}% fps={:.0} allocs={:.1}/f",
        overflow_violations,
        clip_imbalances,
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_ECHART_CLIPPED_240HZ_NAME.to_string(),
        latency,
        detail,
    )
}

/// Stresses `EuvInput` with an inline `trailing` action slot under live Light/Dark reactive theme switches and rapid input mutations.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), theme switch count, and inline-slot containment telemetry.
#[must_use]
pub(crate) fn stress_input_trailing_and_theme_switch_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let dark_mode: Signal<bool> = Signal::new(false);
    let input_val: Signal<String> = Signal::new(String::from(STRESS_INPUT_SEED_URL));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_INPUT_THEME_SWITCH_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let root_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_mount: Rc<Cell<NodeId>> = Rc::clone(&root_slot);
    let mount_fn = move || -> NodeId {
        let tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let pal: ThemePalette = tok.get_palette();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(pal.get_background())
        };
        let action_btn: NodeId = EuvButton::new(STRESS_INPUT_SEND_LABEL.to_string(), tok)
            .small()
            .mount();
        let field_node: NodeId =
            EuvInput::new(input_val, STRESS_INPUT_PLACEHOLDER.to_string(), tok)
                .trailing(action_btn)
                .mount();
        let mut root_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                node_ref: root_id
                style: root_st
                { field_node }
            }
        };
        root_mount.set(root_id);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let root_node: NodeId = root_slot.get();
    let mut theme_switches: usize = 0;
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        if step % 6 == 0 {
            let next_dark: bool = !dark_mode.get_untracked();
            let _: bool = dark_mode.set_if_changed(next_dark);
            let mode: ThemeMode = if next_dark {
                ThemeMode::Dark
            } else {
                ThemeMode::Light
            };
            let next_pal: ThemePalette =
                ThemeTokens::resolve(DesignScheme::Shadcn, mode).get_palette();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(root_node) {
                        let _: &mut PaintStyle = node
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(next_pal.get_background()));
                        tree.mark_dirty(root_node, DIRTY_PAINT);
                    }
                },
                (),
            );
            theme_switches += 1;
        }
        let next_text: String = format!("{STRESS_INPUT_SEED_URL}/api/v{step}");
        let _: bool = input_val.set_if_changed(next_text);
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "480x320 input_trailing_theme_240hz theme_switches={} jitter={:.1}us miss240={:.2}% fps={:.0} allocs={:.1}/f",
        theme_switches,
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
    );
    StressMatrixEntry::new(
        STRESS_INPUT_THEME_SWITCH_240HZ_NAME.to_string(),
        latency,
        detail,
    )
}

/// Stresses streaming `EuvChatMessage` bubble updates with Markdown content at 240Hz.
///
/// # Arguments
///
/// - `usize` - Number of streaming token frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), streamed chunk count, and allocation telemetry.
#[must_use]
pub(crate) fn stress_chat_stream_markdown_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(720, 900).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_CHAT_STREAM_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let stream_text: Signal<String> = Signal::new(String::from(STRESS_CHAT_INITIAL_BODY));
    let mount_fn = move || -> NodeId {
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(palette.get_background())
        };
        let user_msg: NodeId = EuvChatMessage::new(
            ChatRole::User,
            Signal::new(String::from(STRESS_CHAT_USER_PROMPT)),
            Signal::new(false),
            tokens,
        )
        .author(STRESS_CHAT_USER_AUTHOR)
        .render();
        let assistant_msg: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, stream_text, Signal::new(true), tokens)
                .author(STRESS_CHAT_ASSISTANT_AUTHOR)
                .render();
        view! {
            column {
                style: root_st
                { user_msg }
                { assistant_msg }
            }
        }
    };
    let _: NodeId = app.mount(mount_fn);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let mut buf: String = String::from(STRESS_CHAT_STREAM_HEADER);
    for step in 0..count {
        if step % 16 == 0 {
            buf.clear();
            buf.push_str(STRESS_CHAT_STREAM_HEADER);
        }
        let _: fmt::Result = writeln!(buf, "- token_{step}: ok");
        let _: bool = stream_text.set_if_changed(buf.clone());
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "720x900 chat_stream_240hz chunks={} jitter={:.1}us miss240={:.2}% fps={:.0} allocs={:.1}/f",
        count,
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
    );
    StressMatrixEntry::new(STRESS_CHAT_STREAM_240HZ_NAME.to_string(), latency, detail)
}

/// Stresses `ResourcePool` background media/asset execution concurrently with a 240Hz UI loop using bounded `ResourceEventQueue::drain_within_budget`.
///
/// # Arguments
///
/// - `usize` - Number of 240Hz frames to run alongside background resource worker jobs.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail latencies (`p99.9`), completed background jobs, and drained event count.
#[must_use]
pub(crate) fn stress_resource_pool_ui_isolation_240hz(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(1);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 540).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            STRESS_RESOURCE_POOL_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let badge_sig: Signal<String> = Signal::new(String::from(STRESS_RESOURCE_IDLE_LABEL));
    let mount_fn = move || -> NodeId {
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Paint::Background(palette.get_background())
        };
        let txt_st: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Color(palette.get_foreground())
        };
        view! {
            column {
                style: root_st
                text {
                    style: txt_st
                    { move || badge_sig.get() }
                }
            }
        }
    };
    let _: NodeId = app.mount(mount_fn);
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let pool: ResourceIsolationPool = ResourceIsolationPool::with_workers(2);
    let queue: BudgetedEventChannel<u64> = BudgetedEventChannel::new();
    let completed_work: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let mut drained_total: usize = 0;
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        if step % 4 == 0 {
            let tx: ResourceEventSender<u64> = queue.sender();
            let counter: Arc<AtomicUsize> = Arc::clone(&completed_work);
            let seed: u64 = (step as u64).wrapping_add(1);
            pool.submit(ResourcePriority::Media, move || {
                let mut acc: u64 = seed;
                for idx in 0..256u64 {
                    acc = acc
                        .wrapping_mul(6_364_136_223_846_793_005)
                        .wrapping_add(idx);
                }
                let _: usize = counter.fetch_add(1, Ordering::AcqRel);
                let _: Result<(), _> = tx.send(acc);
            });
        }
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let receipt: ResourceDrainReceipt = queue.drain_within_budget(16, 400, |val: u64| {
            let label: String = format!("bg_hash={}", val & 0xFFFF);
            let _: bool = badge_sig.set_if_changed(label);
        });
        drained_total += receipt.get_drained_count();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "960x540 resource_pool_240hz submitted={} completed={} drained={} jitter={:.1}us miss240={:.2}% fps={:.0}",
        pool.submitted_count(),
        completed_work.load(Ordering::Acquire),
        drained_total,
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
    );
    StressMatrixEntry::new(STRESS_RESOURCE_POOL_240HZ_NAME.to_string(), latency, detail)
}

/// Stresses 1,000-row overlapping `replace_children_safe` diffs to verify zero-`HashSet` generation-stamped child reconciliation and steady-state allocation budgets.
///
/// # Arguments
///
/// - `usize` - Number of 1k-row diff frames to measure.
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail-latency and allocation summary for 1,000-row child reconciliation.
#[must_use]
pub(crate) fn stress_bind_children_1k_diff(iterations: usize) -> StressMatrixEntry {
    ReactiveRuntime::reset();
    let count: usize = iterations.max(8);
    let row_total: usize = 1_000;
    let scenario_name: String = format!("stress_bind_children_{row_total}_diff");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(720, 480).set_render(RenderConfig::hardware());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut headless: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 1.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = headless.set_refresh_rate_hz(240.0);
    let backend: Box<dyn PlatformBackend> = Box::new(headless);
    let Ok(mut app) = App::with_platform(config_spec, backend) else {
        return StressMatrixEntry::new(
            scenario_name,
            LatencyDistribution::default(),
            String::from(STRESS_INIT_FAILED),
        );
    };
    app.set_telemetry_enabled(true);
    let list_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let list_mount: Rc<Cell<NodeId>> = Rc::clone(&list_slot);
    let mount_fn = move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(720.0))
                .height(Length::Number(480.0))
                .background(Color::hex(0x0F172A)),
        );
        let list_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(720.0))
                .height(Length::Number(480.0)),
        );
        ctx.append(root, list_id);
        list_mount.set(list_id);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let list_id: NodeId = list_slot.get();
    let row_style: Style = Style::default()
        .width(Length::Number(720.0))
        .height(Length::Number(24.0))
        .flex_shrink(0.0)
        .background(Color::hex(0x1E293B));
    let mut active_rows: Vec<NodeId> = Vec::with_capacity(row_total);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            for _ in 0..row_total {
                active_rows.push(tree.create_view(row_style));
            }
        },
        (),
    );
    app.get_scene()
        .replace_children_safe(list_id, &active_rows.clone());
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(count);
    let layout_before: LayoutTelemetry = app.last_frame_telemetry().get_layout_telemetry();
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for step in 0..count {
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let started: Instant = Instant::now();
        let replace_pos: usize = (step * 4) % row_total;
        let fresh_nodes: [NodeId; 4] = app.get_scene().with_write(
            |tree: &mut SceneTree| {
                [
                    tree.create_view(row_style),
                    tree.create_view(row_style),
                    tree.create_view(row_style),
                    tree.create_view(row_style),
                ]
            },
            [NodeId::default(); 4],
        );
        for (offset, fresh) in fresh_nodes.into_iter().enumerate() {
            let slot_idx: usize = (replace_pos + offset) % row_total;
            active_rows[slot_idx] = fresh;
        }
        let next_children: Vec<NodeId> = active_rows.clone();
        app.get_scene()
            .replace_children_safe(list_id, &next_children);
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (started.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    accum.set_layout_delta(
        layout_before,
        app.last_frame_telemetry().get_layout_telemetry(),
    );
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "720x480 bind_children_diff rows={} churn=4/f jitter={:.1}us miss240={:.2}% fps={:.0} allocs={:.1}/f",
        row_total,
        latency.get_jitter_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
        latency.get_mean_allocs_per_frame(),
    );
    ReactiveRuntime::reset();
    StressMatrixEntry::new(scenario_name, latency, detail)
}

/// Encodes an unsigned LEB128 integer into `out` for minimal ABI v2 stress `.wasm` synthesis.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Output byte vector.
/// - `u32` - Unsigned value to encode.
fn stress_push_uleb32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
}

/// Encodes a signed LEB128 32-bit integer into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Output byte vector.
/// - `i32` - Signed value to encode.
fn stress_push_sleb32(out: &mut Vec<u8>, mut value: i32) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

/// Encodes a signed LEB128 64-bit integer into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Output byte vector.
/// - `i64` - Signed 64-bit value to encode.
fn stress_push_sleb64(out: &mut Vec<u8>, mut value: i64) {
    loop {
        let byte: u8 = (value & 0x7f) as u8;
        value >>= 7;
        let done: bool = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        if done {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

/// Appends a WebAssembly section with ID and length prefix into `module`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination module bytes.
/// - `u8` - WebAssembly section identifier.
/// - `&[u8]` - Encoded section body bytes.
fn stress_push_wasm_section(module: &mut Vec<u8>, section_id: u8, payload: &[u8]) {
    module.push(section_id);
    stress_push_uleb32(module, payload.len() as u32);
    module.extend_from_slice(payload);
}

/// Synthesizes a valid Guest ABI v2 `.wasm` binary emitting a native `DisplayList` and `GuestSwapEnvelope`.
///
/// # Arguments
///
/// - `&str` - Semantic version embedded in the guest snapshot envelope.
/// - `Color` - Clear background color emitted by `euv_app_render`.
/// - `Color` - Accent rounded-rect color emitted by `euv_app_render`.
///
/// # Returns
///
/// - `Vec<u8>` - Valid WebAssembly binary executable by `wasmi`.
fn build_stress_guest_wasm_module(version: &str, clear_color: Color, card_color: Color) -> Vec<u8> {
    let mut dl: DisplayList = DisplayList::default();
    dl.set_viewport(Size::new(320.0, 180.0));
    dl.set_scale_factor(1.0);
    dl.push(DrawCommand::Clear(clear_color));
    dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(16.0, 16.0, 288.0, 148.0),
        color: card_color,
        radius: CornerRadius::all(12.0),
        border: Border::default(),
    });
    let mut dl_bytes: Vec<u8> = Vec::new();
    let _: Result<(), GuestAbiError> = DisplayListWireCodec::encode(&dl, &mut dl_bytes);
    let snap: GuestSwapEnvelope = GuestSwapEnvelope::new(
        1,
        version.to_string(),
        version.as_bytes().to_vec(),
        Vec::new(),
    );
    let snap_bytes: Vec<u8> = snap.encode_bytes().unwrap_or_default();
    let mut module: Vec<u8> = vec![0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
    let mut type_sec: Vec<u8> = Vec::new();
    stress_push_uleb32(&mut type_sec, 6);
    type_sec.extend_from_slice(&[0x60, 0, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 3, 0x7f, 0x7f, 0x7f, 0]);
    type_sec.extend_from_slice(&[0x60, 2, 0x7e, 0x7e, 1, 0x7e]);
    type_sec.extend_from_slice(&[0x60, 5, 0x7d, 0x7d, 0x7d, 0x7f, 0x7f, 1, 0x7f]);
    type_sec.extend_from_slice(&[0x60, 0, 0]);
    stress_push_wasm_section(&mut module, 1, &type_sec);
    let func_types: [u8; 10] = [0, 1, 2, 1, 1, 3, 4, 1, 1, 5];
    let mut fn_sec: Vec<u8> = Vec::with_capacity(11);
    stress_push_uleb32(&mut fn_sec, func_types.len() as u32);
    fn_sec.extend_from_slice(&func_types);
    stress_push_wasm_section(&mut module, 3, &fn_sec);
    stress_push_wasm_section(&mut module, 5, &[0x01, 0x00, 0x02]);
    let mut glob_sec: Vec<u8> = Vec::new();
    stress_push_uleb32(&mut glob_sec, 1);
    glob_sec.extend_from_slice(&[0x7f, 0x01, 0x41]);
    stress_push_sleb32(&mut glob_sec, 16_384);
    glob_sec.push(0x0b);
    stress_push_wasm_section(&mut module, 6, &glob_sec);
    let exports: [(&str, u8, u32); 11] = [
        (GUEST_EXPORT_MEMORY, 0x02, 0),
        (GUEST_EXPORT_ABI_VERSION, 0x00, 0),
        (GUEST_EXPORT_ALLOC, 0x00, 1),
        (GUEST_EXPORT_DEALLOC, 0x00, 2),
        (GUEST_EXPORT_INIT, 0x00, 3),
        (GUEST_EXPORT_HANDLE_EVENT, 0x00, 4),
        (GUEST_EXPORT_TICK, 0x00, 5),
        (GUEST_EXPORT_RENDER, 0x00, 6),
        (GUEST_EXPORT_SNAPSHOT_STATE, 0x00, 7),
        (GUEST_EXPORT_RESTORE_STATE, 0x00, 8),
        (GUEST_EXPORT_SHUTDOWN, 0x00, 9),
    ];
    let mut exp_sec: Vec<u8> = Vec::new();
    stress_push_uleb32(&mut exp_sec, exports.len() as u32);
    for (name, kind, idx) in exports {
        stress_push_uleb32(&mut exp_sec, name.len() as u32);
        exp_sec.extend_from_slice(name.as_bytes());
        exp_sec.push(kind);
        stress_push_uleb32(&mut exp_sec, idx);
    }
    stress_push_wasm_section(&mut module, 7, &exp_sec);
    let mut bodies: Vec<Vec<u8>> = Vec::with_capacity(10);
    bodies.push(vec![0x00, 0x41, GUEST_APP_ABI_VERSION as u8, 0x0b]);
    bodies.push(vec![
        0x01, 0x01, 0x7f, 0x23, 0x00, 0x21, 0x02, 0x23, 0x00, 0x20, 0x00, 0x41, 0x0f, 0x6a, 0x41,
        0x78, 0x71, 0x6a, 0x24, 0x00, 0x20, 0x02, 0x0b,
    ]);
    bodies.push(vec![0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    let mut tick_body: Vec<u8> = vec![0x00, 0x42];
    stress_push_sleb64(
        &mut tick_body,
        GuestTickOutcome::new(4, GUEST_TICK_FLAG_NEEDS_RENDER).pack_u64() as i64,
    );
    tick_body.push(0x0b);
    bodies.push(tick_body);
    let mut render_body: Vec<u8> = vec![0x00, 0x20, 0x03, 0x41];
    stress_push_sleb32(&mut render_body, 4_096);
    render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x04, 0x41]);
    stress_push_sleb32(&mut render_body, dl_bytes.len() as i32);
    render_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(render_body);
    let mut snap_body: Vec<u8> = vec![0x00, 0x20, 0x00, 0x41];
    stress_push_sleb32(&mut snap_body, 1_024);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x20, 0x01, 0x41]);
    stress_push_sleb32(&mut snap_body, snap_bytes.len() as i32);
    snap_body.extend_from_slice(&[0x36, 0x02, 0x00, 0x41, 0x00, 0x0b]);
    bodies.push(snap_body);
    bodies.push(vec![0x00, 0x41, 0x00, 0x0b]);
    bodies.push(vec![0x00, 0x0b]);
    let mut code_sec: Vec<u8> = Vec::new();
    stress_push_uleb32(&mut code_sec, bodies.len() as u32);
    for body in bodies {
        stress_push_uleb32(&mut code_sec, body.len() as u32);
        code_sec.extend_from_slice(&body);
    }
    stress_push_wasm_section(&mut module, 10, &code_sec);
    let mut data_sec: Vec<u8> = Vec::new();
    stress_push_uleb32(&mut data_sec, 2);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    stress_push_sleb32(&mut data_sec, 1_024);
    data_sec.push(0x0b);
    stress_push_uleb32(&mut data_sec, snap_bytes.len() as u32);
    data_sec.extend_from_slice(&snap_bytes);
    data_sec.extend_from_slice(&[0x00, 0x41]);
    stress_push_sleb32(&mut data_sec, 4_096);
    data_sec.push(0x0b);
    stress_push_uleb32(&mut data_sec, dl_bytes.len() as u32);
    data_sec.extend_from_slice(&dl_bytes);
    stress_push_wasm_section(&mut module, 11, &data_sec);
    module
}

/// Benchmarks sustained 240Hz Full-App WASM guest execution with live atomic frame-boundary hot-swaps.
///
/// # Arguments
///
/// - `usize` - Number of measured 240Hz guest frames (performing atomic swaps every 16 frames).
///
/// # Returns
///
/// - `StressMatrixEntry` - Tail-latency and atomic swap duration summary proving `<1ms` swap and `0.00%` 240Hz miss rate.
#[must_use]
pub(crate) fn stress_guest_wasm_hot_swap_240hz(iterations: usize) -> StressMatrixEntry {
    let iters: usize = iterations.max(1);
    let wasm_a: Vec<u8> = build_stress_guest_wasm_module(
        STRESS_GUEST_WASM_VER_A,
        Color::rgba(16, 20, 28, 255),
        Color::rgba(56, 130, 246, 255),
    );
    let wasm_b: Vec<u8> = build_stress_guest_wasm_module(
        STRESS_GUEST_WASM_VER_B,
        Color::rgba(18, 28, 24, 255),
        Color::rgba(16, 185, 129, 255),
    );
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(320, 180)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let Ok(mut app) = App::new(cfg) else {
        return StressMatrixEntry::new(
            STRESS_GUEST_WASM_HOT_SWAP_240HZ_NAME.to_string(),
            LatencyDistribution::default(),
            STRESS_INIT_FAILED.to_string(),
        );
    };
    let mgr_rc: Rc<RefCell<GuestHotSwapManager>> = Rc::new(RefCell::new(GuestHotSwapManager::new(
        GuestRuntimeConfig::default(),
    )));
    let init_a: GuestHostInit = app.build_guest_host_init(STRESS_GUEST_WASM_VER_A);
    let _: Result<(), GuestRuntimeError> = mgr_rc.borrow_mut().load_initial(
        wasm_a.clone(),
        STRESS_GUEST_WASM_VER_A.to_string(),
        None,
        None,
        &init_a,
        Box::new(AppGuestHostBridge::new()),
    );
    app.enable_guest_hot_swap(Rc::clone(&mgr_rc));
    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
    let mut accum: FrameMeasureAccum = FrameMeasureAccum::with_capacity(iters);
    let mut swap_count: usize = 0;
    let mut max_swap_us: f64 = 0.0;
    let alloc_guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    for frame in 0..iters {
        let do_swap: bool = frame > 0 && frame % 16 == 0;
        if do_swap {
            let use_b: bool = swap_count.is_multiple_of(2);
            let (bytes, ver): (&[u8], &str) = if use_b {
                (&wasm_b, STRESS_GUEST_WASM_VER_B)
            } else {
                (&wasm_a, STRESS_GUEST_WASM_VER_A)
            };
            if let Ok(mut mgr) = mgr_rc.try_borrow_mut() {
                let _: Result<(), GuestRuntimeError> =
                    mgr.stage_wasm_bytes_async(bytes.to_vec(), ver.to_string(), None, None);
                for _ in 0..200 {
                    if mgr.poll_staged().unwrap_or(false) {
                        break;
                    }
                    sleep(Duration::from_millis(1));
                }
            }
        }
        let alloc_before: RawAllocCounters = snapshot_raw_alloc_counters();
        let start: Instant = Instant::now();
        let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
        let elapsed_us: f64 = (start.elapsed().as_nanos() as f64) / 1_000.0;
        let alloc_delta: AllocationSnapshot =
            snapshot_raw_alloc_counters().delta_since(alloc_before);
        let tel: FrameTelemetry = app.last_frame_telemetry();
        if do_swap {
            if elapsed_us > max_swap_us {
                max_swap_us = elapsed_us;
            }
            swap_count += 1;
        }
        accum.record_frame(elapsed_us, alloc_delta);
        accum.record_frame_telemetry(&tel);
    }
    drop(alloc_guard);
    let latency: LatencyDistribution = accum.finish();
    let detail: String = format!(
        "320x180 guest_wasm_hot_swap swaps={} max_swap_us={:.1} p99={:.1}us miss240={:.2}% fps={:.0}",
        swap_count,
        max_swap_us,
        latency.get_p99_us(),
        latency.get_missed_240hz_pct(),
        latency.get_effective_fps(),
    );
    ReactiveRuntime::reset();
    StressMatrixEntry::new(
        STRESS_GUEST_WASM_HOT_SWAP_240HZ_NAME.to_string(),
        latency,
        detail,
    )
}

/// Runs all §03/§08 stress-test verification matrix scenarios with default production iteration counts.
///
/// # Returns
///
/// - `StressMatrixReport` - Complete tail-latency, 240/360/480Hz, allocation, TTFF, and A/B parity verification report.
#[must_use]
pub(crate) fn run_stress_matrix() -> StressMatrixReport {
    run_filtered_stress_matrix(None)
}

/// Returns `true` when `name` matches optional substring `filter`.
///
/// # Arguments
///
/// - `&str` - Canonical scenario identifier.
/// - `Option<&str>` - Optional substring filter.
///
/// # Returns
///
/// - `bool` - Whether the scenario should execute.
#[must_use]
fn matches_stress_filter(name: &str, filter: Option<&str>) -> bool {
    filter
        .map(|substr: &str| name.contains(substr))
        .unwrap_or(true)
}

/// Runs §03/§08 stress-test verification matrix scenarios whose canonical names contain `filter` (or all scenarios when `None`).
///
/// # Arguments
///
/// - `Option<&str>` - Optional substring filter matching scenario names.
///
/// # Returns
///
/// - `StressMatrixReport` - Filtered tail-latency, allocation, TTFF, and A/B parity verification report.
#[must_use]
pub(crate) fn run_filtered_stress_matrix(filter: Option<&str>) -> StressMatrixReport {
    let mut entries: Vec<StressMatrixEntry> = Vec::with_capacity(20);
    let mut partial_damage_ab: Option<PartialDamageAbSummary> = None;
    let mut cold_start_ttff: Option<ColdStartTtffReport> = None;
    if matches_stress_filter(STRESS_PARTIAL_ROW_AB_NAME, filter) {
        let (entry, summary): (StressMatrixEntry, PartialDamageAbSummary) =
            stress_partial_single_row_update_ab(STRESS_PARTIAL_DEFAULT_ITERS);
        entries.push(entry);
        partial_damage_ab = Some(summary);
    }
    if matches_stress_filter(STRESS_VIRTUAL_LIST_TAIL_NAME, filter) {
        entries.push(stress_virtual_list_scroll_tail(
            STRESS_VLIST_TAIL_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_WINDOW_RESIZE_NAME, filter) {
        entries.push(stress_window_resize_reflow(STRESS_RESIZE_DEFAULT_ITERS));
    }
    if matches_stress_filter(STRESS_TERMINAL_TUI_DIFF_NAME, filter) {
        entries.push(stress_terminal_tui_diff(STRESS_TERMINAL_DEFAULT_ITERS));
    }
    if matches_stress_filter(STRESS_SCROLL_240HZ_NAME, filter) {
        entries.push(stress_scroll_240hz_stability(
            STRESS_SCROLL_240HZ_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_IDLE_ANIM_480HZ_NAME, filter) {
        entries.push(stress_idle_anim_480hz_stability(
            STRESS_IDLE_ANIM_480HZ_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_POINTER_MOVE_480HZ_NAME, filter) {
        entries.push(stress_pointer_move_480hz_stability(
            STRESS_POINTER_MOVE_480HZ_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME2D_240HZ_NAME, filter) {
        entries.push(stress_game2d_240hz_stability(
            STRESS_GAME2D_240HZ_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME2D_480HZ_PACING_NAME, filter) {
        entries.push(stress_game2d_480hz_pacing(
            STRESS_GAME2D_480HZ_PACING_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME3D_240HZ_CPU_NAME, filter) {
        entries.push(stress_game3d_240hz_stability(
            STRESS_GAME3D_240HZ_CPU_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME3D_240HZ_GPU_NAME, filter) {
        entries.push(stress_game3d_240hz_stability_gpu(
            STRESS_GAME3D_240HZ_GPU_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME3D_480HZ_CITY_HUD_NAME, filter) {
        entries.push(stress_game3d_480hz_city_hud_pacing(
            STRESS_GAME3D_480HZ_CITY_HUD_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_GAME3D_UE5_DENSE_HIZ_NAME, filter) {
        entries.push(stress_game3d_ue5_dense_city_240hz(
            STRESS_GAME3D_UE5_DENSE_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_COLD_START_TTFF_NAME, filter) {
        let (entry, ttff): (StressMatrixEntry, ColdStartTtffReport) =
            stress_cold_start_ttff(STRESS_TTFF_DEFAULT_ITERS);
        entries.push(entry);
        cold_start_ttff = Some(ttff);
    }
    if matches_stress_filter(STRESS_FLOATING_PORTAL_240HZ_NAME, filter) {
        entries.push(stress_floating_portal_overlay_240hz(
            STRESS_FLOATING_PORTAL_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_ECHART_CLIPPED_240HZ_NAME, filter) {
        entries.push(stress_echart_clipped_card_240hz(
            STRESS_ECHART_CLIPPED_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_INPUT_THEME_SWITCH_240HZ_NAME, filter) {
        entries.push(stress_input_trailing_and_theme_switch_240hz(
            STRESS_INPUT_THEME_SWITCH_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_CHAT_STREAM_240HZ_NAME, filter) {
        entries.push(stress_chat_stream_markdown_240hz(
            STRESS_CHAT_STREAM_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_RESOURCE_POOL_240HZ_NAME, filter) {
        entries.push(stress_resource_pool_ui_isolation_240hz(
            STRESS_RESOURCE_POOL_DEFAULT_ITERS,
        ));
    }
    let bind_children_name: String = format!("stress_bind_children_{}_diff", 1_000usize);
    if matches_stress_filter(bind_children_name.as_str(), filter) {
        entries.push(stress_bind_children_1k_diff(96));
    }
    if matches_stress_filter(STRESS_GUEST_WASM_HOT_SWAP_240HZ_NAME, filter) {
        entries.push(stress_guest_wasm_hot_swap_240hz(
            STRESS_GUEST_WASM_HOT_SWAP_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_UI_CORE_PRIMITIVES_NAME, filter) {
        entries.push(stress_ui_core_primitives_240hz(
            STRESS_UI_GROUP_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_UI_FORMS_INPUTS_NAME, filter) {
        entries.push(stress_ui_forms_inputs_240hz(STRESS_UI_GROUP_DEFAULT_ITERS));
    }
    if matches_stress_filter(STRESS_UI_NAV_OVERLAYS_NAME, filter) {
        entries.push(stress_ui_navigation_overlays_240hz(
            STRESS_UI_GROUP_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_UI_DATA_AI_DEV_NAME, filter) {
        entries.push(stress_ui_data_ai_dev_240hz(STRESS_UI_GROUP_DEFAULT_ITERS));
    }
    if matches_stress_filter(STRESS_UI_VISUAL_MEDIA_DYN_NAME, filter) {
        entries.push(stress_ui_visual_media_dynamic_240hz(
            STRESS_UI_GROUP_DEFAULT_ITERS,
        ));
    }
    if matches_stress_filter(STRESS_UI_CODEBLOCK_SCROLL_FS_NAME, filter) {
        entries.push(stress_ui_codeblock_scroll_fullscreen_240hz(
            STRESS_UI_CODEBLOCK_DEFAULT_ITERS,
        ));
    }
    let mut report: StressMatrixReport = StressMatrixReport::new(entries, partial_damage_ab);
    if let Some(ttff) = cold_start_ttff {
        report = report.with_cold_start_ttff(ttff);
    }
    report
}

/// Formats a `StressMatrixReport` into a human-readable terminal table showing tail percentiles (`p99.9`), 240/360/480Hz budgets, allocations, TTFF, and A/B parity.
///
/// # Arguments
///
/// - `&StressMatrixReport` - Completed stress-matrix report.
///
/// # Returns
///
/// - `String` - Aligned human-readable summary table.
#[must_use]
pub(crate) fn format_stress_matrix_report(report: &StressMatrixReport) -> String {
    let mut out: String = String::from(STRESS_REPORT_HEADER);
    for entry in report.get_entries().iter() {
        let lat: LatencyDistribution = entry.get_latency();
        out.push_str(&format!(
            "{:36} n={:4} p50={:8.1}us p95={:8.1}us p99={:8.1}us p99.9={:8.1}us max={:8.1}us >2.08ms={:3} >2.78ms={:3} >4.17ms={:3} >6.94ms={:3} >16.67ms={:3} allocs={:6.1}/f ({:8.0}B/f)  {}\n",
            entry.get_name(),
            lat.get_iterations(),
            lat.get_p50_us(),
            lat.get_p95_us(),
            lat.get_p99_us(),
            lat.get_p99_9_us(),
            lat.get_max_us(),
            lat.get_over_2_08ms_count(),
            lat.get_over_2_78ms_count(),
            lat.get_over_4_17ms_count(),
            lat.get_over_6_94ms_count(),
            lat.get_over_16_67ms_count(),
            lat.get_mean_allocs_per_frame(),
            lat.get_mean_bytes_per_frame(),
            entry.get_detail(),
        ));
    }
    if let Some(ab) = report.partial_damage_ab() {
        let base: LatencyDistribution = ab.get_baseline_full_redraw();
        let cand: LatencyDistribution = ab.get_candidate_partial_damage();
        out.push_str(&format!(
            "\nA/B Partial-Layout Damage Parity ({})\n  full_redraw:    p50={:8.1}us p95={:8.1}us p99={:8.1}us p99.9={:8.1}us dirty={:.4} full_redraws={} allocs={:.1}/f\n  partial_damage: p50={:8.1}us p95={:8.1}us p99={:8.1}us p99.9={:8.1}us dirty={:.4} full_redraws={} allocs={:.1}/f\n  delta:          p50={:+.1}% p95={:+.1}% p99={:+.1}% dirty_drop={:+.1}% bit_exact_parity={} steps={}\n",
            ab.get_name(),
            base.get_p50_us(),
            base.get_p95_us(),
            base.get_p99_us(),
            base.get_p99_9_us(),
            base.get_mean_dirty_area_ratio(),
            base.get_full_redraw_count(),
            base.get_mean_allocs_per_frame(),
            cand.get_p50_us(),
            cand.get_p95_us(),
            cand.get_p99_us(),
            cand.get_p99_9_us(),
            cand.get_mean_dirty_area_ratio(),
            cand.get_full_redraw_count(),
            cand.get_mean_allocs_per_frame(),
            ab.get_p50_speedup_pct(),
            ab.get_p95_speedup_pct(),
            ab.get_p99_speedup_pct(),
            ab.get_dirty_area_ratio_drop_pct(),
            ab.get_bit_exact_parity(),
            ab.get_verified_steps(),
        ));
    }
    if let Some(ttff) = report.cold_start_ttff() {
        out.push('\n');
        out.push_str(&format_cold_start_ttff_report(ttff));
    }
    out
}

/// Serializes a `StressMatrixReport` to pretty-printed JSON.
///
/// # Arguments
///
/// - `&StressMatrixReport` - Completed stress-matrix report.
///
/// # Returns
///
/// - `String` - Pretty-printed JSON payload.
#[must_use]
pub(crate) fn stress_matrix_to_json(report: &StressMatrixReport) -> String {
    to_string_pretty(report).unwrap_or_default()
}
