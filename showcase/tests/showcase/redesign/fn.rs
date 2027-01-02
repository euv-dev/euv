use super::*;

fn composite_over(fg: Color, bg: Color) -> Color {
    let alpha_val: f32 = (fg.get_alpha() as f32) / 255.0;
    if alpha_val >= 0.999 {
        return Color::rgba(fg.get_red(), fg.get_green(), fg.get_blue(), 255);
    }
    if alpha_val <= 0.001 {
        return bg;
    }
    let inv: f32 = 1.0 - alpha_val;
    let red_val: u8 = ((fg.get_red() as f32) * alpha_val + (bg.get_red() as f32) * inv)
        .round()
        .clamp(0.0, 255.0) as u8;
    let green_val: u8 = ((fg.get_green() as f32) * alpha_val + (bg.get_green() as f32) * inv)
        .round()
        .clamp(0.0, 255.0) as u8;
    let blue_val: u8 = ((fg.get_blue() as f32) * alpha_val + (bg.get_blue() as f32) * inv)
        .round()
        .clamp(0.0, 255.0) as u8;
    Color::rgba(red_val, green_val, blue_val, 255)
}

fn rect_contains_point(rect: Rect, pos_x: f32, pos_y: f32) -> bool {
    pos_x >= rect.get_x() - 1.0
        && pos_x <= rect.right() + 1.0
        && pos_y >= rect.get_y() - 1.0
        && pos_y <= rect.bottom() + 1.0
}

fn settle_route_frames(app: &mut App) -> FrameStats {
    let mut last: FrameStats = app.step_frame().unwrap();
    for _ in 0..24 {
        last = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    last
}

fn collect_unclipped_overflows(app: &App, vw: f32) -> Vec<String> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut violations: Vec<String> = Vec::new();
            let root_id: NodeId = tree.get_root();
            let mut stack: Vec<(NodeId, f32)> = vec![(root_id, vw)];
            while let Some((nid, clip_right)) = stack.pop() {
                let Some(node) = tree.get_node(nid) else {
                    continue;
                };
                if !node.get_alive() || node.style_ref().get_layout().get_display() == Display::None
                {
                    continue;
                }
                let lay: LayoutStyle = node.style_ref().get_layout();
                let bounds: Rect = tree
                    .node_screen_bounds(nid)
                    .unwrap_or_else(|| node.get_layout_box().get_bounds());
                let is_hscroll: bool = matches!(node.get_kind(), NodeKind::ScrollView)
                    && matches!(lay.get_overflow(), Overflow::Scroll | Overflow::Hidden)
                    && bounds.get_width() > 0.0
                    && bounds.get_width() <= vw + 2.0
                    && node.get_layout_box().get_content_size().get_width()
                        > bounds.get_width() + 4.0;
                if is_hscroll {
                    continue;
                }
                let clips: bool = matches!(lay.get_overflow(), Overflow::Hidden | Overflow::Scroll)
                    || matches!(node.get_kind(), NodeKind::ScrollView);
                let next_clip: f32 = if clips && bounds.get_width() > 0.0 {
                    clip_right.min(bounds.right() + 2.0)
                } else {
                    clip_right
                };
                if let NodeKind::Text(txt) = node.get_kind()
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                    && bounds.right() > clip_right + 2.0
                    && !clips
                {
                    let snippet: String = txt.chars().take(36).collect();
                    violations.push(format!(
                        "text `{snippet}` right={:.1} > clip_right={:.1}",
                        bounds.right(),
                        clip_right
                    ));
                }
                for child in tree.children_iter(nid) {
                    stack.push((child, next_clip));
                }
            }
            violations
        },
        Vec::new(),
    )
}

fn intersect_rects(rect_bounds: Rect, clip_bounds: Rect) -> Rect {
    let x0: f32 = rect_bounds.get_x().max(clip_bounds.get_x());
    let y0: f32 = rect_bounds.get_y().max(clip_bounds.get_y());
    let x1: f32 = rect_bounds.right().min(clip_bounds.right());
    let y1: f32 = rect_bounds.bottom().min(clip_bounds.bottom());
    Rect::new(x0, y0, (x1 - x0).max(0.0), (y1 - y0).max(0.0))
}

fn is_eva_code_or_markdown_alert_bg(bg: Color) -> bool {
    if CodeThemePalette::is_eva_editor_surface(bg) {
        return true;
    }
    let rgb: (u8, u8, u8) = (bg.get_red(), bg.get_green(), bg.get_blue());
    matches!(rgb, (237, 244, 254) | (236, 249, 236) | (251, 241, 230))
}

