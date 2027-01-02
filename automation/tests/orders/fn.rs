use super::*;

#[test]
fn orders_closed_loop_happy_path_updates_ui_and_authoritative_store() {
    let (mut app, store): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_save_delay_frames(2);
        item_val
    })
    .unwrap();
    assert_eq!(store.quantity_of("demo-001"), Some(2));
    assert_eq!(store.save_count(), 0);
    let flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow();
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-orders-1");
    let result: UiE2eResultV1 = replayer.replay_once(&mut app, &flow, "run-orders-happy");
    assert_eq!(result.get_verdict(), UiE2eVerdict::Passed);
    assert_eq!(result.get_steps().len(), 12);
    for step in result.get_steps().iter() {
        assert_eq!(step.get_status(), UiE2eStepStatus::Passed);
        assert!(step.evidence_value().is_some());
        assert!(step.evidence_value().unwrap().get_synced());
    }
    assert_eq!(store.quantity_of("demo-001"), Some(7));
    assert_eq!(store.save_count(), 1);
    assert_eq!(store.active_route().as_str(), ORDER_ROUTE_LIST);
    assert!(!result.get_event_log().is_empty());
    let yaml_text: String = flow.to_yaml().unwrap();
    assert!(yaml_text.contains("euv.ui-e2e.v1"));
    assert!(yaml_text.contains("fake-account-and-orders"));
    let flow_from_yaml: UiE2eFlowV1 = UiE2eFlowV1::from_yaml(&yaml_text).unwrap();
    assert_eq!(flow_from_yaml, flow);
    let res_json: String = result.to_json_pretty().unwrap();
    let res_parsed: UiE2eResultV1 = from_str(&res_json).unwrap();
    assert_eq!(res_parsed, result);
    let snap: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(&app, true);
    let html: String = UiE2eHtmlReport::render(&result, Some(&snap));
    assert!(html.contains("<!DOCTYPE html>"));
    assert!(html.contains("orders-edit-quantity-closed-loop"));
    assert!(html.contains("Headless"));
    assert!(html.contains("artifacts/frame-"));
}

#[test]
fn orders_negative_occluded_save_button_fails_safely_with_occluded() {
    let (mut app, store): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_occlude_save_button(true);
        item_val
    })
    .unwrap();
    let flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow();
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-occluded");
    let result: UiE2eResultV1 = replayer.replay_once(&mut app, &flow, "run-occluded");
    assert_eq!(result.get_verdict(), UiE2eVerdict::Failed);
    let first_fail: &UiE2eStepResultV1 = result.first_failure_record().unwrap();
    assert_eq!(first_fail.get_id().as_str(), "save_order");
    assert_eq!(first_fail.code_value(), Some(E2E_ERR_OCCLUDED));
    assert_eq!(
        first_fail.failure_category_value(),
        Some(UiE2eFailureCategory::Occluded)
    );
    assert_eq!(store.save_count(), 0);
    assert_eq!(store.quantity_of("demo-001"), Some(2));
    assert_eq!(result.get_steps()[7].get_status(), UiE2eStepStatus::NotRun);
}

