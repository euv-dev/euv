use super::*;

fn showcase_with_surface_faults(
    failures: Vec<u32>,
    close_after: u32,
    fault: PlatformError,
    command_fault: Option<PlatformError>,
) -> (App, ShowcaseState, Rc<Cell<u32>>) {
    ReactiveRuntime::reset();
    let attempts: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let backend: ShowcaseSurface = ShowcaseSurface {
        inner: HeadlessPlatform::default(),
        attempts: Rc::clone(&attempts),
        failures,
        close_after,
        fault,
        bridge_probe: None,
        freeze_after_first_loss: None,
        foreground_on_wait: false,
        command_fault,
    };
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(320, 240)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(window);
    let mut app: App = App::with_platform(config, Box::new(backend)).unwrap();
    let state: ShowcaseState = ShowcaseState::new_with_hub(app.get_dynamic_hub().clone(), false);
    let _: NodeId = app.mount(|| ShowcaseState::mount_root(&state));
    (app, state, attempts)
}

fn mount_showcase_launch_backend(
    backend: ShowcaseSurface,
) -> Result<(App, ShowcaseState), PlatformError> {
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(320, 240)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(window);
    let mut app: App = App::with_platform(config, Box::new(backend))?;
    let state: ShowcaseState = ShowcaseState::new_with_hub(app.get_dynamic_hub().clone(), false);
    let _: NodeId = app.mount(|| ShowcaseState::mount_root(&state));
    Ok((app, state))
}

fn showcase_launch_app(
    _mode: RenderMode,
    close_after: u32,
    fault: Option<PlatformError>,
    bridge_probe: Option<String>,
) -> Result<(App, ShowcaseState), PlatformError> {
    ReactiveRuntime::reset();
    let attempts: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let failures: Vec<u32> = if fault.is_some() {
        (1..=32).collect()
    } else {
        Vec::new()
    };
    let backend: ShowcaseSurface = ShowcaseSurface {
        inner: HeadlessPlatform::default(),
        attempts,
        failures,
        close_after,
        fault: fault.unwrap_or_else(|| PlatformError::SurfaceError(String::new())),
        bridge_probe,
        freeze_after_first_loss: None,
        foreground_on_wait: false,
        command_fault: None,
    };
    mount_showcase_launch_backend(backend)
}

fn showcase_background_app(
    command_fault: Option<PlatformError>,
) -> Result<(App, ShowcaseState), PlatformError> {
    ReactiveRuntime::reset();
    let backend: ShowcaseSurface = ShowcaseSurface {
        inner: HeadlessPlatform::default(),
        attempts: Rc::new(Cell::new(0)),
        failures: Vec::new(),
        close_after: 1,
        fault: PlatformError::SurfaceError(String::new()),
        bridge_probe: None,
        freeze_after_first_loss: None,
        foreground_on_wait: true,
        command_fault,
    };
    mount_showcase_launch_backend(backend)
}

fn launch_args(values: &[&str]) -> Vec<String> {
    values.iter().copied().map(String::from).collect()
}

fn install_launch_factory(factory: LaunchAppFactory) {
    LAUNCH_APP_FACTORY.with(|slot: &RefCell<Option<LaunchAppFactory>>| {
        *slot.borrow_mut() = Some(factory);
    });
}

fn launcher_command(args: Option<&[&str]>, close_after: u32) -> Command {
    let mut command: Command = Command::new(env::current_exe().unwrap());
    command
        .args([
            "--exact",
            "tests::r#fn::launcher_subprocess_entry",
            "--nocapture",
        ])
        .env("EUV_SHOWCASE_TEST_CHILD", "1")
        .env("EUV_SHOWCASE_TEST_CLOSE_AFTER", close_after.to_string())
        .env_remove("EUV_SHOWCASE_TEST_ARGS")
        .env_remove("EUV_SHOWCASE_TEST_FAULT")
        .env_remove("EUV_SHOWCASE_TEST_BRIDGE_PROBE")
        .env_remove("EUV_SHOWCASE_TEST_FAIL_OUTPUT")
        .env_remove(ENV_AI_INSPECTOR_ADDR);
    if let Some(args) = args {
        command.env("EUV_SHOWCASE_TEST_ARGS", args.join("\n"));
    }
    command
}

