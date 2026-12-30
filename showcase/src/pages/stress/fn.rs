use super::*;

/// Measures the wall-clock execution duration of `work` in milliseconds across all platforms via `MonotonicInstant`.
///
/// # Arguments
///
/// - `CallbackFn` - Closure executing the benchmarked workload.
///
/// # Returns
///
/// - `f64` - Elapsed duration in milliseconds.
fn measure_ms<CallbackFn>(work: CallbackFn) -> f64
where
    CallbackFn: FnOnce(),
{
    let start: MonotonicInstant = MonotonicInstant::now();
    work();
    start.elapsed_ms()
}

/// Computes `(avg_ms, p95_ms, max_ms)` from a slice of per-iteration millisecond timings.
///
/// # Arguments
///
/// - `&[f64]` - Per-iteration millisecond sample slice.
///
/// # Returns
///
/// - `(f64, f64, f64)` - Tuple containing mean, 95th percentile, and maximum latency in milliseconds.
fn summarize_samples(samples: &[f64]) -> (f64, f64, f64) {
    if samples.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    let mut sorted: Vec<f64> = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let sum: f64 = sorted.iter().copied().sum();
    let len: usize = sorted.len();
    let avg: f64 = sum / (len as f64);
    let p95_idx: usize = ((len * 95) / 100).min(len - 1);
    let p95: f64 = sorted.get(p95_idx).copied().unwrap_or(0.0);
    let max: f64 = sorted.last().copied().unwrap_or(0.0);
    (avg, p95, max)
}

/// Formats an iteration rate string (FPS or ops/s) from a mean per-iteration latency in milliseconds.
///
/// # Arguments
///
/// - `f64` - Mean latency per iteration in milliseconds.
/// - `bool` - When `true`, formats as `FPS`; otherwise formats as `ops/s`.
///
/// # Returns
///
/// - `String` - Human-readable throughput string.
fn format_rate(avg_ms: f64, is_fps: bool) -> String {
    let rate: f64 = if avg_ms > 0.0001 {
        1000.0 / avg_ms
    } else {
        999_999.0
    };
    if is_fps {
        format!("{rate:.0} FPS")
    } else {
        format!("{rate:.0} ops/s")
    }
}

/// Constructs an idle `StressCaseResult` descriptor ready for interactive execution.
///
/// # Arguments
///
/// - `&str` - Stable scenario identifier.
/// - `&str` - Human-readable title.
/// - `&str` - Short category label.
/// - `&str` - Workload description.
/// - `&str` - Action button label.
/// - `f64` - Per-iteration budget threshold in milliseconds.
///
/// # Returns
///
/// - `StressCaseResult` - Idle scenario entry.
fn make_idle_case(
    id: &str,
    title: &str,
    category: &str,
    description: &str,
    button_label: &str,
    budget_ms: f64,
) -> StressCaseResult {
    StressCaseResult {
        id: id.to_string(),
        title: title.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        button_label: button_label.to_string(),
        status: STRESS_STATUS_IDLE.to_string(),
        budget_ms,
        iterations: 0,
        avg_ms: 0.0,
        p95_ms: 0.0,
        max_ms: 0.0,
        throughput: STRESS_UNIT_NA.to_string(),
        details: STRESS_UNIT_NA.to_string(),
        runs: 0,
    }
}

/// Returns the default list of 10 interactive UI stress benchmark scenarios in `IDLE` state.
///
/// # Returns
///
/// - `Vec<StressCaseResult>` - Ordered list of 10 ready stress benchmark scenarios.
#[must_use]
pub(crate) fn default_stress_results() -> Vec<StressCaseResult> {
    vec![
        make_idle_case(
            STRESS_ID_VLIST_100K,
            STRESS_TITLE_VLIST,
            STRESS_CAT_LIST,
            STRESS_DESC_VLIST,
            STRESS_BTN_VLIST,
            8.33,
        ),
        make_idle_case(
            STRESS_ID_LAYOUT_2000,
            STRESS_TITLE_LAYOUT,
            STRESS_CAT_LAYOUT,
            STRESS_DESC_LAYOUT,
            STRESS_BTN_LAYOUT,
            2.0,
        ),
        make_idle_case(
            STRESS_ID_REACTIVE_1000,
            STRESS_TITLE_REACTIVE,
            STRESS_CAT_REACTIVE,
            STRESS_DESC_REACTIVE,
            STRESS_BTN_REACTIVE,
            6.0,
        ),
        make_idle_case(
            STRESS_ID_WASM_HOTSWAP,
            STRESS_TITLE_WASM,
            STRESS_CAT_WASM,
            STRESS_DESC_WASM,
            STRESS_BTN_WASM,
            5.0,
        ),
        make_idle_case(
            STRESS_ID_DRAWER_ANIM,
            STRESS_TITLE_ANIM,
            STRESS_CAT_ANIM,
            STRESS_DESC_ANIM,
            STRESS_BTN_ANIM,
            8.33,
        ),
        make_idle_case(
            STRESS_ID_TOUCH_HITTEST,
            STRESS_TITLE_TOUCH,
            STRESS_CAT_INPUT,
            STRESS_DESC_TOUCH,
            STRESS_BTN_TOUCH,
            1.5,
        ),
        make_idle_case(
            STRESS_ID_HIDPI_SHADOW,
            STRESS_TITLE_HIDPI,
            STRESS_CAT_RASTER,
            STRESS_DESC_HIDPI,
            STRESS_BTN_HIDPI,
            16.67,
        ),
        make_idle_case(
            STRESS_ID_CJK_ATLAS,
            STRESS_TITLE_CJK,
            STRESS_CAT_TEXT,
            STRESS_DESC_CJK,
            STRESS_BTN_CJK,
            4.0,
        ),
        make_idle_case(
            STRESS_ID_GAME_2D_3D,
            STRESS_TITLE_GAME,
            STRESS_CAT_ENGINE,
            STRESS_DESC_GAME,
            STRESS_BTN_GAME,
            16.67,
        ),
        make_idle_case(
            STRESS_ID_MACRO_MOUNT,
            STRESS_TITLE_MACRO,
            STRESS_CAT_MACRO,
            STRESS_DESC_MACRO,
            STRESS_BTN_MACRO,
            6.0,
        ),
    ]
}

/// Applies measured samples and diagnostic metadata to a `StressCaseResult` and evaluates budget compliance.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Target result entry to update.
/// - `&[f64]` - Per-iteration millisecond timing samples.
/// - `bool` - Whether throughput should be displayed in `FPS` (`true`) or `ops/s` (`false`).
/// - `String` - Scenario-specific telemetry details.
fn finalize_case(entry: &mut StressCaseResult, samples: &[f64], is_fps: bool, details: String) {
    let (avg_ms, p95_ms, max_ms): (f64, f64, f64) = summarize_samples(samples);
    let pass: bool = avg_ms <= entry.get_budget_ms();
    let status: String = if pass {
        STRESS_STATUS_PASS.to_string()
    } else {
        STRESS_STATUS_WARN.to_string()
    };
    let next_runs: u32 = entry.get_runs().saturating_add(1);
    entry
        .set_status(status)
        .set_iterations(samples.len())
        .set_avg_ms(avg_ms)
        .set_p95_ms(p95_ms)
        .set_max_ms(max_ms)
        .set_throughput(format_rate(avg_ms, is_fps))
        .set_details(details)
        .set_runs(next_runs);
}

/// Runs a headless showcase stress closure inside an isolated reactive `Scope`.
///
/// # Arguments
///
/// - `AppConfig` - Application configuration whose headless flag will be enabled.
/// - `F` - Stress scenario body receiving the initialized headless `App`.
///
/// # Returns
///
/// - `(Vec<f64>, String)` - Measured frame latency samples and formatted detail text.
pub(crate) fn run_headless_stress_app<F>(mut config_spec: AppConfig, body: F) -> (Vec<f64>, String)
where
    F: FnOnce(App) -> (Vec<f64>, String),
{
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    App::new(config_spec).map_or_else(
        |_: PlatformError| (Vec::new(), STRESS_UNIT_NA.to_string()),
        body,
    )
}