fn walk_contrast_subtree(
    tree: &SceneTree,
    nid: NodeId,
    base_bg: Color,
    clip_rect: Rect,
    painted_fills: &mut Vec<(Rect, Color)>,
    min_ratio: f32,
    violations: &mut Vec<String>,
) {
    let Some(node) = tree.get_node(nid) else {
        return;
    };
    if !node.get_alive()
        || node.style_ref().get_layout().get_display() == Display::None
        || node.style_ref().get_paint().get_opacity() < 0.05
    {
        return;
    }
    let bounds: Rect = tree
        .node_screen_bounds(nid)
        .unwrap_or_else(|| node.get_layout_box().get_bounds());
    let visible_bounds: Rect = intersect_rects(bounds, clip_rect);
    if visible_bounds.get_width() > 0.0
        && visible_bounds.get_height() > 0.0
        && let Some(bg) = node.style_ref().get_paint().background_color()
        && bg.get_alpha() > 0
    {
        painted_fills.push((visible_bounds, bg));
    }
    if let NodeKind::Text(txt) = node.get_kind() {
        let trimmed: &str = txt.trim();
        if !trimmed.is_empty()
            && visible_bounds.get_width() > 0.0
            && visible_bounds.get_height() > 0.0
        {
            let cx: f32 = visible_bounds.get_x() + visible_bounds.get_width() * 0.5;
            let cy: f32 = visible_bounds.get_y() + visible_bounds.get_height() * 0.5;
            let mut eff_bg: Color = base_bg;
            for &(rect, col) in painted_fills.iter() {
                if rect_contains_point(rect, cx, cy) {
                    eff_bg = composite_over(col, eff_bg);
                }
            }
            let fg: Color = node.style_ref().get_text().get_color();
            if !is_eva_code_or_markdown_alert_bg(eff_bg) {
                let ratio: f32 = ThemeTokens::contrast_ratio(fg, eff_bg);
                if ratio < min_ratio {
                    let snippet: String = trimmed.chars().take(36).collect();
                    violations.push(format!(
                        "`{snippet}` ratio={ratio:.2} fg=({},{},{},{}) bg=({},{},{})",
                        fg.get_red(),
                        fg.get_green(),
                        fg.get_blue(),
                        fg.get_alpha(),
                        eff_bg.get_red(),
                        eff_bg.get_green(),
                        eff_bg.get_blue()
                    ));
                }
            }
        }
    }
    let lay: LayoutStyle = node.style_ref().get_layout();
    let clips: bool = matches!(lay.get_overflow(), Overflow::Hidden | Overflow::Scroll)
        || matches!(node.get_kind(), NodeKind::ScrollView);
    let child_clip: Rect = if clips && bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
        intersect_rects(clip_rect, bounds)
    } else {
        clip_rect
    };
    if child_clip.get_width() <= 0.0 || child_clip.get_height() <= 0.0 {
        return;
    }
    let mut children: Vec<(i32, usize, NodeId)> = tree
        .children_iter(nid)
        .enumerate()
        .map(|(ord, cid): (usize, NodeId)| {
            let pos_z: i32 = tree
                .get_node(cid)
                .map(|cn: &SceneNode| cn.style_ref().get_layout().get_z_index())
                .unwrap_or(0);
            (pos_z, ord, cid)
        })
        .collect();
    children.sort_by_key(|&(coord_z, ord, _): &(i32, usize, NodeId)| (coord_z, ord));
    for (_, _, child) in children.into_iter() {
        walk_contrast_subtree(
            tree,
            child,
            base_bg,
            child_clip,
            painted_fills,
            min_ratio,
            violations,
        );
    }
}

fn collect_low_contrast_texts(app: &App, base_bg: Color, min_ratio: f32) -> Vec<String> {
    let vp_w: f32 = app.get_window_state().get_logical_width();
    let vp_h: f32 = app.get_window_state().get_logical_height();
    let viewport: Rect = Rect::new(0.0, 0.0, vp_w, vp_h);
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut violations: Vec<String> = Vec::new();
            let mut painted_fills: Vec<(Rect, Color)> = Vec::new();
            let root_id: NodeId = tree.get_root();
            walk_contrast_subtree(
                tree,
                root_id,
                base_bg,
                viewport,
                &mut painted_fills,
                min_ratio,
                &mut violations,
            );
            violations
        },
        Vec::new(),
    )
}

#[test]
fn redesign_all_routes_mount_cleanly_with_zero_overflow_across_viewports() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: bool = state.get_route().set_if_changed(ROUTE_DYNAMIC.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    let _: FrameStats = scroll_and_click_label(&mut app, "Inject & Visit /promo-live");
    let _: FrameStats = settle_route_frames(&mut app);
    assert_eq!(state.get_route().get_untracked(), ROUTE_PROMO_LIVE);
    assert!(state.get_dynamic_hub().has_dynamic_page(ROUTE_PROMO_LIVE));
    let mut all_paths: Vec<&'static str> = SHOWCASE_ROUTES
        .iter()
        .map(|spec: &ShowcaseRouteSpec| spec.get_path())
        .collect();
    all_paths.push(ROUTE_PROMO_LIVE);
    let viewports: [(u32, u32); 3] = [(390, 844), (1280, 800), (1920, 1080)];
    for &(vw, vh) in viewports.iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = settle_route_frames(&mut app);
        for &path in all_paths.iter() {
            let _: bool = state.get_route().set_if_changed(path.to_string());
            let stats: FrameStats = settle_route_frames(&mut app);
            assert_ne!(
                stats.get_frame_hash(),
                0,
                "route {path} rendered empty frame at {vw}x{vh}"
            );
            let overflows: Vec<String> = collect_unclipped_overflows(&app, vw as f32);
            assert!(
                overflows.is_empty(),
                "route {path} overflowed at {vw}x{vh}: {overflows:?}"
            );
        }
    }
}

