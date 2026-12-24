use super::*;

/// Computes the nearest-rank quantile from an unsorted slice of `f64` values.
///
/// # Arguments
///
/// - `&[f64]` - Input scalar samples.
/// - `f64` - Target quantile in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `f64` - Selected nearest-rank value (`0.0` if empty).
#[must_use]
fn ttff_quantile(values: &[f64], quantile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f64> = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let clamped: f64 = quantile.clamp(0.0, 1.0);
    let rank: usize = ((sorted.len() as f64) * clamped).ceil() as usize;
    let idx: usize = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted[idx]
}

/// Converts an elapsed `Duration` between stage timestamps into floating-point milliseconds.
///
/// # Arguments
///
/// - `Duration` - Monotonic stage duration.
///
/// # Returns
///
/// - `f64` - Elapsed milliseconds with nanosecond precision.
#[must_use]
fn duration_ms(dur: Duration) -> f64 {
    (dur.as_nanos() as f64) / 1_000_000.0
}

/// Executes one complete cold-start boot sequence from `t0` through verified first frame presentation.
///
/// # Returns
///
/// - `ColdStartTtffStages` - Per-stage `ms` breakdown, layout/paint counts, and cold-boot heap allocations.
#[must_use]
pub(crate) fn measure_single_cold_start_ttff() -> ColdStartTtffStages {
    ReactiveRuntime::reset();
    let guard: AllocationScopeGuard = AllocationScopeGuard::enter();
    let t0: Instant = Instant::now();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(TTFF_VIEWPORT_W, TTFF_VIEWPORT_H)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    run_headless_bench_app(
        config_spec,
        ColdStartTtffStages::default(),
        move |mut app: App| {
            app.set_telemetry_enabled(true);
            let t1: Instant = Instant::now();
            let font: NativeSystemFont = NativeSystemFont::system();
            let mut probe_atlas: GlyphAtlas = GlyphAtlas::default();
            for ch in TTFF_FONT_PROBE_CHARS.iter() {
                let key: GlyphKey = GlyphKey::new(*ch, 140, false);
                let _: &RasterizedGlyph = probe_atlas.get_or_rasterize_with(key, &font);
            }
            let t2: Instant = Instant::now();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
            let palette: ThemePalette = tokens.get_palette();
            let geometry: ThemeGeometry = tokens.get_geometry();
            let _: NodeId = app.mount(|| {
                let column_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(palette.get_background())
                };
                let grid_style: Style = style! {
                    Layout::GridColumns(GridTracks::Count(3))
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let column_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Space::Gap(Length::Number(SPACE_XS))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(palette.get_card())
                    Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Paint::Shadow(geometry.get_shadow_sm())
                };
                let text_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(palette.get_card_foreground())
                };
                let text_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(11.0))
                    Text::Color(palette.get_muted_foreground())
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                };
                view! {
                    column {
                        style: column_style
                        EuvHeader {
                            title: TTFF_HEADER_TITLE.to_string()
                            subtitle: TTFF_HEADER_SUBTITLE.to_string()
                            tokens: tokens
                        }
                        grid {
                            style: grid_style
                            for idx in 0..TTFF_CARD_COUNT {
                                column {
                                    style: column_secondary_style
                                    text {
                                        style: text_style
                                        { format!("{BENCH_TITLE} #{idx}") }
                                    }
                                    text {
                                        style: text_secondary_style
                                        { BENCH_CARD_WRAP_COPY }
                                    }
                                    row {
                                        style: row_style
                                        EuvBadge {
                                            label: BENCH_BADGE.to_string()
                                            tone: EuvTone::Primary
                                            tokens: tokens
                                        }
                                        EuvButton {
                                            label: BENCH_BTN_LABEL.to_string()
                                            variant: EuvButtonVariant::Secondary
                                            size: EuvButtonSize::Small
                                            tokens: tokens
                                        }
                                    }
                                    EuvProgress {
                                        value: ((idx as f32) + 1.0) * 0.14
                                        tokens: tokens
                                    }
                                }
                            }
                        }
                    }
                }
            });
            let t3: Instant = Instant::now();
            let viewport: Size = Size::new(TTFF_VIEWPORT_W as f32, TTFF_VIEWPORT_H as f32);
            let scene: SceneHandle = app.get_scene().clone();
            let layout_stats: LayoutStats = scene.with_write(
                |tree: &mut SceneTree| app.get_mut_layout_engine().compute(tree, viewport),
                LayoutStats::default(),
            );
            let t4: Instant = Instant::now();
            let mut display_list: DisplayList = DisplayList::default();
            scene.with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, viewport, 1.0, COLOR_WHITE, &mut display_list);
                },
                (),
            );
            let paint_commands: usize = display_list.len();
            let t5: Instant = Instant::now();
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::RedrawRequested(wid));
            let frame_stats: FrameStats = app.step_frame().unwrap_or_default();
            let t6: Instant = Instant::now();
            let alloc_snap: AllocationSnapshot = guard.elapsed_snapshot();
            drop(guard);
            let non_blank_pixels: usize = app
                .get_renderer()
                .framebuffer()
                .map(|fb: &Framebuffer| {
                    fb.get_pixels()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .filter(|px: &&[u8; 4]| [px[0], px[1], px[2]] != [255, 255, 255])
                        .count()
                })
                .unwrap_or(0);
            let app_renderer_init_ms: f64 = duration_ms(t1.saturating_duration_since(t0));
            let font_ready_ms: f64 = duration_ms(t2.saturating_duration_since(t1));
            let initial_mount_ms: f64 = duration_ms(t3.saturating_duration_since(t2));
            let first_layout_ms: f64 = duration_ms(t4.saturating_duration_since(t3));
            let first_paint_ms: f64 = duration_ms(t5.saturating_duration_since(t4));
            let first_present_ms: f64 = duration_ms(t6.saturating_duration_since(t5));
            let ready_ms: f64 = duration_ms(t3.saturating_duration_since(t0));
            let total_ttff_ms: f64 = duration_ms(t6.saturating_duration_since(t0));
            ColdStartTtffStages {
                app_renderer_init_ms,
                font_ready_ms,
                initial_mount_ms,
                first_layout_ms,
                first_paint_ms,
                first_present_ms,
                ready_ms,
                total_ttff_ms,
                layout_nodes: layout_stats.get_nodes_computed(),
                paint_commands,
                draw_batches: frame_stats.get_draw_batches(),
                non_blank_pixels,
                alloc_count: alloc_snap.get_alloc_count(),
                bytes_allocated: alloc_snap.get_bytes_allocated(),
            }
        },
    )
}