fn launcher_success(output: Output) -> String {
    assert!(
        output.status.success(),
        "launcher failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn scratch_capture_dir() -> ScratchCaptureDir {
    let stamp: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path: PathBuf =
        env::temp_dir().join(format!("euv-showcase-capture-{}-{stamp}", process::id()));
    ScratchCaptureDir { path }
}

#[test]
fn transient_present_loss_keeps_showcase_alive_until_a_real_close() {
    let (mut app, state, attempts): (App, ShowcaseState, Rc<Cell<u32>>) =
        showcase_with_surface_faults(
            vec![1, 3],
            5,
            PlatformError::SurfaceError("surface changed during resize".to_string()),
            None,
        );
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert!(
        attempts.get() >= 5,
        "window closed after {} present calls",
        attempts.get()
    );
    assert!(!app.get_running());
}

#[test]
fn freeze_between_surface_losses_only_resets_the_budget_on_a_restored_frame() {
    for restored in [false, true] {
        ReactiveRuntime::reset();
        let attempts: Rc<Cell<u32>> = Rc::new(Cell::new(0));
        let frozen: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fault: PlatformError = PlatformError::SurfaceError("restore failure".to_string());
        let backend: ShowcaseSurface = ShowcaseSurface {
            inner: HeadlessPlatform::default(),
            attempts: Rc::clone(&attempts),
            failures: (1..=17)
                .filter(|attempt: &u32| !restored || *attempt != 2)
                .collect(),
            close_after: 18,
            fault: fault.clone(),
            bridge_probe: None,
            foreground_on_wait: false,
            freeze_after_first_loss: Some(Rc::clone(&frozen)),
            command_fault: None,
        };
        let (mut app, state): (App, ShowcaseState) =
            mount_showcase_launch_backend(backend).unwrap();
        let result: Result<FrameStats, PlatformError> =
            run_interactive_showcase(&mut app, &state, None, false);
        assert!(frozen.get());
        if restored {
            let _: FrameStats = result.unwrap();
            assert!(attempts.get() >= 18);
            assert!(!app.get_running());
        } else {
            assert_eq!(result.unwrap_err(), fault);
            assert_eq!(attempts.get(), 16);
        }
    }
}

#[test]
fn loss_bursts_reset_the_budget_after_successful_presentation() {
    let failures: Vec<u32> = (1..16).chain(17..32).collect();
    let (mut app, state, attempts): (App, ShowcaseState, Rc<Cell<u32>>) =
        showcase_with_surface_faults(
            failures,
            32,
            PlatformError::SurfaceError("temporary unavailability".to_string()),
            None,
        );
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert!(attempts.get() >= 32);
    assert!(!app.get_running());
}

#[test]
fn persistent_surface_loss_and_non_surface_errors_are_not_masked() {
    for (error, expected) in [
        (
            PlatformError::SurfaceError("persistent unavailability".to_string()),
            16,
        ),
        (
            PlatformError::Unsupported("unsupported renderer".to_string()),
            1,
        ),
        (PlatformError::WindowNotFound(42), 1),
    ] {
        let (mut app, state, attempts): (App, ShowcaseState, Rc<Cell<u32>>) =
            showcase_with_surface_faults((1..=32).collect(), 32, error.clone(), None);
        let actual: PlatformError =
            run_interactive_showcase(&mut app, &state, None, false).unwrap_err();
        assert_eq!(actual, error);
        assert_eq!(attempts.get(), expected);
    }
}

#[test]
fn close_while_the_surface_is_lost_is_not_retried() {
    let (mut app, state, attempts): (App, ShowcaseState, Rc<Cell<u32>>) =
        showcase_with_surface_faults(
            vec![1],
            1,
            PlatformError::SurfaceError("closing".to_string()),
            None,
        );
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert_eq!(attempts.get(), 1);
    assert!(!app.get_running());
}

#[test]
fn foreground_surface_wait_failure_recovers_until_close() {
    let wait_error: PlatformError =
        PlatformError::SurfaceError("surface command failure".to_string());
    let (mut app, state, attempts): (App, ShowcaseState, Rc<Cell<u32>>) =
        showcase_with_surface_faults(
            vec![1],
            2,
            PlatformError::SurfaceError("present failure".to_string()),
            Some(wait_error),
        );
    let present_error: PlatformError = app.step_frame().unwrap_err();
    assert_eq!(attempts.get(), 1);
    let id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetTitle(id, "recovering".to_string()));
    let mut failures: u32 = 0;
    recover_showcase_surface(&mut app, &mut failures, present_error).unwrap();
    assert_eq!(failures, 2);
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert!(attempts.get() >= 2);
    assert!(!app.get_running());
}

