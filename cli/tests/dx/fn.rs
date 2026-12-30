use super::*;

#[test]
fn dx_args_parse_repeatable_comma_targets_groups_and_all_new_flags() {
    let build_cli: Cli = Cli::try_parse_from([
        "euv",
        "build",
        "--target",
        "web,android",
        "--target",
        "macos,ios-sim",
        "-p",
        "euv-showcase",
        "--out-dir",
        "dist/custom",
        "--out-file",
        "dist/app.apk",
        "--archive",
        "dist/app.tar.gz",
        "--base",
        "/app/",
        "--skip-unavailable",
        "--parallel",
        "-j",
        "4",
        "--manifest",
        "--verify",
        "--raw-wasm",
        "--skip-wasm-opt",
        "--theme-variants",
        "--no-launch",
        "--install",
        "--smoke",
        "--include-cli",
        "--version",
        "1.2.3",
        "--abi",
        "arm64-v8a,x86_64",
        "--features",
        "theme-ocean,theme-amber",
        "--device",
        "pixel-9",
        "--icon",
        "logo.png",
        "--release",
        "--plan",
        "--json",
    ])
    .unwrap();
    let plan_json: String = Cli::execute(&build_cli).unwrap();
    assert!(plan_json.contains("\"web\""));
    assert!(plan_json.contains("\"android\""));
    assert!(plan_json.contains("\"macos\""));
    assert!(plan_json.contains("\"ios-sim\""));
    let check_cli: Cli = Cli::try_parse_from([
        "euv",
        "check",
        "--target",
        "desktop,apple",
        "--deny-warnings",
        "-p",
        "euv-core",
        "-p",
        "euv-ui",
        "--plan",
        "--json",
    ])
    .unwrap();
    let check_json: String = Cli::execute(&check_cli).unwrap();
    assert!(check_json.contains("-D warnings"));
    assert!(check_json.contains("euv-core"));
    assert!(check_json.contains("euv-ui"));
    let dev_cli: Cli = Cli::try_parse_from([
        "euv",
        "dev",
        "--hot-ota",
        "--watch-ota",
        "widget.json",
        "--coop-coep",
        "--project",
        "demo-proj",
        "--channel",
        "canary",
        "--signing-key",
        "secret-key",
        "--debounce-ms",
        "80",
        "--plan",
        "--json",
    ])
    .unwrap();
    let dev_json: String = Cli::execute(&dev_cli).unwrap();
    assert!(dev_json.contains("\"enable_ota\": true"));
    let docs_wasm_cli: Cli = Cli::try_parse_from([
        "euv",
        "docs",
        "build",
        "--wasm",
        "--locale",
        "zh",
        "--release",
    ])
    .unwrap();
    assert!(matches!(
        docs_wasm_cli.get_command(),
        Commands::Docs {
            action: Some(DocsAction::Build { .. }),
            ..
        }
    ));
    let targets_cli: Cli =
        Cli::try_parse_from(["euv", "targets", "--target", "apple", "--json"]).unwrap();
    let targets_json: String = Cli::execute(&targets_cli).unwrap();
    assert!(targets_json.contains("ios-sim"));
    assert!(targets_json.contains("ipad-sim"));
    let keygen_cli: Cli =
        Cli::try_parse_from(["euv", "update", "keygen", "--bytes", "24", "--json"]).unwrap();
    let keygen_json: String = Cli::execute(&keygen_cli).unwrap();
    assert!(keygen_json.contains("\"bytes\": 24"));
    for update_args in [
        vec![
            "euv",
            "update",
            "build",
            "--package",
            "demo-widget",
            "--push",
            "--release",
        ],
        vec!["euv", "update", "dev", "--project", "demo", "--once"],
        vec!["euv", "update", "verify", "--project", "demo"],
        vec!["euv", "update", "diff", "--from", "1", "--to", "2"],
        vec!["euv", "update", "gc", "--keep", "3", "--dry-run"],
    ] {
        let parsed: Cli = Cli::try_parse_from(update_args).unwrap();
        assert!(matches!(parsed.get_command(), Commands::Update { .. }));
    }
    let clean_cli: Cli =
        Cli::try_parse_from(["euv", "clean", "--all", "--dry-run", "--json"]).unwrap();
    assert!(matches!(clean_cli.get_command(), Commands::Clean { .. }));
    let inspect_cli: Cli = Cli::try_parse_from([
        "euv",
        "inspect",
        "--url",
        "http://127.0.0.1:4174",
        "--anomalies",
        "--json",
    ])
    .unwrap();
    assert!(matches!(
        inspect_cli.get_command(),
        Commands::Inspect { .. }
    ));
    let doctor_cli: Cli =
        Cli::try_parse_from(["euv", "doctor", "--fix", "--targets", "--json"]).unwrap();
    assert!(matches!(doctor_cli.get_command(), Commands::Doctor { .. }));
}

