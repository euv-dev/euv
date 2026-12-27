use super::*;

/// Parses a single target or group name from `euv.toml` into a `TargetArg`.
///
/// # Arguments
///
/// - `&str` - Raw target name string (for example `"web"`, `"ios-sim"`, or `"desktop"`).
///
/// # Returns
///
/// - `Option<TargetArg>` - Parsed target enum variant when valid.
#[must_use]
pub(crate) fn parse_target_name_from_config(raw: &str) -> Option<TargetArg> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    TargetArg::from_str(trimmed, true).ok()
}

/// Resolves the ordered, deduplicated concrete targets for a pipeline invocation using CLI flags and `euv.toml` defaults.
///
/// # Arguments
///
/// - `&BuildPipelineConfig` - Pipeline configuration from CLI arguments.
/// - `Option<&EuvProjectConfig>` - Optional loaded `euv.toml` project manifest.
///
/// # Returns
///
/// - `Vec<TargetArg>` - Deduplicated concrete targets in deterministic execution order.
#[must_use]
pub(crate) fn resolve_pipeline_targets(
    config: &BuildPipelineConfig,
    euv_cfg: Option<&EuvProjectConfig>,
) -> Vec<TargetArg> {
    if config.get_all() {
        return resolve_targets_dedup(&[TargetArg::All]);
    }
    if !config.get_targets().is_empty() {
        return resolve_targets_dedup(config.get_targets());
    }
    if let Some(project_cfg) = euv_cfg {
        let configured: Vec<TargetArg> = project_cfg
            .get_app()
            .get_default_targets()
            .iter()
            .filter_map(|raw: &String| parse_target_name_from_config(raw))
            .collect();
        if !configured.is_empty() {
            return resolve_targets_dedup(&configured);
        }
    }
    resolve_targets_dedup(&[TargetArg::Native])
}

/// Computes the bounded concurrency worker count for executing `target_count` targets.
///
/// # Arguments
///
/// - `&BuildPipelineConfig` - Pipeline configuration specifying `--parallel` and optional `-j/--jobs`.
/// - `Option<&EuvProjectConfig>` - Optional loaded `euv.toml` project manifest.
/// - `usize` - Number of runnable concrete targets.
///
/// # Returns
///
/// - `usize` - Bounded worker thread count in `1..=target_count.max(1)`.
#[must_use]
pub(crate) fn resolve_effective_pipeline_jobs(
    config: &BuildPipelineConfig,
    euv_cfg: Option<&EuvProjectConfig>,
    target_count: usize,
) -> usize {
    let jobs_gt_one: bool = config.get_jobs().is_some_and(|val: usize| val > 1);
    let cfg_parallel: bool =
        euv_cfg.is_some_and(|cfg: &EuvProjectConfig| cfg.get_build().get_parallel());
    let cli_parallel: bool = config.get_parallel() || jobs_gt_one;
    let parallel_enabled: bool = cli_parallel || cfg_parallel;
    if !parallel_enabled || target_count <= 1 {
        return 1;
    }
    let requested: usize = config.get_jobs().unwrap_or_else(|| {
        thread::available_parallelism()
            .map(NonZeroUsize::get)
            .unwrap_or(4)
    });
    requested.max(1).min(target_count)
}

/// Executes the multi-platform build pipeline against the live host toolchain capability probe.
///
/// # Arguments
///
/// - `&BuildPipelineConfig` - Pipeline configuration controlling targets, concurrency, packaging, and verification.
///
/// # Returns
///
/// - `io::Result<BuildPipelineReport>` - Structured per-target and aggregate build summary.
pub(crate) fn execute_build_pipeline(
    config: &BuildPipelineConfig,
) -> io::Result<BuildPipelineReport> {
    let probe: HostCapabilityProbe = HostCapabilityProbe::detect();
    execute_build_pipeline_with_probe(config, &probe)
}