#[test]
fn surface_wait_failure_shares_the_presentation_failure_budget() {
    let wait_error: PlatformError =
        PlatformError::SurfaceError("surface command failure".to_string());
    let (mut app, _state): (App, ShowcaseState) =
        showcase_background_app(Some(wait_error.clone())).unwrap();
    let id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetTitle(id, "budget".to_string()));
    let mut failures: u32 = MAIN_SURFACE_FAILURE_LIMIT - 2;
    let actual: PlatformError = recover_showcase_surface(
        &mut app,
        &mut failures,
        PlatformError::SurfaceError("present failure".to_string()),
    )
    .unwrap_err();
    assert_eq!(actual, wait_error);
    assert_eq!(failures, MAIN_SURFACE_FAILURE_LIMIT);
}

#[test]
fn foreground_non_surface_wait_failure_propagates_unchanged() {
    let expected: PlatformError =
        PlatformError::Unsupported("foreground command failure".to_string());
    let (mut app, _state): (App, ShowcaseState) =
        showcase_background_app(Some(expected.clone())).unwrap();
    let id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetTitle(id, "blocked".to_string()));
    let mut failures: u32 = 0;
    let actual: PlatformError = recover_showcase_surface(
        &mut app,
        &mut failures,
        PlatformError::SurfaceError("present failure".to_string()),
    )
    .unwrap_err();
    assert_eq!(actual, expected);
    assert_eq!(failures, 1);
}

#[test]
fn background_surface_command_failure_resumes_until_close() {
    let (mut app, state): (App, ShowcaseState) = showcase_background_app(Some(
        PlatformError::SurfaceError("background surface command failure".to_string()),
    ))
    .unwrap();
    app.dispatch_system_event(SystemEvent::Background);
    let id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetTitle(id, "recovering".to_string()));
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert!(!app.get_running());
}

#[test]
fn background_launcher_resumes_and_propagates_command_errors() {
    let (mut app, state): (App, ShowcaseState) = showcase_background_app(None).unwrap();
    app.dispatch_system_event(SystemEvent::Background);
    let _: FrameStats = run_interactive_showcase(&mut app, &state, None, false).unwrap();
    assert!(!app.get_running());
    let expected: PlatformError =
        PlatformError::Unsupported("background command failure".to_string());
    let (mut app, state): (App, ShowcaseState) =
        showcase_background_app(Some(expected.clone())).unwrap();
    app.dispatch_system_event(SystemEvent::Background);
    let id: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetTitle(id, "blocked".to_string()));
    let actual: PlatformError =
        run_interactive_showcase(&mut app, &state, None, false).unwrap_err();
    assert_eq!(actual, expected);
}

#[test]
fn desktop_launch_stays_open_unless_a_single_frame_is_requested() {
    for flags in ["", "--software", "--hardware", "--hybrid", "--interactive"] {
        let mut args: Vec<String> = vec!["euv-showcase".to_string()];
        if !flags.is_empty() {
            args.push(flags.to_string());
        }
        assert!(
            interactive_launch(&args),
            "closed after a single frame: {args:?}"
        );
        args.push("--single-frame".to_string());
        assert!(!interactive_launch(&args));
    }
    assert!(!interactive_launch(&[
        "euv-showcase".to_string(),
        "--headless".to_string()
    ]));
}

#[test]
fn closed_or_full_output_returns_an_error_without_panicking() {
    let mut output: &mut [u8] = &mut [];
    let args: Vec<String> = vec!["euv-showcase".to_string(), "--version".to_string()];
    assert!(run_client(&args, &mut output).is_err());
    assert!(print_stats(&FrameStats::default(), &mut output).is_err());
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    assert_eq!(
        String::from_utf8(bytes).unwrap().trim(),
        binary_version(&args).unwrap()
    );
}

#[cfg(unix)]
#[test]
fn invalid_os_argument_is_rejected_without_lossy_path_conversion() {
    let malformed: OsString = OsString::from_vec(vec![0xff]);
    let error: io::Error = decode_launch_argument(malformed).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert_eq!(
        decode_launch_argument(OsString::from("中文🙂")).unwrap(),
        "中文🙂"
    );
}

#[test]
fn headless_launcher_remains_a_single_operation() {
    ReactiveRuntime::reset();
    let mut bytes: Vec<u8> = Vec::new();
    let args: Vec<String> = ["euv-showcase", "--headless", "--software", "--interactive"]
        .into_iter()
        .map(String::from)
        .collect();
    run_client(&args, &mut bytes).unwrap();
    let stats: String = String::from_utf8(bytes).unwrap();
    assert_eq!(stats.lines().count(), 1);
    assert!(stats.contains("backend=SoftwareCpu"));
    assert!(stats.contains("frame_hash=0x"));
}