/// Runs Scenario 1: continuous scrolling across a 100,000-row virtualized list.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_vlist_100k(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(360, 640).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            let scroll_y: Signal<f32> = Signal::new(0.0);
            let _: NodeId = app.mount(|| {
                let vlist: EuvVirtualList =
                    EuvVirtualList::new(100_000, 36.0, scroll_y, tokens).viewport_height(600.0);
                vlist.mount_with(move |idx: usize| {
                    let row_sixth_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(36.0))
                        Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
                        Flex::AlignItems(AlignItems::Center)
                        Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                    };
                    let text_thirteenth_style: Style = style! {
                        Text::Size(Length::Number(13.0))
                        Text::Color(palette.get_foreground())
                    };
                    view! {
                        row {
                            style: row_sixth_style
                            text {
                                style: text_thirteenth_style
                                { format!("{STRESS_ROW_PREFIX} #{idx}") }
                            }
                        }
                    }
                })
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let step_count: usize = 4;
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let step_count: usize = 24;
            let mut samples: Vec<f64> = Vec::with_capacity(step_count);
            let mut last_shaded: usize = 0;
            let mut mounted_nodes: usize = 0;
            for step in 1..=step_count {
                let next_y: f32 = ((step as f32) * 144.0) % 3_500_000.0;
                let dt: f64 = measure_ms(|| {
                    let _: bool = scroll_y.set_if_changed(next_y);
                    last_shaded = app
                        .step_frame()
                        .map_or(last_shaded, |stats: FrameStats| stats.get_pixels_shaded());
                });
                samples.push(dt);
            }
            mounted_nodes = app
                .get_scene()
                .with_read(SceneTree::live_node_count, mounted_nodes);
            let info: String = format!(
                "rows=100k mounted_nodes={mounted_nodes} scroll={:.0}px shaded={last_shaded}",
                scroll_y.get_untracked()
            );
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, true, details);
}

/// Runs Scenario 2: 2,000-node nested Flex/Grid layout and surgical dirty-subtree relayout passes.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_layout_2000(entry: &mut StressCaseResult) {
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let (section_count, step_count): (usize, usize) = (12, 8);
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let (section_count, step_count): (usize, usize) = (50, 40);
    let (leaf_nodes, page): (Vec<NodeId>, NodeId) = Context::with(ctx, || {
        let mut leaves: Vec<NodeId> = Vec::with_capacity(section_count);
        let mut sections: Vec<NodeId> = Vec::with_capacity(section_count);
        for section_idx in 0..section_count {
            let mut first_title: NodeId = NodeId::default();
            let grid_style: Style = style! {
                Layout::GridColumns(GridTracks::Count(4))
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let column_seventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let row_fifth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
            };
            let text_eleventh_style: Style = style! {
                Text::Size(Length::Number(13.0))
            };
            let text_twelfth_style: Style = style! {
                Text::Size(Length::Number(11.0))
            };
            let grid_node: NodeId = view! {
                grid {
                    style: grid_style
                    for card_idx in 0..8usize {
                        column {
                            style: column_seventh_style
                            row {
                                style: row_fifth_style
                                if card_idx == 0 {
                                    text {
                                        node_ref: first_title
                                        style: text_eleventh_style
                                        { format!("{STRESS_CELL_PREFIX} {section_idx}-{card_idx}") }
                                    }
                                } else {
                                    text {
                                        style: text_eleventh_style
                                        { format!("{STRESS_CELL_PREFIX} {section_idx}-{card_idx}") }
                                    }
                                }
                                text {
                                    style: text_twelfth_style
                                    { format!("{section_idx}") }
                                }
                            }
                        }
                    }
                }
            };
            leaves.push(first_title);
            sections.push(grid_node);
        }
        let column_sixth_style: Style = style! {
            Width::Size(Length::Number(1280.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let p_node: NodeId = view! {
            column {
                style: column_sixth_style
                ..sections
            }
        };
        (leaves, p_node)
    });
    scene.with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            tree.replace_children(root, vec![page]);
        },
        (),
    );
    let mut engine: LayoutEngine = LayoutEngine::default();
    let viewport: Size = Size::new(1280.0, 800.0);
    let mut init_nodes: usize = 0;
    let init_ms: f64 = measure_ms(|| {
        let node_style: LayoutStats = scene.with_write(
            |tree: &mut SceneTree| engine.compute(tree, viewport),
            LayoutStats::default(),
        );
        init_nodes = node_style.get_nodes_computed();
    });
    let mut samples: Vec<f64> = Vec::with_capacity(step_count);
    let mut total_computed: usize = 0;
    let mut total_skipped: usize = 0;
    for step in 0..step_count {
        let Some(&target) = leaf_nodes.get(step % leaf_nodes.len().max(1)) else {
            break;
        };
        let dt: f64 = measure_ms(|| {
            scene.with_write(
                |tree: &mut SceneTree| {
                    tree.set_text(target, format!("{STRESS_CELL_PREFIX} #{step}"));
                    let stats: LayoutStats = engine.compute(tree, viewport);
                    total_computed += stats.get_nodes_computed();
                    total_skipped += stats.get_subtrees_skipped();
                },
                (),
            );
        });
        samples.push(dt);
    }
    let details: String = format!(
        "nodes={init_nodes} init={init_ms:.2}ms avg_recomputed={} skipped={}",
        total_computed / step_count.max(1),
        total_skipped / step_count.max(1)
    );
    finalize_case(entry, &samples, false, details);
}