/// Runs `iterations` independent cold-start TTFF measurements and summarizes per-stage medians and tail totals.
///
/// # Arguments
///
/// - `usize` - Number of independent cold-start runs to execute.
///
/// # Returns
///
/// - `ColdStartTtffReport` - Aggregated stage breakdown and raw per-run samples.
#[must_use]
pub(crate) fn run_cold_start_ttff_report(iterations: usize) -> ColdStartTtffReport {
    let count: usize = iterations.max(1);
    let mut runs: Vec<ColdStartTtffStages> = Vec::with_capacity(count);
    for _ in 0..count {
        runs.push(measure_single_cold_start_ttff());
    }
    let init_vals: Vec<f64> = runs
        .iter()
        .map(|source_val: &ColdStartTtffStages| source_val.get_app_renderer_init_ms())
        .collect();
    let font_vals: Vec<f64> = runs
        .iter()
        .map(|scale_val: &ColdStartTtffStages| scale_val.get_font_ready_ms())
        .collect();
    let mount_vals: Vec<f64> = runs
        .iter()
        .map(|series_item: &ColdStartTtffStages| series_item.get_initial_mount_ms())
        .collect();
    let layout_vals: Vec<f64> = runs
        .iter()
        .map(|text_slice: &ColdStartTtffStages| text_slice.get_first_layout_ms())
        .collect();
    let paint_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_primary: &ColdStartTtffStages| source_val_primary.get_first_paint_ms())
        .collect();
    let present_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_secondary: &ColdStartTtffStages| {
            source_val_secondary.get_first_present_ms()
        })
        .collect();
    let ready_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_next: &ColdStartTtffStages| source_val_next.get_ready_ms())
        .collect();
    let total_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_alt: &ColdStartTtffStages| source_val_alt.get_total_ttff_ms())
        .collect();
    let alloc_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_inner: &ColdStartTtffStages| source_val_inner.get_alloc_count() as f64)
        .collect();
    let byte_vals: Vec<f64> = runs
        .iter()
        .map(|source_val_local: &ColdStartTtffStages| source_val_local.get_bytes_allocated() as f64)
        .collect();
    let rep: ColdStartTtffStages = runs.last().copied().unwrap_or_default();
    let median: ColdStartTtffStages = ColdStartTtffStages {
        app_renderer_init_ms: ttff_quantile(&init_vals, 0.50),
        font_ready_ms: ttff_quantile(&font_vals, 0.50),
        initial_mount_ms: ttff_quantile(&mount_vals, 0.50),
        first_layout_ms: ttff_quantile(&layout_vals, 0.50),
        first_paint_ms: ttff_quantile(&paint_vals, 0.50),
        first_present_ms: ttff_quantile(&present_vals, 0.50),
        ready_ms: ttff_quantile(&ready_vals, 0.50),
        total_ttff_ms: ttff_quantile(&total_vals, 0.50),
        layout_nodes: rep.get_layout_nodes(),
        paint_commands: rep.get_paint_commands(),
        draw_batches: rep.get_draw_batches(),
        non_blank_pixels: rep.get_non_blank_pixels(),
        alloc_count: ttff_quantile(&alloc_vals, 0.50).round() as u64,
        bytes_allocated: ttff_quantile(&byte_vals, 0.50).round() as u64,
    };
    let p95_total_ttff_ms: f64 = ttff_quantile(&total_vals, 0.95);
    let max_total_ttff_ms: f64 = ttff_quantile(&total_vals, 1.0);
    ColdStartTtffReport::new(count, median, p95_total_ttff_ms, max_total_ttff_ms, runs)
}

