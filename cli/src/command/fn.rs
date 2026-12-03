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
pub fn execute_cli(cli: &Cli) -> io::Result<String> {
    match cli.get_command() {
        Commands::Doctor { json } => {
            let report: DoctorReport = collect_doctor_report();
            if *json {
                serialize_json(&report)
            } else {
                Ok(format_doctor_report(&report))
            }
        }
        Commands::Build {
            target,
            form_factor,
            render,
            release,
            plan,
        } => {
            let plans: Vec<BuildPlan> =
                resolve_build_plans_with_form_factor(*target, *form_factor, *render, *release);
            if *plan {
                serialize_json(&plans)
            } else {
                for item in plans.iter() {
                    for step in item.get_steps().iter() {
                        run_external_command(step.get_program(), step.get_args())?;
                    }
                    if item.get_target().get_name() == NAME_WEB {
                        let _: PathBuf =
                            package_zero_js_web_bundle(Path::new(OUT_DIR_WEB), WEB_BUNDLE_TITLE)?;
                    }
                }
                serialize_json(&plans)
            }
        }
        Commands::Check {
            all_targets,
            target,
            package,
            plan,
        } => {
            let resolved_target: TargetArg = if *all_targets {
                TargetArg::All
            } else {
                *target
            };
            let steps: Vec<BuildStep> = resolve_check_steps(resolved_target, package.as_deref());
            if *plan {
                serialize_json(&steps)
            } else {
                for step in steps.iter() {
                    run_external_command(step.get_program(), step.get_args())?;
                }
                serialize_json(&steps)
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
                let report: DevServerReport = run_dev_blocking(config_spec)?;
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
                run_external_command(step.get_program(), step.get_args())?;
                serialize_json(&step)
            }
        }
        Commands::Dev {
            target,
            render,
            release,
            path,
            out,
            package,
            server,
            ota,
            plan,
        } => {
            let src_dir: PathBuf = match path {
                Some(point_val) => point_val.clone(),
                None => env::current_dir()?,
            };
            let out_dir: PathBuf = match out {
                Some(output_val) => output_val.clone(),
                None => default_out_dir_for_dev(*target),
            };
            let mut active_config: DevServerConfig = DevServerConfig::default();
            active_config
                .set_target(*target)
                .set_render(*render)
                .set_release(*release)
                .set_src_dir(src_dir)
                .set_out_dir(out_dir)
                .set_package(package.clone())
                .set_host(server.get_host().clone())
                .set_port(server.get_port())
                .set_poll_ms(server.get_poll_ms())
                .set_enable_ota(*ota)
                .set_once(server.get_once());
            if *plan {
                serialize_json(&active_config)
            } else {
                let report: DevServerReport = run_dev_blocking(active_config)?;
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
            Some(DocsAction::Build { build: sub_build }) => run_docs_build_args(sub_build),
            Some(DocsAction::Dev {
                build: sub_build,
                server: sub_server,
            }) => run_docs_dev_args(sub_build, sub_server),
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
                Some(palette_val) => palette_val.clone(),
                None => env::current_dir()?,
            };
            let mut text_report: UnifiedFmtReport = UnifiedFmtReport::default();
            let has_cargo_manifest: bool = if target_root.is_dir() {
                target_root.join(CARGO_TOML_NAME).exists()
            } else {
                target_root.file_name().and_then(OsStr::to_str) == Some(CARGO_TOML_NAME)
            };
            if !*macros_only {
                text_report = run_unified_base_fmt(&target_root, *check)?;
                if has_cargo_manifest {
                    let mut args: Vec<String> = vec![ARG_FMT.to_string(), ARG_FMT_ALL.to_string()];
                    if *check {
                        args.push(ARG_DOUBLE_DASH.to_string());
                        args.push(ARG_FMT_CHECK.to_string());
                    }
                    run_external_command(BIN_CARGO, &args)?;
                }
            }
            let mut report: FmtReport = format_workspace_macros(&target_root, *check)?;
            report
                .set_text_files_scanned(text_report.get_files_scanned())
                .set_text_files_formatted(text_report.get_files_formatted());
            for changed in text_report.get_changed_files().iter() {
                report.get_mut_changed_files().push(changed.clone());
            }
            if !*macros_only && !*check && has_cargo_manifest && report.get_files_formatted() > 0 {
                let args: Vec<String> = vec![ARG_FMT.to_string(), ARG_FMT_ALL.to_string()];
                run_external_command(BIN_CARGO, &args)?;
            }
            serialize_json(&report)
        }
        Commands::New { name, path } => {
            let base: PathBuf = match path {
                Some(pixel_slice) => pixel_slice.clone(),
                None => env::current_dir()?,
            };
            let report: ScaffoldReport = scaffold_project(&base, name)?;
            serialize_json(&report)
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
            let report: PublishReport = update_store.publish_artifact_direct(
                project,
                channel,
                route.as_deref(),
                slot.as_deref(),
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
            let mut last_sha: String = sha256_hex(&initial_bytes);
            let initial_report: PublishReport = update_store.publish_artifact_direct(
                project,
                channel,
                route.as_deref(),
                slot.as_deref(),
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
                let next_sha: String = sha256_hex(&next_bytes);
                if next_sha == last_sha {
                    continue;
                }
                match update_store.publish_artifact_direct(
                    project,
                    channel,
                    route.as_deref(),
                    slot.as_deref(),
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
    }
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
        return Ok(build_partial_widget_wasm(title_text, 1, accent_rgb));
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

/// Builds static Markdown documentation from shared `DocsBuildArgs` and serializes the JSON report.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Source, output, title, and base URL CLI arguments.
///
/// # Returns
///
/// - `io::Result<String>` - JSON-serialized `GeneratedSiteReport` or I/O error.
fn run_docs_build_args(args: &DocsBuildArgs) -> io::Result<String> {
    let root: PathBuf = match args.try_get_src() {
        Some(point_val) => point_val.clone(),
        None => env::current_dir()?,
    };
    let mut opts: DocsBuildOptions = DocsBuildOptions::default();
    opts.set_title(args.try_get_title().clone())
        .set_base_url(args.get_base().clone())
        .set_clean_urls(true);
    let report: GeneratedSiteReport = build_docs_site(&root, args.get_out(), &opts)?;
    serialize_json(&report)
}

/// Runs the live hot-reload documentation server from shared `DocsBuildArgs` and `ServerBindArgs`.
///
/// # Arguments
///
/// - `&DocsBuildArgs` - Source, output, title, and base URL CLI arguments.
/// - `&ServerBindArgs` - Host, port, poll interval, and smoke-run CLI arguments.
///
/// # Returns
///
/// - `io::Result<String>` - JSON-serialized `DevServerReport` or I/O error.
fn run_docs_dev_args(build: &DocsBuildArgs, server: &ServerBindArgs) -> io::Result<String> {
    let root: PathBuf = match build.try_get_src() {
        Some(point_val) => point_val.clone(),
        None => env::current_dir()?,
    };
    let mut config_spec: DevServerConfig = DevServerConfig::default();
    config_spec
        .set_target(DevTargetArg::Docs)
        .set_src_dir(root)
        .set_out_dir(build.get_out().clone())
        .set_title(build.try_get_title().clone())
        .set_base_url(build.get_base().clone())
        .set_host(server.get_host().clone())
        .set_port(server.get_port())
        .set_poll_ms(server.get_poll_ms())
        .set_enable_ota(true)
        .set_once(server.get_once());
    let report: DevServerReport = run_dev_blocking(config_spec)?;
    serialize_json(&report)
}

/// Inspects the local Rust toolchain, installed cross-platform targets, and SDKs across all 27 targets.
///
/// # Returns
///
/// - `DoctorReport` - Structured toolchain readiness report.
#[must_use]
pub fn collect_doctor_report() -> DoctorReport {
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
    let specs: Vec<TargetSpec> = resolve_target_specs(TargetArg::All);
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
pub fn resolve_check_steps(target: TargetArg, package: Option<&str>) -> Vec<BuildStep> {
    let specs: Vec<TargetSpec> = resolve_target_specs(target);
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
        if let Some(pkg) = package {
            args.push(ARG_PACKAGE.to_string());
            args.push(pkg.to_string());
        }
        steps.push(BuildStep::new(
            format!("Check {} ({})", spec.get_name(), triple),
            BIN_CARGO.to_string(),
            args,
        ));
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
pub fn resolve_run_step(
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
pub fn resolve_run_step_with_form_factor(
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
pub fn scaffold_project(parent_dir: &Path, name: &str) -> io::Result<ScaffoldReport> {
    let project_dir: PathBuf = parent_dir.join(name);
    let src_dir: PathBuf = project_dir.join(SRC_DIR_NAME);
    fs::create_dir_all(&src_dir)?;
    let cargo_toml_path: PathBuf = project_dir.join(CARGO_TOML_NAME);
    let main_rs_path: PathBuf = src_dir.join(MAIN_RS_NAME);
    let readme_path: PathBuf = project_dir.join(README_NAME);
    let pkg_version: &str = env!("CARGO_PKG_VERSION");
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
pub fn package_zero_js_web_bundle(out_dir: &Path, title: &str) -> io::Result<PathBuf> {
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
    let mut inline_runtime: String = if let Some(js_file) = loader_path {
        fs::read_to_string(&js_file)?
    } else {
        FALLBACK_WBG_INIT.to_string()
    };
    let single_url_expr: String = format!("new URL('{wasm_file}', import.meta.url)");
    let double_url_expr: String = format!("new URL(\"{wasm_file}\", import.meta.url)");
    let local_wasm_expr: String = format!("'./{wasm_file}'");
    inline_runtime = inline_runtime
        .replace(&single_url_expr, &local_wasm_expr)
        .replace(&double_url_expr, &local_wasm_expr);
    let cleaned_lines: Vec<String> = inline_runtime
        .lines()
        .filter(|line: &&str| {
            let trimmed: &str = line.trim_start();
            !trimmed.starts_with(EXPORT_BRACE_PREFIX) && !trimmed.starts_with(EXPORT_DEFAULT_PREFIX)
        })
        .map(|line: &str| line.strip_prefix(EXPORT_PREFIX).unwrap_or(line).to_string())
        .collect();
    let cleaned_loader: String = cleaned_lines.join("\n");
    let safe_title: String = escape_html_text(title);
    let mut html: String = String::with_capacity(
        cleaned_loader.len() + safe_title.len() * 2 + WEB_BRAND_LOGO_DATA_URI.len() * 3 + 4096,
    );
    html.push_str(WEB_HTML_HEAD_OPEN);
    html.push_str(WEB_BRAND_LOGO_DATA_URI);
    html.push_str(WEB_HTML_HEAD_ICON_MID);
    html.push_str(WEB_BRAND_LOGO_DATA_URI);
    html.push_str(WEB_HTML_HEAD_TITLE_OPEN);
    html.push_str(&safe_title);
    html.push_str(WEB_HTML_STYLE_AND_LOADER_OPEN);
    html.push_str(WEB_BRAND_LOGO_DATA_URI);
    html.push_str(WEB_HTML_LOADER_LOGO_END);
    html.push_str(&safe_title);
    html.push_str(WEB_HTML_LOADER_CLOSE_SCRIPT_OPEN);
    html.push_str(&cleaned_loader);
    html.push_str(WEB_HTML_BOOT_PREFIX);
    html.push_str(&wasm_file);
    html.push_str(WEB_HTML_BOOT_MID);
    html.push_str(&wasm_file);
    html.push_str(WEB_HTML_BOOT_SUFFIX);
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
pub fn format_doctor_report(report: &DoctorReport) -> String {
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

/// Escapes special HTML characters in text interpolated into generated HTML documents.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 text.
///
/// # Returns
///
/// - `String` - Escaped HTML-safe text.
fn escape_html_text(input: &str) -> String {
    let mut out: String = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str(HTML_ESC_AMP),
            '<' => out.push_str(HTML_ESC_LT),
            '>' => out.push_str(HTML_ESC_GT),
            '"' => out.push_str(HTML_ESC_QUOT),
            _ => out.push(ch),
        }
    }
    out
}

/// Executes an external command and returns an I/O error if it exits non-zero.
///
/// # Arguments
///
/// - `&str` - Executable name.
/// - `&[String]` - Argument list.
///
/// # Returns
///
/// - `io::Result<()>` - Execution status.
fn run_external_command(program: &str, args: &[String]) -> io::Result<()> {
    let output: Output = Command::new(program).args(args).output()?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        Err(Error::other(format!("{ERR_STEP_FAILED}: {stderr}")))
    }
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