#[test]
fn dx_config_parses_euv_toml_and_resolves_workspace_dynamically() {
    let raw_toml: &str = r#"
# Project configuration
[app]
name = "sample-app"
version = "2.3.4"
bundle_id = "com.example.sample"
package = "sample-ui"
icon = "assets/icon.png"
default_targets = [
    "web",
    "android",
    "ios-sim",
]
render = "hybrid"

[build]
out_dir = "dist/release"
base = "/sample/"
raw_wasm = false
skip_wasm_opt = true
include_cli = true
parallel = true
android_api_level = 35
android_build_tools = "35.0.0"
ios_team_id = "TEAM12345"

[ota]
project = "sample-ota"
channel = "staging"
store = ".euv-updates"
server_url = "http://127.0.0.1:8787"
proxy_base = "https://ota.example.com/euv"

[docs]
src = "docs"
out = "dist/docs"
title = "Sample Docs"
base = "/docs"
wasm = true
"#;
    let parsed: EuvProjectConfig = parse_euv_toml(raw_toml).unwrap();
    assert_eq!(
        parsed.get_app().try_get_name().as_deref(),
        Some("sample-app")
    );
    assert_eq!(parsed.get_app().try_get_version().as_deref(), Some("2.3.4"));
    assert_eq!(
        parsed.get_app().try_get_bundle_id().as_deref(),
        Some("com.example.sample")
    );
    assert_eq!(
        parsed.get_app().get_default_targets(),
        &vec![
            "web".to_string(),
            "android".to_string(),
            "ios-sim".to_string()
        ]
    );
    assert!(parsed.get_build().get_skip_wasm_opt());
    assert!(parsed.get_build().get_include_cli());
    assert!(parsed.get_build().get_parallel());
    assert_eq!(parsed.get_build().get_android_api_level(), Some(35));
    assert_eq!(
        parsed.get_ota().try_get_proxy_base().as_deref(),
        Some("https://ota.example.com/euv")
    );
    assert!(parsed.get_docs().get_wasm());
    assert_eq!(semver_to_version_code("0.49.4"), 4904);
    assert_eq!(semver_to_version_code("1.2.3-rc.1"), 10203);
    assert_eq!(semver_to_version_code("0.0.0"), 1);
    let tmp_root: PathBuf = env::temp_dir().join("euv_cli_dx_config_test");
    drop(fs::remove_dir_all(&tmp_root));
    let nested_dir: PathBuf = tmp_root.join("app/src");
    fs::create_dir_all(&nested_dir).unwrap();
    assert!(load_euv_config(&nested_dir).unwrap().is_none());
    fs::write(tmp_root.join("euv.toml"), raw_toml).unwrap();
    let loaded: LoadedEuvConfig = load_euv_config(&nested_dir).unwrap().unwrap();
    assert_eq!(loaded.get_project_root(), &tmp_root);
    assert_eq!(
        loaded.get_config().get_app().try_get_name().as_deref(),
        Some("sample-app")
    );
    fs::write(
        tmp_root.join("Cargo.toml"),
        "[workspace]\nmembers = [\"app\"]\n\n[workspace.package]\nversion = \"1.7.2\"\n",
    )
    .unwrap();
    fs::write(
        tmp_root.join("app/Cargo.toml"),
        "[package]\nname = \"demo-web\"\nversion.workspace = true\n\n[lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n",
    )
    .unwrap();
    fs::write(tmp_root.join("app/src/main.rs"), "fn main() {}\n").unwrap();
    fs::write(
        tmp_root.join("Cargo.lock"),
        "[[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.130\"\n",
    )
    .unwrap();
    let ws: WorkspaceMetadata = resolve_workspace_metadata(&nested_dir).unwrap();
    assert_eq!(ws.get_version(), "1.7.2");
    assert_eq!(ws.get_version_code(), 10702);
    assert_eq!(
        ws.try_get_wasm_bindgen_version().as_deref(),
        Some("0.2.130")
    );
    assert_eq!(ws.get_packages().len(), 1);
    let pkg: &WorkspacePackageInfo = ws.find_package("demo-web").unwrap();
    assert_eq!(pkg.get_lib_name(), "demo_web");
    assert!(pkg.get_has_cdylib());
    assert!(pkg.get_has_bin());
    assert_eq!(
        resolve_effective_package(&ws, Some(loaded.get_config()), None).as_deref(),
        Some("sample-ui")
    );
    assert_eq!(
        resolve_effective_package(&ws, None, None).as_deref(),
        Some("demo-web")
    );
    assert_eq!(
        resolve_effective_version(&nested_dir, None, None),
        "1.7.2".to_string()
    );
    assert_eq!(
        resolve_effective_version(&nested_dir, Some("9.0.1"), Some(loaded.get_config())),
        "9.0.1".to_string()
    );
    let repo_ws: WorkspaceMetadata =
        resolve_workspace_metadata(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    assert_eq!(repo_ws.get_version(), env!("CARGO_PKG_VERSION"));
    assert!(repo_ws.find_package("euv-cli").is_some());
    assert!(repo_ws.find_package("euv-showcase").is_some());
    assert!(repo_ws.find_package("euv-benchmarks").is_some());
    assert_eq!(
        resolve_effective_package(&repo_ws, None, None).as_deref(),
        Some("euv-showcase")
    );
    drop(fs::remove_dir_all(&tmp_root));
}

#[test]
fn dx_platform_resolves_simulators_groups_dedup_and_capability_probe() {
    assert_eq!(resolve_production_targets().len(), 36);
    assert_eq!(resolve_all_concrete_targets().len(), 38);
    let ios_sim_spec: TargetSpec = spec_for_platform(TargetArg::IosSim);
    assert_eq!(ios_sim_spec.get_name(), "ios-sim");
    assert_eq!(ios_sim_spec.get_rust_triple(), TRIPLE_IOS_SIM);
    let ipad_sim_spec: TargetSpec = spec_for_platform(TargetArg::IpadSim);
    assert_eq!(ipad_sim_spec.get_name(), "ipad-sim");
    assert_eq!(ipad_sim_spec.get_rust_triple(), TRIPLE_IOS_SIM);
    assert_eq!(expand_target_arg(TargetArg::Desktop).len(), 3);
    assert_eq!(expand_target_arg(TargetArg::Mobile).len(), 6);
    assert_eq!(expand_target_arg(TargetArg::Apple).len(), 6);
    assert_eq!(expand_target_arg(TargetArg::Terminal).len(), 2);
    assert_eq!(expand_target_arg(TargetArg::HarmonyAll).len(), 4);
    assert_eq!(expand_target_arg(TargetArg::Wearables).len(), 9);
    assert_eq!(expand_target_arg(TargetArg::Miniapps).len(), 13);
    assert_eq!(expand_target_arg(TargetArg::Quickapps).len(), 3);
    let deduped: Vec<TargetArg> = resolve_targets_dedup(&[
        TargetArg::Apple,
        TargetArg::Macos,
        TargetArg::IosSim,
        TargetArg::Web,
    ]);
    assert_eq!(deduped.len(), 7);
    assert_eq!(deduped[0], TargetArg::Macos);
    assert_eq!(deduped[6], TargetArg::Web);
    let plans: Vec<BuildPlan> = resolve_build_plans_for_targets(
        &[TargetArg::Web, TargetArg::Android, TargetArg::IosSim],
        HarmonyFormFactorArg::Phone,
        RenderArg::Auto,
        true,
    );
    assert_eq!(plans.len(), 3);
    assert_eq!(plans[0].get_steps()[0].get_program(), "euv");
    assert_eq!(plans[1].get_steps()[0].get_program(), "euv");
    assert_eq!(plans[2].get_steps()[0].get_program(), "euv");
    let mut linux_tools: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = linux_tools.insert("wasm-bindgen".to_string(), "0.2.130".to_string());
    let linux_probe: HostCapabilityProbe = HostCapabilityProbe::new(
        "linux".to_string(),
        "x86_64".to_string(),
        vec![TRIPLE_LINUX.to_string(), TRIPLE_WEB.to_string()],
        linux_tools,
        BTreeMap::new(),
    );
    let web_cap: TargetCapability = linux_probe.probe_target(TargetArg::Web);
    assert!(web_cap.get_ready());
    let ios_cap: TargetCapability = linux_probe.probe_target(TargetArg::IosSim);
    assert!(!ios_cap.get_host_supported());
    assert!(!ios_cap.get_ready());
    let android_cap: TargetCapability = linux_probe.probe_target(TargetArg::Android);
    assert!(android_cap.get_host_supported());
    assert!(!android_cap.get_ready());
    assert!(
        android_cap
            .get_missing_tools()
            .contains(&"ANDROID_NDK_HOME".to_string())
    );
    let (ready, skipped): (Vec<TargetArg>, Vec<TargetCapability>) =
        linux_probe.filter_buildable(&[TargetArg::Web, TargetArg::IosSim, TargetArg::Android]);
    assert_eq!(ready, vec![TargetArg::Web]);
    assert_eq!(skipped.len(), 2);
    let fixable: Vec<String> = linux_probe.missing_installable_triples();
    assert!(fixable.contains(&TRIPLE_ANDROID.to_string()));
    assert!(!fixable.contains(&TRIPLE_IOS_SIM.to_string()));
}

#[test]
fn dx_scaffold_generates_keyless_style_templates_and_euv_toml() {
    let tmp_root: PathBuf = env::temp_dir().join("euv_cli_dx_scaffold_test");
    drop(fs::remove_dir_all(&tmp_root));
    fs::create_dir_all(&tmp_root).unwrap();
    let mut app_opts: ScaffoldOptions = ScaffoldOptions::new(
        "my-app".to_string(),
        tmp_root.clone(),
        ProjectTemplateArg::App,
    );
    let _: &mut ScaffoldOptions = app_opts
        .set_bundle_id(Some("com.acme.myapp".to_string()))
        .set_euv_version(Some("0.50.0".to_string()));
    let app_report: ScaffoldReport = scaffold_with_options(&app_opts).unwrap();
    assert_eq!(app_report.get_files().len(), 6);
    let main_rs: String = fs::read_to_string(tmp_root.join("my-app/src/main.rs")).unwrap();
    assert!(main_rs.contains("style! {"));
    assert!(main_rs.contains("Width::Size(Length::Percent(100.0))"));
    assert!(main_rs.contains("style: root_style"));
    assert!(!main_rs.contains("style: {"));
    let app_euv_toml: String = fs::read_to_string(tmp_root.join("my-app/euv.toml")).unwrap();
    let parsed_app_cfg: EuvProjectConfig = parse_euv_toml(&app_euv_toml).unwrap();
    assert_eq!(
        parsed_app_cfg.get_app().try_get_bundle_id().as_deref(),
        Some("com.acme.myapp")
    );
    let web_opts: ScaffoldOptions = ScaffoldOptions::new(
        "my-web".to_string(),
        tmp_root.clone(),
        ProjectTemplateArg::Web,
    );
    let web_report: ScaffoldReport = scaffold_with_options(&web_opts).unwrap();
    assert_eq!(web_report.get_files().len(), 5);
    let web_lib: String = fs::read_to_string(tmp_root.join("my-web/src/lib.rs")).unwrap();
    assert!(web_lib.contains("#[wasm_bindgen(start)]"));
    assert!(web_lib.contains("style! {"));
    assert!(!web_lib.contains("style: {"));
    let widget_opts: ScaffoldOptions = ScaffoldOptions::new(
        "promo-widget".to_string(),
        tmp_root.clone(),
        ProjectTemplateArg::DynamicWidget,
    );
    let widget_report: ScaffoldReport = scaffold_with_options(&widget_opts).unwrap();
    assert_eq!(widget_report.get_files().len(), 5);
    let widget_lib: String = fs::read_to_string(tmp_root.join("promo-widget/src/lib.rs")).unwrap();
    assert!(widget_lib.contains("euv_abi_version"));
    assert!(widget_lib.contains("euv_render"));
    assert!(widget_lib.contains("euv_emit_ui"));
    let docs_opts: ScaffoldOptions = ScaffoldOptions::new(
        "my-docs".to_string(),
        tmp_root.clone(),
        ProjectTemplateArg::Docs,
    );
    let docs_report: ScaffoldReport = scaffold_with_options(&docs_opts).unwrap();
    assert_eq!(docs_report.get_files().len(), 6);
    let docs_md: String = fs::read_to_string(tmp_root.join("my-docs/docs/README.md")).unwrap();
    assert!(docs_md.contains("locales:"));
    let bad_opts: ScaffoldOptions = ScaffoldOptions::new(
        "../escape".to_string(),
        tmp_root.clone(),
        ProjectTemplateArg::App,
    );
    assert!(scaffold_with_options(&bad_opts).is_err());
    let summary: String = format_scaffold_report(&app_report, ProjectTemplateArg::App);
    assert!(summary.contains("Created euv project (app)"));
    drop(fs::remove_dir_all(&tmp_root));
}

#[test]
fn dx_doctor_and_targets_format_full_38_target_matrix() {
    let mut tools: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = tools.insert("rustc".to_string(), "rustc 1.92.0".to_string());
    let _: Option<String> = tools.insert("cargo".to_string(), "cargo 1.92.0".to_string());
    let _: Option<String> = tools.insert(
        "wasm-bindgen".to_string(),
        "wasm-bindgen 0.2.130".to_string(),
    );
    let probe: HostCapabilityProbe = HostCapabilityProbe::new(
        "macos".to_string(),
        "aarch64".to_string(),
        vec![TRIPLE_MACOS.to_string(), TRIPLE_WEB.to_string()],
        tools,
        BTreeMap::new(),
    );
    let report: FullDoctorReport = collect_full_doctor_report_from_probe(&probe);
    assert_eq!(report.get_tools().len(), 25);
    assert_eq!(report.get_total_target_count(), 38);
    assert!(report.get_ready_target_count() >= 3);
    let full_text: String = format_full_doctor_report(&report, false);
    assert!(full_text.contains("wasm-bindgen"));
    assert!(full_text.contains("ios-sim"));
    assert!(full_text.contains("ANDROID_NDK_HOME"));
    let ready_only_text: String = format_targets_table(report.get_targets(), true);
    assert!(ready_only_text.contains("macos"));
    assert!(ready_only_text.contains("web"));
    assert!(!ready_only_text.contains("host-os"));
}

#[test]
fn dx_clean_reclaims_caches_preserves_ota_blobs_and_supports_dry_run() {
    let tmp_root: PathBuf = env::temp_dir().join("euv_cli_dx_clean_test");
    drop(fs::remove_dir_all(&tmp_root));
    fs::create_dir_all(tmp_root.join("dist/web")).unwrap();
    fs::create_dir_all(tmp_root.join("target/mobile-hosts/android-host")).unwrap();
    fs::create_dir_all(tmp_root.join("target/euv-icon-cache")).unwrap();
    fs::create_dir_all(tmp_root.join(".euv-updates/staging/s1")).unwrap();
    fs::create_dir_all(tmp_root.join(".euv-updates/blobs/sha256")).unwrap();
    fs::write(tmp_root.join("dist/web/app.wasm"), vec![7u8; 512]).unwrap();
    fs::write(
        tmp_root.join("target/mobile-hosts/android-host/lib.so"),
        vec![3u8; 256],
    )
    .unwrap();
    fs::write(
        tmp_root.join("target/euv-icon-cache/icon.png"),
        vec![1u8; 128],
    )
    .unwrap();
    fs::write(
        tmp_root.join(".euv-updates/staging/s1/manifest.json"),
        b"{}",
    )
    .unwrap();
    fs::write(
        tmp_root.join(".euv-updates/blobs/sha256/keep"),
        b"published-blob",
    )
    .unwrap();
    let dry_report: CleanReport =
        execute_clean(&CleanOptions::new(tmp_root.clone(), false, true)).unwrap();
    assert!(dry_report.get_dry_run());
    assert_eq!(dry_report.get_entries().len(), 4);
    assert_eq!(dry_report.get_total_bytes_reclaimed(), 512 + 256 + 128 + 2);
    assert!(tmp_root.join("dist/web/app.wasm").is_file());
    let dry_text: String = format_clean_report(&dry_report);
    assert!(dry_text.contains("dry-run"));
    let live_report: CleanReport =
        execute_clean(&CleanOptions::new(tmp_root.clone(), false, false)).unwrap();
    assert!(!live_report.get_dry_run());
    assert!(!tmp_root.join("dist").exists());
    assert!(!tmp_root.join("target/mobile-hosts").exists());
    assert!(!tmp_root.join("target/euv-icon-cache").exists());
    assert!(!tmp_root.join(".euv-updates/staging").exists());
    assert!(tmp_root.join(".euv-updates/blobs/sha256/keep").is_file());
    let empty_report: CleanReport =
        execute_clean(&CleanOptions::new(tmp_root.clone(), false, false)).unwrap();
    assert!(empty_report.get_entries().is_empty());
    assert!(format_clean_report(&empty_report).contains("Nothing to clean"));
    drop(fs::remove_dir_all(&tmp_root));
}

#[test]
fn dx_completions_generate_valid_scripts_for_all_four_shells() {
    let bash_script: String = generate_completions(ShellKindArg::Bash);
    assert!(bash_script.contains("complete -F _euv_completions euv"));
    assert!(bash_script.contains("ios-sim"));
    assert!(bash_script.contains("harmony-all"));
    assert!(bash_script.contains("completions"));
    let zsh_script: String = generate_completions(ShellKindArg::Zsh);
    assert!(zsh_script.contains("#compdef euv"));
    assert!(zsh_script.contains("inspect"));
    assert!(zsh_script.contains("keygen"));
    let fish_script: String = generate_completions(ShellKindArg::Fish);
    assert!(fish_script.contains("complete -c euv"));
    assert!(fish_script.contains("dynamic-widget"));
    let ps_script: String = generate_completions(ShellKindArg::Powershell);
    assert!(ps_script.contains("Register-ArgumentCompleter"));
    assert!(ps_script.contains("'wearables'"));
    assert!(ps_script.contains("elseif ($tokens[1] -eq 'docs')"));
    assert!(ps_script.contains("'build', 'dev'"));
}

#[test]
fn dx_inspect_queries_live_bridge_and_audits_dist_release_manifest() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();
    let server_thread: JoinHandle<()> = thread::spawn(move || {
        for _ in 0..2 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut req_buf: [u8; 512] = [0u8; 512];
            let read_len: usize = stream.read(&mut req_buf).unwrap_or(0);
            let req_text: String = String::from_utf8_lossy(&req_buf[..read_len]).into_owned();
            let body: &str = if req_text.contains("/ai/health") {
                "{\"status\":\"ok\"}"
            } else {
                "{\"protocol\":\"euv.ai.schema.v2\",\"active_route\":\"/charts\",\"nodes\":[{\"id\":1},{\"id\":2}],\"anomalies\":[{\"rule\":\"overflow\",\"message\":\"card clipped\"},{\"rule\":\"contrast\",\"message\":\"low contrast\"}]}"
            };
            let resp: String = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _: io::Result<()> = stream.write_all(resp.as_bytes());
        }
    });
    let live_url: String = format!("http://{addr}");
    let live_report: LiveInspectReport = inspect_live_bridge(&live_url).unwrap();
    drop(server_thread.join());
    assert!(live_report.get_reachable());
    assert_eq!(live_report.get_health_status(), "ok");
    assert_eq!(live_report.get_protocol_version(), "euv.ai.schema.v2");
    assert_eq!(live_report.get_active_route(), "/charts");
    assert_eq!(live_report.get_node_count(), 2);
    assert_eq!(live_report.get_anomaly_count(), 2);
    let formatted_live: String = format_live_inspect_report(&live_report, false);
    let expected_rule_count: usize = euv_automation::UiAnomalyRule::ALL.len();
    assert!(formatted_live.contains(&format!(
        "  anomaly rules: {expected_rule_count} anomalies: 2\n"
    )));
    assert!(formatted_live.contains("[overflow] card clipped"));
    let tmp_dist: PathBuf = env::temp_dir().join("euv_cli_dx_inspect_dist_test");
    drop(fs::remove_dir_all(&tmp_dist));
    fs::create_dir_all(&tmp_dist).unwrap();
    let html_bytes: &[u8] = b"<!DOCTYPE html><html><body>ok</body></html>";
    let wasm_bytes: &[u8] = b"\0asm\x01\0\0\0";
    fs::write(tmp_dist.join("index.html"), html_bytes).unwrap();
    fs::write(tmp_dist.join("app.wasm"), wasm_bytes).unwrap();
    let manifest_json: String = format!(
        "{{\n  \"format\": 1,\n  \"version\": \"1.0.0\",\n  \"files\": [\n    {{\"path\": \"app.wasm\", \"sha256\": \"{}\", \"size\": {}}},\n    {{\"path\": \"index.html\", \"sha256\": \"{}\", \"size\": {}}}\n  ]\n}}\n",
        DynamicCrypto::sha256_hex(wasm_bytes),
        wasm_bytes.len(),
        DynamicCrypto::sha256_hex(html_bytes),
        html_bytes.len()
    );
    fs::write(tmp_dist.join("euv-release.json"), manifest_json).unwrap();
    let dist_ok: DistInspectReport = inspect_dist_directory(&tmp_dist).unwrap();
    assert!(dist_ok.get_zero_js_compliant());
    assert!(dist_ok.get_manifest_present());
    assert!(dist_ok.get_manifest_verified());
    assert_eq!(dist_ok.try_get_manifest_version().as_deref(), Some("1.0.0"));
    assert!(format_dist_inspect_report(&dist_ok).contains("zero-js: [PASS]"));
    fs::write(tmp_dist.join("app.wasm"), b"\0asm\x01\0\0\x09tampered").unwrap();
    fs::write(tmp_dist.join("leak.js"), b"console.log(1);").unwrap();
    let dist_bad: DistInspectReport = inspect_dist_directory(&tmp_dist).unwrap();
    assert!(!dist_bad.get_zero_js_compliant());
    assert_eq!(dist_bad.get_js_files(), &vec!["leak.js".to_string()]);
    assert!(!dist_bad.get_manifest_verified());
    assert!(!dist_bad.get_manifest_errors().is_empty());
    drop(fs::remove_dir_all(&tmp_dist));
}