#[test]
fn version_query_reports_the_packaged_binary_and_ignores_option_values() {
    let args: Vec<String> = vec!["renamed-client".to_string(), "--version".to_string()];
    let expected: String = format!("euv-showcase {}", env!("CARGO_PKG_VERSION"));
    assert_eq!(binary_version(&args), Some(expected.as_str()));
    assert_eq!(binary_version(&args[..1]), None);
    let value: Vec<String> = vec![
        "renamed-client".to_string(),
        "--capture-dir".to_string(),
        "--version".to_string(),
    ];
    assert_eq!(binary_version(&value), None);
}

#[test]
fn single_frame_launcher_reports_each_render_mode_and_output_errors() {
    for (flag, expected) in [
        (None, RenderMode::Auto),
        (Some(FLAG_SOFTWARE), RenderMode::Software),
        (Some(FLAG_HARDWARE), RenderMode::Hardware),
        (Some(FLAG_HYBRID), RenderMode::Hybrid),
    ] {
        let observed: Rc<Cell<Option<RenderMode>>> = Rc::new(Cell::new(None));
        let observed_factory: Rc<Cell<Option<RenderMode>>> = Rc::clone(&observed);
        let factory: LaunchAppFactory = Box::new(move |mode: RenderMode| {
            observed_factory.set(Some(mode));
            showcase_launch_app(mode, 1, None, None)
        });
        install_launch_factory(factory);
        let mut values: Vec<&str> = vec!["euv-showcase", "--single-frame"];
        if let Some(flag) = flag {
            values.push(flag);
        }
        let args: Vec<String> = launch_args(&values);
        let mut bytes: Vec<u8> = Vec::new();
        run_client(&args, &mut bytes).unwrap();
        assert_eq!(observed.get(), Some(expected));
        let text: String = String::from_utf8(bytes).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains("backend="));
        assert!(text.contains("adaptive_candidate="));
        assert!(text.contains("cpu_mirror="));
        assert!(text.contains("upload="));
        assert!(text.contains("frame_hash=0x"));
    }
    let factory: LaunchAppFactory =
        Box::new(|mode: RenderMode| showcase_launch_app(mode, 1, None, None));
    install_launch_factory(factory);
    let args: Vec<String> = launch_args(&["euv-showcase", "--single-frame", "--software"]);
    let mut output: &mut [u8] = &mut [];
    assert!(run_client(&args, &mut output).is_err());
}

#[test]
fn launch_app_factory_defaults_to_deterministic_headless() {
    LAUNCH_APP_FACTORY.with(|slot: &RefCell<Option<LaunchAppFactory>>| {
        *slot.borrow_mut() = None;
    });
    let (mut app, _state): (App, ShowcaseState) = create_launch_app(RenderMode::Software).unwrap();
    assert_eq!(app.platform_kind(), PlatformKind::Headless);
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
}

#[test]
fn native_launcher_propagates_initialization_and_frame_errors() {
    let expected: PlatformError =
        PlatformError::InitializationFailed("injected init failure".to_string());
    let factory_error: PlatformError = expected.clone();
    let factory: LaunchAppFactory = Box::new(move |_mode: RenderMode| Err(factory_error.clone()));
    install_launch_factory(factory);
    let args: Vec<String> = launch_args(&["euv-showcase", "--single-frame", "--software"]);
    let mut bytes: Vec<u8> = Vec::new();
    let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
    assert_eq!(error.downcast_ref::<PlatformError>(), Some(&expected));
    assert!(bytes.is_empty());
    let expected: PlatformError = PlatformError::SurfaceError("injected frame failure".to_string());
    let factory_error: PlatformError = expected.clone();
    let factory: LaunchAppFactory = Box::new(move |mode: RenderMode| {
        showcase_launch_app(mode, 1, Some(factory_error.clone()), None)
    });
    install_launch_factory(factory);
    let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
    assert_eq!(error.downcast_ref::<PlatformError>(), Some(&expected));
    assert!(bytes.is_empty());
}

