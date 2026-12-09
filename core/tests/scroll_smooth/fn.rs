use super::*;

fn mount_scroll_app(
    kind: PlatformKind,
    refresh_hz: f32,
    win_size: (u32, u32),
    box_size: (f32, f32),
    content_size: (f32, f32),
) -> (App, WindowId, NodeId) {
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(kind, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(refresh_hz);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(win_size.0, win_size.1)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let mut app: App = App::with_platform(config_spec, Box::new(backend)).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sc_ref: Rc<Cell<NodeId>> = Rc::clone(&sc_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let sc: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(box_size.0))
                .height(Length::Number(box_size.1)),
        );
        let body: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(content_size.0))
                .height(Length::Number(content_size.1))
                .flex_shrink(0.0),
        );
        ctx.append(sc, body);
        sc_ref.set(sc);
        sc
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sc: NodeId = sc_cell.get();
    (app, wid, sc)
}

fn read_smooth_scroll_offset(app: &App, id: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(id)
                .map(|node: &SceneNode| node.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    )
}

fn compute_thumb_span(
    origin: f32,
    inner_len: f32,
    view_len: f32,
    total_len: f32,
    cur_scroll: f32,
    has_other_bar: bool,
) -> (f32, f32, f32, f32, f32) {
    let corner_inset: f32 = if has_other_bar { 6.0 } else { 0.0 };
    let track_margin: f32 = 3.0;
    let track_start: f32 = origin + track_margin;
    let track_len: f32 = (inner_len - track_margin * 2.0 - corner_inset).max(16.0);
    let ratio: f32 = (view_len / total_len.max(view_len)).clamp(0.0, 1.0);
    let thumb_len: f32 = (track_len * ratio).clamp(20.0_f32.min(track_len), track_len);
    let travel: f32 = (track_len - thumb_len).max(1.0);
    let max_scroll: f32 = (total_len - view_len).max(1.0);
    let frac: f32 = (cur_scroll / max_scroll).clamp(0.0, 1.0);
    let thumb_start: f32 = track_start + (track_len - thumb_len) * frac;
    let thumb_end: f32 = thumb_start + thumb_len;
    (thumb_start, thumb_end, thumb_len, travel, max_scroll)
}

#[test]
fn single_discrete_wheel_notch_with_idle_wake_dt_spike_glides_smoothly_and_settles_to_idle() {
    let platforms: [PlatformKind; 5] = [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
        PlatformKind::Web,
        PlatformKind::Terminal,
    ];
    for platform in platforms {
        let (mut app, wid, sc): (App, WindowId, NodeId) =
            mount_scroll_app(platform, 60.0, (1280, 720), (500.0, 400.0), (500.0, 3000.0));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(250.0, 200.0),
        ));
        let notch_dp: f32 = 56.0;
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, notch_dp)));
        assert!(
            read_smooth_scroll_offset(&app, sc).get_y().abs() <= 0.001,
            "discrete wheel must queue into smooth scroll instead of teleporting before frame tick on {platform:?}"
        );
        assert!(app.has_active_scroll_motion());
        let _: FrameStats = app.step_game_frame(0.100).unwrap();
        let frame1_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        assert!(
            frame1_y > 0.5 && frame1_y <= notch_dp * 0.20,
            "frame 1 after 100ms wake spike must stay <= 20% of notch on {platform:?}: got {frame1_y}"
        );
        assert!(app.has_active_scroll_motion());
        let mut prev_y: f32 = frame1_y;
        let mut moving_frames: usize = 1;
        for _ in 0..40 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            let cur_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
            assert!(
                cur_y + 0.001 >= prev_y,
                "smooth scroll must advance monotonically on {platform:?}: prev={prev_y}, cur={cur_y}"
            );
            assert!(
                cur_y <= notch_dp + 0.05,
                "smooth scroll must never overshoot target on {platform:?}: cur={cur_y}"
            );
            if cur_y > prev_y + 0.1 {
                moving_frames += 1;
            }
            prev_y = cur_y;
        }
        assert!(
            moving_frames >= 6,
            "single notch must glide across multiple frames on {platform:?}: moving_frames={moving_frames}"
        );
        assert!(
            (prev_y - notch_dp).abs() <= 0.05,
            "settled offset must match exact target on {platform:?}: got {prev_y}"
        );
        assert!(
            !app.has_active_scroll_motion(),
            "smooth scroll must cleanly settle to Idle on {platform:?}"
        );
    }
    let (mut app_180, wid_180, sc_180): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::MacOs,
        180.0,
        (1280, 720),
        (500.0, 400.0),
        (500.0, 3000.0),
    );
    app_180.dispatch_window_event(WindowEvent::PointerMove(
        wid_180,
        PointerEvent::mouse(250.0, 200.0),
    ));
    app_180.dispatch_window_event(WindowEvent::Scroll(wid_180, Point::new(0.0, 56.0)));
    let _: FrameStats = app_180.step_game_frame(1.0 / 180.0).unwrap();
    let f1_180: f32 = read_smooth_scroll_offset(&app_180, sc_180).get_y();
    assert!(
        f1_180 > 0.0 && f1_180 <= 56.0 * 0.06,
        "180Hz frame 1 step must stay <= 6% of notch: got {f1_180}"
    );
    for _ in 0..120 {
        let _: FrameStats = app_180.step_game_frame(1.0 / 180.0).unwrap();
    }
    let settled_180: f32 = read_smooth_scroll_offset(&app_180, sc_180).get_y();
    assert!((settled_180 - 56.0).abs() <= 0.05);
    assert!(!app_180.has_active_scroll_motion());
    reset_reactive_runtime();
}

