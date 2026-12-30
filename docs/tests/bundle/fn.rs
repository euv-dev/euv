use super::*;

fn assert_profile_disables_incremental(cargo_toml: &str, profile_name: &str) {
    let header: String = format!("[profile.{profile_name}]");
    let body: &str = cargo_toml.split(header.as_str()).nth(1).unwrap();
    let body: &str = body.split('[').next().unwrap();
    assert!(
        body.lines()
            .any(|line: &str| line.trim() == "incremental = false"),
        "{profile_name} profile must disable incremental compilation: {body}"
    );
}

#[test]
fn docs_wasm_generated_manifest_disables_incremental_for_debug_and_release() {
    let child_mode: &str = "EUV_DOCS_MANIFEST_TEST_CHILD";
    if let Some(expected) = env::var_os(child_mode) {
        let root: PathBuf = env::temp_dir();
        assert_eq!(root, PathBuf::from(expected));
        assert_eq!(root.file_name(), Some(OsStr::new("wrapper-sandbox")));
        assert!(fs::read_dir(&root).unwrap().next().is_none());
        let docs_dir: PathBuf = root.join("docs");
        fs::create_dir_all(docs_dir.join("zh")).unwrap();
        fs::write(
            root.join("README.md"),
            "---\nsite:\n  title: Manifest Test\nlocales:\n  - prefix: /\n    dir: zh\n    lang: zh-CN\n    label: Chinese\n---\n",
        )
        .unwrap();
        fs::write(
            docs_dir.join("zh/README.md"),
            "---\nhome: true\ntitle: Manifest Test\n---\n\n# Manifest Test\n",
        )
        .unwrap();
        let error: io::Error = DocsBuildOptions::build_multilocale_wasm_site(
            &docs_dir,
            &root.join("out"),
            false,
            Some("zh"),
        )
        .unwrap_err();
        assert!(error.to_string().contains("wasm-pack build failed"));
        let leftover: usize = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry: io::Result<DirEntry>| entry.ok())
            .filter(|entry: &DirEntry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("euv-docs-wasm-builder")
            })
            .count();
        assert_eq!(leftover, 0);
        let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let cargo_toml: String = render_wrapper_cargo_toml(&manifest_dir);
        assert!(cargo_toml.contains("euv-reactive = { path ="));
        assert!(cargo_toml.contains("euv-binding = { path ="));
        assert_profile_disables_incremental(&cargo_toml, "dev");
        assert_profile_disables_incremental(&cargo_toml, "release");
        let release_body: &str = cargo_toml
            .split("[profile.release]")
            .nth(1)
            .unwrap()
            .split('[')
            .next()
            .unwrap();
        for setting in [
            "opt-level = \"z\"",
            "lto = true",
            "codegen-units = 1",
            "panic = \"abort\"",
            "strip = \"debuginfo\"",
        ] {
            assert!(
                release_body
                    .lines()
                    .any(|line: &str| line.trim() == setting)
            );
        }
        assert!(cargo_toml.contains("wasm-opt = false"));
        let stale_dir: PathBuf = root.join("stale-lock-check");
        fs::create_dir_all(&stale_dir).unwrap();
        fs::write(stale_dir.join("Cargo.toml"), "[package]\nname = \"old\"\n").unwrap();
        fs::write(stale_dir.join("Cargo.lock"), "# stale lock\n").unwrap();
        prepare_wrapper_builder_dir(&stale_dir, &manifest_dir).unwrap();
        assert!(!stale_dir.join("Cargo.lock").exists());
        assert!(stale_dir.join("src/lib.rs").is_file());
        return;
    }
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv-docs-manifest-test-{}-{stamp}", id()));
    let temp_dir: PathBuf = root.join("wrapper-sandbox");
    fs::create_dir(&root).unwrap();
    fs::create_dir(&temp_dir).unwrap();
    let output: Output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::bundle::r#fn::docs_wasm_generated_manifest_disables_incremental_for_debug_and_release",
            "--nocapture",
        ])
        .env(child_mode, &temp_dir)
        .env("TMPDIR", &temp_dir)
        .env("TMP", &temp_dir)
        .env("TEMP", &temp_dir)
        .env("PATH", "")
        .output()
        .unwrap();
    fs::remove_dir_all(&root).unwrap();
    assert!(
        output.status.success() && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
        "child manifest generation failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn wasm_glue_inline_transform_handles_multiline_exports_indented_default_and_script_close() {
    let sample_glue: &str = "  export function helper() { return '</script>'; }\nexport default function keepDecl() {}\nasync function __wbg_init(p) { return new URL('demo_bg.wasm', import.meta.url); }\nexport {\n    helper,\n    keepDecl,\n};\nexport default __wbg_init;\n";
    let inlined: String = transform_wasm_glue_inline(sample_glue, "demo_bg.wasm");
    assert!(inlined.contains("  function helper()"));
    assert!(inlined.contains("function keepDecl() {}"));
    assert!(!inlined.contains("export "));
    assert!(!inlined.contains("helper,"));
    assert!(!inlined.contains("</script>"));
    assert!(inlined.contains("<\\/script>"));
    assert!(inlined.contains("'./pkg/demo_bg.wasm'"));
}

