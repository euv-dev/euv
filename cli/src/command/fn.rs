use super::*;

/// Dispatches a parsed `Cli` command and returns formatted output text.
///
/// # Arguments
///
/// - `&Cli` - Parsed CLI invocation.
///
/// # Returns
///
/// - `io::Result<String>` - Command output text or I/O execution error.
pub(crate) fn execute_cli(cli: &Cli) -> io::Result<String> {
    match cli.get_command() {
        Commands::Doctor { fix, targets, json } => {
            let probe: HostCapabilityProbe = HostCapabilityProbe::detect();
            let report: FullDoctorReport = if *fix {
                let fixes: Vec<DoctorFixResult> = run_doctor_fix(&probe);
                let refreshed: HostCapabilityProbe = HostCapabilityProbe::detect();
                let mut next: FullDoctorReport = collect_full_doctor_report_from_probe(&refreshed);
                let _: &mut FullDoctorReport = next.set_fix_actions(fixes);
                next
            } else {
                collect_full_doctor_report_from_probe(&probe)
            };
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_full_doctor_report(&report, *targets))
            }
        }
        Commands::Build {
            target,
            all,
            list_targets,
            package,
            out_dir,
            out_file,
            archive,
            installer,
            no_installer,
            rust_target,
            app_name,
            bundle_id,
            base,
            skip_unavailable,
            parallel,
            jobs,
            manifest,
            verify,
            raw_wasm,
            skip_wasm_opt,
            simd128,
            theme_variants,
            no_launch,
            install,
            smoke,
            include_cli,
            version,
            abi,
            features,
            device,
            icon,
            form_factor,
            render,
            release,
            plan,
            json,
        } => {
            let requested: Vec<TargetArg> = if *all {
                vec![TargetArg::All]
            } else if target.is_empty() {
                vec![TargetArg::Native]
            } else {
                target.clone()
            };
            if *list_targets {
                let probe: HostCapabilityProbe = HostCapabilityProbe::detect();
                let caps: Vec<TargetCapability> = if *all || target.is_empty() {
                    probe.probe_all()
                } else {
                    probe.probe_targets(&requested)
                };
                return if *json {
                    serialize_json(&caps)
                } else {
                    Ok(format_targets_table(&caps, false))
                };
            }
            if *plan {
                let plan_render: RenderArg = render.unwrap_or(RenderArg::Auto);
                let plans: Vec<BuildPlan> = resolve_build_plans_for_targets(
                    &requested,
                    *form_factor,
                    plan_render,
                    *release,
                );
                return serialize_json(&plans);
            }
            let workspace_root: PathBuf = env::current_dir()?;
            let mut pipeline_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
            let _: &mut BuildPipelineConfig = pipeline_cfg
                .set_workspace_root(workspace_root)
                .set_targets(target.clone())
                .set_all(*all)
                .set_package(package.clone())
                .set_out_dir(out_dir.clone())
                .set_out_file(out_file.clone())
                .set_archive(archive.clone())
                .set_installer(installer.clone())
                .set_no_installer(*no_installer)
                .set_rust_target(rust_target.clone())
                .set_app_name(app_name.clone())
                .set_bundle_id(bundle_id.clone())
                .set_base(base.clone())
                .set_skip_unavailable(*skip_unavailable)
                .set_parallel(*parallel)
                .set_jobs(*jobs)
                .set_manifest(*manifest)
                .set_verify(*verify)
                .set_raw_wasm(*raw_wasm)
                .set_skip_wasm_opt(*skip_wasm_opt)
                .set_simd128(*simd128)
                .set_theme_variants(*theme_variants)
                .set_no_launch(*no_launch)
                .set_install(*install)
                .set_smoke(*smoke)
                .set_include_cli(*include_cli)
                .set_version(version.clone())
                .set_abis(abi.clone())
                .set_features(features.clone())
                .set_device(device.clone())
                .set_icon(icon.clone())
                .set_form_factor(*form_factor)
                .set_render(*render)
                .set_release(*release);
            let report: BuildPipelineReport = execute_build_pipeline(&pipeline_cfg)?;
            let rendered: String = if *json {
                serialize_json(&report)?
            } else {
                format_build_pipeline_report(&report)
            };
            if report.all_succeeded() {
                Ok(rendered)
            } else {
                Err(Error::other(rendered))
            }
        }
        Commands::Check {
            all_targets,
            target,
            deny_warnings,
            package,
            plan,
            json,
        } => {
            let requested: Vec<TargetArg> = if *all_targets {
                vec![TargetArg::All]
            } else if target.is_empty() {
                vec![TargetArg::Native]
            } else {
                target.clone()
            };
            let steps: Vec<BuildStep> =
                resolve_check_steps_many(&requested, package, *deny_warnings);
            if *plan {
                serialize_json(&steps)
            } else {
                let envs: Vec<(&str, &str)> = if *deny_warnings {
                    vec![(ENV_RUSTFLAGS, RUSTFLAGS_DENY_WARNINGS)]
                } else {
                    Vec::new()
                };
                let inherit_tty: bool = !*json;
                let mut timings: Vec<StepTiming> = Vec::with_capacity(steps.len());
                for step in steps.iter() {
                    let metrics: CommandRunMetrics = run_command_streaming(
                        step.get_program(),
                        step.get_args(),
                        None,
                        &envs,
                        inherit_tty,
                    )?;
                    timings.push(StepTiming::new(
                        step.get_description().clone(),
                        StatusBadge::Pass,
                        metrics.get_elapsed_ms(),
                        STATUS_OK.to_string(),
                    ));
                }
                if *json {
                    serialize_json(&steps)
                } else {
                    Ok(format_step_summary(&timings))
                }
            }
        }
        Commands::Run {
            target,
            form_factor,
            render,
            release,
            package,
            watch,
            port,
            plan,
            stream,
            json,
        } => {
            if *watch {
                let dev_target: DevTargetArg = dev_target_for_run(*target);
                let src_dir: PathBuf = env::current_dir()?;
                let mut config_spec: DevServerConfig = DevServerConfig::default();
                config_spec
                    .set_target(dev_target)
                    .set_render(*render)
                    .set_release(*release)
                    .set_src_dir(src_dir)
                    .set_out_dir(default_out_dir_for_dev(dev_target))
                    .set_package(package.clone())
                    .set_port(*port)
                    .set_enable_ota(true);
                if *plan {
                    return serialize_json(&config_spec);
                }
                let report: DevServerReport = run_dev_blocking_with_hook(
                    config_spec,
                    Some(create_builder_dev_rebuild_hook()),
                )?;
                return serialize_json(&report);
            }
            let step: BuildStep = resolve_run_step_with_form_factor(
                *target,
                *form_factor,
                *render,
                *release,
                package.as_deref(),
            );
            if *plan {
                serialize_json(&step)
            } else {
                let inherit_tty: bool =
                    *stream || matches!(*target, TargetArg::Tui | TargetArg::Cli);
                let metrics: CommandRunMetrics = run_command_streaming(
                    step.get_program(),
                    step.get_args(),
                    None,
                    &[],
                    inherit_tty,
                )?;
                if *json {
                    serialize_json(&step)
                } else {
                    let timing: StepTiming = StepTiming::new(
                        step.get_description().clone(),
                        StatusBadge::Pass,
                        metrics.get_elapsed_ms(),
                        STATUS_OK.to_string(),
                    );
                    Ok(format_step_summary(&[timing]))
                }
            }
        }
        Commands::Dev {
            target,
            render,
            release,
            path,
            out,
            title,
            base,
            wasm,
            static_html,
            locale,
            package,
            server,
            ota,
            hot_ota,
            watch_ota,
            coop_coep,
            project,
            channel,
            signing_key,
            debounce_ms,
            plan,
            json,
        } => {
            let resolved_signing_key: String = signing_key
                .clone()
                .filter(|val: &String| !val.trim().is_empty())
                .or_else(|| env::var(ENV_UPDATE_SIGNING_KEY).ok())
                .unwrap_or_default();
            let mut active_config: DevServerConfig = DevServerConfig::default();
            let _: &mut DevServerConfig = active_config
                .set_target(*target)
                .set_render(*render)
                .set_release(*release)
                .set_package(package.clone())
                .set_host(resolve_server_host(server))
                .set_port(resolve_server_port(server))
                .set_poll_ms(resolve_server_poll_ms(server))
                .set_enable_ota(*ota)
                .set_once(server.get_once())
                .set_hot_ota(*hot_ota)
                .set_watch_ota_path(watch_ota.clone())
                .set_coop_coep(*coop_coep)
                .set_ota_project(project.clone())
                .set_ota_channel(channel.clone())
                .set_ota_signing_key(resolved_signing_key)
                .set_debounce_ms(*debounce_ms);
            if *target == DevTargetArg::Docs {
                let docs_args: DocsBuildArgs = DocsBuildArgs {
                    src: path.clone(),
                    out: out.clone(),
                    title: title.clone(),
                    base: base.clone(),
                    wasm: *wasm,
                    static_html: *static_html,
                    locale: locale.clone(),
                    release: *release,
                };
                let resolved: ResolvedDocsSettings = resolve_docs_settings(&docs_args)?;
                let _: &mut DevServerConfig = active_config
                    .set_src_dir(resolved.get_src_dir().clone())
                    .set_out_dir(resolved.get_out_dir().clone())
                    .set_title(resolved.try_get_title().clone())
                    .set_base_url(resolved.get_base_url().clone())
                    .set_docs_wasm(resolved.get_use_wasm_site())
                    .set_docs_static_html(resolved.get_static_html())
                    .set_docs_locale(resolved.try_get_locale().clone())
                    .set_spa_fallback(resolved.get_use_wasm_site());
            } else {
                let src_dir: PathBuf = match path {
                    Some(project_path) => project_path.clone(),
                    None => env::current_dir()?,
                };
                let out_dir: PathBuf = match out {
                    Some(output_val) => output_val.clone(),
                    None => default_out_dir_for_dev(*target),
                };
                let _: &mut DevServerConfig = active_config
                    .set_src_dir(src_dir)
                    .set_out_dir(out_dir)
                    .set_title(title.clone())
                    .set_base_url(base.clone().unwrap_or_default());
            }
            if *plan {
                serialize_json(&active_config)
            } else {
                let report: DevServerReport = run_dev_blocking_with_hook(
                    active_config,
                    Some(create_builder_dev_rebuild_hook()),
                )?;
                let _: bool = *json;
                serialize_json(&report)
            }
        }
        Commands::Update { action } => execute_update_action(action),
        Commands::Docs {
            action,
            build,
            watch,
            server,
        } => match action {
            Some(DocsAction::Build { build: sub_build }) => {
                let merged_build: DocsBuildArgs = merge_docs_build_args(build, sub_build);
                run_docs_build_args(&merged_build)
            }
            Some(DocsAction::Dev {
                build: sub_build,
                server: sub_server,
            }) => {
                let merged_build: DocsBuildArgs = merge_docs_build_args(build, sub_build);
                let merged_server: ServerBindArgs = merge_server_bind_args(server, sub_server);
                run_docs_dev_args(&merged_build, &merged_server)
            }
            None => {
                if *watch {
                    run_docs_dev_args(build, server)
                } else {
                    run_docs_build_args(build)
                }
            }
        },
        Commands::Fmt {
            check,
            path,
            macros_only,
        } => {
            let target_root: PathBuf = match path {
                Some(fmt_path) => fmt_path.clone(),
                None => env::current_dir()?,
            };
            let mut text_report: UnifiedFmtReport = UnifiedFmtReport::default();
            if !*macros_only {
                text_report = run_unified_base_fmt(&target_root, *check)?;
                let _: Option<CommandRunMetrics> = run_cargo_fmt_for_root(&target_root, *check)?;
            }
            let mut report: FmtReport = format_workspace_macros(&target_root, *check)?;
            report
                .set_text_files_scanned(text_report.get_files_scanned())
                .set_text_files_formatted(text_report.get_files_formatted());
            for changed in text_report.get_changed_files().iter() {
                report.get_mut_changed_files().push(changed.clone());
            }
            if !*macros_only && !*check && report.get_files_formatted() > 0 {
                let _: Option<CommandRunMetrics> = run_cargo_fmt_for_root(&target_root, false)?;
            }
            serialize_json(&report)
        }
        Commands::New {
            name,
            path,
            template,
            bundle_id,
            json,
        } => {
            let base: PathBuf = match path {
                Some(parent_path) => parent_path.clone(),
                None => env::current_dir()?,
            };
            let mut opts: ScaffoldOptions = ScaffoldOptions::new(name.clone(), base, *template);
            let _: &mut ScaffoldOptions = opts.set_bundle_id(bundle_id.clone());
            let report: ScaffoldReport = scaffold_with_options(&opts)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_scaffold_report(&report, *template))
            }
        }
        Commands::Targets {
            target,
            ready_only,
            json,
        } => {
            let probe: HostCapabilityProbe = HostCapabilityProbe::detect();
            let caps: Vec<TargetCapability> = if target.is_empty() {
                probe.probe_all()
            } else {
                probe.probe_targets(target)
            };
            if *json {
                serialize_json(&caps)
            } else {
                Ok(format_targets_table(&caps, *ready_only))
            }
        }
        Commands::Clean {
            all,
            path,
            dry_run,
            json,
        } => {
            let root: PathBuf = match path {
                Some(clean_path) => clean_path.clone(),
                None => env::current_dir()?,
            };
            let opts: CleanOptions = CleanOptions::new(root, *all, *dry_run);
            let report: CleanReport = execute_clean(&opts)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_clean_report(&report))
            }
        }
        Commands::Completions { shell } => Ok(generate_completions(*shell)),
        Commands::Inspect {
            url,
            dist,
            anomalies,
            json,
        } => {
            if let Some(dist_dir) = dist {
                let report: DistInspectReport = inspect_dist_directory(dist_dir)?;
                if *json {
                    serialize_json(&report)
                } else {
                    Ok(format_dist_inspect_report(&report))
                }
            } else {
                let report: LiveInspectReport = inspect_live_bridge(url)?;
                if *json {
                    serialize_json(&report)
                } else {
                    Ok(format_live_inspect_report(&report, *anomalies))
                }
            }
        }
        Commands::Blender { action } => execute_blender_action(action),
        Commands::Verify {
            suite,
            baseline,
            live_url,
            json_out,
            compare,
            viewports,
            fail_fast,
            json,
            diagnostics,
            query,
        } => {
            let suite_filter: VerifySuiteFilter = match suite {
                VerifySuiteArg::All => VerifySuiteFilter::All,
                VerifySuiteArg::Ui => VerifySuiteFilter::Ui,
                VerifySuiteArg::Interaction => VerifySuiteFilter::Interaction,
                VerifySuiteArg::Perf => VerifySuiteFilter::Perf,
                VerifySuiteArg::Visual => VerifySuiteFilter::Visual,
                VerifySuiteArg::ThreeD => VerifySuiteFilter::ThreeD,
            };
            let mut opts: VerifyCliOptions = VerifyCliOptions::default();
            opts.set_suite(suite_filter)
                .set_baseline(baseline.clone())
                .set_live_url(live_url.clone())
                .set_json_out(json_out.clone())
                .set_compare(compare.clone())
                .set_viewports(*viewports)
                .set_fail_fast(*fail_fast)
                .set_json(*json)
                .set_diagnostics(*diagnostics)
                .set_query(query.clone());
            execute_verify_command(&opts)
        }
        Commands::Plugin { action } => execute_plugin_action(action),
        Commands::Bench {
            current,
            compare,
            max_regression_pct,
            json,
        } => {
            let report: BenchCompareReport =
                compare_bench_snapshots(current, compare, *max_regression_pct as f64)?;
            let rendered: String = if *json {
                serialize_json(&report)?
            } else {
                format_bench_compare_report(&report)
            };
            if report.get_passed() {
                Ok(rendered)
            } else {
                Err(Error::other(rendered))
            }
        }
    }
}

