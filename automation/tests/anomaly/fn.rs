use super::*;

#[test]
fn ui_anomaly_rule_count_matches_all_rules() {
    assert_eq!(UI_ANOMALY_RULE_COUNT, UiAnomalyRule::ALL.len());
}

fn headless_app_with_safe_area(width: u32, height: u32, safe_area: SafeAreaInsets) -> App {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(width, height)
        .set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win).set_clear_color(COLOR_WHITE);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let app: App = App::new(config_spec).unwrap();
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(400.0))
            Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            Paint::Radius(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let data_view_table: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(120.0))
            Paint::Border(Border::new(1.0, Color::hex(0xA1A1AA)))
            Paint::Radius(Length::Number(6.0))
            Paint::Background(Color::hex(0xFAFAFA))
        });
        let cell: NodeId = ctx.text(
            "Series A: 120".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(data_view_table, cell);
        ctx.append(card, data_view_table);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = broken_flush.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let flush_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_flush, &config_spec);
    assert!(flush_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    assert!(flush_report.assert_clean().is_err());
    let mut broken_protrude: App = headless_app(640, 480);
    let _: NodeId = broken_protrude.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(240.0))
            Height::Size(Length::Number(160.0))
            Space::Padding(Edges::all(12.0))
            Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            Paint::Radius(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let wide_panel: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(80.0))
            Paint::Border(Border::new(1.0, Color::hex(0xA1A1AA)))
            Paint::Radius(Length::Number(6.0))
            Paint::Background(Color::hex(0xFAFAFA))
        });
        ctx.append(card, wide_panel);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = broken_protrude.step_frame().unwrap();
    let protrude_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&broken_protrude, &config_spec);
    assert!(protrude_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    let mut clean_app: App = headless_app(640, 480);
    let _: NodeId = clean_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(400.0))
            Space::Padding(Edges::all(12.0))
            Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            Paint::Radius(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let data_view_table: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(120.0))
            Space::Padding(Edges::all(8.0))
            Paint::Border(Border::new(1.0, Color::hex(0xA1A1AA)))
            Paint::Radius(Length::Number(8.0))
            Paint::Background(Color::hex(0xFAFAFA))
        });
        let cell: NodeId = ctx.text(
            "Series A: 120".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(data_view_table, cell);
        ctx.append(card, data_view_table);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = clean_app.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean_app, &config_spec);
    assert!(!clean_report.has_rule(UiAnomalyRule::EdgeFlushInset));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule2_clipped_overflow_catches_non_scroll_hidden_overflow_and_allows_scroll_view() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Paint::Background(COLOR_WHITE)
        });
        let clipped_box: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(160.0))
            Height::Size(Length::Number(60.0))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(Color::hex(0xF4F4F5))
        });
        let wide_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(260.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.append(clipped_box, wide_btn);
        ctx.append(root, clipped_box);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &config_spec);
    assert!(broken_report.has_rule(UiAnomalyRule::ClippedOrOverflowingContent));
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let hidden_ok: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(240.0))
            Height::Size(Length::Number(60.0))
            Space::Padding(Edges::all(8.0))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(Color::hex(0xF4F4F5))
        });
        let fit_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(140.0))
            Height::Size(Length::Number(32.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.append(hidden_ok, fit_btn);
        let scroller: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(240.0))
            Height::Size(Length::Number(100.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(Color::hex(0xFAFAFA))
        });
        for idx in 0..8 {
            let row: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(200.0))
                Height::Size(Length::Number(32.0))
                Paint::Background(Color::hex(0xE4E4E7))
            });
            let node_id: NodeId = ctx.text(
                format!("Item {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(row, node_id);
            ctx.append(scroller, row);
        }
        ctx.append(root, hidden_ok);
        ctx.append(root, scroller);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &config_spec);
    assert!(!clean_report.has_rule(UiAnomalyRule::ClippedOrOverflowingContent));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule3_safe_area_collision_catches_top_and_bottom_scroll_traps_and_passes_padded_layout() {
    let ios_safe: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let mut broken_top: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = broken_top.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(8.0))
            Paint::Background(COLOR_WHITE)
        });
        let title: NodeId = ctx.text(
            "Colliding Header".to_string(),
            style! {
                Text::Size(Length::Number(16.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(root, title);
        root
    });
    let _: FrameStats = broken_top.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let top_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_top, &config_spec);
    assert!(top_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    let mut broken_bottom: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = broken_bottom.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(56.0, 16.0, 0.0, 16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        for idx in 0..22 {
            let item: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(44.0))
                Space::Padding(Edges::symmetric(8.0, 12.0))
                Paint::Background(Color::hex(0xF4F4F5))
                Interact::Cursor(CursorIcon::Pointer)
            });
            let node_id: NodeId = ctx.text(
                format!("Row {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(item, node_id);
            ctx.append(root, item);
        }
        root
    });
    let _: FrameStats = broken_bottom.step_frame().unwrap();
    let bottom_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_bottom, &config_spec);
    assert!(bottom_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    let mut clean: App = headless_app_with_safe_area(390, 844, ios_safe);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::new(56.0, 16.0, 44.0, 16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        for idx in 0..22 {
            let item: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(44.0))
                Space::Padding(Edges::symmetric(8.0, 12.0))
                Paint::Background(Color::hex(0xF4F4F5))
                Interact::Cursor(CursorIcon::Pointer)
            });
            let target_node_id: NodeId = ctx.text(
                format!("Safe Row {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(item, target_node_id);
            ctx.append(root, item);
        }
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &config_spec);
    assert!(!clean_report.has_rule(UiAnomalyRule::SafeAreaCollision));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule4_sibling_overlap_catches_in_flow_overlap_and_exempts_absolute_overlay() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let btn_a: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let btn_b: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(36.0))
            Space::Margin(Edges::new(0.0, 0.0, 0.0, -24.0))
            Paint::Background(Color::hex(0x2563EB))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.append(root, btn_a);
        ctx.append(root, btn_b);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &config_spec);
    assert!(broken_report.has_rule(UiAnomalyRule::SiblingOverlap));
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let btn_a: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::hex(0x18181B))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let btn_b: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(120.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::hex(0x2563EB))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let abs_badge: NodeId = ctx.view(style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(16.0), None, None, Some(128.0)))
            Width::Size(Length::Number(18.0))
            Height::Size(Length::Number(18.0))
            Paint::Radius(Length::Number(9.0))
            Paint::Background(Color::hex(0xDC2626))
        });
        ctx.append(root, btn_a);
        ctx.append(root, btn_b);
        ctx.append(root, abs_badge);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &config_spec);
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let overlay: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(12.0))
            Paint::Background(Color::new(0, 0, 0, 128))
        });
        let unreadable: NodeId = ctx.text(
            "Low Contrast Over Alpha Surface".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x7F7F7F))
            },
        );
        ctx.append(overlay, unreadable);
        ctx.append(root, overlay);
        root
    });
    let _: FrameStats = broken_error.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let err_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken_error, &config_spec);
    assert!(err_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert!(err_report.get_error_count() >= 1);
    assert!(err_report.assert_clean().is_err());
    let mut warn_only: App = headless_app(640, 480);
    let _: NodeId = warn_only.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let mid_gray: NodeId = ctx.text(
            "Medium Gray Body Copy".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x808080))
            },
        );
        ctx.append(root, mid_gray);
        root
    });
    let _: FrameStats = warn_only.step_frame().unwrap();
    let warn_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&warn_only, &config_spec);
    assert!(warn_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert_eq!(warn_report.get_error_count(), 0);
    assert_eq!(warn_report.get_warning_count(), 1);
    assert!(warn_report.assert_clean().is_ok());
    assert!(warn_report.assert_strictly_clean().is_err());
    let strict_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
    assert!(warn_report.assert_clean_for(&strict_cfg).is_err());
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let dark_card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(12.0))
            Paint::Background(Color::new(15, 23, 42, 230))
        });
        let crisp_light: NodeId = ctx.text(
            "Crisp White On Dark Card".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(dark_card, crisp_light);
        ctx.append(root, dark_card);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &config_spec);
    assert!(!clean_report.has_rule(UiAnomalyRule::ContrastFloor));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule6_sibling_control_height_parity_catches_uneven_toolbar_and_passes_uniform_bar() {
    let mut broken: App = headless_app(640, 480);
    let _: NodeId = broken.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let toolbar: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(8.0))
            Paint::Background(Color::hex(0xF4F4F5))
            Space::Padding(Edges::all(8.0))
        });
        let heights: [f32; 3] = [32.0, 32.0, 44.0];
        for (idx, height_val) in heights.iter().enumerate() {
            let node_id: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(80.0))
                Height::Size(Length::Number(*height_val))
                Paint::Background(Color::hex(0x18181B))
                Paint::Radius(Length::Number(6.0))
                Interact::Cursor(CursorIcon::Pointer)
            });
            ctx.set_a11y(
                node_id,
                A11yProps::new(A11yRole::Button, format!("Action {idx}")),
            );
            ctx.append(toolbar, node_id);
        }
        ctx.append(root, toolbar);
        root
    });
    let _: FrameStats = broken.step_frame().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let broken_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&broken, &config_spec);
    assert!(broken_report.has_rule(UiAnomalyRule::SiblingControlHeightParity));
    assert_eq!(
        broken_report
            .findings_for_rule(UiAnomalyRule::SiblingControlHeightParity)
            .len(),
        1
    );
    let mut clean: App = headless_app(640, 480);
    let _: NodeId = clean.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let toolbar: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(8.0))
            Paint::Background(Color::hex(0xF4F4F5))
            Space::Padding(Edges::all(8.0))
        });
        let heights: [f32; 3] = [32.0, 32.0, 33.0];
        for (idx, span_height) in heights.iter().enumerate() {
            let target_node_id: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(80.0))
                Height::Size(Length::Number(*span_height))
                Paint::Background(Color::hex(0x18181B))
                Paint::Radius(Length::Number(6.0))
                Interact::Cursor(CursorIcon::Pointer)
            });
            ctx.set_a11y(
                target_node_id,
                A11yProps::new(A11yRole::Button, format!("Action {idx}")),
            );
            ctx.append(toolbar, target_node_id);
        }
        ctx.append(root, toolbar);
        root
    });
    let _: FrameStats = clean.step_frame().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean, &config_spec);
    assert!(!clean_report.has_rule(UiAnomalyRule::SiblingControlHeightParity));
    assert!(clean_report.assert_strictly_clean().is_ok());
}

#[test]
fn rule7_scroll_trap_static_and_active_behavioral_chaining_probe() {
    let mut trapped_app: App = headless_app(640, 400);
    let trapped_ids: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::new(RefCell::new(None));
    let trapped_ids_m: Rc<RefCell<Option<(NodeId, NodeId)>>> = Rc::clone(&trapped_ids);
    let _: NodeId = trapped_app.mount(move || {
        let mut ctx: Context = Context::current();
        let outer: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let trap_barrier: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Interact::StopScroll(Toggle::On)
        });
        let inner: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(140.0))
            Space::Padding(Edges::all(8.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(Color::hex(0xF4F4F5))
            Interact::StopScroll(Toggle::On)
        });
        for idx in 0..8 {
            let node_id: NodeId = ctx.text(
                format!("Inner Line {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(inner, node_id);
        }
        ctx.append(trap_barrier, inner);
        ctx.append(outer, trap_barrier);
        for idx in 0..16 {
            let block: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(48.0))
                Paint::Background(Color::hex(0xE4E4E7))
            });
            let target_node_id: NodeId = ctx.text(
                format!("Outer Block {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(block, target_node_id);
            ctx.append(outer, block);
        }
        *trapped_ids_m.borrow_mut() = Some((inner, outer));
        outer
    });
    let _: FrameStats = trapped_app.step_frame().unwrap();
    let (trapped_inner, trapped_outer): (NodeId, NodeId) = trapped_ids.borrow().unwrap();
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let static_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&trapped_app, &config_spec);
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
        let mut ctx: Context = Context::current();
        let outer: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let inner: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(140.0))
            Space::Padding(Edges::all(8.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(Color::hex(0xF4F4F5))
        });
        for idx in 0..8 {
            let element_id: NodeId = ctx.text(
                format!("Chained Line {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(inner, element_id);
        }
        ctx.append(outer, inner);
        for idx in 0..16 {
            let block: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(48.0))
                Paint::Background(Color::hex(0xE4E4E7))
            });
            let label_text: NodeId = ctx.text(
                format!("Page Block {}", idx),
                style! {
                    Text::Size(Length::Number(14.0))
                    Text::Color(Color::hex(0x18181B))
                },
            );
            ctx.append(block, label_text);
            ctx.append(outer, block);
        }
        let modal_portal: NodeId = ctx.portal(style! {
            Layout::Display(Display::None)
            Width::Size(Length::Number(200.0))
            Height::Size(Length::Number(120.0))
        });
        let modal_scroll: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Interact::StopScroll(Toggle::On)
        });
        ctx.append(modal_portal, modal_scroll);
        ctx.append(outer, modal_portal);
        *clean_ids_m.borrow_mut() = Some((inner, outer));
        outer
    });
    let _: FrameStats = clean_app.step_frame().unwrap();
    let (clean_inner, clean_outer): (NodeId, NodeId) = clean_ids.borrow().unwrap();
    let clean_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&clean_app, &config_spec);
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(24.0))
            Paint::Background(COLOR_WHITE)
        });
        let stale_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(160.0))
            Height::Size(Length::Number(40.0))
            Space::Padding(Edges::symmetric(8.0, 14.0))
            Paint::Background(Color::hex(0x18181B))
            Paint::Radius(Length::Number(8.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let node_id: NodeId = ctx.text(
            "Stale Button".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(stale_btn, node_id);
        ctx.set_a11y(
            stale_btn,
            A11yProps::new(A11yRole::Button, "Stale Button".to_string()),
        );
        ctx.on_click(stale_btn, |_: &Event| {});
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(24.0))
            Paint::Background(COLOR_WHITE)
        });
        let live_btn: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(160.0))
            Height::Size(Length::Number(40.0))
            Space::Padding(Edges::symmetric(8.0, 14.0))
            Paint::Background(Color::hex(0x18181B))
            Paint::Radius(Length::Number(8.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let target_node_id: NodeId = ctx.text(
            "Toggle Paint".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(live_btn, target_node_id);
        ctx.set_a11y(
            live_btn,
            A11yProps::new(A11yRole::Button, "Toggle Paint".to_string()),
        );
        ctx.on_click(live_btn, move |_: &Event| {
            let _: bool = t_click.set(!t_click.get_untracked());
        });
        let scene_h: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            scene_h.bind_style(live_btn, move || {
                let bg: Color = if t_style.get() {
                    Color::hex(0x16A34A)
                } else {
                    Color::hex(0x18181B)
                };
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Number(160.0))
                    Height::Size(Length::Number(40.0))
                    Space::Padding(Edges::symmetric(8.0, 14.0))
                    Paint::Background(bg)
                    Paint::Radius(Length::Number(8.0))
                    Interact::Cursor(CursorIcon::Pointer)
                }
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(16.0))
            Paint::Background(COLOR_WHITE)
        });
        let header: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(8.0))
            Width::Size(Length::Percent(100.0))
        });
        let btn_a: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Height::Size(Length::Number(32.0))
            Space::Padding(Edges::symmetric(0.0, 12.0))
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(Color::hex(0x18181B))
            Paint::Radius(Length::Number(6.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let lbl_a: NodeId = ctx.text(
            "Chart".to_string(),
            style! {
                Text::Size(Length::Number(13.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(btn_a, lbl_a);
        ctx.set_a11y(btn_a, A11yProps::new(A11yRole::Button, "Chart".to_string()));
        let btn_b: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Height::Size(Length::Number(32.0))
            Space::Padding(Edges::symmetric(0.0, 12.0))
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(Color::hex(0x27272A))
            Paint::Radius(Length::Number(6.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        let lbl_b: NodeId = ctx.text(
            "Data".to_string(),
            style! {
                Text::Size(Length::Number(13.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(btn_b, lbl_b);
        ctx.set_a11y(btn_b, A11yProps::new(A11yRole::Button, "Data".to_string()));
        ctx.append(header, btn_a);
        ctx.append(header, btn_b);
        let card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(10.0))
            Paint::Border(Border::new(1.0, Color::hex(0xD4D4D8)))
            Paint::Radius(Length::Number(12.0))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(COLOR_WHITE)
        });
        let table: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(10.0))
            Paint::Border(Border::new(1.0, Color::hex(0xE4E4E7)))
            Paint::Radius(Length::Number(8.0))
            Paint::Background(Color::hex(0xFAFAFA))
        });
        let row_txt: NodeId = ctx.text(
            "Q1 Revenue: $128,400".to_string(),
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(14.0))
                Text::Color(Color::hex(0x18181B))
            },
        );
        ctx.append(table, row_txt);
        ctx.append(card, table);
        ctx.append(root, header);
        ctx.append(root, card);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let auto: UiAutomator<'_> = UiAutomator::new(&mut app);
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
    let report: UiAnomalyReport = auto.audit_ui_anomalies(&config_spec);
    assert!(report.is_strictly_clean(), "{}", report);
    assert!(auto.assert_no_ui_anomalies(&config_spec).is_ok());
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
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        });
        let semi_card: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(12.0))
            Paint::Background(Color::new(0, 0, 0, 128))
        });
        let inner_txt: NodeId = ctx.text(
            "Backdrop Layer Text".to_string(),
            style! {
                Text::Size(Length::Number(14.0))
                Text::Color(COLOR_WHITE)
            },
        );
        ctx.append(semi_card, inner_txt);
        ctx.append(root, semi_card);
        let portal: NodeId = ctx.portal(style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Space::Padding(Edges::all(24.0))
            Paint::Background(Color::hex(0x18181B))
        });
        let modal_lbl: NodeId = ctx.text(
            "Top Layer Modal".to_string(),
            style! {
                Text::Size(Length::Number(16.0))
                Text::Color(COLOR_WHITE)
            },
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
    assert!(eff_bg.get_red() < 140 && eff_bg.get_red() > 115);
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let app_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &config_spec);
    assert!(!app_report.has_rule(UiAnomalyRule::DisplayListZOrder));
    assert!(app_report.assert_clean().is_ok());
    let standalone: UiAnomalyReport = app.get_scene().with_read(
        |tree: &SceneTree| {
            UiAnomalyAuditor::audit_scene_tree(
                tree,
                Size::new(640.0, 480.0),
                SafeAreaInsets::default(),
                COLOR_WHITE,
                &config_spec,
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
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(320.0, 200.0), 1.0);
    let mut text_style: TextStyle = TextStyle::default();
    text_style.set_color(Color::hex(0x18181B));
    display_list.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 20.0, 60.0, 18.0),
        text: "Axis A".to_string(),
        style: text_style,
    });
    display_list.push(DrawCommand::Circle {
        center: Point::new(40.0, 28.0),
        radius: 16.0,
        color: Color::hex(0xEF4444),
    });
    display_list.push(DrawCommand::TextRun {
        rect: Rect::new(140.0, 60.0, 70.0, 18.0),
        text: "Axis B".to_string(),
        style: text_style,
    });
    display_list.push(DrawCommand::LinearGradientRect {
        rect: Rect::new(130.0, 50.0, 90.0, 40.0),
        gradient: LinearGradient::new(90.0, Color::hex(0x2563EB), Color::hex(0x3B82F6)),
        radius: CornerRadius::default(),
    });
    let findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&display_list, region);
    assert_eq!(findings.len(), 2);
    assert!(
        findings
            .iter()
            .all(|factor_val: &UiAnomalyFinding| factor_val.get_rule()
                == UiAnomalyRule::DisplayListZOrder)
    );
}

