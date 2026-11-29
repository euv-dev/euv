use super::*;

fn headless_app_with_safe_area(width: u32, height: u32, safe_area: SafeAreaInsets) -> App {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win).set_clear_color(COLOR_WHITE);
    let app: App = App::headless(cfg).unwrap();
    let _: bool = app.safe_area_signal().set_if_changed(safe_area);
    app
}

fn headless_app(width: u32, height: u32) -> App {
    headless_app_with_safe_area(width, height, SafeAreaInsets::default())
}

#[test]
fn rule1_edge_flush_inset_catches_flush_and_protruding_children_and_passes_inset_card() {
    let mut broken_flush: App = headless_app(640, 480);
    let _: NodeId = broken_flush.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .border(1.0, Color::hex(0xD4D4D8))
                .radius(12.0)
                .background(COLOR_WHITE),
        );
        let data_view_table: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Px(120.0))
                .border(1.0, Color::hex(0xA1A1AA))
                .radius(6.0)
                .background(Color::hex(0xFAFAFA)),
        );
        let cell: NodeId = ctx.text(
            "Series A: 120".to_string(),
            Style::default().font_size(14.0).color(Color::hex(0x18181B)),
        );
        ctx.append(data_view_table, cell);
        ctx.append(card, data_view_table);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = broken_flush.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let flush_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_flush, &cfg);
    assert!(flush_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    assert!(flush_report.assert_clean().is_err());
    let mut broken_protrude: App = headless_app(640, 480);
    let _: NodeId = broken_protrude.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(240.0))
                .height(Length::Px(160.0))
                .padding(Edges::all(12.0))
                .border(1.0, Color::hex(0xD4D4D8))
                .radius(12.0)
                .background(COLOR_WHITE),
        );
        let wide_panel: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(320.0))
                .height(Length::Px(80.0))
                .border(1.0, Color::hex(0xA1A1AA))
                .radius(6.0)
                .background(Color::hex(0xFAFAFA)),
        );
        ctx.append(card, wide_panel);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = broken_protrude.step_frame().unwrap();
    let protrude_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_protrude, &cfg);
    assert!(protrude_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    let mut clean_app: App = headless_app(640, 480);
    let _: NodeId = clean_app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let card: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Px(400.0))
                .padding(Edges::all(12.0))
                .border(1.0, Color::hex(0xD4D4D8))
                .radius(12.0)
                .background(COLOR_WHITE),
        );
        let data_view_table: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Px(120.0))
                .padding(Edges::all(8.0))
                .border(1.0, Color::hex(0xA1A1AA))
                .radius(8.0)
                .background(Color::hex(0xFAFAFA)),
        );
        let cell: NodeId = ctx.text(
            "Series A: 120".to_string(),
            Style::default().font_size(14.0).color(Color::hex(0x18181B)),
        );
        ctx.append(data_view_table, cell);
        ctx.append(card, data_view_table);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = clean_app.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean_app, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule2_clipped_overflow_catches_non_scroll_hidden_overflow_and_allows_scroll_view() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .background(COLOR_WHITE),
        );
        let clipped_box: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(160.0))
                .height(Length::Px(60.0))
                .overflow(Overflow::Hidden)
                .background(Color::hex(0xF4F4F5)),
        );
        let wide_btn: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(260.0))
                .height(Length::Px(36.0))
                .background(Color::hex(0x18181B))
                .cursor(CursorIcon::Pointer),
        );
        ctx.append(clipped_box, wide_btn);
        ctx.append(root, clipped_box);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &cfg);
    assert!(broken_report.has_rule(UiAnomalyRule::ClippedOrOverflowingContent));
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let hidden_ok: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(240.0))
                .height(Length::Px(60.0))
                .padding(Edges::all(8.0))
                .overflow(Overflow::Hidden)
                .background(Color::hex(0xF4F4F5)),
        );
        let fit_btn: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(140.0))
                .height(Length::Px(32.0))
                .background(Color::hex(0x18181B))
                .cursor(CursorIcon::Pointer),
        );
        ctx.append(hidden_ok, fit_btn);
        let scroller: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Px(240.0))
                .height(Length::Px(100.0))
                .gap(8.0)
                .background(Color::hex(0xFAFAFA)),
        );
        for idx in 0..8 {
            let row: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Px(200.0))
                    .height(Length::Px(32.0))
                    .background(Color::hex(0xE4E4E7)),
            );
            let lbl: NodeId = ctx.text(
                format!("Item {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(row, lbl);
            ctx.append(scroller, row);
        }
        ctx.append(root, hidden_ok);
        ctx.append(root, scroller);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::ClippedOrOverflowingContent));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule3_safe_area_collision_catches_top_and_bottom_scroll_traps_and_passes_padded_layout() {
    let ios_safe: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let mut broken_top: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = broken_top.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(8.0))
                .background(COLOR_WHITE),
        );
        let title: NodeId = ctx.text(
            "Colliding Header".to_string(),
            Style::default().font_size(16.0).color(Color::hex(0x18181B)),
        );
        ctx.append(root, title);
        root
    });
    let _: FrameStats = broken_top.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let top_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_top, &cfg);
    assert!(top_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    let mut broken_bottom: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = broken_bottom.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::new(56.0, 16.0, 0.0, 16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        for idx in 0..22 {
            let item: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Percent(100.0))
                    .height(Length::Px(44.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .background(Color::hex(0xF4F4F5))
                    .cursor(CursorIcon::Pointer),
            );
            let lbl: NodeId = ctx.text(
                format!("Row {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(item, lbl);
            ctx.append(root, item);
        }
        root
    });
    let _: FrameStats = broken_bottom.step_frame().unwrap();
    let bottom_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_bottom, &cfg);
    assert!(bottom_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    let mut clean: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::new(56.0, 16.0, 44.0, 16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        for idx in 0..22 {
            let item: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Percent(100.0))
                    .height(Length::Px(44.0))
                    .padding(Edges::symmetric(8.0, 12.0))
                    .background(Color::hex(0xF4F4F5))
                    .cursor(CursorIcon::Pointer),
            );
            let lbl: NodeId = ctx.text(
                format!("Safe Row {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(item, lbl);
            ctx.append(root, item);
        }
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule4_sibling_overlap_catches_in_flow_overlap_and_exempts_absolute_overlay() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let btn_a: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(120.0))
                .height(Length::Px(36.0))
                .background(Color::hex(0x18181B))
                .cursor(CursorIcon::Pointer),
        );
        let btn_b: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(120.0))
                .height(Length::Px(36.0))
                .margin(Edges::new(0.0, 0.0, 0.0, -24.0))
                .background(Color::hex(0x2563EB))
                .cursor(CursorIcon::Pointer),
        );
        ctx.append(root, btn_a);
        ctx.append(root, btn_b);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &cfg);
    assert!(broken_report.has_rule(UiAnomalyRule::SiblingOverlap));
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let btn_a: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(120.0))
                .height(Length::Px(36.0))
                .background(Color::hex(0x18181B))
                .cursor(CursorIcon::Pointer),
        );
        let btn_b: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(120.0))
                .height(Length::Px(36.0))
                .background(Color::hex(0x2563EB))
                .cursor(CursorIcon::Pointer),
        );
        let abs_badge: NodeId = ctx.view(
            Style::default()
                .position(Position::Absolute)
                .inset(Some(16.0), None, None, Some(128.0))
                .width(Length::Px(18.0))
                .height(Length::Px(18.0))
                .radius(9.0)
                .background(Color::hex(0xDC2626)),
        );
        ctx.append(root, btn_a);
        ctx.append(root, btn_b);
        ctx.append(root, abs_badge);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::SiblingOverlap));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule5_contrast_floor_composites_semi_transparent_ancestors_and_enforces_wcag_levels() {
    let bw_ratio: f32 = UiAnomalyAuditor::wcag_contrast_ratio(COLOR_BLACK, COLOR_WHITE);
    assert!((bw_ratio - 21.0).abs() < 0.05);
    let same_ratio: f32 = UiAnomalyAuditor::wcag_contrast_ratio(COLOR_WHITE, COLOR_WHITE);
    assert!((same_ratio - 1.0).abs() < 0.01);
    let mut broken_error: App = headless_app(640, 480);
    let _: NodeId = broken_error.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let overlay: NodeId = ctx.view(
            Style::default()
                .column()
                .padding(Edges::all(12.0))
                .background(Color::new(0, 0, 0, 128)),
        );
        let unreadable: NodeId = ctx.text(
            "Low Contrast Over Alpha Surface".to_string(),
            Style::default().font_size(14.0).color(Color::hex(0x7F7F7F)),
        );
        ctx.append(overlay, unreadable);
        ctx.append(root, overlay);
        root
    });
    let _: FrameStats = broken_error.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let err_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_error, &cfg);
    assert!(err_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert!(err_report.get_error_count() >= 1);
    assert!(err_report.assert_clean().is_err());
    let mut warn_only: App = headless_app(640, 480);
    let _: NodeId = warn_only.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let mid_gray: NodeId = ctx.text(
            "Medium Gray Body Copy".to_string(),
            Style::default().font_size(14.0).color(Color::hex(0x808080)),
        );
        ctx.append(root, mid_gray);
        root
    });
    let _: FrameStats = warn_only.step_frame().unwrap();
    let warn_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&warn_only, &cfg);
    assert!(warn_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert_eq!(warn_report.get_error_count(), 0);
    assert_eq!(warn_report.get_warning_count(), 1);
    assert!(warn_report.assert_clean().is_ok());
    assert!(warn_report.assert_strictly_clean().is_err());
    let strict_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
    assert!(warn_report.assert_clean_for(&strict_cfg).is_err());
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let dark_card: NodeId = ctx.view(
            Style::default()
                .column()
                .padding(Edges::all(12.0))
                .background(Color::new(15, 23, 42, 230)),
        );
        let crisp_light: NodeId = ctx.text(
            "Crisp White On Dark Card".to_string(),
            Style::default().font_size(14.0).color(COLOR_WHITE),
        );
        ctx.append(dark_card, crisp_light);
        ctx.append(root, dark_card);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule6_sibling_control_height_parity_catches_uneven_toolbar_and_passes_uniform_bar() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let toolbar: NodeId = ctx.view(
            Style::default()
                .row()
                .align(AlignItems::Center)
                .gap(8.0)
                .background(Color::hex(0xF4F4F5))
                .padding(Edges::all(8.0)),
        );
        let heights: [f32; 3] = [32.0, 32.0, 44.0];
        for (idx, h) in heights.iter().enumerate() {
            let btn: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Px(80.0))
                    .height(Length::Px(*h))
                    .background(Color::hex(0x18181B))
                    .radius(6.0)
                    .cursor(CursorIcon::Pointer),
            );
            ctx.set_a11y(
                btn,
                A11yProps::new(A11yRole::Button, format!("Action {idx}")),
            );
            ctx.append(toolbar, btn);
        }
        ctx.append(root, toolbar);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &cfg);
    assert!(broken_report.has_rule(UiAnomalyRule::SiblingControlHeightParity));
    assert_eq!(
        broken_report
            .findings_for_rule(UiAnomalyRule::SiblingControlHeightParity)
            .len(),
        1
    );
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let toolbar: NodeId = ctx.view(
            Style::default()
                .row()
                .align(AlignItems::Center)
                .gap(8.0)
                .background(Color::hex(0xF4F4F5))
                .padding(Edges::all(8.0)),
        );
        let heights: [f32; 3] = [32.0, 32.0, 33.0];
        for (idx, h) in heights.iter().enumerate() {
            let btn: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Px(80.0))
                    .height(Length::Px(*h))
                    .background(Color::hex(0x18181B))
                    .radius(6.0)
                    .cursor(CursorIcon::Pointer),
            );
            ctx.set_a11y(
                btn,
                A11yProps::new(A11yRole::Button, format!("Action {idx}")),
            );
            ctx.append(toolbar, btn);
        }
        ctx.append(root, toolbar);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::SiblingControlHeightParity));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule7_scroll_trap_static_and_active_behavioral_chaining_probe() {
    let mut trapped_app: App = headless_app(640, 400);
    let trapped_ids: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::new(RefCell::new(None));
    let trapped_ids_m: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::clone(&trapped_ids);
    let _: NodeId = trapped_app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let trap_barrier: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .stop_scroll_propagation(true),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Px(140.0))
                .padding(Edges::all(8.0))
                .gap(8.0)
                .background(Color::hex(0xF4F4F5))
                .stop_scroll_propagation(true),
        );
        for idx in 0..8 {
            let r: NodeId = ctx.text(
                format!("Inner Line {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(inner, r);
        }
        ctx.append(trap_barrier, inner);
        ctx.append(outer, trap_barrier);
        for idx in 0..16 {
            let block: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Percent(100.0))
                    .height(Length::Px(48.0))
                    .background(Color::hex(0xE4E4E7)),
            );
            let lbl: NodeId = ctx.text(
                format!("Outer Block {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(block, lbl);
            ctx.append(outer, block);
        }
        *trapped_ids_m.borrow_mut() = Some((inner, outer));
        outer
    });
    let _: FrameStats = trapped_app.step_frame().unwrap();
    let (trapped_inner, trapped_outer): (NodeId, NodeId) = trapped_ids.borrow().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let static_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&trapped_app, &cfg);
    assert!(static_report.has_rule(UiAnomalyRule::ScrollTrapWithoutChaining));
    let mut trapped_auto: UiAutomator<'_> = UiAutomator::new(&mut trapped_app);
    let active_trapped: Vec<UiAnomalyFinding> = trapped_auto
        .audit_scroll_chaining(trapped_inner, trapped_outer)
        .unwrap();
    assert!(!active_trapped.is_empty());
    assert_eq!(
        active_trapped[0].get_rule(),
        UiAnomalyRule::ScrollTrapWithoutChaining
    );
    let mut clean_app: App = headless_app(640, 400);
    let clean_ids: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::new(RefCell::new(None));
    let clean_ids_m: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::clone(&clean_ids);
    let _: NodeId = clean_app.mount(move || {
        let mut ctx: Context = current_context();
        let outer: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(16.0))
                .gap(12.0)
                .background(COLOR_WHITE),
        );
        let inner: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Px(140.0))
                .padding(Edges::all(8.0))
                .gap(8.0)
                .background(Color::hex(0xF4F4F5)),
        );
        for idx in 0..8 {
            let r: NodeId = ctx.text(
                format!("Chained Line {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(inner, r);
        }
        ctx.append(outer, inner);
        for idx in 0..16 {
            let block: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Percent(100.0))
                    .height(Length::Px(48.0))
                    .background(Color::hex(0xE4E4E7)),
            );
            let lbl: NodeId = ctx.text(
                format!("Page Block {}", idx),
                Style::default().font_size(14.0).color(Color::hex(0x18181B)),
            );
            ctx.append(block, lbl);
            ctx.append(outer, block);
        }
        let modal_portal: NodeId = ctx.portal(
            Style::default()
                .display(Display::None)
                .width(Length::Px(200.0))
                .height(Length::Px(120.0)),
        );
        let modal_scroll: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .stop_scroll_propagation(true),
        );
        ctx.append(modal_portal, modal_scroll);
        ctx.append(outer, modal_portal);
        *clean_ids_m.borrow_mut() = Some((inner, outer));
        outer
    });
    let _: FrameStats = clean_app.step_frame().unwrap();
    let (clean_inner, clean_outer): (NodeId, NodeId) = clean_ids.borrow().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean_app, &cfg);
    assert!(!clean_report.has_rule(UiAnomalyRule::ScrollTrapWithoutChaining));
    let mut clean_auto: UiAutomator<'_> = UiAutomator::new(&mut clean_app);
    let active_clean: Vec<UiAnomalyFinding> = clean_auto
        .audit_scroll_chaining(clean_inner, clean_outer)
        .unwrap();
    assert!(active_clean.is_empty());
}