#[test]
fn orders_negative_renamed_locator_migration_preserves_assertions_and_yaml_json_html() {
    let (mut app, _store): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig =
            item_val.set_save_button_test_id(("orders.editor.save_v2").to_string());
        item_val
    })
    .unwrap();
    let flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow();
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-v2");
    let mut failed: UiE2eResultV1 = replayer.replay_once(&mut app, &flow, "run-renamed");
    assert_eq!(failed.get_verdict(), UiE2eVerdict::Failed);
    let fail_step: &UiE2eStepResultV1 = failed.first_failure_record().unwrap();
    assert_eq!(fail_step.get_id().as_str(), "save_order");
    assert_eq!(fail_step.code_value(), Some(E2E_ERR_LOCATOR_NOT_FOUND));
    assert_eq!(
        fail_step.failure_category_value(),
        Some(UiE2eFailureCategory::LocatorNotFound)
    );
    let (mut candidate_app, candidate_store): (App, OrderStoreHandle) =
        OrderWorkspaceFixture::mount({
            let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
            let _: &mut OrderFixtureConfig =
                item_val.set_save_button_test_id(("orders.editor.save_v2").to_string());
            item_val
        })
        .unwrap();
    let (proposal, migrated_flow): (UiE2eMigrationProposal, UiE2eFlowV1) =
        UiE2eMigrationProposal::propose_and_verify(
            &flow,
            "build-v1",
            "build-v2",
            vec![UiE2eLocatorChange::new(
                "save_order".to_string(),
                UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_SAVE.to_string()),
                UiE2eLocator::TestId("orders.editor.save_v2".to_string()),
                "Save button test_id renamed to orders.editor.save_v2".to_string(),
            )],
            &mut candidate_app,
            "run-renamed-cand",
        )
        .unwrap();
    assert!(!proposal.get_assertions_changed());
    assert_eq!(
        proposal.candidate_rerun_verdict_value(),
        Some(UiE2eVerdict::Passed)
    );
    assert_eq!(candidate_store.quantity_of("demo-001"), Some(7));
    assert!(UiE2eMigrationProposal::validate_preserves_assertions(&flow, &migrated_flow).is_ok());
    let mig_json: String = proposal.to_json_pretty().unwrap();
    let mig_roundtrip: UiE2eMigrationProposal =
        UiE2eMigrationProposal::from_json(&mig_json).unwrap();
    assert_eq!(mig_roundtrip, proposal);
    failed.attach_migration(proposal).unwrap();
    assert_eq!(failed.get_verdict(), UiE2eVerdict::Failed);
    let html: String = UiE2eHtmlReport::render(&failed, None);
    assert!(html.contains("orders.editor.save_v2"));
    let (mut bad_app, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig =
            item_val.set_save_button_test_id(("orders.editor.save_v2").to_string());
        item_val
    })
    .unwrap();
    let mut_err: String = UiE2eMigrationProposal::propose_and_verify(
        &flow,
        "build-v1",
        "build-v2",
        vec![UiE2eLocatorChange::new(
            "assert_demo_001_qty_7".to_string(),
            UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001_QTY.to_string()),
            UiE2eLocator::TestId("orders.row.demo-002.qty".to_string()),
            "Forbidden assertion rewrite".to_string(),
        )],
        &mut bad_app,
        "run-bad-mig",
    )
    .unwrap_err();
    assert!(mut_err.contains(E2E_ERR_ASSERTION_MUTATION_FORBIDDEN));
}

#[test]
fn orders_negative_broken_save_fails_assertion_and_preserves_store() {
    let (mut app, store): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_break_save(true);
        item_val
    })
    .unwrap();
    let flow: UiE2eFlowV1 = UiE2eFlowV1::new(
        "orders-broken-save",
        1,
        OrderWorkspaceFixture::default_target(),
        vec![
            UiE2eStepV1::do_click(
                "open_row",
                UiE2eLocator::TestId(ORDER_TEST_ID_ROW_DEMO_001_OPEN.to_string()),
            ),
            UiE2eStepV1::do_clear_input(
                "clear_qty",
                UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_QTY_INPUT.to_string()),
            ),
            UiE2eStepV1::do_type_text(
                "type_qty",
                UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_QTY_INPUT.to_string()),
                "7",
            ),
            UiE2eStepV1::do_click(
                "save_order",
                UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_SAVE.to_string()),
            ),
            UiE2eStepV1::assert_text_equals(
                "assert_saved",
                UiE2eLocator::TestId(ORDER_TEST_ID_EDITOR_STATUS.to_string()),
                ORDER_STATUS_SAVED,
            ),
        ],
    );
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-broken-save");
    let result: UiE2eResultV1 = replayer.replay_once(&mut app, &flow, "run-broken-save");
    assert_eq!(result.get_verdict(), UiE2eVerdict::Failed);
    let fail: &UiE2eStepResultV1 = result.first_failure_record().unwrap();
    assert_eq!(fail.get_id().as_str(), "assert_saved");
    assert_eq!(fail.code_value(), Some(E2E_ERR_ASSERTION_FAILED));
    assert_eq!(
        fail.failure_category_value(),
        Some(UiE2eFailureCategory::AssertionFailed)
    );
    assert_eq!(store.quantity_of("demo-001"), Some(2));
    assert_eq!(store.save_count(), 0);
}