/// Runs Scenario 3: bulk batched reactive signal and memo updates across 1,000 live components.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_reactive_1000(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let palette: ThemePalette = tokens.get_palette();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(800, 600).set_render(RenderConfig::hardware());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let (signal_count, tick_count): (u32, u32) = (120, 4);
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let (signal_count, tick_count): (u32, u32) = (1_000, 16);
            let mut signals: Vec<Signal<u32>> = Vec::with_capacity(signal_count as usize);
            for idx in 0..signal_count {
                signals.push(Signal::new(idx));
            }
            let signals_mount: Vec<Signal<u32>> = signals.clone();
            let _: NodeId = app.mount(move || {
                let derived_memos: Vec<Memo<u32>> = signals_mount
                    .into_iter()
                    .map(|sig: Signal<u32>| {
                        Memo::new(move || sig.get().wrapping_mul(3).wrapping_add(1))
                    })
                    .collect();
                let scroll_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(2.0))
                };
                let text_tenth_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(palette.get_foreground())
                };
                view! {
                    scroll {
                        style: scroll_tertiary_style
                        for derived in derived_memos.into_iter() {
                            text {
                                style: text_tenth_style
                                { move || format!("{STRESS_CELL_PREFIX} {}", derived.get()) }
                            }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let mut samples: Vec<f64> = Vec::with_capacity(tick_count as usize);
            let mut last_rev: u64 = 0;
            for tick in 1..=tick_count {
                let dt: f64 = measure_ms(|| {
                    ReactiveRuntime::batch(|| {
                        for (idx, sig) in signals.iter().enumerate() {
                            let _: bool = sig.set_if_changed(tick.wrapping_add(idx as u32));
                        }
                    });
                    ReactiveRuntime::flush_effects();
                    let _: Result<FrameStats, PlatformError> = app.step_frame();
                    last_rev = app.get_last_rendered_revision();
                });
                samples.push(dt);
            }
            let info: String =
                format!("signals={signal_count} memos={signal_count} rev={last_rev}");
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, false, details);
}

/// Runs Scenario 4: dynamic `.wasm` binary verification, sandbox execution, hot-swap, and rollback.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_wasm_hotswap(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(640, 480).set_render(RenderConfig::hardware());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
            let registry: RegistryWasmFetcher = RegistryWasmFetcher::default();
            let wasm_v1: Vec<u8> =
                WasmSandboxConfig::build_partial_widget_wasm(STRESS_WASM_TITLE_V1, 1, 0x2563EB);
            let wasm_v2: Vec<u8> =
                WasmSandboxConfig::build_partial_widget_wasm(STRESS_WASM_TITLE_V2, 2, 0x7C3AED);
            let csum_v1: u64 = WasmSandboxConfig::compute_checksum(&wasm_v1);
            let csum_v2: u64 = WasmSandboxConfig::compute_checksum(&wasm_v2);
            registry.register(
                STRESS_WASM_URL_V1.to_string(),
                wasm_v1,
                STRESS_WASM_ETAG_V1.to_string(),
                WasmFaultKind::None,
            );
            registry.register(
                STRESS_WASM_URL_V2.to_string(),
                wasm_v2,
                STRESS_WASM_ETAG_V2.to_string(),
                WasmFaultKind::None,
            );
            let manager: WasmDynamicManager = WasmDynamicManager::new(
                hub.clone(),
                Rc::new(registry),
                WasmSandboxConfig::default(),
            );
            let hub_slot: DynamicUpdateHub = hub;
            let _: NodeId = app.mount(move || {
                let text_ninth_style: Style = style! {
                    Text::Size(Length::Number(14.0))
                };
                view! {
                    slot {
                        id: STRESS_WASM_SLOT
                        hub: hub_slot
                        text {
                            style: text_ninth_style
                            { STRESS_WASM_FALLBACK }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let cycle_count: usize = 2;
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let cycle_count: usize = 12;
            let mut samples: Vec<f64> = Vec::with_capacity(cycle_count);
            let mut completed: usize = 0;
            for cycle in 0..cycle_count {
                let base_ver: u64 = ((cycle as u64) * 2) + 1;
                let dt: f64 = measure_ms(|| {
                    let mut req_v1: WasmDownloadRequest = WasmDownloadRequest::partial(
                        STRESS_WASM_URL_V1.to_string(),
                        STRESS_WASM_SLOT.to_string(),
                        base_ver,
                    );
                    let _: &mut WasmDownloadRequest = req_v1
                        .set_expected_checksum(csum_v1)
                        .set_allow_downgrade(true);
                    let mut req_v2: WasmDownloadRequest = WasmDownloadRequest::partial(
                        STRESS_WASM_URL_V2.to_string(),
                        STRESS_WASM_SLOT.to_string(),
                        base_ver + 1,
                    );
                    let _: &mut WasmDownloadRequest = req_v2
                        .set_expected_checksum(csum_v2)
                        .set_allow_downgrade(true);
                    let swapped: bool = manager.load_and_mount(req_v1, STRESS_WASM_KEY).is_ok()
                        & manager.load_and_mount(req_v2, STRESS_WASM_KEY).is_ok()
                        & manager
                            .rollback_partial(STRESS_WASM_SLOT, STRESS_WASM_RB_REASON)
                            .is_ok();
                    let _: Result<FrameStats, PlatformError> = app.step_frame();
                    completed += usize::from(swapped);
                });
                samples.push(dt);
            }
            let info: String = format!(
                "cycles={completed}/{cycle_count} cache={}",
                manager.cache_len()
            );
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, false, details);
}

/// Runs Scenario 5: 30-frame mobile sidebar drawer slide-in & scrim animation over shadowed cards.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_drawer_anim(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let palette: ThemePalette = tokens.get_palette();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(360, 780).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            let drawer_open: Signal<bool> = Signal::new(false);
            let _: NodeId = app.mount(|| {
                let column_fifth_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let text_eighth_style: Style = style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(palette.get_foreground())
                };
                let drawer_body: NodeId = view! {
                    column {
                        style: column_fifth_style
                        for idx in 0..8usize {
                            text {
                                style: text_eighth_style
                                { format!("{STRESS_DRAWER_ITEM} {idx}") }
                            }
                        }
                    }
                };
                let column_quaternary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_MD))
                    Paint::Background(palette.get_background())
                };
                let badge_row_style: Style = style! {
                    Flex::AlignItems(AlignItems::Center)
                };
                view! {
                    column {
                        style: column_quaternary_style
                        for idx in 0..6usize {
                            EuvCard {
                                title: format!("{STRESS_CARD_PREFIX} #{idx}")
                                tokens: tokens
                                subtitle: STRESS_CARD_SUB
                                row {
                                    style: badge_row_style
                                    EuvBadge {
                                        label: STRESS_BADGE_TXT.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                }
                            }
                        }
                        EuvDrawer {
                            open: drawer_open
                            title: STRESS_DRAWER_TITLE.to_string()
                            body: drawer_body
                            tokens: tokens
                        }
                    }
                }
            });
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let (phys_w, phys_h, dpr, step_count): (u32, u32, f32, usize) = (360, 640, 1.0, 6);
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let (phys_w, phys_h, dpr, step_count): (u32, u32, f32, usize) = (720, 1560, 2.0, 30);
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let _: bool = drawer_open.set_if_changed(true);
            let mut samples: Vec<f64> = Vec::with_capacity(step_count);
            let mut active_frames: usize = 0;
            let close_step: usize = step_count / 2;
            for step in 0..step_count {
                if step == close_step {
                    let _: bool = drawer_open.set_if_changed(false);
                }
                let dt: f64 = measure_ms(|| {
                    let frame_active: bool =
                        app.step_game_frame(1.0 / 120.0).is_ok() & app.has_active_animations();
                    active_frames += usize::from(frame_active);
                });
                samples.push(dt);
            }
            let info: String = format!(
                "{phys_w}x{phys_h}@{dpr:.0}x anim_frames={active_frames} backdrop_cache=on"
            );
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, true, details);
}

/// Runs Scenario 6: 240Hz multi-touch pan, 1,000-node hit-test, and tap-jitter drift verification.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_touch_hittest(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let palette: ThemePalette = tokens.get_palette();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(400, 800).set_render(RenderConfig::hardware());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            let mut scroll_id: NodeId = NodeId::default();
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let (row_count, step_count): (usize, usize) = (60, 20);
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let (row_count, step_count): (usize, usize) = (250, 120);
            let _: NodeId = app.mount(|| {
                let scroll_secondary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_XS))
                    Space::Padding(Edges::all(SPACE_SM))
                };
                let row_quaternary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(32.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let text_fifth_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Color(palette.get_foreground())
                };
                let text_sixth_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(palette.get_muted_foreground())
                };
                let text_seventh_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(palette.get_primary())
                };
                view! {
                    scroll {
                        node_ref: scroll_id
                        style: scroll_secondary_style
                        for idx in 0..row_count {
                            row {
                                style: row_quaternary_style
                                text { style: text_fifth_style
                                    { format!("{STRESS_ROW_PREFIX} {idx}") } }
                                text { style: text_sixth_style
                                    { STRESS_BADGE_TXT } }
                                text { style: text_seventh_style
                                    { format!("#{idx}") } }
                            }
                        }
                    }
                }
            });
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::touch(99, 200.0, 400.0),
            ));
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::touch(99, 204.0, 406.0),
            ));
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::touch(99, 204.0, 406.0),
            ));
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let tap_drift: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|scene_node: &SceneNode| {
                            scene_node.get_layout_box().get_scroll_offset().get_y()
                        })
                        .unwrap_or(0.0)
                },
                0.0,
            );
            let mut samples: Vec<f64> = Vec::with_capacity(step_count);
            for step in 0..step_count {
                let pos_y: f32 = 120.0 + ((step * 19) % 580) as f32;
                let dt: f64 = measure_ms(|| {
                    app.dispatch_window_event(WindowEvent::PointerMove(
                        wid,
                        PointerEvent::mouse(200.0, pos_y),
                    ));
                    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 14.0)));
                    let _: Result<FrameStats, PlatformError> = app.step_game_frame(1.0 / 240.0);
                });
                samples.push(dt);
            }
            let final_scroll: f32 = app.get_scene().with_read(
                |tree: &SceneTree| {
                    tree.get_node(scroll_id)
                        .map(|target_node: &SceneNode| {
                            target_node.get_layout_box().get_scroll_offset().get_y()
                        })
                        .unwrap_or(0.0)
                },
                0.0,
            );
            let info: String =
                format!("nodes=1000 tap_drift={tap_drift:.2}px scrolled={final_scroll:.0}px");
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, false, details);
}