#[test]
fn narrow_phone_postures_keep_every_route_clipped_and_shell_controls_reachable() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut failures: Vec<String> = Vec::new();
    for platform in [PlatformKind::Ios, PlatformKind::Web] {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                platform,
                RenderMode::Software,
                320,
                568,
                1.0,
                SafeAreaInsets::default(),
            )
            .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        for (vw, vh) in [(320_u32, 568_u32), (568_u32, 320_u32), (320_u32, 568_u32)] {
            app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
            app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
            let _: FrameStats = app.step_frame().unwrap();
            for spec in SHOWCASE_ROUTES.iter() {
                let route: &str = spec.get_path();
                let _: bool = state.get_route().set_if_changed(route.to_string());
                for _ in 0..24 {
                    let _: FrameStats = app.step_frame().unwrap();
                }
                let overflows: Vec<String> = collect_unclipped_overflows(&app, vw as f32);
                if !overflows.is_empty() {
                    failures.push(format!(
                        "{platform:?} route `{route}` overflowed at {vw}x{vh}: {overflows:?}"
                    ));
                }
                let menu: Point = find_a11y_center(&app, "Menu");
                if menu.get_x() < 0.0
                    || menu.get_x() > vw as f32
                    || menu.get_y() < 0.0
                    || menu.get_y() > vh as f32
                {
                    failures.push(format!(
                        "{platform:?} menu unreachable at {vw}x{vh}: {menu:?}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn redesign_topbar_action_controls_share_uniform_32px_height() {
    ReactiveRuntime::reset();
    let (mut app, _state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let labels: [&str; 4] = [
        BTN_SEARCH_A11Y,
        BTN_SCHEME_A11Y,
        BTN_SETTINGS_A11Y,
        BTN_MODE_A11Y,
    ];
    for &(vw, vh) in &[(1280_u32, 800_u32), (390_u32, 844_u32)] {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let rects: Vec<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                labels
                    .iter()
                    .filter_map(|target: &&str| {
                        for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                            if !item_count.get_alive() {
                                continue;
                            }
                            let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                            if !tree.is_node_visible(nid) {
                                continue;
                            }
                            if item_count
                                .a11y_props_ref()
                                .is_some_and(|alpha_val: &A11yProps| {
                                    alpha_val.get_label() == *target
                                })
                            {
                                let rect_bounds: Rect = tree
                                    .node_screen_bounds(nid)
                                    .unwrap_or_else(|| item_count.get_layout_box().get_bounds());
                                if rect_bounds.get_width() > 0.0 && rect_bounds.get_height() > 0.0 {
                                    return Some(rect_bounds);
                                }
                            }
                        }
                        None
                    })
                    .collect()
            },
            Vec::new(),
        );
        let expected_btns: usize = if vw <= 480 { 3 } else { 4 };
        assert_eq!(
            rects.len(),
            expected_btns,
            "expected {expected_btns} visible topbar buttons at {vw}x{vh}"
        );
        let base_y: f32 = rects[0].get_y();
        for red_val in rects.iter() {
            assert!(
                (red_val.get_height() - TOPBAR_CONTROL_SIZE).abs() <= 0.5,
                "topbar button height {:.1} != {:.1} at {vw}x{vh}",
                red_val.get_height(),
                TOPBAR_CONTROL_SIZE
            );
            assert!(
                (red_val.get_width() - TOPBAR_CONTROL_SIZE).abs() <= 0.5,
                "topbar button width {:.1} != {:.1} at {vw}x{vh}",
                red_val.get_width(),
                TOPBAR_CONTROL_SIZE
            );
            assert!(
                (red_val.get_y() - base_y).abs() <= 0.5,
                "topbar button y mismatch {:.1} vs {:.1} at {vw}x{vh}",
                red_val.get_y(),
                base_y
            );
        }
    }
}

#[test]
fn redesign_overview_and_studios_adapt_to_wide_and_compact_viewports() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1920, 1080));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1920, 1080, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let md_pt: Point = find_text_center_in_x_range(
        &app,
        NAV_LABEL_MARKDOWN,
        SHELL_DESKTOP_SIDEBAR_WIDTH,
        1920.0,
    );
    let ch_pt: Point =
        find_text_center_in_x_range(&app, NAV_LABEL_CHARTS, SHELL_DESKTOP_SIDEBAR_WIDTH, 1920.0);
    assert!(md_pt.get_x() >= 0.0 && ch_pt.get_x() >= 0.0);
    assert!(
        (md_pt.get_y() - ch_pt.get_y()).abs() <= 4.0,
        "expected wide overview quick-launch grid to place sibling tiles on the same row"
    );
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let md_mob: Point = find_text_center(&app, NAV_LABEL_MARKDOWN);
    let ch_mob: Point = find_text_center(&app, NAV_LABEL_CHARTS);
    assert!(
        (ch_mob.get_y() - md_mob.get_y()).abs() > 24.0,
        "expected compact overview quick-launch grid to stack tiles vertically"
    );
    let _: bool = state.get_route().set_if_changed(ROUTE_THEMES.to_string());
    let f_light: FrameStats = settle_route_frames(&mut app);
    state.get_theme().select_scheme(DesignScheme::Stripe);
    let _: bool = state.get_theme().get_mode().set_if_changed(ThemeMode::Dark);
    let f_dark: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_light.get_frame_hash(), f_dark.get_frame_hash());
}

#[test]
fn redesign_wcag_contrast_across_all_routes_light_and_dark() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let themes: [(DesignScheme, ThemeMode); 6] = [
        (DesignScheme::Shadcn, ThemeMode::Light),
        (DesignScheme::Shadcn, ThemeMode::Dark),
        (DesignScheme::Stripe, ThemeMode::Light),
        (DesignScheme::Stripe, ThemeMode::Dark),
        (DesignScheme::Monochrome, ThemeMode::Light),
        (DesignScheme::Monochrome, ThemeMode::Dark),
    ];
    let mut all_issues: Vec<String> = Vec::new();
    for &(scheme, mode) in themes.iter() {
        state.get_theme().select_scheme(scheme);
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        let base_bg: Color = ThemeTokens::resolve(scheme, mode)
            .get_palette()
            .get_background();
        for spec in SHOWCASE_ROUTES.iter() {
            let _: bool = state
                .get_route()
                .set_if_changed(spec.get_path().to_string());
            let _: FrameStats = settle_route_frames(&mut app);
            let issues: Vec<String> = collect_low_contrast_texts(&app, base_bg, 3.0);
            if !issues.is_empty() {
                all_issues.push(format!(
                    "{} ({:?} {:?}): {:?}",
                    spec.get_path(),
                    scheme,
                    mode,
                    issues
                ));
            }
        }
    }
    assert!(
        all_issues.is_empty(),
        "contrast report:\n{}",
        all_issues.join("\n")
    );
}

fn find_button_background_by_label(app: &App, label: &str) -> Color {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(txt) = node.get_kind()
                    && txt.as_str() == label
                {
                    let mut cur: Option<NodeId> = node.parent_id();
                    while let Some(pid) = cur {
                        let Some(pnode) = tree.get_node(pid) else {
                            break;
                        };
                        if pnode.a11y_props_ref().is_some_and(|alpha_val: &A11yProps| {
                            alpha_val.get_role() == A11yRole::Button
                        }) {
                            return pnode
                                .style_ref()
                                .get_paint()
                                .background_color()
                                .unwrap_or_default();
                        }
                        cur = pnode.parent_id();
                    }
                }
            }
            panic!("expected visible button with label `{label}`");
        },
        Color::default(),
    )
}

fn collect_page_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path: PathBuf = entry.unwrap().path();
        if path.is_dir() {
            if path.ends_with("shell") || path.ends_with("settings") {
                continue;
            }
            collect_page_rs_files(&path, out);
        } else if path.to_string_lossy().ends_with(".rs") {
            out.push(path);
        }
    }
}