#[test]
fn dx_output_and_fmt_manifest_path_helpers_work() {
    assert_eq!(format_duration_ms(45), "45ms");
    assert_eq!(format_duration_ms(1_520), "1.52s");
    assert_eq!(format_duration_ms(125_000), "2m 05s");
    assert_eq!(format_bytes_human(512), "512 B");
    assert_eq!(format_bytes_human(2048), "2.0 KiB");
    let steps: Vec<StepTiming> = vec![
        StepTiming::new(
            "web".to_string(),
            StatusBadge::Pass,
            450,
            "dist/web".to_string(),
        ),
        StepTiming::new(
            "ios-sim".to_string(),
            StatusBadge::Skip,
            0,
            "macos".to_string(),
        ),
    ];
    let summary: String = format_step_summary(&steps);
    assert!(summary.contains("PASS"));
    assert!(summary.contains("SKIP"));
    assert!(summary.contains("Summary: 1 passed, 1 skipped, 0 failed"));
    let tmp_fmt: PathBuf = env::temp_dir().join("euv_cli_dx_fmt_manifest_test");
    drop(fs::remove_dir_all(&tmp_fmt));
    fs::create_dir_all(&tmp_fmt).unwrap();
    assert!(resolve_cargo_fmt_manifest_path(&tmp_fmt).is_none());
    let manifest: PathBuf = tmp_fmt.join("Cargo.toml");
    fs::write(
        &manifest,
        "[package]\nname = \"tmp\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();
    assert_eq!(
        resolve_cargo_fmt_manifest_path(&tmp_fmt).as_deref(),
        Some(manifest.as_path())
    );
    assert_eq!(
        resolve_cargo_fmt_manifest_path(&manifest).as_deref(),
        Some(manifest.as_path())
    );
    let args: Vec<String> = build_cargo_fmt_args(&manifest, true);
    assert!(args.contains(&"--manifest-path".to_string()));
    assert!(args.contains(&"--check".to_string()));
    let store_dir: PathBuf = tmp_fmt.join("ota-store");
    let init_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "init",
        "--store",
        store_dir.to_str().unwrap(),
        "--project",
        "demo",
        "--channel",
        "dev",
        "--json",
    ])
    .unwrap();
    let init_out: String = Cli::execute(&init_cli).unwrap();
    assert!(init_out.contains("\"project\": \"demo\""));
    assert!(store_dir.join("blobs/sha256").is_dir());
    drop(fs::remove_dir_all(&tmp_fmt));
}