/// Executes the multi-platform build pipeline using an explicit `HostCapabilityProbe` snapshot.
///
/// # Arguments
///
/// - `&BuildPipelineConfig` - Pipeline configuration controlling targets, concurrency, packaging, and verification.
/// - `&HostCapabilityProbe` - Host capability snapshot used to evaluate `--skip-unavailable`.
///
/// # Returns
///
/// - `io::Result<BuildPipelineReport>` - Structured per-target and aggregate build summary.
pub(crate) fn execute_build_pipeline_with_probe(
    config: &BuildPipelineConfig,
    probe: &HostCapabilityProbe,
) -> io::Result<BuildPipelineReport> {
    let pipeline_started: Instant = Instant::now();
    let workspace_root: PathBuf = resolve_pipeline_root(config.get_workspace_root())?;
    let loaded_cfg: Option<LoadedEuvConfig> = load_euv_config(&workspace_root)?;
    let euv_cfg: Option<&EuvProjectConfig> = loaded_cfg.as_ref().map(LoadedEuvConfig::get_config);
    let workspace_meta: Option<WorkspaceMetadata> =
        resolve_workspace_metadata(&workspace_root).ok();
    let effective_package: String = workspace_meta
        .as_ref()
        .and_then(|meta: &WorkspaceMetadata| {
            resolve_effective_package(meta, euv_cfg, config.try_get_package().as_deref())
        })
        .or_else(|| config.try_get_package().clone())
        .unwrap_or_else(|| PIPELINE_DEFAULT_PACKAGE.to_string());
    let requested_version: Option<&str> = config.try_get_version().as_deref();
    let effective_version: String = if config.get_release() {
        resolve_release_version(
            &workspace_root,
            &effective_package,
            requested_version,
            euv_cfg,
        )?
    } else {
        resolve_effective_version(&workspace_root, requested_version, euv_cfg)
    };
    let resolved_targets: Vec<TargetArg> = resolve_pipeline_targets(config, euv_cfg);
    let ctx: ResolvedPipelineContext = build_resolved_context(
        workspace_root,
        effective_version.clone(),
        effective_package.clone(),
        config,
        euv_cfg,
        resolved_targets.len() > 1,
    );
    let mut outcomes: Vec<Option<TargetBuildOutcome>> = vec![None; resolved_targets.len()];
    let mut runnable: Vec<(usize, TargetArg)> = Vec::new();
    for (idx, target) in resolved_targets.iter().copied().enumerate() {
        if config.get_skip_unavailable()
            && let Some(skipped) = evaluate_target_unavailable(target, ctx.raw_wasm, probe)
        {
            outcomes[idx] = Some(skipped);
            continue;
        }
        runnable.push((idx, target));
    }
    let effective_jobs: usize = resolve_effective_pipeline_jobs(config, euv_cfg, runnable.len());
    if effective_jobs <= 1 || runnable.len() <= 1 {
        for (idx, target) in runnable.into_iter() {
            outcomes[idx] = Some(execute_single_pipeline_target(target, config, &ctx));
        }
    } else {
        execute_targets_in_parallel(&runnable, effective_jobs, config, &ctx, &mut outcomes)?;
    }
    let final_outcomes: Vec<TargetBuildOutcome> = outcomes.into_iter().flatten().collect();
    let mut passed_count: usize = 0;
    let mut skipped_count: usize = 0;
    let mut failed_count: usize = 0;
    for outcome in final_outcomes.iter() {
        match outcome.get_status() {
            TargetBuildStatus::Passed => passed_count += 1,
            TargetBuildStatus::SkippedUnavailable => skipped_count += 1,
            TargetBuildStatus::Failed => failed_count += 1,
        }
    }
    let total_elapsed_ms: u64 =
        u64::try_from(pipeline_started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let mut report: BuildPipelineReport = BuildPipelineReport::default();
    let _: &mut BuildPipelineReport = report
        .set_version(effective_version)
        .set_package(effective_package)
        .set_parallel(effective_jobs > 1)
        .set_jobs(effective_jobs)
        .set_passed_count(passed_count)
        .set_skipped_count(skipped_count)
        .set_failed_count(failed_count)
        .set_total_elapsed_ms(total_elapsed_ms)
        .set_outcomes(final_outcomes);
    Ok(report)
}

/// Formats a `BuildPipelineReport` into an aligned `TerminalTable` summary with skip install hints.
///
/// # Arguments
///
/// - `&BuildPipelineReport` - Completed pipeline build report.
///
/// # Returns
///
/// - `String` - Human-readable terminal summary table and totals footer.
#[must_use]
pub(crate) fn format_build_pipeline_report(report: &BuildPipelineReport) -> String {
    let mut table: TerminalTable = TerminalTable::with_headers(vec![
        PIPELINE_HEADER_TARGET.to_string(),
        PIPELINE_HEADER_STATUS.to_string(),
        PIPELINE_HEADER_TIME.to_string(),
        PIPELINE_HEADER_DETAIL.to_string(),
    ]);
    let mut skip_hints: Vec<String> = Vec::new();
    for outcome in report.get_outcomes().iter() {
        let cell_detail: String = if let Some(archive) = outcome.try_get_archive_path() {
            archive.clone()
        } else if let Some(artifact) = outcome.try_get_artifact_path() {
            artifact.clone()
        } else {
            outcome.get_detail().clone()
        };
        table.push_row(vec![
            outcome.get_target().clone(),
            outcome.get_status().label().to_string(),
            format_duration_ms(u128::from(outcome.get_elapsed_ms())),
            cell_detail,
        ]);
        if outcome.get_status() == TargetBuildStatus::SkippedUnavailable
            && let Some(hint) = outcome.try_get_install_hint()
            && !hint.trim().is_empty()
        {
            skip_hints.push(format!("  - {}: {hint}", outcome.get_target()));
        }
    }
    let mut out: String = table.render();
    let mode_note: String = if report.get_parallel() {
        format!("parallel jobs={}", report.get_jobs())
    } else {
        "sequential".to_string()
    };
    out.push_str(&format!(
        "Build v{} ({}, {}): {} passed, {} skipped, {} failed ({})\n",
        report.get_version(),
        report.get_package(),
        mode_note,
        report.get_passed_count(),
        report.get_skipped_count(),
        report.get_failed_count(),
        format_duration_ms(u128::from(report.get_total_elapsed_ms()))
    ));
    if !skip_hints.is_empty() {
        out.push_str("Install hints for skipped targets:\n");
        for hint_line in skip_hints.iter() {
            out.push_str(hint_line);
            out.push('\n');
        }
    }
    out
}

/// Builds a `DevRebuildHook` invoking pure-Rust `builder::{web,ecosystem}` engines for `euv dev`.
///
/// # Returns
///
/// - `DevRebuildHook` - Thread-safe rebuild callback wired into `start_dev_server_with_hook`.
#[must_use]
pub(crate) fn create_builder_dev_rebuild_hook() -> DevRebuildHook {
    Arc::new(
        |config: &DevServerConfig, _changed: &[String]| -> io::Result<String> {
            run_dev_builder_hook(config)
        },
    )
}

/// Dispatches a live `euv dev` rebuild for `web`, `harmony`, `wearable`, `miniapp`, or `quickapp` via pure-Rust builders.
///
/// # Arguments
///
/// - `&DevServerConfig` - Active dev server configuration.
///
/// # Returns
///
/// - `io::Result<String>` - Human-readable rebuild summary or error.
fn run_dev_builder_hook(config: &DevServerConfig) -> io::Result<String> {
    let workspace_root: PathBuf = resolve_pipeline_root(config.get_src_dir())?;
    let loaded_cfg: Option<LoadedEuvConfig> = load_euv_config(&workspace_root).ok().flatten();
    let euv_cfg: Option<&EuvProjectConfig> = loaded_cfg.as_ref().map(LoadedEuvConfig::get_config);
    let version: String = resolve_effective_version(&workspace_root, None, euv_cfg);
    match config.get_target() {
        DevTargetArg::Web => {
            let ws_meta: Option<WorkspaceMetadata> =
                resolve_workspace_metadata(&workspace_root).ok();
            let package: String = ws_meta
                .as_ref()
                .and_then(|meta: &WorkspaceMetadata| {
                    resolve_effective_package(meta, euv_cfg, config.try_get_package().as_deref())
                })
                .or_else(|| config.try_get_package().clone())
                .unwrap_or_else(|| PIPELINE_DEFAULT_PACKAGE.to_string());
            let mut web_cfg: WebBuildConfig = WebBuildConfig::default();
            let _: &mut WebBuildConfig = web_cfg
                .set_repo_root(workspace_root)
                .set_package(package)
                .set_out_dir(config.get_out_dir().clone())
                .set_base_url(PIPELINE_DEFAULT_BASE_URL.to_string())
                .set_title(
                    config
                        .try_get_title()
                        .clone()
                        .unwrap_or_else(|| PIPELINE_DEFAULT_WEB_TITLE.to_string()),
                )
                .set_version(Some(version))
                .set_release(config.get_release())
                .set_skip_wasm_opt(!config.get_release())
                .set_raw_wasm(false)
                .set_verify(false);
            let report: WebBuildReport = build_web_bundle(&web_cfg)?;
            let index_path: PathBuf = report.get_out_dir().join(INDEX_HTML_NAME);
            if index_path.is_file() {
                let raw_html: String = fs::read_to_string(&index_path)?;
                let injected: String = inject_dev_hmr_into_html(&raw_html, HMR_ENDPOINT);
                fs::write(&index_path, injected)?;
            }
            Ok(format!(
                "{PIPELINE_DEV_REBUILT_WEB} ({} {})",
                report.get_wasm_file(),
                format_bytes_human(report.get_wasm_bytes())
            ))
        }
        DevTargetArg::Harmony => {
            let icon_writer: &MobileIconWriter<'_> =
                &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, None) };
            let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
            let _: &mut HarmonyBuildConfig = harmony_cfg
                .set_workspace_root(workspace_root)
                .set_app_version(Some(version))
                .set_out_dir(Some(config.get_out_dir().clone()));
            let report: HarmonyBuildReport = build_harmony_app(&harmony_cfg, Some(icon_writer))?;
            Ok(format!(
                "{PIPELINE_DEV_REBUILT_HARMONY} ({})",
                report.get_out_dir().display()
            ))
        }
        DevTargetArg::Wearable => {
            let icon_writer: &MobileIconWriter<'_> =
                &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, None) };
            let mut wearable_cfg: WearableBuildConfig = WearableBuildConfig::default();
            let _: &mut WearableBuildConfig = wearable_cfg
                .set_workspace_root(workspace_root)
                .set_app_version(Some(version))
                .set_out_base(Some(config.get_out_dir().clone()))
                .set_release(config.get_release())
                .set_skip_wasm_opt(!config.get_release());
            let report: WearableBuildReport =
                build_wearable_targets(&wearable_cfg, Some(icon_writer))?;
            Ok(format!(
                "{PIPELINE_DEV_REBUILT_WEARABLE} ({} target(s))",
                report.get_generated_paths().len()
            ))
        }
        DevTargetArg::Miniapp => {
            let icon_writer: &MobileIconWriter<'_> =
                &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, None) };
            let mut miniapp_cfg: MiniAppBuildConfig = MiniAppBuildConfig::default();
            let _: &mut MiniAppBuildConfig = miniapp_cfg
                .set_workspace_root(workspace_root)
                .set_app_version(Some(version))
                .set_out_base(Some(config.get_out_dir().clone()))
                .set_release(config.get_release())
                .set_skip_wasm_opt(!config.get_release());
            let report: MiniAppBuildReport =
                build_miniapp_targets(&miniapp_cfg, Some(icon_writer))?;
            Ok(format!(
                "{PIPELINE_DEV_REBUILT_MINIAPP} ({} vendor(s))",
                report.get_generated_dirs().len()
            ))
        }
        DevTargetArg::Quickapp => {
            let icon_writer: &MobileIconWriter<'_> =
                &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, None) };
            let mut quickapp_cfg: QuickAppBuildConfig = QuickAppBuildConfig::default();
            let _: &mut QuickAppBuildConfig = quickapp_cfg
                .set_workspace_root(workspace_root)
                .set_app_version(Some(version))
                .set_out_base(Some(config.get_out_dir().clone()))
                .set_release(config.get_release())
                .set_skip_wasm_opt(!config.get_release());
            let report: QuickAppBuildReport =
                build_quickapp_targets(&quickapp_cfg, Some(icon_writer))?;
            Ok(format!(
                "{PIPELINE_DEV_REBUILT_QUICKAPP} ({} vendor(s))",
                report.get_generated_dirs().len()
            ))
        }
        _ => Ok(PIPELINE_DEV_REBUILT_NOOP.to_string()),
    }
}

