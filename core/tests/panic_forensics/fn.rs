use super::*;

#[test]
fn panic_forensics_captures_forced_backtrace_location_message_and_runtime_breadcrumbs() {
    install_panic_forensics_hook();
    assert!(is_panic_forensics_installed());
    reset_runtime_breadcrumbs();
    let _: Vec<PanicForensicsRecord> = drain_panic_forensics();
    update_runtime_context(
        Some("/charts"),
        Some((1280.0, 800.0, 2.0)),
        Some("Shadcn:Dark"),
        Some("EuvCommand,EuvSheet"),
        Some(42),
        Some(false),
    );
    record_runtime_breadcrumb("ui_event", "click:fullscreen_btn");
    record_runtime_breadcrumb("ui_event", "scroll:delta_y=64");
    let expected_msg: &str = "deliberate panic forensics probe failure";
    let caught: Result<(), String> = run_isolated(|| {
        panic!("{expected_msg}");
    });
    assert_eq!(caught, Err(expected_msg.to_string()));
    let record_opt: Option<PanicForensicsRecord> = latest_panic_forensics();
    assert!(record_opt.is_some());
    let record: PanicForensicsRecord = record_opt.unwrap();
    assert_eq!(record.get_message(), expected_msg);
    assert!(record.get_location_file().ends_with("fn.rs"));
    assert!(record.get_location_line() > 0);
    assert!(!record.get_timestamp_utc().is_empty());
    assert!(!record.get_raw_backtrace().is_empty());
    assert!(!record.get_backtrace_frames().is_empty());
    assert!(
        record.get_raw_backtrace().contains(
            "panic_forensics_captures_forced_backtrace_location_message_and_runtime_breadcrumbs"
        ) || record
            .get_backtrace_frames()
            .iter()
            .any(|frame: &String| frame.contains("panic_forensics"))
    );
    let ctx: &PanicRuntimeContext = record.get_runtime_context();
    #[cfg(any(debug_assertions, feature = "devtools"))]
    {
        assert_eq!(ctx.get_active_route(), "/charts");
        assert!((ctx.get_viewport_width() - 1280.0).abs() <= 0.01);
        assert!((ctx.get_viewport_height() - 800.0).abs() <= 0.01);
        assert!((ctx.get_scale_factor() - 2.0).abs() <= 0.01);
        assert_eq!(ctx.get_theme(), "Shadcn:Dark");
        assert_eq!(
            ctx.get_active_overlays(),
            &vec!["EuvCommand".to_string(), "EuvSheet".to_string()]
        );
        assert_eq!(ctx.get_frame_seq(), 42);
        assert!(
            ctx.get_recent_breadcrumbs()
                .iter()
                .any(|crumb: &RuntimeEventBreadcrumb| crumb.get_detail() == "click:fullscreen_btn")
        );
        assert!(
            ctx.get_recent_breadcrumbs()
                .iter()
                .any(|crumb: &RuntimeEventBreadcrumb| crumb.get_detail() == "scroll:delta_y=64")
        );
    }
    #[cfg(not(any(debug_assertions, feature = "devtools")))]
    {
        assert!(ctx.get_recent_breadcrumbs().is_empty());
        assert_eq!(ctx.get_frame_seq(), 0);
    }
    let drained: Vec<PanicForensicsRecord> = drain_panic_forensics();
    assert!(!drained.is_empty());
}