/// Dispatches `euv plugin {init, validate, list}` ecosystem subcommands.
///
/// # Arguments
///
/// - `&PluginAction` - Parsed plugin subcommand variant.
///
/// # Returns
///
/// - `io::Result<String>` - Formatted CLI or JSON output, or validation failure.
fn execute_plugin_action(action: &PluginAction) -> io::Result<String> {
    match action {
        PluginAction::Init {
            name,
            id,
            path,
            min_euv_version,
            json,
        } => {
            let target_dir: PathBuf = match path {
                Some(dir) => dir.clone(),
                None => env::current_dir()?,
            };
            let report: PluginInitReport =
                init_plugin_manifest(name, id.as_deref(), &target_dir, min_euv_version)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_plugin_init_report(&report))
            }
        }
        PluginAction::Validate {
            path,
            host_version,
            json,
        } => {
            let target_path: PathBuf = match path {
                Some(dir) => dir.clone(),
                None => env::current_dir()?,
            };
            let effective_host: &str = host_version.as_deref().unwrap_or(CLI_PKG_VERSION);
            let report: PluginCompatibilityReport =
                validate_plugin_manifest_file(&target_path, effective_host)?;
            let rendered: String = if *json {
                serialize_json(&report)?
            } else {
                format_plugin_compatibility_report(&report)
            };
            if report.is_compatible() {
                Ok(rendered)
            } else {
                Err(Error::other(rendered))
            }
        }
        PluginAction::List {
            path,
            host_version,
            json,
        } => {
            let target_dir: PathBuf = match path {
                Some(dir) => dir.clone(),
                None => env::current_dir()?,
            };
            let effective_host: &str = host_version.as_deref().unwrap_or(CLI_PKG_VERSION);
            let report: PluginListReport = list_plugins_in_dir(&target_dir, effective_host)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_plugin_list_report(&report))
            }
        }
    }
}

/// Dispatches `euv blender {doctor, inspect, import, bake, watch, live-sync, addon-install}` subcommands.
///
/// # Arguments
///
/// - `&BlenderAction` - Parsed Blender workflow subcommand.
///
/// # Returns
///
/// - `io::Result<String>` - Formatted text, Python source, or JSON output.
fn execute_blender_action(action: &BlenderAction) -> io::Result<String> {
    match action {
        BlenderAction::Doctor {
            blender_bin,
            mcp_port,
            json,
        } => {
            let mut cfg: BlenderDoctorConfig = BlenderDoctorConfig::default();
            let _: &mut BlenderDoctorConfig = cfg
                .set_blender_bin(blender_bin.clone())
                .set_mcp_port(*mcp_port);
            let report: BlenderDoctorReport = detect_blender_doctor(&cfg);
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_blender_doctor_report(&report))
            }
        }
        BlenderAction::Inspect { file, json } => {
            let report: BlenderInspectReport = inspect_blender_asset(file)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_blender_inspect_report(&report))
            }
        }
        BlenderAction::Import {
            input,
            out,
            use_blender_cli,
            blender_bin,
            bake,
            lods,
            meshlets,
            no_meshlets,
            bvh4,
            no_bvh4,
            plan,
            json,
        } => {
            let build_meshlets: bool = *meshlets || !*no_meshlets;
            let bake_bvh4: bool = *bvh4 || !*no_bvh4;
            let mut cfg: BlenderImportConfig = BlenderImportConfig::default();
            let _: &mut BlenderImportConfig = cfg
                .set_input(input.clone())
                .set_out_dir(out.clone())
                .set_use_blender_cli(*use_blender_cli)
                .set_blender_bin(blender_bin.clone())
                .set_bake(*bake)
                .set_lods(*lods)
                .set_build_meshlets(build_meshlets)
                .set_bake_bvh4(bake_bvh4)
                .set_plan(*plan);
            let report: BlenderImportReport = import_blender_asset(&cfg)?;
            if *json || *plan {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Imported {} ({}) -> {} ({} ms)\n",
                    report.get_input_path(),
                    report.get_input_format().as_str(),
                    report.get_out_dir(),
                    report.get_elapsed_ms(),
                ))
            }
        }
        BlenderAction::Bake {
            input,
            out,
            use_blender_cli,
            blender_bin,
            lods,
            meshlets,
            no_meshlets,
            bvh4,
            no_bvh4,
            plan,
            json,
        } => {
            let build_meshlets: bool = *meshlets || !*no_meshlets;
            let bake_bvh4: bool = *bvh4 || !*no_bvh4;
            let mut cfg: BlenderBakeConfig = BlenderBakeConfig::default();
            let _: &mut BlenderBakeConfig = cfg
                .set_input(input.clone())
                .set_out_file(out.clone())
                .set_use_blender_cli(*use_blender_cli)
                .set_blender_bin(blender_bin.clone())
                .set_lods(*lods)
                .set_build_meshlets(build_meshlets)
                .set_bake_bvh4(bake_bvh4)
                .set_plan(*plan);
            let report: BlenderBakeReport = bake_blender_asset(&cfg)?;
            if *json || *plan {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Baked {} -> {} ({} bytes, lods={}, meshlets={}, bvh4={}, crc32=0x{:08x}, {} ms)\n",
                    report.get_input_path(),
                    report.get_out_file(),
                    report.get_output_bytes(),
                    report.get_lod_levels(),
                    report.get_meshlets_enabled(),
                    report.get_bvh4_enabled(),
                    report.get_content_crc32(),
                    report.get_elapsed_ms(),
                ))
            }
        }
        BlenderAction::Cook {
            input,
            output,
            use_blender_cli,
            blender_bin,
            lods,
            meshlets,
            no_meshlets,
            bvh4,
            no_bvh4,
            plan,
            json,
        } => {
            let build_meshlets: bool = *meshlets || !*no_meshlets;
            let bake_bvh4: bool = *bvh4 || !*no_bvh4;
            let mut cfg: BlenderCookConfig = BlenderCookConfig::default();
            let _: &mut BlenderCookConfig = cfg
                .set_input(input.clone())
                .set_out_file(output.clone())
                .set_use_blender_cli(*use_blender_cli)
                .set_blender_bin(blender_bin.clone())
                .set_lods(*lods)
                .set_build_meshlets(build_meshlets)
                .set_bake_bvh4(bake_bvh4)
                .set_plan(*plan);
            let report: BlenderCookReport = cook_blender_asset(&cfg)?;
            if *json || *plan {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Cooked {} -> {} (v{}, {} bytes, mip_tails={} bytes, lods={}, meshlets={}, bvh4={}, crc32=0x{:08x}, {} ms)\n",
                    report.get_input_path(),
                    report.get_out_file(),
                    report.get_format_version(),
                    report.get_output_bytes(),
                    report.get_mip_tail_bytes(),
                    report.get_lod_levels(),
                    report.get_meshlets_enabled(),
                    report.get_bvh4_enabled(),
                    report.get_content_crc32(),
                    report.get_elapsed_ms(),
                ))
            }
        }
        BlenderAction::Pack {
            inputs,
            output,
            use_blender_cli,
            blender_bin,
            lods,
            compress,
            json,
        } => {
            let mut cfg: BlenderPackConfig = BlenderPackConfig::default();
            let _: &mut BlenderPackConfig = cfg
                .set_inputs(inputs.clone())
                .set_out_file(output.clone())
                .set_use_blender_cli(*use_blender_cli)
                .set_blender_bin(blender_bin.clone())
                .set_lods(*lods)
                .set_compress(*compress);
            let report: BlenderPackReport = pack_blender_bundle(&cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Packed {} entries -> {} ({} bytes, mip_tail_superblock={} bytes, {} ms)\n",
                    report.get_entry_count(),
                    report.get_out_file(),
                    report.get_output_bytes(),
                    report.get_mip_tail_superblock_bytes(),
                    report.get_elapsed_ms(),
                ))
            }
        }
        BlenderAction::Watch {
            path,
            out,
            host,
            port,
            use_blender_cli,
            blender_bin,
            poll_ms,
            lods,
            once,
            json,
        } => {
            let mut cfg: BlenderWatchConfig = BlenderWatchConfig::default();
            let _: &mut BlenderWatchConfig = cfg
                .set_path(path.clone())
                .set_out_dir(out.clone())
                .set_host(host.clone())
                .set_port(*port)
                .set_use_blender_cli(*use_blender_cli)
                .set_blender_bin(blender_bin.clone())
                .set_poll_ms(*poll_ms)
                .set_lods(*lods)
                .set_once(*once);
            let report: BlenderWatchReport = run_blender_watch(cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Watched {} -> {} (baked={}, live_sync={})\n",
                    report.get_watch_path(),
                    report.get_out_dir(),
                    report.get_baked_assets().len(),
                    report
                        .try_get_live_sync_url()
                        .as_deref()
                        .unwrap_or(BLENDER_STATUS_MISSING),
                ))
            }
        }
        BlenderAction::LiveSync {
            host,
            port,
            out_dir,
            heartbeat_ms,
            once,
            json,
        } => {
            let mut cfg: BlenderLiveSyncConfig = BlenderLiveSyncConfig::default();
            let _: &mut BlenderLiveSyncConfig = cfg
                .set_host(host.clone())
                .set_port(*port)
                .set_out_dir(out_dir.clone())
                .set_heartbeat_ms(*heartbeat_ms)
                .set_once(*once);
            let report: BlenderLiveSyncReport = run_blender_live_sync_blocking(cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Live-Link ready at {} (delta={}, asset={}, events={})\n",
                    report.get_url(),
                    report.get_delta_url(),
                    report.get_asset_url(),
                    report.get_events_url(),
                ))
            }
        }
        BlenderAction::AddonInstall { out, print, json } => {
            if *print {
                return Ok(EUV_LIVE_LINK_ADDON_PY.to_string());
            }
            let mut cfg: BlenderAddonInstallConfig = BlenderAddonInstallConfig::default();
            let _: &mut BlenderAddonInstallConfig = cfg.set_out(out.clone()).set_print_only(false);
            let report: BlenderAddonInstallReport = install_blender_addon(&cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Installed {} ({} bytes, sha256={}) to {}\n{}\n",
                    report.get_filename(),
                    report.get_byte_length(),
                    report.get_sha256(),
                    report
                        .try_get_installed_path()
                        .as_deref()
                        .unwrap_or(BLENDER_STATUS_MISSING),
                    report.get_instructions(),
                ))
            }
        }
    }
}

