use super::*;

#[test]
fn pipeline_resolves_targets_groups_all_and_euv_toml_defaults() {
    let mut all_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let _: &mut BuildPipelineConfig = all_cfg.set_all(true);
    let all_targets: Vec<TargetArg> = resolve_pipeline_targets(&all_cfg, None);
    assert_eq!(all_targets.len(), 36);
    let mut group_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let _: &mut BuildPipelineConfig = group_cfg.set_targets(vec![
        TargetArg::Desktop,
        TargetArg::Terminal,
        TargetArg::Web,
        TargetArg::Macos,
    ]);
    let group_targets: Vec<TargetArg> = resolve_pipeline_targets(&group_cfg, None);
    assert_eq!(
        group_targets,
        vec![
            TargetArg::Macos,
            TargetArg::Windows,
            TargetArg::Linux,
            TargetArg::Tui,
            TargetArg::Cli,
            TargetArg::Web,
        ]
    );
    let mut toml_cfg: EuvProjectConfig = EuvProjectConfig::default();
    let _: &mut EuvAppConfig = toml_cfg
        .get_mut_app()
        .set_default_targets(vec!["web".to_string(), "ios-sim".to_string()]);
    let empty_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let fallback_targets: Vec<TargetArg> = resolve_pipeline_targets(&empty_cfg, Some(&toml_cfg));
    assert_eq!(fallback_targets, vec![TargetArg::Web, TargetArg::IosSim]);
    assert_eq!(
        parse_target_name_from_config("harmony-all"),
        Some(TargetArg::HarmonyAll)
    );
    assert_eq!(parse_target_name_from_config(""), None);
    assert_eq!(parse_target_name_from_config("not-a-target"), None);
}