#[test]
fn headless_launcher_covers_render_modes_and_output_errors() {
    for flags in [
        vec![],
        vec![FLAG_SOFTWARE],
        vec![FLAG_HARDWARE],
        vec![FLAG_HYBRID],
        vec![FLAG_HARDWARE, FLAG_HYBRID, FLAG_SOFTWARE],
    ] {
        ReactiveRuntime::reset();
        let mut values: Vec<&str> = vec!["euv-showcase", FLAG_HEADLESS];
        values.extend(flags);
        let args: Vec<String> = launch_args(&values);
        let mut bytes: Vec<u8> = Vec::new();
        run_client(&args, &mut bytes).unwrap();
        let text: String = String::from_utf8(bytes).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains("backend="));
        assert!(text.contains("frame_hash=0x"));
        assert!(!text.contains("adaptive_candidate="));
    }
    ReactiveRuntime::reset();
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_HEADLESS, FLAG_SOFTWARE]);
    let mut output: &mut [u8] = &mut [];
    assert!(run_client(&args, &mut output).is_err());
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_schema_launcher_emits_runtime_snapshot() {
    ReactiveRuntime::reset();
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_AI_SCHEMA]);
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    let text: String = String::from_utf8(bytes).unwrap();
    assert!(text.contains("\"protocol_version\": \"euv.ai.schema.v1\""));
    assert!(text.contains("\"schema_version\": \"euv.ai.schema.v1\""));
    assert!(text.contains("\"layout_tree\""));
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_query_launcher_emits_protocol_response() {
    ReactiveRuntime::reset();
    let args: Vec<String> = launch_args(&[
        "euv-showcase",
        FLAG_AI_QUERY,
        r#"{"op":"GetConfig","keys":["route"]}"#,
    ]);
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    let text: String = String::from_utf8(bytes).unwrap();
    assert!(text.contains("\"ok\":true"));
    assert!(text.contains("\"protocol_version\":\"euv.ai.schema.v2\""));
    assert!(text.contains("route"));
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_validation_precedes_capture_side_effects() {
    let capture: ScratchCaptureDir = scratch_capture_dir();
    fs::create_dir_all(&capture.path).unwrap();
    for flag in [FLAG_AI_QUERY, FLAG_AI_URI] {
        let values: [&str; 4] = ["euv-showcase", FLAG_CAPTURE_DIR, "captures", flag];
        let mut command: Command = launcher_command(Some(&values), 1);
        command.current_dir(&capture.path);
        let output: Output = command.output().unwrap();
        assert!(!output.status.success(), "invalid AI value was accepted");
        let stderr: String = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("InvalidInput"), "{stderr}");
        assert!(stderr.contains(flag), "{stderr}");
        assert_eq!(fs::read_dir(&capture.path).unwrap().count(), 0);
    }
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_query_launcher_rejects_invalid_values_before_dispatch() {
    let cases: [&[&str]; 6] = [
        &["euv-showcase", FLAG_AI_QUERY],
        &["euv-showcase", FLAG_AI_SCHEMA, FLAG_AI_QUERY],
        &["euv-showcase", FLAG_AI_QUERY, ""],
        &["euv-showcase", FLAG_AI_QUERY, "   "],
        &["euv-showcase", FLAG_AI_QUERY, FLAG_HEADLESS],
        &[
            "euv-showcase",
            FLAG_AI_QUERY,
            r#"{"op":"DescribeSchema"}"#,
            FLAG_AI_QUERY,
        ],
    ];
    for values in cases {
        let factory: LaunchAppFactory = Box::new(|_mode: RenderMode| {
            Err(PlatformError::Unsupported(
                "invalid input reached launch factory".to_string(),
            ))
        });
        install_launch_factory(factory);
        let args: Vec<String> = launch_args(values);
        let mut bytes: Vec<u8> = Vec::new();
        let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
        let input: &io::Error = error
            .downcast_ref::<io::Error>()
            .expect("invalid input must return io::Error");
        assert_eq!(input.kind(), io::ErrorKind::InvalidInput);
        assert!(input.to_string().contains(FLAG_AI_QUERY));
        assert!(bytes.is_empty());
    }
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_uri_launcher_rejects_invalid_values_before_dispatch() {
    let cases: [&[&str]; 6] = [
        &["euv-showcase", FLAG_AI_URI],
        &["euv-showcase", FLAG_AI_SCHEMA, FLAG_AI_URI],
        &["euv-showcase", FLAG_AI_URI, ""],
        &["euv-showcase", FLAG_AI_URI, "   "],
        &["euv-showcase", FLAG_AI_URI, FLAG_HEADLESS],
        &[
            "euv-showcase",
            FLAG_AI_URI,
            "euv://automation/get_config?keys=route",
            FLAG_AI_URI,
        ],
    ];
    for values in cases {
        let factory: LaunchAppFactory = Box::new(|_mode: RenderMode| {
            Err(PlatformError::Unsupported(
                "invalid input reached launch factory".to_string(),
            ))
        });
        install_launch_factory(factory);
        let args: Vec<String> = launch_args(values);
        let mut bytes: Vec<u8> = Vec::new();
        let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
        let input: &io::Error = error
            .downcast_ref::<io::Error>()
            .expect("invalid input must return io::Error");
        assert_eq!(input.kind(), io::ErrorKind::InvalidInput);
        assert!(input.to_string().contains(FLAG_AI_URI));
        assert!(bytes.is_empty());
    }
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_uri_launcher_emits_protocol_response_or_stays_silent() {
    ReactiveRuntime::reset();
    let args: Vec<String> = launch_args(&[
        "euv-showcase",
        FLAG_AI_URI,
        "euv://automation/get_config?keys=route",
    ]);
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    let text: String = String::from_utf8(bytes).unwrap();
    assert!(text.contains("\"ok\":true"));
    assert!(text.contains("route"));
    ReactiveRuntime::reset();
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_AI_URI, "not-an-automation-uri"]);
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    assert!(bytes.is_empty());
}

#[cfg(all(
    any(debug_assertions, feature = "devtools"),
    not(target_arch = "wasm32")
))]
#[test]
fn ai_launcher_propagates_output_errors() {
    for values in [
        vec!["euv-showcase", FLAG_AI_SCHEMA],
        vec!["euv-showcase", FLAG_AI_QUERY, r#"{"op":"DescribeSchema"}"#],
        vec![
            "euv-showcase",
            FLAG_AI_URI,
            "euv://automation/snapshot?include_layout_tree=false",
        ],
    ] {
        ReactiveRuntime::reset();
        let args: Vec<String> = launch_args(&values);
        let mut output: &mut [u8] = &mut [];
        assert!(run_client(&args, &mut output).is_err());
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn unknown_options_fail_before_any_launch_or_capture() {
    for values in [
        &["euv-showcase", "--headles"][..],
        &["euv-showcase", "--interactive", "--bogus"],
        &["euv-showcase", "--headless", "--bogus"],
        &["euv-showcase", "--version", "--bogus"],
        &["euv-showcase", "-x"],
        &["euv-showcase", "--capture-dir=shots"],
        &["euv-showcase", "unexpected"],
    ] {
        let launched: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let observed: Rc<Cell<bool>> = Rc::clone(&launched);
        install_launch_factory(Box::new(move |_mode: RenderMode| {
            observed.set(true);
            Err(PlatformError::Unsupported("unexpected launch".to_string()))
        }));
        let mut output: Vec<u8> = Vec::new();
        let result: Result<(), Box<dyn Error>> = run_client(&launch_args(values), &mut output);
        assert!(!launched.get(), "unexpected launch for {values:?}");
        assert!(output.is_empty());
        let error: Box<dyn Error> = result.unwrap_err();
        assert_eq!(
            error.downcast_ref::<io::Error>().unwrap().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    let capture: ScratchCaptureDir = scratch_capture_dir();
    fs::create_dir(&capture.path).unwrap();
    let path: &str = capture.path.to_str().unwrap();
    let mut output: Vec<u8> = Vec::new();
    let result: Result<(), Box<dyn Error>> = run_client(
        &launch_args(&["euv-showcase", FLAG_CAPTURE_DIR, path, "--bogus"]),
        &mut output,
    );
    assert_eq!(
        result
            .unwrap_err()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::InvalidInput
    );
    assert!(output.is_empty());
    assert_eq!(fs::read_dir(&capture.path).unwrap().count(), 0);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_rejects_missing_directory_before_launch() {
    let launched: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let observed_launch: Rc<Cell<bool>> = Rc::clone(&launched);
    let factory: LaunchAppFactory = Box::new(move |_mode: RenderMode| {
        observed_launch.set(true);
        Err(PlatformError::Unsupported(
            "invalid input reached launch factory".to_string(),
        ))
    });
    install_launch_factory(factory);
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_CAPTURE_DIR]);
    let mut bytes: Vec<u8> = Vec::new();
    let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
    assert!(!launched.get(), "invalid input reached launch factory");
    let input: &io::Error = error
        .downcast_ref::<io::Error>()
        .expect("invalid input must return io::Error");
    assert_eq!(input.kind(), io::ErrorKind::InvalidInput);
    assert!(input.to_string().contains(FLAG_CAPTURE_DIR));
    assert!(bytes.is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_rejects_empty_directory_before_launch() {
    let capture: ScratchCaptureDir = scratch_capture_dir();
    fs::create_dir_all(&capture.path).unwrap();
    for value in ["", "   "] {
        let values: [&str; 3] = ["euv-showcase", FLAG_CAPTURE_DIR, value];
        let mut command: Command = launcher_command(Some(&values), 1);
        command.current_dir(&capture.path);
        let output: Output = command.output().unwrap();
        assert!(
            !output.status.success(),
            "empty capture directory was accepted"
        );
        let stderr: String = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("InvalidInput"), "{stderr}");
        assert!(stderr.contains(FLAG_CAPTURE_DIR), "{stderr}");
        assert_eq!(fs::read_dir(&capture.path).unwrap().count(), 0);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_rejects_swallowed_switch_as_directory() {
    let capture: ScratchCaptureDir = scratch_capture_dir();
    fs::create_dir_all(&capture.path).unwrap();
    for value in [FLAG_SOFTWARE, FLAG_HEADLESS, "--version"] {
        let values: [&str; 3] = ["euv-showcase", FLAG_CAPTURE_DIR, value];
        let mut command: Command = launcher_command(Some(&values), 1);
        command.current_dir(&capture.path);
        let output: Output = command.output().unwrap();
        assert!(
            !output.status.success(),
            "capture directory swallowed option {value}"
        );
        let stderr: String = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("InvalidInput"), "{stderr}");
        assert!(stderr.contains(FLAG_CAPTURE_DIR), "{stderr}");
        assert_eq!(fs::read_dir(&capture.path).unwrap().count(), 0);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_rejects_every_invalid_occurrence() {
    let capture: ScratchCaptureDir = scratch_capture_dir();
    fs::create_dir_all(&capture.path).unwrap();
    let cases: [&[&str]; 3] = [
        &["euv-showcase", FLAG_CAPTURE_DIR, "first", FLAG_CAPTURE_DIR],
        &[
            "euv-showcase",
            FLAG_HEADLESS,
            FLAG_CAPTURE_DIR,
            "first",
            FLAG_CAPTURE_DIR,
            "",
        ],
        &[
            "euv-showcase",
            FLAG_CAPTURE_DIR,
            "first",
            FLAG_CAPTURE_DIR,
            FLAG_SOFTWARE,
        ],
    ];
    for values in cases {
        let mut command: Command = launcher_command(Some(values), 1);
        command.current_dir(&capture.path);
        let output: Output = command.output().unwrap();
        assert!(!output.status.success(), "invalid occurrence was accepted");
        let stderr: String = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains("InvalidInput"), "{stderr}");
        assert!(stderr.contains(FLAG_CAPTURE_DIR), "{stderr}");
        assert_eq!(fs::read_dir(&capture.path).unwrap().count(), 0);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_rejects_missing_directory_after_other_options() {
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_HEADLESS, FLAG_CAPTURE_DIR]);
    let mut bytes: Vec<u8> = Vec::new();
    let error: Box<dyn Error> = run_client(&args, &mut bytes).unwrap_err();
    let input: &io::Error = error
        .downcast_ref::<io::Error>()
        .expect("invalid input must return io::Error");
    assert_eq!(input.kind(), io::ErrorKind::InvalidInput);
    assert!(input.to_string().contains(FLAG_CAPTURE_DIR));
    assert!(bytes.is_empty());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn capture_launcher_writes_manifest_and_rejects_invalid_destinations() {
    let capture: ScratchCaptureDir = scratch_capture_dir();
    let directory: &str = capture.path.to_str().unwrap();
    let args: Vec<String> = launch_args(&["euv-showcase", FLAG_CAPTURE_DIR, directory]);
    let mut bytes: Vec<u8> = Vec::new();
    run_client(&args, &mut bytes).unwrap();
    let text: String = String::from_utf8(bytes).unwrap();
    let line: &str = text.lines().next().unwrap();
    assert!(line.starts_with("captured="));
    assert!(line.contains(&format!(" dir={directory}")));
    let count: usize = line
        .strip_prefix("captured=")
        .and_then(|value: &str| value.split_whitespace().next())
        .unwrap()
        .parse()
        .unwrap();
    assert!(count > 0);
    let manifest: String = fs::read_to_string(capture.path.join("manifest.txt")).unwrap();
    assert_eq!(manifest.lines().count(), count);
    let frame_bytes: u64 = fs::metadata(capture.path.join("01_overview_desktop.rgba"))
        .unwrap()
        .len();
    let expected_bytes: u64 = 2400 * 1600 * 4;
    assert_eq!(frame_bytes, expected_bytes);
    let blocked: PathBuf = capture.path.join("blocked");
    fs::write(&blocked, b"blocked").unwrap();
    let args: Vec<String> =
        launch_args(&["euv-showcase", FLAG_CAPTURE_DIR, blocked.to_str().unwrap()]);
    let mut bytes: Vec<u8> = Vec::new();
    assert!(run_client(&args, &mut bytes).is_err());
    assert!(bytes.is_empty());
}

#[test]
fn main_entrypoint_decodes_process_arguments_and_runs_default_interactive_loop() {
    let executable: String = decode_launch_argument(env::args_os().next().unwrap()).unwrap();
    let output: Output = launcher_command(Some(&[executable.as_str()]), 1)
        .output()
        .unwrap();
    let text: String = launcher_success(output);
    assert!(text.contains("backend="));
    assert!(text.contains("draw_commands="));
    assert!(text.contains("frame_hash=0x"));
    assert!(!text.contains("adaptive_candidate="));
}

#[test]
fn interactive_launcher_uses_environment_bridge_address() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address: String = listener.local_addr().unwrap().to_string();
    drop(listener);
    let mut command: Command = launcher_command(Some(&["euv-showcase", "--software"]), 2);
    command
        .env(ENV_AI_INSPECTOR_ADDR, &address)
        .env("EUV_SHOWCASE_TEST_BRIDGE_PROBE", &address);
    let output: Output = command.output().unwrap();
    let text: String = launcher_success(output);
    assert!(text.contains("backend="));
    assert!(text.contains("frame_hash=0x"));
}

#[test]
fn interactive_launcher_handles_empty_and_invalid_bridge_environment() {
    for address in ["   ", "example.com:4174"] {
        let mut command: Command =
            launcher_command(Some(&["euv-showcase", "--interactive", "--software"]), 1);
        command.env(ENV_AI_INSPECTOR_ADDR, address);
        let output: Output = command.output().unwrap();
        let text: String = launcher_success(output);
        assert!(text.contains("backend="));
        assert!(text.contains("frame_hash=0x"));
    }
}

#[test]
fn interactive_launcher_propagates_persistent_surface_errors() {
    let mut command: Command = launcher_command(Some(&["euv-showcase", "--software"]), 32);
    command.env("EUV_SHOWCASE_TEST_FAULT", "persistent surface loss");
    let output: Output = command.output().unwrap();
    assert!(!output.status.success());
    let stderr: String = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("persistent surface loss"), "{stderr}");
}

#[test]
fn interactive_launcher_propagates_output_errors() {
    let mut command: Command = launcher_command(Some(&["euv-showcase", "--software"]), 1);
    command.env("EUV_SHOWCASE_TEST_FAIL_OUTPUT", "1");
    let output: Output = command.output().unwrap();
    assert!(!output.status.success());
    let stderr: String = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("WriteZero"), "{stderr}");
}

#[test]
fn launcher_subprocess_entry() -> Result<(), Box<dyn Error>> {
    let child: bool = env::var_os("EUV_SHOWCASE_TEST_CHILD").is_some();
    if !child {
        return Ok(());
    }
    let close_after: u32 = env::var("EUV_SHOWCASE_TEST_CLOSE_AFTER")
        .ok()
        .and_then(|value: String| value.parse::<u32>().ok())
        .unwrap_or(1);
    let fault: Option<PlatformError> = env::var("EUV_SHOWCASE_TEST_FAULT")
        .ok()
        .map(|message: String| PlatformError::SurfaceError(message));
    let bridge_probe: Option<String> = env::var("EUV_SHOWCASE_TEST_BRIDGE_PROBE").ok();
    let factory: LaunchAppFactory = Box::new(move |mode: RenderMode| {
        showcase_launch_app(mode, close_after, fault, bridge_probe)
    });
    install_launch_factory(factory);
    if env::var_os("EUV_SHOWCASE_TEST_FAIL_OUTPUT").is_some() {
        let args: Vec<String> = env::var("EUV_SHOWCASE_TEST_ARGS")
            .map(|value: String| value.split('\n').map(String::from).collect())
            .unwrap_or_default();
        let mut output: &mut [u8] = &mut [];
        return run_client(&args, &mut output).map(|_| ());
    }
    if let Ok(value) = env::var("EUV_SHOWCASE_TEST_ARGS") {
        let args: Vec<String> = value.split('\n').map(String::from).collect();
        LAUNCH_ARGUMENTS.with(|slot: &RefCell<Option<Vec<String>>>| {
            *slot.borrow_mut() = Some(args);
        });
    }
    main()
}