/// Dispatches `euv update {serve, stage, publish, rollback, status}` subcommands.
///
/// # Arguments
///
/// - `&UpdateAction` - Parsed update subcommand.
///
/// # Returns
///
/// - `io::Result<String>` - JSON output report or error.
fn execute_update_action(action: &UpdateAction) -> io::Result<String> {
    match action {
        UpdateAction::Serve {
            store,
            host,
            port,
            proxy_base,
            scope,
            heartbeat_ms,
            poll_ms,
            once,
            plan,
        } => {
            let mut config_spec: UpdateServerConfig = UpdateServerConfig::default();
            config_spec
                .set_store_root(store.clone())
                .set_host(host.clone())
                .set_port(*port)
                .set_proxy_base(proxy_base.clone().unwrap_or_default())
                .set_default_scope(*scope)
                .set_heartbeat_ms(*heartbeat_ms)
                .set_watch_poll_ms(*poll_ms)
                .set_once(*once);
            if *plan {
                return serialize_json(&config_spec);
            }
            let report: UpdateServerReport = run_update_server_blocking(config_spec)?;
            serialize_json(&report)
        }
        UpdateAction::Stage {
            store,
            project,
            channel,
            stage_id,
            manifest,
            blobs_dir,
        } => {
            let raw: String = fs::read_to_string(manifest)?;
            let parsed: ReleaseManifest = match from_str::<ReleaseManifest>(&raw) {
                Ok(val) => val,
                Err(err) => return Err(Error::new(ErrorKind::InvalidData, err.to_string())),
            };
            let mut update_store: UpdateStore = UpdateStore::new(store.clone());
            update_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
            let report: StageReport =
                update_store.stage_release(project, channel, stage_id, &parsed, blobs_dir)?;
            serialize_json(&report)
        }
        UpdateAction::Publish {
            store,
            project,
            channel,
            stage_id,
            signing_key,
            signing_key_env,
        } => {
            let secret: String = resolve_signing_secret(signing_key.as_deref(), signing_key_env)?;
            let mut update_store: UpdateStore = UpdateStore::new(store.clone());
            update_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
            let report: PublishReport =
                update_store.publish_stage(project, channel, stage_id, secret.as_bytes())?;
            serialize_json(&report)
        }
        UpdateAction::Rollback {
            store,
            project,
            channel,
            to_release,
            signing_key,
            signing_key_env,
        } => {
            let secret: String = resolve_signing_secret(signing_key.as_deref(), signing_key_env)?;
            let mut update_store: UpdateStore = UpdateStore::new(store.clone());
            update_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
            let report: PublishReport =
                update_store.rollback_release(project, channel, *to_release, secret.as_bytes())?;
            serialize_json(&report)
        }
        UpdateAction::Status {
            store,
            project,
            channel,
        } => {
            let update_store: UpdateStore = UpdateStore::new(store.clone());
            let status: UpdateStoreStatus =
                update_store.status(project.as_deref(), channel.as_deref())?;
            serialize_json(&status)
        }
        UpdateAction::Push {
            store,
            project,
            channel,
            route,
            slot,
            scope,
            file,
            title,
            body,
            wasm_widget,
            accent_hex,
            signing_key,
            signing_key_env,
        } => {
            let secret: String = resolve_signing_secret(signing_key.as_deref(), signing_key_env)?;
            let artifact_bytes: Vec<u8> = resolve_push_artifact_bytes(
                file.as_deref(),
                title.as_deref(),
                body.as_deref(),
                *wasm_widget,
                accent_hex.as_deref(),
            )?;
            let mut update_store: UpdateStore = UpdateStore::new(store.clone());
            update_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
            let report: PublishReport = update_store.publish_artifact_scoped(
                project,
                channel,
                (route.as_deref(), slot.as_deref(), *scope),
                &artifact_bytes,
                secret.as_bytes(),
            )?;
            serialize_json(&report)
        }
        UpdateAction::Watch {
            store,
            project,
            channel,
            route,
            slot,
            scope,
            file,
            poll_ms,
            once,
            signing_key,
            signing_key_env,
        } => {
            let secret: String = resolve_signing_secret(signing_key.as_deref(), signing_key_env)?;
            let mut update_store: UpdateStore = UpdateStore::new(store.clone());
            update_store.set_max_artifact_bytes(DEFAULT_MAX_ARTIFACT_BYTES);
            let initial_bytes: Vec<u8> = fs::read(file)?;
            let mut last_sha: String = DynamicCrypto::sha256_hex(&initial_bytes);
            let initial_report: PublishReport = update_store.publish_artifact_scoped(
                project,
                channel,
                (route.as_deref(), slot.as_deref(), *scope),
                &initial_bytes,
                secret.as_bytes(),
            )?;
            let initial_json: String = serialize_json(&initial_report)?;
            if *once {
                return Ok(initial_json);
            }
            println!("{initial_json}");
            let poll_delay: Duration = Duration::from_millis((*poll_ms).max(50));
            loop {
                thread::sleep(poll_delay);
                let Ok(next_bytes) = fs::read(file) else {
                    continue;
                };
                let next_sha: String = DynamicCrypto::sha256_hex(&next_bytes);
                if next_sha == last_sha {
                    continue;
                }
                match update_store.publish_artifact_scoped(
                    project,
                    channel,
                    (route.as_deref(), slot.as_deref(), *scope),
                    &next_bytes,
                    secret.as_bytes(),
                ) {
                    Ok(report) => {
                        last_sha = next_sha;
                        if let Ok(encoded) = serialize_json(&report) {
                            println!("{encoded}");
                        }
                    }
                    Err(err) => {
                        eprintln!("euv update watch skipped invalid change: {err}");
                    }
                }
            }
        }
        UpdateAction::Init {
            store,
            project,
            channel,
            signing_key,
            json,
        } => {
            let mut init_cfg: OtaInitConfig = OtaInitConfig::default();
            let _: &mut OtaInitConfig = init_cfg
                .set_store_root(store.clone())
                .set_project(project.clone())
                .set_channel(channel.clone())
                .set_signing_key(
                    signing_key
                        .clone()
                        .filter(|val: &String| !val.trim().is_empty()),
                );
            let report: OtaInitReport = init_ota_store(&init_cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Initialized OTA store at {} (project={}, channel={})\nexport {}={}\n",
                    report.get_store_root(),
                    report.get_project(),
                    report.get_channel(),
                    report.get_signing_key_env(),
                    report.get_signing_key()
                ))
            }
        }
        UpdateAction::Keygen { bytes, json } => {
            let clamped: usize = (*bytes).clamp(16, 128);
            let mut report: KeygenReport = generate_ota_keygen_report()?;
            if clamped != DEFAULT_KEYGEN_BYTES {
                let target_hex_len: usize = clamped * 2;
                let mut key: String = report.get_signing_key().clone();
                while key.len() < target_hex_len {
                    key.push_str(&generate_signing_key_hex()?);
                }
                key.truncate(target_hex_len);
                let hint: String = format!("export {}={key}", report.get_env_var());
                let _: &mut KeygenReport = report
                    .set_signing_key(key)
                    .set_export_hint(hint)
                    .set_bit_length(clamped * 8);
            }
            if *json {
                Ok(format!(
                    "{{\n  \"bytes\": {clamped},\n  \"bit_length\": {},\n  \"env_var\": \"{}\",\n  \"export_hint\": \"{}\",\n  \"signing_key\": \"{}\"\n}}",
                    report.get_bit_length(),
                    report.get_env_var(),
                    report.get_export_hint(),
                    report.get_signing_key()
                ))
            } else {
                Ok(report.get_signing_key().clone())
            }
        }
        UpdateAction::Build {
            package,
            path,
            out,
            push,
            store,
            project,
            channel,
            route,
            slot,
            scope,
            signing_key,
            signing_key_env,
            release,
            json,
        } => {
            let manifest_dir: PathBuf = match path {
                Some(dir) => dir.clone(),
                None => env::current_dir()?,
            };
            let resolved_key: Option<String> = if *push {
                Some(resolve_signing_secret(
                    signing_key.as_deref(),
                    signing_key_env,
                )?)
            } else {
                signing_key.clone()
            };
            let mut build_cfg: OtaBuildConfig = OtaBuildConfig::default();
            let _: &mut OtaBuildConfig = build_cfg
                .set_manifest_dir(manifest_dir)
                .set_package(package.clone())
                .set_out_path(out.clone())
                .set_release(*release)
                .set_push(*push)
                .set_store_root(store.clone())
                .set_project(project.clone())
                .set_channel(channel.clone())
                .set_route(route.clone())
                .set_slot(slot.clone())
                .set_scope(Some(*scope))
                .set_signing_key(resolved_key);
            let report: OtaBuildReport = build_dynamic_wasm_widget(&build_cfg)?;
            let _: bool = *json;
            serialize_json(&report)
        }
        UpdateAction::Dev {
            store,
            host,
            port,
            proxy_base,
            project,
            channel,
            route,
            slot,
            scope,
            file,
            poll_ms,
            heartbeat_ms,
            signing_key,
            signing_key_env,
            once,
            json,
        } => {
            let resolved_key: String = signing_key
                .clone()
                .filter(|val: &String| !val.trim().is_empty())
                .or_else(|| {
                    env::var(signing_key_env)
                        .ok()
                        .filter(|val: &String| !val.trim().is_empty())
                })
                .unwrap_or_default();
            let mut dev_cfg: OtaDevConfig = OtaDevConfig::default();
            let _: &mut OtaDevConfig = dev_cfg
                .set_store_root(store.clone())
                .set_host(host.clone())
                .set_port(*port)
                .set_proxy_base(proxy_base.clone().unwrap_or_default())
                .set_project(project.clone())
                .set_channel(channel.clone())
                .set_route(route.clone())
                .set_slot(slot.clone())
                .set_scope(*scope)
                .set_watch_path(file.clone())
                .set_signing_key(resolved_key)
                .set_heartbeat_ms(*heartbeat_ms)
                .set_poll_ms(*poll_ms)
                .set_once(*once);
            let report: OtaDevReport = run_ota_dev_blocking(dev_cfg)?;
            let _: bool = *json;
            serialize_json(&report)
        }
        UpdateAction::Verify {
            store,
            project,
            channel,
            release,
            signing_key,
            signing_key_env,
            json,
        } => {
            let resolved_key: Option<String> = signing_key
                .clone()
                .filter(|val: &String| !val.trim().is_empty())
                .or_else(|| {
                    env::var(signing_key_env)
                        .ok()
                        .filter(|val: &String| !val.trim().is_empty())
                });
            let mut verify_cfg: OtaVerifyConfig = OtaVerifyConfig::default();
            let _: &mut OtaVerifyConfig = verify_cfg
                .set_store_root(store.clone())
                .set_project(Some(project.clone()))
                .set_channel(Some(channel.clone()))
                .set_signing_key(resolved_key)
                .set_all_releases(release.is_none())
                .set_release_seq(*release);
            let report: OtaVerifyReport = verify_ota_store(&verify_cfg)?;
            let _: bool = *json;
            serialize_json(&report)
        }
        UpdateAction::Diff {
            store,
            project,
            channel,
            from,
            to,
            json,
        } => {
            let diff: OtaReleaseDiff = diff_ota_releases(store, project, channel, *from, *to)?;
            let _: bool = *json;
            serialize_json(&diff)
        }
        UpdateAction::Gc {
            store,
            keep,
            dry_run,
            json,
        } => {
            let mut gc_cfg: OtaGcConfig = OtaGcConfig::default();
            let _: &mut OtaGcConfig = gc_cfg
                .set_store_root(store.clone())
                .set_keep_releases(*keep)
                .set_dry_run(*dry_run)
                .set_prune_staging(true);
            let report: OtaGcReport = gc_ota_store(&gc_cfg)?;
            let _: bool = *json;
            serialize_json(&report)
        }
        UpdateAction::DynamicWasm {
            out,
            title,
            version,
            accent_hex,
            json,
        } => {
            let report: DynamicWasmArtifactReport =
                emit_dynamic_wasm_release_artifact(out, title, version, accent_hex.as_deref())?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Wrote verified dynamic .wasm v{} ({} bytes, sha256={}, euv_render={}) -> {}\n",
                    report.get_version(),
                    report.get_byte_length(),
                    report.get_sha256(),
                    report.get_exports_render(),
                    report.get_out_path()
                ))
            }
        }
        UpdateAction::BuildGuest {
            package,
            path,
            out,
            input_wasm,
            version,
            scope,
            features,
            default_features,
            debug,
            skip_wasm_opt,
            gzip,
            plan,
            json,
        } => {
            if *scope != UpdateScopeArg::App {
                return Err(Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "euv update build-guest builds Full-App ABI v2 bundles (`--scope app`); use `euv update build --scope {}` for ABI v1 updates",
                        scope.as_str()
                    ),
                ));
            }
            let manifest_dir: PathBuf = match path {
                Some(dir) => dir.clone(),
                None => env::current_dir()?,
            };
            let mut build_cfg: GuestWasmBuildConfig = GuestWasmBuildConfig::default();
            let _: &mut GuestWasmBuildConfig = build_cfg
                .set_manifest_dir(manifest_dir)
                .set_package(package.clone())
                .set_out_path(out.clone())
                .set_input_wasm(input_wasm.clone())
                .set_version(version.clone())
                .set_scope(scope.as_str().to_string())
                .set_extra_features(features.clone())
                .set_no_default_features(!*default_features)
                .set_release(!*debug)
                .set_skip_wasm_opt(*skip_wasm_opt)
                .set_emit_gzip(*gzip);
            if *plan {
                let cargo_args: Vec<String> = resolve_guest_wasm_cargo_args(&build_cfg);
                let mut planned: GuestWasmBuildReport = GuestWasmBuildReport::default();
                let _: &mut GuestWasmBuildReport = planned
                    .set_version(build_cfg.get_version().trim_start_matches('v').to_string())
                    .set_scope(scope.as_str().to_string())
                    .set_abi_version(GUEST_APP_ABI_VERSION)
                    .set_cargo_args(cargo_args);
                return serialize_json(&planned);
            }
            let report: GuestWasmBuildReport = build_guest_wasm_app(&build_cfg)?;
            if *json {
                serialize_json(&report)
            } else {
                Ok(format!(
                    "Wrote verified guest .wasm v{} (abi={}, {} bytes, sha256={}, wasm_opt={}) -> {}\n",
                    report.get_version(),
                    report.get_abi_version(),
                    report.get_byte_length(),
                    report.get_sha256(),
                    report.get_wasm_opt_applied(),
                    report.get_out_path()
                ))
            }
        }
    }
}

/// Validates semantic version syntax (`major.minor.patch`, optional leading `v` and trailing `-pre`/`+build`) and returns the normalized string plus monotonic code.
///
/// # Arguments
///
/// - `&str` - Raw semantic version string.
///
/// # Returns
///
/// - `io::Result<(String, u64)>` - Normalized version string and packed `ReleaseInfo::version_code`, or `InvalidInput`.
fn parse_dynamic_wasm_version(raw: &str) -> io::Result<(String, u64)> {
    ReleaseInfo::normalize_version(raw)
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, ERR_DYNAMIC_WASM_INVALID_VERSION))
}

/// Parses an optional 24-bit RGB hex accent string (`0x2563EB`, `#2563EB`, or `2563EB`).
///
/// # Arguments
///
/// - `Option<&str>` - Optional user-provided accent hex string.
///
/// # Returns
///
/// - `io::Result<u32>` - Parsed 24-bit RGB integer or default accent color.
fn parse_dynamic_wasm_accent(accent_hex: Option<&str>) -> io::Result<u32> {
    let Some(raw) = accent_hex
        .map(str::trim)
        .filter(|val: &&str| !val.is_empty())
    else {
        return Ok(DYNAMIC_WASM_DEFAULT_ACCENT_RGB);
    };
    let clean: &str = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .or_else(|| raw.strip_prefix('#'))
        .unwrap_or(raw);
    if clean.is_empty() || clean.len() > 6 {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            ERR_DYNAMIC_WASM_INVALID_ACCENT,
        ));
    }
    match u32::from_str_radix(clean, 16) {
        Ok(val) => Ok(val),
        Err(_) => Err(Error::new(
            ErrorKind::InvalidInput,
            ERR_DYNAMIC_WASM_INVALID_ACCENT,
        )),
    }
}

/// Generates, self-verifies (`euv_abi_version` + `euv_render` sandbox execution), and atomically writes a standalone dynamic `.wasm` release artifact.
///
/// # Arguments
///
/// - `&Path` - Destination `.wasm` file path.
/// - `&str` - Human-readable widget title embedded in the module.
/// - `&str` - Semantic release version string (e.g. `"0.6.26"` or `"v0.6.26"`).
/// - `Option<&str>` - Optional 24-bit RGB hex accent color string.
///
/// # Returns
///
/// - `io::Result<DynamicWasmArtifactReport>` - Verified artifact report or validation/I/O error.
pub(crate) fn emit_dynamic_wasm_release_artifact(
    out_path: &Path,
    title: &str,
    version: &str,
    accent_hex: Option<&str>,
) -> io::Result<DynamicWasmArtifactReport> {
    let trimmed_title: &str = title.trim();
    if trimmed_title.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            ERR_DYNAMIC_WASM_EMPTY_TITLE,
        ));
    }
    let (normalized_ver, version_code): (String, u64) = parse_dynamic_wasm_version(version)?;
    let accent_rgb: u32 = parse_dynamic_wasm_accent(accent_hex)?;
    let wasm_bytes: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm(trimmed_title, version_code, accent_rgb);
    let sandbox_cfg: WasmSandboxConfig = WasmSandboxConfig::default();
    let parsed: WasmParsedModule = WasmSandboxConfig::parse_binary(&wasm_bytes, &sandbox_cfg)
        .map_err(|err: WasmDynamicError| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{ERR_DYNAMIC_WASM_VERIFY_FAILED}: {err}"),
            )
        })?;
    let exports_abi: bool = parsed.get_exports().contains_key(WASM_EXPORT_ABI);
    let exports_render: bool = parsed.get_exports().contains_key(WASM_EXPORT_RENDER);
    if !exports_abi || !exports_render {
        return Err(Error::new(
            ErrorKind::InvalidData,
            ERR_DYNAMIC_WASM_VERIFY_FAILED,
        ));
    }
    let exec_out: WasmExecutionOutput =
        WasmSandboxConfig::execute_export(&parsed, WASM_EXPORT_RENDER, &[0], &sandbox_cfg)
            .map_err(|err: WasmDynamicError| {
                Error::new(
                    ErrorKind::InvalidData,
                    format!("{ERR_DYNAMIC_WASM_VERIFY_FAILED}: {err}"),
                )
            })?;
    if exec_out.emitted_spec().is_none() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            ERR_DYNAMIC_WASM_VERIFY_FAILED,
        ));
    }
    if let Some(parent) = out_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let tmp_path: PathBuf =
        PathBuf::from(format!("{}{DYNAMIC_WASM_TMP_SUFFIX}", out_path.display()));
    if let Err(err) = fs::write(&tmp_path, &wasm_bytes) {
        let _: io::Result<()> = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp_path, out_path) {
        let _: io::Result<()> = fs::remove_file(&tmp_path);
        return Err(err);
    }
    let sha256: String = DynamicCrypto::sha256_hex(&wasm_bytes);
    let checksum: u64 = WasmSandboxConfig::compute_checksum(&wasm_bytes);
    let mut report: DynamicWasmArtifactReport = DynamicWasmArtifactReport::default();
    let _: &mut DynamicWasmArtifactReport = report
        .set_out_path(out_path.to_string_lossy().into_owned())
        .set_title(trimmed_title.to_string())
        .set_version(normalized_ver)
        .set_version_code(version_code)
        .set_byte_length(wasm_bytes.len())
        .set_sha256(sha256)
        .set_checksum(checksum)
        .set_exports_abi(exports_abi)
        .set_exports_render(exports_render);
    Ok(report)
}