#[test]
fn rule9_catches_opaque_line_backdrop_blur_and_canvas_graphic_text_overlaps() {
    let region: Rect = Rect::new(0.0, 0.0, 320.0, 200.0);
    let mut dl_line_blur: DisplayList = DisplayList::default();
    dl_line_blur.reset(Size::new(320.0, 200.0), 1.0);
    let mut text_style: TextStyle = TextStyle::default();
    text_style.set_color(Color::hex(0x18181B));
    dl_line_blur.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 20.0, 120.0, 18.0),
        text: "Navbar Title".to_string(),
        style: text_style,
    });
    dl_line_blur.push(DrawCommand::BackdropBlur {
        rect: Rect::new(10.0, 10.0, 160.0, 40.0),
        radius: CornerRadius::default(),
        blur_radius: 16.0,
    });
    dl_line_blur.push(DrawCommand::TextRun {
        rect: Rect::new(20.0, 90.0, 140.0, 18.0),
        text: "Slashed Label".to_string(),
        style: text_style,
    });
    dl_line_blur.push(DrawCommand::Line {
        from: Point::new(40.0, 80.0),
        to: Point::new(120.0, 120.0),
        color: Color::hex(0xF59E0B),
        width: 3.0,
    });
    let z_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&dl_line_blur, region);
    assert_eq!(z_findings.len(), 2);
    let mut dl_canvas: DisplayList = DisplayList::default();
    dl_canvas.reset(Size::new(320.0, 200.0), 1.0);
    dl_canvas.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 300.0, 160.0)));
    dl_canvas.push(DrawCommand::Line {
        from: Point::new(60.0, 8.0),
        to: Point::new(60.0, 150.0),
        color: Color::rgba(148, 163, 184, 120),
        width: 1.0,
    });
    dl_canvas.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 10.0, 240.0, 18.0),
        text: "Unshielded Canvas HUD".to_string(),
        style: text_style,
    });
    dl_canvas.push(DrawCommand::PopClip);
    let overlap_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_canvas_graphic_text_overlaps(&dl_canvas, region);
    assert_eq!(overlap_findings.len(), 1);
    let mut dl_shielded: DisplayList = DisplayList::default();
    dl_shielded.reset(Size::new(320.0, 200.0), 1.0);
    dl_shielded.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 300.0, 160.0)));
    dl_shielded.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 300.0, 30.0),
        color: Color::rgb(255, 255, 255),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    dl_shielded.push(DrawCommand::TextRun {
        rect: Rect::new(12.0, 7.0, 240.0, 16.0),
        text: "Shielded Canvas HUD".to_string(),
        style: text_style,
    });
    dl_shielded.push(DrawCommand::PushClip(Rect::new(0.0, 31.0, 300.0, 129.0)));
    dl_shielded.push(DrawCommand::Line {
        from: Point::new(60.0, 39.0),
        to: Point::new(60.0, 150.0),
        color: Color::rgba(148, 163, 184, 120),
        width: 1.0,
    });
    dl_shielded.push(DrawCommand::PopClip);
    dl_shielded.push(DrawCommand::PopClip);
    let clean_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_canvas_graphic_text_overlaps(&dl_shielded, region);
    assert!(clean_findings.is_empty());
}

#[test]
fn audit_backdrop_blur_layering_detects_blur_after_chrome_and_accepts_blur_before_chrome() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default();
    root_style
        .get_mut_layout()
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(240.0));
    tree.set_style(root, root_style);
    let mut bar_style: Style = Style::default();
    bar_style
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_top(Some(0.0))
        .set_left(Some(0.0))
        .set_width(Length::Number(320.0))
        .set_height(Length::Number(52.0))
        .set_z_index(60);
    let bar_id: NodeId = tree.create_node(NodeKind::View, bar_style);
    tree.append_child(root, bar_id);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    layout_engine.compute(&mut tree, Size::new(320.0, 240.0));
    let mut text_style: TextStyle = TextStyle::default();
    text_style.set_color(Color::rgb(255, 255, 255));
    let mut bad_dl: DisplayList = DisplayList::default();
    bad_dl.reset(Size::new(320.0, 240.0), 1.0);
    bad_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 14.0, 120.0, 20.0),
        text: "Top Navbar".to_string(),
        style: text_style,
    });
    bad_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 320.0, 80.0),
        radius: CornerRadius::default(),
        blur_radius: 16.0,
    });
    let bad_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_backdrop_blur_layering(&tree, &bad_dl, Size::new(320.0, 240.0));
    assert_eq!(bad_findings.len(), 1);
    let mut good_dl: DisplayList = DisplayList::default();
    good_dl.reset(Size::new(320.0, 240.0), 1.0);
    good_dl.push(DrawCommand::PushClip(Rect::new(0.0, 52.0, 320.0, 188.0)));
    good_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 20.0, 320.0, 100.0),
        radius: CornerRadius::default(),
        blur_radius: 16.0,
    });
    good_dl.push(DrawCommand::PopClip);
    good_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 14.0, 120.0, 20.0),
        text: "Top Navbar".to_string(),
        style: text_style,
    });
    let good_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_backdrop_blur_layering(&tree, &good_dl, Size::new(320.0, 240.0));
    assert!(good_findings.is_empty());
}

#[test]
fn painted_text_overlap_detector_catches_mixed_cjk_overflow_and_respects_shields_and_layers() {
    let mut style_regular: TextStyle = TextStyle::default();
    style_regular
        .set_font_size(14.0)
        .set_color(Color::rgb(24, 24, 27))
        .set_overflow(TextOverflow::Wrap);
    let region: Rect = Rect::new(0.0, 0.0, 480.0, 320.0);
    let mut colliding_dl: DisplayList = DisplayList::default();
    colliding_dl.reset(Size::new(480.0, 320.0), 2.0);
    colliding_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 20.0, 8.0, 22.0),
        text: "中".to_string(),
        style: style_regular,
    });
    colliding_dl.push(DrawCommand::TextRun {
        rect: Rect::new(26.0, 20.0, 120.0, 22.0),
        text: "相邻文本 Adjacent".to_string(),
        style: style_regular,
    });
    let overlap_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_painted_text_overlaps(&colliding_dl, region, 2.0, 2.0);
    assert!(
        overlap_findings
            .iter()
            .any(|item: &UiAnomalyFinding| item.get_rule() == UiAnomalyRule::PaintedTextOverlap),
        "expected PaintedTextOverlap when mixed CJK+English+symbol TextRun overflows into sibling"
    );
    let fit_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_native_box_fit(&colliding_dl, region, 2.0, 2.0);
    assert!(
        !fit_findings.is_empty(),
        "expected audit_text_native_box_fit to flag overflowing mixed CJK+English+symbol TextRun"
    );
    let mut shielded_dl: DisplayList = DisplayList::default();
    shielded_dl.reset(Size::new(480.0, 320.0), 2.0);
    shielded_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 20.0, 200.0, 22.0),
        text: "底层页面文本 Base".to_string(),
        style: style_regular,
    });
    shielded_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(10.0, 10.0, 260.0, 60.0),
        color: Color::rgba(255, 255, 255, 255),
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    shielded_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 20.0, 200.0, 22.0),
        text: "顶层卡片文本 Card".to_string(),
        style: style_regular,
    });
    let shielded_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_painted_text_overlaps(&shielded_dl, region, 2.0, 2.0);
    assert!(
        shielded_findings.is_empty(),
        "opaque fill shield between layers must prevent false PaintedTextOverlap: {shielded_findings:?}"
    );
    let mut clean_dl: DisplayList = DisplayList::default();
    clean_dl.reset(Size::new(480.0, 320.0), 2.0);
    clean_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 20.0, 260.0, 22.0),
        text: "中文+English(Mix) 100%".to_string(),
        style: style_regular,
    });
    clean_dl.push(DrawCommand::TextRun {
        rect: Rect::new(16.0, 52.0, 260.0, 22.0),
        text: "下一行符号：—…→✓".to_string(),
        style: style_regular,
    });
    let clean_overlap: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_painted_text_overlaps(&clean_dl, region, 2.0, 2.0);
    assert!(
        clean_overlap.is_empty(),
        "well-spaced mixed CJK+English+symbol rows must report 0 overlaps: {clean_overlap:?}"
    );
    let clean_fit: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_text_native_box_fit(&clean_dl, region, 2.0, 2.0);
    assert!(
        clean_fit.is_empty(),
        "well-sized mixed CJK+English+symbol boxes must report 0 overflows: {clean_fit:?}"
    );
    assert_eq!(
        UiAnomalyRule::PaintedTextOverlap.code(),
        "painted_text_overlap"
    );
    let mut cfg_disabled: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = cfg_disabled.set_check_painted_text_overlap(false);
    assert!(!cfg_disabled.get_check_painted_text_overlap());
}

#[test]
fn anomaly_auditor_handles_zero_and_subpixel_viewports_without_panicking() {
    let viewports: [Size; 2] = [Size::new(0.0, 0.0), Size::new(0.5, 0.5)];
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let root_style: Style = Style::default()
        .column()
        .width(Length::Number(320.0))
        .height(Length::Number(240.0));
    tree.set_style(root, root_style);
    let mut text_style: Style = Style::default()
        .width(Length::Number(0.5))
        .height(Length::Number(0.5));
    let _: &mut TextStyle = text_style
        .get_mut_text()
        .set_font_size(14.0)
        .set_color(Color::rgb(24, 24, 27));
    let text_id: NodeId = tree.create_node(NodeKind::Text("Tiny".to_string()), text_style);
    tree.append_child(root, text_id);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut tree, Size::new(320.0, 240.0));
    let config_spec: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    for viewport in viewports {
        let region: Rect = Rect::new(0.0, 0.0, viewport.get_width(), viewport.get_height());
        let scene_report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
            &tree,
            viewport,
            SafeAreaInsets::default(),
            COLOR_WHITE,
            &config_spec,
        );
        assert_eq!(scene_report.get_viewport_width(), viewport.get_width());
        assert_eq!(scene_report.get_viewport_height(), viewport.get_height());
        let mut display_list: DisplayList = DisplayList::default();
        display_list.reset(viewport, 1.0);
        let mut display_text_style: TextStyle = TextStyle::default();
        display_text_style
            .set_font_size(14.0)
            .set_color(Color::rgb(24, 24, 27));
        display_list.push(DrawCommand::TextRun {
            rect: region,
            text: "Tiny".to_string(),
            style: display_text_style,
        });
        let occlusion_findings: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_text_not_occluded_by_later_fills(&display_list, region);
        assert!(occlusion_findings.is_empty());
        let overlap_findings: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_painted_text_overlaps(&display_list, region, 1.0, 0.0);
        assert!(overlap_findings.is_empty());
        let _: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_text_native_box_fit(&display_list, region, 1.0, 0.0);
    }
    let resp_json: String = dispatch_ai_protocol_json(
        None,
        None,
        "{\"op\":\"verify_protocol\",\"suite\":\"ui\",\"viewports\":true,\"fail_fast\":true,\"commit_sha\":\"round1\"}",
    );
    assert!(resp_json.contains("euv-verify-protocol/v1"));
    let resp_plain: String =
        dispatch_ai_protocol_json(None, None, "{\"op\":\"verify_protocol\",\"suite\":\"ui\"}");
    assert!(resp_plain.contains("euv-verify-protocol/v1"));
}