#[test]
fn redesign_button_color_unity_zero_hardcoded_and_zero_stray_secondary_in_pages() {
    let pages_dir: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("pages");
    let mut files: Vec<PathBuf> = Vec::new();
    collect_page_rs_files(&pages_dir, &mut files);
    assert!(!files.is_empty(), "expected showcase page source files");
    let mut violations: Vec<String> = Vec::new();
    for file in files.iter() {
        let src: String = fs::read_to_string(file).unwrap();
        let rel: String = file
            .strip_prefix(&pages_dir)
            .unwrap_or(file)
            .display()
            .to_string();
        if src.contains("Color::rgb(") || src.contains("Color::rgba(") {
            violations.push(format!("{rel}: hardcoded Color::rgb/rgba"));
        }
        let secondary_count: usize = src.matches(".secondary()").count();
        let allowed_secondary: usize = if rel == "controls/fn.rs" || rel == "themes/fn.rs" {
            1
        } else {
            0
        };
        if secondary_count > allowed_secondary {
            violations.push(format!(
                "{rel}: {secondary_count} `.secondary()` button(s) > allowed {allowed_secondary}"
            ));
        }
    }
    assert!(
        violations.is_empty(),
        "button color unity violations:\n{}",
        violations.join("\n")
    );
}

#[test]
fn redesign_game3d_and_charts_button_variant_hierarchy_and_theme_coherence() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_GAME_3D.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    for &(scheme, mode) in &[
        (DesignScheme::Shadcn, ThemeMode::Light),
        (DesignScheme::Stripe, ThemeMode::Dark),
    ] {
        state.get_theme().select_scheme(scheme);
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        let _: FrameStats = settle_route_frames(&mut app);
        let expected_bg: Color = EuvFullscreenButton::resolve_surface(
            ThemeTokens::resolve(scheme, mode).get_palette(),
            EuvFullscreenButtonMode::Enter,
            false,
            false,
        )
        .get_bg();
        let (fs_bg, text_children): (Option<Color>, usize) = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                        props.get_role() == A11yRole::Button
                            && props.get_label().as_str() == FULLSCREEN_BTN_ENTER_LABEL
                    }) {
                        let txt_cnt: usize = tree
                            .children_iter(nid)
                            .filter(|&cid: &NodeId| {
                                tree.get_node(cid).is_some_and(|child: &SceneNode| {
                                    matches!(child.get_kind(), NodeKind::Text(_))
                                })
                            })
                            .count();
                        return (node.style_ref().get_paint().background_color(), txt_cnt);
                    }
                }
                (None, usize::MAX)
            },
            (None, usize::MAX),
        );
        assert_eq!(
            fs_bg,
            Some(expected_bg),
            "Game3D fullscreen icon button must match unified EuvFullscreenButton surface ({scheme:?} {mode:?})"
        );
        assert_eq!(
            text_children, 0,
            "Game3D fullscreen button must be pure icon-only with zero text children ({scheme:?} {mode:?})"
        );
    }
    state.get_theme().select_scheme(DesignScheme::Shadcn);
    let _: bool = state
        .get_theme()
        .get_mode()
        .set_if_changed(ThemeMode::Light);
    let _: bool = state.get_route().set_if_changed(ROUTE_CHARTS.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    let _: FrameStats = scroll_and_click_label(&mut app, CHARTS_CAT_HIERARCHY);
    let _: FrameStats = settle_route_frames(&mut app);
    let light_primary: Color = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light)
        .get_palette()
        .get_primary();
    assert_eq!(
        find_button_background_by_label(&app, BTN_GRAPH_FORCE),
        light_primary
    );
    assert_ne!(
        find_button_background_by_label(&app, BTN_GRAPH_CIRCULAR),
        light_primary
    );
    let _: FrameStats = scroll_and_click_label(&mut app, BTN_GRAPH_CIRCULAR);
    let _: FrameStats = settle_route_frames(&mut app);
    assert_eq!(
        find_button_background_by_label(&app, BTN_GRAPH_CIRCULAR),
        light_primary
    );
    assert_ne!(
        find_button_background_by_label(&app, BTN_GRAPH_FORCE),
        light_primary
    );
    assert_eq!(
        find_button_background_by_label(&app, BTN_TREE_ORTHO),
        light_primary
    );
    assert_ne!(
        find_button_background_by_label(&app, BTN_TREE_RADIAL),
        light_primary
    );
    let _: FrameStats = scroll_and_click_label(&mut app, BTN_TREE_RADIAL);
    let _: FrameStats = settle_route_frames(&mut app);
    assert_eq!(
        find_button_background_by_label(&app, BTN_TREE_RADIAL),
        light_primary
    );
    assert_ne!(
        find_button_background_by_label(&app, BTN_TREE_ORTHO),
        light_primary
    );
    state.get_theme().select_scheme(DesignScheme::Stripe);
    let _: bool = state.get_theme().get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = settle_route_frames(&mut app);
    let dark_primary: Color = ThemeTokens::resolve(DesignScheme::Stripe, ThemeMode::Dark)
        .get_palette()
        .get_primary();
    assert_eq!(
        find_button_background_by_label(&app, BTN_GRAPH_CIRCULAR),
        dark_primary
    );
    assert_eq!(
        find_button_background_by_label(&app, BTN_TREE_RADIAL),
        dark_primary
    );
}