#[test]
fn rule8_reactive_render_coherency_catches_stale_click_and_passes_repainting_button() {
    let mut stale_app: App = headless_app(480, 320);
    let _: NodeId = stale_app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(24.0))
                .background(COLOR_WHITE),
        );
        let stale_btn: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(160.0))
                .height(Length::Px(40.0))
                .padding(Edges::symmetric(8.0, 14.0))
                .background(Color::hex(0x18181B))
                .radius(8.0)
                .cursor(CursorIcon::Pointer),
        );
        let lbl: NodeId = ctx.text(
            "Stale Button".to_string(),
            Style::default().font_size(14.0).color(COLOR_WHITE),
        );
        ctx.append(stale_btn, lbl);
        ctx.set_a11y(
            stale_btn,
            A11yProps::new(A11yRole::Button, "Stale Button".to_string()),
        );
        ctx.on_click(stale_btn, |_: &UiEvent| {});
        ctx.append(root, stale_btn);
        root
    });
    let _: FrameStats = stale_app.step_frame().unwrap();
    let mut stale_auto: UiAutomator<'_> = UiAutomator::new(&mut stale_app);
    let stale_findings: Vec<UiAnomalyFinding> = stale_auto
        .audit_selector_click_repaints(&UiSelector::a11y_label("Stale Button"))
        .unwrap();
    assert_eq!(stale_findings.len(), 1);
    assert_eq!(
        stale_findings[0].get_rule(),
        UiAnomalyRule::ReactiveRenderCoherency
    );
    let mut reactive_app: App = headless_app(480, 320);
    let toggled: Signal<bool> = Signal::new(false);
    let t_click: Signal<bool> = toggled;
    let t_style: Signal<bool> = toggled;
    let _: NodeId = reactive_app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(24.0))
                .background(COLOR_WHITE),
        );
        let live_btn: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Px(160.0))
                .height(Length::Px(40.0))
                .padding(Edges::symmetric(8.0, 14.0))
                .background(Color::hex(0x18181B))
                .radius(8.0)
                .cursor(CursorIcon::Pointer),
        );
        let lbl: NodeId = ctx.text(
            "Toggle Paint".to_string(),
            Style::default().font_size(14.0).color(COLOR_WHITE),
        );
        ctx.append(live_btn, lbl);
        ctx.set_a11y(
            live_btn,
            A11yProps::new(A11yRole::Button, "Toggle Paint".to_string()),
        );
        ctx.on_click(live_btn, move |_: &UiEvent| {
            let _: bool = t_click.update(|v: &mut bool| *v = !*v);
        });
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            scene_h.bind_style(live_btn, move || {
                let bg: Color = if t_style.get() {
                    Color::hex(0x16A34A)
                } else {
                    Color::hex(0x18181B)
                };
                Style::default()
                    .row()
                    .width(Length::Px(160.0))
                    .height(Length::Px(40.0))
                    .padding(Edges::symmetric(8.0, 14.0))
                    .background(bg)
                    .radius(8.0)
                    .cursor(CursorIcon::Pointer)
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(live_btn, scope);
            },
            (),
        );
        ctx.append(root, live_btn);
        root
    });
    let _: FrameStats = reactive_app.step_frame().unwrap();
    let mut reactive_auto: UiAutomator<'_> = UiAutomator::new(&mut reactive_app);
    let live_findings: Vec<UiAnomalyFinding> = reactive_auto
        .audit_selector_click_repaints(&UiSelector::a11y_label("Toggle Paint"))
        .unwrap();
    assert!(live_findings.is_empty());
}