#[test]
fn wasm_shell_js_fixes_paste_boot_pointer_capture_android_ios_firefox_and_streaming() {
    let shell: String = DocsBuildOptions::render_wasm_locale_shell_html(
        "en-US",
        "Demo",
        "Desc",
        "function __wbg_init(){}",
        "demo_bg.wasm",
    );
    assert!(shell.contains("ev.stopPropagation();"));
    assert!(shell.contains("const startRes=euv_docs_web_start()"));
    assert!(shell.contains("beforeinput"));
    assert!(shell.contains("deleteContentBackward"));
    assert!(shell.contains("deleteContentForward"));
    assert!(shell.contains("Math.min(entry.contentRect.height,vv.height)"));
    assert!(shell.contains("ev.key==='/'"));
    assert!(!shell.contains("if(isTouch(ev)){try{cvs.setPointerCapture"));
    assert!(shell.contains("instanceof TypeError"));
}

#[cfg(unix)]
#[test]
fn wasm_multilocale_builder_isolates_patches_layouts_assets_nojekyll_and_404() {
    let child_flag: &str = "EUV_DOCS_BUNDLE_E2E_CHILD";
    if env::var_os(child_flag).is_some() {
        let single_out: PathBuf = PathBuf::from(env::var("EUV_DOCS_BUNDLE_SINGLE_OUT").unwrap());
        let multi_out: PathBuf = PathBuf::from(env::var("EUV_DOCS_BUNDLE_MULTI_OUT").unwrap());
        let src_path: PathBuf = PathBuf::from(env::var("EUV_DOCS_BUNDLE_SRC").unwrap());
        let _: GeneratedSiteReport = DocsBuildOptions::build_multilocale_wasm_site(
            &src_path,
            &single_out,
            false,
            Some("en"),
        )
        .unwrap();
        let _: GeneratedSiteReport =
            DocsBuildOptions::build_multilocale_wasm_site(&src_path, &multi_out, false, None)
                .unwrap();
        return;
    }
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root: PathBuf = env::temp_dir().join(format!("euv_docs_bundle_e2e_{stamp}"));
    let bin_dir: PathBuf = root.join("bin");
    let src_dir: PathBuf = root.join("docs");
    let out_dir: PathBuf = root.join("out");
    let tmp_dir: PathBuf = root.join("tmp");
    let capture_toml: PathBuf = root.join("captured_cargo.toml");
    let capture_pwd: PathBuf = root.join("captured_pwd.txt");
    let _: io::Result<()> = fs::remove_dir_all(&root);
    fs::create_dir_all(&bin_dir).unwrap();
    fs::create_dir_all(&tmp_dir).unwrap();
    fs::create_dir_all(src_dir.join("en/API_Guide")).unwrap();
    fs::create_dir_all(src_dir.join("ja")).unwrap();
    fs::create_dir_all(src_dir.join("public/.well-known")).unwrap();
    fs::write(
        src_dir.join("public/.well-known/security.txt"),
        "Contact: security@example.com\n",
    )
    .unwrap();
    fs::write(
        root.join("README.md"),
        "---\nsite:\n  title: Multi Bundle\n  logo: /img/custom-logo.png\nlocales:\n  - prefix: /en-us/\n    dir: en\n    lang: en-US\n    label: English\n  - prefix: /ja/\n    dir: ja\n    lang: ja-JP\n    label: Japanese\n---\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("en/README.md"),
        "---\nhome: true\ntitle: EN Home\n---\n# EN Home\n",
    )
    .unwrap();
    fs::write(
        src_dir.join("en/API_Guide/doc.md"),
        "---\ntitle: API\n---\n# API\n\n![Pic](./pic.svg)\n",
    )
    .unwrap();
    fs::write(src_dir.join("en/API_Guide/pic.svg"), "<svg></svg>").unwrap();
    fs::write(
        src_dir.join("ja/README.md"),
        "---\nhome: true\ntitle: JA Home\n---\n# JA Home\n",
    )
    .unwrap();
    let stub_script: PathBuf = bin_dir.join("wasm-pack");
    let script_body: String = format!(
        "#!/bin/sh\nout_dir=\"\"\nout_name=\"\"\nwhile [ $# -gt 0 ]; do\n  case \"$1\" in\n    --out-dir) out_dir=\"$2\"; shift 2 ;;\n    --out-name) out_name=\"$2\"; shift 2 ;;\n    *) shift ;;\n  esac\ndone\npwd > \"{}\"\ncp Cargo.toml \"{}\"\nmkdir -p \"$out_dir\"\nprintf '\\0asm' > \"$out_dir/${{out_name}}_bg.wasm\"\nprintf 'export default function __wbg_init() {{}}\\n' > \"$out_dir/${{out_name}}.js\"\n",
        capture_pwd.display(),
        capture_toml.display()
    );
    fs::write(&stub_script, script_body).unwrap();
    let chmod_status: ExitStatus = Command::new("/bin/chmod")
        .args(["+x", stub_script.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(chmod_status.success());
    let single_out: PathBuf = out_dir.join("single");
    let multi_out: PathBuf = out_dir.join("multi");
    let existing_path: String = env::var("PATH").unwrap_or_default();
    let child_path: String = format!("{}:{existing_path}", bin_dir.display());
    let output: Output = Command::new(env::current_exe().unwrap())
        .args([
            "--exact",
            "tests::bundle::r#fn::wasm_multilocale_builder_isolates_patches_layouts_assets_nojekyll_and_404",
            "--nocapture",
        ])
        .env(child_flag, "1")
        .env("EUV_DOCS_BUNDLE_SRC", &src_dir)
        .env("EUV_DOCS_BUNDLE_SINGLE_OUT", &single_out)
        .env("EUV_DOCS_BUNDLE_MULTI_OUT", &multi_out)
        .env("TMPDIR", &tmp_dir)
        .env("TMP", &tmp_dir)
        .env("TEMP", &tmp_dir)
        .env("PATH", child_path)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "child bundle test failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let captured_toml: String = fs::read_to_string(&capture_toml).unwrap();
    let captured_pwd: String = fs::read_to_string(&capture_pwd).unwrap();
    assert!(captured_toml.contains("euv-reactive = { path ="));
    assert!(captured_toml.contains("euv-binding = { path ="));
    assert!(!captured_pwd.trim().ends_with("/euv-docs-wasm-builder"));
    let leftover_builders: usize = fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|entry: io::Result<DirEntry>| entry.ok())
        .filter(|entry: &DirEntry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("euv-docs-wasm-builder")
        })
        .count();
    assert_eq!(leftover_builders, 0);
    assert!(single_out.join("en-us/index.html").is_file());
    assert!(!single_out.join("index.html").exists());
    assert!(single_out.join("en-us/api-guide/pic.svg").is_file());
    assert!(single_out.join(".nojekyll").is_file());
    assert!(single_out.join(".well-known/security.txt").is_file());
    let en_shell: String = fs::read_to_string(single_out.join("en-us/index.html")).unwrap();
    assert!(en_shell.contains("/img/custom-logo.png"));
    let en_404: String = fs::read_to_string(single_out.join("en-us/404.html")).unwrap();
    assert!(!en_404.contains("'./pkg/"));
    assert!(!en_404.contains("\"./pkg/"));
    assert!(multi_out.join("index.html").is_file());
    let root_redirect: String = fs::read_to_string(multi_out.join("index.html")).unwrap();
    assert!(root_redirect.contains("/en-us/") || root_redirect.contains("./en-us/"));
    let _: io::Result<()> = fs::remove_dir_all(&root);
}