#[test]
fn orders_negative_delayed_load_consumes_step_timeout_with_virtual_and_monotonic_clock() {
    let clock_short: UiE2eVirtualClock = UiE2eVirtualClock::start_at(0);
    let (mut app_short, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_load_delay_frames(5);
        item_val
    })
    .unwrap();
    let short_flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow_with_load_timeout(120);
    let mut replayer_short: UiE2eReplayer = UiE2eReplayer::for_build("build-delay");
    let _: &mut UiE2eReplayer = replayer_short
        .set_virtual_clock_step(clock_short, 50)
        .set_max_wait_frames(40);
    let short_res: UiE2eResultV1 =
        replayer_short.replay_once(&mut app_short, &short_flow, "run-short-timeout");
    assert_eq!(short_res.get_verdict(), UiE2eVerdict::Failed);
    let fail: &UiE2eStepResultV1 = short_res.first_failure_record().unwrap();
    assert_eq!(fail.get_id().as_str(), "wait_orders_loaded");
    assert_eq!(fail.code_value(), Some(E2E_ERR_WAIT_TIMEOUT));
    assert_eq!(
        fail.failure_category_value(),
        Some(UiE2eFailureCategory::Timeout)
    );
    assert!(fail.get_duration_ms() >= 120);
    let clock_long: UiE2eVirtualClock = UiE2eVirtualClock::start_at(0);
    let (mut app_long, store_long): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_load_delay_frames(5);
        item_val
    })
    .unwrap();
    let long_flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow_with_load_timeout(500);
    let mut replayer_long: UiE2eReplayer = UiE2eReplayer::for_build("build-delay");
    let _: &mut UiE2eReplayer = replayer_long
        .set_virtual_clock_step(clock_long, 50)
        .set_max_wait_frames(40);
    let long_res: UiE2eResultV1 =
        replayer_long.replay_once(&mut app_long, &long_flow, "run-long-timeout");
    assert_eq!(long_res.get_verdict(), UiE2eVerdict::Passed);
    assert_eq!(store_long.quantity_of("demo-001"), Some(7));
    let (mut app_real, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_load_delay_frames(50_000);
        item_val
    })
    .unwrap();
    let real_clock_flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow_with_load_timeout(2);
    let mut real_replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-real-clock");
    let _: &mut UiE2eReplayer = real_replayer.set_max_wait_frames(100_000);
    let real_res: UiE2eResultV1 =
        real_replayer.replay_once(&mut app_real, &real_clock_flow, "run-real-clock");
    assert_eq!(real_res.get_verdict(), UiE2eVerdict::Failed);
    assert_eq!(
        real_res
            .first_failure_record()
            .unwrap()
            .failure_category_value(),
        Some(UiE2eFailureCategory::Timeout)
    );
}