#[test]
fn round4_viewport_horizontal_overflow_row_alignment_and_excessive_blank_void_rules() {
    assert_eq!(UI_ANOMALY_RULE_COUNT, 24);
    assert_eq!(
        UiAnomalyRule::ScrollbarAlignmentDrift.code(),
        "scrollbar_alignment_drift"
    );
    assert_eq!(UiAnomalyRule::StaleGhostPixels.code(), "stale_ghost_pixels");
    assert_eq!(
        UiAnomalyRule::OrphanInputActionButton.code(),
        "orphan_input_action_button"
    );
    assert_eq!(
        UiAnomalyRule::InteriorBlankVoid.code(),
        "interior_blank_void"
    );
    assert_eq!(
        UiAnomalyRule::ViewportHorizontalOverflow.code(),
        "viewport_horizontal_overflow"
    );
    assert_eq!(
        UiAnomalyRule::RowControlAlignmentDrift.code(),
        "row_control_alignment_drift"
    );
    assert_eq!(
        UiAnomalyRule::TextNativeBoxOverflow.code(),
        "text_native_box_overflow"
    );
    assert_eq!(UiAnomalyRule::IdleLayoutJitter.code(), "idle_layout_jitter");
    assert_eq!(
        UiAnomalyRule::ExcessiveBlankVoid.code(),
        "excessive_blank_void"
    );
    let viewport: Size = Size::new(360.0, 480.0);
    let mut overflow_tree: SceneTree = SceneTree::default();
    let root: NodeId = overflow_tree.get_root();
    let root_style: Style = Style::default()
        .column()
        .width(Length::Number(360.0))
        .height(Length::Number(480.0));
    overflow_tree.set_style(root, root_style);
    let wide_style: Style = Style::default()
        .width(Length::Number(440.0))
        .height(Length::Number(48.0))
        .background(Color::rgb(37, 99, 235));
    let wide_node: NodeId = overflow_tree.create_node(NodeKind::View, wide_style);
    overflow_tree.append_child(root, wide_node);
    let mut offscreen_abs_style: Style = Style::default()
        .width(Length::Number(120.0))
        .height(Length::Number(40.0))
        .background(Color::rgb(37, 99, 235));
    let _: &mut LayoutStyle = offscreen_abs_style
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_left(Some(-200.0))
        .set_top(Some(10.0));
    let offscreen_abs: NodeId = overflow_tree.create_node(NodeKind::View, offscreen_abs_style);
    overflow_tree.append_child(root, offscreen_abs);
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_engine.compute(&mut overflow_tree, viewport);
    let default_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let overflow_report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &overflow_tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &default_cfg,
    );
    assert!(overflow_report.has_rule(UiAnomalyRule::ViewportHorizontalOverflow));
    let mut disabled_cfg: UiAnomalyAuditConfig = default_cfg.clone();
    let _: &mut UiAnomalyAuditConfig = disabled_cfg
        .set_check_viewport_horizontal_overflow(false)
        .set_check_row_control_alignment_drift(false)
        .set_check_text_native_box_overflow(false)
        .set_check_excessive_blank_void(false);
    assert!(!disabled_cfg.get_check_viewport_horizontal_overflow());
    assert!(!disabled_cfg.get_check_row_control_alignment_drift());
    assert!(!disabled_cfg.get_check_text_native_box_overflow());
    assert!(!disabled_cfg.get_check_excessive_blank_void());
    let suppressed_report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &overflow_tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &disabled_cfg,
    );
    assert!(!suppressed_report.has_rule(UiAnomalyRule::ViewportHorizontalOverflow));
    let mut row_tree: SceneTree = SceneTree::default();
    let row_root: NodeId = row_tree.get_root();
    let mut row_style: Style = Style::default()
        .row()
        .width(Length::Number(360.0))
        .height(Length::Number(80.0));
    let _: &mut LayoutStyle = row_style
        .get_mut_layout()
        .set_align_items(AlignItems::Start)
        .set_flex_wrap(FlexWrap::NoWrap);
    row_tree.set_style(row_root, row_style);
    let btn_a_style: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(32.0))
        .background(Color::rgb(24, 24, 27));
    let mut btn_b_style: Style = Style::default()
        .width(Length::Number(80.0))
        .height(Length::Number(32.0))
        .background(Color::rgb(24, 24, 27));
    let _: &mut LayoutStyle = btn_b_style
        .get_mut_layout()
        .set_margin(Edges::new(14.0, 0.0, 0.0, 8.0));
    let btn_a: NodeId = row_tree.create_node(NodeKind::View, btn_a_style);
    let btn_b: NodeId = row_tree.create_node(NodeKind::View, btn_b_style);
    let _: Option<&mut SceneNode> = row_tree.get_node_mut(btn_a).map(|node: &mut SceneNode| {
        node.set_a11y(Some(A11yProps::new(A11yRole::Button, "Alpha".to_string())))
    });
    let _: Option<&mut SceneNode> = row_tree.get_node_mut(btn_b).map(|node: &mut SceneNode| {
        node.set_a11y(Some(A11yProps::new(A11yRole::Button, "Beta".to_string())))
    });
    row_tree.append_child(row_root, btn_a);
    row_tree.append_child(row_root, btn_b);
    let _: LayoutStats = layout_engine.compute(&mut row_tree, viewport);
    let mut drift_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = drift_cfg.set_max_row_alignment_drift(4.0);
    let drift_report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &row_tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &drift_cfg,
    );
    assert!(drift_report.has_rule(UiAnomalyRule::RowControlAlignmentDrift));
    let mut void_tree: SceneTree = SceneTree::default();
    let void_root: NodeId = void_tree.get_root();
    let mut void_root_style: Style = Style::default()
        .column()
        .width(Length::Number(360.0))
        .height(Length::Number(480.0));
    let _: &mut LayoutStyle = void_root_style
        .get_mut_layout()
        .set_padding(Edges::new(200.0, 12.0, 12.0, 12.0));
    void_tree.set_style(void_root, void_root_style);
    let mut header_style: Style = Style::default()
        .width(Length::Number(360.0))
        .height(Length::Number(44.0))
        .background(Color::rgb(245, 245, 245));
    let _: &mut LayoutStyle = header_style
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(0.0))
        .set_top(Some(0.0));
    let header_node: NodeId = void_tree.create_node(NodeKind::View, header_style);
    void_tree.append_child(void_root, header_node);
    let mut body_text_style: Style = Style::default()
        .width(Length::Number(240.0))
        .height(Length::Number(24.0));
    let _: &mut TextStyle = body_text_style
        .get_mut_text()
        .set_font_size(14.0)
        .set_color(Color::rgb(24, 24, 27));
    let body_text: NodeId = void_tree.create_node(
        NodeKind::Text("Main body heading".to_string()),
        body_text_style,
    );
    void_tree.append_child(void_root, body_text);
    let _: LayoutStats = layout_engine.compute(&mut void_tree, viewport);
    let mut strict_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::strict();
    let _: &mut UiAnomalyAuditConfig = strict_cfg.set_max_top_blank_void(120.0);
    let void_report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &void_tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &strict_cfg,
    );
    assert!(void_report.has_rule(UiAnomalyRule::ExcessiveBlankVoid));
    let zero_void: Vec<UiAnomalyFinding> = UiAnomalyAuditor::audit_excessive_blank_void(
        &void_tree,
        Size::new(0.0, 0.0),
        SafeAreaInsets::default(),
        120.0,
    );
    assert!(zero_void.is_empty());
}

#[test]
fn round4_idle_layout_stability_detects_oscillation_and_accepts_steady_ui() {
    let mut steady_app: App = headless_app(360, 240);
    let _: NodeId = steady_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(360.0))
            Height::Size(Length::Number(240.0))
            Paint::Background(COLOR_WHITE)
        });
        let child: NodeId = ctx.view(style! {
            Width::Size(Length::Number(180.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::rgb(37, 99, 235))
        });
        ctx.append(root, child);
        root
    });
    let mut steady_auto: UiAutomator<'_> = UiAutomator::new(&mut steady_app);
    let steady_report: UiAnomalyReport = steady_auto
        .audit_idle_layout_stability(4, ANOMALY_DEFAULT_IDLE_JITTER_TOLERANCE)
        .expect("steady idle stability check must succeed");
    assert!(steady_report.is_clean());
    let void_empty: Vec<UiAnomalyFinding> = steady_auto.audit_excessive_blank_void(120.0);
    assert!(void_empty.is_empty());
    let nan_report: UiAnomalyReport = steady_auto
        .audit_idle_layout_stability(2, f32::NAN)
        .expect("nan tol fallback succeeds");
    assert!(nan_report.is_clean());
    let mut oscillating_app: App = headless_app(360, 240);
    let osc_sig: Signal<u32> = Signal::new(0);
    let osc_for_mount: Signal<u32> = osc_sig;
    let _: NodeId = oscillating_app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(360.0))
            Height::Size(Length::Number(240.0))
            Paint::Background(COLOR_WHITE)
        });
        let box_node: NodeId = ctx.view(Style::default());
        ctx.append(root, box_node);
        let osc_for_style: Signal<u32> = osc_for_mount;
        ctx.bind_style(box_node, move || {
            let phase: u32 = osc_for_style.get();
            let top_gap: f32 = if phase.is_multiple_of(2) { 4.0 } else { 26.0 };
            style! {
                Width::Size(Length::Number(100.0))
                Height::Size(Length::Number(28.0))
                Space::Margin(Edges::new(top_gap, 0.0, 0.0, 4.0))
                Paint::Background(Color::rgb(220, 38, 38))
            }
        });
        let osc_for_canvas: Signal<u32> = osc_for_mount;
        let canvas_node: NodeId = ctx.canvas(
            style! {
                Width::Size(Length::Number(20.0))
                Height::Size(Length::Number(20.0))
            },
            move |_rect: Rect, _dl: &mut DisplayList| {
                let next: u32 = osc_for_canvas.get_untracked().wrapping_add(1);
                osc_for_canvas.set(next);
            },
        );
        ctx.append(root, canvas_node);
        root
    });
    let osc_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_idle_layout_stability(&mut oscillating_app, 3, 0.5)
            .expect("oscillating stability audit must execute");
    assert!(osc_report.has_rule(UiAnomalyRule::IdleLayoutJitter));
}

#[test]
fn ghost_pixel_diff_detects_stale_and_mismatched_pixels_and_passes_clean_updates() {
    let mut before: Framebuffer = Framebuffer::allocate(16, 16);
    before.clear(COLOR_WHITE);
    let mut expected: Framebuffer = Framebuffer::allocate(16, 16);
    expected.clear(COLOR_WHITE);
    let mut actual: Framebuffer = Framebuffer::allocate(16, 16);
    actual.clear(COLOR_WHITE);
    let px_idx: usize = (4 * 16 + 5) * 4;
    before.get_mut_pixels()[px_idx..px_idx + 4].copy_from_slice(&[20, 20, 20, 255]);
    actual.get_mut_pixels()[px_idx..px_idx + 4].copy_from_slice(&[20, 20, 20, 255]);
    let watch: Vec<(Option<u32>, String, Rect)> = vec![(
        Some(7),
        "counter".to_string(),
        Rect::new(0.0, 0.0, 12.0, 12.0),
    )];
    let dirty_report: GhostPixelDiffReport =
        UiAnomalyAuditor::compare_framebuffers_for_ghost_pixels(
            Some(&before),
            &actual,
            &expected,
            &watch,
            (1.0, 1, 9),
        );
    assert!(!dirty_report.is_clean());
    assert_eq!(dirty_report.get_total_mismatched_pixels(), 1);
    assert_eq!(dirty_report.get_total_stale_pixels(), 1);
    assert_eq!(dirty_report.get_frame_id(), 9);
    assert!(!dirty_report.get_findings().is_empty());
    assert_eq!(
        dirty_report.get_findings()[0].get_rule(),
        UiAnomalyRule::StaleGhostPixels
    );
    let clean_report: GhostPixelDiffReport =
        UiAnomalyAuditor::compare_framebuffers_for_ghost_pixels(
            Some(&before),
            &expected,
            &expected,
            &watch,
            (1.0, 1, 10),
        );
    assert!(clean_report.is_clean());
    assert_eq!(clean_report.get_total_mismatched_pixels(), 0);
    let small: Framebuffer = Framebuffer::allocate(8, 8);
    let mismatch_dim: GhostPixelDiffReport =
        UiAnomalyAuditor::compare_framebuffers_for_ghost_pixels(
            None,
            &small,
            &expected,
            &watch,
            (1.0, 1, 11),
        );
    assert!(!mismatch_dim.is_clean());
    let mut app: App = headless_app(360, 160);
    app.set_partial_layout_damage(true);
    let text_sig: Signal<String> =
        Signal::new("Initial very wide dynamic status string 1234567890".to_string());
    let text_for_mount: Signal<String> = text_sig;
    let removable_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let removable_mount: Rc<Cell<NodeId>> = Rc::clone(&removable_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(360.0))
            Height::Size(Length::Number(160.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(COLOR_WHITE)
        });
        let t_style: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Color(Color::hex(0x18181B))
        };
        let dyn_node: NodeId = ctx.reactive_text(t_style, move || text_for_mount.get());
        let extra_node: NodeId = ctx.text("Removable second line label".to_string(), t_style);
        removable_mount.set(extra_node);
        ctx.append(root, dyn_node);
        ctx.append(root, extra_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let shrink_rep: GhostPixelDiffReport =
        UiAnomalyAuditor::audit_update_no_ghost_pixels(&mut app, 1, move |_live: &mut App| {
            let _: bool = text_sig.set("Hi".to_string());
        })
        .unwrap();
    assert!(shrink_rep.is_clean(), "{shrink_rep:?}");
    let clear_rep: GhostPixelDiffReport =
        UiAnomalyAuditor::audit_update_no_ghost_pixels(&mut app, 1, move |live: &mut App| {
            let _: bool = text_sig.set(String::new());
            let rem_id: NodeId = removable_cell.get();
            live.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.dispose_subtree(rem_id);
                },
                (),
            );
        })
        .unwrap();
    assert!(clear_rep.is_clean(), "{clear_rep:?}");
    let mut cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = cfg.set_check_stale_ghost_pixels(true);
    let app_rep: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(!app_rep.has_rule(UiAnomalyRule::StaleGhostPixels));
}