#[test]
fn sidebar_non_top_level_route_items_use_normal_font_weight() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
            .expect("showcase app");
    let _: FrameStats = settle_route_frames(&mut app);
    let nav_labels: Vec<String> = ShowcaseState::nav_items()
        .into_iter()
        .map(|it: EuvNavItem| it.get_label().clone())
        .collect();
    let check_weights = |alpha_val: &App| {
        let matched: Vec<(String, FontWeight)> = alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut out: Vec<(String, FontWeight)> = Vec::new();
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    if let Some(item_count) = tree.get_node(nid) {
                        if tree.is_node_visible(nid)
                            && let NodeKind::Text(blend_factor) = item_count.get_kind()
                            && nav_labels.iter().any(|text_value: &String| {
                                text_value.as_str() == blend_factor.as_str()
                            })
                            && (item_count.style_ref().get_text().get_font_size() - 13.5).abs()
                                < 0.1
                            && let Some(red_val) = tree.node_screen_bounds(nid)
                            && red_val.get_x() < SHELL_DESKTOP_SIDEBAR_WIDTH
                            && red_val.get_y() >= SHELL_DESKTOP_HEADER_HEIGHT
                        {
                            out.push((
                                blend_factor.clone(),
                                item_count.style_ref().get_text().get_weight(),
                            ));
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                out
            },
            Vec::new(),
        );
        assert!(
            matched.len() >= 10,
            "expected desktop sidebar route items, got {}",
            matched.len()
        );
        for (label_text, width_val) in matched.iter() {
            assert_eq!(
                *width_val,
                FontWeight::Normal,
                "sidebar route item '{label_text}' must use FontWeight::Normal, got {width_val:?}"
            );
        }
    };
    check_weights(&app);
    let _: bool = state.get_route().set_if_changed(ROUTE_CHARTS.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    check_weights(&app);
}

#[test]
fn topbar_vector_icons_emit_continuous_connected_strokes_and_padded_gpu_primitives() {
    let bounds: Rect = Rect::new(0.0, 0.0, TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE);
    let fg: Color = Color::rgb(24, 24, 27);
    let accent: Color = Color::rgb(37, 99, 235);
    let mut icon_lists: Vec<(&str, DisplayList)> = Vec::new();
    let mut dl_search: DisplayList = DisplayList::default();
    dl_search.reset(Size::new(TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE), 2.0);
    draw_topbar_search_icon(bounds, &mut dl_search, fg);
    icon_lists.push(("search", dl_search));
    let mut dl_palette: DisplayList = DisplayList::default();
    dl_palette.reset(Size::new(TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE), 2.0);
    draw_topbar_palette_icon(bounds, &mut dl_palette, fg, accent);
    icon_lists.push(("palette", dl_palette));
    let mut dl_sun: DisplayList = DisplayList::default();
    dl_sun.reset(Size::new(TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE), 2.0);
    draw_theme_sun_icon(bounds, &mut dl_sun, fg);
    icon_lists.push(("sun", dl_sun));
    let mut dl_moon: DisplayList = DisplayList::default();
    dl_moon.reset(Size::new(TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE), 2.0);
    draw_theme_moon_icon(bounds, &mut dl_moon, fg);
    icon_lists.push(("moon", dl_moon));
    let mut dl_gear: DisplayList = DisplayList::default();
    dl_gear.reset(Size::new(TOPBAR_ICON_SIZE, TOPBAR_ICON_SIZE), 2.0);
    draw_gear_icon(bounds, &mut dl_gear, fg);
    icon_lists.push(("gear", dl_gear));
    for (name, display_list) in icon_lists.iter() {
        assert!(
            !display_list.is_empty(),
            "topbar icon {name} must emit draw commands"
        );
        for cmd in display_list.get_commands().iter() {
            if let DrawCommand::Line {
                from, to, width, ..
            } = cmd
            {
                assert!(
                    *width >= 1.0,
                    "topbar icon {name} stroke width too thin: {width}"
                );
                for sample_point in [*from, *to] {
                    assert!(
                        sample_point.get_x() >= 0.0
                            && sample_point.get_x() <= TOPBAR_ICON_SIZE
                            && sample_point.get_y() >= 0.0
                            && sample_point.get_y() <= TOPBAR_ICON_SIZE,
                        "topbar icon {name} endpoint out of bounds: {sample_point:?}"
                    );
                }
            }
        }
        let gpu_batch: DirectGpuFrameBatch =
            NativeGpuDriver::compile_display_list_direct_gpu_batch(display_list, None, None, 0);
        assert!(
            !gpu_batch.get_primitives().is_empty(),
            "topbar icon {name} must compile to GPU primitives"
        );
        for prim in gpu_batch.get_primitives().iter() {
            let red_val: [f32; 4] = prim.get_rect();
            assert!(
                red_val[2] >= 2.0 && red_val[3] >= 2.0,
                "topbar icon {name} GPU quad must be AA-padded: {red_val:?}"
            );
        }
    }
    let moon_lines: Vec<(Point, Point)> = icon_lists[3]
        .1
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::Line { from, to, .. } => Some((*from, *to)),
            _ => None,
        })
        .collect();
    assert_eq!(moon_lines.len(), 36);
    for pair in moon_lines[..34].windows(2) {
        let gap: f32 = ((pair[1].0.get_x() - pair[0].1.get_x()).powi(2)
            + (pair[1].0.get_y() - pair[0].1.get_y()).powi(2))
        .sqrt();
        assert!(
            gap <= 1e-4,
            "moon crescent contour must be continuous with 0 gap, got {gap}"
        );
    }
    let close_gap: f32 = ((moon_lines[33].1.get_x() - moon_lines[0].0.get_x()).powi(2)
        + (moon_lines[33].1.get_y() - moon_lines[0].0.get_y()).powi(2))
    .sqrt();
    assert!(
        close_gap <= 1e-4,
        "moon crescent contour must close exactly, got {close_gap}"
    );
}

