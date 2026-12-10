use super::*;

#[test]
fn cli_parses_verify_subcommand_flags_and_executes_ui_suite() {
    let parsed: Cli = Cli::try_parse_from([
        "euv",
        "verify",
        "--suite",
        "3d",
        "--viewports",
        "--fail-fast",
        "--json",
    ])
    .unwrap();
    match parsed.get_command() {
        Commands::Verify {
            suite,
            viewports,
            fail_fast,
            json,
            ..
        } => {
            assert_eq!(*suite, VerifySuiteArg::ThreeD);
            assert!(*viewports);
            assert!(*fail_fast);
            assert!(*json);
        }
        other => panic!("expected Commands::Verify, got {other:?}"),
    }
    let prev_path: PathBuf = env::temp_dir().join("euv-cli-verify-prev-unit-test.json");
    let out_path: PathBuf = env::temp_dir().join("euv-cli-verify-unit-test.json");
    let mut prev_opts: VerifyCliOptions = VerifyCliOptions::default();
    prev_opts
        .set_suite(VerifySuiteFilter::Ui)
        .set_json_out(Some(prev_path.clone()));
    let prev_summary: String = execute_verify_command(&prev_opts).unwrap();
    assert!(prev_summary.contains("EuvVerifyProtocol v1 [PASS]"));
    let mut opts: VerifyCliOptions = VerifyCliOptions::default();
    opts.set_suite(VerifySuiteFilter::Ui)
        .set_json_out(Some(out_path.clone()))
        .set_compare(Some(prev_path.clone()))
        .set_viewports(true);
    let summary: String = execute_verify_command(&opts).unwrap();
    assert!(summary.contains("EuvVerifyProtocol v1 [PASS]"));
    assert!(summary.contains("ui_consistency"));
    assert!(summary.contains("observable_diff (prev -> curr):"));
    let written: String = fs::read_to_string(&out_path).unwrap();
    let parsed_json: Value = from_str(&written).unwrap();
    assert_eq!(parsed_json["schema_version"], "euv-verify-protocol/v1");
    assert_eq!(parsed_json["verdict"], "pass");
    assert_eq!(
        parsed_json["suites"]["ui_consistency"]["anomaly_warning_count"]["value"],
        0
    );
    let _: io::Result<()> = fs::remove_file(&prev_path);
    let _: io::Result<()> = fs::remove_file(&out_path);
}