/// Resolves `workspace_root` to an absolute filesystem path.
///
/// # Arguments
///
/// - `&Path` - Configured root path (relative or absolute).
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Resolved absolute workspace root path.
fn resolve_pipeline_root(raw_root: &Path) -> io::Result<PathBuf> {
    if raw_root.is_absolute() {
        Ok(raw_root.to_path_buf())
    } else {
        Ok(env::current_dir()?.join(raw_root))
    }
}

/// Resolves a potentially relative path against `root`, keeping absolute paths unchanged.
///
/// # Arguments
///
/// - `&Path` - Base root directory.
/// - `&Path` - Target path to normalize.
///
/// # Returns
///
/// - `PathBuf` - Absolute or root-anchored path.
fn resolve_against_root(root: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// Constructs a `ResolvedPipelineContext` merging CLI flags over `euv.toml` defaults.
///
/// # Arguments
///
/// - `PathBuf` - Resolved workspace root directory.
/// - `String` - Effective semantic version string.
/// - `String` - Effective primary Cargo package name.
/// - `&BuildPipelineConfig` - Explicit CLI configuration.
/// - `Option<&EuvProjectConfig>` - Optional `euv.toml` manifest.
/// - `bool` - Whether multiple targets are being built.
///
/// # Returns
///
/// - `ResolvedPipelineContext` - Effective merged pipeline context.
fn build_resolved_context(
    workspace_root: PathBuf,
    version: String,
    package: String,
    config: &BuildPipelineConfig,
    euv_cfg: Option<&EuvProjectConfig>,
    multi_target: bool,
) -> ResolvedPipelineContext {
    let app_label: Option<String> =
        euv_cfg.and_then(|cfg: &EuvProjectConfig| cfg.get_app().try_get_name().clone());
    let bundle_id: Option<String> =
        euv_cfg.and_then(|cfg: &EuvProjectConfig| cfg.get_app().try_get_bundle_id().clone());
    let base_url: String = config
        .try_get_base()
        .clone()
        .or_else(|| {
            euv_cfg.and_then(|cfg: &EuvProjectConfig| cfg.get_build().try_get_base().clone())
        })
        .unwrap_or_else(|| PIPELINE_DEFAULT_BASE_URL.to_string());
    let icon_path: Option<PathBuf> = config.try_get_icon().clone().or_else(|| {
        euv_cfg.and_then(|cfg: &EuvProjectConfig| cfg.get_app().try_get_icon().clone())
    });
    let android_api_level: Option<String> = euv_cfg
        .and_then(|cfg: &EuvProjectConfig| cfg.get_build().get_android_api_level())
        .map(|level: u32| level.to_string());
    let android_build_tools: Option<String> = euv_cfg
        .and_then(|cfg: &EuvProjectConfig| cfg.get_build().try_get_android_build_tools().clone());
    let cfg_raw_wasm: bool =
        euv_cfg.is_some_and(|cfg: &EuvProjectConfig| cfg.get_build().get_raw_wasm());
    let cfg_skip_opt: bool =
        euv_cfg.is_some_and(|cfg: &EuvProjectConfig| cfg.get_build().get_skip_wasm_opt());
    let cfg_include_cli: bool =
        euv_cfg.is_some_and(|cfg: &EuvProjectConfig| cfg.get_build().get_include_cli());
    let raw_wasm: bool = config.get_raw_wasm() || cfg_raw_wasm;
    let skip_wasm_opt: bool = config.get_skip_wasm_opt() || cfg_skip_opt;
    let include_cli: bool = config.get_include_cli() || cfg_include_cli;
    let out_dir: Option<PathBuf> = config.try_get_out_dir().clone().or_else(|| {
        euv_cfg.and_then(|cfg: &EuvProjectConfig| cfg.get_build().try_get_out_dir().clone())
    });
    ResolvedPipelineContext {
        workspace_root,
        version,
        package,
        app_label,
        bundle_id,
        base_url,
        icon_path,
        android_api_level,
        android_build_tools,
        raw_wasm,
        skip_wasm_opt,
        include_cli,
        out_dir,
        multi_target,
    }
}

/// Evaluates whether `target` should be skipped cleanly under `--skip-unavailable`.
///
/// # Arguments
///
/// - `TargetArg` - Concrete target under evaluation.
/// - `bool` - Whether `--raw-wasm` is enabled (relaxes `wasm-bindgen` requirement on `web`).
/// - `&HostCapabilityProbe` - Host capability snapshot.
///
/// # Returns
///
/// - `Option<TargetBuildOutcome>` - `Some(SkippedUnavailable)` when unavailable, or `None` when runnable.
fn evaluate_target_unavailable(
    target: TargetArg,
    raw_wasm: bool,
    probe: &HostCapabilityProbe,
) -> Option<TargetBuildOutcome> {
    if target == TargetArg::Web && raw_wasm {
        if probe.has_triple(TRIPLE_WEB) {
            return None;
        }
        let mut outcome: TargetBuildOutcome = TargetBuildOutcome::new(
            NAME_WEB.to_string(),
            TargetBuildStatus::SkippedUnavailable,
            0,
            format!("{PIPELINE_DETAIL_MISSING_PREFIX}{TRIPLE_WEB}"),
        );
        let _: &mut TargetBuildOutcome =
            outcome.set_install_hint(Some(PIPELINE_HINT_WASM32_TARGET.to_string()));
        return Some(outcome);
    }
    let cap: TargetCapability = probe.probe_target(target);
    if cap.get_ready() {
        return None;
    }
    let detail: String = if cap.get_missing_tools().is_empty() {
        PIPELINE_DETAIL_SKIPPED_DEFAULT.to_string()
    } else {
        format!(
            "{PIPELINE_DETAIL_MISSING_PREFIX}{}",
            cap.get_missing_tools().join(", ")
        )
    };
    let hint: Option<String> = if cap.get_install_hints().is_empty() {
        None
    } else {
        Some(cap.get_install_hints().join(" && "))
    };
    let mut outcome: TargetBuildOutcome = TargetBuildOutcome::new(
        cap.get_target().clone(),
        TargetBuildStatus::SkippedUnavailable,
        0,
        detail,
    );
    let _: &mut TargetBuildOutcome = outcome.set_install_hint(hint);
    Some(outcome)
}

/// Executes runnable targets concurrently across `jobs` scoped worker threads, preserving deterministic output order.
///
/// # Arguments
///
/// - `&[(usize, TargetArg)]` - Indexed runnable targets.
/// - `usize` - Bounded worker thread count.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
/// - `&mut [Option<TargetBuildOutcome>]` - Pre-allocated outcome slots indexed by original target position.
///
/// # Returns
///
/// - `io::Result<()>` - Completion status or worker panic error.
fn execute_targets_in_parallel(
    runnable: &[(usize, TargetArg)],
    jobs: usize,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
    outcomes: &mut [Option<TargetBuildOutcome>],
) -> io::Result<()> {
    let cursor: RwLock<usize> = RwLock::new(0);
    let results: RwLock<Vec<(usize, TargetBuildOutcome)>> =
        RwLock::new(Vec::with_capacity(runnable.len()));
    let worker_count: usize = jobs.min(runnable.len()).max(1);
    let mut panicked: bool = false;
    thread::scope(|scope: &Scope<'_, '_>| {
        let mut handles: Vec<ScopedJoinHandle<'_, ()>> = Vec::with_capacity(worker_count);
        for _worker_idx in 0..worker_count {
            let cursor_ref: &RwLock<usize> = &cursor;
            let results_ref: &RwLock<Vec<(usize, TargetBuildOutcome)>> = &results;
            let handle: ScopedJoinHandle<'_, ()> = scope.spawn(move || {
                loop {
                    let next_pos: usize = {
                        let Some(mut guard): Option<RwLockWriteGuard<'_, usize>> =
                            SafeSync::rwlock_write(cursor_ref)
                        else {
                            break;
                        };
                        let current: usize = *guard;
                        if current >= runnable.len() {
                            break;
                        }
                        *guard = current + 1;
                        current
                    };
                    let (slot_idx, target): (usize, TargetArg) = runnable[next_pos];
                    let outcome: TargetBuildOutcome =
                        execute_single_pipeline_target(target, config, ctx);
                    let Some(mut out_guard): Option<
                        RwLockWriteGuard<'_, Vec<(usize, TargetBuildOutcome)>>,
                    > = SafeSync::rwlock_write(results_ref) else {
                        break;
                    };
                    out_guard.push((slot_idx, outcome));
                }
            });
            handles.push(handle);
        }
        for handle in handles.into_iter() {
            if handle.join().is_err() {
                panicked = true;
            }
        }
    });
    if panicked {
        return Err(Error::other(PIPELINE_ERR_WORKER_PANIC));
    }
    let Some(results_guard): Option<RwLockReadGuard<'_, Vec<(usize, TargetBuildOutcome)>>> =
        SafeSync::rwlock_read(&results)
    else {
        return Err(Error::from(ErrorKind::WouldBlock));
    };
    let collected: Vec<(usize, TargetBuildOutcome)> = results_guard.clone();
    for (slot_idx, outcome) in collected.into_iter() {
        outcomes[slot_idx] = Some(outcome);
    }
    Ok(())
}