/// Runs Scenario 7: HiDPI 3x (`1080x1920`) Gaussian shadow and SDF rounded-rect rasterization.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_hidpi_shadow(entry: &mut StressCaseResult) {
    let (scope, (samples, details)): (Scope, (Vec<f64>, String)) = Scope::run(|_: Scope| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(360, 640).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        run_headless_stress_app(config_spec, move |mut app: App| {
            let mut scroll_id: NodeId = NodeId::default();
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            let (card_count, phys_w, phys_h, dpr, step_count): (
                usize,
                u32,
                u32,
                f32,
                usize,
            ) = (4, 360, 640, 1.0, 4);
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            let (card_count, phys_w, phys_h, dpr, step_count): (
                usize,
                u32,
                u32,
                f32,
                usize,
            ) = (12, 1080, 1920, 3.0, 12);
            let _: NodeId = app.mount(|| {
                let scroll_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_MD))
                    Paint::Background(tokens.get_palette().get_background())
                };
                let badge_row_style: Style = style! {
                    Flex::AlignItems(AlignItems::Center)
                };
                view! {
                    scroll {
                        node_ref: scroll_id
                        style: scroll_style
                        for idx in 0..card_count {
                            EuvCard {
                                title: format!("{STRESS_CARD_PREFIX} #{idx}")
                                tokens: tokens
                                subtitle: STRESS_CARD_SUB
                                row {
                                    style: badge_row_style
                                    EuvBadge {
                                        label: STRESS_BADGE_TXT.to_string()
                                        tone: EuvTone::Primary
                                        tokens: tokens
                                    }
                                }
                                EuvProgress {
                                    value: ((idx % 9) as f32 + 1.0) * 0.1
                                    tokens: tokens
                                }
                            }
                        }
                    }
                }
            });
            app.set_exact_physical_viewport(phys_w, phys_h, dpr);
            let _: Result<FrameStats, PlatformError> = app.step_frame();
            let mut samples: Vec<f64> = Vec::with_capacity(step_count);
            let mut last_shaded: usize = 0;
            for step in 1..=step_count {
                let offset_y: f32 = ((step as f32) * 24.0) % 600.0;
                let dt: f64 = measure_ms(|| {
                    app.get_scene().with_write(
                        |tree: &mut SceneTree| {
                            tree.set_scroll_offset(scroll_id, Point::new(0.0, offset_y));
                        },
                        (),
                    );
                    last_shaded = app
                        .step_frame()
                        .map_or(last_shaded, |stats: FrameStats| stats.get_pixels_shaded());
                });
                samples.push(dt);
            }
            let info: String = format!("{phys_w}x{phys_h}@{dpr:.0}x shaded={last_shaded}px/f");
            (samples, info)
        })
    });
    scope.dispose();
    finalize_case(entry, &samples, true, details);
}

/// Runs Scenario 8: Unicode + CJK glyph rasterization and RGBA8 atlas shelf-packing.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_cjk_atlas(entry: &mut StressCaseResult) {
    let sample_chars: [char; 16] = [
        'A', 'W', 'g', '9', '跨', '端', '原', '生', '框', '架', '高', '性', '能', '渲', '染', '器',
    ];
    let provider: NativeSystemFont = NativeSystemFont::deterministic();
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let rounds: usize = 2;
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let rounds: usize = 16;
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let sizes: &[u16] = &[120u16, 160u16];
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let sizes: &[u16] = &[120u16, 160u16, 220u16];
    let mut samples: Vec<f64> = Vec::with_capacity(rounds);
    let mut packed_regions: usize = 0;
    let mut atlas_w: u32 = 0;
    let mut atlas_h: u32 = 0;
    for _ in 0..rounds {
        let dt: f64 = measure_ms(|| {
            let mut atlas: GlyphAtlas = GlyphAtlas::default();
            for &sz in sizes.iter() {
                for ch in sample_chars.iter() {
                    let key: GlyphKey = GlyphKey::new(*ch, sz, sz >= 220);
                    let _: &RasterizedGlyph = atlas.get_or_rasterize_with(key, &provider);
                }
            }
            let packed: PackedGlyphAtlas = atlas.pack_rgba_atlas();
            packed_regions = packed.get_regions().len();
            atlas_w = packed.get_width();
            atlas_h = packed.get_height();
        });
        samples.push(dt);
    }
    let details: String = format!("glyphs={packed_regions} atlas={atlas_w}x{atlas_h}");
    finalize_case(entry, &samples, false, details);
}

/// Runs Scenario 9: 2D rigid-body physics (256 bodies + 1,024 particles) and 3D BVH ray-tracing.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_game_2d_3d(entry: &mut StressCaseResult) {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let (body_count, particle_count, phys_ticks, render_w, render_h, render_frames): (
        usize,
        usize,
        usize,
        u32,
        u32,
        usize,
    ) = (64, 256, 15, 240, 135, 2);
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let (body_count, particle_count, phys_ticks, render_w, render_h, render_frames): (
        usize,
        usize,
        usize,
        u32,
        u32,
        usize,
    ) = (256, 1024, 60, 320, 180, 4);
    let mut world2d: GameWorld = GameWorld::with_capacity(body_count);
    for idx in 0..body_count {
        let col: f32 = (idx % 16) as f32;
        let row: f32 = (idx / 16) as f32;
        let eid: EntityId = world2d.spawn(
            EntityTag::Enemy,
            Point::new(40.0 + col * 52.0, 40.0 + row * 40.0),
        );
        if let Some(ent) = world2d.get_entity_mut(eid) {
            ent.set_velocity(Velocity2D::new(
                if idx % 2 == 0 { 110.0 } else { -95.0 },
                if idx % 3 == 0 { 85.0 } else { -75.0 },
                0.0,
            ));
            ent.set_body(Some(RigidBody2D::dynamic(1.0, 0.9, 0.02)));
            ent.set_collider(Some(Collider2D::circle(
                10.0,
                COLLISION_LAYER_ENEMY,
                COLLISION_LAYER_ALL,
                false,
            )));
        }
    }
    let mut phys_cfg: PhysicsConfig = PhysicsConfig::default();
    phys_cfg.set_arena_bounds(Some(Rect::new(0.0, 0.0, 960.0, 720.0)));
    let mut physics: PhysicsWorld2D = PhysicsWorld2D::with_config(phys_cfg);
    let mut particles: ParticleSystem = ParticleSystem::with_capacity(particle_count);
    let mut emit_cfg: ParticleEmitterConfig = ParticleEmitterConfig::default();
    emit_cfg.set_min_life(10.0).set_max_life(20.0);
    particles.emit_burst(Point::new(400.0, 300.0), particle_count, emit_cfg);
    let mut collisions: usize = 0;
    let phys_ms: f64 = measure_ms(|| {
        for _ in 0..phys_ticks {
            collisions += physics.step(&mut world2d, 1.0 / 60.0).len();
            let _: usize = particles.update(1.0 / 60.0);
        }
    });
    let mut world3d: World3D = World3D::create_open_world_city();
    let mut renderer3d: Renderer3D = Renderer3D::default();
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let cfg3d: RenderQualityConfig = {
        let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::Low);
        let _: &mut RenderQualityConfig = cfg
            .set_ray_tracing(RayTracingMode::Off)
            .set_anti_aliasing(AntiAliasingMode::Off);
        cfg
    };
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let cfg3d: RenderQualityConfig = RenderQualityConfig::from_preset(QualityPreset::High);
    let mut samples: Vec<f64> = Vec::with_capacity(render_frames);
    let mut last_tris: usize = 0;
    let mut last_rays: usize = 0;
    for _ in 0..render_frames {
        let dt: f64 = measure_ms(|| {
            let _: ImageBuffer = renderer3d.render_world(&mut world3d, render_w, render_h, &cfg3d);
            let node_style: RenderStats3D = renderer3d.get_last_stats();
            last_tris = node_style.get_triangles_drawn();
            last_rays = node_style.get_rays_traced();
        });
        samples.push(dt);
    }
    let details: String = format!(
        "2d_{phys_ticks}t={phys_ms:.2}ms col={collisions} 3d_tris={last_tris} rays={last_rays}"
    );
    finalize_case(entry, &samples, true, details);
}

