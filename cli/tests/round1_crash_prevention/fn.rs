use super::*;

#[cfg(feature = "update-server")]
#[test]
fn current_thread_runtime_mutates_blender_live_sync_state() {
    let runtime: Runtime = Builder::new_current_thread().build().unwrap();
    runtime.block_on(async {
        let state: BlenderLiveSyncState =
            BlenderLiveSyncState::new(SseConfig::default(), None, 1024, 8);
        let payload: BlenderLiveDeltaPayload = BlenderLiveDeltaPayload::default();
        let recorded: BlenderLiveEventRecord = state.record_delta(payload).unwrap();
        assert_eq!(recorded.get_seq(), 1);
        assert_eq!(state.delta_count(), 1);
        assert_eq!(state.events_after(0).len(), 1);
        assert!(state.latest_delta().is_some());
    });
}

#[cfg(feature = "update-server")]
#[test]
fn current_thread_runtime_mutates_update_server_state() {
    let runtime: Runtime = Builder::new_current_thread().build().unwrap();
    runtime.block_on(async {
        let store: UpdateStore = UpdateStore::new(PathBuf::from("current-thread-update-server"));
        let state: UpdateServerState = UpdateServerState::new(store, SseConfig::default());
        let dispatched: Arc<RwLock<HashMap<(String, String), u64>>> =
            Arc::clone(&state.dispatched_seqs);
        SafeSync::rwlock_write(&dispatched)
            .unwrap()
            .insert((String::from("app"), String::from("stable")), 7);
        assert_eq!(
            SafeSync::rwlock_read(&dispatched)
                .unwrap()
                .get(&(String::from("app"), String::from("stable"))),
            Some(&7)
        );
    });
}

#[cfg(feature = "update-server")]
#[test]
fn current_thread_runtime_mutates_hmr_server_state() {
    let runtime: Runtime = Builder::new_current_thread().build().unwrap();
    runtime.block_on(async {
        let initial_ota: OtaBundleState = OtaBundleState {
            manifest: OtaManifest::new(
                1,
                String::from("slot"),
                String::from("module"),
                0,
                String::from("signature"),
                0,
                Vec::new(),
            ),
            wasm_bytes: Vec::new(),
        };
        let hub: HmrHub = HmrHub::new(initial_ota);
        let revision: u64 = hub.publish(HmrEventKind::Reload, String::from("ready"), Vec::new());
        assert_eq!(revision, 2);
        assert_eq!(
            hub.current_event()
                .map(|event: HmrEvent| event.get_revision()),
            Some(2)
        );
        assert!(hub.ota_snapshot().is_some());
        hub.set_ota_state(OtaBundleState {
            manifest: OtaManifest::new(
                2,
                String::from("slot"),
                String::from("module"),
                0,
                String::from("signature"),
                0,
                Vec::new(),
            ),
            wasm_bytes: vec![0],
        });
        assert_eq!(
            hub.ota_snapshot()
                .map(|state: OtaBundleState| state.get_manifest().get_version()),
            Some(2)
        );
        hub.stop();
        assert!(!hub.is_running());
    });
}

#[test]
fn inspect_help_and_summary_report_all_anomaly_rules() {
    let help: String = Cli::command().render_help().to_string();
    assert!(help.contains("layout anomalies"));
    let mut report: LiveInspectReport = LiveInspectReport::default();
    let _: &mut LiveInspectReport = report
        .set_url(String::from("http://localhost:4174"))
        .set_reachable(true)
        .set_health_status(String::from("ok"))
        .set_protocol_version(String::from("euv.ai.schema.v2"))
        .set_active_route(String::from("/charts"))
        .set_node_count(3)
        .set_anomaly_count(2)
        .set_anomalies(vec![
            String::from("[overflow] card clipped"),
            String::from("[contrast] low contrast"),
        ]);
    let summary: String = format_live_inspect_report(&report, false);
    assert!(summary.contains(&format!(
        "anomaly rules: {}",
        euv_automation::UI_ANOMALY_RULE_COUNT
    )));
    assert!(summary.contains("anomalies: 2"));
    assert!(summary.contains("[overflow] card clipped"));
    assert!(summary.contains("[contrast] low contrast"));
}

#[test]
fn verify_summary_reports_diagnostic_counts_and_json_schema_stays_stable() {
    let mut config: VerifyRunConfig = VerifyRunConfig::default();
    let _: &mut VerifyRunConfig = config.set_suite_filter(VerifySuiteFilter::Ui);
    let report: VerifyProtocolReportV1 = VerifyProtocolReportV1::run_headless(&config);
    let summary: String = format_verify_report_table(&report);
    assert!(summary.contains("anomalies="));
    assert!(summary.contains("warnings="));
    assert!(summary.contains("diagnostics:"));
    assert!(summary.contains("failures="));
    let json: Value = from_str(&to_string(&report).unwrap()).unwrap();
    assert_eq!(json["schema_version"], "euv-verify-protocol/v1");
    assert!(
        !json["verifier_version"]
            .as_str()
            .unwrap_or("")
            .trim()
            .is_empty()
    );
    assert_eq!(json.as_object().unwrap().len(), 11);
    let expected_keys: [&str; 11] = [
        "schema_version",
        "verifier_version",
        "commit_sha",
        "platform",
        "execution_mode",
        "suite_filter",
        "timestamp_utc",
        "elapsed_ms",
        "verdict",
        "suites",
        "failures",
    ];
    let mut actual_keys: Vec<&String> = json.as_object().unwrap().keys().collect();
    actual_keys.sort();
    let mut sorted_expected: Vec<&str> = expected_keys.to_vec();
    sorted_expected.sort();
    assert_eq!(actual_keys, sorted_expected);
    let cli_invoc: Cli = Cli::try_parse_from(["euv", "verify", "--suite", "ui", "--json"]).unwrap();
    let cli_out: String = Cli::execute(&cli_invoc).unwrap();
    assert!(cli_out.contains("euv-verify-protocol/v1"));
}