/// Resolves exact Cargo arguments for building a Full-App Dynamic WASM ABI v2 guest crate.
///
/// # Arguments
///
/// - `&GuestWasmBuildConfig` - Guest WASM build configuration.
///
/// # Returns
///
/// - `Vec<String>` - Deterministic argument list passed to `cargo`.
#[must_use]
pub(crate) fn resolve_guest_wasm_cargo_args(config: &GuestWasmBuildConfig) -> Vec<String> {
    let mut args: Vec<String> = vec![
        ARG_BUILD.to_string(),
        ARG_TARGET.to_string(),
        OTA_WASM_TARGET_TRIPLE.to_string(),
        OTA_CARGO_ARG_LIB.to_string(),
    ];
    if config.get_no_default_features() {
        args.push(GUEST_BUILD_ARG_NO_DEFAULT_FEATURES.to_string());
    }
    let mut feature_list: Vec<String> = vec![GUEST_BUILD_FEATURE_NAME.to_string()];
    for extra in config.get_extra_features().iter() {
        let trimmed: &str = extra.trim();
        if !trimmed.is_empty() && !feature_list.iter().any(|item: &String| item == trimmed) {
            feature_list.push(trimmed.to_string());
        }
    }
    args.push(GUEST_BUILD_ARG_FEATURES.to_string());
    args.push(feature_list.join(","));
    if let Some(pkg) = config.try_get_package() {
        args.push(ARG_PACKAGE.to_string());
        args.push(pkg.clone());
    }
    if config.get_release() {
        args.push(ARG_RELEASE.to_string());
    }
    args
}

/// Validates a Full-App Dynamic WASM binary against `euv-core`'s ABI v2 compiler, instantiation, and export checks.
///
/// # Arguments
///
/// - `&[u8]` - Raw `.wasm` module bytes.
/// - `&str` - Semantic version label attached to the staged module.
///
/// # Returns
///
/// - `io::Result<(u32, String, Vec<String>)>` - Tuple `(abi_version, sha256, verified_exports)` or `InvalidData`.
pub(crate) fn validate_guest_wasm_bytes(
    wasm_bytes: &[u8],
    version: &str,
) -> io::Result<(u32, String, Vec<String>)> {
    let runtime_cfg: GuestRuntimeConfig = GuestRuntimeConfig::default();
    let quarantined: HashSet<String> = HashSet::new();
    let staged: StagedGuestModule = StagedGuestModule::compile(
        wasm_bytes.to_vec(),
        version.to_string(),
        None,
        None,
        None,
        &quarantined,
        &runtime_cfg,
    )
    .map_err(|err: GuestRuntimeError| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{GUEST_BUILD_ERR_VERIFY_FAILED}: {err}"),
        )
    })?;
    let mut runtime: GuestAppRuntime = GuestAppRuntime::instantiate(
        &staged,
        runtime_cfg,
        Box::new(NoopGuestHostBridge::default()),
    )
    .map_err(|err: GuestRuntimeError| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{GUEST_BUILD_ERR_VERIFY_FAILED}: {err}"),
        )
    })?;
    let abi_ver: u32 = runtime.abi_version().map_err(|err: GuestRuntimeError| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{GUEST_BUILD_ERR_VERIFY_FAILED}: {err}"),
        )
    })?;
    if abi_ver != GUEST_APP_ABI_VERSION {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("{GUEST_BUILD_ERR_ABI_MISMATCH}: {abi_ver}"),
        ));
    }
    let mut dry_init: GuestHostInit = GuestHostInit::default();
    let _: &mut GuestHostInit = dry_init
        .set_viewport_width(GUEST_DRY_RUN_WIDTH)
        .set_viewport_height(GUEST_DRY_RUN_HEIGHT)
        .set_scale_factor(GUEST_DRY_RUN_SCALE)
        .set_platform_name(GUEST_DRY_RUN_PLATFORM.to_string())
        .set_locale(GUEST_DRY_RUN_LOCALE.to_string())
        .set_app_version(version.to_string());
    runtime.init(&dry_init).map_err(|err: GuestRuntimeError| {
        Error::new(
            ErrorKind::InvalidData,
            format!("{GUEST_BUILD_ERR_VERIFY_FAILED}: {err}"),
        )
    })?;
    let mut dry_list: DisplayList = DisplayList::default();
    let rendered: bool = runtime
        .render_into(
            Size::new(GUEST_DRY_RUN_WIDTH, GUEST_DRY_RUN_HEIGHT),
            GUEST_DRY_RUN_SCALE,
            &mut dry_list,
        )
        .map_err(|err: GuestRuntimeError| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{GUEST_BUILD_ERR_VERIFY_FAILED}: {err}"),
            )
        })?;
    runtime.shutdown();
    if !rendered || dry_list.get_commands().is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidData,
            GUEST_BUILD_ERR_EMPTY_RENDER,
        ));
    }
    let verified_exports: Vec<String> = [
        GUEST_EXPORT_MEMORY,
        GUEST_EXPORT_ABI_VERSION,
        GUEST_EXPORT_ALLOC,
        GUEST_EXPORT_DEALLOC,
        GUEST_EXPORT_INIT,
        GUEST_EXPORT_HANDLE_EVENT,
        GUEST_EXPORT_TICK,
        GUEST_EXPORT_RENDER,
        GUEST_EXPORT_SNAPSHOT_STATE,
        GUEST_EXPORT_RESTORE_STATE,
        GUEST_EXPORT_SHUTDOWN,
    ]
    .iter()
    .map(|name: &&str| (*name).to_string())
    .collect();
    Ok((abi_ver, staged.get_sha256().to_string(), verified_exports))
}

/// Decodes one unsigned LEB128 `u32` from `bytes` at `*pos` and advances `*pos`.
///
/// # Arguments
///
/// - `&[u8]` - Source WebAssembly binary slice.
/// - `&mut usize` - Mutable cursor offset into `bytes`.
///
/// # Returns
///
/// - `Option<u32>` - Decoded integer or `None` on truncation/overflow.
fn read_wasm_leb_u32(bytes: &[u8], pos: &mut usize) -> Option<u32> {
    let mut result: u32 = 0;
    let mut shift: u32 = 0;
    while shift < 35 {
        let byte_val: u8 = *bytes.get(*pos)?;
        *pos += 1;
        result |= u32::from(byte_val & 0x7f) << shift;
        if (byte_val & 0x80) == 0 {
            return Some(result);
        }
        shift += 7;
    }
    None
}

/// Skips one signed LEB128 integer in `bytes` starting at `*pos`.
///
/// # Arguments
///
/// - `&[u8]` - Source WebAssembly binary slice.
/// - `&mut usize` - Mutable cursor offset into `bytes`.
///
/// # Returns
///
/// - `bool` - `true` when a terminated signed LEB128 integer was consumed.
fn skip_wasm_sleb(bytes: &[u8], pos: &mut usize) -> bool {
    let mut count: usize = 0;
    while count < 10 {
        let Some(&byte_val) = bytes.get(*pos) else {
            return false;
        };
        *pos += 1;
        if (byte_val & 0x80) == 0 {
            return true;
        }
        count += 1;
    }
    false
}

/// Appends one unsigned LEB128 `u32` into `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination binary buffer.
/// - `u32` - Integer value to encode.
fn push_wasm_leb_u32(out: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte_val: u8 = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte_val |= 0x80;
        }
        out.push(byte_val);
        if value == 0 {
            break;
        }
    }
}

/// Decodes a WebAssembly function body instruction-by-instruction and reports whether it references any function index in `targets`.
///
/// # Arguments
///
/// - `&[u8]` - Raw WebAssembly function body bytes (local declarations followed by expression bytecode).
/// - `&HashSet<u32>` - Target function indices (e.g. dead `__wbindgen_*` imports).
///
/// # Returns
///
/// - `bool` - `true` only when an actual `call`, `return_call`, or `ref.func` instruction targets `targets`.
pub(crate) fn wasm_body_calls_any_func(body: &[u8], targets: &HashSet<u32>) -> bool {
    let mut pos: usize = 0;
    let Some(local_groups) = read_wasm_leb_u32(body, &mut pos) else {
        return false;
    };
    for _ in 0..local_groups {
        if read_wasm_leb_u32(body, &mut pos).is_none() || pos >= body.len() {
            return false;
        }
        pos += 1;
    }
    while let Some(&op) = body.get(pos) {
        pos += 1;
        match op {
            0x02..=0x04 => {
                let Some(&bt) = body.get(pos) else {
                    return false;
                };
                if [0x40, 0x7f, 0x7e, 0x7d, 0x7c, 0x7b, 0x70, 0x6f].contains(&bt) {
                    pos += 1;
                } else if !skip_wasm_sleb(body, &mut pos) {
                    return false;
                }
            }
            0x0c..=0x0d | 0x3f..=0x40 => {
                if read_wasm_leb_u32(body, &mut pos).is_none() {
                    return false;
                }
            }
            0x20..=0x26 => {
                if read_wasm_leb_u32(body, &mut pos).is_none() {
                    return false;
                }
            }
            0x0e => {
                let Some(cnt) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                for _ in 0..=cnt {
                    if read_wasm_leb_u32(body, &mut pos).is_none() {
                        return false;
                    }
                }
            }
            0x10 | 0x12 | 0xd2 => {
                let Some(func_idx) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                if targets.contains(&func_idx) {
                    return true;
                }
            }
            0x11 | 0x13 => {
                if read_wasm_leb_u32(body, &mut pos).is_none()
                    || read_wasm_leb_u32(body, &mut pos).is_none()
                {
                    return false;
                }
            }
            0x28..=0x3e => {
                if read_wasm_leb_u32(body, &mut pos).is_none()
                    || read_wasm_leb_u32(body, &mut pos).is_none()
                {
                    return false;
                }
            }
            0x1c => {
                let Some(cnt) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                pos = pos.saturating_add(cnt as usize);
            }
            0x41 | 0x42 => {
                if !skip_wasm_sleb(body, &mut pos) {
                    return false;
                }
            }
            0x43 => pos = pos.saturating_add(4),
            0x44 => pos = pos.saturating_add(8),
            0xd0 => pos = pos.saturating_add(1),
            0xfc => {
                let Some(sub) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                if [8, 10, 12, 14].contains(&sub) {
                    if read_wasm_leb_u32(body, &mut pos).is_none()
                        || read_wasm_leb_u32(body, &mut pos).is_none()
                    {
                        return false;
                    }
                } else if [9, 11, 13, 15, 16, 17].contains(&sub)
                    && read_wasm_leb_u32(body, &mut pos).is_none()
                {
                    return false;
                }
            }
            0xfd => {
                let Some(sub) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                if sub <= 11 || (0x54..=0x5d).contains(&sub) {
                    if read_wasm_leb_u32(body, &mut pos).is_none()
                        || read_wasm_leb_u32(body, &mut pos).is_none()
                    {
                        return false;
                    }
                    if (0x54..=0x5b).contains(&sub) {
                        pos = pos.saturating_add(1);
                    }
                } else if sub == 12 || sub == 13 {
                    pos = pos.saturating_add(16);
                } else if (0x15..=0x22).contains(&sub) {
                    pos = pos.saturating_add(1);
                }
            }
            0xfe => {
                let Some(sub) = read_wasm_leb_u32(body, &mut pos) else {
                    return false;
                };
                if sub == 3 {
                    pos = pos.saturating_add(1);
                } else if read_wasm_leb_u32(body, &mut pos).is_none()
                    || read_wasm_leb_u32(body, &mut pos).is_none()
                {
                    return false;
                }
            }
            _ => {}
        }
    }
    false
}

