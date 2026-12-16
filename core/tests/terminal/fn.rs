use super::*;

fn build_sample_terminal_scene() -> (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let card: NodeId =
        tree.create_view(Style::default().column().border(1.0, Color::hex(0x3F3F46)));
    let status: NodeId = tree.create_text("Status: Ready".to_string(), Style::default());
    let node_id: NodeId = tree.create_view(Style::default().cursor(CursorIcon::Pointer));
    let btn_label: NodeId = tree.create_text("Run".to_string(), Style::default());
    tree.append_child(node_id, btn_label);
    let clicks: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicks_cb: Rc<Cell<u32>> = Rc::clone(&clicks);
    if let Some(btn_node) = tree.get_node_mut(node_id) {
        btn_node.get_mut_interaction().set_focusable(true);
        btn_node
            .get_mut_handlers()
            .set_on_click(Some(Rc::new(RefCell::new(move |_: &Event| {
                clicks_cb.set(clicks_cb.get() + 1);
            }))));
    }
    let target_node_id: NodeId = tree.create_input(
        InputNodeState::new(
            "secret123".to_string(),
            "Token".to_string(),
            9,
            true,
            false,
            false,
        ),
        Style::default(),
    );
    let img: NodeId = tree.create_image(ImageBuffer::new(320, 240, Vec::new()), Style::default());
    if let Some(img_node) = tree.get_node_mut(img) {
        img_node.set_a11y(Some(A11yProps::new(
            A11yRole::Image,
            "Chart Preview".to_string(),
        )));
    }
    let canvas: NodeId = tree.create_node(
        NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
        Style::default(),
    );
    let scroll: NodeId = tree.create_scroll_view(Style::default().column());
    for idx in 0..8usize {
        let item: NodeId = tree.create_text(format!("Row {idx}"), Style::default());
        tree.append_child(scroll, item);
    }
    tree.append_child(card, status);
    tree.append_child(card, node_id);
    tree.append_child(card, target_node_id);
    tree.append_child(root, card);
    tree.append_child(root, img);
    tree.append_child(root, canvas);
    tree.append_child(root, scroll);
    (tree, status, node_id, target_node_id, scroll, clicks)
}

#[test]
fn terminal_char_width_handles_ascii_cjk_combining_and_control() {
    assert_eq!(terminal_char_width('A'), 1);
    assert_eq!(terminal_char_width(' '), 1);
    assert_eq!(terminal_char_width('中'), 2);
    assert_eq!(terminal_char_width('文'), 2);
    assert_eq!(terminal_char_width('あ'), 2);
    assert_eq!(terminal_char_width('한'), 2);
    assert_eq!(terminal_char_width('\u{0301}'), 0);
    assert_eq!(terminal_char_width('\u{200B}'), 0);
    assert_eq!(terminal_char_width('\x1b'), 0);
    assert_eq!(terminal_char_width('\n'), 0);
    assert_eq!(TerminalCellGrid::str_width("e\u{0301}中A"), 4);
}