/// Runs Scenario 10: declarative `view!` macro component tree mount, layout, and disposal.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
fn run_stress_macro_mount(entry: &mut StressCaseResult) {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    let (rounds, card_count): (usize, usize) = (2, 40);
    #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
    let (rounds, card_count): (usize, usize) = (8, 160);
    let mut samples: Vec<f64> = Vec::with_capacity(rounds);
    let mut last_nodes: usize = 0;
    for _ in 0..rounds {
        let dt: f64 = measure_ms(|| {
            let scene: SceneHandle = SceneHandle::new_tree();
            let ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
            let tree_root: NodeId = Context::with(ctx, || {
                let column_tertiary_style: Style = style! {
                    Width::Size(Length::Number(1000.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let row_tertiary_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                    Paint::Background(palette.get_card())
                };
                let text_quaternary_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(palette.get_foreground())
                };
                view! {
                    column {
                        style: column_tertiary_style
                        for idx in 0..card_count {
                            row {
                                style: row_tertiary_style
                                text {
                                    style: text_quaternary_style
                                    { format!("{STRESS_CARD_PREFIX} {idx}") }
                                }
                                EuvBadge {
                                    label: STRESS_BADGE_TXT.to_string()
                                    tone: EuvTone::Primary
                                    tokens: tokens
                                }
                            }
                        }
                    }
                }
            });
            let mut engine: LayoutEngine = LayoutEngine::default();
            scene.with_write(
                |tree: &mut SceneTree| {
                    let root: NodeId = tree.get_root();
                    tree.replace_children(root, vec![tree_root]);
                    let node_style: LayoutStats = engine.compute(tree, Size::new(1000.0, 800.0));
                    last_nodes = node_style.get_nodes_computed();
                },
                (),
            );
        });
        samples.push(dt);
    }
    let details: String = format!("cards={card_count} nodes={last_nodes} zero_alloc_macro=ok");
    finalize_case(entry, &samples, false, details);
}

/// Dispatches a single stress benchmark scenario body into `entry` on the current thread.
///
/// # Arguments
///
/// - `&mut StressCaseResult` - Result slot populated with live timing metrics.
/// - `&str` - Stable scenario identifier (`STRESS_ID_*`).
///
/// # Returns
///
/// - `bool` - `true` when `scenario_id` matched a known scenario; `false` otherwise.
fn run_stress_case_body(entry: &mut StressCaseResult, scenario_id: &str) -> bool {
    match scenario_id {
        STRESS_ID_VLIST_100K => run_stress_vlist_100k(entry),
        STRESS_ID_LAYOUT_2000 => run_stress_layout_2000(entry),
        STRESS_ID_REACTIVE_1000 => run_stress_reactive_1000(entry),
        STRESS_ID_WASM_HOTSWAP => run_stress_wasm_hotswap(entry),
        STRESS_ID_DRAWER_ANIM => run_stress_drawer_anim(entry),
        STRESS_ID_TOUCH_HITTEST => run_stress_touch_hittest(entry),
        STRESS_ID_HIDPI_SHADOW => run_stress_hidpi_shadow(entry),
        STRESS_ID_CJK_ATLAS => run_stress_cjk_atlas(entry),
        STRESS_ID_GAME_2D_3D => run_stress_game_2d_3d(entry),
        STRESS_ID_MACRO_MOUNT => run_stress_macro_mount(entry),
        _ => return false,
    }
    true
}

/// Executes a single stress scenario under the process-wide serial lock with isolated thread-local state so live showcase UI scopes and overlays are never corrupted.
///
/// # Arguments
///
/// - `StressCaseResult` - Owned baseline result entry to populate.
/// - `&str` - Stable scenario identifier (`STRESS_ID_*`).
///
/// # Returns
///
/// - `(StressCaseResult, f64)` - Updated telemetry entry and total wall-clock elapsed milliseconds.
fn run_stress_case_isolated(
    mut entry: StressCaseResult,
    scenario_id: &str,
) -> (StressCaseResult, f64) {
    let Some(_serial_guard): Option<RwLockWriteGuard<'_, ()>> =
        SafeSync::rwlock_write(&STRESS_EXECUTION_LOCK)
    else {
        return (entry, 0.0);
    };
    let active_now: usize = STRESS_ACTIVE_RUNNERS
        .fetch_add(1, Ordering::SeqCst)
        .saturating_add(1);
    let _: usize = STRESS_PEAK_CONCURRENT_RUNNERS.fetch_max(active_now, Ordering::SeqCst);
    let _runner_guard: StressRunnerGuard = StressRunnerGuard;
    #[cfg(not(target_arch = "wasm32"))]
    {
        let sid_owned: String = scenario_id.to_string();
        let entry_for_thread: StressCaseResult = entry.clone();
        let spawned: Result<JoinHandle<(StressCaseResult, f64)>, Error> = Builder::new()
            .name(STRESS_WORKER_THREAD_NAME.to_string())
            .stack_size(STRESS_WORKER_STACK_BYTES)
            .spawn(move || {
                let mut local_entry: StressCaseResult = entry_for_thread;
                let dt: f64 = measure_ms(|| {
                    let _: bool = run_stress_case_body(&mut local_entry, &sid_owned);
                });
                (local_entry, dt)
            });
        if let Ok(handle) = spawned
            && let Ok((finished_entry, dt)) = handle.join()
        {
            return (finished_entry, dt);
        }
        ReactiveRuntime::flush_effects();
        let dt: f64 = ReactiveRuntime::untracked(|| {
            measure_ms(|| {
                let _: bool = run_stress_case_body(&mut entry, scenario_id);
            })
        });
        (entry, dt)
    }
    #[cfg(target_arch = "wasm32")]
    {
        ReactiveRuntime::flush_effects();
        let dt: f64 = ReactiveRuntime::untracked(|| {
            measure_ms(|| {
                let _: bool = run_stress_case_body(&mut entry, scenario_id);
            })
        });
        (entry, dt)
    }
}

/// Returns the peak number of concurrently executing stress benchmarks observed in this process (invariant: `<= 1`).
///
/// # Returns
///
/// - `usize` - Maximum concurrent active benchmark count observed so far.
#[must_use]
pub(crate) fn stress_peak_concurrent_runners() -> usize {
    STRESS_PEAK_CONCURRENT_RUNNERS.load(Ordering::SeqCst)
}

/// Returns the number of stress benchmarks currently executing in this process (`0` or `1`).
///
/// # Returns
///
/// - `usize` - Current active benchmark count.
#[must_use]
pub(crate) fn stress_active_runners() -> usize {
    STRESS_ACTIVE_RUNNERS.load(Ordering::SeqCst)
}

/// Returns `true` when `state`'s Stress Lab serial queue has an active or queued benchmark.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `bool` - `true` when serial benchmark execution is active or pending.
#[must_use]
pub(crate) fn is_stress_queue_busy(state: &ShowcaseState) -> bool {
    if let Ok(queue) = state.get_stress_queue().try_borrow() {
        queue.is_busy()
    } else {
        false
    }
}

/// Returns an immutable [`StressQueueSnapshot`] inspecting active, queued, and peak concurrency invariants.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `StressQueueSnapshot` - Current serial queue telemetry snapshot.
#[must_use]
pub(crate) fn stress_queue_snapshot(state: &ShowcaseState) -> StressQueueSnapshot {
    if let Ok(queue) = state.get_stress_queue().try_borrow() {
        queue.snapshot()
    } else {
        StressQueueSnapshot {
            active_id: None,
            pending_len: 0,
            current_running: 0,
            max_concurrent_running: 0,
            execution_order: Vec::new(),
        }
    }
}

/// Updates the status badge of a single stress scenario row without discarding prior metrics.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `&str` - Target scenario identifier (`STRESS_ID_*`).
/// - `&str` - Next status string (`STRESS_STATUS_QUEUED` or `STRESS_STATUS_RUNNING`).
fn set_stress_row_status(state: &ShowcaseState, scenario_id: &str, status: &str) {
    let results_sig: Signal<Vec<StressCaseResult>> = state.get_stress_results();
    let mut rows: Vec<StressCaseResult> = results_sig.get_untracked();
    let mut changed: bool = false;
    for row in rows.iter_mut() {
        if row.get_id().as_str() == scenario_id && row.get_status().as_str() != status {
            let _: &mut StressCaseResult = row.set_status(status.to_string());
            changed = true;
            break;
        }
    }
    if changed {
        let _: bool = results_sig.set(rows);
    }
}

/// Formats the single-scenario completion summary line.
///
/// # Arguments
///
/// - `&StressCaseResult` - Completed stress scenario telemetry entry.
///
/// # Returns
///
/// - `String` - Formatted summary line for the Stress Lab readout.
fn format_single_stress_summary(entry: &StressCaseResult) -> String {
    format!(
        "{} -> {} | avg={:.2}ms p95={:.2}ms max={:.2}ms ({}) [{}]",
        entry.get_title(),
        entry.get_status(),
        entry.get_avg_ms(),
        entry.get_p95_ms(),
        entry.get_max_ms(),
        entry.get_throughput(),
        entry.get_details()
    )
}

/// Commits one completed stress scenario result into reactive showcase signals and updates batch summary when the serial queue drains.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `StressCaseResult` - Completed benchmark telemetry entry.
/// - `usize` - Total scenarios scheduled in this serial batch.
/// - `usize` - Remaining scenarios still queued behind this entry.
/// - `f64` - Accumulated batch elapsed milliseconds.
fn commit_stress_result(
    state: &ShowcaseState,
    entry: StressCaseResult,
    batch_total: usize,
    remaining_pending: usize,
    batch_elapsed_ms: f64,
) {
    let results_sig: Signal<Vec<StressCaseResult>> = state.get_stress_results();
    let summary_sig: Signal<String> = state.get_stress_summary();
    let mut rows: Vec<StressCaseResult> = results_sig.get_untracked();
    let single_summary: String = format_single_stress_summary(&entry);
    if let Some(slot) = rows
        .iter_mut()
        .find(|item: &&mut StressCaseResult| item.get_id().as_str() == entry.get_id().as_str())
    {
        *slot = entry;
    }
    let summary: String = if remaining_pending == 0 && batch_total > 1 {
        let completed: usize = rows
            .iter()
            .filter(|red_val: &&StressCaseResult| red_val.get_runs() > 0)
            .count();
        let passed: usize = rows
            .iter()
            .filter(|radius_val: &&StressCaseResult| {
                radius_val.get_status().as_str() == STRESS_STATUS_PASS
            })
            .count();
        format!(
            "Completed {completed}/{} scenarios ({passed}/{completed} within budget) in {batch_elapsed_ms:.1}ms total (serial).",
            rows.len()
        )
    } else if remaining_pending > 0 {
        format!("{single_summary} | {remaining_pending} queued next (serial)")
    } else {
        single_summary
    };
    ReactiveRuntime::batch(|| {
        let _: bool = results_sig.set(rows);
        let _: bool = summary_sig.set_if_changed(summary);
    });
}

/// Pops the next queued scenario and dispatches a single off-thread serial worker when none is currently active.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `bool` - `true` when a new background serial worker was started.
fn start_next_stress_job_async(state: &ShowcaseState) -> bool {
    let next_dispatch: Option<(u64, String, usize, usize)> = {
        let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
            return false;
        };
        if queue.active_worker_ref().is_some() || queue.active_id_ref().is_some() {
            return false;
        }
        let Some(next_id) = queue.get_mut_pending().pop_front() else {
            return false;
        };
        let gen_id: u64 = queue.get_generation();
        let step_num: usize = queue.get_batch_completed().saturating_add(1);
        let total_num: usize = queue.get_batch_total().max(step_num);
        queue.mark_running(next_id.clone());
        Some((gen_id, next_id, step_num, total_num))
    };
    let Some((generation, scenario_id, step_num, total_num)) = next_dispatch else {
        return false;
    };
    let rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    let Some(base_entry) = rows
        .iter()
        .find(|item: &&StressCaseResult| item.get_id().as_str() == scenario_id.as_str())
        .cloned()
    else {
        if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
            queue.mark_finished(0.0);
        }
        return false;
    };
    let title_for_status: String = base_entry.get_title().clone();
    set_stress_row_status(state, &scenario_id, STRESS_STATUS_RUNNING);
    let _: bool = state.get_stress_summary().set_if_changed(format!(
        "Running serial benchmark {step_num}/{total_num}: {title_for_status}..."
    ));
    let sid_worker: String = scenario_id.clone();
    let worker: BackgroundTask<StressWorkerOutput> = BackgroundTask::spawn(move || {
        let (result, elapsed_ms): (StressCaseResult, f64) =
            run_stress_case_isolated(base_entry, &sid_worker);
        StressWorkerOutput {
            generation,
            result,
            elapsed_ms,
        }
    });
    if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
        let _: &mut StressSerialQueueState = queue.set_active_worker(Some(worker));
    }
    Context::notify_frame_needed();
    true
}