#[test]
fn rapid_consecutive_discrete_wheel_notches_never_bypass_smooth_scroll_or_snap_backward() {
    let (mut app, wid, sc): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::Windows,
        120.0,
        (1280, 720),
        (500.0, 400.0),
        (500.0, 4000.0),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(250.0, 200.0),
    ));
    let notch: f32 = 52.0;
    let total_notches: usize = 6;
    let mut prev_y: f32 = 0.0;
    let mut max_single_step: f32 = 0.0;
    for _ in 0..total_notches {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, notch)));
        let immediate_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        assert!(
            (immediate_y - prev_y).abs() <= 0.001,
            "rapid discrete notch (< 28ms gap) must never bypass smooth_scroll_pending: prev={prev_y}, immediate={immediate_y}"
        );
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
        let cur_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        let step: f32 = cur_y - prev_y;
        assert!(step >= -0.001);
        if step > max_single_step {
            max_single_step = step;
        }
        prev_y = cur_y;
    }
    assert!(
        max_single_step < notch * 0.5,
        "rapid wheel spin must glide smoothly without full-notch teleporting: max_single_step={max_single_step}"
    );
    for _ in 0..100 {
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
        let cur_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        assert!(cur_y + 0.001 >= prev_y);
        prev_y = cur_y;
    }
    let expected_total: f32 = notch * (total_notches as f32);
    assert!(
        (prev_y - expected_total).abs() <= 0.1,
        "expected {expected_total}, got {prev_y}"
    );
    assert!(!app.has_active_scroll_motion());
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -52.0)));
    for _ in 0..80 {
        let _: FrameStats = app.step_game_frame(1.0 / 120.0).unwrap();
    }
    let after_rev: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!((after_rev - (expected_total - 52.0)).abs() <= 0.1);
    assert!(!app.has_active_scroll_motion());
    reset_reactive_runtime();
}