#[test]
fn orders_negative_ambiguous_retired_and_flaky_classifications_work() {
    let (mut dup_app, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
        let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
        let _: &mut OrderFixtureConfig = item_val.set_duplicate_row_button(true);
        item_val
    })
    .unwrap();
    let flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow();
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-dup-row");
    let dup_res: UiE2eResultV1 = replayer.replay_once(&mut dup_app, &flow, "run-dup-row");
    assert_eq!(dup_res.get_verdict(), UiE2eVerdict::Failed);
    let dup_fail: &UiE2eStepResultV1 = dup_res.first_failure_record().unwrap();
    assert_eq!(dup_fail.code_value(), Some(E2E_ERR_AMBIGUOUS_LOCATOR));
    assert_eq!(
        dup_fail.failure_category_value(),
        Some(UiE2eFailureCategory::AmbiguousLocator)
    );
    let mut retired_flow: UiE2eFlowV1 = flow.clone();
    let _: &mut UiE2eFlowV1 = retired_flow.set_retirement(Some(UiE2eRetirementRecord::new(
        "release-manager".to_string(),
        "v0.46.0".to_string(),
        "Legacy order editor replaced by inline grid".to_string(),
        Some("orders-inline-grid-v2".to_string()),
    )));
    let retired_res: UiE2eResultV1 =
        replayer.replay_once(&mut dup_app, &retired_flow, "run-orders-retired");
    assert_eq!(retired_res.get_verdict(), UiE2eVerdict::Retired);
    assert_eq!(
        retired_res.get_steps()[0].get_status(),
        UiE2eStepStatus::NotRun
    );
    let flaky_flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow_with_load_timeout(120);
    let flaky_clock: UiE2eVirtualClock = UiE2eVirtualClock::start_at(0);
    let mut flaky_replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-flaky");
    let _: &mut UiE2eReplayer = flaky_replayer
        .set_max_retries(2)
        .set_virtual_clock_step(flaky_clock, 50)
        .set_max_wait_frames(30);
    let flaky_res: UiE2eResultV1 = flaky_replayer.replay_with_clean_retries(
        &flaky_flow,
        "run-orders-flaky",
        |attempt: u32| {
            let delay: u32 = if attempt == 1 { 6 } else { 1 };
            let (app, _): (App, OrderStoreHandle) = OrderWorkspaceFixture::mount({
                let mut item_val: OrderFixtureConfig = OrderFixtureConfig::default();
                let _: &mut OrderFixtureConfig = item_val.set_load_delay_frames(delay);
                item_val
            })
            .unwrap();
            app
        },
    );
    assert_eq!(flaky_res.get_verdict(), UiE2eVerdict::Flaky);
    assert_eq!(flaky_res.get_attempts().len(), 2);
    assert_eq!(
        flaky_res.first_failure_record().unwrap().get_id().as_str(),
        "wait_orders_loaded"
    );
    assert_eq!(
        flaky_res.first_failure_record().unwrap().code_value(),
        Some(E2E_ERR_WAIT_TIMEOUT)
    );
}