#[test]
fn terminal_grid_wide_char_overwrite_clears_both_cells_and_edge_truncates() {
    let mut grid: TerminalCellGrid = TerminalCellGrid::allocate(5, 2);
    let written: u16 = grid.write_text(0, 0, 5, "中文A");
    assert_eq!(written, 5);
    assert_eq!(
        grid.cell(0, 0)
            .map(|char_item: TerminalCell| char_item.get_ch()),
        Some('中')
    );
    assert!(
        grid.cell(1, 0)
            .is_some_and(|color_item: TerminalCell| color_item.is_continuation())
    );
    assert_eq!(
        grid.cell(2, 0)
            .map(|cell_item: TerminalCell| cell_item.get_ch()),
        Some('文')
    );
    assert!(
        grid.cell(3, 0)
            .is_some_and(|component_val: TerminalCell| component_val.is_continuation())
    );
    assert_eq!(
        grid.cell(4, 0)
            .map(|char_item_primary: TerminalCell| char_item_primary.get_ch()),
        Some('A')
    );
    let _: u16 = grid.put_cell(
        1,
        0,
        TerminalCell::styled('X', 1, None, None, false, false, false),
    );
    assert_eq!(
        grid.cell(0, 0)
            .map(|char_item_secondary: TerminalCell| char_item_secondary.get_ch()),
        Some(' ')
    );
    assert_eq!(
        grid.cell(1, 0)
            .map(|char_item_next: TerminalCell| char_item_next.get_ch()),
        Some('X')
    );
    let _: u16 = grid.put_cell(
        2,
        0,
        TerminalCell::styled('Y', 1, None, None, false, false, false),
    );
    assert_eq!(
        grid.cell(2, 0)
            .map(|char_item_alt: TerminalCell| char_item_alt.get_ch()),
        Some('Y')
    );
    assert_eq!(
        grid.cell(3, 0)
            .map(|char_item_inner: TerminalCell| char_item_inner.get_ch()),
        Some(' ')
    );
    assert!(
        !grid
            .cell(3, 0)
            .is_some_and(|char_item_local: TerminalCell| char_item_local.is_continuation())
    );
    let edge_written: u16 = grid.write_text(0, 1, 5, "ABC中");
    assert_eq!(edge_written, 5);
    let clipped: u16 = grid.write_text(4, 1, 1, "汉");
    assert_eq!(clipped, 0);
    assert_eq!(grid.to_plain_text().lines().next(), Some(" XY A"));
}

#[test]
fn terminal_renderer_diff_idle_zero_bytes_and_resize_full_sync() {
    let (mut tree, status, _, _, _, _): (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) =
        build_sample_terminal_scene();
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let (first_out, first_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(first_stats.get_full_sync());
    assert!(!first_stats.get_is_idle());
    assert_eq!(first_stats.get_total_cells(), 40 * 14);
    assert_eq!(first_stats.get_changed_cells(), 40 * 14);
    assert!(first_out.contains(ANSI_CLEAR_AND_HOME));
    assert!(first_out.contains("Status: Ready"));
    let (idle_out, idle_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(idle_out.is_empty());
    assert!(idle_stats.get_is_idle());
    assert_eq!(idle_stats.get_changed_cells(), 0);
    assert_eq!(idle_stats.get_output_bytes(), 0);
    tree.set_text(status, "Status: Done!".to_string());
    let (diff_out, diff_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(!diff_stats.get_full_sync());
    assert!(!diff_stats.get_is_idle());
    assert!(diff_stats.get_changed_cells() > 0);
    assert!(diff_stats.get_changed_cells() < first_stats.get_total_cells());
    assert!(diff_stats.get_output_bytes() < first_stats.get_output_bytes());
    assert!(!diff_out.contains(ANSI_CLEAR_AND_HOME));
    let (resize_out, resize_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 50, 16, TerminalRenderMode::InteractiveTui);
    assert!(resize_stats.get_full_sync());
    assert_eq!(resize_stats.get_total_cells(), 50 * 16);
    assert_eq!(resize_stats.get_changed_cells(), 50 * 16);
    assert!(resize_out.contains(ANSI_CLEAR_AND_HOME));
}

#[test]
fn terminal_renderer_static_plain_text_emits_zero_ansi_and_fallbacks() {
    let (tree, _, _, _, _, _): (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) =
        build_sample_terminal_scene();
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let (plain, stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::StaticPlainText);
    assert!(!plain.contains('\x1b'));
    assert!(!plain.is_empty());
    assert_eq!(stats.get_output_bytes(), plain.len());
    assert!(plain.contains("Status: Ready"));
    assert!(plain.contains("[ Run ]"));
    assert!(plain.contains("*********"));
    assert!(!plain.contains("secret123"));
    assert!(plain.contains("[Image: Chart Preview]"));
    assert!(plain.contains("[Canvas/Viewport]"));
    assert!(plain.contains("Row 0"));
}

#[test]
fn terminal_renderer_keyboard_focus_scroll_activation_and_exit() {
    let (mut tree, _, node_id, target_node_id, scroll, clicks): (
        SceneTree,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        Rc<Cell<u32>>,
    ) = build_sample_terminal_scene();
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let tab_ev: KeyEvent = KeyEvent::new(KeyCode::Tab, Modifiers::default(), false);
    assert_eq!(
        renderer.handle_key(&mut tree, tab_ev),
        TerminalNavAction::FocusMoved(node_id)
    );
    assert_eq!(tree.get_focus().focused_node(), Some(node_id));
    let (focused_plain, _): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::StaticPlainText);
    assert!(focused_plain.contains("> [ Run ]"));
    let enter_ev: KeyEvent = KeyEvent::new(KeyCode::Enter, Modifiers::default(), false);
    assert_eq!(
        renderer.handle_key(&mut tree, enter_ev),
        TerminalNavAction::Activated(node_id)
    );
    assert_eq!(clicks.get(), 1);
    assert_eq!(
        renderer.handle_key(&mut tree, tab_ev),
        TerminalNavAction::FocusMoved(target_node_id)
    );
    let mut shift_mods: Modifiers = Modifiers::default();
    shift_mods.set_shift(true);
    let shift_tab: KeyEvent = KeyEvent::new(KeyCode::Tab, shift_mods, false);
    assert_eq!(
        renderer.handle_key(&mut tree, shift_tab),
        TerminalNavAction::FocusMoved(node_id)
    );
    let down_ev: KeyEvent = KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false);
    assert_eq!(
        renderer.handle_key(&mut tree, down_ev),
        TerminalNavAction::Scrolled(1)
    );
    let scroll_y: f32 = tree
        .get_node(scroll)
        .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_scroll_offset().get_y())
        .unwrap_or(0.0);
    assert!(scroll_y > 0.0);
    let esc_ev: KeyEvent = KeyEvent::new(KeyCode::Escape, Modifiers::default(), false);
    assert_eq!(
        renderer.handle_key(&mut tree, esc_ev),
        TerminalNavAction::ExitRequested
    );
    assert!(renderer.get_exit_requested());
}