/// Dispatches one concrete `target` to its native pure-Rust builder and captures timing and outcome metadata.
///
/// # Arguments
///
/// - `TargetArg` - Concrete platform target.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `TargetBuildOutcome` - Passed or Failed outcome with artifact, archive, and manifest paths.
fn execute_single_pipeline_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> TargetBuildOutcome {
    let spec: TargetSpec = spec_for_platform(target);
    let label: String = spec.get_name().clone();
    let started: Instant = Instant::now();
    let result: io::Result<TargetBuildOutcome> = match target {
        TargetArg::Web => dispatch_web_target(config, ctx),
        TargetArg::Macos
        | TargetArg::Windows
        | TargetArg::Linux
        | TargetArg::Tui
        | TargetArg::Cli
        | TargetArg::Native => dispatch_desktop_target(target, config, ctx),
        TargetArg::Android => dispatch_android_target(AndroidTargetKind::Phone, config, ctx),
        TargetArg::Wearos => dispatch_android_target(AndroidTargetKind::WearOs, config, ctx),
        TargetArg::Ios => dispatch_apple_target(AppleTargetKind::IosDevice, config, ctx),
        TargetArg::IosSim => dispatch_apple_target(AppleTargetKind::IosSim, config, ctx),
        TargetArg::Ipad => dispatch_apple_target(AppleTargetKind::IpadDevice, config, ctx),
        TargetArg::IpadSim => dispatch_apple_target(AppleTargetKind::IpadSim, config, ctx),
        TargetArg::Watchos => dispatch_apple_target(AppleTargetKind::WatchOsSim, config, ctx),
        TargetArg::Harmony | TargetArg::HarmonyPc => dispatch_harmony_target(target, config, ctx),
        TargetArg::HarmonyWearable
        | TargetArg::Vela
        | TargetArg::VivoWatch
        | TargetArg::OppoWatch
        | TargetArg::Garmin
        | TargetArg::Zeppos
        | TargetArg::Wearable => dispatch_wearable_target(target, config, ctx),
        TargetArg::Wechat
        | TargetArg::Alipay
        | TargetArg::Douyin
        | TargetArg::Baidu
        | TargetArg::Qq
        | TargetArg::Kuaishou
        | TargetArg::Jd
        | TargetArg::Xhs
        | TargetArg::Dingtalk
        | TargetArg::Feishu
        | TargetArg::Taobao
        | TargetArg::Meituan
        | TargetArg::HarmonyAtomic => dispatch_miniapp_target(target, config, ctx),
        TargetArg::Quickapp | TargetArg::QuickappAlliance | TargetArg::QuickappHuawei => {
            dispatch_quickapp_target(target, config, ctx)
        }
        _ => dispatch_desktop_target(TargetArg::Native, config, ctx),
    };
    let elapsed_ms: u64 = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    match result {
        Ok(mut outcome) => {
            let _: &mut TargetBuildOutcome = outcome.set_elapsed_ms(elapsed_ms);
            outcome
        }
        Err(err) => TargetBuildOutcome::new(
            label,
            TargetBuildStatus::Failed,
            elapsed_ms,
            err.to_string(),
        ),
    }
}