#[test]
fn round10_cli_plugin_lifecycle_and_bench_regression_gate() {
    let tmp_root: PathBuf = env::temp_dir().join("euv_cli_round10_plugin_bench_test");
    drop(fs::remove_dir_all(&tmp_root));
    fs::create_dir_all(&tmp_root).unwrap();
    let plugin_a_dir: PathBuf = tmp_root.join("alpha");
    let init_a: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "init",
        "Alpha Charts",
        "--path",
        plugin_a_dir.to_str().unwrap(),
    ])
    .unwrap();
    let init_a_out: String = Cli::execute(&init_a).unwrap();
    assert!(init_a_out.contains("com.euv.plugin.alpha-charts"));
    assert!(Cli::execute(&init_a).is_err());
    let plugin_b_dir: PathBuf = tmp_root.join("beta");
    let init_b: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "init",
        "Beta Exporter",
        "--id",
        "com.acme.beta",
        "--path",
        plugin_b_dir.to_str().unwrap(),
        "--min-euv-version",
        "0.77.0",
        "--json",
    ])
    .unwrap();
    let init_b_out: String = Cli::execute(&init_b).unwrap();
    assert!(init_b_out.contains("\"com.acme.beta\""));
    let bad_init: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "init",
        "Bad",
        "--id",
        "invalid id!",
        "--path",
        tmp_root.join("bad").to_str().unwrap(),
    ])
    .unwrap();
    assert!(Cli::execute(&bad_init).is_err());
    let bad_min: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "init",
        "BadMin",
        "--min-euv-version",
        "bad",
        "--path",
        tmp_root.join("bad-min").to_str().unwrap(),
    ])
    .unwrap();
    assert!(Cli::execute(&bad_min).is_err());
    let val_ok: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "validate",
        "--path",
        plugin_b_dir.to_str().unwrap(),
        "--host-version",
        "0.77.12",
    ])
    .unwrap();
    let val_ok_out: String = Cli::execute(&val_ok).unwrap();
    assert!(val_ok_out.contains("[COMPATIBLE]"));
    let val_fail: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "validate",
        "--path",
        plugin_b_dir
            .join(PLUGIN_MANIFEST_FILENAME)
            .to_str()
            .unwrap(),
        "--host-version",
        "0.70.0",
        "--json",
    ])
    .unwrap();
    assert!(Cli::execute(&val_fail).is_err());
    let val_missing: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "validate",
        "--path",
        tmp_root.join("missing.json").to_str().unwrap(),
    ])
    .unwrap();
    assert!(Cli::execute(&val_missing).is_err());
    let list_cli: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "list",
        "--path",
        tmp_root.to_str().unwrap(),
        "--host-version",
        "0.77.12",
    ])
    .unwrap();
    let list_out: String = Cli::execute(&list_cli).unwrap();
    let pos_acme: usize = list_out.find("com.acme.beta").unwrap();
    let pos_alpha: usize = list_out.find("com.euv.plugin.alpha-charts").unwrap();
    assert!(pos_acme < pos_alpha);
    let list_json: Cli = Cli::try_parse_from([
        "euv",
        "plugin",
        "list",
        "--path",
        tmp_root.to_str().unwrap(),
        "--host-version",
        "0.77.12",
        "--json",
    ])
    .unwrap();
    assert!(Cli::execute(&list_json).unwrap().contains("\"plugins\""));
    let base_json: PathBuf = tmp_root.join("baseline.json");
    let cur_pass_json: PathBuf = tmp_root.join("current_pass.json");
    let cur_reg_json: PathBuf = tmp_root.join("current_regress.json");
    let empty_json: PathBuf = tmp_root.join("empty.json");
    fs::write(
        &base_json,
        r#"{"suites":{"perf":{"frame_p95_ms":{"value":4.0},"ttff_ms":{"value":12.0}}}}"#,
    )
    .unwrap();
    fs::write(
        &cur_pass_json,
        r#"{"suites":{"perf":{"frame_p95_ms":{"value":3.8},"ttff_ms":{"value":12.6}}}}"#,
    )
    .unwrap();
    fs::write(
        &cur_reg_json,
        r#"{"suites":{"perf":{"frame_p95_ms":{"value":5.5},"ttff_ms":{"value":12.0}}}}"#,
    )
    .unwrap();
    fs::write(&empty_json, r#"{"metrics":{}}"#).unwrap();
    let bench_ok: Cli = Cli::try_parse_from([
        "euv",
        "bench",
        "--current",
        cur_pass_json.to_str().unwrap(),
        "--compare",
        base_json.to_str().unwrap(),
        "--max-regression-pct",
        "10",
    ])
    .unwrap();
    let bench_ok_out: String = Cli::execute(&bench_ok).unwrap();
    assert!(bench_ok_out.contains("[PASS]"));
    let bench_json: Cli = Cli::try_parse_from([
        "euv",
        "bench",
        "--current",
        cur_pass_json.to_str().unwrap(),
        "--compare",
        base_json.to_str().unwrap(),
        "--json",
    ])
    .unwrap();
    assert!(
        Cli::execute(&bench_json)
            .unwrap()
            .contains("\"passed\": true")
    );
    let bench_reg: Cli = Cli::try_parse_from([
        "euv",
        "bench",
        "--current",
        cur_reg_json.to_str().unwrap(),
        "--compare",
        base_json.to_str().unwrap(),
        "--max-regression-pct",
        "10",
    ])
    .unwrap();
    let bench_reg_err: String = Cli::execute(&bench_reg).unwrap_err().to_string();
    assert!(bench_reg_err.contains("[REGRESS]"));
    let bench_empty: Cli = Cli::try_parse_from([
        "euv",
        "bench",
        "--current",
        empty_json.to_str().unwrap(),
        "--compare",
        base_json.to_str().unwrap(),
    ])
    .unwrap();
    assert!(Cli::execute(&bench_empty).is_err());
    let bench_missing: Cli = Cli::try_parse_from([
        "euv",
        "bench",
        "--current",
        tmp_root.join("no.json").to_str().unwrap(),
        "--compare",
        base_json.to_str().unwrap(),
    ])
    .unwrap();
    assert!(Cli::execute(&bench_missing).is_err());
    assert_eq!(derive_plugin_id("   "), "com.euv.plugin.sample");
    drop(fs::remove_dir_all(&tmp_root));
}