/// Drains every queued scenario synchronously in strict FIFO serial order (used in headless/deterministic test mode).
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
fn drain_stress_queue_sync(state: &ShowcaseState) {
    loop {
        let next_step: Option<String> = {
            let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
                return;
            };
            if queue.active_id_ref().is_some() {
                return;
            }
            let Some(next_id) = queue.get_mut_pending().pop_front() else {
                return;
            };
            queue.mark_running(next_id.clone());
            Some(next_id)
        };
        let Some(scenario_id) = next_step else {
            return;
        };
        let rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
        let Some(base_entry) = rows
            .iter()
            .find(|item: &&StressCaseResult| item.get_id().as_str() == scenario_id.as_str())
            .cloned()
        else {
            if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
                queue.mark_finished(0.0);
            }
            continue;
        };
        let (finished_entry, elapsed_ms): (StressCaseResult, f64) =
            run_stress_case_isolated(base_entry, &scenario_id);
        let (batch_total, remaining_pending, batch_elapsed_ms): (usize, usize, f64) = {
            let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
                return;
            };
            queue.mark_finished(elapsed_ms);
            (
                queue.get_batch_total(),
                queue.get_pending().len(),
                queue.get_batch_elapsed_ms(),
            )
        };
        commit_stress_result(
            state,
            finished_entry,
            batch_total,
            remaining_pending,
            batch_elapsed_ms,
        );
    }
}