/// Computes a per-target output directory avoiding collisions when building multiple targets under one `--out-dir`.
///
/// # Arguments
///
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
/// - `&str` - Canonical target subdirectory name.
/// - `&str` - Default target output directory when `--out-dir` is omitted.
///
/// # Returns
///
/// - `PathBuf` - Effective destination directory for the target.
fn resolve_target_out_dir(
    ctx: &ResolvedPipelineContext,
    target_sub: &str,
    default_dir: &str,
) -> PathBuf {
    match ctx.out_dir.as_ref() {
        Some(base_dir) if ctx.multi_target => base_dir.join(target_sub),
        Some(base_dir) => base_dir.clone(),
        None => PathBuf::from(default_dir),
    }
}

/// Optionally writes and verifies `euv-release.json` inside `dir` when `--manifest` is active.
///
/// # Arguments
///
/// - `&Path` - Staged output directory.
/// - `&str` - Resolved semantic version.
/// - `bool` - Whether `--manifest` is requested.
/// - `bool` - Whether `--verify` is requested.
///
/// # Returns
///
/// - `io::Result<Option<String>>` - Generated `euv-release.json` path string, if written.
fn maybe_write_dir_manifest(
    dir: &Path,
    version: &str,
    manifest: bool,
    verify: bool,
) -> io::Result<Option<String>> {
    if !manifest || !dir.is_dir() {
        return Ok(None);
    }
    let _: ReleaseAssetManifest = write_release_manifest(dir, version)?;
    if verify {
        let _: ReleaseAssetManifest = verify_release_manifest(dir, Some(version), &[])?;
    }
    Ok(Some(dir.join(RELEASE_MANIFEST_NAME).display().to_string()))
}

