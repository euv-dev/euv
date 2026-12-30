use super::*;

#[test]
fn cli_parses_all_subcommands_and_resolves_seven_platform_plans() {
    let parsed_build: Cli = Cli::try_parse_from([
        "euv",
        "build",
        "--target",
        "all",
        "--render",
        "hybrid",
        "--release",
        "--plan",
    ])
    .unwrap();
    let json: String = Cli::execute(&parsed_build).unwrap();
    assert!(json.contains(TRIPLE_WEB));
    assert!(json.contains(TRIPLE_ANDROID));
    assert!(json.contains(TRIPLE_IOS));
    assert!(json.contains(target_triple_for_host(TargetArg::Macos)));
    assert!(json.contains(target_triple_for_host(TargetArg::Windows)));
    assert!(json.contains(target_triple_for_host(TargetArg::Linux)));
    let plans: Vec<BuildPlan> = resolve_build_plans(TargetArg::All, RenderArg::Hybrid, true);
    assert_eq!(plans.len(), 36);
    let check_steps: Vec<BuildStep> = Cli::resolve_check_steps(TargetArg::All, Some("euv-core"));
    assert_eq!(check_steps.len(), 9);
    let run_step: BuildStep = resolve_run_step(
        TargetArg::Macos,
        RenderArg::Software,
        false,
        Some("euv-showcase"),
    );
    assert!(
        run_step
            .get_args()
            .iter()
            .any(|text_value: &String| text_value == "--software")
    );
}

#[test]
fn cli_doctor_and_project_scaffolding_work_end_to_end() {
    let report: DoctorReport = Cli::collect_doctor_report();
    assert_eq!(report.get_targets().len(), 36);
    assert!(report.get_rustc_version().contains("rustc"));
    let formatted: String = Cli::format_doctor_report(&report);
    assert!(formatted.contains("macos"));
    assert!(formatted.contains("harmony"));
    assert!(formatted.contains("wearos"));
    assert!(formatted.contains("vivo-watch"));
    assert!(formatted.contains("oppo-watch"));
    assert!(formatted.contains("garmin"));
    assert!(formatted.contains("zeppos"));
    assert!(formatted.contains("wechat"));
    assert!(formatted.contains("quickapp"));
    assert!(formatted.contains("tui"));
    assert!(formatted.contains("cli"));
    let temp_root: PathBuf = env::temp_dir().join("euv_cli_scaffold_test");
    drop(fs::remove_dir_all(&temp_root));
    fs::create_dir_all(&temp_root).unwrap();
    let scaffold: ScaffoldReport = Cli::scaffold_project(&temp_root, "demo-app").unwrap();
    assert_eq!(scaffold.get_files().len(), 3);
    for file in scaffold.get_files().iter() {
        assert!(Path::new(file).exists());
    }
    let cargo_toml: String = fs::read_to_string(temp_root.join("demo-app/Cargo.toml")).unwrap();
    assert!(cargo_toml.contains(env!("CARGO_PKG_VERSION")));
    drop(fs::remove_dir_all(&temp_root));
}

#[test]
fn cli_web_bundler_emits_zero_js_files_and_valid_html_wasm_bundle() {
    let temp_dir: PathBuf = env::temp_dir().join("euv_cli_zero_js_web_test");
    drop(fs::remove_dir_all(&temp_dir));
    fs::create_dir_all(&temp_dir).unwrap();
    fs::write(temp_dir.join("app_bg.wasm"), b"\0asm\x01\0\0\0").unwrap();
    fs::write(
        temp_dir.join("app.js"),
        "export function helper() {}\nasync function __wbg_init(p) { const u = new URL(\"app_bg.wasm\", import.meta.url); return u; }\nexport { __wbg_init as default };\n",
    )
    .unwrap();
    fs::write(
        temp_dir.join("app.d.ts"),
        "export function helper(): void;\n",
    )
    .unwrap();
    fs::write(temp_dir.join("package.json"), "{}").unwrap();
    let index_path: PathBuf = package_zero_js_web_bundle(&temp_dir, "Zero <JS> App").unwrap();
    assert!(index_path.exists());
    let html: String = fs::read_to_string(&index_path).unwrap();
    assert!(html.contains("<title>Zero &lt;JS&gt; App</title>"));
    assert!(html.contains(
        "<link rel=\"icon\" type=\"image/png\" sizes=\"192x192\" href=\"data:image/png;base64,"
    ));
    assert!(html.contains("<img src=\"data:image/png;base64,"));
    assert!(!html.contains("<svg"));
    assert!(html.contains("const __euvWasmUrl='./app_bg.wasm';"));
    assert!(html.contains("WebAssembly.compileStreaming"));
    assert!(html.contains("euv_launch_bg"));
    assert!(html.contains("id=\"euv-wasm-loader\""));
    assert!(html.contains("const __euvWasmBytes=8;"));
    assert!(html.contains("content-encoding"));
    assert!(html.contains("Math.max(expectedTotal,loaded)"));
    assert!(html.contains("prefers-color-scheme:light"));
    assert!(html.contains("resp.body.getReader"));
    assert!(html.contains("Starting WebAssembly"));
    assert!(html.contains("__euvLoader.remove()"));
    assert!(!html.contains("import.meta.url"));
    assert!(!html.contains("export {"));
    let mut files: Vec<String> = Vec::new();
    for entry_res in fs::read_dir(&temp_dir).unwrap() {
        let entry: DirEntry = entry_res.unwrap();
        files.push(entry.file_name().to_string_lossy().into_owned());
    }
    assert!(
        files
            .iter()
            .all(|text_value: &String| !text_value.ends_with(".js")
                && !text_value.ends_with(".d.ts"))
    );
    assert!(files.contains(&"index.html".to_string()));
    assert!(files.contains(&"app_bg.wasm".to_string()));
    assert_eq!(files.len(), 2);
    drop(fs::remove_dir_all(&temp_dir));
}

#[test]
fn cli_docs_command_builds_all_project_markdown_and_skips_ignored_dirs() {
    let base: PathBuf = env::temp_dir().join("euv_cli_docs_build_e2e");
    drop(fs::remove_dir_all(&base));
    let src: PathBuf = base.join("project");
    let out: PathBuf = base.join("out");
    fs::create_dir_all(src.join("guide")).unwrap();
    fs::create_dir_all(src.join("api")).unwrap();
    fs::create_dir_all(src.join("target")).unwrap();
    fs::create_dir_all(src.join("img")).unwrap();
    fs::write(
        src.join("README.md"),
        "---\nsite:\n  title: Acme Euv Docs\n  description: Zero-JS Rust docs\n---\n\n# Welcome\n\nRoot project docs.\n",
    )
    .unwrap();
    fs::write(
        src.join("guide/getting-started.md"),
        "# Getting Started\n\n> Install `euv` CLI first.\n\n| Command | Purpose |\n| --- | --- |\n| euv docs | Build all Markdown |\n",
    )
    .unwrap();
    fs::write(
        src.join("api/runtime.md"),
        "# Runtime API\n\n```rust\nlet sig: Signal<i32> = Signal::new(1);\n```\n",
    )
    .unwrap();
    fs::write(
        src.join("target/ignored.md"),
        "# Ignored Build Artifact\n\nMust never appear.\n",
    )
    .unwrap();
    fs::write(src.join("img/logo.svg"), "<svg></svg>").unwrap();
    let parsed: Cli = Cli::try_parse_from([
        "euv",
        "docs",
        "build",
        src.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
    ])
    .unwrap();
    let json: String = Cli::execute(&parsed).unwrap();
    assert!(json.contains("\"page_count\": 3"));
    assert!(out.join("index.html").exists());
    assert!(out.join("guide/getting-started/index.html").exists());
    assert!(out.join("api/runtime/index.html").exists());
    assert!(out.join("search-index.json").exists());
    assert!(out.join("sitemap.xml").exists());
    assert!(out.join("img/logo.svg").exists());
    assert!(!out.join("target/ignored.html").exists());
    let home_html: String = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(home_html.contains("Acme Euv Docs"));
    assert!(home_html.contains("Getting Started"));
    assert!(home_html.contains("Runtime API"));
    assert!(!home_html.contains("Ignored Build Artifact"));
    assert!(!home_html.contains(HMR_ENDPOINT));
    let guide_html: String =
        fs::read_to_string(out.join("guide/getting-started/index.html")).unwrap();
    assert!(guide_html.contains("<table>"));
    assert!(guide_html.contains("<blockquote>"));
    assert!(guide_html.contains("<code>euv</code>"));
    let direct_once_cli: Cli = Cli::try_parse_from([
        "euv",
        "docs",
        src.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--watch",
        "--port",
        "0",
        "--once",
    ])
    .unwrap();
    let direct_once_json: String = Cli::execute(&direct_once_cli).unwrap();
    assert!(direct_once_json.contains("\"mode\": \"docs\""));
    assert!(direct_once_json.contains("\"page_count\": 3"));
    drop(fs::remove_dir_all(&base));
}