fn cli_argv(parts: &[&str]) -> Vec<String> {
    parts
        .iter()
        .map(|item: &&str| (*item).to_string())
        .collect()
}

#[test]
fn cli_parser_supports_equals_forms_viewer_src_dir_build_flags_and_rejects_invalid_invocations() {
    let viewer_headless: DocsCliCommand =
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "./my-docs", "--headless"])).unwrap();
    match viewer_headless {
        DocsCliCommand::View(view) => {
            assert_eq!(view.get_src_dir(), Path::new("./my-docs"));
            assert!(view.get_headless());
            assert!(!view.get_interactive());
        }
        other => panic!("expected View command, got {other:?}"),
    }
    let viewer_interactive: DocsCliCommand = DocsCliCommand::parse(&cli_argv(&[
        "euv-docs",
        "./my-docs",
        "--title=Viewer Title",
        "--interactive",
    ]))
    .unwrap();
    match viewer_interactive {
        DocsCliCommand::View(view) => {
            assert_eq!(view.get_src_dir(), Path::new("./my-docs"));
            assert_eq!(view.try_get_title().as_deref(), Some("Viewer Title"));
            assert!(!view.get_headless());
            assert!(view.get_interactive());
        }
        other => panic!("expected View command, got {other:?}"),
    }
    let build_equals: DocsCliCommand = DocsCliCommand::parse(&cli_argv(&[
        "euv-docs",
        "./docs-src",
        "--out=./dist-out",
        "--title=Custom Docs",
        "--base=/subpath",
        "--locale=en",
        "--debug",
        "--static-html",
    ]))
    .unwrap();
    match build_equals {
        DocsCliCommand::Build(build) => {
            assert_eq!(build.get_src_dir(), Path::new("./docs-src"));
            assert_eq!(build.get_out_dir(), Path::new("./dist-out"));
            assert_eq!(build.try_get_title().as_deref(), Some("Custom Docs"));
            assert_eq!(build.get_base_url(), "/subpath");
            assert_eq!(build.try_get_locale_filter().as_deref(), Some("en"));
            assert!(!build.get_release_mode());
            assert!(build.get_force_static_html());
        }
        other => panic!("expected Build command, got {other:?}"),
    }
    let build_flag_only: DocsCliCommand =
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "--base=/docs"])).unwrap();
    assert!(matches!(build_flag_only, DocsCliCommand::Build(_)));
    let build_static_only: DocsCliCommand =
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "--static-html"])).unwrap();
    assert!(matches!(build_static_only, DocsCliCommand::Build(_)));
    let build_generate: DocsCliCommand =
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "--generate", "./src", "./out"])).unwrap();
    match build_generate {
        DocsCliCommand::Build(build) => {
            assert_eq!(build.get_src_dir(), Path::new("./src"));
            assert_eq!(build.get_out_dir(), Path::new("./out"));
        }
        other => panic!("expected Build command, got {other:?}"),
    }
    assert_eq!(
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "--help"])).unwrap(),
        DocsCliCommand::Help
    );
    assert_eq!(
        DocsCliCommand::parse(&cli_argv(&["euv-docs", "--version"])).unwrap(),
        DocsCliCommand::Version
    );
    let invalid_cases: [&[&str]; 14] = [
        &["euv-docs", "--out"],
        &["euv-docs", "--out", "--release"],
        &["euv-docs", "--out="],
        &["euv-docs", "--title"],
        &["euv-docs", "--title", "--headless"],
        &["euv-docs", "--title="],
        &["euv-docs", "--base"],
        &["euv-docs", "--base", "--static-html"],
        &["euv-docs", "--locale"],
        &["euv-docs", "--locale="],
        &["euv-docs", "--unknown-flag"],
        &["euv-docs", "./dir-a", "./dir-b"],
        &["euv-docs", "--out", "./dist", "--headless"],
        &["euv-docs", "--headless", "--interactive"],
    ];
    for case in invalid_cases {
        let err: String = DocsCliCommand::parse(&cli_argv(case)).unwrap_err();
        assert!(!err.is_empty(), "expected parse error for {case:?}");
    }
    let usage_text: String = DocsCliCommand::usage("0.1.0");
    for token in [
        "--title",
        "--base",
        "--generate",
        "--version",
        "--out",
        "--locale",
        "--static-html",
        "--headless",
        "--interactive",
    ] {
        assert!(usage_text.contains(token), "usage missing {token}");
    }
}
