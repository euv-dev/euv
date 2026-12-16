use super::*;

#[test]
fn terminal_renderer_and_platform_differential_dec2026_zero_bytes_idle_and_single_buffered_flush() {
    let mut platform: TerminalPlatform = TerminalPlatform::interactive(60, 14);
    let win_state: WindowState = platform.create_window(&WindowConfig::default()).unwrap();
    let wid: WindowId = win_state.get_id();
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let header: NodeId = tree.create_text("EUV TUI Telemetry".to_string(), Style::default());
    let status: NodeId = tree.create_text("Status: Ready".to_string(), Style::default());
    let detail: NodeId = tree.create_text("Queue: 0".to_string(), Style::default());
    tree.append_child(root, header);
    tree.append_child(root, status);
    tree.append_child(root, detail);
    let first: TerminalDiffStats = platform.present_scene_tree(wid, &tree).unwrap();
    assert!(first.get_full_sync());
    assert!(!first.get_is_idle());
    assert!(first.get_output_bytes() > 0);
    assert_eq!(platform.get_stdout_flush_calls(), 1);
    let first_len: usize = platform.get_stdout_log().len();
    let first_text: String = platform.stdout_text();
    assert!(first_text.starts_with(ANSI_SYNC_UPDATE_BEGIN));
    assert!(first_text.ends_with(ANSI_SYNC_UPDATE_END));
    for _ in 0..3usize {
        let idle: TerminalDiffStats = platform.present_scene_tree(wid, &tree).unwrap();
        assert!(idle.get_is_idle());
        assert_eq!(idle.get_changed_cells(), 0);
        assert_eq!(idle.get_output_bytes(), 0);
    }
    assert_eq!(platform.get_stdout_flush_calls(), 1);
    assert_eq!(platform.get_stdout_log().len(), first_len);
    tree.set_text(status, "Status: 42".to_string());
    let sparse: TerminalDiffStats = platform.present_scene_tree(wid, &tree).unwrap();
    assert!(!sparse.get_full_sync());
    assert!(!sparse.get_is_idle());
    assert!(sparse.get_changed_cells() > 0);
    assert!(sparse.get_changed_cells() < first.get_total_cells());
    assert!(sparse.get_output_bytes() > 0);
    assert!(sparse.get_output_bytes() < first.get_output_bytes());
    assert_eq!(platform.get_stdout_flush_calls(), 2);
    let diff_slice: String =
        String::from_utf8_lossy(&platform.get_stdout_log()[first_len..]).into_owned();
    assert!(diff_slice.starts_with(ANSI_SYNC_UPDATE_BEGIN));
    assert!(diff_slice.ends_with(ANSI_SYNC_UPDATE_END));
    assert!(!diff_slice.contains(ANSI_CLEAR_AND_HOME));
    let post_idle: TerminalDiffStats = platform.present_scene_tree(wid, &tree).unwrap();
    assert!(post_idle.get_is_idle());
    assert_eq!(post_idle.get_output_bytes(), 0);
    assert_eq!(platform.get_stdout_flush_calls(), 2);
}

#[test]
fn terminal_platform_skips_rgba_clone_by_default_and_wakes_poll_on_sigwinch_pipe() {
    let mut platform: TerminalPlatform = TerminalPlatform::interactive(80, 24);
    let win_state: WindowState = platform.create_window(&WindowConfig::default()).unwrap();
    let wid: WindowId = win_state.get_id();
    assert!(!platform.get_capture_last_frame());
    let large_fb: Framebuffer = Framebuffer::allocate(320, 200);
    platform.present_framebuffer(wid, &large_fb).unwrap();
    let rec_before: &TerminalWindowRecord = platform.get_windows().get(&wid).unwrap();
    assert_eq!(rec_before.get_present_count(), 1);
    assert_eq!(rec_before.get_last_frame().get_width(), 1);
    assert_eq!(rec_before.get_last_frame().get_height(), 1);
    platform.set_capture_last_frame(true);
    platform.present_framebuffer(wid, &large_fb).unwrap();
    let rec_after: &TerminalWindowRecord = platform.get_windows().get(&wid).unwrap();
    assert_eq!(rec_after.get_present_count(), 2);
    assert_eq!(rec_after.get_last_frame().get_width(), 320);
    assert_eq!(rec_after.get_last_frame().get_height(), 200);
    let _: bool = terminal_take_sigwinch_resized();
    let waiter: JoinHandle<bool> = spawn(|| terminal_wait_pty_event(500));
    sleep(Duration::from_millis(15));
    TerminalPlatform::signal_sigwinch_wakeup();
    let woke: bool = waiter.join().unwrap();
    assert!(woke);
    let events: Vec<WindowEvent> = platform.wait_for_events();
    assert_eq!(platform.get_wait_calls(), 1);
    assert!(
        events
            .iter()
            .any(|ev: &WindowEvent| matches!(ev, WindowEvent::Resized(id, _, _, _) if *id == wid))
    );
}