#[test]
fn rule9_display_list_z_order_catches_occluded_text_and_passes_layered_chart() {
    let region: Rect = Rect::new(0.0, 0.0, 400.0, 260.0);
    let mut broken_dl: DisplayList = DisplayList::default();
    broken_dl.reset(Size::new(400.0, 260.0), 1.0);
    broken_dl.push(DrawCommand::Clear(COLOR_WHITE));
    let mut axis_style: TextStyle = TextStyle::default();
    axis_style.set_color(Color::hex(0x18181B));
    broken_dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 60.0, 42.0, 18.0),
        text: "100".to_string(),
        style: axis_style,
    });
    broken_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 40.0, 90.0, 140.0),
        color: Color::hex(0x2563EB),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    let broken_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&broken_dl, region);
    assert_eq!(broken_findings.len(), 1);
    assert_eq!(
        broken_findings[0].get_rule(),
        UiAnomalyRule::DisplayListZOrder
    );
    let mut clean_dl: DisplayList = DisplayList::default();
    clean_dl.reset(Size::new(400.0, 260.0), 1.0);
    clean_dl.push(DrawCommand::Clear(COLOR_WHITE));
    clean_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(8.0, 40.0, 90.0, 140.0),
        color: Color::hex(0x2563EB),
        radius: CornerRadius::all(4.0),
        border: Border::default(),
    });
    clean_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 56.0, 260.0),
        color: COLOR_WHITE,
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    clean_dl.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 60.0, 42.0, 18.0),
        text: "100".to_string(),
        style: axis_style,
    });
    clean_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 400.0, 260.0),
        color: Color::new(37, 99, 235, 32),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    let clean_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&clean_dl, region);
    assert!(clean_findings.is_empty());
}