#[test]
fn release_pipeline_checks_cargo_versions_before_dispatching_targets() {
    let root: PathBuf = env::temp_dir().join(format!("euv-release-versions-{}", process::id()));
    let _: io::Result<()> = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("app/src")).unwrap();
    fs::write(root.join("app/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"app\"]\nresolver = \"3\"\n[workspace.package]\nversion = \"1.2.3\"\n",
    )
    .unwrap();
    let manifest: PathBuf = root.join("app/Cargo.toml");
    let package: &str = "[package]\nname = \"demo-client\"\nedition = \"2024\"\n";
    fs::write(&manifest, format!("{package}version.workspace = true\n")).unwrap();
    let probe: HostCapabilityProbe = HostCapabilityProbe::new(
        "linux".to_string(),
        "x86_64".to_string(),
        Vec::new(),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let mut cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let _: &mut BuildPipelineConfig = cfg
        .set_workspace_root(root.clone())
        .set_all(true)
        .set_release(true)
        .set_skip_unavailable(true);
    for version in [None, Some("1.2.3")] {
        let _: &mut BuildPipelineConfig = cfg.set_version(version.map(str::to_string));
        let report: BuildPipelineReport = execute_build_pipeline_with_probe(&cfg, &probe).unwrap();
        assert_eq!(report.get_version(), "1.2.3");
        assert_eq!(report.get_skipped_count(), 36);
    }
    for version in ["1.2.2", "", "1.2.3-rc.1"] {
        let _: &mut BuildPipelineConfig = cfg.set_version(Some(version.to_string()));
        let error: io::Error = execute_build_pipeline_with_probe(&cfg, &probe).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidInput);
        assert!(error.to_string().contains("1.2.3"));
    }
    let _: &mut BuildPipelineConfig = cfg.set_version(None);
    fs::write(root.join("euv.toml"), "[app]\nversion = \"1.2.2\"\n").unwrap();
    assert!(execute_build_pipeline_with_probe(&cfg, &probe).is_err());
    fs::remove_file(root.join("euv.toml")).unwrap();
    let _: &mut BuildPipelineConfig = cfg.set_package(Some("absent".to_string()));
    assert!(execute_build_pipeline_with_probe(&cfg, &probe).is_err());
    let _: &mut BuildPipelineConfig = cfg.set_package(Some("demo-client".to_string()));
    for declaration in [
        "",
        "version = \"1.2.3-beta.1\"",
        "version.workspace = false",
    ] {
        fs::write(&manifest, format!("{package}{declaration}\n")).unwrap();
        assert!(execute_build_pipeline_with_probe(&cfg, &probe).is_err());
    }
    assert!(!root.join("dist").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn pipeline_bounds_parallel_jobs_and_skips_unavailable_targets_cleanly() {
    let base: PathBuf = env::temp_dir().join("euv_cli_pipeline_skip_unavailable_test");
    drop(fs::remove_dir_all(&base));
    fs::create_dir_all(&base).unwrap();
    fs::write(
        base.join("Cargo.toml"),
        "[package]\nname = \"demo-app\"\nversion = \"0.50.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    let empty_probe: HostCapabilityProbe = HostCapabilityProbe::new(
        "linux".to_string(),
        "x86_64".to_string(),
        Vec::new(),
        BTreeMap::new(),
        BTreeMap::new(),
    );
    let mut cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    let _: &mut BuildPipelineConfig = cfg
        .set_workspace_root(base.clone())
        .set_all(true)
        .set_skip_unavailable(true)
        .set_parallel(true)
        .set_jobs(Some(4));
    let report: BuildPipelineReport =
        execute_build_pipeline_with_probe(&cfg, &empty_probe).unwrap();
    assert!(report.all_succeeded());
    assert_eq!(report.get_version(), "0.50.0");
    assert_eq!(report.get_package(), "demo-app");
    assert_eq!(report.get_passed_count(), 0);
    assert_eq!(report.get_failed_count(), 0);
    assert_eq!(report.get_skipped_count(), 36);
    assert_eq!(report.get_outcomes().len(), 36);
    for outcome in report.get_outcomes().iter() {
        assert_eq!(outcome.get_status(), TargetBuildStatus::SkippedUnavailable);
        assert!(outcome.try_get_install_hint().is_some());
    }
    let table: String = format_build_pipeline_report(&report);
    assert!(table.contains("TARGET"));
    assert!(table.contains("STATUS"));
    assert!(table.contains("SKIP"));
    assert!(table.contains("36 skipped"));
    assert!(table.contains("Install hints for skipped targets:"));
    let mut seq_cfg: BuildPipelineConfig = BuildPipelineConfig::default();
    assert_eq!(resolve_effective_pipeline_jobs(&seq_cfg, None, 8), 1);
    let _: &mut BuildPipelineConfig = seq_cfg.set_parallel(true).set_jobs(Some(3));
    assert_eq!(resolve_effective_pipeline_jobs(&seq_cfg, None, 8), 3);
    assert_eq!(resolve_effective_pipeline_jobs(&seq_cfg, None, 2), 2);
    drop(fs::remove_dir_all(&base));
}

#[test]
fn pipeline_cli_wires_update_init_keygen_push_verify_diff_and_gc() {
    let base: PathBuf = env::temp_dir().join("euv_cli_pipeline_update_lifecycle_test");
    drop(fs::remove_dir_all(&base));
    fs::create_dir_all(&base).unwrap();
    let store: PathBuf = base.join(".euv-updates");
    let store_str: String = store.display().to_string();
    let keygen_cli: Cli = Cli::try_parse_from(["euv", "update", "keygen", "--json"]).unwrap();
    let keygen_json: String = Cli::execute(&keygen_cli).unwrap();
    let keygen_val: Value = from_str::<Value>(&keygen_json).unwrap();
    let secret: String = keygen_val
        .get("signing_key")
        .and_then(Value::as_str)
        .unwrap()
        .to_string();
    assert_eq!(secret.len(), 64);
    let init_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "init",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--signing-key",
        &secret,
        "--json",
    ])
    .unwrap();
    let init_json: String = Cli::execute(&init_cli).unwrap();
    assert!(init_json.contains("\"project\": \"pipeline-app\""));
    let push_1: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "push",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--title",
        "Release One",
        "--signing-key",
        &secret,
    ])
    .unwrap();
    let push_1_out: String = Cli::execute(&push_1).unwrap();
    assert!(push_1_out.contains("\"to_release\": 1"));
    let push_2: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "push",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--title",
        "Release Two",
        "--signing-key",
        &secret,
    ])
    .unwrap();
    let push_2_out: String = Cli::execute(&push_2).unwrap();
    assert!(push_2_out.contains("\"to_release\": 2"));
    let verify_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "verify",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--signing-key",
        &secret,
        "--json",
    ])
    .unwrap();
    let verify_json: String = Cli::execute(&verify_cli).unwrap();
    let verify_report: OtaVerifyReport = from_str::<OtaVerifyReport>(&verify_json).unwrap();
    assert!(verify_report.get_valid());
    assert!(verify_report.get_signatures_verified() >= 2);
    let verify_one_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "verify",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--release",
        "1",
        "--signing-key",
        &secret,
        "--json",
    ])
    .unwrap();
    let verify_one_json: String = Cli::execute(&verify_one_cli).unwrap();
    let verify_one_report: OtaVerifyReport = from_str::<OtaVerifyReport>(&verify_one_json).unwrap();
    assert!(verify_one_report.get_valid());
    assert_eq!(verify_one_report.get_releases_checked(), 1);
    let verify_missing_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "verify",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--release",
        "999",
        "--signing-key",
        &secret,
        "--json",
    ])
    .unwrap();
    let verify_missing_json: String = Cli::execute(&verify_missing_cli).unwrap();
    let verify_missing_report: OtaVerifyReport =
        from_str::<OtaVerifyReport>(&verify_missing_json).unwrap();
    assert!(!verify_missing_report.get_valid());
    assert_eq!(verify_missing_report.get_releases_checked(), 0);
    assert!(!verify_missing_report.get_issues().is_empty());
    let diff_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "diff",
        "--store",
        &store_str,
        "--project",
        "pipeline-app",
        "--channel",
        "prod",
        "--from",
        "1",
        "--to",
        "2",
        "--json",
    ])
    .unwrap();
    let diff_json: String = Cli::execute(&diff_cli).unwrap();
    let diff_report: OtaReleaseDiff = from_str::<OtaReleaseDiff>(&diff_json).unwrap();
    assert_eq!(diff_report.get_from_seq(), 1);
    assert_eq!(diff_report.get_to_seq(), 2);
    assert!(!diff_report.get_artifact_diffs().is_empty());
    let gc_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "gc",
        "--store",
        &store_str,
        "--keep",
        "1",
        "--dry-run",
        "--json",
    ])
    .unwrap();
    let gc_json: String = Cli::execute(&gc_cli).unwrap();
    let gc_report: OtaGcReport = from_str::<OtaGcReport>(&gc_json).unwrap();
    assert!(gc_report.get_dry_run());
    assert!(gc_report.get_releases_kept() >= 1);
    drop(fs::remove_dir_all(&base));
}