#[test]
fn orphan_input_action_button_and_interior_blank_void_rules() {
    let viewport: Size = Size::new(400.0, 400.0);
    let mut wrapped_app: App = headless_app(260, 200);
    let _: NodeId = wrapped_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Wrap(FlexWrap::Wrap)
            Width::Size(Length::Number(240.0))
            Height::Size(Length::Number(160.0))
            Paint::Background(COLOR_WHITE)
        });
        let inp: NodeId = ctx.input(
            InputNodeState::default(),
            style! {
                Width::Size(Length::Number(220.0))
                Height::Size(Length::Number(36.0))
            },
        );
        let btn: NodeId = ctx.view(style! {
            Width::Size(Length::Number(80.0))
            Height::Size(Length::Number(36.0))
            Interact::Cursor(CursorIcon::Pointer)
            Paint::Background(Color::hex(0x2563EB))
        });
        ctx.set_a11y(btn, A11yProps::new(A11yRole::Button, "Send".to_string()));
        ctx.append(root, inp);
        ctx.append(root, btn);
        root
    });
    let _: FrameStats = wrapped_app.step_frame().unwrap();
    let wrapped_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&wrapped_app, &UiAnomalyAuditConfig::default());
    assert!(wrapped_rep.has_rule(UiAnomalyRule::OrphanInputActionButton));
    let mut stacked_app: App = headless_app(360, 240);
    let _: NodeId = stacked_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(200.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(COLOR_WHITE)
        });
        let inp: NodeId = ctx.input(
            InputNodeState::default(),
            style! {
                Width::Size(Length::Number(280.0))
                Height::Size(Length::Number(36.0))
            },
        );
        let btn: NodeId = ctx.view(style! {
            Width::Size(Length::Number(96.0))
            Height::Size(Length::Number(36.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.set_a11y(btn, A11yProps::new(A11yRole::Button, "Go".to_string()));
        ctx.append(root, inp);
        ctx.append(root, btn);
        root
    });
    let _: FrameStats = stacked_app.step_frame().unwrap();
    let stacked_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&stacked_app, &UiAnomalyAuditConfig::default());
    assert!(stacked_rep.has_rule(UiAnomalyRule::OrphanInputActionButton));
    let mut inline_app: App = headless_app(400, 160);
    let _: NodeId = inline_app.mount(|| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let sig: Signal<String> = Signal::new("hello".to_string());
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(380.0))
            Height::Size(Length::Number(120.0))
            Space::Padding(Edges::all(12.0))
            Paint::Background(COLOR_WHITE)
        });
        let send: NodeId = EuvButton::new("Send".to_string(), tokens).small().mount();
        let field: NodeId = EuvInput::new(sig, "Type".to_string(), tokens)
            .trailing(send)
            .mount();
        ctx.append(root, field);
        root
    });
    let _: FrameStats = inline_app.step_frame().unwrap();
    let inline_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&inline_app, &UiAnomalyAuditConfig::default());
    assert!(!inline_rep.has_rule(UiAnomalyRule::OrphanInputActionButton));
    let mut form_app: App = headless_app(360, 260);
    let _: NodeId = form_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(220.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(COLOR_WHITE)
        });
        let inp_a: NodeId = ctx.input(
            InputNodeState::default(),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(36.0))
            },
        );
        let inp_b: NodeId = ctx.input(
            InputNodeState::default(),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(36.0))
            },
        );
        let submit: NodeId = ctx.view(style! {
            Width::Size(Length::Number(100.0))
            Height::Size(Length::Number(36.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.set_a11y(
            submit,
            A11yProps::new(A11yRole::Button, "Submit".to_string()),
        );
        ctx.append(root, inp_a);
        ctx.append(root, inp_b);
        ctx.append(root, submit);
        root
    });
    let _: FrameStats = form_app.step_frame().unwrap();
    let form_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&form_app, &UiAnomalyAuditConfig::default());
    assert!(!form_rep.has_rule(UiAnomalyRule::OrphanInputActionButton));
    let mut above_app: App = headless_app(360, 220);
    let _: NodeId = above_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(320.0))
            Height::Size(Length::Number(180.0))
            Space::Gap(Length::Number(8.0))
            Paint::Background(COLOR_WHITE)
        });
        let top_btn: NodeId = ctx.view(style! {
            Width::Size(Length::Number(90.0))
            Height::Size(Length::Number(32.0))
            Interact::Cursor(CursorIcon::Pointer)
        });
        ctx.set_a11y(
            top_btn,
            A11yProps::new(A11yRole::Button, "Clear".to_string()),
        );
        let inp: NodeId = ctx.input(
            InputNodeState::default(),
            style! {
                Width::Size(Length::Number(260.0))
                Height::Size(Length::Number(36.0))
            },
        );
        ctx.append(root, top_btn);
        ctx.append(root, inp);
        root
    });
    let _: FrameStats = above_app.step_frame().unwrap();
    let above_rep: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&above_app, &UiAnomalyAuditConfig::default());
    assert!(!above_rep.has_rule(UiAnomalyRule::OrphanInputActionButton));
    let mut void_tree: SceneTree = SceneTree::default();
    let v_root: NodeId = void_tree.get_root();
    void_tree.set_style(
        v_root,
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0))
            .background(COLOR_WHITE),
    );
    let tall_card: NodeId = void_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(320.0))
            .height(Length::Number(320.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(248, 250, 252))
            .border(1.0, Color::rgb(203, 213, 225)),
    );
    let line: NodeId = void_tree.create_node(
        NodeKind::Text("Single heading".to_string()),
        Style::default().height(Length::Number(20.0)),
    );
    void_tree.append_child(tall_card, line);
    void_tree.append_child(v_root, tall_card);
    let mut layout_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_eng.compute(&mut void_tree, viewport);
    let trailing_voids: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_interior_blank_voids(&void_tree, COLOR_WHITE, 180.0, 0.45);
    assert!(!trailing_voids.is_empty());
    let mut mid_tree: SceneTree = SceneTree::default();
    let m_root: NodeId = mid_tree.get_root();
    mid_tree.set_style(
        m_root,
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0))
            .background(COLOR_WHITE),
    );
    let mid_card: NodeId = mid_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(320.0))
            .height(Length::Number(320.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(248, 250, 252))
            .border(1.0, Color::rgb(203, 213, 225)),
    );
    let top_t: NodeId = mid_tree.create_node(
        NodeKind::Text("Top".to_string()),
        Style::default().height(Length::Number(20.0)),
    );
    let mut bot_style: Style = Style::default().height(Length::Number(20.0));
    let _: &mut LayoutStyle = bot_style
        .get_mut_layout()
        .set_margin(Edges::new(220.0, 0.0, 0.0, 0.0));
    let bot_t: NodeId = mid_tree.create_node(NodeKind::Text("Bottom".to_string()), bot_style);
    mid_tree.append_child(mid_card, top_t);
    mid_tree.append_child(mid_card, bot_t);
    mid_tree.append_child(m_root, mid_card);
    let _: LayoutStats = layout_eng.compute(&mut mid_tree, viewport);
    let mid_voids: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_interior_blank_voids(&mid_tree, COLOR_WHITE, 180.0, 0.45);
    assert!(!mid_voids.is_empty());
    let mut compact_tree: SceneTree = SceneTree::default();
    let c_root: NodeId = compact_tree.get_root();
    compact_tree.set_style(
        c_root,
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0))
            .background(COLOR_WHITE),
    );
    let compact_card: NodeId = compact_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(320.0))
            .height(Length::Number(60.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(248, 250, 252))
            .border(1.0, Color::rgb(203, 213, 225)),
    );
    let compact_t: NodeId = compact_tree.create_node(
        NodeKind::Text("Compact".to_string()),
        Style::default().height(Length::Number(20.0)),
    );
    compact_tree.append_child(compact_card, compact_t);
    compact_tree.append_child(c_root, compact_card);
    let _: LayoutStats = layout_eng.compute(&mut compact_tree, viewport);
    let compact_voids: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_interior_blank_voids(&compact_tree, COLOR_WHITE, 180.0, 0.45);
    assert!(compact_voids.is_empty());
    let mut custom_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = custom_cfg
        .set_max_orphan_input_button_gap(16.0)
        .set_max_interior_blank_void(120.0)
        .set_min_interior_void_ratio(0.3);
    assert_eq!(custom_cfg.get_max_orphan_input_button_gap(), 16.0);
    assert_eq!(custom_cfg.get_max_interior_blank_void(), 120.0);
    assert_eq!(custom_cfg.get_min_interior_void_ratio(), 0.3);
    let region: GhostDiffRegion =
        GhostDiffRegion::new(Some(3), "r".to_string(), AiRect::default(), 1, 1, 10);
    assert_eq!(region.node_index(), Some(3));
    let mut no_fb_rc: RenderConfig = RenderConfig::software();
    let _: &mut RenderConfig = no_fb_rc.set_direct_gpu_present(true);
    let mut no_fb_win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = no_fb_win.set_size(64, 64).set_render(no_fb_rc);
    let mut no_fb_cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = no_fb_cfg.set_window(no_fb_win);
    let _: &mut AppConfig = no_fb_cfg.set_mode(AppMode::Headless);
    let mut no_fb_app: App = App::new(no_fb_cfg).unwrap();
    assert!(UiAnomalyAuditor::audit_framebuffer_ghost_pixels(&no_fb_app, 1).is_err());
    assert!(
        UiAnomalyAuditor::audit_update_no_ghost_pixels(&mut no_fb_app, 1, |_: &mut App| {})
            .is_err()
    );
    let ref_fb: Option<Framebuffer> =
        UiAnomalyAuditor::render_fresh_reference_framebuffer(&no_fb_app);
    assert!(ref_fb.is_some());
    let mut mixed_app: App = headless_app(200, 120);
    let _: NodeId = mixed_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(120.0))
                .background(COLOR_WHITE),
        );
        let mut hid_s: Style = Style::default();
        let _: &mut LayoutStyle = hid_s.get_mut_layout().set_display(Display::None);
        let hid: NodeId = ctx.text("hidden".to_string(), hid_s);
        let portal: NodeId = ctx.portal(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(20.0)),
        );
        let p_txt: NodeId = ctx.text("pt".to_string(), Style::default());
        ctx.append(portal, p_txt);
        let mut pwd_s: InputNodeState = InputNodeState::default();
        let _: &mut InputNodeState = pwd_s.set_password(true).set_value("pw".to_string());
        let pwd: NodeId = ctx.input(
            pwd_s,
            Style::default()
                .width(Length::Number(60.0))
                .height(Length::Number(20.0)),
        );
        ctx.append(root, hid);
        ctx.append(root, portal);
        ctx.append(root, pwd);
        root
    });
    let _: FrameStats = mixed_app.step_frame().unwrap();
    assert!(
        UiAnomalyAuditor::audit_framebuffer_ghost_pixels(&mixed_app, 1)
            .unwrap()
            .is_clean()
    );
    let fb_a: Framebuffer = Framebuffer::allocate(8, 8);
    let fb_small: Framebuffer = Framebuffer::allocate(4, 4);
    let nan_report: GhostPixelDiffReport = UiAnomalyAuditor::compare_framebuffers_for_ghost_pixels(
        Some(&fb_small),
        &fb_a,
        &fb_a,
        &[],
        (f32::NAN, 0, 1),
    );
    assert!(nan_report.is_clean());
    let mut lead_tree: SceneTree = SceneTree::default();
    let l_root: NodeId = lead_tree.get_root();
    lead_tree.set_style(
        l_root,
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(400.0))
            .background(COLOR_WHITE),
    );
    let l_card: NodeId = lead_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(320.0))
            .height(Length::Number(320.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(248, 250, 252))
            .border(1.0, Color::rgb(203, 213, 225)),
    );
    let mut hid_cs: Style = Style::default();
    let _: &mut LayoutStyle = hid_cs.get_mut_layout().set_display(Display::None);
    let hid_c: NodeId = lead_tree.create_view(hid_cs);
    let mut wrap_s: Style = Style::default().column().width(Length::Number(200.0));
    let _: &mut LayoutStyle = wrap_s
        .get_mut_layout()
        .set_margin(Edges::new(220.0, 0.0, 0.0, 0.0));
    let wrap: NodeId = lead_tree.create_view(wrap_s);
    let leaf_v: NodeId = lead_tree.create_view(
        Style::default()
            .width(Length::Number(40.0))
            .height(Length::Number(12.0))
            .background(Color::rgb(10, 20, 30)),
    );
    let inp_c: NodeId = lead_tree.create_input(
        InputNodeState::default(),
        Style::default()
            .width(Length::Number(60.0))
            .height(Length::Number(16.0)),
    );
    let frag_c: NodeId = lead_tree.create_node(NodeKind::Fragment, Style::default());
    lead_tree.append_child(wrap, leaf_v);
    lead_tree.append_child(wrap, inp_c);
    lead_tree.append_child(wrap, frag_c);
    lead_tree.append_child(l_card, hid_c);
    lead_tree.append_child(l_card, wrap);
    lead_tree.append_child(l_root, l_card);
    let _: LayoutStats = layout_eng.compute(&mut lead_tree, viewport);
    let lead_voids: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_interior_blank_voids(&lead_tree, COLOR_WHITE, f32::NAN, f32::NAN);
    assert!(!lead_voids.is_empty());
    let nan_orphans: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_orphan_input_action_buttons(&lead_tree, f32::NAN);
    assert!(nan_orphans.is_empty());
}

fn has_default_interior_blank_void<F>(
    card_style: Style,
    role: Option<A11yRole>,
    populate: F,
) -> bool
where
    F: FnOnce(&mut SceneTree, NodeId),
{
    let viewport: Size = Size::new(412.0, 915.0);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .column()
            .width(Length::Number(412.0))
            .height(Length::Number(915.0))
            .background(COLOR_WHITE),
    );
    let card: NodeId = tree.create_view(card_style);
    if let Some(card_role) = role
        && let Some(node) = tree.get_node_mut(card)
    {
        let _: &mut SceneNode = node.set_a11y(Some(A11yProps::new(card_role, "Card".to_string())));
    }
    populate(&mut tree, card);
    tree.append_child(root, card);
    let mut layout_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_eng.compute(&mut tree, viewport);
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &UiAnomalyAuditConfig::default(),
    );
    report.has_rule(UiAnomalyRule::InteriorBlankVoid)
}

#[test]
fn interior_blank_void_catches_stretched_starter_card_with_small_icon_and_respects_exclusions() {
    let default_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    assert!(default_cfg.get_check_interior_blank_void());
    let mut app: App = headless_app(412, 915);
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(
            Style::default()
                .column()
                .width(Length::Number(412.0))
                .height(Length::Number(915.0))
                .padding(Edges::all(16.0))
                .background(Color::rgb(250, 250, 250)),
        );
        let scroll: NodeId = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let sv: NodeId = tree.create_scroll_view(
                    Style::default()
                        .column()
                        .width(Length::Percent(100.0))
                        .height(Length::Percent(100.0)),
                );
                let card: NodeId = tree.create_view(
                    Style::default()
                        .row()
                        .width(Length::Number(380.0))
                        .height(Length::Number(750.0))
                        .padding(Edges::all(14.0))
                        .background(COLOR_WHITE)
                        .border(1.0, Color::rgb(228, 228, 231))
                        .radius(12.0),
                );
                if let Some(node) = tree.get_node_mut(card) {
                    let _: &mut SceneNode = node.set_a11y(Some(A11yProps::new(
                        A11yRole::Button,
                        "Review Diff".to_string(),
                    )));
                }
                let icon_tile: NodeId = tree.create_view(
                    Style::default()
                        .row()
                        .width(Length::Number(32.0))
                        .height(Length::Number(32.0))
                        .background(Color::rgb(244, 244, 245))
                        .border(1.0, Color::rgb(228, 228, 231))
                        .radius(8.0),
                );
                let icon_canvas: NodeId = tree.create_node(
                    NodeKind::Canvas(CanvasCaching::RetainedStatic),
                    Style::default()
                        .width(Length::Number(16.0))
                        .height(Length::Number(16.0)),
                );
                let text_col: NodeId =
                    tree.create_view(Style::default().column().width(Length::Number(280.0)));
                let title: NodeId = tree.create_node(
                    NodeKind::Text("Review Diff".to_string()),
                    style! {
                        Width::Size(Length::Number(280.0))
                        Height::Size(Length::Number(20.0))
                        Text::Size(Length::Number(14.0))
                        Text::Color(Color::hex(0x18181B))
                    },
                );
                let desc: NodeId = tree.create_node(
                    NodeKind::Text("Inspect workspace Git changes".to_string()),
                    style! {
                        Width::Size(Length::Number(280.0))
                        Height::Size(Length::Number(18.0))
                        Text::Size(Length::Number(12.0))
                        Text::Color(Color::hex(0x52525B))
                    },
                );
                tree.append_child(icon_tile, icon_canvas);
                tree.append_child(text_col, title);
                tree.append_child(text_col, desc);
                tree.append_child(card, icon_tile);
                tree.append_child(card, text_col);
                tree.append_child(sv, card);
                sv
            },
            NodeId::default(),
        );
        ctx.append(root, scroll);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let default_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &default_cfg);
    assert!(default_report.has_rule(UiAnomalyRule::InteriorBlankVoid));
    assert_eq!(
        default_report
            .findings_for_rule(UiAnomalyRule::InteriorBlankVoid)
            .len(),
        1
    );
    let strict_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_app(&app, &UiAnomalyAuditConfig::strict());
    assert!(strict_report.has_rule(UiAnomalyRule::InteriorBlankVoid));
    let mut disabled_cfg: UiAnomalyAuditConfig = default_cfg.clone();
    let _: &mut UiAnomalyAuditConfig = disabled_cfg.set_check_interior_blank_void(false);
    assert!(!disabled_cfg.get_check_interior_blank_void());
    let disabled_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &disabled_cfg);
    assert!(!disabled_report.has_rule(UiAnomalyRule::InteriorBlankVoid));
    let base_card: fn(f32) -> Style = |height: f32| -> Style {
        Style::default()
            .column()
            .width(Length::Number(380.0))
            .height(Length::Number(height))
            .padding(Edges::all(12.0))
            .background(COLOR_WHITE)
            .border(1.0, Color::rgb(203, 213, 225))
            .radius(12.0)
    };
    let add_label: fn(&mut SceneTree, NodeId) = |tree: &mut SceneTree, parent: NodeId| {
        let lbl: NodeId = tree.create_node(
            NodeKind::Text("Heading".to_string()),
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(20.0)),
        );
        tree.append_child(parent, lbl);
    };
    let pixel: ImageBuffer = ImageBuffer::new(1, 1, vec![255u8, 255, 255, 255]);
    assert!(has_default_interior_blank_void(
        base_card(420.0),
        Some(A11yRole::Button),
        |tree: &mut SceneTree, card: NodeId| {
            let img: NodeId = tree.create_image(
                pixel.clone(),
                Style::default()
                    .width(Length::Number(24.0))
                    .height(Length::Number(24.0)),
            );
            tree.append_child(card, img);
            add_label(tree, card);
        },
    ));
    assert!(has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let avatar: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::RetainedStatic),
                Style::default()
                    .width(Length::Number(72.0))
                    .height(Length::Number(72.0)),
            );
            tree.append_child(card, avatar);
            add_label(tree, card);
        },
    ));
    assert!(has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let spark: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
                Style::default()
                    .width(Length::Number(240.0))
                    .height(Length::Number(18.0)),
            );
            tree.append_child(card, spark);
            add_label(tree, card);
        },
    ));
    assert!(has_default_interior_blank_void(
        Style::default()
            .column()
            .width(Length::Number(380.0))
            .height(Length::Number(420.0))
            .padding(Edges::all(12.0))
            .background(Color::rgb(244, 244, 245))
            .radius(12.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
        },
    ));
    assert!(has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let single_in: NodeId = tree.create_input(
                InputNodeState::default(),
                Style::default()
                    .width(Length::Number(260.0))
                    .height(Length::Number(36.0)),
            );
            let mut short_multi: InputNodeState = InputNodeState::default();
            let _: &mut InputNodeState = short_multi.set_multiline(true);
            let short_in: NodeId = tree.create_input(
                short_multi,
                Style::default()
                    .width(Length::Number(260.0))
                    .height(Length::Number(40.0)),
            );
            tree.append_child(card, single_in);
            tree.append_child(card, short_in);
        },
    ));
    assert!(has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
            let same_bg_spacer: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(320.0))
                    .background(COLOR_WHITE)
                    .border(1.0, COLOR_TRANSPARENT),
            );
            let mut hidden_style: Style = Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(120.0));
            let _: &mut LayoutStyle = hidden_style.get_mut_layout().set_display(Display::None);
            let hidden_canvas: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
                hidden_style,
            );
            tree.append_child(card, same_bg_spacer);
            tree.append_child(card, hidden_canvas);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(88.0),
        Some(A11yRole::Button),
        |tree: &mut SceneTree, card: NodeId| {
            let icon: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::RetainedStatic),
                Style::default()
                    .width(Length::Number(16.0))
                    .height(Length::Number(16.0)),
            );
            tree.append_child(card, icon);
            add_label(tree, card);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(250.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(400.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
            let filled: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(200.0))
                    .border(1.0, Color::rgb(203, 213, 225)),
            );
            tree.append_child(card, filled);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(440.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
            let filled: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(170.0))
                    .border(1.0, Color::rgb(203, 213, 225)),
            );
            tree.append_child(card, filled);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let viewport_canvas: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
                Style::default()
                    .width(Length::Number(200.0))
                    .height(Length::Number(100.0)),
            );
            tree.append_child(card, viewport_canvas);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let media_img: NodeId = tree.create_image(
                pixel,
                Style::default()
                    .width(Length::Number(120.0))
                    .height(Length::Number(100.0)),
            );
            tree.append_child(card, media_img);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let scroller: NodeId = tree.create_scroll_view(
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(100.0)),
            );
            add_label(tree, card);
            tree.append_child(card, scroller);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let scroll_view: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(100.0))
                    .overflow(Overflow::Scroll),
            );
            add_label(tree, card);
            tree.append_child(card, scroll_view);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            let mut editor_state: InputNodeState = InputNodeState::default();
            let _: &mut InputNodeState = editor_state.set_multiline(true);
            let editor: NodeId = tree.create_input(
                editor_state,
                Style::default()
                    .width(Length::Number(340.0))
                    .height(Length::Number(120.0)),
            );
            add_label(tree, card);
            tree.append_child(card, editor);
        },
    ));
    assert!(!has_default_interior_blank_void(
        base_card(420.0),
        None,
        |_: &mut SceneTree, _: NodeId| {},
    ));
    assert!(!has_default_interior_blank_void(
        Style::default()
            .column()
            .width(Length::Number(380.0))
            .height(Length::Number(420.0))
            .background(Color::rgb(24, 24, 27)),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
        },
    ));
    assert!(!has_default_interior_blank_void(
        Style::default()
            .column()
            .width(Length::Number(380.0))
            .height(Length::Number(420.0))
            .background(Color::rgb(24, 24, 27))
            .border(1.0, COLOR_TRANSPARENT),
        None,
        |tree: &mut SceneTree, card: NodeId| {
            add_label(tree, card);
        },
    ));
    for exempt_role in [A11yRole::Navigation, A11yRole::Dialog, A11yRole::List] {
        assert!(!has_default_interior_blank_void(
            base_card(420.0),
            Some(exempt_role),
            |tree: &mut SceneTree, card: NodeId| {
                add_label(tree, card);
            },
        ));
    }
}