#[test]
fn automator_unified_audit_and_json_serialization_on_canonical_dashboard() {
    let mut app: App = headless_app(800, 600);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .gap(16.0)
                .background(COLOR_WHITE),
        );
        let header: NodeId = ctx.view(
            Style::default()
                .row()
                .align(AlignItems::Center)
                .gap(8.0)
                .width(Length::Percent(100.0)),
        );
        let btn_a: NodeId = ctx.view(
            Style::default()
                .row()
                .height(Length::Px(32.0))
                .padding(Edges::symmetric(0.0, 12.0))
                .align(AlignItems::Center)
                .background(Color::hex(0x18181B))
                .radius(6.0)
                .cursor(CursorIcon::Pointer),
        );
        let lbl_a: NodeId = ctx.text(
            "Chart".to_string(),
            Style::default().font_size(13.0).color(COLOR_WHITE),
        );
        ctx.append(btn_a, lbl_a);
        ctx.set_a11y(btn_a, A11yProps::new(A11yRole::Button, "Chart".to_string()));
        let btn_b: NodeId = ctx.view(
            Style::default()
                .row()
                .height(Length::Px(32.0))
                .padding(Edges::symmetric(0.0, 12.0))
                .align(AlignItems::Center)
                .background(Color::hex(0x27272A))
                .radius(6.0)
                .cursor(CursorIcon::Pointer),
        );
        let lbl_b: NodeId = ctx.text(
            "Data".to_string(),
            Style::default().font_size(13.0).color(COLOR_WHITE),
        );
        ctx.append(btn_b, lbl_b);
        ctx.set_a11y(btn_b, A11yProps::new(A11yRole::Button, "Data".to_string()));
        ctx.append(header, btn_a);
        ctx.append(header, btn_b);
        let card: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .gap(10.0)
                .border(1.0, Color::hex(0xD4D4D8))
                .radius(12.0)
                .overflow(Overflow::Hidden)
                .background(COLOR_WHITE),
        );
        let table: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(10.0))
                .border(1.0, Color::hex(0xE4E4E7))
                .radius(8.0)
                .background(Color::hex(0xFAFAFA)),
        );
        let row_txt: NodeId = ctx.text(
            "Q1 Revenue: $128,400".to_string(),
            Style::default()
                .width(Length::Percent(100.0))
                .font_size(14.0)
                .color(Color::hex(0x18181B)),
        );
        ctx.append(table, row_txt);
        ctx.append(card, table);
        ctx.append(root, header);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
    let report: UiAnomalyReport = auto.audit_ui_anomalies(&cfg);
    assert!(report.is_strictly_clean(), "{}", report);
    assert!(auto.assert_no_ui_anomalies(&cfg).is_ok());
    let json_text: String = report.to_json().unwrap();
    let roundtrip: UiAnomalyReport = from_str(&json_text).unwrap();
    assert_eq!(roundtrip, report);
    assert!(report.get_nodes_scanned() >= 8);
}

