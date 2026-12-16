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
        let cargo_toml: String =
            fs::read_to_string(root.join("euv-docs-wasm-builder/Cargo.toml")).unwrap();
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