fn count_default_interior_blank_voids<F>(width: f32, height: f32, build: F) -> usize
where
    F: FnOnce(&mut SceneTree, NodeId),
{
    let viewport: Size = Size::new(width, height);
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    tree.set_style(
        root,
        Style::default()
            .column()
            .width(Length::Number(width))
            .height(Length::Number(height))
            .background(COLOR_WHITE),
    );
    build(&mut tree, root);
    let mut layout_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = layout_eng.compute(&mut tree, viewport);
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_scene_tree(
        &tree,
        viewport,
        SafeAreaInsets::default(),
        COLOR_WHITE,
        &UiAnomalyAuditConfig::default(),
    );
    report
        .findings_for_rule(UiAnomalyRule::InteriorBlankVoid)
        .len()
}

#[test]
fn interior_blank_void_exempts_equal_height_filled_row_siblings_only() {
    fn grid_row_style() -> Style {
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Stretch)
            Width::Size(Length::Percent(100.0))
        }
    }
    fn grid_cell_style() -> Style {
        style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Stretch)
        }
    }
    fn auto_card_style() -> Style {
        style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
            Paint::Background(COLOR_WHITE)
            Paint::Border(Border::new(1.0, Color::rgb(203, 213, 225)))
            Paint::Radius(Length::Number(12.0))
        }
    }
    fn append_short_card(tree: &mut SceneTree, parent: NodeId) -> NodeId {
        let card: NodeId = tree.create_view(auto_card_style());
        let lbl: NodeId = tree.create_node(
            NodeKind::Text("Short".to_string()),
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(20.0)),
        );
        tree.append_child(card, lbl);
        tree.append_child(parent, card);
        card
    }
    fn append_filled_card(tree: &mut SceneTree, parent: NodeId, block_h: f32) {
        let card: NodeId = tree.create_view(auto_card_style());
        let body: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(block_h))
                .border(1.0, Color::rgb(203, 213, 225)),
        );
        tree.append_child(card, body);
        tree.append_child(parent, card);
    }
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let c0: NodeId = tree.create_view(grid_cell_style());
            let c1: NodeId = tree.create_view(grid_cell_style());
            let _: NodeId = append_short_card(tree, c0);
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        0
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let c0: NodeId = tree.create_view(grid_cell_style());
            let c1: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Height::Min(Length::Number(500.0))
                Flex::AlignItems(AlignItems::Stretch)
            });
            let _: NodeId = append_short_card(tree, c0);
            append_filled_card(tree, c1, 248.0);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        0
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let c0: NodeId = tree.create_view(grid_cell_style());
            let c1: NodeId = tree.create_view(grid_cell_style());
            let _: NodeId = append_short_card(tree, c0);
            let media_card: NodeId = tree.create_view(auto_card_style());
            let canvas: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
                Style::default()
                    .width(Length::Number(300.0))
                    .height(Length::Number(474.0)),
            );
            tree.append_child(media_card, canvas);
            tree.append_child(c1, media_card);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        0
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let card: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(360.0))
                Space::Padding(Edges::all(12.0))
                Paint::Background(COLOR_WHITE)
                Paint::Border(Border::new(1.0, Color::rgb(203, 213, 225)))
            });
            let lbl: NodeId = tree.create_node(
                NodeKind::Text("Direct".to_string()),
                Style::default()
                    .width(Length::Number(120.0))
                    .height(Length::Number(20.0)),
            );
            tree.append_child(card, lbl);
            tree.append_child(row, card);
            let canvas: NodeId = tree.create_node(
                NodeKind::Canvas(CanvasCaching::DynamicPerFrame),
                Style::default()
                    .width(Length::Number(300.0))
                    .height(Length::Number(500.0)),
            );
            tree.append_child(row, canvas);
            tree.append_child(root, row);
        }),
        0
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let c0: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(300.0))
                Height::Min(Length::Number(500.0))
                Flex::AlignItems(AlignItems::Stretch)
            });
            let _: NodeId = append_short_card(tree, c0);
            let hidden: NodeId = tree.create_view(style! {
                Layout::Display(Display::None)
                Width::Size(Length::Number(200.0))
                Height::Size(Length::Number(500.0))
            });
            let mut inv_style: Style = Style::default()
                .width(Length::Number(200.0))
                .height(Length::Number(500.0));
            let _: &mut PaintStyle = inv_style.get_mut_paint().set_opacity(0.0);
            let inv: NodeId = tree.create_view(inv_style);
            let portal: NodeId = tree.create_node(
                NodeKind::Portal,
                Style::default()
                    .width(Length::Number(200.0))
                    .height(Length::Number(500.0)),
            );
            let fixed: NodeId = tree.create_view(style! {
                Layout::Position(Position::Fixed)
                Width::Size(Length::Number(200.0))
                Height::Size(Length::Number(500.0))
            });
            let abs: NodeId = tree.create_view(style! {
                Layout::Position(Position::Absolute)
                Width::Size(Length::Number(200.0))
                Height::Size(Length::Number(500.0))
            });
            let zero_w: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(0.0))
                    .height(Length::Number(500.0)),
            );
            let shorter: NodeId = tree.create_view(style! {
                Flex::AlignSelf(AlignSelf::Start)
                Width::Size(Length::Number(100.0))
                Height::Size(Length::Number(100.0))
            });
            let divider: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(4.0))
                    .height(Length::Number(500.0))
                    .background(Color::rgb(203, 213, 225)),
            );
            tree.append_child(row, c0);
            tree.append_child(row, hidden);
            tree.append_child(row, inv);
            tree.append_child(row, portal);
            tree.append_child(row, fixed);
            tree.append_child(row, abs);
            tree.append_child(row, zero_w);
            tree.append_child(row, shorter);
            tree.append_child(row, divider);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let empty_cell: fn() -> Style = || -> Style {
                style! {
                    Flex::Direction(FlexDirection::Column)
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Flex::Basis(Length::Number(0.0))
                    Height::Min(Length::Number(500.0))
                    Flex::AlignItems(AlignItems::Stretch)
                }
            };
            let c0: NodeId = tree.create_view(empty_cell());
            let c1: NodeId = tree.create_view(empty_cell());
            let _: NodeId = append_short_card(tree, c0);
            let _: NodeId = append_short_card(tree, c1);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        2
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Stretch)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(500.0))
            });
            let c0: NodeId = tree.create_view(grid_cell_style());
            let c1: NodeId = tree.create_view(grid_cell_style());
            let _: NodeId = append_short_card(tree, c0);
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let fixed_card: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(360.0))
                Height::Size(Length::Number(500.0))
                Space::Padding(Edges::all(12.0))
                Paint::Background(COLOR_WHITE)
                Paint::Border(Border::new(1.0, Color::rgb(203, 213, 225)))
            });
            let lbl: NodeId = tree.create_node(
                NodeKind::Text("Fixed".to_string()),
                Style::default()
                    .width(Length::Number(120.0))
                    .height(Length::Number(20.0)),
            );
            tree.append_child(fixed_card, lbl);
            let c1: NodeId = tree.create_view(grid_cell_style());
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, fixed_card);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let lead_card: NodeId = tree.create_view(auto_card_style());
            let lbl: NodeId = tree.create_node(
                NodeKind::Text("Pushed".to_string()),
                style! {
                    Width::Size(Length::Number(120.0))
                    Height::Size(Length::Number(20.0))
                    Space::Margin(Edges::new(340.0, 0.0, 0.0, 0.0))
                },
            );
            tree.append_child(lead_card, lbl);
            let c0: NodeId = tree.create_view(grid_cell_style());
            let c1: NodeId = tree.create_view(grid_cell_style());
            tree.append_child(c0, lead_card);
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, c0);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let padded_cell: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Flex::Basis(Length::Number(0.0))
                Space::Padding(Edges::all(20.0))
                Flex::AlignItems(AlignItems::Stretch)
            });
            let _: NodeId = append_short_card(tree, padded_cell);
            let c1: NodeId = tree.create_view(grid_cell_style());
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, padded_cell);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let two_child_cell: NodeId = tree.create_view(grid_cell_style());
            let _: NodeId = append_short_card(tree, two_child_cell);
            let caption: NodeId = tree.create_node(
                NodeKind::Text("Note".to_string()),
                Style::default()
                    .width(Length::Number(100.0))
                    .height(Length::Number(16.0)),
            );
            tree.append_child(two_child_cell, caption);
            let c1: NodeId = tree.create_view(grid_cell_style());
            append_filled_card(tree, c1, 474.0);
            tree.append_child(row, two_child_cell);
            tree.append_child(row, c1);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(800.0, 700.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(grid_row_style());
            let abs_card: NodeId = tree.create_view(style! {
                Layout::Position(Position::Absolute)
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(300.0))
                Height::Min(Length::Number(460.0))
                Space::Padding(Edges::all(12.0))
                Paint::Background(COLOR_WHITE)
                Paint::Border(Border::new(1.0, Color::rgb(203, 213, 225)))
            });
            let lbl: NodeId = tree.create_node(
                NodeKind::Text("Abs".to_string()),
                Style::default()
                    .width(Length::Number(100.0))
                    .height(Length::Number(20.0)),
            );
            tree.append_child(abs_card, lbl);
            tree.append_child(row, abs_card);
            append_filled_card(tree, row, 474.0);
            tree.append_child(root, row);
        }),
        1
    );
    assert_eq!(
        count_default_interior_blank_voids(400.0, 1000.0, |tree: &mut SceneTree, root: NodeId| {
            let row: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Row)
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Stretch)
                Width::Size(Length::Number(400.0))
            });
            let top_cell: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(380.0))
            });
            append_filled_card(tree, top_cell, 374.0);
            let bot_cell: NodeId = tree.create_view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(380.0))
                Height::Min(Length::Number(400.0))
                Flex::AlignItems(AlignItems::Stretch)
            });
            let _: NodeId = append_short_card(tree, bot_cell);
            tree.append_child(row, top_cell);
            tree.append_child(row, bot_cell);
            tree.append_child(root, row);
        }),
        1
    );
}

#[test]
fn arabic_cursive_shaped_text_passes_native_box_fit_and_flags_narrow_overflow() {
    let style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_color(Color::rgb(15, 23, 42));
    assert!(
        SystemFontInfo::measure_complex_shaped_line_width("Settings", style, 2.0, true).is_none()
    );
    let region: Rect = Rect::new(0.0, 0.0, 400.0, 200.0);
    for (use_native, scale) in [(true, 2.0f32), (false, 1.0f32)] {
        for sample in ["العربية", "Lang: العربية (ar)"] {
            let shaped_w: f32 =
                SystemFontInfo::measure_complex_shaped_line_width(sample, style, scale, use_native)
                    .expect("expected complex shaped width");
            let measured: TextLayoutResult =
                SystemFontInfo::with_native_text_metrics(use_native, scale, || {
                    DeterministicTextMeasurer.measure(sample, style, None)
                });
            let box_w: f32 = measured.get_size().get_width();
            assert!((shaped_w - box_w).abs() < 0.05);
            let mut fit_dl: DisplayList = DisplayList::default();
            fit_dl.push(DrawCommand::TextRun {
                rect: Rect::new(12.0, 12.0, box_w, measured.get_line_height_px()),
                text: sample.to_string(),
                style,
            });
            fit_dl.push(DrawCommand::TextRun {
                rect: Rect::new(12.0, 48.0, 120.0, measured.get_line_height_px()),
                text: "Settings".to_string(),
                style,
            });
            let fit_findings: Vec<UiAnomalyFinding> =
                UiAnomalyAuditor::audit_text_native_box_fit_with_mode(
                    &fit_dl, region, scale, 1.0, use_native,
                );
            assert!(
                fit_findings.is_empty(),
                "expected 0 overflow findings for `{sample}` (use_native={use_native}), got {fit_findings:?}"
            );
        }
        let mut narrow_dl: DisplayList = DisplayList::default();
        narrow_dl.push(DrawCommand::TextRun {
            rect: Rect::new(12.0, 12.0, 2.0, 20.0),
            text: "العربية".to_string(),
            style,
        });
        let narrow_findings: Vec<UiAnomalyFinding> =
            UiAnomalyAuditor::audit_text_native_box_fit_with_mode(
                &narrow_dl, region, scale, 1.0, use_native,
            );
        assert_eq!(narrow_findings.len(), 1);
        assert_eq!(
            narrow_findings[0].get_rule(),
            UiAnomalyRule::TextNativeBoxOverflow
        );
    }
}