#[test]
fn all_26_pages_four_viewports_light_dark_ui_consistency_and_anomaly_audit() {
    ReactiveRuntime::reset();
    let nav_routes: Vec<String> = ShowcaseState::nav_items()
        .into_iter()
        .map(|item: EuvNavItem| item.get_path().clone())
        .collect();
    assert_eq!(nav_routes.len(), 28);
    assert!(
        nav_routes
            .iter()
            .all(|path: &String| !path.contains("sandbox")),
        "showcase navigation must not expose the removed sandbox route: {nav_routes:?}"
    );
    let viewports: [(u32, u32); 4] = [(360, 740), (390, 844), (768, 1024), (1280, 800)];
    let animated_routes: [&str; 4] = [ROUTE_GAME, ROUTE_GAME_3D, ROUTE_WATER, ROUTE_BLENDER];
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
            .expect("showcase app");
    let wid: WindowId = app.get_window_state().get_id();
    let mut total_errors: usize = 0;
    let mut total_contrast_warnings: usize = 0;
    let mut error_details: Vec<String> = Vec::new();
    let mut idle_leaks: Vec<String> = Vec::new();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        for &(vp_w, vp_h) in viewports.iter() {
            app.queue_window_command(WindowCommand::SetSize(wid, vp_w, vp_h));
            app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
            for route in nav_routes.iter() {
                let _: bool = state.get_route().set_if_changed(route.clone());
                let _: FrameStats = settle_route_frames(&mut app);
                let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
                let err_cnt: usize = report.get_error_count();
                if err_cnt > 0 {
                    total_errors += err_cnt;
                    for finding in report.get_findings().iter() {
                        if finding.get_severity() == UiAnomalySeverity::Error {
                            error_details.push(format!(
                                "{route}@{vp_w}x{vp_h}/{mode:?} {:?}: {}",
                                finding.get_rule(),
                                finding.get_message()
                            ));
                        }
                    }
                }
                for finding in report.get_findings().iter() {
                    if finding.get_severity() == UiAnomalySeverity::Warning {
                        total_contrast_warnings += 1;
                    }
                }
                if !animated_routes.contains(&route.as_str()) {
                    for _ in 0..4usize {
                        let _: FrameStats = app.step_frame().expect("settle static idle");
                    }
                    if !app.is_idle() {
                        idle_leaks.push(format!("{route}@{vp_w}x{vp_h}/{mode:?}"));
                    }
                }
            }
        }
    }
    assert_eq!(
        total_errors,
        0,
        "expected 0 anomaly errors across 26 pages x 4 viewports x 2 modes:\n{}",
        error_details.join("\n")
    );
    assert!(
        idle_leaks.is_empty(),
        "static routes must not spin idle rAF: {idle_leaks:?}"
    );
    assert!(
        total_contrast_warnings < 400,
        "unexpectedly high WCAG AA contrast warnings across 192 renders: {total_contrast_warnings}"
    );
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = state.get_route().set_if_changed(ROUTE_FORMS.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    let err_visible_before: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if tree.is_node_visible(nid)
                        && let NodeKind::Text(txt) = node.get_kind()
                        && txt == FORMS_EMAIL_ERROR
                    {
                        return true;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            false
        },
        false,
    );
    assert!(err_visible_before);
    let _: FrameStats = scroll_and_click_label(&mut app, FORMS_BTN_FIX_EMAIL);
    let _: FrameStats = settle_route_frames(&mut app);
    let err_visible_after: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if tree.is_node_visible(nid)
                        && let NodeKind::Text(txt) = node.get_kind()
                        && txt == FORMS_EMAIL_ERROR
                    {
                        return true;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            false
        },
        true,
    );
    assert!(!err_visible_after);
    let _: bool = state.get_route().set_if_changed(ROUTE_SYSTEM.to_string());
    let _: FrameStats = settle_route_frames(&mut app);
    let pad_focusable: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<(NodeId, Option<NodeId>)> = vec![(tree.get_root(), None)];
            while let Some((nid, parent_opt)) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == SYSTEM_PAD_HINT
                        && let Some(parent_id) = parent_opt
                        && let Some(parent_node) = tree.get_node(parent_id)
                    {
                        return parent_node.get_interaction().get_focusable();
                    }
                    for child_id in tree.children_iter(nid) {
                        stack.push((child_id, Some(nid)));
                    }
                }
            }
            false
        },
        false,
    );
    assert!(pad_focusable);
    for scheme in [
        DesignScheme::Shadcn,
        DesignScheme::Cupertino,
        DesignScheme::Stripe,
        DesignScheme::Material,
        DesignScheme::Supabase,
        DesignScheme::Monochrome,
    ] {
        state.get_theme().select_scheme(scheme);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let _: bool = state.get_theme().get_mode().set_if_changed(mode);
            let _: bool = state.get_route().set_if_changed(ROUTE_OVERVIEW.to_string());
            let _: FrameStats = settle_route_frames(&mut app);
            let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            assert_eq!(
                report.get_error_count(),
                0,
                "multi-scheme overview anomaly errors for {scheme:?}/{mode:?}"
            );
        }
    }
    ReactiveRuntime::reset();
}

#[test]
fn v056_pure_component_studios_interact_and_enforce_zero_anomalies() {
    ReactiveRuntime::reset();
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
            .expect("showcase app");
    for route in [ROUTE_AI_STUDIO, ROUTE_KIT_GALLERY] {
        let _: bool = state.get_route().set_if_changed(route.to_string());
        let _: FrameStats = settle_route_frames(&mut app);
        let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert_eq!(
            report.get_error_count(),
            0,
            "route {route} reported unexpected anomalies: {:?}",
            report.get_findings()
        );
    }
    assert!(
        ShowcaseState::nav_items().iter().all(|item: &EuvNavItem| {
            !item.get_path().contains("sandbox")
                && !item.get_label().to_ascii_lowercase().contains("sandbox")
        }),
        "removed engine sandbox must not remain in showcase navigation"
    );
    ReactiveRuntime::reset();
}

