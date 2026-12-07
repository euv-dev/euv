use super::*;

#[test]
fn panic_forensics_captures_forced_backtrace_location_message_and_runtime_breadcrumbs() {
    install_panic_forensics_hook();
    assert!(is_panic_forensics_installed());
    let expected_msg: &str = "deliberate panic forensics probe failure";
    let mut captured: Option<PanicForensicsRecord> = None;
    for _ in 0..8_usize {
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
        let caught: Result<(), String> = run_isolated(|| {
            panic!("{expected_msg}");
        });
        assert_eq!(caught, Err(expected_msg.to_string()));
        assert!(latest_panic_forensics().is_some());
        let drained: Vec<PanicForensicsRecord> = drain_panic_forensics();
        assert!(!drained.is_empty());
        if let Some(rec) = drained
            .into_iter()
            .rev()
            .find(|item: &PanicForensicsRecord| item.get_message() == expected_msg)
        {
            #[cfg(any(debug_assertions, feature = "devtools"))]
            {
                let ctx: &PanicRuntimeContext = rec.get_runtime_context();
                let ctx_clean: bool = ctx.get_active_route() == "/charts"
                    && (ctx.get_viewport_width() - 1280.0).abs() <= 0.01
                    && (ctx.get_viewport_height() - 800.0).abs() <= 0.01
                    && (ctx.get_scale_factor() - 2.0).abs() <= 0.01
                    && ctx.get_frame_seq() == 42;
                if !ctx_clean {
                    continue;
                }
            }
            captured = Some(rec);
            break;
        }
    }
    let record: PanicForensicsRecord = captured.expect("captured panic forensics record");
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
}