/// Filters a guest `.wasm` Export section to retain only `memory` and `euv_app_*` ABI v2 exports, removing dead `wasm-bindgen` exports.
///
/// # Arguments
///
/// - `&[u8]` - Raw compiled guest `.wasm` bytes.
///
/// # Returns
///
/// - `(Vec<u8>, bool)` - Sanitized `.wasm` bytes and `true` when at least one non-ABI export was stripped.
pub(crate) fn strip_non_abi_guest_wasm_exports(wasm_bytes: &[u8]) -> (Vec<u8>, bool) {
    if wasm_bytes.len() < GUEST_WASM_MAGIC_HEADER.len()
        || wasm_bytes[..GUEST_WASM_MAGIC_HEADER.len()] != GUEST_WASM_MAGIC_HEADER
    {
        return (wasm_bytes.to_vec(), false);
    }
    let mut out: Vec<u8> = Vec::with_capacity(wasm_bytes.len());
    out.extend_from_slice(&GUEST_WASM_MAGIC_HEADER);
    let mut pos: usize = GUEST_WASM_MAGIC_HEADER.len();
    let mut stripped_any: bool = false;
    while pos < wasm_bytes.len() {
        let section_id: u8 = wasm_bytes[pos];
        pos += 1;
        let Some(section_len) = read_wasm_leb_u32(wasm_bytes, &mut pos) else {
            return (wasm_bytes.to_vec(), false);
        };
        let end: usize = pos.saturating_add(section_len as usize);
        if end > wasm_bytes.len() {
            return (wasm_bytes.to_vec(), false);
        }
        let payload: &[u8] = &wasm_bytes[pos..end];
        pos = end;
        if section_id == GUEST_WASM_SECTION_EXPORT {
            let mut cursor: usize = 0;
            let Some(export_count) = read_wasm_leb_u32(payload, &mut cursor) else {
                return (wasm_bytes.to_vec(), false);
            };
            let mut kept_entries: Vec<&[u8]> = Vec::with_capacity(export_count as usize);
            for _ in 0..export_count {
                let entry_start: usize = cursor;
                let Some(name_len) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                let name_end: usize = cursor.saturating_add(name_len as usize);
                if name_end >= payload.len() {
                    return (wasm_bytes.to_vec(), false);
                }
                let name_str: &str = from_utf8(&payload[cursor..name_end]).unwrap_or("");
                cursor = name_end + 1;
                if read_wasm_leb_u32(payload, &mut cursor).is_none() {
                    return (wasm_bytes.to_vec(), false);
                }
                if name_str == GUEST_EXPORT_MEMORY || name_str.starts_with(GUEST_WASM_EXPORT_PREFIX)
                {
                    kept_entries.push(&payload[entry_start..cursor]);
                } else {
                    stripped_any = true;
                }
            }
            let mut new_payload: Vec<u8> = Vec::with_capacity(payload.len());
            push_wasm_leb_u32(&mut new_payload, kept_entries.len() as u32);
            for entry in kept_entries.into_iter() {
                new_payload.extend_from_slice(entry);
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else {
            out.push(section_id);
            push_wasm_leb_u32(&mut out, payload.len() as u32);
            out.extend_from_slice(payload);
        }
    }
    if stripped_any {
        (out, true)
    } else {
        (wasm_bytes.to_vec(), false)
    }
}

/// Replaces non-exported internal functions that directly reference dead `__wbindgen_*` imports with `unreachable` so `wasm-opt` can eliminate the dead imports.
///
/// # Arguments
///
/// - `&[u8]` - Guest `.wasm` binary bytes after export filtering and initial DCE.
///
/// # Returns
///
/// - `(Vec<u8>, bool)` - Updated `.wasm` bytes and `true` when at least one dead `__wbindgen_*` caller was neutralized.
pub(crate) fn stub_dead_wasm_bindgen_callers(wasm_bytes: &[u8]) -> (Vec<u8>, bool) {
    if wasm_bytes.len() < GUEST_WASM_MAGIC_HEADER.len()
        || wasm_bytes[..GUEST_WASM_MAGIC_HEADER.len()] != GUEST_WASM_MAGIC_HEADER
    {
        return (wasm_bytes.to_vec(), false);
    }
    let mut pos: usize = GUEST_WASM_MAGIC_HEADER.len();
    let mut sections: Vec<(u8, &[u8])> = Vec::new();
    let mut dead_func_imports: HashSet<u32> = HashSet::new();
    let mut total_func_imports: u32 = 0;
    let mut exported_funcs: HashSet<u32> = HashSet::new();
    while pos < wasm_bytes.len() {
        let section_id: u8 = wasm_bytes[pos];
        pos += 1;
        let Some(section_len) = read_wasm_leb_u32(wasm_bytes, &mut pos) else {
            return (wasm_bytes.to_vec(), false);
        };
        let end: usize = pos.saturating_add(section_len as usize);
        if end > wasm_bytes.len() {
            return (wasm_bytes.to_vec(), false);
        }
        let payload: &[u8] = &wasm_bytes[pos..end];
        pos = end;
        sections.push((section_id, payload));
        if section_id == GUEST_WASM_SECTION_IMPORT {
            let mut cursor: usize = 0;
            let Some(import_count) = read_wasm_leb_u32(payload, &mut cursor) else {
                return (wasm_bytes.to_vec(), false);
            };
            for _ in 0..import_count {
                let Some(mod_len) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                let mod_end: usize = cursor.saturating_add(mod_len as usize);
                if mod_end > payload.len() {
                    return (wasm_bytes.to_vec(), false);
                }
                let mod_str: &str = from_utf8(&payload[cursor..mod_end]).unwrap_or("");
                cursor = mod_end;
                let Some(name_len) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                cursor = cursor.saturating_add(name_len as usize);
                let Some(&kind) = payload.get(cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                cursor += 1;
                match kind {
                    0 => {
                        if read_wasm_leb_u32(payload, &mut cursor).is_none() {
                            return (wasm_bytes.to_vec(), false);
                        }
                        if mod_str.starts_with(GUEST_WASM_DEAD_BINDGEN_MODULE_PREFIX) {
                            let _: bool = dead_func_imports.insert(total_func_imports);
                        }
                        total_func_imports = total_func_imports.saturating_add(1);
                    }
                    1 => {
                        cursor = cursor.saturating_add(1);
                        let Some(flags) = read_wasm_leb_u32(payload, &mut cursor) else {
                            return (wasm_bytes.to_vec(), false);
                        };
                        if read_wasm_leb_u32(payload, &mut cursor).is_none() {
                            return (wasm_bytes.to_vec(), false);
                        }
                        if (flags & 1) != 0 && read_wasm_leb_u32(payload, &mut cursor).is_none() {
                            return (wasm_bytes.to_vec(), false);
                        }
                    }
                    2 => {
                        let Some(flags) = read_wasm_leb_u32(payload, &mut cursor) else {
                            return (wasm_bytes.to_vec(), false);
                        };
                        if read_wasm_leb_u32(payload, &mut cursor).is_none() {
                            return (wasm_bytes.to_vec(), false);
                        }
                        if (flags & 1) != 0 && read_wasm_leb_u32(payload, &mut cursor).is_none() {
                            return (wasm_bytes.to_vec(), false);
                        }
                    }
                    3 => {
                        cursor = cursor.saturating_add(2);
                    }
                    _ => return (wasm_bytes.to_vec(), false),
                }
            }
        } else if section_id == GUEST_WASM_SECTION_EXPORT {
            let mut cursor: usize = 0;
            let Some(export_count) = read_wasm_leb_u32(payload, &mut cursor) else {
                return (wasm_bytes.to_vec(), false);
            };
            for _ in 0..export_count {
                let Some(name_len) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                cursor = cursor.saturating_add(name_len as usize);
                let Some(&kind) = payload.get(cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                cursor += 1;
                let Some(idx) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                if kind == 0 {
                    let _: bool = exported_funcs.insert(idx);
                }
            }
        }
    }
    if dead_func_imports.is_empty() {
        return (wasm_bytes.to_vec(), false);
    }
    let mut out: Vec<u8> = Vec::with_capacity(wasm_bytes.len());
    out.extend_from_slice(&GUEST_WASM_MAGIC_HEADER);
    let mut stubbed_any: bool = false;
    for (section_id, payload) in sections.into_iter() {
        if section_id == GUEST_WASM_SECTION_CODE {
            let mut cursor: usize = 0;
            let Some(body_count) = read_wasm_leb_u32(payload, &mut cursor) else {
                return (wasm_bytes.to_vec(), false);
            };
            let mut new_payload: Vec<u8> = Vec::with_capacity(payload.len());
            push_wasm_leb_u32(&mut new_payload, body_count);
            for local_idx in 0..body_count {
                let Some(body_len) = read_wasm_leb_u32(payload, &mut cursor) else {
                    return (wasm_bytes.to_vec(), false);
                };
                let body_end: usize = cursor.saturating_add(body_len as usize);
                if body_end > payload.len() {
                    return (wasm_bytes.to_vec(), false);
                }
                let body: &[u8] = &payload[cursor..body_end];
                cursor = body_end;
                let func_idx: u32 = total_func_imports.saturating_add(local_idx);
                if !exported_funcs.contains(&func_idx)
                    && wasm_body_calls_any_func(body, &dead_func_imports)
                {
                    stubbed_any = true;
                    push_wasm_leb_u32(&mut new_payload, GUEST_WASM_UNREACHABLE_BODY.len() as u32);
                    new_payload.extend_from_slice(&GUEST_WASM_UNREACHABLE_BODY);
                } else {
                    push_wasm_leb_u32(&mut new_payload, body.len() as u32);
                    new_payload.extend_from_slice(body);
                }
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else {
            out.push(section_id);
            push_wasm_leb_u32(&mut out, payload.len() as u32);
            out.extend_from_slice(payload);
        }
    }
    if stubbed_any {
        (out, true)
    } else {
        (wasm_bytes.to_vec(), false)
    }
}

/// Copies a WebAssembly expression up to its matching `end` (`0x0b`) while remapping `call`, `return_call`, and `ref.func` function indices via `func_map`.
///
/// # Arguments
///
/// - `&[u8]` - Source WebAssembly binary slice containing the expression.
/// - `&mut usize` - Mutable cursor starting at the first opcode of the expression.
/// - `&[u32]` - Total old-to-new function index remap table.
/// - `&mut Vec<u8>` - Destination buffer receiving the remapped expression bytes.
///
/// # Returns
///
/// - `Option<()>` - `Some(())` when the expression terminated cleanly at its matching `0x0b` opcode.
fn remap_wasm_expr_funcs(
    bytes: &[u8],
    pos: &mut usize,
    func_map: &[u32],
    out: &mut Vec<u8>,
) -> Option<()> {
    let mut depth: usize = 0;
    while let Some(&op) = bytes.get(*pos) {
        let instr_start: usize = *pos;
        *pos += 1;
        if op == 0x0b {
            out.push(0x0b);
            if depth == 0 {
                return Some(());
            }
            depth -= 1;
            continue;
        }
        if op == 0x10 || op == 0x12 || op == 0xd2 {
            let old_idx: u32 = read_wasm_leb_u32(bytes, pos)?;
            let new_idx: u32 = *func_map.get(old_idx as usize)?;
            out.push(op);
            push_wasm_leb_u32(out, new_idx);
            continue;
        }
        match op {
            0x02..=0x04 => {
                depth = depth.saturating_add(1);
                let bt: u8 = *bytes.get(*pos)?;
                if [0x40, 0x7f, 0x7e, 0x7d, 0x7c, 0x7b, 0x70, 0x6f].contains(&bt) {
                    *pos += 1;
                } else if !skip_wasm_sleb(bytes, pos) {
                    return None;
                }
            }
            0x0c..=0x0d | 0x3f..=0x40 => {
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
            }
            0x20..=0x26 => {
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
            }
            0x0e => {
                let cnt: u32 = read_wasm_leb_u32(bytes, pos)?;
                for _ in 0..=cnt {
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                }
            }
            0x11 | 0x13 => {
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
            }
            0x28..=0x3e => {
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                let _: u32 = read_wasm_leb_u32(bytes, pos)?;
            }
            0x1c => {
                let cnt: u32 = read_wasm_leb_u32(bytes, pos)?;
                *pos = pos.saturating_add(cnt as usize);
            }
            0x41 | 0x42 => {
                if !skip_wasm_sleb(bytes, pos) {
                    return None;
                }
            }
            0xd0 => {
                if !skip_wasm_sleb(bytes, pos) {
                    return None;
                }
            }
            0x43 => *pos = pos.saturating_add(4),
            0x44 => *pos = pos.saturating_add(8),
            0xfc => {
                let sub: u32 = read_wasm_leb_u32(bytes, pos)?;
                if [8, 10, 12, 14].contains(&sub) {
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                } else if [9, 11, 13, 15, 16, 17].contains(&sub) {
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                }
            }
            0xfd => {
                let sub: u32 = read_wasm_leb_u32(bytes, pos)?;
                if sub <= 11 || (0x54..=0x5d).contains(&sub) {
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                    if (0x54..=0x5b).contains(&sub) {
                        *pos = pos.saturating_add(1);
                    }
                } else if sub == 12 || sub == 13 {
                    *pos = pos.saturating_add(16);
                } else if (0x15..=0x22).contains(&sub) {
                    *pos = pos.saturating_add(1);
                }
            }
            0xfe => {
                let sub: u32 = read_wasm_leb_u32(bytes, pos)?;
                if sub == 3 {
                    *pos = pos.saturating_add(1);
                } else {
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                    let _: u32 = read_wasm_leb_u32(bytes, pos)?;
                }
            }
            _ => {}
        }
        if *pos > bytes.len() {
            return None;
        }
        out.extend_from_slice(&bytes[instr_start..*pos]);
    }
    None
}

/// Remaps all function indices and `ref.func` expressions inside a WebAssembly Element section payload.
///
/// # Arguments
///
/// - `&[u8]` - Raw Element section payload bytes.
/// - `&[u32]` - Total old-to-new function index remap table.
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Rewritten Element section payload, or `None` if malformed.
fn remap_wasm_elem_section(payload: &[u8], func_map: &[u32]) -> Option<Vec<u8>> {
    let mut cursor: usize = 0;
    let seg_count: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
    let mut out: Vec<u8> = Vec::with_capacity(payload.len());
    push_wasm_leb_u32(&mut out, seg_count);
    for _ in 0..seg_count {
        let flags: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
        if flags > 7 {
            return None;
        }
        push_wasm_leb_u32(&mut out, flags);
        if (flags & 1) == 0 {
            if (flags & 2) != 0 {
                let table_idx: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                push_wasm_leb_u32(&mut out, table_idx);
            }
            remap_wasm_expr_funcs(payload, &mut cursor, func_map, &mut out)?;
        }
        if (flags & 3) != 0 {
            let kind_byte: u8 = *payload.get(cursor)?;
            cursor += 1;
            out.push(kind_byte);
        }
        let item_count: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
        push_wasm_leb_u32(&mut out, item_count);
        if (flags & 4) == 0 {
            for _ in 0..item_count {
                let old_idx: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                let new_idx: u32 = *func_map.get(old_idx as usize)?;
                push_wasm_leb_u32(&mut out, new_idx);
            }
        } else {
            for _ in 0..item_count {
                remap_wasm_expr_funcs(payload, &mut cursor, func_map, &mut out)?;
            }
        }
    }
    Some(out)
}

/// Attempts to convert dead `__wbindgen_*` function imports into appended trapping local functions and remap all WebAssembly function indices.
///
/// # Arguments
///
/// - `&[u8]` - Guest `.wasm` binary bytes after export stripping and dead caller stubbing.
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Rewritten `.wasm` bytes when at least one dead `__wbindgen_*` import was internalized, or `None` when unchanged or malformed.
fn try_internalize_dead_wasm_bindgen_imports(wasm_bytes: &[u8]) -> Option<Vec<u8>> {
    if wasm_bytes.len() < GUEST_WASM_MAGIC_HEADER.len()
        || wasm_bytes[..GUEST_WASM_MAGIC_HEADER.len()] != GUEST_WASM_MAGIC_HEADER
    {
        return None;
    }
    let mut pos: usize = GUEST_WASM_MAGIC_HEADER.len();
    let mut sections: Vec<(u8, &[u8])> = Vec::new();
    let mut kept_imports: Vec<&[u8]> = Vec::new();
    let mut dead_func_imports: Vec<(u32, u32)> = Vec::new();
    let mut kept_func_import_old: Vec<u32> = Vec::new();
    let mut total_func_imports: u32 = 0;
    let mut defined_func_count: Option<u32> = None;
    let mut has_code_section: bool = false;
    while pos < wasm_bytes.len() {
        let section_id: u8 = wasm_bytes[pos];
        pos += 1;
        let section_len: u32 = read_wasm_leb_u32(wasm_bytes, &mut pos)?;
        let end: usize = pos.saturating_add(section_len as usize);
        let payload: &[u8] = wasm_bytes.get(pos..end)?;
        pos = end;
        sections.push((section_id, payload));
        if section_id == GUEST_WASM_SECTION_IMPORT {
            let mut cursor: usize = 0;
            let import_count: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            for _ in 0..import_count {
                let entry_start: usize = cursor;
                let mod_len: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                let mod_end: usize = cursor.saturating_add(mod_len as usize);
                let mod_str: &str = from_utf8(payload.get(cursor..mod_end)?).unwrap_or("");
                cursor = mod_end;
                let name_len: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                cursor = cursor.saturating_add(name_len as usize);
                let kind: u8 = *payload.get(cursor)?;
                cursor += 1;
                match kind {
                    0 => {
                        let type_idx: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                        if mod_str.starts_with(GUEST_WASM_DEAD_BINDGEN_MODULE_PREFIX) {
                            dead_func_imports.push((total_func_imports, type_idx));
                        } else {
                            kept_func_import_old.push(total_func_imports);
                            kept_imports.push(&payload[entry_start..cursor]);
                        }
                        total_func_imports = total_func_imports.saturating_add(1);
                    }
                    1 | 2 => {
                        if kind == 1 {
                            cursor = cursor.saturating_add(1);
                        }
                        let flags: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                        let _: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                        if (flags & 1) != 0 {
                            let _: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                        }
                        kept_imports.push(payload.get(entry_start..cursor)?);
                    }
                    3 => {
                        cursor = cursor.saturating_add(2);
                        kept_imports.push(payload.get(entry_start..cursor)?);
                    }
                    _ => return None,
                }
            }
        } else if section_id == GUEST_WASM_SECTION_FUNCTION {
            let mut cursor: usize = 0;
            defined_func_count = read_wasm_leb_u32(payload, &mut cursor);
        } else if section_id == GUEST_WASM_SECTION_CODE {
            has_code_section = true;
        }
    }
    let def_count: u32 = defined_func_count?;
    if dead_func_imports.is_empty() || !has_code_section {
        return None;
    }
    let total_funcs: usize = (total_func_imports as usize).saturating_add(def_count as usize);
    let mut func_map: Vec<u32> = vec![0; total_funcs];
    let kept_imp_count: u32 = kept_func_import_old.len() as u32;
    for (new_rank, &old_idx) in kept_func_import_old.iter().enumerate() {
        func_map[old_idx as usize] = new_rank as u32;
    }
    for local_idx in 0..def_count {
        let old_idx: u32 = total_func_imports.saturating_add(local_idx);
        func_map[old_idx as usize] = kept_imp_count.saturating_add(local_idx);
    }
    let dead_base: u32 = kept_imp_count.saturating_add(def_count);
    for (dead_rank, &(old_idx, _)) in dead_func_imports.iter().enumerate() {
        func_map[old_idx as usize] = dead_base.saturating_add(dead_rank as u32);
    }
    let mut out: Vec<u8> = Vec::with_capacity(wasm_bytes.len());
    out.extend_from_slice(&GUEST_WASM_MAGIC_HEADER);
    for (section_id, payload) in sections.into_iter() {
        if section_id == GUEST_WASM_SECTION_CUSTOM {
            let mut cursor: usize = 0;
            let custom_name: &str = read_wasm_leb_u32(payload, &mut cursor)
                .and_then(|len: u32| payload.get(cursor..cursor.saturating_add(len as usize)))
                .and_then(|raw: &[u8]| from_utf8(raw).ok())
                .unwrap_or("");
            if custom_name == GUEST_WASM_CUSTOM_NAME
                || custom_name == GUEST_WASM_CUSTOM_BINDGEN_UNSTABLE
            {
                continue;
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, payload.len() as u32);
            out.extend_from_slice(payload);
        } else if section_id == GUEST_WASM_SECTION_IMPORT {
            let mut new_payload: Vec<u8> = Vec::with_capacity(payload.len());
            push_wasm_leb_u32(&mut new_payload, kept_imports.len() as u32);
            for entry in kept_imports.iter() {
                new_payload.extend_from_slice(entry);
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_FUNCTION {
            let mut cursor: usize = 0;
            let old_cnt: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            let mut new_payload: Vec<u8> =
                Vec::with_capacity(payload.len().saturating_add(dead_func_imports.len() * 5));
            push_wasm_leb_u32(
                &mut new_payload,
                old_cnt.saturating_add(dead_func_imports.len() as u32),
            );
            new_payload.extend_from_slice(&payload[cursor..]);
            for &(_, type_idx) in dead_func_imports.iter() {
                push_wasm_leb_u32(&mut new_payload, type_idx);
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_GLOBAL {
            let mut cursor: usize = 0;
            let glob_cnt: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            let mut new_payload: Vec<u8> = Vec::with_capacity(payload.len());
            push_wasm_leb_u32(&mut new_payload, glob_cnt);
            for _ in 0..glob_cnt {
                new_payload.extend_from_slice(payload.get(cursor..cursor + 2)?);
                cursor += 2;
                remap_wasm_expr_funcs(payload, &mut cursor, &func_map, &mut new_payload)?;
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_EXPORT {
            let mut cursor: usize = 0;
            let exp_cnt: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            let mut new_payload: Vec<u8> = Vec::with_capacity(payload.len());
            push_wasm_leb_u32(&mut new_payload, exp_cnt);
            for _ in 0..exp_cnt {
                let entry_start: usize = cursor;
                let name_len: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                cursor = cursor.saturating_add(name_len as usize);
                let kind: u8 = *payload.get(cursor)?;
                cursor += 1;
                new_payload.extend_from_slice(&payload[entry_start..cursor]);
                let idx: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                let mapped: u32 = if kind == 0 {
                    *func_map.get(idx as usize)?
                } else {
                    idx
                };
                push_wasm_leb_u32(&mut new_payload, mapped);
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_START {
            let mut cursor: usize = 0;
            let start_idx: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            let mapped: u32 = *func_map.get(start_idx as usize)?;
            let mut new_payload: Vec<u8> = Vec::with_capacity(5);
            push_wasm_leb_u32(&mut new_payload, mapped);
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_ELEMENT {
            let new_payload: Vec<u8> = remap_wasm_elem_section(payload, &func_map)?;
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else if section_id == GUEST_WASM_SECTION_CODE {
            let mut cursor: usize = 0;
            let body_cnt: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
            let mut new_payload: Vec<u8> =
                Vec::with_capacity(payload.len().saturating_add(dead_func_imports.len() * 8));
            push_wasm_leb_u32(
                &mut new_payload,
                body_cnt.saturating_add(dead_func_imports.len() as u32),
            );
            for _ in 0..body_cnt {
                let body_len: u32 = read_wasm_leb_u32(payload, &mut cursor)?;
                let body_end: usize = cursor.saturating_add(body_len as usize);
                let body: &[u8] = payload.get(cursor..body_end)?;
                cursor = body_end;
                let mut bpos: usize = 0;
                let local_groups: u32 = read_wasm_leb_u32(body, &mut bpos)?;
                for _ in 0..local_groups {
                    let _: u32 = read_wasm_leb_u32(body, &mut bpos)?;
                    let _: u8 = *body.get(bpos)?;
                    bpos += 1;
                }
                let mut new_body: Vec<u8> = Vec::with_capacity(body.len());
                new_body.extend_from_slice(&body[..bpos]);
                remap_wasm_expr_funcs(body, &mut bpos, &func_map, &mut new_body)?;
                if bpos != body.len() {
                    return None;
                }
                push_wasm_leb_u32(&mut new_payload, new_body.len() as u32);
                new_payload.extend_from_slice(&new_body);
            }
            for _ in 0..dead_func_imports.len() {
                push_wasm_leb_u32(&mut new_payload, GUEST_WASM_UNREACHABLE_BODY.len() as u32);
                new_payload.extend_from_slice(&GUEST_WASM_UNREACHABLE_BODY);
            }
            out.push(section_id);
            push_wasm_leb_u32(&mut out, new_payload.len() as u32);
            out.extend_from_slice(&new_payload);
        } else {
            out.push(section_id);
            push_wasm_leb_u32(&mut out, payload.len() as u32);
            out.extend_from_slice(payload);
        }
    }
    Some(out)
}

/// Converts dead `__wbindgen_*` function imports into appended trapping local functions and remaps all WebAssembly function indices in pure Rust so guest bundles pass ABI v2 verification even without `wasm-opt`.
///
/// # Arguments
///
/// - `&[u8]` - Guest `.wasm` binary bytes after export stripping and dead caller stubbing.
///
/// # Returns
///
/// - `(Vec<u8>, bool)` - Sanitized `.wasm` bytes and `true` when at least one dead `__wbindgen_*` import was internalized.
pub(crate) fn internalize_dead_wasm_bindgen_imports(wasm_bytes: &[u8]) -> (Vec<u8>, bool) {
    match try_internalize_dead_wasm_bindgen_imports(wasm_bytes) {
        Some(rewritten) => (rewritten, true),
        None => (wasm_bytes.to_vec(), false),
    }
}

/// Runs binaryen `wasm-opt` dead-code elimination (and optional `-Oz` size optimization) on a guest `.wasm` file atomically.
///
/// # Arguments
///
/// - `&Path` - Target `.wasm` binary path to update in place.
/// - `&Path` - Temporary output file path used for atomic rename.
/// - `bool` - When `true`, enables `-Oz` size optimization in addition to dead-module-element removal.
///
/// # Returns
///
/// - `bool` - `true` when `wasm-opt` succeeded and replaced `wasm_path`.
fn run_guest_wasm_opt_dce(wasm_path: &Path, opt_tmp_path: &Path, optimize_size: bool) -> bool {
    let mut cmd: Command = Command::new(BIN_WASM_OPT);
    let _: &mut Command = cmd.args(GUEST_WASM_OPT_DCE_FLAGS);
    if optimize_size {
        let _: &mut Command = cmd.arg(GUEST_WASM_OPT_ARG_OZ);
    }
    let status: io::Result<ExitStatus> = cmd
        .arg(wasm_path)
        .arg(GUEST_WASM_OPT_ARG_OUTPUT)
        .arg(opt_tmp_path)
        .status();
    if status
        .map(|code: ExitStatus| code.success())
        .unwrap_or(false)
        && fs::rename(opt_tmp_path, wasm_path).is_ok()
    {
        true
    } else {
        let _: io::Result<()> = fs::remove_file(opt_tmp_path);
        false
    }
}

/// Compiles (or loads via `input_wasm`), strips dead `wasm-bindgen` exports/imports, optionally optimizes with `wasm-opt -Oz`, ABI-v2 verifies, and writes a Full-App Dynamic WASM bundle.
///
/// # Arguments
///
/// - `&GuestWasmBuildConfig` - Guest WASM build and verification configuration.
///
/// # Returns
///
/// - `io::Result<GuestWasmBuildReport>` - Verified artifact report including SHA-256, ABI version, and optional `.wasm.gz` metadata.
pub(crate) fn build_guest_wasm_app(
    config: &GuestWasmBuildConfig,
) -> io::Result<GuestWasmBuildReport> {
    let normalized_ver: String = config
        .get_version()
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();
    let cargo_args: Vec<String> = resolve_guest_wasm_cargo_args(config);
    let source_wasm: PathBuf = match config.try_get_input_wasm() {
        Some(existing) => existing.clone(),
        None => {
            let output: Output = Command::new(BIN_CARGO)
                .args(&cargo_args)
                .current_dir(config.get_manifest_dir())
                .output()?;
            if !output.status.success() {
                let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
                return Err(Error::other(format!(
                    "{GUEST_BUILD_ERR_CARGO_FAILED}: {stderr}"
                )));
            }
            locate_built_wasm_artifact(
                config.get_manifest_dir(),
                config.try_get_package().as_deref(),
                config.get_release(),
            )?
        }
    };
    let initial_bytes: Vec<u8> = fs::read(&source_wasm)?;
    let (stripped_bytes, _): (Vec<u8>, bool) = strip_non_abi_guest_wasm_exports(&initial_bytes);
    let (stubbed_bytes, _): (Vec<u8>, bool) = stub_dead_wasm_bindgen_callers(&stripped_bytes);
    let (sanitized_bytes, _): (Vec<u8>, bool) =
        internalize_dead_wasm_bindgen_imports(&stubbed_bytes);
    let out_path: PathBuf = match config.try_get_out_path() {
        Some(explicit) => explicit.clone(),
        None => {
            let file_name: String = config
                .try_get_package()
                .as_deref()
                .map(|pkg: &str| format!("{pkg}-guest.wasm"))
                .unwrap_or_else(|| GUEST_BUILD_DEFAULT_FILENAME.to_string());
            config
                .get_manifest_dir()
                .join(GUEST_BUILD_OUT_SUBDIR)
                .join(file_name)
        }
    };
    atomic_write_synced(&out_path, &sanitized_bytes)?;
    let mut final_bytes: Vec<u8> = sanitized_bytes;
    let mut wasm_opt_applied: bool = false;
    let optimize_size: bool = !config.get_skip_wasm_opt();
    let opt_tmp: PathBuf = PathBuf::from(format!(
        "{}{GUEST_BUILD_WASM_OPT_TMP_SUFFIX}",
        out_path.display()
    ));
    if optimize_size && run_guest_wasm_opt_dce(&out_path, &opt_tmp, true) {
        final_bytes = fs::read(&out_path)?;
        wasm_opt_applied = true;
    }
    let (abi_version, sha256, verified_exports): (u32, String, Vec<String>) =
        validate_guest_wasm_bytes(&final_bytes, &normalized_ver)?;
    let (gzip_path, gzip_byte_length, gzip_sha256): (
        Option<String>,
        Option<usize>,
        Option<String>,
    ) = if config.get_emit_gzip() {
        let gz_bytes: Vec<u8> = gzip_compress(&final_bytes);
        let gz_out: PathBuf =
            PathBuf::from(format!("{}{GUEST_BUILD_GZ_SUFFIX}", out_path.display()));
        atomic_write_synced(&gz_out, &gz_bytes)?;
        let gz_sha: String = DynamicCrypto::sha256_hex(&gz_bytes);
        (
            Some(gz_out.to_string_lossy().into_owned()),
            Some(gz_bytes.len()),
            Some(gz_sha),
        )
    } else {
        (None, None, None)
    };
    let mut report: GuestWasmBuildReport = GuestWasmBuildReport::default();
    let scope_label: String = if config.get_scope().trim().is_empty() {
        UPDATE_SCOPE_APP.to_string()
    } else {
        config.get_scope().clone()
    };
    let _: &mut GuestWasmBuildReport = report
        .set_out_path(out_path.to_string_lossy().into_owned())
        .set_gzip_path(gzip_path)
        .set_version(normalized_ver)
        .set_scope(scope_label)
        .set_abi_version(abi_version)
        .set_byte_length(final_bytes.len())
        .set_gzip_byte_length(gzip_byte_length)
        .set_sha256(sha256)
        .set_gzip_sha256(gzip_sha256)
        .set_wasm_opt_applied(wasm_opt_applied)
        .set_verified_exports(verified_exports)
        .set_cargo_args(cargo_args);
    Ok(report)
}

/// Resolves raw artifact bytes for `euv update push` from either `--file` or inline `--title` / `--body` / `--wasm-widget`.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional path to a `.json` or `.wasm` artifact file.
/// - `Option<&str>` - Optional inline card title.
/// - `Option<&str>` - Optional inline card body text.
/// - `bool` - Whether to generate a `.wasm` binary when using `--title`.
/// - `Option<&str>` - Optional RGB hex accent string (e.g. `"0x16A34A"` or `"16A34A"`).
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Raw artifact bytes ready for `publish_artifact_direct`.
fn resolve_push_artifact_bytes(
    file: Option<&Path>,
    title: Option<&str>,
    body: Option<&str>,
    wasm_widget: bool,
    accent_hex: Option<&str>,
) -> io::Result<Vec<u8>> {
    if let Some(path) = file {
        return fs::read(path);
    }
    let Some(title_text) = title.map(str::trim).filter(|t: &&str| !t.is_empty()) else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            ERR_PUSH_SOURCE_REQUIRED,
        ));
    };
    let accent_rgb: u32 = accent_hex
        .map(str::trim)
        .filter(|h: &&str| !h.is_empty())
        .and_then(|h: &str| {
            let clean: &str = h
                .strip_prefix("0x")
                .or_else(|| h.strip_prefix("0X"))
                .or_else(|| h.strip_prefix('#'))
                .unwrap_or(h);
            u32::from_str_radix(clean, 16).ok()
        })
        .unwrap_or(DEFAULT_UPDATE_ACCENT_RGB);
    if wasm_widget {
        return Ok(WasmSandboxConfig::build_partial_widget_wasm(
            title_text, 1, accent_rgb,
        ));
    }
    let body_text: &str = body
        .map(str::trim)
        .filter(|b: &&str| !b.is_empty())
        .unwrap_or(DEFAULT_PUSH_INLINE_BODY);
    let mut card_style: DynamicStyleSpec = DynamicStyleSpec::default();
    let _: &mut DynamicStyleSpec = card_style
        .set_padding(Some(14.0))
        .set_gap(Some(8.0))
        .set_radius(Some(10.0))
        .set_background_hex(Some(accent_rgb));
    let mut title_style: DynamicStyleSpec = DynamicStyleSpec::default();
    let _: &mut DynamicStyleSpec = title_style
        .set_font_size(Some(15.0))
        .set_color_hex(Some(0xFFFFFF));
    let mut body_style: DynamicStyleSpec = DynamicStyleSpec::default();
    let _: &mut DynamicStyleSpec = body_style
        .set_font_size(Some(13.0))
        .set_color_hex(Some(0xF8FAFC));
    let mut title_node: DynamicNodeSpec = DynamicNodeSpec::text(title_text.to_string());
    let _: &mut DynamicNodeSpec = title_node.set_style(title_style);
    let mut body_node: DynamicNodeSpec = DynamicNodeSpec::text(body_text.to_string());
    let _: &mut DynamicNodeSpec = body_node.set_style(body_style);
    let mut card_node: DynamicNodeSpec =
        DynamicNodeSpec::column().child(title_node).child(body_node);
    let _: &mut DynamicNodeSpec = card_node.set_style(card_style);
    to_string_pretty(&card_node)
        .map(String::into_bytes)
        .map_err(|err: serde_json::Error| Error::other(err.to_string()))
}

/// Resolves an offline signing secret from an explicit CLI flag or named environment variable.
///
/// # Arguments
///
/// - `Option<&str>` - Direct `--signing-key` value if provided.
/// - `&str` - Environment variable name fallback.
///
/// # Returns
///
/// - `io::Result<String>` - Non-empty signing secret or `InvalidInput`.
fn resolve_signing_secret(explicit: Option<&str>, env_name: &str) -> io::Result<String> {
    if let Some(val) = explicit
        && !val.trim().is_empty()
    {
        return Ok(val.to_string());
    }
    match env::var(env_name) {
        Ok(val) if !val.trim().is_empty() => Ok(val),
        _ => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("missing signing secret: pass --signing-key or set {env_name}"),
        )),
    }
}

/// Maps a `TargetArg` to the corresponding `DevTargetArg` when running with `--watch`.
///
/// # Arguments
///
/// - `TargetArg` - Target platform argument.
///
/// # Returns
///
/// - `DevTargetArg` - Matching dev pipeline target.
#[must_use]
fn dev_target_for_run(target: TargetArg) -> DevTargetArg {
    match target {
        TargetArg::Web => DevTargetArg::Web,
        TargetArg::Tui => DevTargetArg::Tui,
        TargetArg::Cli => DevTargetArg::Cli,
        TargetArg::Harmony | TargetArg::HarmonyPc => DevTargetArg::Harmony,
        TargetArg::Wearos
        | TargetArg::Watchos
        | TargetArg::HarmonyWearable
        | TargetArg::Vela
        | TargetArg::VivoWatch
        | TargetArg::OppoWatch
        | TargetArg::Garmin
        | TargetArg::Zeppos
        | TargetArg::Wearable => DevTargetArg::Wearable,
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
        | TargetArg::HarmonyAtomic => DevTargetArg::Miniapp,
        TargetArg::Quickapp | TargetArg::QuickappAlliance | TargetArg::QuickappHuawei => {
            DevTargetArg::Quickapp
        }
        _ => DevTargetArg::Native,
    }
}

/// Resolves the default build output directory for a `DevTargetArg`.
///
/// # Arguments
///
/// - `DevTargetArg` - Dev server target.
///
/// # Returns
///
/// - `PathBuf` - Default output directory path.
#[must_use]
fn default_out_dir_for_dev(target: DevTargetArg) -> PathBuf {
    match target {
        DevTargetArg::Docs => PathBuf::from(DEFAULT_DOCS_OUT_DIR),
        DevTargetArg::Harmony => PathBuf::from(OUT_DIR_HARMONY),
        DevTargetArg::Wearable => PathBuf::from(OUT_DIR_WEARABLE),
        DevTargetArg::Miniapp => PathBuf::from(OUT_DIR_MINIAPP),
        DevTargetArg::Quickapp => PathBuf::from(OUT_DIR_QUICKAPP),
        DevTargetArg::Web | DevTargetArg::Native | DevTargetArg::Tui | DevTargetArg::Cli => {
            PathBuf::from(OUT_DIR_WEB)
        }
    }
}

/// Merges parent `euv docs` build arguments with subcommand `build`/`dev` arguments so child flags override parent flags without silent discard.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Flags parsed on the parent `euv docs` command.
/// - `&DocsBuildArgs` - Flags parsed on the `build` or `dev` subcommand.
///
/// # Returns
///
/// - `DocsBuildArgs` - Merged documentation build arguments.
#[must_use]
fn merge_docs_build_args(parent: &DocsBuildArgs, child: &DocsBuildArgs) -> DocsBuildArgs {
    DocsBuildArgs {
        src: child
            .try_get_src()
            .clone()
            .or_else(|| parent.try_get_src().clone()),
        out: child
            .try_get_out()
            .clone()
            .or_else(|| parent.try_get_out().clone()),
        title: child
            .try_get_title()
            .clone()
            .or_else(|| parent.try_get_title().clone()),
        base: child
            .try_get_base()
            .clone()
            .or_else(|| parent.try_get_base().clone()),
        wasm: parent.get_wasm() || child.get_wasm(),
        static_html: parent.get_static_html() || child.get_static_html(),
        locale: child
            .try_get_locale()
            .clone()
            .or_else(|| parent.try_get_locale().clone()),
        release: parent.get_release() || child.get_release(),
    }
}

/// Merges parent `euv docs` server bind arguments with subcommand `dev` arguments so child flags override parent flags without silent discard.
///
/// # Arguments
///
/// - `&ServerBindArgs` - Server flags parsed on the parent `euv docs` command.
/// - `&ServerBindArgs` - Server flags parsed on the `dev` subcommand.
///
/// # Returns
///
/// - `ServerBindArgs` - Merged dev server bind arguments.
#[must_use]
fn merge_server_bind_args(parent: &ServerBindArgs, child: &ServerBindArgs) -> ServerBindArgs {
    ServerBindArgs {
        host: child
            .try_get_host()
            .clone()
            .or_else(|| parent.try_get_host().clone()),
        port: child.get_port().or_else(|| parent.get_port()),
        poll_ms: child.get_poll_ms().or_else(|| parent.get_poll_ms()),
        once: parent.get_once() || child.get_once(),
    }
}

/// Resolves the effective dev server bind host from optional CLI arguments.
///
/// # Arguments
///
/// - `&ServerBindArgs` - Parsed server bind flags.
///
/// # Returns
///
/// - `String` - Effective bind host interface.
#[must_use]
fn resolve_server_host(server: &ServerBindArgs) -> String {
    server
        .try_get_host()
        .clone()
        .unwrap_or_else(|| DEFAULT_DEV_HOST.to_string())
}

/// Resolves the effective dev server bind TCP port from optional CLI arguments.
///
/// # Arguments
///
/// - `&ServerBindArgs` - Parsed server bind flags.
///
/// # Returns
///
/// - `u16` - Effective TCP bind port.
#[must_use]
fn resolve_server_port(server: &ServerBindArgs) -> u16 {
    server.get_port().unwrap_or(DEFAULT_DEV_PORT)
}

/// Resolves the effective dev server file-watcher polling interval from optional CLI arguments.
///
/// # Arguments
///
/// - `&ServerBindArgs` - Parsed server bind flags.
///
/// # Returns
///
/// - `u64` - Effective poll interval in milliseconds.
#[must_use]
fn resolve_server_poll_ms(server: &ServerBindArgs) -> u64 {
    server.get_poll_ms().unwrap_or(DEFAULT_DEV_POLL_MS)
}

/// Resolves a relative `[docs]` path from `euv.toml` against `project_root`.
///
/// # Arguments
///
/// - `&Path` - Directory containing `euv.toml`.
/// - `&Path` - Configured relative or absolute path.
///
/// # Returns
///
/// - `PathBuf` - Resolved filesystem path.
#[must_use]
fn resolve_docs_config_path(project_root: &Path, configured: &Path) -> PathBuf {
    if configured.is_absolute() {
        configured.to_path_buf()
    } else {
        project_root.join(configured)
    }
}

/// Resolves documentation build and dev settings with precedence: explicit CLI flag > `euv.toml` `[docs]` > default.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Parsed documentation CLI flags.
///
/// # Returns
///
/// - `io::Result<ResolvedDocsSettings>` - Effective documentation settings or config/I/O error.
fn resolve_docs_settings(args: &DocsBuildArgs) -> io::Result<ResolvedDocsSettings> {
    let probe_dir: PathBuf = match args.try_get_src() {
        Some(src_path) => src_path.clone(),
        None => env::current_dir()?,
    };
    let loaded: Option<LoadedEuvConfig> = load_euv_config(&probe_dir)?;
    let docs_cfg: Option<&EuvDocsConfig> = loaded
        .as_ref()
        .map(|entry: &LoadedEuvConfig| entry.get_config().get_docs());
    let project_root: Option<&Path> = loaded
        .as_ref()
        .map(|entry: &LoadedEuvConfig| entry.get_project_root().as_path());
    let explicit_is_project_root: bool = args
        .try_get_src()
        .as_deref()
        .is_some_and(|cli_src: &Path| cli_src.join(EUV_TOML_NAME).is_file());
    let src_dir: PathBuf = match args.try_get_src() {
        Some(cli_src) if !explicit_is_project_root => cli_src.clone(),
        _ => match (
            project_root,
            docs_cfg.and_then(|cfg: &EuvDocsConfig| cfg.try_get_src().as_deref()),
        ) {
            (Some(root_dir), Some(cfg_src)) => resolve_docs_config_path(root_dir, cfg_src),
            _ => probe_dir,
        },
    };
    let out_dir: PathBuf = match args.try_get_out() {
        Some(cli_out) => cli_out.clone(),
        None => match (
            project_root,
            docs_cfg.and_then(|cfg: &EuvDocsConfig| cfg.try_get_out().as_deref()),
        ) {
            (Some(root_dir), Some(cfg_out)) => resolve_docs_config_path(root_dir, cfg_out),
            _ => PathBuf::from(DEFAULT_DOCS_OUT_DIR),
        },
    };
    let title: Option<String> = args.try_get_title().clone().or_else(|| {
        docs_cfg
            .and_then(|cfg: &EuvDocsConfig| cfg.try_get_title().clone())
            .filter(|val: &String| !val.trim().is_empty())
    });
    let base_url: String = match args.try_get_base() {
        Some(cli_base) => cli_base.clone(),
        None => docs_cfg
            .and_then(|cfg: &EuvDocsConfig| cfg.try_get_base().clone())
            .unwrap_or_default(),
    };
    let config_prefers_wasm: bool = docs_cfg.is_some_and(EuvDocsConfig::get_wasm);
    let has_multilocale_frontmatter: bool = DocSiteConfig::load(&src_dir)
        .is_some_and(|site_cfg: DocSiteConfig| !site_cfg.get_locales().is_empty());
    let explicit_wasm: bool = args.get_wasm() || config_prefers_wasm;
    let wants_wasm_site: bool = explicit_wasm || has_multilocale_frontmatter;
    let use_wasm_site: bool = !args.get_static_html() && wants_wasm_site;
    Ok(ResolvedDocsSettings {
        src_dir,
        out_dir,
        title,
        base_url,
        use_wasm_site,
        static_html: args.get_static_html(),
        locale: args.try_get_locale().clone(),
        release: args.get_release(),
    })
}

/// Builds static or multi-locale WASM Markdown documentation from shared `DocsBuildArgs` and serializes the JSON report.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Source, output, title, base URL, and WASM CLI arguments.
///
/// # Returns
///
/// - `io::Result<String>` - JSON-serialized `GeneratedSiteReport` or I/O error.
fn run_docs_build_args(args: &DocsBuildArgs) -> io::Result<String> {
    let resolved: ResolvedDocsSettings = resolve_docs_settings(args)?;
    if resolved.get_use_wasm_site() {
        let report: GeneratedSiteReport = DocsBuildOptions::build_multilocale_wasm_site(
            resolved.get_src_dir(),
            resolved.get_out_dir(),
            resolved.get_release(),
            resolved.try_get_locale().as_deref(),
        )?;
        return serialize_json(&report);
    }
    let mut opts: DocsBuildOptions = DocsBuildOptions::default();
    let _: &mut DocsBuildOptions = opts
        .set_title(resolved.try_get_title().clone())
        .set_base_url(resolved.get_base_url().clone())
        .set_clean_urls(true);
    let report: GeneratedSiteReport =
        build_docs_site(resolved.get_src_dir(), resolved.get_out_dir(), &opts)?;
    serialize_json(&report)
}

/// Runs the live hot-reload documentation server from shared `DocsBuildArgs` and `ServerBindArgs`.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Source, output, title, base URL, and WASM CLI arguments.
/// - `&ServerBindArgs` - Host, port, poll interval, and smoke-run CLI arguments.
///
/// # Returns
///
/// - `io::Result<String>` - JSON-serialized `DevServerReport` or I/O error.
fn run_docs_dev_args(build: &DocsBuildArgs, server: &ServerBindArgs) -> io::Result<String> {
    let resolved: ResolvedDocsSettings = resolve_docs_settings(build)?;
    let mut config_spec: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = config_spec
        .set_target(DevTargetArg::Docs)
        .set_release(resolved.get_release())
        .set_src_dir(resolved.get_src_dir().clone())
        .set_out_dir(resolved.get_out_dir().clone())
        .set_title(resolved.try_get_title().clone())
        .set_base_url(resolved.get_base_url().clone())
        .set_host(resolve_server_host(server))
        .set_port(resolve_server_port(server))
        .set_poll_ms(resolve_server_poll_ms(server))
        .set_enable_ota(true)
        .set_once(server.get_once())
        .set_docs_wasm(resolved.get_use_wasm_site())
        .set_docs_static_html(resolved.get_static_html())
        .set_docs_locale(resolved.try_get_locale().clone())
        .set_spa_fallback(resolved.get_use_wasm_site());
    let report: DevServerReport = run_dev_blocking(config_spec)?;
    serialize_json(&report)
}

/// Inspects the local Rust toolchain, installed cross-platform targets, and SDKs across all 36 production targets.
///
/// # Returns
///
/// - `DoctorReport` - Structured toolchain readiness report.
#[must_use]
pub(crate) fn collect_doctor_report() -> DoctorReport {
    let rustc_version: String = probe_command(BIN_RUSTC, &[ARG_VERSION]);
    let cargo_version: String = probe_command(BIN_CARGO, &[ARG_VERSION]);
    let wasm_pack_version: String = probe_command(BIN_WASM_PACK, &[ARG_VERSION]);
    let apple_sdk_path: String = probe_command(BIN_XCRUN, &[ARG_SHOW_SDK]);
    let android_ndk_home: String =
        env::var(ENV_ANDROID_NDK).unwrap_or_else(|_: VarError| STATUS_MISSING.to_string());
    let harmony_sdk_path: String = env::var(ENV_OHOS_SDK)
        .or_else(|_: VarError| env::var(ENV_DEVECO_SDK))
        .unwrap_or_else(|_: VarError| STATUS_MISSING.to_string());
    let node_version: String = probe_command(BIN_NODE, &[ARG_VERSION]);
    let installed_raw: String =
        probe_command(BIN_RUSTUP, &[ARG_TARGET_SUB, ARG_LIST, ARG_INSTALLED]);
    let installed_set: Vec<&str> = installed_raw.lines().map(str::trim).collect();
    let specs: Vec<TargetSpec> = Cli::resolve_target_specs(TargetArg::All);
    let targets: Vec<TargetReadiness> = specs
        .into_iter()
        .map(|spec: TargetSpec| {
            let present: bool = installed_set
                .iter()
                .any(|line: &&str| *line == spec.get_rust_triple());
            TargetReadiness::new(
                spec.get_name().clone(),
                spec.get_rust_triple().clone(),
                present,
            )
        })
        .collect();
    let mut report: DoctorReport = DoctorReport::new(
        rustc_version,
        cargo_version,
        wasm_pack_version,
        apple_sdk_path,
        android_ndk_home,
        targets,
    );
    report
        .set_harmony_sdk_path(harmony_sdk_path)
        .set_node_version(node_version);
    report
}

/// Builds deduplicated `cargo check --target <triple>` steps for `target`.
///
/// # Arguments
///
/// - `TargetArg` - Target platform (or `Native` / `All`).
/// - `Option<&str>` - Optional Cargo package name.
///
/// # Returns
///
/// - `Vec<BuildStep>` - Ordered check steps with duplicate target triples removed.
#[must_use]
pub(crate) fn resolve_check_steps(target: TargetArg, package: Option<&str>) -> Vec<BuildStep> {
    let packages: Vec<String> = match package {
        Some(pkg) => vec![pkg.to_string()],
        None => Vec::new(),
    };
    resolve_check_steps_many(&[target], &packages, false)
}

/// Builds deduplicated `cargo check --target <triple>` steps across multiple targets, groups, and packages.
///
/// # Arguments
///
/// - `&[TargetArg]` - Requested targets or target groups.
/// - `&[String]` - Optional Cargo package names (`-p`).
/// - `bool` - Whether `--deny-warnings` is active.
///
/// # Returns
///
/// - `Vec<BuildStep>` - Ordered check steps with duplicate target triples removed.
#[must_use]
pub(crate) fn resolve_check_steps_many(
    targets: &[TargetArg],
    packages: &[String],
    deny_warnings: bool,
) -> Vec<BuildStep> {
    let specs: Vec<TargetSpec> = resolve_target_specs_many(targets);
    let mut seen: Vec<String> = Vec::new();
    let mut steps: Vec<BuildStep> = Vec::new();
    for spec in specs.into_iter() {
        let triple: String = spec.get_rust_triple().clone();
        if seen.contains(&triple) {
            continue;
        }
        seen.push(triple.clone());
        let mut args: Vec<String> = vec![
            ARG_CHECK.to_string(),
            ARG_TARGET.to_string(),
            triple.clone(),
        ];
        for pkg in packages.iter() {
            args.push(ARG_PACKAGE.to_string());
            args.push(pkg.clone());
        }
        let desc: String = if deny_warnings {
            format!("Check {} ({triple}) [-D warnings]", spec.get_name())
        } else {
            format!("Check {} ({triple})", spec.get_name())
        };
        steps.push(BuildStep::new(desc, BIN_CARGO.to_string(), args));
    }
    steps
}

/// Builds a single run command step for `target` and `render`.
///
/// # Arguments
///
/// - `TargetArg` - Target platform to launch.
/// - `RenderArg` - Selected render pipeline mode.
/// - `bool` - Whether release mode is requested.
/// - `Option<&str>` - Optional Cargo package name.
///
/// # Returns
///
/// - `BuildStep` - Concrete run command step.
#[must_use]
pub(crate) fn resolve_run_step(
    target: TargetArg,
    render: RenderArg,
    release: bool,
    package: Option<&str>,
) -> BuildStep {
    resolve_run_step_with_form_factor(
        target,
        HarmonyFormFactorArg::Phone,
        render,
        release,
        package,
    )
}

/// Builds a single run command step for `target` with explicit HarmonyOS form factor forwarding.
///
/// # Arguments
///
/// - `TargetArg` - Target platform to launch.
/// - `HarmonyFormFactorArg` - Form factor when launching HarmonyOS.
/// - `RenderArg` - Selected render pipeline mode.
/// - `bool` - Whether release mode is requested.
/// - `Option<&str>` - Optional Cargo package name.
///
/// # Returns
///
/// - `BuildStep` - Concrete run command step.
#[must_use]
pub(crate) fn resolve_run_step_with_form_factor(
    target: TargetArg,
    form_factor: HarmonyFormFactorArg,
    render: RenderArg,
    release: bool,
    package: Option<&str>,
) -> BuildStep {
    let spec: TargetSpec = spec_for_platform(target);
    let name: &str = spec.get_name().as_str();
    if name == NAME_HARMONY
        || name == NAME_HARMONY_PC
        || name == NAME_WEAROS
        || name == NAME_WATCHOS
        || name == NAME_HARMONY_WEARABLE
        || name == NAME_VELA
        || name == NAME_VIVO_WATCH
        || name == NAME_OPPO_WATCH
        || name == NAME_GARMIN
        || name == NAME_ZEPPOS
        || name == NAME_WEARABLE
        || name == NAME_WECHAT
        || name == NAME_ALIPAY
        || name == NAME_DOUYIN
        || name == NAME_BAIDU
        || name == NAME_QQ
        || name == NAME_KUAISHOU
        || name == NAME_JD
        || name == NAME_XHS
        || name == NAME_DINGTALK
        || name == NAME_FEISHU
        || name == NAME_TAOBAO
        || name == NAME_MEITUAN
        || name == NAME_HARMONY_ATOMIC
        || name == NAME_QUICKAPP
        || name == NAME_QUICKAPP_ALLIANCE
        || name == NAME_QUICKAPP_HUAWEI
    {
        let plans: Vec<BuildPlan> =
            resolve_build_plans_with_form_factor(target, form_factor, render, release);
        if let Some(step) = plans
            .into_iter()
            .next()
            .and_then(|point_val: BuildPlan| point_val.get_steps().first().cloned())
        {
            return step;
        }
    }
    let mut args: Vec<String> = vec![ARG_RUN.to_string()];
    if let Some(pkg) = package {
        args.push(ARG_PACKAGE.to_string());
        args.push(pkg.to_string());
    }
    if release {
        args.push(ARG_RELEASE.to_string());
    }
    args.push(ARG_DOUBLE_DASH.to_string());
    if name == NAME_TUI {
        args.push(ARG_TUI_FLAG.to_string());
    } else if name == NAME_CLI {
        args.push(ARG_CLI_FLAG.to_string());
    } else {
        args.push(render.as_flag().to_string());
    }
    BuildStep::new(
        format!("Run {} ({})", spec.get_name(), spec.get_rust_triple()),
        BIN_CARGO.to_string(),
        args,
    )
}

/// Scaffolds a lean cross-platform `euv` project inside `parent_dir/<name>`.
///
/// # Arguments
///
/// - `&Path` - Parent directory where the project folder will be created.
/// - `&str` - Crate and folder name.
///
/// # Returns
///
/// - `io::Result<ScaffoldReport>` - List of created project files or I/O error.
pub(crate) fn scaffold_project(parent_dir: &Path, name: &str) -> io::Result<ScaffoldReport> {
    let project_dir: PathBuf = parent_dir.join(name);
    let src_dir: PathBuf = project_dir.join(SRC_DIR_NAME);
    fs::create_dir_all(&src_dir)?;
    let cargo_toml_path: PathBuf = project_dir.join(CARGO_TOML_NAME);
    let main_rs_path: PathBuf = src_dir.join(MAIN_RS_NAME);
    let readme_path: PathBuf = project_dir.join(README_NAME);
    let pkg_version: &str = CLI_PKG_VERSION;
    let cargo_toml: String = format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\neuv = \"{pkg_version}\"\neuv-ui = \"{pkg_version}\"\n"
    );
    let readme: String = format!("# {name}{TEMPLATE_README_SUFFIX}");
    fs::write(&cargo_toml_path, cargo_toml)?;
    fs::write(&main_rs_path, TEMPLATE_MAIN_RS)?;
    fs::write(&readme_path, readme)?;
    Ok(ScaffoldReport::new(
        project_dir.display().to_string(),
        vec![
            cargo_toml_path.display().to_string(),
            main_rs_path.display().to_string(),
            readme_path.display().to_string(),
        ],
    ))
}

/// Packages a compiled WebAssembly output directory into a zero-JS-file bundle containing only `index.html` and `.wasm`.
///
/// # Arguments
///
/// - `&Path` - Web build output directory containing the compiled `.wasm` artifact.
/// - `&str` - HTML document title.
///
/// # Returns
///
/// - `io::Result<PathBuf>` - Path to the generated `index.html` entry file.
pub(crate) fn package_zero_js_web_bundle(out_dir: &Path, title: &str) -> io::Result<PathBuf> {
    let mut wasm_name: Option<String> = None;
    let mut loader_path: Option<PathBuf> = None;
    let mut removable: Vec<PathBuf> = Vec::new();
    for entry_res in fs::read_dir(out_dir)? {
        let entry: DirEntry = entry_res?;
        let path: PathBuf = entry.path();
        if !path.is_file() {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(SUFFIX_WASM) && wasm_name.is_none() {
            wasm_name = Some(name);
        } else if name.ends_with(SUFFIX_JS) {
            if loader_path.is_none() {
                loader_path = Some(path.clone());
            }
            removable.push(path);
        } else if name.ends_with(SUFFIX_DTS) || name == PACKAGE_JSON_NAME || name == GITIGNORE_NAME
        {
            removable.push(path);
        }
    }
    let wasm_file: String =
        wasm_name.ok_or_else(|| Error::other(ERR_WEB_WASM_MISSING.to_string()))?;
    let raw_js: String = if let Some(js_file) = loader_path {
        fs::read_to_string(&js_file)?
    } else {
        WEB_FALLBACK_WBG_INIT.to_string()
    };
    let wasm_bytes: u64 = fs::metadata(out_dir.join(&wasm_file))?.len();
    let html: String = render_zero_js_web_html(
        title,
        "./",
        &wasm_file,
        &raw_js,
        WEB_BRAND_LOGO_DATA_URI,
        wasm_bytes,
    );
    let index_path: PathBuf = out_dir.join(INDEX_HTML_NAME);
    fs::write(&index_path, html)?;
    for path in removable.into_iter() {
        drop(fs::remove_file(path));
    }
    Ok(index_path)
}

/// Formats a `DoctorReport` as human-readable terminal lines.
///
/// # Arguments
///
/// - `&DoctorReport` - Collected environment report.
///
/// # Returns
///
/// - `String` - Multi-line formatted summary.
#[must_use]
pub(crate) fn format_doctor_report(report: &DoctorReport) -> String {
    let mut out: String = format!(
        "rustc: {}\ncargo: {}\nwasm-pack: {}\napple-sdk: {}\nandroid-ndk: {}\nharmony-sdk: {}\nnode: {}\ntargets:\n",
        report.get_rustc_version(),
        report.get_cargo_version(),
        report.get_wasm_pack_version(),
        report.get_apple_sdk_path(),
        report.get_android_ndk_home(),
        report.get_harmony_sdk_path(),
        report.get_node_version()
    );
    for blend_factor in report.get_targets().iter() {
        let mark: &str = if blend_factor.get_installed() {
            STATUS_OK
        } else {
            STATUS_MISSING
        };
        out.push_str(&format!(
            "  - {:16} {:28} [{}]\n",
            blend_factor.get_name(),
            blend_factor.get_triple(),
            mark
        ));
    }
    out
}

/// Probes an external CLI tool and returns its trimmed stdout or `"missing"`.
///
/// # Arguments
///
/// - `&str` - Executable name.
/// - `&[&str]` - Probe arguments.
///
/// # Returns
///
/// - `String` - Tool stdout or `"missing"`.
fn probe_command(program: &str, args: &[&str]) -> String {
    match Command::new(program).args(args).output() {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => STATUS_MISSING.to_string(),
    }
}

/// Pretty-prints any `Serialize` value to JSON.
///
/// # Arguments
///
/// - `&ValueType` - Serializable report or plan.
///
/// # Returns
///
/// - `io::Result<String>` - Formatted JSON string.
fn serialize_json<ValueType>(value: &ValueType) -> io::Result<String>
where
    ValueType: Serialize,
{
    match to_string_pretty(value) {
        Ok(text) => Ok(text),
        Err(err) => Err(Error::other(err.to_string())),
    }
}