#[test]
fn standalone_scene_tree_audit_and_portal_z_order_isolation_produce_zero_false_positives() {
    let mut app: App = headless_app(640, 480);
    let target_text: Rc<RefCell<Option<NodeId>>> = Rc::new(RefCell::new(None));
    let target_text_m: Rc<RefCell<Option<NodeId>>> = Rc::clone(&target_text);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .padding(Edges::all(20.0))
                .background(COLOR_WHITE),
        );
        let semi_card: NodeId = ctx.view(
            Style::default()
                .column()
                .padding(Edges::all(12.0))
                .background(Color::new(0, 0, 0, 128)),
        );
        let inner_txt: NodeId = ctx.text(
            "Backdrop Layer Text".to_string(),
            Style::default().font_size(14.0).color(COLOR_WHITE),
        );
        ctx.append(semi_card, inner_txt);
        ctx.append(root, semi_card);
        let portal: NodeId = ctx.portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .padding(Edges::all(24.0))
                .background(Color::hex(0x18181B)),
        );
        let modal_lbl: NodeId = ctx.text(
            "Top Layer Modal".to_string(),
            Style::default().font_size(16.0).color(COLOR_WHITE),
        );
        ctx.append(portal, modal_lbl);
        ctx.append(root, portal);
        *target_text_m.borrow_mut() = Some(inner_txt);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let txt_id: NodeId = target_text.borrow().unwrap();
    let eff_bg: Color = app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::effective_background_color(tree, txt_id, COLOR_WHITE),
        COLOR_WHITE,
    );
    assert!(eff_bg.get_r() < 140 && eff_bg.get_r() > 115);
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let app_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(!app_report.has_rule(UiAnomalyRule::DisplayListZOrder));
    assert!(app_report.assert_clean().is_ok());
    let standalone: UiAnomalyReport = app.get_scene().with_read(
        |tree: &SceneTree| {
            UiAnomalyAuditor::audit_scene_tree(
                tree,
                Size::new(640.0, 480.0),
                SafeAreaInsets::default(),
                COLOR_WHITE,
                &cfg,
            )
        },
        UiAnomalyReport::from_findings(0, 0, Size::default(), 0, Vec::new()),
    );
    assert!(standalone.is_clean());
    assert!(standalone.get_nodes_scanned() >= 5);
}

#[test]
fn rule9_display_list_z_order_catches_circle_and_gradient_occluders() {
    let region: Rect = Rect::new(0.0, 0.0, 320.0, 200.0);
    let mut dl: DisplayList = DisplayList::default();
    dl.reset(Size::new(320.0, 200.0), 1.0);
    let mut text_style: TextStyle = TextStyle::default();
    text_style.set_color(Color::hex(0x18181B));
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 20.0, 60.0, 18.0),
        text: "Axis A".to_string(),
        style: text_style,
    });
    dl.push(DrawCommand::Circle {
        center: Point::new(40.0, 28.0),
        radius: 16.0,
        color: Color::hex(0xEF4444),
    });
    dl.push(DrawCommand::TextRun {
        rect: Rect::new(140.0, 60.0, 70.0, 18.0),
        text: "Axis B".to_string(),
        style: text_style,
    });
    dl.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(130.0, 50.0, 90.0, 40.0),
        gradient: LinearGradient::new(90.0, Color::hex(0x2563EB), Color::hex(0x3B82F6)),
        radius: CornerRadius::default(),
    });
    let findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&dl, region);
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|f: &UiAnomalyFinding| f.get_rule() == UiAnomalyRule::DisplayListZOrder)
    );
}