#[test]
fn all_26_pages_and_mixed_cjk_english_symbols_hidpi_2x_painted_text_zero_overlap() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
    let mut backend: HeadlessPlatform =
        HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
    let _: &mut HeadlessPlatform = backend.set_refresh_rate_hz(60.0);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win_cfg
        .set_size(1280, 900)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = app_cfg.set_window(win_cfg);
    let mut app: App = App::with_platform(app_cfg, Box::new(backend)).expect("native 2x app");
    app.set_exact_physical_viewport(2560, 1800, 2.0);
    let state: ShowcaseState = ShowcaseState::new_with_hub(app.get_dynamic_hub().clone(), false);
    app.attach_game_host(state.get_game_host().clone());
    app.attach_game_host(state.get_game3d_host().clone());
    app.attach_game_host(state.get_water_host().clone());
    app.attach_game_host(state.get_blender_host().clone());
    let mount_state: ShowcaseState = state.clone();
    let _: NodeId = app.mount(move || mount_showcase_root(&mount_state));
    let wid: WindowId = app.get_window_state().get_id();
    let nav_routes: Vec<String> = ShowcaseState::nav_items()
        .into_iter()
        .map(|item: EuvNavItem| item.get_path().clone())
        .collect();
    assert_eq!(nav_routes.len(), 28);
    let viewports: [(u32, u32); 3] = [(390, 844), (820, 900), (1280, 900)];
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let mut overlap_errors: Vec<String> = Vec::new();
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let _: bool = state.get_theme().get_mode().set_if_changed(mode);
        for &(vp_w, vp_h) in viewports.iter() {
            app.queue_window_command(WindowCommand::SetSize(wid, vp_w, vp_h));
            app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 2.0));
            app.set_exact_physical_viewport(vp_w * 2, vp_h * 2, 2.0);
            for route in nav_routes.iter() {
                let _: bool = state.get_route().set_if_changed(route.clone());
                let _: FrameStats = settle_route_frames(&mut app);
                let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
                for finding in report.get_findings().iter() {
                    if finding.get_rule().code() == "painted_text_overlap" {
                        overlap_errors.push(format!(
                            "{route}@{vp_w}x{vp_h}@2x/{mode:?}: {}",
                            finding.get_message()
                        ));
                    }
                }
            }
        }
    }
    assert!(
        overlap_errors.is_empty(),
        "expected 0 native 2x PaintedTextOverlap across 26 pages x 3 viewports x 2 modes:\n{}",
        overlap_errors.join("\n")
    );
    ReactiveRuntime::reset();
    let mixed_md: &str = "# 中英文混合标题 (Mix) — 25℃ 🚀\n\n支持**中文**、*English*、`code/path-v2`、标点符号：—…【测试】→✓、引用[1]与表情 👨‍💻 ⚠️。\n\n- 列表项 A/B/C：中文与 English 混排不重叠\n- 温度 25℃ / 版权 © 2026 / 商标 ™";
    let mixed_html: &str = "<h2>HTML 预览 · Preview (25℃)</h2><p>中文与 <strong>English/Mix</strong> 符号：—…【测试】🚀</p><ul><li>条目 A/B</li><li>状态 ✓</li></ul>";
    for &(vp_w, vp_h) in [(390u32, 844u32), (1280u32, 900u32)].iter() {
        ReactiveRuntime::reset();
        let mut w_backend: HeadlessPlatform =
            HeadlessPlatform::emulating(PlatformKind::MacOs, 2.0, SafeAreaInsets::default());
        let _: &mut HeadlessPlatform = w_backend.set_refresh_rate_hz(60.0);
        let mut w_win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = w_win
            .set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut w_cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = w_cfg.set_window(w_win);
        let mut w_app: App = App::with_platform(w_cfg, Box::new(w_backend)).expect("widget 2x app");
        w_app.set_exact_physical_viewport(vp_w * 2, vp_h * 2, 2.0);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let stream_sig: Signal<String> = Signal::new(mixed_md.to_string());
        let _: NodeId = w_app.mount(move || {
            let root_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(16.0))
                Space::Gap(Length::Number(12.0))
                Paint::Background(tokens.get_palette().get_background())
            };
            let row_style: Style = style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(8.0))
                Flex::AlignItems(AlignItems::Center)
            };
            view! {
                column {
                    style: root_style
                    row {
                        style: row_style
                        EuvBadge {
                            label: "中文Badge/25℃ 🚀".to_string()
                            tokens: tokens
                        }
                        EuvButton {
                            label: "确认 Submit (A/B)".to_string()
                            tokens: tokens
                        }
                        EuvTag {
                            label: "标签—Tag·✓".to_string()
                            tokens: tokens
                        }
                    }
                    EuvMarkdown {
                        source: mixed_md.to_string()
                        tokens: tokens
                    }
                    EuvStreamingMarkdown {
                        content: stream_sig
                        tokens: tokens
                    }
                    EuvCodeBlock {
                        code: mixed_md.to_string()
                        language: EuvCodeLanguage::Markdown
                        default_preview: true
                        tokens: tokens
                    }
                    EuvCodeBlock {
                        code: mixed_html.to_string()
                        language: EuvCodeLanguage::Html
                        default_preview: true
                        tokens: tokens
                    }
                }
            }
        });
        let _: FrameStats = w_app.step_frame().expect("step mixed widget frame");
        let _: FrameStats = w_app.step_frame().expect("settle mixed widget frame");
        let dl: &DisplayList = w_app.get_renderer().get_display_list();
        let region: Rect = Rect::new(0.0, 0.0, vp_w as f32, vp_h as f32);
        let overlaps: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_painted_text_overlaps(dl, region, 2.0, 2.0);
        assert!(
            overlaps.is_empty(),
            "mixed CJK+English+symbols widgets @{vp_w}x{vp_h}@2x reported painted text overlaps: {overlaps:?}"
        );
    }
    ReactiveRuntime::reset();
}

#[test]
fn showcase_deep_link_events_and_studio_preset_world_work_end_to_end() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform(PlatformKind::Headless, RenderMode::Software)
            .expect("create showcase app");
    let _: FrameStats = app.step_frame().expect("initial frame");
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
        "euv://settings".to_string(),
    )));
    let _: FrameStats = app.step_frame().expect("settings deep link frame");
    assert_eq!(state.get_route().get_untracked(), "/settings");
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
        "euv://".to_string(),
    )));
    let _: FrameStats = app.step_frame().expect("root deep link frame");
    assert_eq!(state.get_route().get_untracked(), "/");
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
        "euv://hot-update?url=https://devhub.vip/updates".to_string(),
    )));
    let _: FrameStats = app.step_frame().expect("hot-update deep link frame");
    app.dispatch_window_event(WindowEvent::System(SystemEvent::DeepLink(
        "euv://unknown-route-xyz".to_string(),
    )));
    let _: FrameStats = app.step_frame().expect("unknown deep link frame");
    let (_studio_world, studio_label): (World3D, String) =
        ShowcaseState::build_studio_preset_world(BlenderStudioPreset::default());
    assert!(!studio_label.is_empty());
    ReactiveRuntime::reset();
}