/// Dispatches `TargetArg::Web` to `builder::web` (`build_web_bundle` or `build_web_theme_variants`).
///
/// # Arguments
///
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built Web outcome.
fn dispatch_web_target(
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let out_dir: PathBuf = resolve_target_out_dir(ctx, NAME_WEB, OUT_DIR_WEB);
    let archive_path: Option<PathBuf> = if ctx.multi_target {
        None
    } else {
        config
            .try_get_archive()
            .as_ref()
            .map(|dest: &PathBuf| resolve_against_root(&ctx.workspace_root, dest))
    };
    let mut web_cfg: WebBuildConfig = WebBuildConfig::default();
    let _: &mut WebBuildConfig = web_cfg
        .set_repo_root(ctx.workspace_root.clone())
        .set_package(ctx.package.clone())
        .set_out_dir(out_dir)
        .set_base_url(ctx.base_url.clone())
        .set_title(
            ctx.app_label
                .clone()
                .unwrap_or_else(|| PIPELINE_DEFAULT_WEB_TITLE.to_string()),
        )
        .set_version(Some(ctx.version.clone()))
        .set_icon_path(ctx.icon_path.clone())
        .set_archive_path(archive_path)
        .set_features(config.get_features().clone())
        .set_release(config.get_release())
        .set_skip_wasm_opt(ctx.skip_wasm_opt)
        .set_simd128(config.get_simd128())
        .set_raw_wasm(ctx.raw_wasm)
        .set_verify(config.get_verify())
        .set_theme_variants(config.get_theme_variants());
    if config.get_theme_variants() {
        let report: ThemeVariantBuildReport = build_web_theme_variants(&web_cfg)?;
        let detail: String = format!(
            "{} ({} built, {} cached)",
            report.get_out_dir().display(),
            report.get_built_variants().len(),
            report.get_cached_variants().len()
        );
        return Ok(make_passed_outcome(
            NAME_WEB.to_string(),
            report.get_elapsed_ms(),
            Some(report.get_out_dir().display().to_string()),
            None,
            None,
            detail,
        ));
    }
    let report: WebBuildReport = build_web_bundle(&web_cfg)?;
    let manifest_path: Option<String> = match report.try_get_manifest_path() {
        Some(existing) => Some(existing.display().to_string()),
        None => maybe_write_dir_manifest(
            report.get_out_dir(),
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
    };
    let archive_str: Option<String> = report
        .try_get_archive_path()
        .as_ref()
        .map(|path: &PathBuf| path.display().to_string());
    let detail: String = format!(
        "{} ({}, {} files)",
        report.get_out_dir().display(),
        format_bytes_human(report.get_wasm_bytes()),
        report.get_file_count()
    );
    Ok(make_passed_outcome(
        NAME_WEB.to_string(),
        report.get_elapsed_ms(),
        Some(report.get_out_dir().display().to_string()),
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches desktop and terminal targets (`macos`, `windows`, `linux`, `tui`, `cli`, `native`) to `builder::desktop`.
///
/// # Arguments
///
/// - `TargetArg` - Concrete desktop or terminal target.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built desktop/terminal outcome.
fn dispatch_desktop_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let kind: DesktopTargetKind =
        DesktopTargetKind::from_target_arg(target).unwrap_or_else(DesktopTargetKind::current_host);
    let default_dir: PathBuf = kind.default_out_dir();
    let default_dir_str: String = default_dir.display().to_string();
    let out_dir: PathBuf = resolve_target_out_dir(ctx, kind.platform_label(), &default_dir_str);
    let archive_path: Option<PathBuf> = if ctx.multi_target {
        None
    } else {
        config
            .try_get_archive()
            .as_ref()
            .map(|dest: &PathBuf| resolve_against_root(&ctx.workspace_root, dest))
    };
    let installer_path: Option<PathBuf> = if ctx.multi_target {
        None
    } else {
        config
            .try_get_installer()
            .as_ref()
            .map(|dest: &PathBuf| resolve_against_root(&ctx.workspace_root, dest))
    };
    let is_terminal_target: bool = kind == DesktopTargetKind::Tui || kind == DesktopTargetKind::Cli;
    let is_host_native: bool = kind == DesktopTargetKind::current_host() || is_terminal_target;
    let target_triple: Option<String> = if let Some(explicit_triple) = config.try_get_rust_target()
    {
        Some(explicit_triple.clone())
    } else if is_host_native {
        None
    } else {
        Some(spec_for_platform(target).get_rust_triple().clone())
    };
    let want_installer: bool = !config.get_no_installer() && !is_terminal_target;
    let mut desktop_cfg: DesktopBuildConfig = DesktopBuildConfig::default();
    let _: &mut DesktopBuildConfig = desktop_cfg
        .set_repo_root(ctx.workspace_root.clone())
        .set_target(kind)
        .set_package(config.try_get_package().clone())
        .set_target_triple(target_triple)
        .set_out_dir(out_dir)
        .set_archive_path(archive_path)
        .set_installer(want_installer)
        .set_installer_path(installer_path)
        .set_app_name(config.try_get_app_name().clone())
        .set_bundle_id(config.try_get_bundle_id().clone())
        .set_icon_path(ctx.icon_path.clone())
        .set_version(Some(ctx.version.clone()))
        .set_features(config.get_features().clone())
        .set_release(config.get_release())
        .set_include_cli(ctx.include_cli)
        .set_smoke(config.get_smoke())
        .set_verify_ai_schema(config.get_release() || config.get_verify());
    let report: DesktopBuildReport = build_desktop_client(&desktop_cfg)?;
    let manifest_path: Option<String> = maybe_write_dir_manifest(
        report.get_out_dir(),
        &ctx.version,
        config.get_manifest(),
        config.get_verify(),
    )?;
    let archive_str: Option<String> = report
        .try_get_archive_path()
        .as_ref()
        .map(|path: &PathBuf| path.display().to_string());
    let detail: String = if let Some(inst) = report.try_get_installer_path() {
        format!(
            "{} ({} staged file(s), installer: {})",
            report.get_out_dir().display(),
            report.get_staged_files().len(),
            inst.display()
        )
    } else {
        format!(
            "{} ({} staged file(s))",
            report.get_out_dir().display(),
            report.get_staged_files().len()
        )
    };
    Ok(make_passed_outcome(
        report.get_platform().clone(),
        report.get_elapsed_ms(),
        Some(report.get_out_dir().display().to_string()),
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches Android phone or Wear OS APK builds to `builder::android` using `builder::icon::write_icon_png`.
///
/// # Arguments
///
/// - `AndroidTargetKind` - `Phone` or `WearOs`.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built Android/Wear OS APK outcome.
fn dispatch_android_target(
    kind: AndroidTargetKind,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let mut abis: Vec<AndroidAbi> = Vec::new();
    for raw_abi in config.get_abis().iter() {
        abis.push(parse_android_abi(raw_abi)?);
    }
    let kind_label: &str = match kind {
        AndroidTargetKind::Phone => NAME_ANDROID,
        AndroidTargetKind::WearOs => NAME_WEAROS,
    };
    let out_file: Option<PathBuf> = if !ctx.multi_target
        && let Some(explicit) = config.try_get_out_file()
    {
        Some(resolve_against_root(&ctx.workspace_root, explicit))
    } else if let Some(base_dir) = ctx.out_dir.as_ref() {
        let target_dir: PathBuf = if ctx.multi_target {
            resolve_against_root(&ctx.workspace_root, base_dir).join(kind_label)
        } else {
            resolve_against_root(&ctx.workspace_root, base_dir)
        };
        let apk_name: &str = match kind {
            AndroidTargetKind::Phone => PIPELINE_ANDROID_DEFAULT_APK,
            AndroidTargetKind::WearOs => PIPELINE_WEAROS_DEFAULT_APK,
        };
        Some(target_dir.join(apk_name))
    } else {
        None
    };
    let android_render: RenderArg = config.get_render().unwrap_or(RenderArg::Auto);
    let mut android_cfg: AndroidBuildConfig = AndroidBuildConfig::default();
    let _: &mut AndroidBuildConfig = android_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_target_kind(kind)
        .set_render_mode(android_render)
        .set_app_version(Some(ctx.version.clone()))
        .set_app_label(ctx.app_label.clone())
        .set_out_file(out_file)
        .set_release(config.get_release())
        .set_install(config.get_install())
        .set_api_level(ctx.android_api_level.clone())
        .set_build_tools(ctx.android_build_tools.clone())
        .set_avd_name(config.try_get_device().clone());
    if !abis.is_empty() {
        let _: &mut AndroidBuildConfig = android_cfg.set_abis(abis);
    }
    if let Some(pkg_id) = ctx.bundle_id.as_ref() {
        let _: &mut AndroidBuildConfig = android_cfg.set_package_id(pkg_id.clone());
    }
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: AndroidBuildReport = build_android_apk(&android_cfg, Some(icon_writer))?;
    let label: String = match kind {
        AndroidTargetKind::Phone => NAME_ANDROID.to_string(),
        AndroidTargetKind::WearOs => NAME_WEAROS.to_string(),
    };
    let manifest_path: Option<String> = match report.get_apk_path().parent() {
        Some(parent) => maybe_write_dir_manifest(
            parent,
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
        None => None,
    };
    let detail: String = format!(
        "{} ({}, abis={})",
        report.get_apk_path().display(),
        format_bytes_human(report.get_apk_bytes()),
        report.get_abis().join(",")
    );
    Ok(make_passed_outcome(
        label,
        0,
        Some(report.get_apk_path().display().to_string()),
        None,
        manifest_path,
        detail,
    ))
}

/// Dispatches iOS, iPadOS, and watchOS `.app` bundle builds to `builder::apple` using `builder::icon::write_icon_png`.
///
/// # Arguments
///
/// - `AppleTargetKind` - Selected Apple platform/simulator kind.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built Apple bundle outcome.
fn dispatch_apple_target(
    kind: AppleTargetKind,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let kind_label: &str = match kind {
        AppleTargetKind::IosSim => NAME_IOS_SIM,
        AppleTargetKind::IpadSim => NAME_IPAD_SIM,
        AppleTargetKind::IosDevice => NAME_IOS,
        AppleTargetKind::IpadDevice => NAME_IPAD,
        AppleTargetKind::WatchOsSim | AppleTargetKind::WatchOsDevice => NAME_WATCHOS,
    };
    let out_dir: Option<PathBuf> = ctx.out_dir.as_ref().map(|base: &PathBuf| {
        if ctx.multi_target {
            base.join(kind_label)
        } else {
            base.clone()
        }
    });
    let archive_path: Option<PathBuf> = if ctx.multi_target {
        None
    } else {
        config
            .try_get_archive()
            .as_ref()
            .map(|dest: &PathBuf| resolve_against_root(&ctx.workspace_root, dest))
    };
    let apple_render: RenderArg = config.get_render().unwrap_or(RenderArg::Hardware);
    let mut apple_cfg: AppleBuildConfig = AppleBuildConfig::default();
    let _: &mut AppleBuildConfig = apple_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_target_kind(kind)
        .set_render_mode(apple_render)
        .set_app_version(Some(ctx.version.clone()))
        .set_bundle_id(ctx.bundle_id.clone())
        .set_out_dir(out_dir)
        .set_archive_path(archive_path)
        .set_sim_udid(config.try_get_device().clone())
        .set_release(config.get_release())
        .set_no_launch(config.get_no_launch());
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: AppleBuildReport = build_apple_bundle(&apple_cfg, Some(icon_writer))?;
    let archive_str: Option<String> = report
        .try_get_archive_path()
        .as_ref()
        .map(|path: &PathBuf| path.display().to_string());
    let manifest_path: Option<String> = match report.get_app_bundle_path().parent() {
        Some(parent) => maybe_write_dir_manifest(
            parent,
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
        None => None,
    };
    let detail: String = format!(
        "{} ({})",
        report.get_app_bundle_path().display(),
        format_bytes_human(report.get_binary_bytes())
    );
    Ok(make_passed_outcome(
        report.get_target_kind().clone(),
        0,
        Some(report.get_app_bundle_path().display().to_string()),
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches HarmonyOS and HarmonyOS PC builds to `builder::ecosystem::build_harmony_app`.
///
/// # Arguments
///
/// - `TargetArg` - `Harmony` or `HarmonyPc`.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built HarmonyOS outcome.
fn dispatch_harmony_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let device_kind: HarmonyDeviceKind = if target == TargetArg::HarmonyPc {
        HarmonyDeviceKind::Pc2In1
    } else {
        match config.get_form_factor() {
            HarmonyFormFactorArg::Phone => HarmonyDeviceKind::Phone,
            HarmonyFormFactorArg::Tablet => HarmonyDeviceKind::Tablet,
            HarmonyFormFactorArg::Pc => HarmonyDeviceKind::Pc2In1,
            HarmonyFormFactorArg::Foldable => HarmonyDeviceKind::Foldable,
            HarmonyFormFactorArg::Tv => HarmonyDeviceKind::Tv,
            HarmonyFormFactorArg::Car => HarmonyDeviceKind::Car,
            HarmonyFormFactorArg::Wearable => HarmonyDeviceKind::Wearable,
        }
    };
    let mut abis: Vec<HarmonyAbi> = Vec::new();
    for raw_abi in config.get_abis().iter() {
        let lower: String = raw_abi.trim().to_ascii_lowercase();
        if lower == PIPELINE_ABI_ARM64 || lower == PIPELINE_ABI_ARM64_ALT {
            abis.push(HarmonyAbi::Arm64V8a);
        } else if lower == PIPELINE_ABI_X86_64 || lower == PIPELINE_ABI_X64 {
            abis.push(HarmonyAbi::X86_64);
        } else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{PIPELINE_ERR_UNSUPPORTED_HARMONY_ABI}: {raw_abi}"),
            ));
        }
    }
    let label: &str = if target == TargetArg::HarmonyPc {
        NAME_HARMONY_PC
    } else {
        NAME_HARMONY
    };
    let out_dir: Option<PathBuf> = ctx.out_dir.as_ref().map(|base: &PathBuf| {
        if ctx.multi_target {
            base.join(label)
        } else {
            base.clone()
        }
    });
    let mut harmony_cfg: HarmonyBuildConfig = HarmonyBuildConfig::default();
    let _: &mut HarmonyBuildConfig = harmony_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_device_kind(device_kind)
        .set_abis(abis)
        .set_app_version(Some(ctx.version.clone()))
        .set_out_dir(out_dir)
        .set_install_hap(config.get_install());
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: HarmonyBuildReport = build_harmony_app(&harmony_cfg, Some(icon_writer))?;
    let artifact_path: PathBuf = report
        .try_get_hap_path()
        .clone()
        .unwrap_or_else(|| report.get_out_dir().clone());
    let archive_str: Option<String> =
        maybe_archive_ecosystem_dir(report.get_out_dir(), config, ctx)?;
    let manifest_path: Option<String> = maybe_write_dir_manifest(
        report.get_out_dir(),
        &ctx.version,
        config.get_manifest(),
        config.get_verify(),
    )?;
    let detail: String = format!(
        "{} ({} native .so)",
        artifact_path.display(),
        report.get_compiled_so_paths().len()
    );
    Ok(make_passed_outcome(
        label.to_string(),
        0,
        Some(artifact_path.display().to_string()),
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches wearable smartwatch targets to `builder::ecosystem::build_wearable_targets` with `write_icon_png`.
///
/// # Arguments
///
/// - `TargetArg` - Concrete wearable target.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built wearable outcome.
fn dispatch_wearable_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let vendors: Vec<WearableVendor> = match target {
        TargetArg::HarmonyWearable => vec![WearableVendor::HarmonyWatch],
        TargetArg::Vela => vec![WearableVendor::Vela],
        TargetArg::VivoWatch => vec![WearableVendor::VivoWatch],
        TargetArg::OppoWatch => vec![WearableVendor::OppoWatch],
        TargetArg::Garmin => vec![WearableVendor::Garmin],
        TargetArg::Zeppos => vec![WearableVendor::ZeppOs],
        _ => Vec::new(),
    };
    let label: String = spec_for_platform(target).get_name().clone();
    let out_base: Option<PathBuf> = ctx.out_dir.as_ref().map(|base: &PathBuf| {
        if ctx.multi_target {
            base.join(&label)
        } else {
            base.clone()
        }
    });
    let mut wearable_cfg: WearableBuildConfig = WearableBuildConfig::default();
    let _: &mut WearableBuildConfig = wearable_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_vendors(vendors)
        .set_app_version(Some(ctx.version.clone()))
        .set_out_base(out_base)
        .set_release(config.get_release())
        .set_install(config.get_install())
        .set_skip_wasm_opt(ctx.skip_wasm_opt);
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: WearableBuildReport = build_wearable_targets(&wearable_cfg, Some(icon_writer))?;
    let primary_path: Option<PathBuf> = report.get_generated_paths().first().cloned();
    let archive_str: Option<String> = match primary_path.as_deref() {
        Some(dir) if dir.is_dir() => maybe_archive_ecosystem_dir(dir, config, ctx)?,
        _ => None,
    };
    let manifest_path: Option<String> = match primary_path.as_deref() {
        Some(dir) if dir.is_dir() => maybe_write_dir_manifest(
            dir,
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
        _ => None,
    };
    let artifact_str: Option<String> = primary_path.map(|path: PathBuf| path.display().to_string());
    let detail: String = format!(
        "{} target(s) generated (wasm_bundled={})",
        report.get_generated_paths().len(),
        report.get_wasm_bundled()
    );
    Ok(make_passed_outcome(
        label,
        0,
        artifact_str,
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches MiniApp targets across all 13 vendors to `builder::ecosystem::build_miniapp_targets`.
///
/// # Arguments
///
/// - `TargetArg` - Concrete MiniApp target.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built MiniApp outcome.
fn dispatch_miniapp_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let vendor: MiniAppVendor = match target {
        TargetArg::Wechat => MiniAppVendor::Wechat,
        TargetArg::Alipay => MiniAppVendor::Alipay,
        TargetArg::Douyin => MiniAppVendor::Douyin,
        TargetArg::Baidu => MiniAppVendor::Baidu,
        TargetArg::Qq => MiniAppVendor::Qq,
        TargetArg::Kuaishou => MiniAppVendor::Kuaishou,
        TargetArg::Jd => MiniAppVendor::Jd,
        TargetArg::Xhs => MiniAppVendor::Xhs,
        TargetArg::Dingtalk => MiniAppVendor::Dingtalk,
        TargetArg::Feishu => MiniAppVendor::Feishu,
        TargetArg::Taobao => MiniAppVendor::Taobao,
        TargetArg::Meituan => MiniAppVendor::Meituan,
        _ => MiniAppVendor::HarmonyAtomic,
    };
    let label: String = spec_for_platform(target).get_name().clone();
    let out_base: Option<PathBuf> = ctx.out_dir.as_ref().map(|base: &PathBuf| {
        if ctx.multi_target {
            base.join(&label)
        } else {
            base.clone()
        }
    });
    let mut miniapp_cfg: MiniAppBuildConfig = MiniAppBuildConfig::default();
    let _: &mut MiniAppBuildConfig = miniapp_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_vendors(vec![vendor])
        .set_app_version(Some(ctx.version.clone()))
        .set_out_base(out_base)
        .set_release(config.get_release())
        .set_skip_wasm_opt(ctx.skip_wasm_opt);
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: MiniAppBuildReport = build_miniapp_targets(&miniapp_cfg, Some(icon_writer))?;
    let primary_dir: Option<PathBuf> = report.get_generated_dirs().first().cloned();
    let archive_str: Option<String> = match primary_dir.as_deref() {
        Some(dir) => maybe_archive_ecosystem_dir(dir, config, ctx)?,
        None => None,
    };
    let manifest_path: Option<String> = match primary_dir.as_deref() {
        Some(dir) => maybe_write_dir_manifest(
            dir,
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
        None => None,
    };
    let artifact_str: Option<String> = primary_dir.map(|path: PathBuf| path.display().to_string());
    let detail: String = format!(
        "{} vendor dir(s) (wasm_bundled={})",
        report.get_generated_dirs().len(),
        report.get_wasm_bundled()
    );
    Ok(make_passed_outcome(
        label,
        0,
        artifact_str,
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Dispatches QuickApp targets to `builder::ecosystem::build_quickapp_targets`.
///
/// # Arguments
///
/// - `TargetArg` - `Quickapp`, `QuickappAlliance`, or `QuickappHuawei`.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<TargetBuildOutcome>` - Built QuickApp outcome.
fn dispatch_quickapp_target(
    target: TargetArg,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<TargetBuildOutcome> {
    let vendors: Vec<QuickAppVendor> = match target {
        TargetArg::QuickappAlliance => vec![QuickAppVendor::Alliance],
        TargetArg::QuickappHuawei => vec![QuickAppVendor::Huawei],
        _ => Vec::new(),
    };
    let label: String = spec_for_platform(target).get_name().clone();
    let out_base: Option<PathBuf> = ctx.out_dir.as_ref().map(|base: &PathBuf| {
        if ctx.multi_target {
            base.join(&label)
        } else {
            base.clone()
        }
    });
    let mut quickapp_cfg: QuickAppBuildConfig = QuickAppBuildConfig::default();
    let _: &mut QuickAppBuildConfig = quickapp_cfg
        .set_workspace_root(ctx.workspace_root.clone())
        .set_vendors(vendors)
        .set_app_version(Some(ctx.version.clone()))
        .set_out_base(out_base)
        .set_release(config.get_release())
        .set_skip_wasm_opt(ctx.skip_wasm_opt);
    let custom_icon: Option<&Path> = ctx.icon_path.as_deref();
    let icon_writer: &MobileIconWriter<'_> =
        &|path: &Path, size: u32| -> io::Result<()> { write_icon_png(path, size, custom_icon) };
    let report: QuickAppBuildReport = build_quickapp_targets(&quickapp_cfg, Some(icon_writer))?;
    let primary_dir: Option<PathBuf> = report.get_generated_dirs().first().cloned();
    let archive_str: Option<String> = match primary_dir.as_deref() {
        Some(dir) => maybe_archive_ecosystem_dir(dir, config, ctx)?,
        None => None,
    };
    let manifest_path: Option<String> = match primary_dir.as_deref() {
        Some(dir) => maybe_write_dir_manifest(
            dir,
            &ctx.version,
            config.get_manifest(),
            config.get_verify(),
        )?,
        None => None,
    };
    let artifact_str: Option<String> = primary_dir.map(|path: PathBuf| path.display().to_string());
    let detail: String = format!(
        "{} QuickApp dir(s) (wasm_bundled={})",
        report.get_generated_dirs().len(),
        report.get_wasm_bundled()
    );
    Ok(make_passed_outcome(
        label,
        0,
        artifact_str,
        archive_str,
        manifest_path,
        detail,
    ))
}

/// Archives an ecosystem output directory when `--archive` is requested on a single-target run.
///
/// # Arguments
///
/// - `&Path` - Generated ecosystem directory.
/// - `&BuildPipelineConfig` - Pipeline configuration.
/// - `&ResolvedPipelineContext` - Shared resolved pipeline context.
///
/// # Returns
///
/// - `io::Result<Option<String>>` - Written archive path string when created.
fn maybe_archive_ecosystem_dir(
    dir: &Path,
    config: &BuildPipelineConfig,
    ctx: &ResolvedPipelineContext,
) -> io::Result<Option<String>> {
    if ctx.multi_target {
        return Ok(None);
    }
    let Some(archive_dest) = config.try_get_archive() else {
        return Ok(None);
    };
    let resolved_dest: PathBuf = if archive_dest.is_absolute() {
        archive_dest.clone()
    } else {
        ctx.workspace_root.join(archive_dest)
    };
    let _: u64 = archive_directory_auto(dir, &resolved_dest, None)?;
    Ok(Some(resolved_dest.display().to_string()))
}

/// Constructs a `TargetBuildStatus::Passed` outcome populated with optional artifact, archive, and manifest paths.
///
/// # Arguments
///
/// - `String` - Canonical target name.
/// - `u64` - Elapsed build duration in milliseconds.
/// - `Option<String>` - Primary generated artifact or directory path.
/// - `Option<String>` - Optional generated archive path.
/// - `Option<String>` - Optional generated `euv-release.json` manifest path.
/// - `String` - Human-readable outcome summary detail.
///
/// # Returns
///
/// - `TargetBuildOutcome` - Populated passed target outcome.
fn make_passed_outcome(
    target: String,
    elapsed_ms: u64,
    artifact_path: Option<String>,
    archive_path: Option<String>,
    manifest_path: Option<String>,
    detail: String,
) -> TargetBuildOutcome {
    let mut outcome: TargetBuildOutcome =
        TargetBuildOutcome::new(target, TargetBuildStatus::Passed, elapsed_ms, detail);
    let _: &mut TargetBuildOutcome = outcome
        .set_artifact_path(artifact_path)
        .set_archive_path(archive_path)
        .set_manifest_path(manifest_path);
    outcome
}