#[test]
fn terminal_session_guard_restores_on_normal_drop_and_panic_unwind() {
    let normal_sink: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    {
        let guard: TerminalSessionGuard =
            TerminalSessionGuard::enter_captured(true, true, true, Some(Rc::clone(&normal_sink)));
        assert!(!guard.get_restored());
        let entered: String = normal_sink.borrow().clone();
        assert!(entered.contains(ANSI_ENTER_ALT_SCREEN));
        assert!(entered.contains(ANSI_HIDE_CURSOR));
        assert!(entered.contains(ANSI_ENTER_RAW_MODES));
    }
    let normal_log: String = normal_sink.borrow().clone();
    assert!(normal_log.contains(ANSI_RESET_STYLE));
    assert!(normal_log.contains(ANSI_LEAVE_RAW_MODES));
    assert!(normal_log.contains(ANSI_SHOW_CURSOR));
    assert!(normal_log.contains(ANSI_LEAVE_ALT_SCREEN));
    let unwind_sink: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let unwind_sink_inner: Rc<RefCell<String>> = Rc::clone(&unwind_sink);
    let res: thread::Result<()> = catch_unwind(AssertUnwindSafe(move || {
        let _guard: TerminalSessionGuard =
            TerminalSessionGuard::enter_captured(true, true, true, Some(unwind_sink_inner));
        panic!("simulated terminal unwind");
    }));
    assert!(res.is_err());
    let unwind_log: String = unwind_sink.borrow().clone();
    assert!(unwind_log.contains(ANSI_RESET_STYLE));
    assert!(unwind_log.contains(ANSI_LEAVE_RAW_MODES));
    assert!(unwind_log.contains(ANSI_SHOW_CURSOR));
    assert!(unwind_log.contains(ANSI_LEAVE_ALT_SCREEN));
}