#[test]
fn cli_dev_server_supports_live_file_watch_sse_hot_reload_and_dynamic_wasm_ota() {
    let base: PathBuf = env::temp_dir().join("euv_cli_hot_reload_e2e");
    drop(fs::remove_dir_all(&base));
    let src: PathBuf = base.join("site");
    let out: PathBuf = base.join("dist");
    fs::create_dir_all(src.join("guide")).unwrap();
    fs::write(src.join("README.md"), "# Home\n\nInitial docs home.\n").unwrap();
    let hot_md: PathBuf = src.join("guide/hot.md");
    fs::write(&hot_md, "# Hot Reload\n\nVERSION_ALPHA_MARKER\n").unwrap();
    let dev_plan_cli: Cli =
        Cli::try_parse_from(["euv", "dev", "--target", "web", "--port", "9090", "--plan"]).unwrap();
    let dev_plan_json: String = Cli::execute(&dev_plan_cli).unwrap();
    assert!(dev_plan_json.contains("\"port\": 9090"));
    assert!(dev_plan_json.contains("\"enable_ota\": true"));
    let dev_no_ota_cli: Cli =
        Cli::try_parse_from(["euv", "dev", "--target", "web", "--ota=false", "--plan"]).unwrap();
    let dev_no_ota_json: String = Cli::execute(&dev_no_ota_cli).unwrap();
    assert!(dev_no_ota_json.contains("\"enable_ota\": false"));
    let run_watch_cli: Cli = Cli::try_parse_from([
        "euv",
        "run",
        "--release",
        "--watch",
        "--port",
        "9091",
        "--plan",
    ])
    .unwrap();
    let run_watch_json: String = Cli::execute(&run_watch_cli).unwrap();
    assert!(run_watch_json.contains("\"port\": 9091"));
    assert!(run_watch_json.contains("\"release\": true"));
    let mut config_spec: DevServerConfig = DevServerConfig::default();
    config_spec
        .set_target(DevTargetArg::Docs)
        .set_src_dir(src.clone())
        .set_out_dir(out.clone())
        .set_title(Some("Hot Reload Docs".to_string()))
        .set_base_url("/docs".to_string())
        .set_port(0)
        .set_poll_ms(60)
        .set_enable_ota(true);
    let mut handle: DevServerHandle = Cli::start_dev_server(config_spec).unwrap();
    let addr: SocketAddr = handle.address();
    let options_resp: String = http_request_string(addr, "OPTIONS", "/docs/guide/hot/");
    assert!(options_resp.contains("204 No Content"));
    let head_resp: String = http_request_string(addr, "HEAD", "/docs/guide/hot/");
    assert!(head_resp.contains("200 OK"));
    assert!(!head_resp.contains("VERSION_ALPHA_MARKER"));
    let initial_page: String = http_get_string(addr, "/docs/guide/hot/");
    assert!(initial_page.contains("200 OK"));
    assert!(initial_page.contains("VERSION_ALPHA_MARKER"));
    assert!(initial_page.contains(HMR_ENDPOINT));
    let ota_manifest_v1: String = http_get_string(addr, OTA_MANIFEST_ENDPOINT);
    assert!(ota_manifest_v1.contains("\"version\": 1"));
    let ota_wasm_resp: Vec<u8> = http_get_bytes(addr, OTA_MODULE_ENDPOINT);
    let body_pos: usize = ota_wasm_resp
        .windows(4)
        .position(|width_val: &[u8]| width_val == b"\r\n\r\n")
        .unwrap()
        + 4;
    let wasm_payload: &[u8] = &ota_wasm_resp[body_pos..];
    assert!(wasm_payload.starts_with(b"\0asm\x01\0\0\0"));
    let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    sse_stream
        .write_all(format!("GET {HMR_ENDPOINT} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes())
        .unwrap();
    let mut sse_reader: BufReader<TcpStream> = BufReader::new(sse_stream);
    let mut header_line: String = String::new();
    let _: usize = sse_reader.read_line(&mut header_line).unwrap();
    assert!(header_line.contains("200 OK"));
    loop {
        let mut line: String = String::new();
        let item_count: usize = sse_reader.read_line(&mut line).unwrap();
        if item_count == 0 || line.starts_with(": connected") {
            break;
        }
    }
    thread::sleep(Duration::from_millis(80));
    fs::write(&hot_md, "# Hot Reload\n\nVERSION_BETA_HOT_UPDATED\n").unwrap();
    let mut saw_reload: bool = false;
    for _ in 0..40 {
        let mut line: String = String::new();
        match sse_reader.read_line(&mut line) {
            Ok(0) => break,
            Ok(_) => {
                if line.contains("event: reload") {
                    saw_reload = true;
                    break;
                }
            }
            Err(_) => break,
        }
    }
    assert!(saw_reload, "expected live SSE reload event after file edit");
    assert!(handle.revision() >= 2);
    let updated_page: String = http_get_string(addr, "/docs/guide/hot/");
    assert!(updated_page.contains("VERSION_BETA_HOT_UPDATED"));
    let ota_manifest_v2: String = http_get_string(addr, OTA_MANIFEST_ENDPOINT);
    assert!(ota_manifest_v2.contains("\"version\": 2"));
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn cli_fmt_normalizes_euv_macros_and_is_double_idempotent() {
    let messy: &str = "fn demo() -> NodeId {\n    view! {\ncolumn {\nwidth: Length::Percent(100.0)\ntext {\n\"Hi\"\n}\n}\n    }\n}\n";
    let (once, hits1): (String, usize) = Cli::format_euv_macros_in_source(messy);
    assert_eq!(hits1, 1);
    assert!(once.contains("        column {\n            width: Length::Percent(100.0)\n"));
    let (twice, hits2): (String, usize) = Cli::format_euv_macros_in_source(&once);
    assert_eq!(hits2, 0);
    assert_eq!(once, twice);
    let tmp: PathBuf = env::temp_dir().join("euv_cli_fmt_test_dir");
    drop(fs::remove_dir_all(&tmp));
    fs::create_dir_all(&tmp).unwrap();
    let sample_rs: PathBuf = tmp.join("sample.rs");
    fs::write(&sample_rs, messy).unwrap();
    let parsed_write: Cli = Cli::try_parse_from([
        "euv",
        "fmt",
        "--macros-only",
        "--path",
        tmp.to_str().unwrap(),
    ])
    .unwrap();
    let out1: String = Cli::execute(&parsed_write).unwrap();
    assert!(out1.contains("\"files_formatted\": 1"));
    let parsed_check: Cli = Cli::try_parse_from([
        "euv",
        "fmt",
        "--macros-only",
        "--check",
        "--path",
        tmp.to_str().unwrap(),
    ])
    .unwrap();
    let out2: String = Cli::execute(&parsed_check).unwrap();
    assert!(out2.contains("\"files_formatted\": 0"));
    drop(fs::remove_dir_all(&tmp));
    let compound_src: &str = "fn demo() -> NodeId {\n    view! {\n        column {\n            text {\n                { move || {\n                        let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();\n                        if entries.is_empty() {\n                            LIFECYCLE_ACTIVE_DEFAULT.to_string()\n                        } else {\n                            format!(\"Cached Routes: {}\", entries.len())\n                        }\n                } }\n            }\n        }\n    }\n}\n";
    let expected_compound: &str = "fn demo() -> NodeId {\n    view! {\n        column {\n            text {\n                { move || {\n                    let entries: Vec<EuvRouteLifecycleEntry> = entries_sig.get();\n                    if entries.is_empty() {\n                        LIFECYCLE_ACTIVE_DEFAULT.to_string()\n                    } else {\n                        format!(\"Cached Routes: {}\", entries.len())\n                    }\n                } }\n            }\n        }\n    }\n}\n";
    let (fmt_compound, hits_c1): (String, usize) = Cli::format_euv_macros_in_source(compound_src);
    assert_eq!(hits_c1, 1);
    assert_eq!(fmt_compound, expected_compound);
    let (fmt_compound_2, hits_c2): (String, usize) =
        Cli::format_euv_macros_in_source(&fmt_compound);
    assert_eq!(hits_c2, 0);
    assert_eq!(fmt_compound_2, expected_compound);
    let unified_tmp: PathBuf = env::temp_dir().join("euv_cli_unified_fmt_test_dir");
    drop(fs::remove_dir_all(&unified_tmp));
    fs::create_dir_all(&unified_tmp).unwrap();
    let sample_md: PathBuf = unified_tmp.join("README.md");
    let sample_yml: PathBuf = unified_tmp.join("ci.yml");
    let sample_rs2: PathBuf = unified_tmp.join("ui.rs");
    fs::write(&sample_md, "# Title\n\n| A | B |\n|---|---|\n| 1 | 2 |\n").unwrap();
    fs::write(&sample_yml, "name: \"CI\"\non:\n- push\n").unwrap();
    fs::write(&sample_rs2, messy).unwrap();
    let unified_write: Cli =
        Cli::try_parse_from(["euv", "fmt", "--path", unified_tmp.to_str().unwrap()]).unwrap();
    let unified_out: String = Cli::execute(&unified_write).unwrap();
    assert!(unified_out.contains("\"text_files_formatted\": 2"));
    assert!(unified_out.contains("\"files_formatted\": 1"));
    let formatted_md: String = fs::read_to_string(&sample_md).unwrap();
    let formatted_yml: String = fs::read_to_string(&sample_yml).unwrap();
    assert!(formatted_md.contains("| --- | --- |"));
    assert!(formatted_yml.contains("name: 'CI'"));
    assert!(formatted_yml.contains("  - push"));
    let unified_check: Cli = Cli::try_parse_from([
        "euv",
        "fmt",
        "--check",
        "--path",
        unified_tmp.to_str().unwrap(),
    ])
    .unwrap();
    let check_out: String = Cli::execute(&unified_check).unwrap();
    assert!(check_out.contains("\"text_files_formatted\": 0"));
    assert!(check_out.contains("\"files_formatted\": 0"));
    drop(fs::remove_dir_all(&unified_tmp));
}

fn http_request_bytes(addr: SocketAddr, method: &str, path: &str) -> Vec<u8> {
    let mut stream: TcpStream = TcpStream::connect(addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .write_all(
            format!("{method} {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
                .as_bytes(),
        )
        .unwrap();
    let mut buf: Vec<u8> = Vec::new();
    let _: usize = io::Read::read_to_end(&mut stream, &mut buf).unwrap();
    buf
}

fn http_request_string(addr: SocketAddr, method: &str, path: &str) -> String {
    String::from_utf8_lossy(&http_request_bytes(addr, method, path)).into_owned()
}

fn http_get_bytes(addr: SocketAddr, path: &str) -> Vec<u8> {
    http_request_bytes(addr, "GET", path)
}

fn http_get_string(addr: SocketAddr, path: &str) -> String {
    http_request_string(addr, "GET", path)
}

#[test]
fn cli_parses_and_plans_all_extended_multi_platform_targets() {
    let extended_targets: [&str; 20] = [
        "tui",
        "cli",
        "wearos",
        "watchos",
        "harmony-wearable",
        "vela",
        "vivo-watch",
        "oppo-watch",
        "garmin",
        "zeppos",
        "wearable",
        "harmony",
        "wechat",
        "alipay",
        "douyin",
        "baidu",
        "qq",
        "kuaishou",
        "harmony-atomic",
        "quickapp",
    ];
    for target_name in extended_targets.iter() {
        let build_cli: Cli = Cli::try_parse_from([
            "euv",
            "build",
            "--target",
            target_name,
            "--release",
            "--plan",
        ])
        .unwrap();
        let build_json: String = Cli::execute(&build_cli).unwrap();
        assert!(build_json.contains(target_name));
        let run_cli: Cli =
            Cli::try_parse_from(["euv", "run", "--target", target_name, "--plan"]).unwrap();
        let run_json: String = Cli::execute(&run_cli).unwrap();
        assert!(!run_json.is_empty());
        let check_cli: Cli =
            Cli::try_parse_from(["euv", "check", "--target", target_name, "--plan"]).unwrap();
        let check_json: String = Cli::execute(&check_cli).unwrap();
        assert!(check_json.contains("check"));
    }
    let harmony_car_cli: Cli = Cli::try_parse_from([
        "euv",
        "build",
        "--target",
        "harmony",
        "--form-factor",
        "car",
        "--plan",
    ])
    .unwrap();
    let harmony_car_json: String = Cli::execute(&harmony_car_cli).unwrap();
    assert!(harmony_car_json.contains("scripts/build/build-harmony.sh"));
    assert!(harmony_car_json.contains("\"car\""));
    let wechat_cli: Cli =
        Cli::try_parse_from(["euv", "build", "--target", "wechat", "--plan"]).unwrap();
    let wechat_json: String = Cli::execute(&wechat_cli).unwrap();
    assert!(wechat_json.contains("scripts/build/build-miniapp.sh"));
    assert!(wechat_json.contains("\"wechat\""));
    let quickapp_cli: Cli =
        Cli::try_parse_from(["euv", "build", "--target", "quickapp", "--plan"]).unwrap();
    let quickapp_json: String = Cli::execute(&quickapp_cli).unwrap();
    assert!(quickapp_json.contains("scripts/build/build-quickapp.sh"));
    let wearos_cli: Cli =
        Cli::try_parse_from(["euv", "build", "--target", "wearos", "--plan"]).unwrap();
    let wearos_json: String = Cli::execute(&wearos_cli).unwrap();
    assert!(wearos_json.contains("scripts/build/build-wearable.sh"));
    for (alias, expected_name) in [
        ("blueos", "vivo-watch"),
        ("vivo", "vivo-watch"),
        ("oppo", "oppo-watch"),
        ("amazfit", "zeppos"),
    ] {
        let alias_cli: Cli =
            Cli::try_parse_from(["euv", "build", "--target", alias, "--release", "--plan"])
                .unwrap();
        let alias_json: String = Cli::execute(&alias_cli).unwrap();
        assert!(alias_json.contains(expected_name));
        assert!(alias_json.contains("scripts/build/build-wearable.sh"));
        assert!(alias_json.contains("--release"));
    }
    let blueos_watch_cli: Cli =
        Cli::try_parse_from(["euv", "run", "--target", "blueos", "--watch", "--plan"]).unwrap();
    let blueos_watch_json: String = Cli::execute(&blueos_watch_cli).unwrap();
    assert!(blueos_watch_json.contains("\"target\": \"Wearable\""));
    for dev_target in ["tui", "cli", "harmony", "wearable", "miniapp", "quickapp"] {
        let dev_cli: Cli =
            Cli::try_parse_from(["euv", "dev", "--target", dev_target, "--plan"]).unwrap();
        let dev_json: String = Cli::execute(&dev_cli).unwrap();
        assert!(dev_json.contains("\"enable_ota\": true"));
    }
    let tui_run: BuildStep = resolve_run_step(TargetArg::Tui, RenderArg::Auto, false, None);
    assert!(
        tui_run
            .get_args()
            .iter()
            .any(|text_value: &String| text_value == "--tui")
    );
    let cli_run: BuildStep = resolve_run_step(TargetArg::Cli, RenderArg::Auto, false, None);
    assert!(
        cli_run
            .get_args()
            .iter()
            .any(|label_str: &String| label_str == "--cli")
    );
}

#[cfg(feature = "update-server")]
fn build_cli_release_manifest(
    target: (&str, &str),
    release_seq: u64,
    host_abi: u32,
    card_a: (&str, &[u8]),
    card_b: (&str, &[u8]),
    pages: (&[u8], &[u8]),
) -> (ReleaseManifest, BTreeMap<String, Vec<u8>>) {
    let (project, channel): (&str, &str) = target;
    let (card_a_ver, card_a_bytes): (&str, &[u8]) = card_a;
    let (card_b_ver, card_b_bytes): (&str, &[u8]) = card_b;
    let (page_a_bytes, page_b_bytes): (&[u8], &[u8]) = pages;
    let page_a_sha: String = DynamicCrypto::sha256_hex(page_a_bytes);
    let page_b_sha: String = DynamicCrypto::sha256_hex(page_b_bytes);
    let card_a_sha: String = DynamicCrypto::sha256_hex(card_a_bytes);
    let card_b_sha: String = DynamicCrypto::sha256_hex(card_b_bytes);
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blobs.insert(page_a_sha.clone(), page_a_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(page_b_sha.clone(), page_b_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(card_a_sha.clone(), card_a_bytes.to_vec());
    let _: Option<Vec<u8>> = blobs.insert(card_b_sha.clone(), card_b_bytes.to_vec());
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        project.to_string(),
        channel.to_string(),
        ReleaseManifest::default_track_for(host_abi, DeliveryChannelMode::WasmComponent),
        release_seq,
        DeliveryChannelMode::WasmComponent,
    );
    manifest
        .set_min_host_abi(host_abi)
        .set_max_host_abi(host_abi);
    let _: &mut ReleaseManifest = manifest
        .insert_artifact(
            BlobArtifact::new(
                "page-a".to_string(),
                "1.0.0".to_string(),
                page_a_sha,
                page_a_bytes.len() as u64,
                ArtifactKind::WasmComponent,
            )
            .with_contract("euv:page-a/v1", 1, 1, host_abi, host_abi),
        )
        .insert_artifact(
            BlobArtifact::new(
                "page-b".to_string(),
                "1.0.0".to_string(),
                page_b_sha,
                page_b_bytes.len() as u64,
                ArtifactKind::WasmComponent,
            )
            .with_contract("euv:page-b/v1", 1, 1, host_abi, host_abi),
        )
        .insert_artifact(
            BlobArtifact::new(
                "card".to_string(),
                card_a_ver.to_string(),
                card_a_sha,
                card_a_bytes.len() as u64,
                ArtifactKind::WasmComponent,
            )
            .with_contract("euv:product-card/v1", 1, 1, host_abi, host_abi),
        );
    if card_b_ver != card_a_ver {
        let _: &mut ReleaseManifest = manifest.insert_artifact(
            BlobArtifact::new(
                "card".to_string(),
                card_b_ver.to_string(),
                card_b_sha,
                card_b_bytes.len() as u64,
                ArtifactKind::WasmComponent,
            )
            .with_contract("euv:product-card/v1", 1, 1, host_abi, host_abi),
        );
    }
    let route_a: RouteManifest =
        RouteManifest::new("/route-a".to_string(), "page-a@1.0.0".to_string())
            .with_slot("product-card".to_string(), format!("card@{card_a_ver}"));
    let route_b: RouteManifest =
        RouteManifest::new("/route-b".to_string(), "page-b@1.0.0".to_string())
            .with_slot("product-card".to_string(), format!("card@{card_b_ver}"));
    let _: &mut ReleaseManifest = manifest.insert_route(route_a).unwrap();
    let _: &mut ReleaseManifest = manifest.insert_route(route_b).unwrap();
    (manifest, blobs)
}

#[cfg(feature = "update-server")]
fn stage_and_publish_via_cli(
    dirs: (&Path, &Path),
    target: (&str, &str),
    stage_id: &str,
    manifest: &ReleaseManifest,
    blobs: &BTreeMap<String, Vec<u8>>,
    signing_key: &str,
) -> PublishReport {
    let (store_root, blobs_stage_root): (&Path, &Path) = dirs;
    let (project, channel): (&str, &str) = target;
    let stage_blobs: PathBuf = blobs_stage_root.join(stage_id);
    fs::create_dir_all(&stage_blobs).unwrap();
    for (sha, bytes) in blobs.iter() {
        fs::write(stage_blobs.join(sha), bytes).unwrap();
    }
    let manifest_file: PathBuf = blobs_stage_root.join(format!("{stage_id}-manifest.json"));
    fs::write(&manifest_file, to_string_pretty(manifest).unwrap()).unwrap();
    let stage_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "stage",
        "--store",
        store_root.to_str().unwrap(),
        "--project",
        project,
        "--channel",
        channel,
        "--stage-id",
        stage_id,
        "--manifest",
        manifest_file.to_str().unwrap(),
        "--blobs-dir",
        stage_blobs.to_str().unwrap(),
    ])
    .unwrap();
    let stage_out: String = Cli::execute(&stage_cli).unwrap();
    assert!(stage_out.contains(stage_id));
    let publish_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "publish",
        "--store",
        store_root.to_str().unwrap(),
        "--project",
        project,
        "--channel",
        channel,
        "--stage-id",
        stage_id,
        "--signing-key",
        signing_key,
    ])
    .unwrap();
    let publish_out: String = Cli::execute(&publish_cli).unwrap();
    from_str::<PublishReport>(&publish_out).unwrap()
}

#[cfg(feature = "update-server")]
fn wait_for_activation(
    runtime: &mut DynamicReleaseRuntime,
    worker: &UpdateWorkerHandle,
    expected_seq: u64,
) -> Option<ActivationReport> {
    for _ in 0..80 {
        if let Ok(Some(report)) =
            runtime.poll_mailbox_and_activate(worker, &InteractionSafePoint::default())
            && report.get_release_seq() == expected_seq
        {
            return Some(report);
        }
        thread::sleep(Duration::from_millis(50));
    }
    None
}

#[cfg(feature = "update-server")]
#[test]
fn hyperlane_sse_live_hot_swap_isolates_routes_preserves_state_on_rollback_and_catches_up() {
    let base: PathBuf = env::temp_dir().join(format!("euv_hyperlane_ota_e2e_{}", process::id()));
    drop(fs::remove_dir_all(&base));
    let store_root: PathBuf = base.join("store");
    let work_blobs: PathBuf = base.join("work_blobs");
    fs::create_dir_all(&work_blobs).unwrap();
    let signing_key: &str = "prod-hyperlane-ota-secret";
    let page_a_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Route A Entry", 1, 0x1D4ED8);
    let page_b_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Route B Entry", 1, 0x0F766E);
    let card_v1_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Shared Card v1", 1, 0x2563EB);
    let card_v2_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Shared Card v2", 2, 0x7C3AED);
    let card_v3_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm("Shared Card v3", 3, 0xDC2626);
    let (m101_draft, blobs101): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_cli_release_manifest(
            ("shop", "prod"),
            101,
            DYNAMIC_HOST_ABI_V1,
            ("1.0.0", &card_v1_wasm),
            ("1.0.0", &card_v1_wasm),
            (&page_a_wasm, &page_b_wasm),
        );
    let pub101: PublishReport = stage_and_publish_via_cli(
        (&store_root, &work_blobs),
        ("shop", "prod"),
        "rel-101",
        &m101_draft,
        &blobs101,
        signing_key,
    );
    assert_eq!(pub101.get_to_release(), 101);
    let status_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "status",
        "--store",
        store_root.to_str().unwrap(),
        "--project",
        "shop",
        "--channel",
        "prod",
    ])
    .unwrap();
    let status_json: String = Cli::execute(&status_cli).unwrap();
    assert!(status_json.contains("\"active_release_seq\": 101"));
    let serve_once_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "serve",
        "--store",
        store_root.to_str().unwrap(),
        "--port",
        "0",
        "--once",
    ])
    .unwrap();
    let serve_once_json: String = Cli::execute(&serve_once_cli).unwrap();
    assert!(serve_once_json.contains(UPDATE_ROUTE_EVENTS));
    let mut server_cfg: UpdateServerConfig = UpdateServerConfig::default();
    server_cfg
        .set_store_root(store_root.clone())
        .set_port(0)
        .set_heartbeat_ms(200)
        .set_watch_poll_ms(40);
    let mut server: UpdateServerHandle = start_update_server(server_cfg).unwrap();
    let addr: SocketAddr = server.address();
    let signed_101: ReleaseManifest = server
        .store()
        .read_release_manifest("shop", "prod", 101)
        .unwrap()
        .unwrap();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let business_store: BusinessStateStore = BusinessStateStore::default();
    assert_eq!(
        business_store
            .seed_entity("order:99", json!({ "quantity": 2, "note": "initial" }))
            .unwrap(),
        1
    );
    let mut runtime: DynamicReleaseRuntime =
        DynamicReleaseRuntime::new(hub, business_store.clone(), WasmSandboxConfig::default());
    assert_eq!(
        runtime
            .install_initial_release(signed_101.clone(), &blobs101, DYNAMIC_HOST_ABI_V1)
            .unwrap(),
        101
    );
    let _: NodeId = app.mount(move || {
        let mut cx: Context = Context::current();
        let root: NodeId = cx.view(Style::default().column().width(Length::Percent(100.0)));
        let slot_a: NodeId = cx.mount_dynamic::<ProductCardContract, _>(
            SlotKey::new(SlotKey::from_str_key("product-card").scoped_for_route("/route-a")),
            ProductCardProps::new("order-99".to_string(), 2),
            |_: ProductCardEvent| {},
        );
        let slot_b: NodeId = cx.mount_dynamic::<ProductCardContract, _>(
            SlotKey::new(SlotKey::from_str_key("product-card").scoped_for_route("/route-b")),
            ProductCardProps::new("order-99".to_string(), 2),
            |_: ProductCardEvent| {},
        );
        cx.append(root, slot_a);
        cx.append(root, slot_b);
        root
    });
    let _: RoutePinHandle = runtime.open_route("A#tab-1", "/route-a").unwrap();
    let _: RoutePinHandle = runtime.open_route("B#tab-1", "/route-b").unwrap();
    let f_101: FrameStats = app.step_frame().unwrap();
    let mut client_cfg: UpdateClientConfig = UpdateClientConfig::with_defaults(
        server.url(),
        "shop".to_string(),
        "prod".to_string(),
        signing_key.as_bytes().to_vec(),
    );
    client_cfg.set_reconnect_backoff_ms(40);
    let mut worker: UpdateWorkerHandle = UpdateClientConfig::start_updates(
        client_cfg.clone(),
        Arc::new(DefaultStateMigrator::default()),
        Some(signed_101.clone()),
    )
    .unwrap();
    worker.seed_verified_blobs(blobs101.clone());
    for _ in 0..40 {
        if worker.sse_connect_count() >= 1 {
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(worker.sse_connect_count() >= 1);
    let (m102_draft, blobs102): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_cli_release_manifest(
            ("shop", "prod"),
            102,
            DYNAMIC_HOST_ABI_V1,
            ("2.0.0", &card_v2_wasm),
            ("1.0.0", &card_v1_wasm),
            (&page_a_wasm, &page_b_wasm),
        );
    let pub102: PublishReport = stage_and_publish_via_cli(
        (&store_root, &work_blobs),
        ("shop", "prod"),
        "rel-102",
        &m102_draft,
        &blobs102,
        signing_key,
    );
    assert_eq!(pub102.get_to_release(), 102);
    assert_eq!(pub102.get_affected_routes(), &vec!["/route-a".to_string()]);
    let act102: ActivationReport =
        wait_for_activation(&mut runtime, &worker, 102).expect("expected live SSE hot-swap to 102");
    assert_eq!(act102.get_swapped_routes(), &vec!["A#tab-1".to_string()]);
    assert_eq!(
        act102.get_unchanged_pinned_routes(),
        &vec!["B#tab-1".to_string()]
    );
    assert_eq!(
        runtime
            .pinned_slot_artifact("A#tab-1", "product-card")
            .as_deref(),
        Some("card@2.0.0")
    );
    assert_eq!(
        runtime
            .pinned_slot_artifact("B#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    assert_eq!(
        worker.fetched_blob_hashes(),
        vec![DynamicCrypto::sha256_hex(&card_v2_wasm)]
    );
    let f_102: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_102.get_frame_hash(), f_101.get_frame_hash());
    let commit_res: CommandOutcome = business_store
        .commit_command(
            {
                let mut item_val: BusinessCommand = BusinessCommand::new(
                    "order:99".to_string(),
                    "SetQuantity".to_string(),
                    json!({ "quantity": 7 }),
                );
                let _: &mut BusinessCommand = item_val.set_expected_revision(Some(1));
                let _: &mut BusinessCommand = item_val.set_idempotency_key("qty-99-7".to_string());
                item_val
            },
            json!({ "quantity": 7, "note": "updated-on-v2" }),
            vec!["quantity".to_string()],
        )
        .unwrap();
    assert!(matches!(
        commit_res,
        CommandOutcome::Committed { revision: 2, .. }
    ));
    let rb_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "rollback",
        "--store",
        store_root.to_str().unwrap(),
        "--project",
        "shop",
        "--channel",
        "prod",
        "--to-release",
        "101",
        "--signing-key",
        signing_key,
    ])
    .unwrap();
    let rb_out: String = Cli::execute(&rb_cli).unwrap();
    let rb_pub: PublishReport = from_str::<PublishReport>(&rb_out).unwrap();
    assert_eq!(rb_pub.get_to_release(), 103);
    assert_eq!(rb_pub.rollback_of_seq(), Some(101));
    let act103: ActivationReport =
        wait_for_activation(&mut runtime, &worker, 103).expect("expected live SSE rollback to 103");
    assert_eq!(act103.get_swapped_routes(), &vec!["A#tab-1".to_string()]);
    assert_eq!(
        runtime
            .pinned_slot_artifact("A#tab-1", "product-card")
            .as_deref(),
        Some("card@1.0.0")
    );
    let (biz_rev, biz_state): (u64, Value) = business_store.read_entity("order:99").unwrap();
    assert_eq!(biz_rev, 2);
    assert_eq!(biz_state["quantity"], json!(7));
    assert_eq!(biz_state["note"], json!("updated-on-v2"));
    worker.stop();
    let (m104_draft, blobs104): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_cli_release_manifest(
            ("shop", "prod"),
            104,
            DYNAMIC_HOST_ABI_V1,
            ("3.0.0", &card_v3_wasm),
            ("1.0.0", &card_v1_wasm),
            (&page_a_wasm, &page_b_wasm),
        );
    let pub104: PublishReport = stage_and_publish_via_cli(
        (&store_root, &work_blobs),
        ("shop", "prod"),
        "rel-104",
        &m104_draft,
        &blobs104,
        signing_key,
    );
    assert_eq!(pub104.get_to_release(), 104);
    let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    sse_stream
        .write_all(
            "GET /v1/projects/shop/channels/prod/events HTTP/1.1\r\nHost: localhost\r\nLast-Event-ID: 102\r\n\r\n"
                .as_bytes(),
        )
        .unwrap();
    let mut sse_reader: BufReader<TcpStream> = BufReader::new(sse_stream);
    let mut saw_103: bool = false;
    let mut saw_104: bool = false;
    for _ in 0..40 {
        let mut line: String = String::new();
        if sse_reader.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        if line.trim() == "id: 103" {
            saw_103 = true;
        }
        if line.trim() == "id: 104" {
            saw_104 = true;
        }
        if saw_103 && saw_104 {
            break;
        }
    }
    assert!(saw_103 && saw_104);
    let mut reconnecting_worker: UpdateWorkerHandle = UpdateClientConfig::start_updates(
        client_cfg,
        Arc::new(DefaultStateMigrator::default()),
        Some(signed_101),
    )
    .unwrap();
    reconnecting_worker.seed_verified_blobs(blobs101);
    reconnecting_worker.set_last_event_id(Some("101".to_string()));
    let act104: ActivationReport = wait_for_activation(&mut runtime, &reconnecting_worker, 104)
        .expect("expected Last-Event-ID catch-up to 104");
    assert_eq!(act104.get_release_seq(), 104);
    assert_eq!(
        reconnecting_worker.fetched_blob_hashes(),
        vec![DynamicCrypto::sha256_hex(&card_v3_wasm)]
    );
    reconnecting_worker.stop();
    let card_v3_sha: String = DynamicCrypto::sha256_hex(&card_v3_wasm);
    let mut range_stream: TcpStream = TcpStream::connect(addr).unwrap();
    range_stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    range_stream
        .write_all(
            format!(
                "GET /v1/blobs/{card_v3_sha} HTTP/1.1\r\nHost: localhost\r\nRange: bytes=0-7\r\nConnection: close\r\n\r\n"
            )
            .as_bytes(),
        )
        .unwrap();
    let mut range_buf: Vec<u8> = Vec::new();
    let _: usize = io::Read::read_to_end(&mut range_stream, &mut range_buf).unwrap();
    let range_head_pos: usize = range_buf
        .windows(4)
        .position(|width_val: &[u8]| width_val == b"\r\n\r\n")
        .unwrap();
    let range_head: String = String::from_utf8_lossy(&range_buf[..range_head_pos]).into_owned();
    let range_body: &[u8] = &range_buf[range_head_pos + 4..];
    assert!(range_head.contains("206 Partial Content"));
    assert_eq!(range_body, &card_v3_wasm[0..8]);
    let bad_abi_resp: String = http_get_string(
        addr,
        "/v1/projects/shop/channels/prod/manifest?protocol=1&abi=99&mode=wasm_component",
    );
    assert!(bad_abi_resp.contains("409 Conflict"));
    let data_mode_resp: String = http_get_string(
        addr,
        "/v1/projects/shop/channels/prod/manifest?protocol=1&abi=1&mode=declarative_data",
    );
    assert!(data_mode_resp.contains("409 Conflict"));
    let post_denied: String =
        http_request_string(addr, "POST", &format!("/v1/blobs/{card_v3_sha}"));
    assert!(post_denied.contains("405 Method Not Allowed"));
    let traversal_denied: String = http_get_string(addr, "/v1/blobs/not-a-valid-sha256");
    assert!(traversal_denied.contains("400 Bad Request"));
    server.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[cfg(feature = "update-server")]