#[test]
fn fullscreen_state_parity_catches_desync_and_passes_matched_portal_and_window_state() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    let mut app: App = headless_app(640, 400);
    let fs_open: Signal<bool> = Signal::new(false);
    let mount_sig: Signal<bool> = fs_open;
    let _: NodeId = app.mount(move || {
        let ctx: Context = Context::current();
        EuvFullscreenContext::bind(&ctx);
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_WHITE)
        };
        let portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Layout::Display(Display::None)
            Interact::PointerEvents(PointerEvents::None)
            Paint::Opacity(Opacity::Number(0.0))
            Paint::Background(Color::hex(0x0F172A))
        };
        let text_style: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Color(COLOR_WHITE)
        };
        let mut portal_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                portal {
                    node_ref: portal_id
                    style: portal_style
                    text {
                        style: text_style
                        "Fullscreen Surface"
                    }
                }
            }
        };
        let scene_handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) =
            Scope::run(|_: Scope| {
                Effect::new(move || {
                    let open: bool = mount_sig.get();
                    scene_handle.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(node_mut) = tree.get_node_mut(portal_id) {
                                let st: &mut Style = node_mut.get_mut_style();
                                let _: &mut LayoutStyle = st
                                    .get_mut_layout()
                                    .set_display(if open { Display::Flex } else { Display::None });
                                let _: &mut PaintStyle = st
                                    .get_mut_paint()
                                    .set_pointer_events(if open {
                                        PointerEvents::Auto
                                    } else {
                                        PointerEvents::None
                                    })
                                    .set_opacity(if open { 1.0 } else { 0.0 });
                                tree.mark_dirty(portal_id, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let clean_closed: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(
        clean_closed
            .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
            .is_empty()
    );
    let snap_closed: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(&app, false);
    assert!(!snap_closed.get_window().get_immersive_fullscreen());
    assert_eq!(
        snap_closed.get_window().get_window_fullscreen_mode(),
        "Windowed"
    );
    assert_eq!(snap_closed.get_window().get_visible_fullscreen_portals(), 0);
    let _: bool = fs_open.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let orphan_portal: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(orphan_portal.has_rule(UiAnomalyRule::FullscreenStateParity));
    app.set_immersive_fullscreen(true);
    let _: FrameStats = app.step_frame().unwrap();
    let clean_open: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(
        clean_open
            .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
            .is_empty()
    );
    let snap_open: AiRuntimeSnapshot = AiSchemaProtocol::snapshot(&app, false);
    assert!(snap_open.get_window().get_immersive_fullscreen());
    assert_eq!(
        snap_open.get_window().get_window_fullscreen_mode(),
        "Borderless"
    );
    assert_eq!(snap_open.get_window().get_visible_fullscreen_portals(), 1);
    let _: bool = fs_open.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    let stuck_immersive: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(stuck_immersive.has_rule(UiAnomalyRule::FullscreenStateParity));
    app.set_immersive_fullscreen(false);
    let _: FrameStats = app.step_frame().unwrap();
    let restored: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(
        restored
            .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
            .is_empty()
    );
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn excessive_backdrop_blur_inspects_portal_slice_and_flags_large_overlay_blur_only() {
    let viewport: Size = Size::new(800.0, 600.0);
    let mut bad_dl: DisplayList = DisplayList::default();
    bad_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 800.0, 600.0),
        radius: CornerRadius::all(0.0),
        color: COLOR_WHITE,
        border: Border::default(),
    });
    let _: &mut DisplayList = bad_dl.set_portal_split_index(1);
    bad_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 800.0, 600.0),
        radius: CornerRadius::all(0.0),
        blur_radius: 16.0,
    });
    let bad_findings: Vec<UiAnomalyFinding> = UiAnomalyAuditor::audit_excessive_backdrop_blur(
        &bad_dl,
        viewport,
        ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO,
    );
    assert_eq!(bad_findings.len(), 1);
    assert_eq!(
        bad_findings[0].get_rule(),
        UiAnomalyRule::ExcessiveBackdropBlur
    );
    let mut small_portal_dl: DisplayList = DisplayList::default();
    small_portal_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 800.0, 600.0),
        radius: CornerRadius::all(0.0),
        color: COLOR_WHITE,
        border: Border::default(),
    });
    let _: &mut DisplayList = small_portal_dl.set_portal_split_index(1);
    small_portal_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 800.0, 56.0),
        radius: CornerRadius::all(0.0),
        blur_radius: 12.0,
    });
    let small_findings: Vec<UiAnomalyFinding> = UiAnomalyAuditor::audit_excessive_backdrop_blur(
        &small_portal_dl,
        viewport,
        ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO,
    );
    assert!(small_findings.is_empty());
    let mut base_only_dl: DisplayList = DisplayList::default();
    base_only_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(0.0, 0.0, 600.0, 400.0),
        radius: CornerRadius::all(0.0),
        blur_radius: 12.0,
    });
    let _: &mut DisplayList = base_only_dl.set_portal_split_index(1);
    let base_findings: Vec<UiAnomalyFinding> = UiAnomalyAuditor::audit_excessive_backdrop_blur(
        &base_only_dl,
        viewport,
        ANOMALY_DEFAULT_MAX_PORTAL_BLUR_AREA_RATIO,
    );
    assert!(base_findings.is_empty());
}

#[test]
fn occluded_portal_control_and_realistic_click_catch_occluder_and_pass_clear_button() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    let mut app: App = headless_app(640, 400);
    let cover_visible: Signal<bool> = Signal::new(true);
    let clicked_count: Signal<u32> = Signal::new(0);
    let cover_mount: Signal<bool> = cover_visible;
    let click_mount: Signal<u32> = clicked_count;
    let _: NodeId = app.mount(move || {
        let ctx: Context = Context::current();
        EuvFullscreenContext::bind(&ctx);
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(Color::hex(0x0F172A))
        };
        let portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Paint::Background(Color::hex(0x0F172A))
        };
        let blocker_style: Style = style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(20))
            Interact::PointerEvents(PointerEvents::Auto)
            Paint::Background(Color::rgba(0, 0, 0, 40))
        };
        let exit_btn: NodeId = EuvFullscreenButton::exit(tokens)
            .on_click(move |_| {
                let _: bool = click_mount.set(click_mount.get_untracked() + 1);
            })
            .render();
        let mut blocker_id: NodeId = NodeId::default();
        let mut portal_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                portal {
                    node_ref: portal_id
                    style: portal_style
                    { exit_btn }
                    view {
                        node_ref: blocker_id
                        style: blocker_style
                    }
                }
            }
        };
        let scene_handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let show_cover: bool = cover_mount.get();
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(node_mut) = tree.get_node_mut(blocker_id) {
                            let st: &mut Style = node_mut.get_mut_style();
                            let _: &mut LayoutStyle =
                                st.get_mut_layout().set_display(if show_cover {
                                    Display::Flex
                                } else {
                                    Display::None
                                });
                            tree.mark_dirty(blocker_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        let _: bool = EuvFullscreenContext::enter_for_portal(&ctx, portal_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let occluded_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(occluded_report.has_rule(UiAnomalyRule::OccludedInteractiveControl));
    let occluded_click: ClickAuditResult = UiAutomator::new(&mut app)
        .click_button_by_label_realistic(FULLSCREEN_BTN_EXIT_LABEL, 2)
        .unwrap();
    assert!(!occluded_click.passed());
    assert!(occluded_click.get_occluded());
    assert_eq!(clicked_count.get_untracked(), 0);
    let _: bool = cover_visible.set(false);
    let _: FrameStats = app.step_frame().unwrap();
    let clear_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(
        clear_report
            .findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
            .is_empty()
    );
    let clear_click: ClickAuditResult = UiAutomator::new(&mut app)
        .click_button_by_label_realistic(FULLSCREEN_BTN_EXIT_LABEL, 3)
        .unwrap();
    assert!(clear_click.passed());
    assert!(!clear_click.get_occluded());
    assert!(clear_click.get_stable_during_hold());
    assert!(clear_click.hover_hit_node_value().is_some());
    assert!(clear_click.hold_hit_node_value().is_some());
    assert_eq!(clicked_count.get_untracked(), 1);
    let direct_click: ClickAuditResult = UiAutomator::new(&mut app)
        .click_realistic(Point::new(clear_click.get_x(), clear_click.get_y()), 2)
        .unwrap();
    assert!(direct_click.passed());
    assert_eq!(clicked_count.get_untracked(), 2);
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn audit_idle_settle_flags_continuous_dirty_frames_and_passes_static_surface() {
    ReactiveRuntime::reset();
    let mut static_app: App = headless_app(320, 200);
    let _: NodeId = static_app.mount(|| {
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_WHITE)
        };
        let label_style: Style = style! {
            Text::Size(Length::Number(14.0))
            Text::Color(Color::hex(0x0F172A))
        };
        view! {
            column {
                style: root_style
                text {
                    style: label_style
                    "Static Idle Surface"
                }
            }
        }
    });
    let _: FrameStats = static_app.step_frame().unwrap();
    let clean_idle: UiAnomalyReport =
        UiAnomalyAuditor::audit_idle_settle(&mut static_app, 6, 6, 0.0);
    assert!(
        clean_idle
            .findings_for_rule(UiAnomalyRule::ContinuousDirtyFrames)
            .is_empty()
    );
    ReactiveRuntime::reset();
    let mut dirty_app: App = headless_app(320, 200);
    let _: NodeId = dirty_app.mount(|| {
        let ctx: Context = Context::current();
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_WHITE)
        };
        let mut animated_box: NodeId = NodeId::default();
        let box_style: Style = style! {
            Width::Size(Length::Number(40.0))
            Height::Size(Length::Number(40.0))
            Paint::Background(Color::hex(0x2563EB))
        };
        let root: NodeId = view! {
            column {
                style: root_style
                view {
                    node_ref: animated_box
                    style: box_style
                }
            }
        };
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut tr: NodeTransition = NodeTransition::for_node(animated_box);
                let _: &mut NodeTransition = tr
                    .set_duration(60.0)
                    .set_from_opacity(0.2)
                    .set_to_opacity(1.0)
                    .set_easing(MOTION_EASE_ENTER);
                tree.start_transition(tr);
            },
            (),
        );
        root
    });
    let _: FrameStats = dirty_app.step_frame().unwrap();
    let dirty_idle: UiAnomalyReport =
        UiAnomalyAuditor::audit_idle_settle(&mut dirty_app, 4, 6, 0.0);
    assert!(dirty_idle.has_rule(UiAnomalyRule::ContinuousDirtyFrames));
    ReactiveRuntime::reset();
}

fn step_scrollbar_frames(app: &mut App, count: usize) -> FrameStats {
    let mut last: FrameStats = FrameStats::default();
    for _ in 0..count {
        last = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    last
}

fn count_active_scroll_axes(app: &App, portal_only: bool) -> (usize, usize) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut v_count: usize = 0;
            let mut h_count: usize = 0;
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive()
                    || node.style_ref().layout_ref().get_overflow() != Overflow::Scroll
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if portal_only {
                    let mut in_portal: bool = false;
                    let mut cur: Option<NodeId> = Some(nid);
                    while let Some(cid) = cur {
                        let Some(cn) = tree.get_node(cid) else {
                            break;
                        };
                        if matches!(cn.get_kind(), NodeKind::Portal)
                            || cn.style_ref().layout_ref().get_position() == Position::Fixed
                        {
                            in_portal = true;
                            break;
                        }
                        cur = cn.parent_id();
                    }
                    if !in_portal {
                        continue;
                    }
                }
                let lb: LayoutBox = node.get_layout_box();
                let vw: f32 = lb.get_content_bounds().get_width().max(1.0);
                let vh: f32 = lb.get_content_bounds().get_height().max(1.0);
                let tw: f32 = lb.get_content_size().get_width();
                let th: f32 = node
                    .virtual_scroll_metrics()
                    .map(|(_, vh_m): (f32, f32)| vh_m)
                    .unwrap_or_else(|| lb.get_content_size().get_height());
                if (th - vh).max(0.0) > 1.0 {
                    v_count += 1;
                }
                if (tw - vw).max(0.0) > 1.0 {
                    h_count += 1;
                }
            }
            (v_count, h_count)
        },
        (0, 0),
    )
}

fn click_visible_fullscreen_enter(app: &mut App) {
    let selector: UiSelector = UiSelector::All(vec![
        UiSelector::ByRole("Button".to_string()),
        UiSelector::ByA11yLabel(FULLSCREEN_BTN_ENTER_LABEL.to_string()),
    ]);
    let matches: Vec<AiLayoutNode> = UiAutomator::new(app).query_all(&selector);
    let target: AiLayoutNode = matches
        .into_iter()
        .find(|node: &AiLayoutNode| {
            let c: Point = node.get_screen_bounds().center();
            c.get_x() >= 0.0 && c.get_x() <= 1280.0 && c.get_y() >= 0.0 && c.get_y() <= 800.0
        })
        .expect("visible fullscreen enter button");
    let click_res: ClickAuditResult = UiAutomator::new(app)
        .click_realistic(target.get_screen_bounds().center(), 2)
        .unwrap();
    assert!(
        click_res.passed(),
        "fullscreen enter click failed: {click_res:?}"
    );
    let _: FrameStats = step_scrollbar_frames(app, 6);
}

#[test]
fn scrollbar_alignment_fullscreen_code_block_short_and_tall_after_background_scroll() {
    let wide_segment: &str = "let very_long_identifier_for_horizontal_scroll_verification_alpha_beta_gamma_delta_epsilon_zeta_eta_theta_iota_kappa: usize = 1234567890_usize.wrapping_add(9876543210);";
    let short_code: String =
        format!("fn short_wide_block() {{\n    {wide_segment}\n    println!(\"done\");\n}}");
    let mut tall_lines: Vec<String> = Vec::with_capacity(120);
    for line_no in 1..=120usize {
        tall_lines.push(format!(
            "    let row_{line_no:03}: usize = {line_no}; // {wide_segment}"
        ));
    }
    let tall_code: String = format!("fn tall_wide_block() {{\n{}\n}}", tall_lines.join("\n"));
    let cases: [(&str, &str); 2] = [("short", short_code.as_str()), ("tall", tall_code.as_str())];
    let bg_scroll_offsets: [f32; 2] = [700.0, 950.0];
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    for (case_label, source_code) in cases {
        for bg_scroll_y in bg_scroll_offsets {
            ReactiveRuntime::reset();
            EuvFullscreenContext::reset();
            ThemeTokens::set_reduced_motion(true);
            let mut app: App = headless_app(1280, 800);
            let page_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let page_scroll_writer: Rc<Cell<NodeId>> = Rc::clone(&page_scroll_cell);
            let code_owned: String = source_code.to_string();
            let _: NodeId = app.mount(move || {
                let tokens: ThemeTokens =
                    ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
                let page_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Percent(100.0))
                    Flex::Direction(FlexDirection::Column)
                    Space::Padding(Edges::all(24.0))
                    Space::Gap(Length::Number(16.0))
                    Layout::Overflow(Overflow::Scroll)
                    Paint::Background(COLOR_WHITE)
                };
                let spacer_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(900.0))
                    Flex::Shrink(FlexFactor::None)
                };
                let code_node: NodeId = EuvCodeBlock::new(code_owned.clone(), tokens)
                    .language("rust")
                    .max_height(260.0)
                    .mount();
                let mut page_scroll: NodeId = NodeId::default();
                let root: NodeId = view! {
                    scroll {
                        node_ref: page_scroll
                        style: page_st
                        view {
                            style: spacer_st
                        }
                        { code_node }
                        view {
                            style: spacer_st
                        }
                    }
                };
                page_scroll_writer.set(page_scroll);
                root
            });
            let _: FrameStats = step_scrollbar_frames(&mut app, 4);
            let page_sc: NodeId = page_scroll_cell.get();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(page_sc, Point::new(0.0, bg_scroll_y));
                },
                (),
            );
            let _: FrameStats = step_scrollbar_frames(&mut app, 4);
            click_visible_fullscreen_enter(&mut app);
            assert!(
                EuvFullscreenContext::is_active(),
                "{case_label} (bg_scroll_y={bg_scroll_y}): fullscreen did not open"
            );
            let (v_axes, h_axes): (usize, usize) = count_active_scroll_axes(&app, true);
            assert!(
                h_axes >= 1,
                "{case_label} (bg_scroll_y={bg_scroll_y}): expected active horizontal scrollbar in fullscreen portal"
            );
            if case_label == "tall" {
                assert!(
                    v_axes >= 1,
                    "{case_label} (bg_scroll_y={bg_scroll_y}): expected active vertical scrollbar in fullscreen portal"
                );
            }
            let static_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
            let static_sb: Vec<UiAnomalyFinding> =
                static_report.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift);
            assert!(
                static_sb.is_empty(),
                "{case_label} (bg_scroll_y={bg_scroll_y}): static scrollbar drift: {static_sb:?}"
            );
            let inv_report: UiAnomalyReport =
                UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut app);
            let inv_sb: Vec<UiAnomalyFinding> =
                inv_report.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift);
            assert!(
                inv_sb.is_empty(),
                "{case_label} (bg_scroll_y={bg_scroll_y}): scroll invariance drift: {inv_sb:?}"
            );
            let close_res: ClickAuditResult = UiAutomator::new(&mut app)
                .click_button_by_label_realistic("Close", 2)
                .unwrap();
            assert!(close_res.passed());
            let _: FrameStats = step_scrollbar_frames(&mut app, 4);
            ThemeTokens::set_reduced_motion(false);
            EuvOverlayStack::clear();
            EuvFullscreenContext::reset();
            ReactiveRuntime::reset();
        }
    }
}