struct CountingWriter {
    buf: Vec<u8>,
    write_calls: usize,
    flush_calls: usize,
}

impl Write for CountingWriter {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.write_calls += 1;
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_calls += 1;
        Ok(())
    }
}

struct FailingWriter {
    kind: io::ErrorKind,
}

impl Write for FailingWriter {
    fn write(&mut self, _data: &[u8]) -> io::Result<usize> {
        Err(io::Error::new(self.kind, "simulated write failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::new(self.kind, "simulated flush failure"))
    }
}

#[test]
fn terminal_idle_short_circuit_and_non_text_state_invalidation() {
    let (mut tree, _, _, _, _, _): (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) =
        build_sample_terminal_scene();
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let (_, first_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(first_stats.get_full_sync());
    assert!(renderer.get_last_projected_rows() > 0);
    let (idle_out, idle_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(idle_out.is_empty());
    assert!(idle_stats.get_is_idle());
    assert_eq!(renderer.get_skipped_idle_frames(), 1);
    assert_eq!(renderer.get_last_projected_rows(), 0);
    let tab_ev: KeyEvent = KeyEvent::new(KeyCode::Tab, Modifiers::default(), false);
    let _: TerminalNavAction = renderer.handle_key(&mut tree, tab_ev);
    let (focus_out, focus_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(!focus_stats.get_is_idle());
    assert!(!focus_out.is_empty());
    let _: TerminalNavAction = renderer.handle_key(&mut tree, tab_ev);
    let (_, inp_focused_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(!inp_focused_stats.get_is_idle());
    tree.set_caret_visible(false);
    let (caret_out, caret_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(!caret_stats.get_is_idle());
    assert!(!caret_out.is_empty());
    let down_ev: KeyEvent = KeyEvent::new(KeyCode::ArrowDown, Modifiers::default(), false);
    let _: TerminalNavAction = renderer.handle_key(&mut tree, down_ev);
    let (scroll_out, scroll_stats): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 40, 14, TerminalRenderMode::InteractiveTui);
    assert!(!scroll_stats.get_is_idle());
    assert!(!scroll_out.is_empty());
}

#[test]
fn terminal_double_buffer_swap_and_write_failure_full_sync_fallback() {
    let (mut tree, status, _, _, _, _): (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) =
        build_sample_terminal_scene();
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    renderer.set_sync_output_mode(true);
    let mut ok_writer: CountingWriter = CountingWriter {
        buf: Vec::new(),
        write_calls: 0,
        flush_calls: 0,
    };
    let first: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        40,
        14,
        TerminalRenderMode::InteractiveTui,
        &mut ok_writer,
    );
    assert_eq!(first.get_status(), CliWriteStatus::Written);
    assert!(first.get_swapped());
    assert_eq!(ok_writer.write_calls, 1);
    assert_eq!(ok_writer.flush_calls, 1);
    let payload_str: String = String::from_utf8(ok_writer.buf.clone()).unwrap();
    assert!(payload_str.starts_with(ANSI_SYNC_UPDATE_BEGIN));
    assert!(payload_str.ends_with(ANSI_SYNC_UPDATE_END));
    tree.set_text(status, "Status: Broken".to_string());
    let mut failing: FailingWriter = FailingWriter {
        kind: io::ErrorKind::WriteZero,
    };
    let failed_res: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        40,
        14,
        TerminalRenderMode::InteractiveTui,
        &mut failing,
    );
    assert_eq!(failed_res.get_status(), CliWriteStatus::IoError);
    assert!(!failed_res.get_swapped());
    assert!(!renderer.has_previous_frame());
    let recovered: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        40,
        14,
        TerminalRenderMode::InteractiveTui,
        &mut ok_writer,
    );
    assert_eq!(recovered.get_status(), CliWriteStatus::Written);
    assert!(recovered.get_stats().get_full_sync());
    assert!(recovered.get_swapped());
}

#[test]
fn terminal_unicode_grapheme_clusters_combining_zwj_and_wrapped_reflow() {
    let family: &str = "👨\u{200D}👩\u{200D}👧\u{200D}👦";
    let accent: &str = "cafe\u{0301}";
    let flag: &str = "🇯🇵";
    let thumb_tone: &str = "👍🏽";
    assert_eq!(grapheme_display_width(family), 2);
    assert_eq!(grapheme_display_width(flag), 2);
    assert_eq!(grapheme_display_width(thumb_tone), 2);
    assert_eq!(TerminalCellGrid::str_width(accent), 4);
    assert_eq!(TerminalCellGrid::str_width(family), 2);
    let mut grid: TerminalCellGrid = TerminalCellGrid::allocate(12, 2);
    let w1: u16 = grid.write_text(0, 0, 12, &format!("{accent} {family} {flag}"));
    assert_eq!(w1, 10);
    let plain: String = grid.to_plain_text();
    assert!(plain.contains(accent));
    assert!(plain.contains(family));
    assert!(plain.contains(flag));
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let txt: NodeId = tree.create_text(format!("A中{family}B{accent}"), Style::default());
    tree.append_child(root, txt);
    let wrapped_plain: String = render_static_plain_text(&tree, 5, 4);
    assert!(wrapped_plain.contains('中'));
    assert!(wrapped_plain.contains(family));
    assert!(wrapped_plain.contains(accent));
    assert!(wrapped_plain.lines().count() >= 2);
}

#[test]
fn terminal_scroll_view_visible_range_virtualization_and_cli_pipe_mode() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let scroll: NodeId = tree.create_scroll_view(Style::default().column());
    for item_index in 0..1000usize {
        let item: NodeId = tree.create_text(format!("LogEntry-{item_index:04}"), Style::default());
        tree.append_child(scroll, item);
    }
    tree.append_child(root, scroll);
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    let (plain_top, _): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 32, 8, TerminalRenderMode::StaticPlainText);
    assert!(!renderer.has_previous_frame());
    assert!(!plain_top.contains('\x1b'));
    assert!(renderer.get_last_projected_rows() <= 8);
    assert!(plain_top.contains("LogEntry-0000"));
    assert!(!plain_top.contains("LogEntry-0500"));
    tree.set_scroll_offset(scroll, Point::new(0.0, 500.0 * 24.0));
    let (plain_mid, _): (String, TerminalDiffStats) =
        renderer.render_tree(&tree, 32, 8, TerminalRenderMode::StaticPlainText);
    assert!(!renderer.has_previous_frame());
    assert!(plain_mid.contains("LogEntry-0500"));
    assert_eq!(
        TerminalCellGrid::resolve_cli_render_mode(false, None, false, false),
        TerminalRenderMode::StaticPlainText
    );
    assert_eq!(
        TerminalCellGrid::resolve_cli_render_mode(true, None, true, false),
        TerminalRenderMode::StaticPlainText
    );
    assert_eq!(
        TerminalCellGrid::resolve_cli_render_mode(true, None, false, true),
        TerminalRenderMode::StaticPlainText
    );
    assert_eq!(
        TerminalCellGrid::resolve_cli_render_mode(true, None, false, false),
        TerminalRenderMode::InteractiveTui
    );
    assert_eq!(
        TerminalCellGrid::resolve_cli_render_mode(false, Some(true), true, true),
        TerminalRenderMode::InteractiveTui
    );
    let mut stdout_buf: Vec<u8> = Vec::new();
    let mut stderr_buf: Vec<u8> = Vec::new();
    let cli_status: CliWriteStatus = TerminalCellGrid::write_cli_streams(
        &tree,
        32,
        8,
        Some("diag: rendered 8 visible rows"),
        &mut stdout_buf,
        &mut stderr_buf,
    );
    assert_eq!(cli_status, CliWriteStatus::Written);
    let stdout_text: String = String::from_utf8(stdout_buf).unwrap();
    let stderr_text: String = String::from_utf8(stderr_buf).unwrap();
    assert!(!stdout_text.contains('\x1b'));
    assert!(stdout_text.contains("LogEntry-0500"));
    assert!(!stdout_text.contains("diag:"));
    assert!(stderr_text.contains("diag: rendered 8 visible rows"));
    let mut broken_stdout: FailingWriter = FailingWriter {
        kind: io::ErrorKind::BrokenPipe,
    };
    let mut err_sink: Vec<u8> = Vec::new();
    let broken_status: CliWriteStatus = TerminalCellGrid::write_cli_streams(
        &tree,
        32,
        8,
        Some("ignored on broken pipe"),
        &mut broken_stdout,
        &mut err_sink,
    );
    assert_eq!(broken_status, CliWriteStatus::BrokenPipe);
}

#[test]
fn terminal_opts_out_of_gpu_routing_and_reports_non_hz_tui_and_cli_backpressure_telemetry() {
    struct BackpressureWriter {
        output: Vec<u8>,
        max_chunk: usize,
        would_block_remaining: usize,
        interrupted_remaining: usize,
        broken_pipe_after: Option<usize>,
        flushes: usize,
    }

    impl Write for BackpressureWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if let Some(limit) = self.broken_pipe_after
                && self.output.len() >= limit
            {
                return Err(io::Error::new(
                    io::ErrorKind::BrokenPipe,
                    "downstream closed",
                ));
            }
            if self.would_block_remaining > 0 {
                self.would_block_remaining -= 1;
                return Err(io::Error::new(io::ErrorKind::WouldBlock, "tty busy"));
            }
            if self.interrupted_remaining > 0 {
                self.interrupted_remaining -= 1;
                return Err(io::Error::new(io::ErrorKind::Interrupted, "eintr"));
            }
            let take_len: usize = buf.len().min(self.max_chunk.max(1));
            self.output.extend_from_slice(&buf[..take_len]);
            Ok(take_len)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes += 1;
            Ok(())
        }
    }

    let mut plat: TerminalPlatform = TerminalPlatform::interactive(48, 12);
    assert!(plat.opts_out_of_gpu_routing());
    let mut renderer: TerminalRenderer = TerminalRenderer::default();
    assert!(renderer.opts_out_of_gpu_routing());

    let (mut tree, status, _, _, _, _): (SceneTree, NodeId, NodeId, NodeId, NodeId, Rc<Cell<u32>>) =
        build_sample_terminal_scene();
    let mut sink: Vec<u8> = Vec::new();
    let first: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        48,
        12,
        TerminalRenderMode::InteractiveTui,
        &mut sink,
    );
    assert_eq!(first.get_status(), CliWriteStatus::Written);
    assert!(first.get_swapped());
    let tel1: TerminalNonGpuTelemetry = first.get_telemetry();
    assert!(tel1.get_gpu_routing_opted_out());
    assert!(!tel1.get_uses_screen_hz());
    assert!(tel1.input_to_output_ms().is_none());
    assert!(tel1.get_flush_latency_ms() >= 0.0);
    assert!(tel1.get_bytes_written() > 0);
    assert!(!tel1.get_unchanged_frame_skipped());
    assert_eq!(tel1.get_batched_flush_count(), 1);

    let idle: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        48,
        12,
        TerminalRenderMode::InteractiveTui,
        &mut sink,
    );
    assert_eq!(idle.get_status(), CliWriteStatus::Written);
    assert!(!idle.get_swapped());
    let tel_idle: TerminalNonGpuTelemetry = idle.get_telemetry();
    assert!(tel_idle.get_gpu_routing_opted_out());
    assert!(!tel_idle.get_uses_screen_hz());
    assert!(tel_idle.get_unchanged_frame_skipped());
    assert_eq!(tel_idle.get_bytes_written(), 0);
    assert_eq!(tel_idle.get_changed_cells(), 0);

    renderer.record_input_received();
    tree.set_text(status, "Status: Done!".to_string());
    let mut diff_sink: Vec<u8> = Vec::new();
    let diff: TerminalWriteResult = renderer.render_tree_to_writer(
        &tree,
        48,
        12,
        TerminalRenderMode::InteractiveTui,
        &mut diff_sink,
    );
    assert_eq!(diff.get_status(), CliWriteStatus::Written);
    let tel_diff: TerminalNonGpuTelemetry = diff.get_telemetry();
    assert!(tel_diff.get_gpu_routing_opted_out());
    assert!(!tel_diff.get_uses_screen_hz());
    assert!(tel_diff.input_to_output_ms().is_some());
    assert!(tel_diff.get_bytes_written() > 0);
    assert!(tel_diff.get_bytes_written() < tel1.get_bytes_written());

    let mut bp_writer: BackpressureWriter = BackpressureWriter {
        output: Vec::new(),
        max_chunk: 10,
        would_block_remaining: 2,
        interrupted_remaining: 1,
        broken_pipe_after: None,
        flushes: 0,
    };
    let cli_res: TerminalWriteResult = TerminalCellGrid::write_cli_batched_output(
        &mut bp_writer,
        &["line-1\n", "line-2\n", "line-3\n"],
        16,
    );
    assert_eq!(cli_res.get_status(), CliWriteStatus::Written);
    assert_eq!(
        String::from_utf8(bp_writer.output).unwrap(),
        "line-1\nline-2\nline-3\n"
    );
    let cli_tel: TerminalNonGpuTelemetry = cli_res.get_telemetry();
    assert!(cli_tel.get_gpu_routing_opted_out());
    assert!(!cli_tel.get_uses_screen_hz());
    assert_eq!(cli_tel.get_bytes_written(), 21);
    assert!(cli_tel.get_backpressure_events() >= 3);
    assert_eq!(cli_tel.get_batched_flush_count(), 2);

    let mut pipe_writer: BackpressureWriter = BackpressureWriter {
        output: Vec::new(),
        max_chunk: 8,
        would_block_remaining: 0,
        interrupted_remaining: 0,
        broken_pipe_after: Some(6),
        flushes: 0,
    };
    let pipe_res: TerminalWriteResult =
        TerminalCellGrid::write_cli_batched_output(&mut pipe_writer, &["abcdef", "ghijkl"], 64);
    assert_eq!(pipe_res.get_status(), CliWriteStatus::BrokenPipe);
    assert!(pipe_res.get_telemetry().get_backpressure_events() >= 1);

    let _: usize = plat.push_raw_input(b"a");
    plat.set_cli_batch_limit_bytes(10);
    let plat_tel: TerminalNonGpuTelemetry = plat
        .write_stdout_batched(&["hello ", "world", "!"])
        .unwrap();
    assert!(plat_tel.get_gpu_routing_opted_out());
    assert!(!plat_tel.get_uses_screen_hz());
    assert!(plat_tel.input_to_output_ms().is_some());
    assert_eq!(plat_tel.get_bytes_written(), 12);
    assert!(plat_tel.get_batched_flush_count() >= 2);
    assert!(plat_tel.get_backpressure_events() >= 1);
    assert_eq!(plat.stdout_text(), "hello world!");
}

#[test]
fn terminal_wait_for_events_timeout_advances_wait_counter_and_polls_pending() {
    let mut tui: TerminalPlatform = TerminalPlatform::with_mode(TerminalHostMode::InteractiveTui);
    let before: u64 = tui.get_wait_calls();
    let evs_empty: Vec<WindowEvent> = tui.wait_for_events_timeout(1);
    assert!(evs_empty.is_empty());
    assert_eq!(tui.get_wait_calls(), before + 1);
    let _: usize = tui.push_raw_input(b"x");
    let evs_pending: Vec<WindowEvent> = tui.wait_for_events_timeout(1);
    assert!(!evs_pending.is_empty());
    assert_eq!(tui.get_wait_calls(), before + 2);
}