#[test]
fn proxy_hot_update_server_forward_proxy_sse_pull_verify_swap_and_rollback() {
    assert_eq!(
        resolve_proxy_base_url("https://ota.euv.dev/v1/", None, None, None).as_deref(),
        Some("https://ota.euv.dev/v1")
    );
    assert_eq!(
        resolve_proxy_base_url("", Some("https"), Some("edge.euv.dev"), Some("/updates/"))
            .as_deref(),
        Some("https://edge.euv.dev/updates")
    );
    assert_eq!(
        resolve_proxy_base_url("", None, None, Some("ota-prefix/")).as_deref(),
        Some("/ota-prefix")
    );
    let base: PathBuf = env::temp_dir().join(format!("euv_cli_proxy_hot_update_{}", process::id()));
    drop(fs::remove_dir_all(&base));
    fs::create_dir_all(&base).unwrap();
    let store_dir: PathBuf = base.join("store");
    let key: &[u8] = b"euv-proxy-hot-update-test-key";
    let mut srv_cfg: UpdateServerConfig = UpdateServerConfig::default();
    srv_cfg
        .set_store_root(store_dir)
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_proxy_base("https://proxy.euv.dev/ota".to_string())
        .set_heartbeat_ms(200)
        .set_watch_poll_ms(25);
    let mut server: UpdateServerHandle = start_update_server(srv_cfg).unwrap();
    let upstream_addr: SocketAddr = server.address();
    let expected_auth_hdr: String = UpdateClientConfig::encode_proxy_basic_auth("dev:secret");
    let proxy_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let proxy_addr: SocketAddr = proxy_listener.local_addr().unwrap();
    proxy_listener.set_nonblocking(true).unwrap();
    let proxy_running: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let proxy_http_count: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let proxy_sse_count: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let proxy_auth_ok: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let p_run: Arc<AtomicBool> = Arc::clone(&proxy_running);
    let p_http: Arc<AtomicUsize> = Arc::clone(&proxy_http_count);
    let p_sse: Arc<AtomicUsize> = Arc::clone(&proxy_sse_count);
    let p_auth: Arc<AtomicUsize> = Arc::clone(&proxy_auth_ok);
    let exp_auth_thread: String = expected_auth_hdr.clone();
    let proxy_thread: thread::JoinHandle<()> = thread::spawn(move || {
        while p_run.load(Ordering::Acquire) {
            match proxy_listener.accept() {
                Ok((mut client, _)) => {
                    let p_http_c: Arc<AtomicUsize> = Arc::clone(&p_http);
                    let p_sse_c: Arc<AtomicUsize> = Arc::clone(&p_sse);
                    let p_auth_c: Arc<AtomicUsize> = Arc::clone(&p_auth);
                    let p_run_c: Arc<AtomicBool> = Arc::clone(&p_run);
                    let exp_auth_c: String = exp_auth_thread.clone();
                    let _: thread::JoinHandle<()> = thread::spawn(move || {
                        let _: io::Result<()> =
                            client.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut req_buf: Vec<u8> = Vec::with_capacity(1024);
                        let mut tmp: [u8; 512] = [0; 512];
                        loop {
                            match io::Read::read(&mut client, &mut tmp) {
                                Ok(0) => return,
                                Ok(item_count) => {
                                    req_buf.extend_from_slice(&tmp[..item_count]);
                                    if req_buf
                                        .windows(4)
                                        .any(|width_val: &[u8]| width_val == b"\r\n\r\n")
                                    {
                                        break;
                                    }
                                }
                                Err(_) => return,
                            }
                        }
                        let req_str: String = String::from_utf8_lossy(&req_buf).into_owned();
                        let mut lines: Lines<'_> = req_str.lines();
                        let first: &str = lines.next().unwrap_or("");
                        let mut parts: SplitWhitespace<'_> = first.split_whitespace();
                        let method: &str = parts.next().unwrap_or("GET");
                        let raw_target: &str = parts.next().unwrap_or("/");
                        let version: &str = parts.next().unwrap_or("HTTP/1.1");
                        let target_path: String =
                            if let Some(rest) = raw_target.strip_prefix("http://") {
                                if let Some((_, point_val)) = rest.split_once('/') {
                                    format!("/{point_val}")
                                } else {
                                    "/".to_string()
                                }
                            } else {
                                raw_target.to_string()
                            };
                        let is_sse: bool = target_path.contains("/events");
                        let mut forwarded: String = format!("{method} {target_path} {version}\r\n");
                        let mut saw_auth: bool = false;
                        for line in lines {
                            if line.is_empty() {
                                break;
                            }
                            let low: String = line.to_ascii_lowercase();
                            if low.starts_with("proxy-authorization:") {
                                if line.contains(exp_auth_c.as_str()) {
                                    saw_auth = true;
                                }
                                continue;
                            }
                            if low.starts_with("proxy-connection:") {
                                continue;
                            }
                            forwarded.push_str(line);
                            forwarded.push_str("\r\n");
                        }
                        forwarded.push_str("\r\n");
                        if saw_auth {
                            let _: usize = p_auth_c.fetch_add(1, Ordering::AcqRel);
                        }
                        if is_sse {
                            let _: usize = p_sse_c.fetch_add(1, Ordering::AcqRel);
                        } else {
                            let _: usize = p_http_c.fetch_add(1, Ordering::AcqRel);
                        }
                        let Ok(mut upstream) = TcpStream::connect(upstream_addr) else {
                            return;
                        };
                        let _: io::Result<()> =
                            upstream.set_read_timeout(Some(Duration::from_millis(250)));
                        if io::Write::write_all(&mut upstream, forwarded.as_bytes()).is_err() {
                            return;
                        }
                        let _: io::Result<()> = io::Write::flush(&mut upstream);
                        let mut chunk: [u8; 4096] = [0; 4096];
                        while p_run_c.load(Ordering::Acquire) {
                            match io::Read::read(&mut upstream, &mut chunk) {
                                Ok(0) => break,
                                Ok(node_entry) => {
                                    if io::Write::write_all(&mut client, &chunk[..node_entry])
                                        .is_err()
                                    {
                                        break;
                                    }
                                    let _: io::Result<()> = io::Write::flush(&mut client);
                                }
                                Err(err)
                                    if err.kind() == ErrorKind::WouldBlock
                                        || err.kind() == ErrorKind::TimedOut =>
                                {
                                    if !is_sse {
                                        break;
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    let (m1, b1): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_decl_release(1, "Live Proxy v1");
    let _: PublishReport = server.store().publish_direct(m1, &b1, key).unwrap();

    let manifest_raw: String = http_get_string(
        upstream_addr,
        "/v1/projects/showcase/channels/prod/manifest?protocol=1&abi=1&mode=declarative_data",
    );
    let manifest_low: String = manifest_raw.to_ascii_lowercase();
    let manifest_compact: String = manifest_low.replace(": ", ":");
    assert!(
        manifest_compact.contains("access-control-allow-origin:*"),
        "expected CORS header in manifest response, got: {manifest_raw}"
    );
    assert!(
        manifest_compact.contains("x-euv-proxy-base:https://proxy.euv.dev/ota"),
        "expected proxy base header in manifest response, got: {manifest_raw}"
    );

    let mut sse_probe: TcpStream = TcpStream::connect(upstream_addr).unwrap();
    sse_probe
        .set_read_timeout(Some(Duration::from_millis(500)))
        .unwrap();
    io::Write::write_all(
        &mut sse_probe,
        format!(
            "GET /v1/projects/showcase/channels/prod/events HTTP/1.1\r\nHost: {upstream_addr}\r\nAccept: text/event-stream\r\n\r\n"
        )
        .as_bytes(),
    )
    .unwrap();
    let mut sse_head_buf: [u8; 512] = [0; 512];
    let sse_n: usize = io::Read::read(&mut sse_probe, &mut sse_head_buf).unwrap();
    let sse_head_low: String = String::from_utf8_lossy(&sse_head_buf[..sse_n]).to_ascii_lowercase();
    let sse_head_compact: String = sse_head_low.replace(": ", ":");
    assert!(sse_head_compact.contains("x-accel-buffering:no"));
    assert!(sse_head_compact.contains("access-control-allow-origin:*"));
    drop(sse_probe);

    let proxy_cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
        server.url(),
        Some(format!("http://{proxy_addr}")),
        Some("dev:secret".to_string()),
        "prod".to_string(),
        true,
        10,
    );
    let mut client_cfg: UpdateClientConfig =
        proxy_cfg.to_client_config("showcase".to_string(), key.to_vec());
    client_cfg
        .set_delivery_mode(DeliveryChannelMode::DeclarativeData)
        .set_reconnect_backoff_ms(30)
        .set_http_timeout_ms(2_000);
    let mut worker: UpdateWorkerHandle = UpdateClientConfig::start_updates(
        client_cfg,
        Arc::new(DefaultStateMigrator::default()),
        None,
    )
    .unwrap();
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();

    let mut applied_v1: bool = false;
    for _ in 0..80 {
        if let Ok(Some(cand)) = hub.sync_from_worker(&worker)
            && cand.get_manifest().get_release_seq() == 1
        {
            applied_v1 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(applied_v1);
    assert_eq!(hub.page_version("/live-proxy"), 1);
    assert_eq!(hub.component_version("proxy_banner"), 1);

    let (m2, b2): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_decl_release(2, "Live Proxy v2");
    let _: PublishReport = server.store().publish_direct(m2, &b2, key).unwrap();

    let mut applied_v2: bool = false;
    for _ in 0..80 {
        if let Ok(Some(cand)) = hub.sync_from_worker(&worker)
            && cand.get_manifest().get_release_seq() == 2
        {
            applied_v2 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(applied_v2);
    assert_eq!(hub.page_version("/live-proxy"), 2);
    assert_eq!(hub.component_version("proxy_banner"), 2);

    let rb_report: PublishReport = server
        .store()
        .rollback_release("showcase", "prod", 1, key)
        .unwrap();
    assert_eq!(rb_report.get_to_release(), 3);
    assert_eq!(rb_report.rollback_of_seq(), Some(1));

    let mut applied_rb: bool = false;
    for _ in 0..80 {
        if let Ok(Some(cand)) = hub.sync_from_worker(&worker)
            && cand.get_manifest().get_release_seq() == 3
        {
            assert_eq!(cand.get_manifest().rollback_of_seq(), Some(1));
            applied_rb = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(applied_rb);
    assert_eq!(hub.page_version("/live-proxy"), 3);

    let mut bad_bundle: DynamicUpdateBundle = DynamicUpdateBundle::new("corrupt".to_string(), 4);
    let mut bad_page: DynamicPageUpdate = DynamicPageUpdate::new(
        "/live-proxy".to_string(),
        "Corrupt".to_string(),
        4,
        DynamicNodeSpec::text("Tampered".to_string()),
    );
    bad_page.set_checksum(123_456);
    bad_bundle.set_pages(vec![bad_page]);
    assert!(hub.apply_bundle(bad_bundle).is_err());
    assert_eq!(hub.page_version("/live-proxy"), 3);

    assert!(proxy_http_count.load(Ordering::Acquire) >= 4);
    assert!(proxy_sse_count.load(Ordering::Acquire) >= 1);
    assert!(proxy_auth_ok.load(Ordering::Acquire) >= 4);

    worker.stop();
    proxy_running.store(false, Ordering::Release);
    drop(proxy_thread.join());
    server.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn cli_resolves_harmony_pc_13_miniapps_and_quickapp_targets() {
    for target in [
        "harmony-pc",
        "harmony-2in1",
        "jd",
        "xhs",
        "dingtalk",
        "feishu",
        "lark",
        "taobao",
        "meituan",
        "quickapp-alliance",
        "quickapp-huawei",
    ] {
        let cli: Cli =
            Cli::try_parse_from(["euv", "build", "--target", target, "--release", "--plan"])
                .unwrap();
        let out: String = Cli::execute(&cli).unwrap();
        assert!(out.contains("--release"));
    }
    let pc_plans: Vec<BuildPlan> = resolve_build_plans(TargetArg::HarmonyPc, RenderArg::Auto, true);
    assert_eq!(pc_plans.len(), 1);
    assert!(
        pc_plans[0].get_steps()[0]
            .get_args()
            .iter()
            .any(|text_value: &String| text_value == "pc")
    );
    let qa_hw: Vec<BuildPlan> =
        resolve_build_plans(TargetArg::QuickappHuawei, RenderArg::Auto, true);
    assert!(
        qa_hw[0].get_steps()[0]
            .get_args()
            .iter()
            .any(|label_str: &String| label_str == "huawei")
    );
}

#[cfg(feature = "update-server")]
#[test]
fn multi_platform_proxy_hot_update_across_all_13_hosts_and_headless_chrome_passes() {
    let scheme_http: &str = "http";
    let base_dir: PathBuf =
        env::temp_dir().join(format!("euv_multi_platform_proxy_ota_{}", process::id()));
    drop(fs::remove_dir_all(&base_dir));
    fs::create_dir_all(&base_dir).unwrap();
    let store_dir: PathBuf = base_dir.join("store");
    let signing_key: &[u8] = b"euv-all-platforms-proxy-ota-key";
    let mut server_config: UpdateServerConfig = UpdateServerConfig::default();
    server_config
        .set_store_root(store_dir)
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_proxy_base("/euv-edge".to_string())
        .set_heartbeat_ms(200)
        .set_watch_poll_ms(20);
    let mut server: UpdateServerHandle = start_update_server(server_config).unwrap();
    let upstream_addr: SocketAddr = server.address();
    let expected_auth_header: String =
        UpdateClientConfig::encode_proxy_basic_auth("edge-user:edge-pass");
    let forward_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let forward_addr: SocketAddr = forward_listener.local_addr().unwrap();
    forward_listener.set_nonblocking(true).unwrap();
    let web_gateway_listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let web_gateway_addr: SocketAddr = web_gateway_listener.local_addr().unwrap();
    web_gateway_listener.set_nonblocking(true).unwrap();
    let proxy_running: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
    let authed_requests: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let rejected_requests: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let gateway_requests: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let forward_run_flag: Arc<AtomicBool> = Arc::clone(&proxy_running);
    let forward_authed: Arc<AtomicUsize> = Arc::clone(&authed_requests);
    let forward_rejected: Arc<AtomicUsize> = Arc::clone(&rejected_requests);
    let expected_auth_clone: String = expected_auth_header.clone();
    let forward_thread: JoinHandle<()> = thread::spawn(move || {
        while forward_run_flag.load(Ordering::Acquire) {
            match forward_listener.accept() {
                Ok((mut client_stream, _)) => {
                    let authed_counter: Arc<AtomicUsize> = Arc::clone(&forward_authed);
                    let rejected_counter: Arc<AtomicUsize> = Arc::clone(&forward_rejected);
                    let run_inner: Arc<AtomicBool> = Arc::clone(&forward_run_flag);
                    let auth_token: String = expected_auth_clone.clone();
                    let _: JoinHandle<()> = thread::spawn(move || {
                        let _: io::Result<()> =
                            client_stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut request_bytes: Vec<u8> = Vec::with_capacity(1024);
                        let mut read_chunk: [u8; 512] = [0; 512];
                        loop {
                            match io::Read::read(&mut client_stream, &mut read_chunk) {
                                Ok(0) => return,
                                Ok(count) => {
                                    request_bytes.extend_from_slice(&read_chunk[..count]);
                                    if request_bytes
                                        .windows(4)
                                        .any(|window: &[u8]| window == b"\r\n\r\n")
                                    {
                                        break;
                                    }
                                }
                                Err(_) => return,
                            }
                        }
                        let request_text: String =
                            String::from_utf8_lossy(&request_bytes).into_owned();
                        let mut line_iter: Lines<'_> = request_text.lines();
                        let request_line: &str = line_iter.next().unwrap_or("");
                        let mut token_iter: SplitWhitespace<'_> = request_line.split_whitespace();
                        let method: &str = token_iter.next().unwrap_or("GET");
                        let raw_uri: &str = token_iter.next().unwrap_or("/");
                        let http_version: &str = token_iter.next().unwrap_or("HTTP/1.1");
                        let scheme_prefix: String = format!("{scheme_http}://");
                        let raw_path: String =
                            if let Some(after_scheme) = raw_uri.strip_prefix(&scheme_prefix) {
                                if let Some((_, path_tail)) = after_scheme.split_once('/') {
                                    format!("/{path_tail}")
                                } else {
                                    "/".to_string()
                                }
                            } else {
                                raw_uri.to_string()
                            };
                        let stripped_path: String =
                            if let Some(after_edge) = raw_path.strip_prefix("/euv-edge") {
                                if after_edge.is_empty() {
                                    "/".to_string()
                                } else {
                                    after_edge.to_string()
                                }
                            } else {
                                raw_path
                            };
                        let mut has_valid_auth: bool = false;
                        let mut outbound_req: String =
                            format!("{method} {stripped_path} {http_version}\r\n");
                        for header_line in line_iter {
                            if header_line.is_empty() {
                                break;
                            }
                            let lower_line: String = header_line.to_ascii_lowercase();
                            if lower_line.starts_with("proxy-authorization:") {
                                if header_line.contains(auth_token.as_str()) {
                                    has_valid_auth = true;
                                }
                                continue;
                            }
                            if lower_line.starts_with("proxy-connection:") {
                                continue;
                            }
                            outbound_req.push_str(header_line);
                            outbound_req.push_str("\r\n");
                        }
                        outbound_req.push_str("\r\n");
                        if !has_valid_auth {
                            let _: usize = rejected_counter.fetch_add(1, Ordering::AcqRel);
                            let deny_resp: &[u8] = b"HTTP/1.1 407 Proxy Authentication Required\r\nProxy-Authenticate: Basic realm=\"euv-ota\"\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
                            let _: io::Result<()> =
                                io::Write::write_all(&mut client_stream, deny_resp);
                            return;
                        }
                        let _: usize = authed_counter.fetch_add(1, Ordering::AcqRel);
                        let is_event_stream: bool = stripped_path.contains("/events");
                        let Ok(mut upstream_stream) = TcpStream::connect(upstream_addr) else {
                            return;
                        };
                        let _: io::Result<()> =
                            upstream_stream.set_read_timeout(Some(Duration::from_millis(250)));
                        if io::Write::write_all(&mut upstream_stream, outbound_req.as_bytes())
                            .is_err()
                        {
                            return;
                        }
                        let _: io::Result<()> = io::Write::flush(&mut upstream_stream);
                        let mut relay_buf: [u8; 4096] = [0; 4096];
                        while run_inner.load(Ordering::Acquire) {
                            match io::Read::read(&mut upstream_stream, &mut relay_buf) {
                                Ok(0) => break,
                                Ok(bytes_read) => {
                                    if io::Write::write_all(
                                        &mut client_stream,
                                        &relay_buf[..bytes_read],
                                    )
                                    .is_err()
                                    {
                                        break;
                                    }
                                    let _: io::Result<()> = io::Write::flush(&mut client_stream);
                                }
                                Err(err)
                                    if err.kind() == ErrorKind::WouldBlock
                                        || err.kind() == ErrorKind::TimedOut =>
                                {
                                    if !is_event_stream {
                                        break;
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(8));
                }
                Err(_) => break,
            }
        }
    });
    let gateway_run_flag: Arc<AtomicBool> = Arc::clone(&proxy_running);
    let gateway_counter: Arc<AtomicUsize> = Arc::clone(&gateway_requests);
    let gateway_thread: JoinHandle<()> = thread::spawn(move || {
        while gateway_run_flag.load(Ordering::Acquire) {
            match web_gateway_listener.accept() {
                Ok((mut browser_stream, _)) => {
                    let gw_count: Arc<AtomicUsize> = Arc::clone(&gateway_counter);
                    let _: JoinHandle<()> = thread::spawn(move || {
                        let _: io::Result<()> =
                            browser_stream.set_read_timeout(Some(Duration::from_secs(2)));
                        let mut req_data: Vec<u8> = Vec::with_capacity(1024);
                        let mut chunk_buf: [u8; 512] = [0; 512];
                        loop {
                            match io::Read::read(&mut browser_stream, &mut chunk_buf) {
                                Ok(0) => return,
                                Ok(read_len) => {
                                    req_data.extend_from_slice(&chunk_buf[..read_len]);
                                    if req_data
                                        .windows(4)
                                        .any(|window: &[u8]| window == b"\r\n\r\n")
                                    {
                                        break;
                                    }
                                }
                                Err(_) => return,
                            }
                        }
                        let _: usize = gw_count.fetch_add(1, Ordering::AcqRel);
                        let req_str: String = String::from_utf8_lossy(&req_data).into_owned();
                        let first_line: &str = req_str.lines().next().unwrap_or("");
                        let path_part: &str = first_line.split_whitespace().nth(1).unwrap_or("/");
                        if path_part == "/" || path_part.starts_with("/index.html") {
                            let html_doc: &str = "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Euv Web Proxy OTA</title></head><body><div id=\"ota-root\">booting</div><script>(async()=>{try{const mResp=await fetch('/euv-edge/v1/projects/multi-app/channels/prod-wasm/manifest?protocol=1&abi=1&mode=wasm_component');const mJson=await mResp.json();const entryKey=mJson.routes['/multi-ota'].entry_module;const sha=mJson.artifacts[entryKey].sha256;const bResp=await fetch('/euv-edge/v1/blobs/'+sha);const buf=new Uint8Array(await bResp.arrayBuffer());const magicOk=buf.length>8&&buf[0]===0&&buf[1]===97&&buf[2]===115&&buf[3]===109;document.getElementById('ota-root').textContent=magicOk?('OTA_CHROME_VERIFIED_SEQ_'+mJson.release_seq):'BAD_WASM_MAGIC';}catch(e){document.getElementById('ota-root').textContent='ERR:'+String(e);}})();</script></body></html>";
                            let resp_head: String = format!(
                                "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{html_doc}",
                                html_doc.len()
                            );
                            let _: io::Result<()> =
                                io::Write::write_all(&mut browser_stream, resp_head.as_bytes());
                            return;
                        }
                        let upstream_path: String =
                            if let Some(stripped) = path_part.strip_prefix("/euv-edge") {
                                if stripped.is_empty() {
                                    "/".to_string()
                                } else {
                                    stripped.to_string()
                                }
                            } else {
                                path_part.to_string()
                            };
                        let Ok(mut up_conn) = TcpStream::connect(upstream_addr) else {
                            return;
                        };
                        let _: io::Result<()> =
                            up_conn.set_read_timeout(Some(Duration::from_secs(2)));
                        let up_req: String = format!(
                            "GET {upstream_path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n"
                        );
                        if io::Write::write_all(&mut up_conn, up_req.as_bytes()).is_err() {
                            return;
                        }
                        let mut up_resp: Vec<u8> = Vec::new();
                        let _: io::Result<usize> =
                            io::Read::read_to_end(&mut up_conn, &mut up_resp);
                        let _: io::Result<()> = io::Write::write_all(&mut browser_stream, &up_resp);
                    });
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(8));
                }
                Err(_) => break,
            }
        }
    });

    let (wasm_m1, wasm_b1): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_wasm_track_release(1, "Multi OTA v1");
    let _: PublishReport = server
        .store()
        .publish_direct(wasm_m1, &wasm_b1, signing_key)
        .unwrap();
    let (decl_m1, decl_b1): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_decl_track_release(1, "Multi OTA v1");
    let _: PublishReport = server
        .store()
        .publish_direct(decl_m1, &decl_b1, signing_key)
        .unwrap();
    let edge_server_url: String = format!("{scheme_http}://{upstream_addr}/euv-edge");
    let forward_proxy_url: String = format!("{scheme_http}://{forward_addr}");
    let unauth_proxy_cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
        edge_server_url.clone(),
        Some(forward_proxy_url.clone()),
        None,
        "prod-wasm".to_string(),
        true,
        10,
    );
    let mut unauth_client_cfg: UpdateClientConfig = unauth_proxy_cfg.to_platform_client_config(
        PlatformKind::MacOs,
        "multi-app".to_string(),
        signing_key.to_vec(),
    );
    unauth_client_cfg.set_http_timeout_ms(1_500);
    let mut unauth_worker: UpdateWorkerHandle = UpdateClientConfig::start_updates(
        unauth_client_cfg,
        Arc::new(DefaultStateMigrator::default()),
        None,
    )
    .unwrap();
    let unauth_err: String = unauth_worker
        .check_update("multi-app", "prod-wasm")
        .unwrap_err()
        .to_string();
    assert!(
        unauth_err.contains("407"),
        "expected unauthenticated forward proxy request to fail with HTTP 407, got: {unauth_err}"
    );
    unauth_worker.stop();
    assert!(rejected_requests.load(Ordering::Acquire) >= 1);
    struct PlatformHostSlot {
        platform: PlatformKind,
        app: App,
        hub: DynamicUpdateHub,
        worker: UpdateWorkerHandle,
        frame_v1: u64,
        text_v1: String,
    }
    let all_targets: [PlatformKind; 13] = PlatformKind::all_supported_targets();
    let mut host_slots: Vec<PlatformHostSlot> = Vec::with_capacity(all_targets.len());
    for target_kind in all_targets.into_iter() {
        let mode: DeliveryChannelMode =
            HotUpdateProxyConfig::recommended_delivery_mode(target_kind);
        let channel_name: &str = match mode {
            DeliveryChannelMode::WasmComponent => "prod-wasm",
            DeliveryChannelMode::DeclarativeData => "prod-decl",
        };
        let proxy_cfg: HotUpdateProxyConfig = HotUpdateProxyConfig::new(
            edge_server_url.clone(),
            Some(forward_proxy_url.clone()),
            Some("edge-user:edge-pass".to_string()),
            channel_name.to_string(),
            true,
            10,
        );
        let mut client_cfg: UpdateClientConfig = proxy_cfg.to_platform_client_config(
            target_kind,
            "multi-app".to_string(),
            signing_key.to_vec(),
        );
        client_cfg
            .set_reconnect_backoff_ms(25)
            .set_http_timeout_ms(2_000);
        let worker: UpdateWorkerHandle = UpdateClientConfig::start_updates(
            client_cfg,
            Arc::new(DefaultStateMigrator::default()),
            None,
        )
        .unwrap();
        let backend: Box<dyn PlatformBackend> = match target_kind {
            PlatformKind::HarmonyOs => {
                let mut harmony_host: HarmonyPlatform = HarmonyPlatform::default();
                harmony_host.set_capture_last_frame(true);
                Box::new(harmony_host)
            }
            PlatformKind::Wearable => {
                let mut wearable_host: WearablePlatform = WearablePlatform::default();
                wearable_host.set_capture_last_frame(true);
                Box::new(wearable_host)
            }
            PlatformKind::MiniApp => Box::new(MiniAppPlatform::default()),
            PlatformKind::QuickApp => Box::new(QuickAppPlatform::default()),
            PlatformKind::Terminal => {
                let mut tui_host: TerminalPlatform =
                    TerminalPlatform::with_mode(TerminalHostMode::InteractiveTui);
                tui_host.set_emit_os_streams(false);
                Box::new(tui_host)
            }
            PlatformKind::TerminalCli => {
                let mut cli_host: TerminalPlatform =
                    TerminalPlatform::with_mode(TerminalHostMode::StaticCli);
                cli_host.set_emit_os_streams(false);
                Box::new(cli_host)
            }
            other_kind => Box::new({
                let mut item_val: HeadlessPlatform =
                    HeadlessPlatform::emulating(other_kind, 2.0, SafeAreaInsets::default());
                let _: &mut HeadlessPlatform = item_val.set_capture_last_frame(true);
                item_val
            }),
        };
        let mut win_cfg: WindowConfig = WindowConfig::default();
        win_cfg
            .set_size(480, 320)
            .set_render(RenderConfig::software());
        let mut app_cfg: AppConfig = AppConfig::default();
        app_cfg.set_window(win_cfg);
        let mut app: App = App::with_platform(app_cfg, backend).unwrap();
        let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
        let mount_hub: DynamicUpdateHub = hub.clone();
        let _: NodeId = app.mount(move || {
            let mut cx: Context = Context::current();
            let root: NodeId = cx.view(Style::default().column().width(Length::Percent(100.0)));
            let dyn_page: NodeId = NodeInitPatch::mount_dynamic_page_slot(
                "/multi-ota".to_string(),
                Style::default(),
                Some(mount_hub.clone()),
                Rc::new(|| NodeInitPatch::mount_plain_text_str("Fallback v0")),
            );
            let dyn_badge: NodeId = NodeInitPatch::mount_dynamic_slot(
                "ota_badge".to_string(),
                Style::default(),
                Some(mount_hub.clone()),
                Rc::new(|| NodeInitPatch::mount_plain_text_str("Badge v0")),
            );
            cx.append(root, dyn_page);
            cx.append(root, dyn_badge);
            root
        });
        let mut synced_v1: bool = false;
        for _ in 0..80 {
            if let Ok(Some(cand)) = hub.sync_from_worker(&worker)
                && cand.get_manifest().get_release_seq() == 1
            {
                synced_v1 = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            synced_v1,
            "platform {target_kind:?} failed to pull v1 over forward proxy"
        );
        let stats_v1: FrameStats = app.step_frame().unwrap();
        let text_v1: String = app.get_scene().with_read(
            |tree: &SceneTree| TerminalCellGrid::render_static_plain_text(tree, 100, 24),
            String::new(),
        );
        assert!(
            text_v1.contains("Multi OTA v1"),
            "platform {target_kind:?} scene did not render v1 payload, got: {text_v1:?}"
        );
        host_slots.push(PlatformHostSlot {
            platform: target_kind,
            app,
            hub,
            worker,
            frame_v1: stats_v1.get_frame_hash(),
            text_v1,
        });
    }
    let (wasm_m2, wasm_b2): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_wasm_track_release(2, "Multi OTA v2");
    let (decl_m2, decl_b2): (ReleaseManifest, BTreeMap<String, Vec<u8>>) =
        build_decl_track_release(2, "Multi OTA v2");
    for slot in host_slots.iter() {
        let sse_ready_deadline: Instant = Instant::now() + Duration::from_secs(2);
        while !slot.worker.is_sse_live() {
            assert!(
                Instant::now() < sse_ready_deadline,
                "platform {:?} SSE subscription was not ready before v2 publish; last_error={:?}",
                slot.platform,
                slot.worker.last_error()
            );
            thread::yield_now();
        }
    }
    let _: PublishReport = server
        .store()
        .publish_direct(wasm_m2, &wasm_b2, signing_key)
        .unwrap();
    let _: PublishReport = server
        .store()
        .publish_direct(decl_m2, &decl_b2, signing_key)
        .unwrap();
    for slot in host_slots.iter_mut() {
        let mut synced_v2: bool = false;
        for _ in 0..100 {
            if let Ok(Some(cand)) = slot.hub.sync_from_worker(&slot.worker)
                && cand.get_manifest().get_release_seq() == 2
            {
                synced_v2 = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            synced_v2,
            "platform {:?} failed to live hot-update to v2 over SSE proxy",
            slot.platform
        );
        let stats_v2: FrameStats = slot.app.step_frame().unwrap();
        let text_v2: String = slot.app.get_scene().with_read(
            |tree: &SceneTree| TerminalCellGrid::render_static_plain_text(tree, 100, 24),
            String::new(),
        );
        assert!(
            text_v2.contains("Multi OTA v2"),
            "platform {:?} did not render v2 after live hot-swap: {text_v2:?}",
            slot.platform
        );
        assert_ne!(text_v2, slot.text_v1);
        if !slot.platform.is_terminal() {
            assert_ne!(stats_v2.get_frame_hash(), slot.frame_v1);
        }
    }
    let rb_wasm: PublishReport = server
        .store()
        .rollback_release("multi-app", "prod-wasm", 1, signing_key)
        .unwrap();
    assert_eq!(rb_wasm.get_to_release(), 3);
    let rb_decl: PublishReport = server
        .store()
        .rollback_release("multi-app", "prod-decl", 1, signing_key)
        .unwrap();
    assert_eq!(rb_decl.get_to_release(), 3);
    for slot in host_slots.iter_mut() {
        let mut synced_v3: bool = false;
        for _ in 0..100 {
            if let Ok(Some(cand)) = slot.hub.sync_from_worker(&slot.worker)
                && cand.get_manifest().get_release_seq() == 3
            {
                assert_eq!(cand.get_manifest().rollback_of_seq(), Some(1));
                synced_v3 = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            synced_v3,
            "platform {:?} failed to apply rollback v3 over proxy",
            slot.platform
        );
        let _: FrameStats = slot.app.step_frame().unwrap();
        let text_v3: String = slot.app.get_scene().with_read(
            |tree: &SceneTree| TerminalCellGrid::render_static_plain_text(tree, 100, 24),
            String::new(),
        );
        assert!(
            text_v3.contains("Multi OTA v1"),
            "platform {:?} rollback v3 did not restore v1 content: {text_v3:?}",
            slot.platform
        );
    }
    let chrome_bin_opt: Option<PathBuf> = env::var("EUV_CHROME_BIN")
        .ok()
        .map(PathBuf::from)
        .filter(|candidate: &PathBuf| candidate.exists())
        .or_else(|| {
            let mac_chrome: PathBuf =
                PathBuf::from("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome");
            mac_chrome.exists().then_some(mac_chrome)
        });
    if let Some(chrome_bin) = chrome_bin_opt {
        let chrome_profile: PathBuf = base_dir.join("chrome_profile");
        fs::create_dir_all(&chrome_profile).unwrap();
        let target_url: String = format!("{scheme_http}://{web_gateway_addr}/index.html");
        let chrome_out: Output = Command::new(&chrome_bin)
            .arg("--headless=new")
            .arg("--disable-gpu")
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--use-mock-keychain")
            .arg("--password-store=basic")
            .arg("--disable-features=KeychainKeyProviderUserDataDirProtection")
            .arg(format!("--user-data-dir={}", chrome_profile.display()))
            .arg("--virtual-time-budget=3000")
            .arg("--dump-dom")
            .arg(&target_url)
            .output()
            .unwrap();
        let dom_stdout: String = String::from_utf8_lossy(&chrome_out.stdout).into_owned();
        assert!(
            dom_stdout.contains("OTA_CHROME_VERIFIED_SEQ_3"),
            "headless Chrome failed to fetch & verify WASM hot-update through gateway proxy; dom={dom_stdout}"
        );
        assert!(gateway_requests.load(Ordering::Acquire) >= 3);
    }
    assert!(authed_requests.load(Ordering::Acquire) >= 26);
    for mut slot in host_slots.into_iter() {
        slot.worker.stop();
    }
    proxy_running.store(false, Ordering::Release);
    drop(forward_thread.join());
    drop(gateway_thread.join());
    server.shutdown();
    drop(fs::remove_dir_all(&base_dir));
}

#[cfg(feature = "update-server")]
fn build_decl_release(seq: u64, title: &str) -> (ReleaseManifest, BTreeMap<String, Vec<u8>>) {
    let page_spec: DynamicNodeSpec = DynamicNodeSpec::text(title.to_string());
    let page_bytes: Vec<u8> = serde_json::to_vec(&page_spec).unwrap();
    let page_sha: String = DynamicCrypto::sha256_hex(&page_bytes);
    let banner_spec: DynamicNodeSpec = DynamicNodeSpec::text(format!("Banner {title}"));
    let banner_bytes: Vec<u8> = serde_json::to_vec(&banner_spec).unwrap();
    let banner_sha: String = DynamicCrypto::sha256_hex(&banner_bytes);
    let page_key: String = format!("page-live@{seq}.0.0");
    let banner_key: String = format!("banner@{seq}.0.0");
    let mut page_art: BlobArtifact = BlobArtifact::new(
        "page-live".to_string(),
        format!("{seq}.0.0"),
        page_sha.clone(),
        page_bytes.len() as u64,
        ArtifactKind::DeclarativeSpec,
    );
    page_art
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_dependencies(vec![banner_key.clone()]);
    let mut banner_art: BlobArtifact = BlobArtifact::new(
        "banner".to_string(),
        format!("{seq}.0.0"),
        banner_sha.clone(),
        banner_bytes.len() as u64,
        ArtifactKind::DeclarativeSpec,
    );
    banner_art
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let mut slots: BTreeMap<String, String> = BTreeMap::new();
    let _: Option<String> = slots.insert("proxy_banner".to_string(), banner_key);
    let mut route: RouteManifest = RouteManifest::new("/live-proxy".to_string(), page_key);
    route.set_slot_bindings(slots);
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "showcase".to_string(),
        "prod".to_string(),
        ReleaseManifest::default_track_for(
            DYNAMIC_HOST_ABI_V1,
            DeliveryChannelMode::DeclarativeData,
        ),
        seq,
        DeliveryChannelMode::DeclarativeData,
    );
    manifest
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    manifest.insert_artifact(page_art);
    manifest.insert_artifact(banner_art);
    manifest.insert_route(route).unwrap();
    let mut blobs: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blobs.insert(page_sha, page_bytes);
    let _: Option<Vec<u8>> = blobs.insert(banner_sha, banner_bytes);
    (manifest, blobs)
}

#[cfg(feature = "update-server")]
fn build_wasm_track_release(
    release_seq: u64,
    label: &str,
) -> (ReleaseManifest, BTreeMap<String, Vec<u8>>) {
    let page_wasm: Vec<u8> =
        WasmSandboxConfig::build_partial_widget_wasm(label, release_seq, 0x1D4ED8);
    let page_sha: String = DynamicCrypto::sha256_hex(&page_wasm);
    let badge_wasm: Vec<u8> = WasmSandboxConfig::build_partial_widget_wasm(
        &format!("Badge {label}"),
        release_seq,
        0x0F766E,
    );
    let badge_sha: String = DynamicCrypto::sha256_hex(&badge_wasm);
    let page_key: String = format!("multi-page@{release_seq}.0.0");
    let badge_key: String = format!("multi-badge@{release_seq}.0.0");
    let page_artifact: BlobArtifact = BlobArtifact::new(
        "multi-page".to_string(),
        format!("{release_seq}.0.0"),
        page_sha.clone(),
        page_wasm.len() as u64,
        ArtifactKind::WasmComponent,
    )
    .with_contract(
        "euv:multi-page/v1",
        1,
        1,
        DYNAMIC_HOST_ABI_V1,
        DYNAMIC_HOST_ABI_V1,
    );
    let badge_artifact: BlobArtifact = BlobArtifact::new(
        "multi-badge".to_string(),
        format!("{release_seq}.0.0"),
        badge_sha.clone(),
        badge_wasm.len() as u64,
        ArtifactKind::WasmComponent,
    )
    .with_contract(
        "euv:multi-badge/v1",
        1,
        1,
        DYNAMIC_HOST_ABI_V1,
        DYNAMIC_HOST_ABI_V1,
    );
    let route_entry: RouteManifest = RouteManifest::new("/multi-ota".to_string(), page_key)
        .with_slot("ota_badge".to_string(), badge_key);
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "multi-app".to_string(),
        "prod-wasm".to_string(),
        ReleaseManifest::default_track_for(DYNAMIC_HOST_ABI_V1, DeliveryChannelMode::WasmComponent),
        release_seq,
        DeliveryChannelMode::WasmComponent,
    );
    manifest
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let _: &mut ReleaseManifest = manifest
        .insert_artifact(page_artifact)
        .insert_artifact(badge_artifact)
        .insert_route(route_entry)
        .unwrap();
    let mut blob_map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blob_map.insert(page_sha, page_wasm);
    let _: Option<Vec<u8>> = blob_map.insert(badge_sha, badge_wasm);
    (manifest, blob_map)
}

#[cfg(feature = "update-server")]
fn build_decl_track_release(
    release_seq: u64,
    label: &str,
) -> (ReleaseManifest, BTreeMap<String, Vec<u8>>) {
    let page_spec: DynamicNodeSpec = DynamicNodeSpec::text(label.to_string());
    let page_bytes: Vec<u8> = serde_json::to_vec(&page_spec).unwrap();
    let page_sha: String = DynamicCrypto::sha256_hex(&page_bytes);
    let badge_spec: DynamicNodeSpec = DynamicNodeSpec::text(format!("Badge {label}"));
    let badge_bytes: Vec<u8> = serde_json::to_vec(&badge_spec).unwrap();
    let badge_sha: String = DynamicCrypto::sha256_hex(&badge_bytes);
    let page_key: String = format!("multi-page@{release_seq}.0.0");
    let badge_key: String = format!("multi-badge@{release_seq}.0.0");
    let mut page_artifact: BlobArtifact = BlobArtifact::new(
        "multi-page".to_string(),
        format!("{release_seq}.0.0"),
        page_sha.clone(),
        page_bytes.len() as u64,
        ArtifactKind::DeclarativeSpec,
    );
    page_artifact
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_dependencies(vec![badge_key.clone()]);
    let mut badge_artifact: BlobArtifact = BlobArtifact::new(
        "multi-badge".to_string(),
        format!("{release_seq}.0.0"),
        badge_sha.clone(),
        badge_bytes.len() as u64,
        ArtifactKind::DeclarativeSpec,
    );
    badge_artifact
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let route_entry: RouteManifest = RouteManifest::new("/multi-ota".to_string(), page_key)
        .with_slot("ota_badge".to_string(), badge_key);
    let mut manifest: ReleaseManifest = ReleaseManifest::new(
        DYNAMIC_MANIFEST_SCHEMA_V1,
        "multi-app".to_string(),
        "prod-decl".to_string(),
        ReleaseManifest::default_track_for(
            DYNAMIC_HOST_ABI_V1,
            DeliveryChannelMode::DeclarativeData,
        ),
        release_seq,
        DeliveryChannelMode::DeclarativeData,
    );
    manifest
        .set_min_host_abi(DYNAMIC_HOST_ABI_V1)
        .set_max_host_abi(DYNAMIC_HOST_ABI_V1);
    let _: &mut ReleaseManifest = manifest
        .insert_artifact(page_artifact)
        .insert_artifact(badge_artifact)
        .insert_route(route_entry)
        .unwrap();
    let mut blob_map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let _: Option<Vec<u8>> = blob_map.insert(page_sha, page_bytes);
    let _: Option<Vec<u8>> = blob_map.insert(badge_sha, badge_bytes);
    (manifest, blob_map)
}

#[cfg(feature = "update-server")]
#[test]
fn cli_update_push_watch_live_app_step_frame_auto_sync_persistence_and_rollback_e2e() {
    let base: PathBuf = env::temp_dir().join("euv_cli_live_push_watch_auto_sync_e2e");
    let store_dir: PathBuf = base.join("store");
    let cache_dir: PathBuf = base.join("client-cache");
    let watch_file: PathBuf = base.join("watched_banner.json");
    drop(fs::remove_dir_all(&base));
    fs::create_dir_all(&base).unwrap();
    let secret: &str = "euv-e2e-push-watch-secret";

    let mut srv_cfg: UpdateServerConfig = UpdateServerConfig::default();
    srv_cfg
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_heartbeat_ms(0)
        .set_watch_poll_ms(25);
    let mut server: UpdateServerHandle = start_update_server(srv_cfg).unwrap();
    let server_url: String = server.url();

    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let mut proxy_cfg: HotUpdateProxyConfig =
        HotUpdateProxyConfig::new(server_url.clone(), None, None, "prod".to_string(), true, 5);
    let _: &mut HotUpdateProxyConfig = proxy_cfg.set_cache_dir(Some(cache_dir.clone()));
    let client_cfg: UpdateClientConfig =
        proxy_cfg.to_client_config("euv-showcase".to_string(), secret.as_bytes().to_vec());
    app.enable_hot_updates(client_cfg.clone()).unwrap();
    let _: FrameStats = app.step_frame().unwrap();

    let push_v1_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "push",
        "--store",
        store_dir.to_str().unwrap(),
        "--title",
        "Live Push v1 Declarative",
        "--body",
        "Delivered via SSE auto-sync",
        "--signing-key",
        secret,
    ])
    .unwrap();
    let out_v1: String = Cli::execute(&push_v1_cli).unwrap();
    assert!(out_v1.contains("\"to_release\": 1"));

    let mut reached_v1: bool = false;
    for _ in 0..80 {
        let _: FrameStats = app.step_frame().unwrap();
        if hub.component_version("promo_banner") == 1 && hub.page_version("/dynamic-panel") == 1 {
            reached_v1 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        reached_v1,
        "App::step_frame did not auto-apply pushed declarative v1"
    );

    let push_v2_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "push",
        "--store",
        store_dir.to_str().unwrap(),
        "--title",
        "Live Push v2 WASM",
        "--wasm-widget",
        "--signing-key",
        secret,
    ])
    .unwrap();
    let out_v2: String = Cli::execute(&push_v2_cli).unwrap();
    assert!(out_v2.contains("\"to_release\": 2"));

    let mut reached_v2: bool = false;
    for _ in 0..80 {
        let _: FrameStats = app.step_frame().unwrap();
        if hub.component_version("promo_banner") == 2 {
            reached_v2 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        reached_v2,
        "App::step_frame did not auto-apply pushed WASM v2"
    );

    let spec_v3: DynamicNodeSpec = DynamicNodeSpec::card("Watched Spec v3".to_string());
    fs::write(&watch_file, to_string_pretty(&spec_v3).unwrap()).unwrap();
    let watch_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "watch",
        "--store",
        store_dir.to_str().unwrap(),
        "--file",
        watch_file.to_str().unwrap(),
        "--slot",
        "promo_banner",
        "--once",
        "--signing-key",
        secret,
    ])
    .unwrap();
    let out_v3: String = Cli::execute(&watch_cli).unwrap();
    assert!(out_v3.contains("\"to_release\": 3"));

    let mut reached_v3: bool = false;
    for _ in 0..80 {
        let _: FrameStats = app.step_frame().unwrap();
        if hub.component_version("promo_banner") == 3 {
            reached_v3 = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        reached_v3,
        "App::step_frame did not auto-apply watched slot-only v3"
    );
    assert_eq!(hub.page_version("/dynamic-panel"), 2);
    let live_status: HotUpdateLiveStatus = hub.hot_update_status();
    assert!(live_status.get_connected());
    assert_eq!(live_status.get_active_release_seq(), 3);
    assert!(
        !hub.needs_hot_update_poll(),
        "steady-state connected hub must stay on zero-cost false attention fast-path"
    );

    app.disable_hot_updates();
    drop(app);
    server.shutdown();

    let cold_hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let cold_cand: PreparedReleaseCandidate = cold_hub
        .restore_cached_hot_updates(&client_cfg)
        .unwrap()
        .expect("offline cold restart restores persisted release v3");
    assert_eq!(cold_cand.get_manifest().get_release_seq(), 3);
    assert_eq!(cold_hub.component_version("promo_banner"), 3);

    let mut srv_cfg_2: UpdateServerConfig = UpdateServerConfig::default();
    srv_cfg_2
        .set_store_root(store_dir.clone())
        .set_host("127.0.0.1".to_string())
        .set_port(0)
        .set_heartbeat_ms(0)
        .set_watch_poll_ms(25);
    let mut server_2: UpdateServerHandle = start_update_server(srv_cfg_2).unwrap();
    let mut app_2: App = App::new({
        let mut headless_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let hub_2: DynamicUpdateHub = app_2.get_dynamic_hub().clone();
    let mut proxy_cfg_2: HotUpdateProxyConfig =
        HotUpdateProxyConfig::new(server_2.url(), None, None, "prod".to_string(), true, 5);
    let _: &mut HotUpdateProxyConfig = proxy_cfg_2.set_cache_dir(Some(cache_dir.clone()));
    let client_cfg_2: UpdateClientConfig =
        proxy_cfg_2.to_client_config("euv-showcase".to_string(), secret.as_bytes().to_vec());
    app_2.enable_hot_updates(client_cfg_2).unwrap();
    let _: FrameStats = app_2.step_frame().unwrap();
    assert_eq!(hub_2.component_version("promo_banner"), 3);

    let rb_cli: Cli = Cli::try_parse_from([
        "euv",
        "update",
        "rollback",
        "--store",
        store_dir.to_str().unwrap(),
        "--project",
        "euv-showcase",
        "--channel",
        "prod",
        "--to-release",
        "1",
        "--signing-key",
        secret,
    ])
    .unwrap();
    let out_rb: String = Cli::execute(&rb_cli).unwrap();
    assert!(out_rb.contains("\"to_release\": 4"));

    let mut reached_rb: bool = false;
    for _ in 0..80 {
        let _: FrameStats = app_2.step_frame().unwrap();
        if hub_2.component_version("promo_banner") == 4 {
            reached_rb = true;
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    assert!(
        reached_rb,
        "App::step_frame did not auto-apply monotonic rollback v4 (Declarative after WASM)"
    );
    app_2.disable_hot_updates();
    drop(app_2);
    server_2.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn round2_mobile_host_templates_expose_live_updater_progress_and_guest_sync() {
    let android_rs: &str = include_str!("../../src/builder/android/host_lib.rs.tmpl");
    assert!(android_rs.contains("sync_android_guest_updater"));
    assert!(android_rs.contains("push_guest_updater_sync"));
    assert!(android_rs.contains(".total"));
    assert!(android_rs.contains("android_call_http_download(&url_owned, &dest_str)"));
    assert!(!android_rs.contains("get_monospace"));
    assert!(android_rs.contains("FontFamily::Serif"));
    assert!(android_rs.contains("FontFamily::Monospace"));
    let android_java: &str = include_str!("../../src/builder/android/euv_native_bridge.java.tmpl");
    assert!(android_java.contains("Accept-Encoding"));
    assert!(android_java.contains("Typeface.SERIF"));
    assert!(android_java.contains("destPath + \".total\""));
    assert!(android_java.contains("Content-Range"));
    let ios_rs: &str = include_str!("../../src/builder/apple/ios_host_lib.rs.tmpl");
    assert!(ios_rs.contains("sync_ios_guest_updater"));
    assert!(ios_rs.contains("push_guest_updater_sync"));
    assert!(ios_rs.contains("euv_ios_http_download_progress"));
    let ios_m: &str = include_str!("../../src/builder/apple/ios_main.m.tmpl");
    assert!(ios_m.contains("euv_ios_http_download_progress"));
    assert!(ios_m.contains("Accept-Encoding"));
    assert!(ios_m.contains("countOfBytesReceived"));
}

#[test]
fn cli_docs_dev_server_enforces_404_strict_base_prefixed_hmr_media_watch_and_stale_pruning() {
    let base: PathBuf = env::temp_dir().join(format!("euv_cli_docs_dev_fixes_{}", process::id()));
    drop(fs::remove_dir_all(&base));
    let src: PathBuf = base.join("site");
    let out: PathBuf = base.join("dist");
    fs::create_dir_all(src.join("guide")).unwrap();
    fs::create_dir_all(src.join("orphan")).unwrap();
    fs::write(src.join("README.md"), "# Home\n\nDocs index.\n").unwrap();
    fs::write(src.join("guide/keep.md"), "# Keep\n\nKEEP_MARKER\n").unwrap();
    let stale_md: PathBuf = src.join("guide/stale.md");
    fs::write(&stale_md, "# Stale\n\nSTALE_MARKER\n").unwrap();
    let orphan_md: PathBuf = src.join("orphan/bye.md");
    fs::write(&orphan_md, "# Bye\n\nORPHAN_MARKER\n").unwrap();
    fs::write(src.join("euv.toml"), "[docs]\nwasm = false\n").unwrap();
    for asset_name in [
        "anim.gif",
        "icon.ico",
        "pic.avif",
        "clip.mp4",
        "clip.webm",
        "doc.pdf",
        "font.woff2",
    ] {
        fs::write(src.join("guide").join(asset_name), b"media-bytes").unwrap();
    }
    let watch_snap: WatchSnapshot = WatchSnapshot::scan(&src, &WATCH_EXTS_DOCS).unwrap();
    assert!(watch_snap.get_entries().contains_key(&src.join("euv.toml")));
    for asset_name in [
        "anim.gif",
        "icon.ico",
        "pic.avif",
        "clip.mp4",
        "clip.webm",
        "doc.pdf",
        "font.woff2",
    ] {
        assert!(
            watch_snap
                .get_entries()
                .contains_key(&src.join("guide").join(asset_name))
        );
    }
    let mut cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(src.clone())
        .set_out_dir(out.clone())
        .set_base_url("/euv".to_string())
        .set_port(0)
        .set_poll_ms(40)
        .set_debounce_ms(30)
        .set_enable_ota(true);
    let mut handle: DevServerHandle = Cli::start_dev_server(cfg).unwrap();
    let addr: SocketAddr = handle.address();
    let keep_resp: String = http_get_string(addr, "/euv/guide/keep/");
    assert!(keep_resp.contains("200 OK"));
    assert!(keep_resp.contains("KEEP_MARKER"));
    assert!(keep_resp.contains("/euv/__euv_hmr"));
    let mut sse_stream: TcpStream = TcpStream::connect(addr).unwrap();
    sse_stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    sse_stream
        .write_all(b"GET /euv/__euv_hmr HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .unwrap();
    let mut sse_reader: BufReader<TcpStream> = BufReader::new(sse_stream);
    let mut sse_status: String = String::new();
    let _: usize = sse_reader.read_line(&mut sse_status).unwrap();
    assert!(sse_status.contains("200 OK"));
    drop(sse_reader);
    let missing_resp: String = http_get_string(addr, "/euv/guide/does-not-exist");
    assert!(missing_resp.contains("404 Not Found"));
    assert!(missing_resp.contains("Page Not Found"));
    assert!(!missing_resp.contains("<p>Docs index.</p>"));
    let unprefixed_page: String = http_get_string(addr, "/guide/keep/");
    assert!(unprefixed_page.contains("404 Not Found"));
    let unprefixed_root: String = http_get_string(addr, "/");
    assert!(unprefixed_root.contains("404 Not Found"));
    let wrong_prefix: String = http_get_string(addr, "/euv-other/guide/keep/");
    assert!(wrong_prefix.contains("404 Not Found"));
    fs::write(
        out.join("404.html"),
        "<html><body>CUSTOM_DOCS_404</body></html>",
    )
    .unwrap();
    let custom_404_resp: String = http_get_string(addr, "/euv/guide/does-not-exist");
    assert!(custom_404_resp.contains("404 Not Found"));
    assert!(custom_404_resp.contains("CUSTOM_DOCS_404"));
    let initial_stale: String = http_get_string(addr, "/euv/guide/stale/");
    assert!(initial_stale.contains("200 OK"));
    assert!(initial_stale.contains("STALE_MARKER"));
    thread::sleep(Duration::from_millis(60));
    fs::remove_file(&stale_md).unwrap();
    fs::remove_file(&orphan_md).unwrap();
    let mut rebuilt: bool = false;
    for _ in 0..80 {
        if handle.revision() >= 2 {
            rebuilt = true;
            break;
        }
        thread::sleep(Duration::from_millis(30));
    }
    assert!(rebuilt);
    let pruned_stale_dir: String = http_get_string(addr, "/euv/guide/stale/");
    assert!(pruned_stale_dir.contains("404 Not Found"));
    let pruned_stale_html: String = http_get_string(addr, "/euv/guide/stale.html");
    assert!(pruned_stale_html.contains("404 Not Found"));
    let pruned_orphan: String = http_get_string(addr, "/euv/orphan/bye/");
    assert!(pruned_orphan.contains("404 Not Found"));
    assert!(!out.join("orphan").exists());
    let kept_after_rebuild: String = http_get_string(addr, "/euv/guide/keep/");
    assert!(kept_after_rebuild.contains("200 OK"));
    assert!(out.join("404.html").is_file());
    handle.shutdown();
    drop(fs::remove_dir_all(&base));
}

#[test]
fn cli_docs_hmr_wasm_shells_spa_locales_mime_and_nested_out_pruning() {
    let base: PathBuf = env::temp_dir().join(format!("euv_cli_docs_cov_{}", process::id()));
    drop(fs::remove_dir_all(&base));
    let wasm_out: PathBuf = base.join("wasm_out");
    fs::create_dir_all(wasm_out.join("en")).unwrap();
    fs::create_dir_all(wasm_out.join("zh")).unwrap();
    fs::create_dir_all(wasm_out.join(".hidden")).unwrap();
    fs::write(
        wasm_out.join("index.html"),
        "<html><body>root-shell</body></html>",
    )
    .unwrap();
    fs::write(
        wasm_out.join("404.html"),
        "<html><body>root-404</body></html>",
    )
    .unwrap();
    fs::write(
        wasm_out.join("en/index.html"),
        "<html><body>en-shell</body></html>",
    )
    .unwrap();
    fs::write(
        wasm_out.join("zh/404.html"),
        "<html><body>zh-404</body></html>",
    )
    .unwrap();
    fs::write(
        wasm_out.join(".hidden/index.html"),
        "<html><body>hidden-shell</body></html>",
    )
    .unwrap();
    hot::inject_hmr_into_wasm_docs_shells(&wasm_out, "/euv/__euv_hmr").unwrap();
    let root_idx: String = fs::read_to_string(wasm_out.join("index.html")).unwrap();
    let root_404: String = fs::read_to_string(wasm_out.join("404.html")).unwrap();
    let en_idx: String = fs::read_to_string(wasm_out.join("en/index.html")).unwrap();
    let zh_404: String = fs::read_to_string(wasm_out.join("zh/404.html")).unwrap();
    let hidden_idx: String = fs::read_to_string(wasm_out.join(".hidden/index.html")).unwrap();
    assert!(root_idx.contains("/euv/__euv_hmr"));
    assert!(root_404.contains("/euv/__euv_hmr"));
    assert!(en_idx.contains("/euv/__euv_hmr"));
    assert!(zh_404.contains("/euv/__euv_hmr"));
    assert!(!hidden_idx.contains("/euv/__euv_hmr"));
    let spa_en: Option<PathBuf> =
        hot::resolve_static_file_with_spa(&wasm_out, "/en/guide/getting-started", true);
    assert_eq!(spa_en, Some(wasm_out.join("en/index.html")));
    let spa_root: Option<PathBuf> =
        hot::resolve_static_file_with_spa(&wasm_out, "/unknown/deep/page", true);
    assert_eq!(spa_root, Some(wasm_out.join("index.html")));
    let no_spa: Option<PathBuf> =
        hot::resolve_static_file_with_spa(&wasm_out, "/en/guide/getting-started", false);
    assert!(no_spa.is_none());
    for (name, expected) in [
        ("clip.mp4", "video/mp4"),
        ("clip.webm", "video/webm"),
        ("spec.pdf", "application/pdf"),
        ("hero.avif", "image/avif"),
        ("icon.ico", "image/x-icon"),
        ("font.woff2", "font/woff2"),
        ("font.woff", "font/woff"),
        ("font.ttf", "font/ttf"),
        ("bundle.euvz", "application/octet-stream"),
        ("notes.txt", "text/plain; charset=utf-8"),
        ("rawfile", "application/octet-stream"),
    ] {
        assert_eq!(hot::mime_type_for_path(Path::new(name)), expected);
    }
    let nested_src: PathBuf = base.join("nested_src");
    let nested_out: PathBuf = nested_src.join("dist_out");
    let stale_stage: PathBuf = nested_out.join(".euv-docs-stage");
    fs::create_dir_all(&stale_stage).unwrap();
    fs::write(stale_stage.join("leftover.txt"), "stale").unwrap();
    fs::write(nested_src.join("README.md"), "# Nested Home\n\nBody.\n").unwrap();
    fs::write(nested_src.join("guide.md"), "# Guide\n\nText.\n").unwrap();
    let mut nested_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = nested_cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(nested_src.clone())
        .set_out_dir(nested_out.clone())
        .set_port(0)
        .set_poll_ms(40);
    let mut nested_handle: DevServerHandle = Cli::start_dev_server(nested_cfg).unwrap();
    assert!(nested_out.join("index.html").is_file());
    assert!(!nested_out.join(".euv-docs-stage").exists());
    assert!(!nested_out.join("dist_out").exists());
    nested_handle.shutdown();
    let missing_src: PathBuf = base.join("does_not_exist_src");
    let missing_out: PathBuf = base.join("missing_out");
    let mut err_cfg: DevServerConfig = DevServerConfig::default();
    let _: &mut DevServerConfig = err_cfg
        .set_target(DevTargetArg::Docs)
        .set_src_dir(missing_src)
        .set_out_dir(missing_out.clone())
        .set_port(0);
    let err_res: io::Result<DevServerHandle> = Cli::start_dev_server(err_cfg);
    assert!(err_res.is_err());
    assert!(!missing_out.join(".euv-docs-stage").exists());
    drop(fs::remove_dir_all(&base));
}