/// Benchmarks cold-start TTFF stages (`t0` boot through first present) as a standard `BenchMetric`.
///
/// # Arguments
///
/// - `usize` - Number of cold-start iterations to measure.
///
/// # Returns
///
/// - `BenchMetric` - Measured cold-start TTFF latency, stage breakdown, and boot allocation telemetry.
#[must_use]
pub(crate) fn bench_cold_start_ttff(iterations: usize) -> BenchMetric {
    let report: ColdStartTtffReport = run_cold_start_ttff_report(iterations);
    let med: ColdStartTtffStages = report.get_median();
    let total_ns: f64 = report
        .get_runs()
        .iter()
        .map(|run: &ColdStartTtffStages| run.get_total_ttff_ms() * 1_000_000.0)
        .sum();
    let elapsed: Duration = Duration::from_nanos(total_ns.max(1.0) as u64);
    let total_allocs: u64 = report
        .get_runs()
        .iter()
        .map(|run: &ColdStartTtffStages| run.get_alloc_count())
        .sum();
    let total_bytes: u64 = report
        .get_runs()
        .iter()
        .map(|run: &ColdStartTtffStages| run.get_bytes_allocated())
        .sum();
    let detail: String = format!(
        "init={:.2}ms font={:.2}ms mount={:.2}ms layout={:.2}ms paint={:.2}ms present={:.2}ms total={:.2}ms p95={:.2}ms nodes={} cmds={} batches={} non_blank_px={} allocs={} bytes={}",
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
    let snap: AllocationSnapshot = AllocationSnapshot::new(
        total_allocs,
        0,
        total_bytes,
        0,
        0,
        0,
        med.get_bytes_allocated(),
    );
    BenchMetric::from_elapsed(TTFF_BENCH_NAME, report.get_iterations(), elapsed, detail)
        .with_allocations(snap)
}

/// Formats a `ColdStartTtffReport` into an aligned human-readable terminal breakdown.
///
/// # Arguments
///
/// - `&ColdStartTtffReport` - Completed cold-start TTFF report.
///
/// # Returns
///
/// - `String` - Formatted per-stage millisecond breakdown table.
#[must_use]
pub(crate) fn format_cold_start_ttff_report(report: &ColdStartTtffReport) -> String {
    let med: ColdStartTtffStages = report.get_median();
    format!(
        "{}runs={} total_p50={:.3}ms total_p95={:.3}ms total_max={:.3}ms ready_p50={:.3}ms\n  t0->t1 app+renderer_init : {:.3}ms\n  t1->t2 font_ready        : {:.3}ms\n  t2->t3 initial_mount     : {:.3}ms\n  t3->t4 first_layout      : {:.3}ms (nodes={})\n  t4->t5 first_paint       : {:.3}ms (commands={})\n  t5->t6 first_present     : {:.3}ms (batches={}, non_blank_px={})\n  cold_boot_heap           : allocs={} bytes={}\n",
        TTFF_REPORT_HEADER,
        report.get_iterations(),
        med.get_total_ttff_ms(),
        report.get_p95_total_ttff_ms(),
        report.get_max_total_ttff_ms(),
        med.get_ready_ms(),
        med.get_app_renderer_init_ms(),
        med.get_font_ready_ms(),
        med.get_initial_mount_ms(),
        med.get_first_layout_ms(),
        med.get_layout_nodes(),
        med.get_first_paint_ms(),
        med.get_paint_commands(),
        med.get_first_present_ms(),
        med.get_draw_batches(),
        med.get_non_blank_pixels(),
        med.get_alloc_count(),
        med.get_bytes_allocated(),
    )
}

/// Serializes a `ColdStartTtffReport` to pretty-printed JSON.
///
/// # Arguments
///
/// - `&ColdStartTtffReport` - Completed cold-start TTFF report.
///
/// # Returns
///
/// - `String` - Pretty-printed JSON payload.
#[must_use]
pub(crate) fn cold_start_ttff_to_json(report: &ColdStartTtffReport) -> String {
    to_string_pretty(report).unwrap_or_default()
}