#[test]
fn scrollbar_alignment_fullscreen_table_markdown_table_echart_mermaid_and_diff_viewer() {
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut table_app: App = headless_app(1280, 800);
    let _: NodeId = table_app.mount(|| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let headers: Vec<String> = (1..=14usize)
            .map(|c: usize| format!("Metric Column {c:02} Extended Header"))
            .collect();
        let rows: Vec<Vec<String>> = (1..=45usize)
            .map(|r: usize| {
                (1..=14usize)
                    .map(|c: usize| format!("Row-{r:02}-Col-{c:02}-Payload-Value"))
                    .collect()
            })
            .collect();
        let table_node: NodeId = EuvTable::new(headers, rows, tokens).mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        };
        view! {
            column {
                style: host_st
                { table_node }
            }
        }
    });
    let _: FrameStats = step_scrollbar_frames(&mut table_app, 4);
    click_visible_fullscreen_enter(&mut table_app);
    assert!(EuvFullscreenContext::is_active());
    let (tbl_v, tbl_h): (usize, usize) = count_active_scroll_axes(&table_app, true);
    assert!(
        tbl_v >= 1 && tbl_h >= 1,
        "EuvTable fullscreen must overflow both axes"
    );
    let table_static: UiAnomalyReport = UiAnomalyAuditor::audit_app(&table_app, &cfg);
    assert!(
        table_static
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvTable fullscreen static drift: {:?}",
        table_static.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    let table_inv: UiAnomalyReport =
        UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut table_app);
    assert!(
        table_inv
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvTable fullscreen invariance drift: {:?}",
        table_inv.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    drop(table_app);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
    let mut md_table_app: App = headless_app(1280, 800);
    let _: NodeId = md_table_app.mount(|| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let headers: Vec<String> = (1..=14usize)
            .map(|c: usize| format!("Markdown Col {c:02} Extended"))
            .collect();
        let aligns: Vec<EuvMarkdownAlign> = vec![EuvMarkdownAlign::Left; 14];
        let rows: Vec<Vec<String>> = (1..=45usize)
            .map(|r: usize| {
                (1..=14usize)
                    .map(|c: usize| format!("Cell-{r:02}-{c:02}-WideContentData"))
                    .collect()
            })
            .collect();
        let md_tbl: NodeId = EuvMarkdownTable::new(headers, aligns, rows, tokens).mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(20.0))
            Layout::Overflow(Overflow::Scroll)
            Paint::Background(COLOR_WHITE)
        };
        view! {
            scroll {
                style: host_st
                { md_tbl }
            }
        }
    });
    let _: FrameStats = step_scrollbar_frames(&mut md_table_app, 4);
    click_visible_fullscreen_enter(&mut md_table_app);
    assert!(EuvFullscreenContext::is_active());
    let (md_v, md_h): (usize, usize) = count_active_scroll_axes(&md_table_app, true);
    assert!(
        md_v >= 1 && md_h >= 1,
        "EuvMarkdownTable fullscreen must overflow both axes"
    );
    let md_tbl_static: UiAnomalyReport = UiAnomalyAuditor::audit_app(&md_table_app, &cfg);
    assert!(
        md_tbl_static
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvMarkdownTable fullscreen static drift: {:?}",
        md_tbl_static.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    let md_tbl_inv: UiAnomalyReport =
        UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut md_table_app);
    assert!(
        md_tbl_inv
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvMarkdownTable fullscreen invariance drift: {:?}",
        md_tbl_inv.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    drop(md_table_app);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
    let mut chart_app: App = headless_app(1280, 800);
    let _: NodeId = chart_app.mount(|| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let chart_opt: EuvChartOption = EuvChartOption::default()
            .title(EuvChartTitle::new("Zoomed Scrollbar Audit"))
            .toolbox(EuvChartToolbox::default())
            .x_axis(EuvChartAxis::category(vec![
                "Q1".to_string(),
                "Q2".to_string(),
                "Q3".to_string(),
                "Q4".to_string(),
            ]))
            .y_axis(EuvChartAxis::default())
            .add_series(EuvChartSeries::new(
                "Latency",
                EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![
                    12.0, 18.0, 14.0, 22.0,
                ])),
            ));
        let chart_node: NodeId = EuvEChart::new(chart_opt, tokens)
            .style(style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(280.0))
            })
            .mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        };
        view! {
            column {
                style: host_st
                { chart_node }
            }
        }
    });
    let _: FrameStats = step_scrollbar_frames(&mut chart_app, 4);
    click_visible_fullscreen_enter(&mut chart_app);
    assert!(EuvFullscreenContext::is_active());
    for _ in 0..4usize {
        let zoom_click: ClickAuditResult = UiAutomator::new(&mut chart_app)
            .click_button_by_label_realistic("Zoom In", 2)
            .unwrap();
        assert!(
            zoom_click.passed(),
            "chart zoom click failed: {zoom_click:?}"
        );
        let _: FrameStats = step_scrollbar_frames(&mut chart_app, 2);
    }
    let (chart_v, chart_h): (usize, usize) = count_active_scroll_axes(&chart_app, true);
    assert!(
        chart_v >= 1 && chart_h >= 1,
        "EuvEChart zoomed fullscreen must overflow both axes"
    );
    let chart_static: UiAnomalyReport = UiAnomalyAuditor::audit_app(&chart_app, &cfg);
    assert!(
        chart_static
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvEChart zoomed fullscreen static drift: {:?}",
        chart_static.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    let chart_inv: UiAnomalyReport =
        UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut chart_app);
    assert!(
        chart_inv
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvEChart zoomed fullscreen invariance drift: {:?}",
        chart_inv.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    drop(chart_app);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
    let mut mermaid_app: App = headless_app(1280, 800);
    let _: NodeId = mermaid_app.mount(|| {
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let wide_diagram: String = "flowchart LR\nS1[Stage One Ingress] --> S2[Stage Two Validation] --> S3[Stage Three Planner] --> S4[Stage Four Layout] --> S5[Stage Five Paint] --> S6[Stage Six Composite] --> S7[Stage Seven Present] --> S8[Stage Eight Verify] --> S9[Stage Nine Archive]".to_string();
        let mermaid_node: NodeId = EuvMermaid::new(wide_diagram, tokens).mount();
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(20.0))
            Paint::Background(COLOR_WHITE)
        };
        view! {
            column {
                style: host_st
                { mermaid_node }
            }
        }
    });
    let _: FrameStats = step_scrollbar_frames(&mut mermaid_app, 4);
    click_visible_fullscreen_enter(&mut mermaid_app);
    assert!(EuvFullscreenContext::is_active());
    let mermaid_zoom_sel: UiSelector = UiSelector::All(vec![
        UiSelector::ByRole("Button".to_string()),
        UiSelector::ByA11yLabel("Zoom in".to_string()),
    ]);
    if !UiAutomator::new(&mut mermaid_app)
        .query_all(&mermaid_zoom_sel)
        .is_empty()
    {
        for _ in 0..3usize {
            let _: Result<ClickAuditResult, AutomationError> =
                UiAutomator::new(&mut mermaid_app).click_button_by_label_realistic("Zoom in", 2);
            let _: FrameStats = step_scrollbar_frames(&mut mermaid_app, 2);
        }
    }
    let (_, mermaid_h): (usize, usize) = count_active_scroll_axes(&mermaid_app, true);
    assert!(
        mermaid_h >= 1,
        "EuvMermaid fullscreen must overflow horizontally"
    );
    let mermaid_static: UiAnomalyReport = UiAnomalyAuditor::audit_app(&mermaid_app, &cfg);
    assert!(
        mermaid_static
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvMermaid fullscreen static drift: {:?}",
        mermaid_static.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    let mermaid_inv: UiAnomalyReport =
        UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut mermaid_app);
    assert!(
        mermaid_inv
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "EuvMermaid fullscreen invariance drift: {:?}",
        mermaid_inv.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    drop(mermaid_app);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
    let wide_old_line: &str = "let alpha_previous_configuration_value_long_identifier_for_diff_hscroll_testing_case_01: usize = 1000000000_usize.wrapping_add(2000000000).wrapping_add(3000000000).wrapping_add(4000000000).wrapping_add(5000000000).wrapping_add(6000000000).wrapping_add(7000000000).wrapping_add(8000000000);";
    let wide_new_line: &str = "let alpha_updated_configuration_value_long_identifier_for_diff_hscroll_testing_case_02: usize = 4000000000_usize.wrapping_add(5000000000).wrapping_add(6000000000).wrapping_add(7000000000).wrapping_add(8000000000).wrapping_add(9000000000).wrapping_add(1000000000).wrapping_add(2000000000);";
    let short_old: String =
        format!("{wide_old_line}\nlet keep_a: i32 = 1;\nlet keep_b: i32 = 2;\n");
    let short_new: String =
        format!("{wide_new_line}\nlet keep_a: i32 = 1;\nlet keep_b: i32 = 3;\n");
    let mut tall_old_lines: Vec<String> = Vec::with_capacity(110);
    let mut tall_new_lines: Vec<String> = Vec::with_capacity(110);
    for idx in 1..=110usize {
        tall_old_lines.push(format!(
            "let old_item_{idx:03}: usize = {idx}; // {wide_old_line}"
        ));
        if idx % 4 == 0 {
            tall_new_lines.push(format!(
                "let new_item_{idx:03}: usize = {}; // {wide_new_line}",
                idx + 1
            ));
        } else {
            tall_new_lines.push(format!(
                "let old_item_{idx:03}: usize = {idx}; // {wide_old_line}"
            ));
        }
    }
    let tall_old: String = tall_old_lines.join("\n");
    let tall_new: String = tall_new_lines.join("\n");
    let diff_cases: [(&str, &str, &str, DiffViewMode); 4] = [
        (
            "short_unified",
            short_old.as_str(),
            short_new.as_str(),
            DiffViewMode::Unified,
        ),
        (
            "short_sbs",
            short_old.as_str(),
            short_new.as_str(),
            DiffViewMode::SideBySide,
        ),
        (
            "tall_unified",
            tall_old.as_str(),
            tall_new.as_str(),
            DiffViewMode::Unified,
        ),
        (
            "tall_sbs",
            tall_old.as_str(),
            tall_new.as_str(),
            DiffViewMode::SideBySide,
        ),
    ];
    for (label, old_src, new_src, mode) in diff_cases {
        ReactiveRuntime::reset();
        EuvFullscreenContext::reset();
        let mut diff_app: App = headless_app(1280, 800);
        let old_owned: String = old_src.to_string();
        let new_owned: String = new_src.to_string();
        let _: NodeId = diff_app.mount(move || {
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
            let diff_node: NodeId =
                EuvDiffViewer::new(old_owned.clone(), new_owned.clone(), tokens)
                    .language("rust")
                    .mode(mode)
                    .collapse_unchanged(false)
                    .fill_height(true)
                    .mount();
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Paint::Background(COLOR_WHITE)
            };
            view! {
                column {
                    style: host_st
                    { diff_node }
                }
            }
        });
        let _: FrameStats = step_scrollbar_frames(&mut diff_app, 4);
        let (diff_v, diff_h): (usize, usize) = count_active_scroll_axes(&diff_app, false);
        assert!(
            diff_h >= 1,
            "EuvDiffViewer {label} must overflow horizontally"
        );
        if label.starts_with("tall") {
            assert!(
                diff_v >= 1,
                "EuvDiffViewer {label} must overflow vertically"
            );
        } else {
            assert_eq!(
                diff_v, 0,
                "EuvDiffViewer {label} short diff must not produce phantom vertical scroll"
            );
        }
        let diff_static: UiAnomalyReport = UiAnomalyAuditor::audit_app(&diff_app, &cfg);
        assert!(
            diff_static
                .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
                .is_empty(),
            "EuvDiffViewer {label} static drift: {:?}",
            diff_static.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
        );
        let diff_inv: UiAnomalyReport =
            UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut diff_app);
        assert!(
            diff_inv
                .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
                .is_empty(),
            "EuvDiffViewer {label} invariance drift: {:?}",
            diff_inv.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
        );
        EuvFullscreenContext::reset();
        ReactiveRuntime::reset();
    }
    ThemeTokens::set_reduced_motion(false);
}