#[test]
fn pipeline_cli_wires_dev_flags_hook_docs_static_override_and_check_deny_warnings() {
    let dev_cli: Cli = Cli::try_parse_from([
        "euv",
        "dev",
        "--target",
        "web",
        "--hot-ota",
        "--coop-coep",
        "--project",
        "shop-app",
        "--channel",
        "canary",
        "--signing-key",
        "test-dev-secret-key",
        "--debounce-ms",
        "180",
        "--plan",
    ])
    .unwrap();
    let dev_json: String = Cli::execute(&dev_cli).unwrap();
    let dev_cfg: DevServerConfig = from_str::<DevServerConfig>(&dev_json).unwrap();
    assert!(dev_cfg.get_hot_ota());
    assert!(dev_cfg.get_coop_coep());
    assert_eq!(dev_cfg.get_ota_project(), "shop-app");
    assert_eq!(dev_cfg.get_ota_channel(), "canary");
    assert_eq!(dev_cfg.get_ota_signing_key(), "test-dev-secret-key");
    assert_eq!(dev_cfg.get_debounce_ms(), 180);
    let hook: DevRebuildHook = create_builder_dev_rebuild_hook();
    let mut native_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = native_cfg.set_target(DevTargetArg::Native);
    let hook_out: String = hook(&native_cfg, &[]).unwrap();
    assert!(!hook_out.is_empty());
    let base: PathBuf = env::temp_dir().join("euv_cli_pipeline_dev_web_hook_test");
    drop(fs::remove_dir_all(&base));
    let src_dir: PathBuf = base.join("src");
    let out_dir: PathBuf = base.join("out");
    fs::create_dir_all(&src_dir).unwrap();
    let called: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let called_clone: Arc<AtomicBool> = Arc::clone(&called);
    let custom_hook: DevRebuildHook = Arc::new(
        move |cfg: &DevServerConfig, _changed: &[String]| -> io::Result<String> {
            called_clone.store(true, Ordering::SeqCst);
            fs::create_dir_all(cfg.get_out_dir())?;
            fs::write(
                cfg.get_out_dir().join("index.html"),
                "<html><body>web-hook-ok</body></html>",
            )?;
            Ok("custom-web-rebuilt".to_string())
        },
    );
    let mut web_dev_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = web_dev_cfg
        .set_target(DevTargetArg::Web)
        .set_src_dir(src_dir.clone())
        .set_out_dir(out_dir.clone())
        .set_port(0)
        .set_once(true);
    let report: DevServerReport =
        run_dev_blocking_with_hook(web_dev_cfg, Some(custom_hook)).unwrap();
    assert!(called.load(Ordering::SeqCst));
    assert_eq!(report.get_mode(), "web");
    let docs_src: PathBuf = base.join("docs-src");
    let docs_out: PathBuf = base.join("docs-out");
    fs::create_dir_all(&docs_src).unwrap();
    fs::write(
        docs_src.join("README.md"),
        "---\nsite:\n  title: Multi Docs\n  locales:\n    - dir: en\n      prefix: /\n      lang: en\n      label: English\n---\n\n# Hello Docs\n",
    )
    .unwrap();
    let docs_cli: Cli = Cli::try_parse_from([
        "euv",
        "docs",
        "build",
        docs_src.to_str().unwrap(),
        "--out",
        docs_out.to_str().unwrap(),
        "--static-html",
    ])
    .unwrap();
    let docs_json: String = Cli::execute(&docs_cli).unwrap();
    assert!(docs_json.contains("\"page_count\": 1"));
    assert!(docs_out.join("index.html").is_file());
    let check_cli: Cli = Cli::try_parse_from([
        "euv",
        "check",
        "--target",
        "web,macos",
        "-p",
        "euv-core",
        "-p",
        "euv-ui",
        "--deny-warnings",
        "--plan",
    ])
    .unwrap();
    let check_json: String = Cli::execute(&check_cli).unwrap();
    assert!(check_json.contains("[-D warnings]"));
    assert!(check_json.contains("euv-core"));
    assert!(check_json.contains("euv-ui"));
    assert!(check_json.contains("wasm32-unknown-unknown"));
    let widget_opts: ScaffoldOptions = ScaffoldOptions::new(
        "qa_widget".to_string(),
        base.clone(),
        ProjectTemplateArg::DynamicWidget,
    );
    let _: ScaffoldReport = scaffold_with_options(&widget_opts).unwrap();
    let widget_lib: String = fs::read_to_string(base.join("qa_widget/src/lib.rs")).unwrap();
    assert!(widget_lib.contains("#[link(wasm_import_module = \"env\")]"));
    let ios_default_cli: Cli =
        Cli::try_parse_from(["euv", "build", "--target", "ios-sim"]).unwrap();
    assert!(matches!(
        ios_default_cli.get_command(),
        Commands::Build { render: None, .. }
    ));
    let ios_explicit_cli: Cli = Cli::try_parse_from([
        "euv", "build", "--target", "ios-sim", "--render", "software",
    ])
    .unwrap();
    assert!(matches!(
        ios_explicit_cli.get_command(),
        Commands::Build {
            render: Some(RenderArg::Software),
            ..
        }
    ));
    drop(fs::remove_dir_all(&base));
}