#[test]
fn scrollbar_thumb_grab_has_zero_jump_and_drags_one_to_one_on_both_axes() {
    let (mut app, wid, sc): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::MacOs,
        60.0,
        (1440, 900),
        (500.0, 400.0),
        (1500.0, 2400.0),
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(sc, Point::new(240.0, 480.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let bounds: Rect = app.get_scene().node_screen_bounds(sc).unwrap();
    let (v_start, v_end, _, v_travel, v_max): (f32, f32, f32, f32, f32) =
        compute_thumb_span(bounds.get_y(), 400.0, 400.0, 2400.0, 480.0, true);
    let v_grab_y: f32 = v_start + 3.0;
    let v_bar_x: f32 = bounds.right() - 2.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(v_bar_x, v_grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_v_down: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!(
        (after_v_down - 480.0).abs() <= 0.001,
        "vertical thumb grab near top edge must cause exact 0.0px jump: got {after_v_down}"
    );
    let v_drag_delta: f32 = 40.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(v_bar_x, v_grab_y + v_drag_delta),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_v_drag: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    let expected_v: f32 = 480.0 + (v_drag_delta / v_travel) * v_max;
    assert!(
        (after_v_drag - expected_v).abs() <= 0.5,
        "vertical thumb drag must track 1:1 from grab point: expected {expected_v}, got {after_v_drag}"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(v_bar_x, v_grab_y + v_drag_delta),
    ));
    let v_bottom_grab_y: f32 = v_end + v_drag_delta - 3.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(v_bar_x, v_bottom_grab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_v_bottom_down: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!(
        (after_v_bottom_down - after_v_drag).abs() <= 0.001,
        "vertical thumb grab near bottom edge must cause exact 0.0px jump: before={after_v_drag}, after={after_v_bottom_down}"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(v_bar_x, v_bottom_grab_y),
    ));
    let (h_start, _, _, h_travel, h_max): (f32, f32, f32, f32, f32) =
        compute_thumb_span(bounds.get_x(), 500.0, 500.0, 1500.0, 240.0, true);
    let h_grab_x: f32 = h_start + 3.0;
    let h_bar_y: f32 = bounds.bottom() - 2.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(h_grab_x, h_bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_h_down: f32 = read_smooth_scroll_offset(&app, sc).get_x();
    assert!(
        (after_h_down - 240.0).abs() <= 0.001,
        "horizontal thumb grab near left edge must cause exact 0.0px jump: got {after_h_down}"
    );
    let h_drag_delta: f32 = 45.0;
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(h_grab_x + h_drag_delta, h_bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let after_h_drag: f32 = read_smooth_scroll_offset(&app, sc).get_x();
    let expected_h: f32 = 240.0 + (h_drag_delta / h_travel) * h_max;
    assert!(
        (after_h_drag - expected_h).abs() <= 0.5,
        "horizontal thumb drag must track 1:1 from grab point: expected {expected_h}, got {after_h_drag}"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(h_grab_x + h_drag_delta, h_bar_y),
    ));
    reset_reactive_runtime();
}

#[test]
fn scrollbar_track_click_outside_thumb_glides_smoothly_on_both_axes_and_virtual_scroll() {
    let (mut app, wid, sc): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::Linux,
        60.0,
        (1440, 900),
        (500.0, 400.0),
        (1800.0, 4000.0),
    );
    let bounds: Rect = app.get_scene().node_screen_bounds(sc).unwrap();
    let v_track_click: Point = Point::new(bounds.right() - 2.0, bounds.bottom() - 36.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            v_track_click,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert!(
        read_smooth_scroll_offset(&app, sc).get_y().abs() <= 0.001,
        "track click outside thumb must not teleport instantaneously on PointerDown"
    );
    assert!(app.has_active_scroll_motion());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(v_track_click.get_x(), v_track_click.get_y() + 1.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert!(
        read_smooth_scroll_offset(&app, sc).get_y().abs() <= 0.001,
        "slight mouse jiggle during track click must not teleport the scrollbar"
    );
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(v_track_click.get_x(), v_track_click.get_y() + 1.0),
    ));
    let mut prev_y: f32 = 0.0;
    let mut v_steps: usize = 0;
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        assert!(cur_y + 0.001 >= prev_y);
        if cur_y > prev_y + 0.5 {
            v_steps += 1;
        }
        prev_y = cur_y;
    }
    assert!(
        v_steps >= 6,
        "track click must glide across multiple frames: v_steps={v_steps}"
    );
    assert!(
        (prev_y - 340.0).abs() <= 1.0,
        "vertical track click must settle to 0.85 * view_h (340dp), not teleport 3600dp: got {prev_y}"
    );
    assert!(!app.has_active_scroll_motion());
    let h_track_click: Point = Point::new(bounds.right() - 36.0, bounds.bottom() - 2.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            h_track_click,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert!(read_smooth_scroll_offset(&app, sc).get_x().abs() <= 0.001);
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(h_track_click.get_x(), h_track_click.get_y()),
    ));
    let mut prev_x: f32 = 0.0;
    let mut h_steps: usize = 0;
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_x: f32 = read_smooth_scroll_offset(&app, sc).get_x();
        assert!(cur_x + 0.001 >= prev_x);
        if cur_x > prev_x + 0.5 {
            h_steps += 1;
        }
        prev_x = cur_x;
    }
    assert!(h_steps >= 6);
    assert!((prev_x - 425.0).abs() <= 1.0);
    assert!(!app.has_active_scroll_motion());
    reset_reactive_runtime();
    let backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::Windows, 1.0, SafeAreaInsets::default())
            .with_refresh_rate_hz(60.0);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let mut vapp: App = App::with_platform(cfg, Box::new(backend)).unwrap();
    let vwid: WindowId = vapp.get_window_state().get_id();
    let vscroll_y: Rc<Cell<f32>> = Rc::new(Cell::new(600.0));
    let vnode_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let vscroll_cb: Rc<Cell<f32>> = Rc::clone(&vscroll_y);
    let vnode_ref: Rc<Cell<NodeId>> = Rc::clone(&vnode_cell);
    let _: NodeId = vapp.mount(move || {
        let mut ctx: Context = current_context();
        let sc_v: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0)),
        );
        let placeholder: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(500.0))
                .height(Length::Number(400.0))
                .flex_shrink(0.0),
        );
        ctx.append(sc_v, placeholder);
        ctx.set_virtual_scroll(sc_v, 600.0, 4000.0);
        let scene_h: SceneHandle = ctx.get_scene().clone();
        ctx.on_scroll(sc_v, move |ev: &Event| {
            if let EventKind::Scroll(delta) = ev.get_kind() {
                let next_y: f32 = (vscroll_cb.get() + delta.get_y()).clamp(0.0, 3600.0);
                vscroll_cb.set(next_y);
                scene_h.set_virtual_scroll(sc_v, next_y, 4000.0);
            }
        });
        vnode_ref.set(sc_v);
        sc_v
    });
    let _: FrameStats = vapp.step_frame().unwrap();
    let vnode: NodeId = vnode_cell.get();
    let vbounds: Rect = vapp.get_scene().node_screen_bounds(vnode).unwrap();
    let (vt_start, _, _, vt_travel, vt_max): (f32, f32, f32, f32, f32) =
        compute_thumb_span(vbounds.get_y(), 400.0, 400.0, 4000.0, 600.0, false);
    let vx: f32 = vbounds.right() - 2.0;
    let vgrab_y: f32 = vt_start + 2.0;
    vapp.dispatch_window_event(WindowEvent::PointerDown(
        vwid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(vx, vgrab_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert!((vscroll_y.get() - 600.0).abs() <= 0.001);
    vapp.dispatch_window_event(WindowEvent::PointerMove(
        vwid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(vx, vgrab_y + 30.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    let expected_vy: f32 = 600.0 + (30.0 / vt_travel) * vt_max;
    assert!((vscroll_y.get() - expected_vy).abs() <= 1.0);
    vapp.dispatch_window_event(WindowEvent::PointerUp(
        vwid,
        PointerEvent::mouse(vx, vgrab_y + 30.0),
    ));
    let before_track_vy: f32 = vscroll_y.get();
    vapp.dispatch_window_event(WindowEvent::PointerDown(
        vwid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(vx, vbounds.bottom() - 20.0),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    assert!((vscroll_y.get() - before_track_vy).abs() <= 0.001);
    vapp.dispatch_window_event(WindowEvent::PointerUp(
        vwid,
        PointerEvent::mouse(vx, vbounds.bottom() - 20.0),
    ));
    for _ in 0..45 {
        let _: FrameStats = vapp.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!((vscroll_y.get() - (before_track_vy + 340.0)).abs() <= 2.0);
    assert!(!vapp.has_active_scroll_motion());
    reset_reactive_runtime();
}

#[test]
fn precision_trackpad_keyboard_smooth_scroll_and_touch_inertia_preserve_full_parity() {
    let (mut app, wid, sc): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::MacOs,
        60.0,
        (1280, 720),
        (500.0, 400.0),
        (500.0, 3400.0),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(250.0, 200.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 3.5)));
    let after_subpixel: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!(
        (after_subpixel - 3.5).abs() <= 0.25,
        "sub-pixel precision trackpad delta must remain immediately 1:1 responsive: got {after_subpixel}"
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::PageDown, Modifiers::default(), false),
    ));
    assert!(
        (read_smooth_scroll_offset(&app, sc).get_y() - after_subpixel).abs() <= 0.001,
        "PageDown on desktop must glide smoothly instead of jumping synchronously on KeyDown"
    );
    assert!(app.has_active_scroll_motion());
    let mut prev_y: f32 = after_subpixel;
    let mut pg_steps: usize = 0;
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let cur_y: f32 = read_smooth_scroll_offset(&app, sc).get_y();
        assert!(cur_y + 0.001 >= prev_y);
        if cur_y > prev_y + 0.5 {
            pg_steps += 1;
        }
        prev_y = cur_y;
    }
    assert!(pg_steps >= 6);
    assert!((prev_y - (after_subpixel + 280.0)).abs() <= 0.5);
    assert!(!app.has_active_scroll_motion());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::End, Modifiers::default(), false),
    ));
    assert!(app.has_active_scroll_motion());
    for _ in 0..60 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let at_end: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!(
        (at_end - 3000.0).abs() <= 1.0,
        "End key must smoothly glide all the way to max_y=3000 even beyond 2400dp wheel backlog cap: got {at_end}"
    );
    assert!(!app.has_active_scroll_motion());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Home, Modifiers::default(), false),
    ));
    for _ in 0..60 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let at_home: f32 = read_smooth_scroll_offset(&app, sc).get_y();
    assert!(at_home.abs() <= 0.5);
    assert!(!app.has_active_scroll_motion());
    let (mut mobile_app, mwid, msc): (App, WindowId, NodeId) = mount_scroll_app(
        PlatformKind::Ios,
        60.0,
        (390, 844),
        (390.0, 700.0),
        (390.0, 4000.0),
    );
    mobile_app.dispatch_window_event(WindowEvent::PointerDown(
        mwid,
        PointerEvent::touch(7, 195.0, 500.0),
    ));
    let touch_ys: [f32; 4] = [470.0, 420.0, 360.0, 290.0];
    for y_pos in touch_ys {
        mobile_app.dispatch_window_event(WindowEvent::PointerMove(
            mwid,
            PointerEvent::touch(7, 195.0, y_pos),
        ));
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let before_release: f32 = read_smooth_scroll_offset(&mobile_app, msc).get_y();
    assert!(before_release > 150.0);
    mobile_app.dispatch_window_event(WindowEvent::PointerUp(
        mwid,
        PointerEvent::touch(7, 195.0, 290.0),
    ));
    assert!(mobile_app.has_active_scroll_motion());
    for _ in 0..30 {
        let _: FrameStats = mobile_app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let after_fling: f32 = read_smooth_scroll_offset(&mobile_app, msc).get_y();
    assert!(
        after_fling > before_release + 80.0,
        "mobile touch inertial fling must remain intact: before={before_release}, after={after_fling}"
    );
    reset_reactive_runtime();
}