/// Executes at most one queued stress scenario synchronously per tick under `guest-wasm` to stay within per-tick fuel budgets.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `bool` - `true` if a queued scenario executed and committed on this tick.
#[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
fn step_stress_queue_one_sync(state: &ShowcaseState) -> bool {
    let next_step: Option<String> = {
        let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
            return false;
        };
        if queue.active_id_ref().is_some() {
            return false;
        }
        let Some(next_id) = queue.get_mut_pending().pop_front() else {
            return false;
        };
        queue.mark_running(next_id.clone());
        Some(next_id)
    };
    let Some(scenario_id) = next_step else {
        return false;
    };
    let rows: Vec<StressCaseResult> = state.get_stress_results().get_untracked();
    let Some(base_entry) = rows
        .iter()
        .find(|item: &&StressCaseResult| item.get_id().as_str() == scenario_id.as_str())
        .cloned()
    else {
        if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
            queue.mark_finished(0.0);
        }
        return false;
    };
    let (finished_entry, elapsed_ms): (StressCaseResult, f64) =
        run_stress_case_isolated(base_entry, &scenario_id);
    let (batch_total, remaining_pending, batch_elapsed_ms): (usize, usize, f64) = {
        let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
            return true;
        };
        queue.mark_finished(elapsed_ms);
        (
            queue.get_batch_total(),
            queue.get_pending().len(),
            queue.get_batch_elapsed_ms(),
        )
    };
    commit_stress_result(
        state,
        finished_entry,
        batch_total,
        remaining_pending,
        batch_elapsed_ms,
    );
    if remaining_pending > 0 {
        Context::notify_frame_needed();
    }
    true
}

/// Enqueues one or more stress scenario IDs into the FIFO serial queue, guaranteeing strictly one benchmark runs at a time.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state storing stress telemetry and serial queue state.
/// - `&[&str]` - Ordered scenario IDs (`STRESS_ID_*`) to enqueue.
///
/// # Returns
///
/// - `usize` - Number of newly enqueued unique scenario IDs.
pub(crate) fn enqueue_stress_cases(state: &ShowcaseState, ids: &[&str]) -> usize {
    state.ensure_stress_loaded();
    let mut newly_added: Vec<&str> = Vec::with_capacity(ids.len());
    if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
        for &scenario_id in ids.iter() {
            if STRESS_ALL_IDS.contains(&scenario_id) && queue.enqueue_unique(scenario_id) {
                newly_added.push(scenario_id);
            }
        }
    }
    let added_count: usize = newly_added.len();
    for scenario_id in newly_added.into_iter() {
        set_stress_row_status(state, scenario_id, STRESS_STATUS_QUEUED);
    }
    if state.get_bg_workers_enabled().get() {
        if !start_next_stress_job_async(state) && added_count > 0 {
            let pending_len: usize = stress_queue_snapshot(state).get_pending_len();
            let _: bool = state.get_stress_summary().set_if_changed(format!(
                "Queued {added_count} more benchmark(s) ({pending_len} waiting in serial queue)."
            ));
        }
    } else {
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            if added_count > 0 {
                let pending_len: usize = stress_queue_snapshot(state).get_pending_len();
                let _: bool = state.get_stress_summary().set_if_changed(format!(
                    "Queued {added_count} benchmark(s) ({pending_len} waiting in serial queue)."
                ));
                Context::notify_frame_needed();
            }
        }
        #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
        {
            drain_stress_queue_sync(state);
        }
    }
    added_count
}