fn sample_rendered_bg_at(dl: &DisplayList, pt: Point) -> Color {
    let mut color: Color = Color::rgba(0, 0, 0, 255);
    let mut clips: Vec<Rect> = Vec::new();
    for cmd in dl.get_commands().iter() {
        match cmd {
            DrawCommand::Clear(clear_col) => {
                color = *clear_col;
            }
            DrawCommand::PushClip(clip_rect) => {
                let next_clip: Rect = if let Some(prev) = clips.last() {
                    prev.intersect(*clip_rect).unwrap_or_default()
                } else {
                    *clip_rect
                };
                clips.push(next_clip);
            }
            DrawCommand::PopClip => {
                let _: Option<Rect> = clips.pop();
            }
            DrawCommand::FillRoundedRect {
                rect,
                color: fill_col,
                ..
            } => {
                let inside_clip: bool = clips
                    .last()
                    .is_none_or(|c: &Rect| rect_contains_point(*c, pt.get_x(), pt.get_y()));
                if inside_clip && rect_contains_point(*rect, pt.get_x(), pt.get_y()) {
                    color = composite_over(*fill_col, color);
                }
            }
            _ => {}
        }
    }
    color
}

fn find_visible_a11y_bounds(app: &App, label: &str) -> Option<Rect> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let Some(a11y) = node.a11y_props_ref()
                    && a11y.get_label() == label
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 1.0
                    && bounds.get_height() > 1.0
                {
                    return Some(bounds);
                }
            }
            None
        },
        None,
    )
}

#[test]
fn pc_topbar_hover_and_click_never_tint_rendered_display_list_fill() {
    ReactiveRuntime::reset();
    for (width, height) in [(1280u32, 800u32), (800u32, 600u32)] {
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                PlatformKind::MacOs,
                RenderMode::Software,
                width,
                height,
                1.0,
                SafeAreaInsets::default(),
            )
            .expect("create macos showcase app");
        let _: bool = state.get_route().set("/settings".to_string());
        let _: FrameStats = settle_route_frames(&mut app);
        let wid: WindowId = app.get_window_state().get_id();
        let vp: Size = Size::new(width as f32, height as f32);
        let mut dl: DisplayList = DisplayList::default();
        let empty_pt: Point = Point::new((width as f32) * 0.5, 26.0);
        app.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
            },
            (),
        );
        let empty_idle: Color = sample_rendered_bg_at(&dl, empty_pt);
        let _: bool = Context::take_toggle_window_maximize_request();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(empty_pt.get_x(), empty_pt.get_y()),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("topbar hover");
        app.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
            },
            (),
        );
        assert_eq!(sample_rendered_bg_at(&dl, empty_pt), empty_idle);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::mouse(empty_pt.get_x(), empty_pt.get_y()),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("topbar press");
        app.get_scene().with_read(
            |tree: &SceneTree| {
                PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
            },
            (),
        );
        assert_eq!(sample_rendered_bg_at(&dl, empty_pt), empty_idle);
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::mouse(empty_pt.get_x(), empty_pt.get_y()),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("topbar up 1");
        if width >= 960 {
            app.dispatch_window_event(WindowEvent::PointerDown(
                wid,
                PointerEvent::mouse(empty_pt.get_x(), empty_pt.get_y()),
            ));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("topbar down 2");
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
                },
                (),
            );
            assert_eq!(sample_rendered_bg_at(&dl, empty_pt), empty_idle);
            app.dispatch_window_event(WindowEvent::PointerUp(
                wid,
                PointerEvent::mouse(empty_pt.get_x(), empty_pt.get_y()),
            ));
            assert!(Context::take_toggle_window_maximize_request());
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("topbar up 2");
        }
        let labels: [&str; 5] = [
            SHOWCASE_BRAND,
            BTN_SEARCH_A11Y,
            BTN_SCHEME_A11Y,
            BTN_MODE_A11Y,
            BTN_SETTINGS_A11Y,
        ];
        let mut checked_controls: usize = 0;
        for label in labels.iter() {
            let Some(bounds) = find_visible_a11y_bounds(&app, label) else {
                continue;
            };
            checked_controls += 1;
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            let sample_pt: Point = Point::new(bounds.get_x() + 2.0, bounds.get_y() + 2.0);
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(10.0, (height as f32) - 10.0),
            ));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("reset ptr");
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
                },
                (),
            );
            let idle_col: Color = sample_rendered_bg_at(&dl, sample_pt);
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("ctrl hover");
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
                },
                (),
            );
            assert_eq!(sample_rendered_bg_at(&dl, sample_pt), idle_col);
            app.dispatch_window_event(WindowEvent::PointerDown(wid, PointerEvent::mouse(cx, cy)));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("ctrl press");
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    PaintPass::build(tree, vp, 1.0, COLOR_WHITE, &mut dl);
                },
                (),
            );
            assert_eq!(sample_rendered_bg_at(&dl, sample_pt), idle_col);
            app.dispatch_window_event(WindowEvent::PointerUp(wid, PointerEvent::mouse(cx, cy)));
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("ctrl up");
            if *label == BTN_SEARCH_A11Y {
                assert!(state.get_cmd_palette_open().get_untracked());
                let _: bool = state.get_cmd_palette_open().set_if_changed(false);
                let _: FrameStats = settle_route_frames(&mut app);
            } else if *label == BTN_SCHEME_A11Y {
                app.dispatch_window_event(WindowEvent::PointerDown(
                    wid,
                    PointerEvent::mouse(10.0, (height as f32) - 10.0),
                ));
                app.dispatch_window_event(WindowEvent::PointerUp(
                    wid,
                    PointerEvent::mouse(10.0, (height as f32) - 10.0),
                ));
                let _: FrameStats = settle_route_frames(&mut app);
            }
        }
        assert!(checked_controls >= 3);
        ReactiveRuntime::reset();
    }
}
