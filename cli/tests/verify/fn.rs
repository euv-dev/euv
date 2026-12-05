use super::*;

#[test]
fn cli_parses_verify_subcommand_flags_and_executes_ui_suite() {
    let parsed: Cli =
        Cli::try_parse_from(["euv", "verify", "--suite", "3d", "--fail-fast", "--json"]).unwrap();
    match parsed.get_command() {
        Commands::Verify {
            suite,
            fail_fast,
            json,
            ..
        } => {
            assert_eq!(*suite, VerifySuiteArg::ThreeD);
            assert!(*fail_fast);
            assert!(*json);
        }
        other => panic!("expected Commands::Verify, got {other:?}"),
    }
    let out_path: PathBuf = env::temp_dir().join("euv-cli-verify-unit-test.json");
    let opts: VerifyCliOptions = VerifyCliOptions::new(
        VerifySuiteFilter::Ui,
        None,
        None,
        Some(out_path.clone()),
        false,
        false,
    );
    let summary: String = execute_verify_command(&opts).unwrap();
    assert!(summary.contains("EuvVerifyProtocol v1 [PASS]"));
    assert!(summary.contains("ui_consistency"));
    let written: String = fs::read_to_string(&out_path).unwrap();
    let parsed_json: Value = from_str(&written).unwrap();
    assert_eq!(parsed_json["schema_version"], "euv-verify-protocol/v1");
    assert_eq!(parsed_json["verdict"], "pass");
    let _: io::Result<()> = fs::remove_file(&out_path);
}