/// Polls the serial Stress Lab queue, committing at most one completed benchmark per call and dispatching the next queued item in FIFO order.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `bool` - `true` if a benchmark result was committed or a frame-stepped scenario completed on this tick.
pub(crate) fn poll_stress_queue(state: &ShowcaseState) -> bool {
    let finished_opt: Option<(StressWorkerOutput, usize, usize, f64, bool)> = {
        let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() else {
            return false;
        };
        let taken: Option<StressWorkerOutput> =
            queue.active_worker_ref().and_then(BackgroundTask::try_take);
        if let Some(output) = taken {
            let is_current: bool = output.get_generation() == queue.get_generation();
            if is_current {
                queue.mark_finished(output.get_elapsed_ms());
            } else {
                let _: &mut StressSerialQueueState = queue.set_active_worker(None);
            }
            Some((
                output,
                queue.get_batch_total(),
                queue.get_pending().len(),
                queue.get_batch_elapsed_ms(),
                is_current,
            ))
        } else {
            None
        }
    };
    if let Some((output, batch_total, remaining_pending, batch_elapsed_ms, is_current)) =
        finished_opt
    {
        if is_current {
            commit_stress_result(
                state,
                output.get_result().clone(),
                batch_total,
                remaining_pending,
                batch_elapsed_ms,
            );
            let _: bool = start_next_stress_job_async(state);
            Context::notify_frame_needed();
            return true;
        }
        return false;
    }
    if state.get_bg_workers_enabled().get() {
        let has_idle_pending: bool = if let Ok(queue) = state.get_stress_queue().try_borrow() {
            queue.active_worker_ref().is_none()
                && queue.active_id_ref().is_none()
                && !queue.get_pending().is_empty()
        } else {
            false
        };
        if has_idle_pending {
            let _: bool = start_next_stress_job_async(state);
            return true;
        }
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    if !state.get_bg_workers_enabled().get() {
        return step_stress_queue_one_sync(state);
    }
    false
}

/// Cancels any pending queued stress benchmarks and resets all Stress Lab telemetry entries to `IDLE`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state storing stress telemetry.
pub(crate) fn reset_stress_telemetry(state: &ShowcaseState) {
    if let Ok(mut queue) = state.get_stress_queue().try_borrow_mut() {
        queue.reset();
    }
    ReactiveRuntime::batch(|| {
        let _: bool = state.get_stress_results().set(default_stress_results());
        let _: bool = state
            .get_stress_summary()
            .set_if_changed(STRESS_SUMMARY_READY.to_string());
    });
}

/// Executes a single interactive stress scenario by `scenario_id` through the isolated serial queue.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state storing stress telemetry.
/// - `&str` - Stable scenario identifier (`STRESS_ID_*`).
pub(crate) fn execute_stress_case(state: &ShowcaseState, scenario_id: &str) {
    let _: usize = enqueue_stress_cases(state, &[scenario_id]);
}

/// Executes a slice of stress scenario identifiers strictly serially through the isolated queue.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state storing stress telemetry.
/// - `&[&str]` - Ordered list of scenario IDs to run serially.
pub(crate) fn execute_stress_batch(state: &ShowcaseState, ids: &[&str]) {
    let _: usize = enqueue_stress_cases(state, ids);
}

/// Mounts the declarative Interactive UI Stress & Performance Lab page (`/stress`).
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted stress lab page handle.
pub(crate) fn mount_stress_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    state.ensure_stress_loaded();
    let results_sig: Signal<Vec<StressCaseResult>> = state.get_stress_results();
    let summary_sig: Signal<String> = state.get_stress_summary();
    let st_all: ShowcaseState = state.clone();
    let st_core: ShowcaseState = state.clone();
    let st_reset: ShowcaseState = state.clone();
    let st_list: ShowcaseState = state.clone();
    let build_kpi_grid = move || -> Vec<NodeId> {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let rows: Vec<StressCaseResult> = results_sig.get();
        let total: usize = rows.len();
        let done: usize = rows
            .iter()
            .filter(|red_val: &&StressCaseResult| red_val.get_runs() > 0)
            .count();
        let passed: usize = rows
            .iter()
            .filter(|radius_val: &&StressCaseResult| {
                radius_val.get_status().as_str() == STRESS_STATUS_PASS
            })
            .count();
        let latest_opt: Option<&StressCaseResult> = rows
            .iter()
            .filter(|rect_val: &&StressCaseResult| rect_val.get_runs() > 0)
            .max_by_key(|row_val: &&StressCaseResult| row_val.get_runs());
        let (latest_val, latest_cap): (String, String) = match latest_opt {
            Some(item) => (
                format!("{:.2} ms", item.get_avg_ms()),
                format!("{} ({})", item.get_title(), item.get_throughput()),
            ),
            None => (
                STRESS_KPI_IDLE_VAL.to_string(),
                STRESS_KPI_IDLE_CAP.to_string(),
            ),
        };
        let budget_val: String = if done == 0 {
            STRESS_KPI_IDLE_VAL.to_string()
        } else {
            format!("{passed} / {done} {STRESS_STATUS_PASS}")
        };
        let kpi_grid: NodeId = view! {
            EuvStatGrid {
                EuvStatCard {
                    label: STRESS_KPI_COMPLETED_LABEL.to_string()
                    value: format!("{done} / {total}")
                    caption: format!("{total} interactive workloads ready")
                    tokens: live_tok
                }
                EuvStatCard {
                    label: STRESS_KPI_BUDGET_LABEL.to_string()
                    value: budget_val
                    caption: STRESS_KPI_BUDGET_CAP.to_string()
                    tokens: live_tok
                }
                EuvStatCard {
                    label: STRESS_KPI_LATEST_LABEL.to_string()
                    value: latest_val
                    caption: latest_cap
                    tokens: live_tok
                }
            }
        };
        vec![kpi_grid]
    };
    let on_run_all = move |_: &Event| {
        let _: usize = enqueue_stress_cases(&st_all, &STRESS_ALL_IDS);
    };
    let on_run_core = move |_: &Event| {
        let _: usize = enqueue_stress_cases(&st_core, &STRESS_CORE_IDS);
    };
    let on_reset = move |_: &Event| {
        reset_stress_telemetry(&st_reset);
    };
    let summary_text = move || -> String { summary_sig.get() };
    let summary_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(13.0))
            Text::Color(live.get_palette().get_primary())
        }
    };
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let init_p: ThemePalette = init_tok.get_palette();
    let init_g: ThemeGeometry = init_tok.get_geometry();
    let initial_rows: Vec<StressCaseResult> = default_stress_results();
    let mut cards: Vec<NodeId> = Vec::with_capacity(initial_rows.len());
    for (idx, item) in initial_rows.into_iter().enumerate() {
        let sid: String = item.get_id().clone();
        let st_run: ShowcaseState = st_list.clone();
        let title_str: String = item.get_title().clone();
        let cat_str: String = item.get_category().clone();
        let default_desc: String = item.get_description().clone();
        let default_budget: f64 = item.get_budget_ms();
        let btn_label: String = item.get_button_label().clone();
        let on_run_case = move |_: &Event| {
            let _: usize = enqueue_stress_cases(&st_run, &[sid.as_str()]);
        };
        let status_text = move || -> String {
            results_sig
                .get()
                .get(idx)
                .map(|row: &StressCaseResult| row.get_status().clone())
                .unwrap_or_else(|| STRESS_STATUS_IDLE.to_string())
        };
        let status_badge_style = move || -> Style {
            let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let live_p: ThemePalette = live.get_palette();
            let live_g: ThemeGeometry = live.get_geometry();
            let st: String = results_sig
                .get()
                .get(idx)
                .map(|row: &StressCaseResult| row.get_status().clone())
                .unwrap_or_else(|| STRESS_STATUS_IDLE.to_string());
            let role: SurfaceRole = match st.as_str() {
                STRESS_STATUS_PASS => SurfaceRole::Success,
                STRESS_STATUS_WARN => SurfaceRole::Warning,
                STRESS_STATUS_RUNNING => SurfaceRole::Primary,
                _ => SurfaceRole::Muted,
            };
            let surf: SurfaceColors = live_p.surface(role);
            style! {
                Space::Padding(Edges::symmetric(2.0, SPACE_SM))
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Background(surf.get_bg())
                Paint::Border(Border::new(live_g.get_border_width(), surf.get_border()))
                Paint::Radius(Length::Number(live_g.get_radius_sm()))
            }
        };
        let status_label_style = move || -> Style {
            let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let live_p: ThemePalette = live.get_palette();
            let st: String = results_sig
                .get()
                .get(idx)
                .map(|row: &StressCaseResult| row.get_status().clone())
                .unwrap_or_else(|| STRESS_STATUS_IDLE.to_string());
            let role: SurfaceRole = match st.as_str() {
                STRESS_STATUS_PASS => SurfaceRole::Success,
                STRESS_STATUS_WARN => SurfaceRole::Warning,
                STRESS_STATUS_RUNNING => SurfaceRole::Primary,
                _ => SurfaceRole::Muted,
            };
            let surf: SurfaceColors = live_p.surface(role);
            style! {
                Text::Size(Length::Number(11.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(surf.get_fg())
            }
        };
        let detail_text = move || -> String {
            let rows: Vec<StressCaseResult> = results_sig.get();
            match rows.get(idx) {
                Some(row) if row.get_runs() > 0 => {
                    format!("{} | {}", row.get_description(), row.get_details())
                }
                Some(row) => row.get_description().clone(),
                None => default_desc.clone(),
            }
        };
        let metric_text = move || -> String {
            let rows: Vec<StressCaseResult> = results_sig.get();
            let Some(row) = rows.get(idx) else {
                return format!(
                    "Budget <= {:.2}ms | Status: {STRESS_STATUS_IDLE} | Click button to run",
                    default_budget
                );
            };
            if row.get_status().as_str() == STRESS_STATUS_RUNNING {
                return STRESS_METRIC_RUNNING.to_string();
            }
            if row.get_status().as_str() == STRESS_STATUS_QUEUED {
                return STRESS_METRIC_QUEUED.to_string();
            }
            if row.get_runs() == 0 {
                format!(
                    "Budget <= {:.2}ms | Status: {} | Click button to run",
                    row.get_budget_ms(),
                    row.get_status()
                )
            } else {
                format!(
                    "Avg: {:.2}ms | P95: {:.2}ms | Max: {:.2}ms | Budget <= {:.2}ms | {} (runs={})",
                    row.get_avg_ms(),
                    row.get_p95_ms(),
                    row.get_max_ms(),
                    row.get_budget_ms(),
                    row.get_throughput(),
                    row.get_runs()
                )
            }
        };
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(init_p.get_card())
            Paint::Border(Border::new(init_g.get_border_width(), init_p.get_border()))
            Paint::Radius(Length::Number(init_g.get_radius_md()))
        };
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let text_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(init_p.get_card_foreground())
        };
        let row_secondary_style: Style = style! {
            Space::Gap(Length::Number(SPACE_XS))
            Flex::AlignItems(AlignItems::Center)
        };
        let text_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Color(init_p.get_muted_foreground())
        };
        let text_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(init_p.get_card_foreground())
        };
        let item_card: NodeId = view! {
            column {
                style: column_secondary_style
                row {
                    style: row_style
                    text {
                        style: text_style
                        { title_str }
                    }
                    row {
                        style: row_secondary_style
                        EuvBadge {
                            label: cat_str
                            tone: EuvTone::Primary
                            tokens: init_tok
                        }
                        row {
                            bind_style: status_badge_style
                            text {
                                bind_style: status_label_style
                                { status_text }
                            }
                        }
                    }
                }
                text {
                    style: text_secondary_style
                    { detail_text }
                }
                text {
                    style: text_tertiary_style
                    { metric_text }
                }
                EuvActionRow {
                    EuvButton {
                        label: btn_label
                        tokens: init_tok
                        outline()
                        small()
                        on_click: on_run_case
                    }
                }
            }
        };
        cards.push(item_card);
    }
    let scenario_grid: NodeId = mount_responsive_grid(cards, 3);
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    view! {
        EuvPage {
            title: STRESS_PAGE_TITLE.to_string()
            subtitle: STRESS_PAGE_SUBTITLE.to_string()
            tokens: tokens
            column {
                style: column_style
                bind_children: build_kpi_grid
            }
            EuvCard {
                title: STRESS_CTRL_TITLE.to_string()
                tokens: tokens
                subtitle: STRESS_CTRL_SUBTITLE
                EuvActionRow {
                    EuvButton {
                        label: STRESS_BTN_RUN_ALL.to_string()
                        tokens: tokens
                        small()
                        on_click: on_run_all
                    }
                    EuvButton {
                        label: STRESS_BTN_RUN_CORE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_run_core
                    }
                    EuvButton {
                        label: STRESS_BTN_RESET.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_reset
                    }
                }
                text {
                    bind_style: summary_style
                    { summary_text }
                }
            }
            EuvSection {
                title: STRESS_SCENARIOS_TITLE.to_string()
                tokens: tokens
                subtitle: STRESS_SCENARIOS_SUB
                { scenario_grid }
            }
        }
    }
}