#[test]
fn scrollbar_alignment_drift_negative_control_catches_floating_and_drifted_scrollbars() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut floating_app: App = headless_app(1280, 800);
    let _: NodeId = floating_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_WHITE)
        };
        let portal_st: Style = style! {
            Layout::Position(Position::Fixed)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(COLOR_WHITE)
        };
        let v_scroll_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::new(0.0, 0.0, 32.0, 0.0))
            Layout::Overflow(Overflow::Scroll)
        };
        let h_scroll_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(180.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Scroll)
        };
        let wide_inner_st: Style = style! {
            Width::Size(Length::Number(2400.0))
            Height::Size(Length::Number(140.0))
            Flex::Shrink(FlexFactor::None)
        };
        let root: NodeId = ctx.view(root_st);
        let portal: NodeId = ctx.portal(portal_st);
        let v_scroll: NodeId = ctx.scroll_view(v_scroll_st);
        let h_scroll: NodeId = ctx.scroll_view(h_scroll_st);
        let wide_inner: NodeId = ctx.view(wide_inner_st);
        ctx.append(h_scroll, wide_inner);
        ctx.append(v_scroll, h_scroll);
        ctx.append(portal, v_scroll);
        ctx.append(root, portal);
        let _: bool = EuvFullscreenContext::enter_for_portal(&ctx, portal);
        root
    });
    let _: FrameStats = step_scrollbar_frames(&mut floating_app, 4);
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let floating_report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&floating_app, &cfg);
    assert!(
        floating_report.has_rule(UiAnomalyRule::ScrollbarAlignmentDrift),
        "negative control must catch floating H-only scrollbar inside fullscreen V-scroll portal"
    );
    let mut drifted_app: App = headless_app(1280, 800);
    let _: NodeId = drifted_app.mount(|| {
        let mut ctx: Context = Context::current();
        let sc_st: Style = style! {
            Width::Size(Length::Number(600.0))
            Height::Size(Length::Number(400.0))
            Layout::Overflow(Overflow::Scroll)
            Paint::Background(COLOR_WHITE)
        };
        let content_st: Style = style! {
            Width::Size(Length::Number(1800.0))
            Height::Size(Length::Number(1600.0))
            Flex::Shrink(FlexFactor::None)
        };
        let sc: NodeId = ctx.scroll_view(sc_st);
        let content: NodeId = ctx.view(content_st);
        ctx.append(sc, content);
        sc
    });
    let _: FrameStats = step_scrollbar_frames(&mut drifted_app, 2);
    let vp: Size = Size::new(1280.0, 800.0);
    let mut drifted_dl: DisplayList = DisplayList::default();
    drifted_dl.reset(vp, 1.0);
    drifted_dl.push(DrawCommand::Clear(COLOR_WHITE));
    drifted_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(596.0, 3.0, 3.0, 90.0),
        color: Color::rgba(113, 113, 122, 88),
        radius: CornerRadius::all(1.5),
        border: Border::default(),
    });
    drifted_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(3.0, 370.0, 120.0, 3.0),
        color: Color::rgba(113, 113, 122, 88),
        radius: CornerRadius::all(1.5),
        border: Border::default(),
    });
    let _: &mut DisplayList = drifted_dl.set_portal_split_index(drifted_dl.len());
    let drifted_findings: Vec<UiAnomalyFinding> = drifted_app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &drifted_dl, vp),
        Vec::new(),
    );
    assert!(
        !drifted_findings.is_empty(),
        "negative control must catch horizontally drifted scrollbar thumb"
    );
    let mut overlap_dl: DisplayList = DisplayList::default();
    overlap_dl.reset(vp, 1.0);
    overlap_dl.push(DrawCommand::Clear(COLOR_WHITE));
    overlap_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(596.0, 310.0, 3.0, 89.0),
        color: Color::rgba(113, 113, 122, 88),
        radius: CornerRadius::all(1.5),
        border: Border::default(),
    });
    overlap_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(480.0, 396.0, 119.0, 3.0),
        color: Color::rgba(113, 113, 122, 88),
        radius: CornerRadius::all(1.5),
        border: Border::default(),
    });
    let _: &mut DisplayList = overlap_dl.set_portal_split_index(overlap_dl.len());
    let overlap_findings: Vec<UiAnomalyFinding> = drifted_app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &overlap_dl, vp),
        Vec::new(),
    );
    assert!(
        overlap_findings
            .iter()
            .any(|f: &UiAnomalyFinding| f.get_message().contains("overlaps")),
        "negative control must catch bottom-right V/H scrollbar thumb overlap: {overlap_findings:?}"
    );
    ThemeTokens::set_reduced_motion(false);
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn scrollbar_top_layer_transform_isolation_and_drag_parity_after_background_scroll() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(true);
    let mut app: App = headless_app(1280, 800);
    let portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let h_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ancestor_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let portal_w: Rc<Cell<NodeId>> = Rc::clone(&portal_cell);
    let h_scroll_w: Rc<Cell<NodeId>> = Rc::clone(&h_scroll_cell);
    let page_scroll_w: Rc<Cell<NodeId>> = Rc::clone(&page_scroll_cell);
    let ancestor_w: Rc<Cell<NodeId>> = Rc::clone(&ancestor_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let page_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Scroll)
            Paint::Background(COLOR_WHITE)
        };
        let spacer_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(900.0))
            Flex::Shrink(FlexFactor::None)
        };
        let mut shifted_anc_st: Style = style! {
            Width::Size(Length::Number(500.0))
            Height::Size(Length::Number(220.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
        };
        let _: &mut PaintStyle = shifted_anc_st
            .get_mut_paint()
            .set_transform(Transform2D::new(140.0, 210.0, 0.5, 0.5, 0.0));
        let portal_st: Style = style! {
            Layout::Position(Position::Fixed)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Paint::Background(COLOR_WHITE)
        };
        let h_sc_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Scroll)
        };
        let wide_child_st: Style = style! {
            Width::Size(Length::Number(3200.0))
            Height::Size(Length::Number(200.0))
            Flex::Shrink(FlexFactor::None)
        };
        let page_sc: NodeId = ctx.scroll_view(page_st);
        let spacer: NodeId = ctx.view(spacer_st);
        let shifted_anc: NodeId = ctx.view(shifted_anc_st);
        let portal: NodeId = ctx.portal(portal_st);
        let h_sc: NodeId = ctx.scroll_view(h_sc_st);
        let wide_child: NodeId = ctx.view(wide_child_st);
        ctx.append(h_sc, wide_child);
        ctx.append(portal, h_sc);
        ctx.append(shifted_anc, portal);
        ctx.append(page_sc, spacer);
        ctx.append(page_sc, shifted_anc);
        portal_w.set(portal);
        h_scroll_w.set(h_sc);
        page_scroll_w.set(page_sc);
        ancestor_w.set(shifted_anc);
        let _: bool = EuvFullscreenContext::enter_for_portal(&ctx, portal);
        page_sc
    });
    let _: FrameStats = step_scrollbar_frames(&mut app, 3);
    let page_sc: NodeId = page_scroll_cell.get();
    let portal_id: NodeId = portal_cell.get();
    let h_sc_id: NodeId = h_scroll_cell.get();
    let shifted_anc_id: NodeId = ancestor_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_sc, Point::new(0.0, 820.0));
        },
        (),
    );
    let _: FrameStats = step_scrollbar_frames(&mut app, 3);
    let portal_bounds: Rect = app.get_scene().node_screen_bounds(portal_id).unwrap();
    assert!(
        portal_bounds.get_x().abs() <= 0.5
            && portal_bounds.get_y().abs() <= 0.5
            && (portal_bounds.get_width() - 1280.0).abs() <= 0.5
            && (portal_bounds.get_height() - 800.0).abs() <= 0.5,
        "Bug C2: top-layer portal must ignore inline ancestor transform & scroll: got {portal_bounds:?}"
    );
    let cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &cfg);
    assert!(
        report
            .findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
            .is_empty(),
        "Portal scrollbar after ancestor scroll/transform must have zero drift: {:?}",
        report.findings_for_rule(UiAnomalyRule::ScrollbarAlignmentDrift)
    );
    let wid: WindowId = app.get_window_state().get_id();
    let bar_y: f32 = 795.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(120.0, bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(440.0, bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(440.0, bar_y),
    ));
    let _: FrameStats = step_scrollbar_frames(&mut app, 2);
    let dragged_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(h_sc_id)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_x())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(
        dragged_x > 400.0,
        "horizontal scrollbar hit-test & drag must work at portal bottom edge after background scroll: got scroll_x={dragged_x}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(anc) = tree.get_node_mut(shifted_anc_id) {
                let _: &mut LayoutStyle = anc
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::None);
            }
        },
        (),
    );
    let hidden_portal_bounds: Rect = app.get_scene().node_screen_bounds(portal_id).unwrap();
    assert_eq!(
        hidden_portal_bounds,
        Rect::default(),
        "top-layer portal under Display::None ancestor must remain hidden"
    );
    ThemeTokens::set_reduced_motion(false);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn scrollbar_alignment_auditor_catches_missing_clipped_drifted_overlapping_and_portal_cases() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    EuvOverlayStack::clear();
    let vp: Size = Size::new(1000.0, 600.0);
    let mut app: App = headless_app(1000, 600);
    let sc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sc_w: Rc<Cell<NodeId>> = Rc::clone(&sc_cell);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let sc_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(600.0))
            Height::Size(Length::Number(360.0))
            Layout::Overflow(Overflow::Scroll)
        };
        let big_st: Style = style! {
            Width::Size(Length::Number(1400.0))
            Height::Size(Length::Number(1200.0))
            Flex::Shrink(FlexFactor::None)
        };
        let sc: NodeId = ctx.scroll_view(sc_st);
        let big: NodeId = ctx.view(big_st);
        ctx.append(sc, big);
        sc_w.set(sc);
        sc
    });
    let _: FrameStats = step_scrollbar_frames(&mut app, 2);
    let thumb_col: Color = Color::rgba(
        ANOMALY_SCROLLBAR_RGB_R,
        ANOMALY_SCROLLBAR_RGB_G,
        ANOMALY_SCROLLBAR_RGB_B,
        ANOMALY_SCROLLBAR_MIN_THUMB_ALPHA,
    );
    let mut empty_thumbs_dl: DisplayList = DisplayList::default();
    empty_thumbs_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 1000.0, 600.0),
        color: COLOR_WHITE,
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    empty_thumbs_dl.set_portal_split_index(1);
    let missing_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &empty_thumbs_dl, vp),
        Vec::new(),
    );
    assert!(missing_findings.len() >= 2);
    assert!(missing_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_rule() == UiAnomalyRule::ScrollbarAlignmentDrift
            && f.get_message()
                .contains("Horizontal scrollbar thumb missing")
    }));
    assert!(missing_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_rule() == UiAnomalyRule::ScrollbarAlignmentDrift
            && f.get_message().contains("Vertical scrollbar thumb missing")
    }));
    let mut clipped_dl: DisplayList = DisplayList::default();
    clipped_dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 20.0, 20.0)));
    clipped_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(40.0, 355.0, 120.0, 4.0),
        color: thumb_col,
        radius: CornerRadius::all(2.0),
        border: Border::default(),
    });
    clipped_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(595.0, 40.0, 4.0, 90.0),
        color: thumb_col,
        radius: CornerRadius::all(2.0),
        border: Border::default(),
    });
    clipped_dl.push(DrawCommand::PopClip);
    clipped_dl.set_portal_split_index(4);
    let clipped_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &clipped_dl, vp),
        Vec::new(),
    );
    assert!(clipped_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_message()
            .contains("Horizontal scrollbar thumb clipped away")
    }));
    assert!(clipped_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_message()
            .contains("Vertical scrollbar thumb clipped away")
    }));
    let mut drifted_dl: DisplayList = DisplayList::default();
    drifted_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(500.0, 310.0, 80.0, 4.0),
        color: thumb_col,
        radius: CornerRadius::all(2.0),
        border: Border::default(),
    });
    drifted_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(540.0, 270.0, 4.0, 80.0),
        color: thumb_col,
        radius: CornerRadius::all(2.0),
        border: Border::default(),
    });
    drifted_dl.set_portal_split_index(2);
    let drifted_findings: Vec<UiAnomalyFinding> = app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &drifted_dl, vp),
        Vec::new(),
    );
    assert!(drifted_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_message()
            .contains("Horizontal scrollbar thumb bottom")
    }));
    assert!(drifted_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_message().contains("Vertical scrollbar thumb") && f.get_message().contains("drifts")
    }));
    assert!(drifted_findings.iter().any(|f: &UiAnomalyFinding| {
        f.get_message()
            .contains("overlaps horizontal scrollbar thumb")
    }));
    let stale_clip: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.scrollbar_visible_clip(
                NodeId::new(99_999, 7),
                Rect::new(0.0, 0.0, 100.0, 100.0),
                vp,
            )
        },
        Rect::default(),
    );
    assert_eq!(stale_clip, Rect::new(0.0, 0.0, 100.0, 100.0));
    let mut blur_dl: DisplayList = DisplayList::default();
    assert!(
        UiAnomalyAuditor::audit_excessive_backdrop_blur(&blur_dl, Size::new(0.0, 0.0), 0.25)
            .is_empty()
    );
    blur_dl.push(DrawCommand::PushClip(Rect::new(0.0, 0.0, 10.0, 10.0)));
    blur_dl.push(DrawCommand::BackdropBlur {
        rect: Rect::new(400.0, 300.0, 200.0, 100.0),
        radius: CornerRadius::default(),
        blur_radius: 12.0,
    });
    blur_dl.push(DrawCommand::PopClip);
    assert!(UiAnomalyAuditor::audit_excessive_backdrop_blur(&blur_dl, vp, 0.25).is_empty());

    let mut tiny_app: App = headless_app(120, 120);
    let _: NodeId = tiny_app.mount(|| {
        let mut ctx: Context = Context::current();
        ctx.view(Style::default())
    });
    let _: FrameStats = step_scrollbar_frames(&mut tiny_app, 1);
    let tiny_inv: UiAnomalyReport =
        UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut tiny_app);
    assert!(tiny_inv.get_findings().is_empty());

    let mut portal_app: App = headless_app(1000, 600);
    let _: NodeId = portal_app.mount(|| {
        let mut ctx: Context = Context::current();
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Scroll)
        };
        let root: NodeId = ctx.scroll_view(root_st);
        let spacer: NodeId = ctx.view(style! {
            Width::Size(Length::Number(1200.0))
            Height::Size(Length::Number(900.0))
            Flex::Shrink(FlexFactor::None)
        });
        ctx.append(root, spacer);
        let rounded_p: NodeId = ctx.portal(style! {
            Layout::Position(Position::Fixed)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(160))
            Paint::Background(COLOR_WHITE)
            Paint::Radius(Length::Number(8.0))
        });
        let rounded_child: NodeId = ctx.view(style! {
            Width::Size(Length::Number(40.0))
            Height::Size(Length::Number(40.0))
        });
        ctx.append(rounded_p, rounded_child);
        let low_p: NodeId = ctx.portal(style! {
            Layout::Position(Position::Fixed)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(150))
            Paint::Background(COLOR_WHITE)
        });
        let low_sc: NodeId = ctx.scroll_view(style! {
            Width::Size(Length::Number(300.0))
            Height::Size(Length::Number(200.0))
            Layout::Overflow(Overflow::Scroll)
        });
        let low_inner: NodeId = ctx.view(style! {
            Width::Size(Length::Number(900.0))
            Height::Size(Length::Number(800.0))
            Flex::Shrink(FlexFactor::None)
        });
        ctx.append(low_sc, low_inner);
        ctx.append(low_p, low_sc);
        let fs_p: NodeId = ctx.portal(style! {
            Layout::Position(Position::Fixed)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Paint::Background(COLOR_WHITE)
        });
        let fs_btn: NodeId = ctx.view(style! {
            Width::Size(Length::Number(80.0))
            Height::Size(Length::Number(36.0))
            Paint::Background(Color::rgb(30, 64, 175))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(fs_btn) {
                    let _: &mut SceneNode =
                        n.set_a11y(Some(A11yProps::new(A11yRole::Button, "Exit".to_string())));
                }
            },
            (),
        );
        ctx.append(fs_p, fs_btn);
        let dlg_p: NodeId = ctx.portal(style! {
            Layout::Position(Position::Fixed)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN + 50))
            Paint::Background(Color::rgba(0, 0, 0, 128))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        let dlg_box: NodeId = ctx.view(style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(Color::rgba(15, 23, 42, 220))
            Interact::PointerEvents(PointerEvents::Auto)
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(n) = tree.get_node_mut(dlg_box) {
                    let _: &mut SceneNode = n.set_a11y(Some(A11yProps::new(
                        A11yRole::Dialog,
                        "Confirm".to_string(),
                    )));
                }
            },
            (),
        );
        ctx.append(dlg_p, dlg_box);
        ctx.append(root, rounded_p);
        ctx.append(root, low_p);
        ctx.append(root, fs_p);
        ctx.append(root, dlg_p);
        root
    });
    let _: FrameStats = step_scrollbar_frames(&mut portal_app, 2);
    let mut culled_dl: DisplayList = DisplayList::default();
    culled_dl.set_portal_split_index(0);
    culled_dl.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(0.0, 0.0, 1000.0, 600.0),
        color: COLOR_WHITE,
        radius: CornerRadius::default(),
        border: Border::default(),
    });
    let culled_findings: Vec<UiAnomalyFinding> = portal_app.get_scene().with_read(
        |tree: &SceneTree| UiAnomalyAuditor::audit_scrollbar_alignment(tree, &culled_dl, vp),
        Vec::new(),
    );
    assert!(culled_findings.is_empty());
    let dlg_occ_findings: Vec<UiAnomalyFinding> =
        UiAnomalyAuditor::audit_occluded_portal_controls(&portal_app);
    assert!(dlg_occ_findings.is_empty());

    let mut nested_app: App = headless_app(1000, 600);
    let _: NodeId = nested_app.mount(|| {
        let mut ctx: Context = Context::current();
        let outer_v: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Scroll)
        });
        let top_pad: NodeId = ctx.view(style! {
            Width::Size(Length::Number(200.0))
            Height::Size(Length::Number(100.0))
            Flex::Shrink(FlexFactor::None)
        });
        let short_h: NodeId = ctx.scroll_view(style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(180.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Scroll)
        });
        let wide_c: NodeId = ctx.view(style! {
            Width::Size(Length::Number(1500.0))
            Height::Size(Length::Number(120.0))
            Flex::Shrink(FlexFactor::None)
        });
        ctx.append(short_h, wide_c);
        ctx.append(outer_v, top_pad);
        ctx.append(outer_v, short_h);
        outer_v
    });
    let _: FrameStats = step_scrollbar_frames(&mut nested_app, 2);
    let nested_findings: Vec<UiAnomalyFinding> = nested_app.get_scene().with_read(
        |tree: &SceneTree| {
            UiAnomalyAuditor::audit_scrollbar_alignment(
                tree,
                nested_app.get_renderer().get_display_list(),
                vp,
            )
        },
        Vec::new(),
    );
    assert!(
        nested_findings.iter().any(|f: &UiAnomalyFinding| {
            f.get_message().contains("Nested horizontal scroll node")
        })
    );

    let mut enc_h_app: App = headless_app(1000, 600);
    let _: NodeId = enc_h_app.mount(|| {
        let mut ctx: Context = Context::current();
        let outer_h: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(Length::Number(600.0))
            Height::Size(Length::Number(360.0))
            Layout::Overflow(Overflow::Scroll)
        });
        let inner_v: NodeId = ctx.scroll_view(style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(1200.0))
            Height::Size(Length::Number(360.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Scroll)
        });
        let tall_c: NodeId = ctx.view(style! {
            Width::Size(Length::Number(1200.0))
            Height::Size(Length::Number(1200.0))
            Flex::Shrink(FlexFactor::None)
        });
        ctx.append(inner_v, tall_c);
        ctx.append(outer_h, inner_v);
        outer_h
    });
    let _: FrameStats = step_scrollbar_frames(&mut enc_h_app, 2);
    let _: UiAnomalyReport = UiAnomalyAuditor::audit_scrollbar_scroll_invariance(&mut enc_h_app);

    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}