#[test]
fn multi_platform_e2e_adapters_report_honest_verdicts_and_never_fake_real_devices() {
    let (app, _): (App, OrderStoreHandle) =
        OrderWorkspaceFixture::mount(OrderFixtureConfig::default()).unwrap();
    let mut headless: HeadlessE2eAdapter = HeadlessE2eAdapter::from_app(app);
    assert!(!headless.capabilities().get_is_real_device());
    assert_eq!(
        headless.capabilities().get_execution_mode(),
        UiE2eExecutionMode::HeadlessSimulated
    );
    let flow: UiE2eFlowV1 = OrderWorkspaceFixture::happy_path_flow();
    let replayer: UiE2eReplayer = UiE2eReplayer::for_build("build-matrix");
    let headless_run: UiE2ePlatformRunReport =
        headless.execute_flow(&flow, &replayer, "run-headless-matrix");
    assert_eq!(headless_run.get_status(), UiE2eAdapterStatus::Pass);
    assert!(!headless_run.get_is_real_device());
    let declared_platforms: Vec<UiE2ePlatform> = vec![
        UiE2ePlatform::Web,
        UiE2ePlatform::Android,
        UiE2ePlatform::Ios,
        UiE2ePlatform::IpadOs,
        UiE2ePlatform::Windows,
        UiE2ePlatform::MacOs,
        UiE2ePlatform::Linux,
        UiE2ePlatform::HarmonyOs,
        UiE2ePlatform::Wearable,
        UiE2ePlatform::MiniApp,
        UiE2ePlatform::QuickApp,
    ];
    let mut runs: Vec<UiE2ePlatformRunReport> = vec![headless_run];
    for plat in declared_platforms.iter() {
        let mut adapter: DeclaredPlatformAdapter = DeclaredPlatformAdapter::for_platform(
            *plat,
            "declared-host",
            UiE2eExecutionMode::RealWindowInput,
            false,
            Some("device host not connected in unit test"),
        );
        let run: UiE2ePlatformRunReport = adapter.execute_flow(&flow, &replayer, "run-decl");
        assert_eq!(run.get_status(), UiE2eAdapterStatus::Inconclusive);
        runs.push(run);
    }
    let mut cli_unsupported: DeclaredPlatformAdapter = DeclaredPlatformAdapter::for_platform(
        UiE2ePlatform::TerminalCli,
        "terminal-cli",
        UiE2eExecutionMode::CliPipe,
        true,
        None,
    );
    let unsup_run: UiE2ePlatformRunReport =
        cli_unsupported.execute_flow(&flow, &replayer, "run-unsup");
    assert_eq!(unsup_run.get_status(), UiE2eAdapterStatus::Unsupported);
    let mut cli_adapter: TerminalCliPipeAdapter =
        TerminalCliPipeAdapter::new("Orders ready: Qty: 7\n".to_string(), String::new(), 0);
    let cli_flow: UiE2eFlowV1 = UiE2eFlowV1::new(
        "cli-orders-check",
        1,
        UiE2eTargetV1::new(
            "orders-cli".to_string(),
            "terminal-cli".to_string(),
            80,
            24,
            1.0,
        ),
        vec![UiE2eStepV1::assert_text_equals(
            "cli_out",
            UiE2eLocator::TestId("stdout".to_string()),
            "Qty: 7",
        )],
    );
    let cli_run: UiE2ePlatformRunReport = cli_adapter.execute_flow(&cli_flow, &replayer, "run-cli");
    assert_eq!(cli_run.get_status(), UiE2eAdapterStatus::Pass);
    assert_eq!(cli_run.get_execution_mode(), UiE2eExecutionMode::CliPipe);
    assert!(cli_run.get_is_real_device());
    let mut tui_adapter: TerminalTuiGridAdapter = TerminalTuiGridAdapter::new(
        120,
        40,
        4,
        2,
        vec![
            "Orders Workspace".to_string(),
            "demo-001 Qty: 7".to_string(),
        ],
        Some("orders.row.demo-001".to_string()),
    );
    let tui_run: UiE2ePlatformRunReport = tui_adapter.execute_flow(&cli_flow, &replayer, "run-tui");
    assert_eq!(tui_run.get_status(), UiE2eAdapterStatus::Pass);
    assert_eq!(
        tui_run.get_execution_mode(),
        UiE2eExecutionMode::TerminalPty
    );
    let matrix: UiE2ePlatformMatrixReport = UiE2ePlatformMatrixReport::evaluate(
        flow.get_id(),
        "build-matrix",
        vec![
            UiE2ePlatform::MacOs,
            UiE2ePlatform::Android,
            UiE2ePlatform::HarmonyOs,
            UiE2ePlatform::TerminalCli,
        ],
        vec![runs[0].clone(), runs[2].clone(), cli_run],
    );
    assert_eq!(
        matrix.get_overall_status(),
        UiE2eAdapterStatus::Inconclusive
    );
    assert!(
        matrix
            .get_unverified_required_platforms()
            .contains(&UiE2ePlatform::MacOs)
    );
    assert!(
        matrix
            .get_unverified_required_platforms()
            .contains(&UiE2ePlatform::Android)
    );
    assert!(
        matrix
            .get_unverified_required_platforms()
            .contains(&UiE2ePlatform::HarmonyOs)
    );
    assert!(
        !matrix
            .get_unverified_required_platforms()
            .contains(&UiE2ePlatform::TerminalCli)
    );
}
