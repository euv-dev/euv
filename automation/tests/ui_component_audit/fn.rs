use super::*;

fn all_rules_audit_config() -> UiAnomalyAuditConfig {
    let mut cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    let _: &mut UiAnomalyAuditConfig = cfg
        .set_check_excessive_blank_void(true)
        .set_check_stale_ghost_pixels(true);
    cfg
}

fn reset_audit_runtime() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    UiThemeState::clear_provided();
}

fn create_audit_app(width: u32, height: u32, clear_color: Color) -> App {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win
        .set_size(width, height)
        .set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_clear_color(clear_color);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    App::new(cfg).expect("headless audit app init")
}

fn assert_all_rules_clean(app: &App, label: &str) {
    assert!(UiAnomalyRule::ALL.len() >= 23);
    let cfg: UiAnomalyAuditConfig = all_rules_audit_config();
    let report: UiAnomalyReport = UiAnomalyAuditor::audit_app(app, &cfg);
    assert_eq!(
        report.get_error_count(),
        0,
        "{label}: expected 0 anomaly errors across all {} rules, got {} errors ({:?})",
        UiAnomalyRule::ALL.len(),
        report.get_error_count(),
        report.get_findings()
    );
}

fn find_button_by_label(app: &App, label: &str) -> Option<NodeId> {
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
                if node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                    props.get_role() == A11yRole::Button && props.get_label().as_str() == label
                }) {
                    return Some(nid);
                }
            }
            None
        },
        None,
    )
}

fn click_node_center(app: &mut App, node_id: NodeId) {
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree.node_screen_bounds(node_id).expect("node bounds");
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    let ptr: PointerEvent = PointerEvent::mouse(center.get_x(), center.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, ptr));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, ptr));
    let _: FrameStats = app.step_frame().expect("click frame");
    let _: FrameStats = app.step_frame().expect("click settle frame");
}

fn settle_transitions(app: &mut App, total_secs: f32) {
    let steps: usize = 8;
    let dt: f32 = total_secs / (steps as f32);
    for _ in 0..steps {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.tick_transitions(dt);
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("transition settle frame");
    }
}

fn gallery_scroll_style(tokens: ThemeTokens) -> Style {
    style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(SPACE_MD))
        Space::Gap(Length::Number(SPACE_MD))
        Paint::Background(tokens.get_palette().get_background())
        Layout::Overflow(Overflow::Scroll)
    }
}

fn mount_forms_domain(tokens: ThemeTokens) -> (NodeId, Signal<bool>, Signal<bool>, Signal<usize>) {
    let check_sig: Signal<bool> = Signal::new(false);
    let switch_sig: Signal<bool> = Signal::new(true);
    let seg_sig: Signal<usize> = Signal::new(0);
    let radio_sig: Signal<usize> = Signal::new(0);
    let toggle_sig: Signal<usize> = Signal::new(0);
    let slider_sig: Signal<f32> = Signal::new(45.0);
    let num_sig: Signal<i64> = Signal::new(12);
    let rating_sig: Signal<usize> = Signal::new(4);
    let input_sig: Signal<String> = Signal::new("Ada Lovelace".to_string());
    let area_sig: Signal<String> = Signal::new("Clean token-aligned multiline note.".to_string());
    let scroll_st: Style = gallery_scroll_style(tokens);
    let btn_row_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let root: NodeId = view! {
        scroll {
            style: scroll_st
            row {
                style: btn_row_st
                EuvButton {
                    label: "Primary Action".to_string()
                    tokens: tokens
                }
                EuvButton {
                    label: "Secondary".to_string()
                    tokens: tokens
                    secondary()
                }
                EuvButton {
                    label: "Outline".to_string()
                    tokens: tokens
                    outline()
                }
            }
            EuvLabel {
                text: "Profile Settings".to_string()
                required: true
                tokens: tokens
            }
            EuvInput {
                value: input_sig
                placeholder: "Full name".to_string()
                tokens: tokens
            }
            EuvTextarea {
                value: area_sig
                placeholder: "Notes".to_string()
                tokens: tokens
            }
            EuvCheckbox {
                checked: check_sig
                label: "Accept policy".to_string()
                tokens: tokens
            }
            EuvSwitch {
                checked: switch_sig
                label: "Enable alerts".to_string()
                tokens: tokens
            }
            EuvSegmented {
                options: vec!["Daily".to_string(), "Weekly".to_string()]
                selected: seg_sig
                tokens: tokens
            }
            EuvRadioGroup {
                options: vec!["Standard".to_string(), "Compact".to_string()]
                selected: radio_sig
                tokens: tokens
            }
            EuvToggleGroup {
                options: vec!["Left".to_string(), "Center".to_string()]
                selected: toggle_sig
                tokens: tokens
            }
            EuvSlider {
                value: slider_sig
                min: 0.0
                max: 100.0
                tokens: tokens
            }
            EuvNumberInput {
                value: num_sig
                tokens: tokens
            }
            EuvRating {
                value: rating_sig
                max_stars: 5
                tokens: tokens
            }
        }
    };
    (root, check_sig, switch_sig, seg_sig)
}

fn mount_display_data_domain(tokens: ThemeTokens) -> NodeId {
    let scroll_st: Style = gallery_scroll_style(tokens);
    let chip_row_st: Style = style! {
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let tree_roots: Vec<EuvTreeNode> = vec![EuvTreeNode::new(
        "Workspace".to_string(),
        vec![
            EuvTreeNode::new("ui".to_string(), Vec::new()),
            EuvTreeNode::new("core".to_string(), Vec::new()),
        ],
    )];
    let desc_items: Vec<EuvDescriptionItem> = vec![
        EuvDescriptionItem::new("Runtime".to_string(), "Native Retained".to_string()),
        EuvDescriptionItem::new("Renderer".to_string(), "Software / GPU".to_string()),
    ];
    let table_headers: Vec<String> = vec!["Service".to_string(), "Status".to_string()];
    let table_rows: Vec<Vec<String>> = vec![
        vec!["API".to_string(), "Healthy".to_string()],
        vec!["Worker".to_string(), "Active".to_string()],
    ];
    let list_items: Vec<String> = vec![
        "Zero-VDOM retained graph".to_string(),
        "WCAG contrast verified".to_string(),
    ];
    view! {
        scroll {
            style: scroll_st
            row {
                style: chip_row_st
                EuvBadge {
                    label: "Active".to_string()
                    tone: EuvTone::Primary
                    tokens: tokens
                }
                EuvTag {
                    label: "Rust".to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
                EuvKbd {
                    key: "Cmd+K".to_string()
                    tokens: tokens
                }
                EuvAvatar {
                    initials: "EU".to_string()
                    size: 32.0
                    tokens: tokens
                }
            }
            EuvStatCard {
                label: "Throughput".to_string()
                value: "120 FPS".to_string()
                caption: "+8.4%".to_string()
                tokens: tokens
            }
            EuvAlert {
                title: "System Healthy".to_string()
                description: "All telemetry channels reporting nominal values.".to_string()
                tone: EuvTone::Success
                tokens: tokens
            }
            EuvProgress {
                value: 0.72
                tokens: tokens
            }
            EuvTable {
                headers: table_headers
                rows: table_rows
                tokens: tokens
            }
            EuvDescriptions {
                items: desc_items
                tokens: tokens
            }
            EuvList {
                items: list_items
                tokens: tokens
            }
            EuvTree {
                roots: tree_roots
                tokens: tokens
            }
            EuvEmptyState {
                title: "No Alerts".to_string()
                tokens: tokens
            }
            EuvResult {
                status: EuvResultStatus::Success
                title: "Verification Complete".to_string()
                tokens: tokens
            }
        }
    }
}

fn mount_layout_nav_overlays_domain(
    tokens: ThemeTokens,
) -> (NodeId, Signal<usize>, Signal<bool>, Signal<bool>) {
    let tab_sig: Signal<usize> = Signal::new(0);
    let page_sig: Signal<usize> = Signal::new(1);
    let step_sig: Signal<usize> = Signal::new(1);
    let acc_sig: Signal<Option<usize>> = Signal::new(Some(0));
    let col_sig: Signal<bool> = Signal::new(false);
    let modal_sig: Signal<bool> = Signal::new(false);
    let scroll_st: Style = gallery_scroll_style(tokens);
    let acc_items: Vec<EuvAccordionItem> = vec![
        EuvAccordionItem::new(
            "Architecture".to_string(),
            "Retained scene graph.".to_string(),
        ),
        EuvAccordionItem::new(
            "Accessibility".to_string(),
            "Semantic roles enabled.".to_string(),
        ),
    ];
    let col_body: NodeId = EuvTypography::new(
        "Collapsible section content.".to_string(),
        EuvTypographyVariant::Body,
        tokens,
    )
    .mount();
    let modal_body: NodeId = EuvTypography::new(
        "Modal dialog confirmation copy.".to_string(),
        EuvTypographyVariant::Body,
        tokens,
    )
    .mount();
    let tb_action: NodeId = EuvButton::new("Refresh".to_string(), tokens)
        .small()
        .mount();
    let toolbar: NodeId = EuvToolbar::new(tokens)
        .surface(true)
        .left_item(tb_action)
        .mount();
    let tabs_node: NodeId = EuvTabs::new(
        vec!["Overview".to_string(), "Metrics".to_string()],
        tab_sig,
        tokens,
    )
    .mount();
    let root: NodeId = view! {
        scroll {
            style: scroll_st
            EuvHeader {
                title: "Navigation Domain".to_string()
                subtitle: "Layout, tabs, steps, and modal overlays".to_string()
                tokens: tokens
            }
            { toolbar }
            EuvBreadcrumb {
                segments: vec!["Home".to_string(), "UI".to_string(), "Audit".to_string()]
                tokens: tokens
            }
            { tabs_node }
            EuvSteps {
                labels: vec!["Init".to_string(), "Build".to_string(), "Ship".to_string()]
                active: step_sig
                tokens: tokens
            }
            EuvPagination {
                current: page_sig
                total_pages: 4
                tokens: tokens
            }
            EuvDivider {
                tokens: tokens
            }
            EuvSeparator {
                label: "Details".to_string()
                tokens: tokens
            }
            EuvAccordion {
                items: acc_items
                open_index: acc_sig
                tokens: tokens
            }
            EuvCollapsible {
                open: col_sig
                title: "Extra Notes".to_string()
                content: col_body
                tokens: tokens
            }
            EuvModal {
                open: modal_sig
                title: "Audit Dialog".to_string()
                body: modal_body
                tokens: tokens
            }
        }
    };
    (root, tab_sig, col_sig, modal_sig)
}

fn mount_rich_ai_dev_domain(tokens: ThemeTokens) -> (NodeId, Signal<bool>) {
    let details_open: Signal<bool> = Signal::new(false);
    let chat_content: Signal<String> = Signal::new("Ready for native rendering.".to_string());
    let chat_stream: Signal<bool> = Signal::new(false);
    let composer_val: Signal<String> = Signal::new(String::new());
    let composer_stream: Signal<bool> = Signal::new(false);
    let toolbar_active: Signal<Vec<RichFormatAction>> = Signal::new(vec![RichFormatAction::Bold]);
    let log_entries: Signal<Vec<LogEntry>> = Signal::new(vec![
        LogEntry::new(
            1,
            "10:00:01".to_string(),
            LogLevel::Info,
            "engine".to_string(),
            "Initialized retained pipeline".to_string(),
        ),
        LogEntry::new(
            2,
            "10:00:02".to_string(),
            LogLevel::Warn,
            "layout".to_string(),
            "Viewport resized cleanly".to_string(),
        ),
    ]);
    let scroll_st: Style = gallery_scroll_style(tokens);
    let def_items: Vec<EuvMarkdownDefItem> = vec![EuvMarkdownDefItem::new(
        "Signal".to_string(),
        vec!["Fine-grained reactive cell.".to_string()],
    )];
    let footnotes: Vec<EuvMarkdownFootnote> = vec![EuvMarkdownFootnote::new(
        "1".to_string(),
        "Verified across desktop and mobile viewports.".to_string(),
    )];
    let list_items: Vec<EuvMarkdownListItem> = vec![
        EuvMarkdownListItem::new("First task".to_string(), 0, Some(true)),
        EuvMarkdownListItem::new("Second task".to_string(), 0, Some(false)),
    ];
    let code_block: NodeId =
        EuvCodeBlock::new("fn main() {\n    let x: u32 = 42;\n}".to_string(), tokens)
            .language("rust")
            .mount();
    let diff_viewer: NodeId = EuvDiffViewer::new(
        "let a: i32 = 1;\n".to_string(),
        "let a: i32 = 2;\n".to_string(),
        tokens,
    )
    .max_height(180.0)
    .mount();
    let json_tree: NodeId =
        EuvJsonTree::new("{\"engine\":\"euv\",\"rules\":23}".to_string(), tokens).mount();
    let log_viewer: NodeId = EuvLogViewer::new(log_entries, tokens)
        .viewport_height(140.0)
        .mount();
    let root: NodeId = view! {
        scroll {
            style: scroll_st
            EuvMarkdownHeading {
                level: 2
                text: "Rich Content & AI Dev".to_string()
                tokens: tokens
            }
            EuvMarkdownInlineCode {
                code: "cargo test".to_string()
                tokens: tokens
            }
            EuvMarkdownDivider {
                tokens: tokens
            }
            EuvMarkdownList {
                ordered: false
                items: list_items
                tokens: tokens
            }
            EuvMarkdownDefList {
                items: def_items
                tokens: tokens
            }
            EuvMarkdownDetails {
                summary: "Expand Spec".to_string()
                body: vec!["Detailed specification paragraph.".to_string()]
                open: details_open
                tokens: tokens
            }
            EuvMathCanvas {
                expression: "\\frac{a + b}{c}".to_string()
                tokens: tokens
            }
            EuvMarkdownFootnotes {
                footnotes: footnotes
                tokens: tokens
            }
            { code_block }
            { diff_viewer }
            { json_tree }
            { log_viewer }
            EuvRichTextToolbar {
                active_formats: toolbar_active
                tokens: tokens
            }
            EuvChatMessage {
                role: ChatRole::Assistant
                content: chat_content
                is_streaming: chat_stream
                tokens: tokens
            }
            EuvChatComposer {
                value: composer_val
                is_streaming: composer_stream
                tokens: tokens
            }
        }
    };
    (root, details_open)
}

fn mount_media_charts_studio_domain(tokens: ThemeTokens) -> NodeId {
    let gif_sig: Signal<GifAnimation> = Signal::new(GifAnimation::sample_neon_gif());
    let live_sig: Signal<LivePhotoAsset> = Signal::new(LivePhotoAsset::sample_live_photo());
    let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
    let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
    let pdf_sig: Signal<PdfDocument> = Signal::new(PdfDocument::sample_pdf());
    let chart_opt: EuvChartOption = EuvChartOption::default()
        .title(EuvChartTitle::new("Frame Budget"))
        .x_axis(EuvChartAxis::category(vec![
            "P50".to_string(),
            "P95".to_string(),
            "P99".to_string(),
        ]))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(
            "ms",
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vec![4.2, 7.1, 9.8])),
        ));
    let chart_node: NodeId = EuvEChart::new(chart_opt, tokens)
        .style(style! {
            Height::Size(Length::Number(220.0))
        })
        .mount();
    let mermaid_node: NodeId = EuvMermaid::new(
        "flowchart LR\nInput --> Render\nRender --> Frame".to_string(),
        tokens,
    )
    .mount();
    let hud_node: NodeId = EuvDevInspectorHud::new(EuvInspectorSnapshot::default(), tokens).mount();
    let rt_node: NodeId = EuvRaytraceViewport::new(tokens)
        .render_width(96)
        .render_height(54)
        .min_height(160.0)
        .mount();
    let fluid_node: NodeId = EuvFluidViewport::new(tokens).min_height(160.0).mount();
    let scroll_st: Style = gallery_scroll_style(tokens);
    view! {
        scroll {
            style: scroll_st
            EuvImage {
                asset: ImageAsset::sample_photo("Sample Photo")
                tokens: tokens
            }
            EuvSvgView {
                document: SvgDocument::sample_svg()
                label: "Vector Icon".to_string()
                tokens: tokens
            }
            EuvGifPlayer {
                state: gif_sig
                tokens: tokens
            }
            EuvLivePhoto {
                state: live_sig
                tokens: tokens
            }
            EuvVideoPlayer {
                state: video_sig
                tokens: tokens
            }
            EuvAudioPlayer {
                state: audio_sig
                tokens: tokens
            }
            EuvPdfViewer {
                state: pdf_sig
                tokens: tokens
            }
            EuvHtmlView {
                document: HtmlDocument::sample_html()
                tokens: tokens
            }
            { chart_node }
            { mermaid_node }
            { hud_node }
            { rt_node }
            { fluid_node }
        }
    }
}

#[test]
fn forms_and_inputs_domain_audits_clean_desktop_mobile_light_dark() {
    reset_audit_runtime();
    let viewports: [(u32, u32, &str); 2] = [(1280, 800, "desktop"), (360, 800, "mobile")];
    let modes: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];
    for (w, h, vp_name) in viewports.into_iter() {
        for (mode, mode_name) in modes.into_iter() {
            reset_audit_runtime();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut app: App = create_audit_app(w, h, tokens.get_palette().get_background());
            let check_cell: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
            let switch_cell: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
            let seg_cell: Rc<RefCell<Option<Signal<usize>>>> = Rc::new(RefCell::new(None));
            let check_mount: Rc<RefCell<Option<Signal<bool>>>> = Rc::clone(&check_cell);
            let switch_mount: Rc<RefCell<Option<Signal<bool>>>> = Rc::clone(&switch_cell);
            let seg_mount: Rc<RefCell<Option<Signal<usize>>>> = Rc::clone(&seg_cell);
            let _: NodeId = app.mount(move || {
                let (root, check_sig, switch_sig, seg_sig): (
                    NodeId,
                    Signal<bool>,
                    Signal<bool>,
                    Signal<usize>,
                ) = mount_forms_domain(tokens);
                *check_mount.borrow_mut() = Some(check_sig);
                *switch_mount.borrow_mut() = Some(switch_sig);
                *seg_mount.borrow_mut() = Some(seg_sig);
                root
            });
            let _: FrameStats = app.step_frame().expect("forms init frame");
            let _: FrameStats = app.step_frame().expect("forms settle frame");
            let tag: String = format!("forms/{vp_name}/{mode_name}/initial");
            assert_all_rules_clean(&app, &tag);
            if let Some(check_sig) = *check_cell.borrow() {
                let _: bool = check_sig.set(true);
            }
            if let Some(switch_sig) = *switch_cell.borrow() {
                let _: bool = switch_sig.set(false);
            }
            if let Some(seg_sig) = *seg_cell.borrow() {
                let _: bool = seg_sig.set(1);
            }
            let _: FrameStats = app.step_frame().expect("forms post-interaction frame");
            let _: FrameStats = app.step_frame().expect("forms post-interaction settle");
            let post_tag: String = format!("forms/{vp_name}/{mode_name}/post_interaction");
            assert_all_rules_clean(&app, &post_tag);
        }
    }
    reset_audit_runtime();
}

#[test]
fn display_and_data_domain_audits_clean_desktop_mobile_light_dark() {
    reset_audit_runtime();
    let viewports: [(u32, u32, &str); 2] = [(1280, 800, "desktop"), (360, 800, "mobile")];
    let modes: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];
    for (w, h, vp_name) in viewports.into_iter() {
        for (mode, mode_name) in modes.into_iter() {
            reset_audit_runtime();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut app: App = create_audit_app(w, h, tokens.get_palette().get_background());
            let _: NodeId = app.mount(move || mount_display_data_domain(tokens));
            let _: FrameStats = app.step_frame().expect("display init frame");
            let _: FrameStats = app.step_frame().expect("display settle frame");
            let tag: String = format!("display_data/{vp_name}/{mode_name}");
            assert_all_rules_clean(&app, &tag);
        }
    }
    reset_audit_runtime();
}

#[test]
fn layout_nav_and_overlays_domain_audits_clean_desktop_mobile_light_dark() {
    reset_audit_runtime();
    let viewports: [(u32, u32, &str); 2] = [(1280, 800, "desktop"), (360, 800, "mobile")];
    let modes: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];
    for (w, h, vp_name) in viewports.into_iter() {
        for (mode, mode_name) in modes.into_iter() {
            reset_audit_runtime();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut app: App = create_audit_app(w, h, tokens.get_palette().get_background());
            let tab_cell: Rc<RefCell<Option<Signal<usize>>>> = Rc::new(RefCell::new(None));
            let col_cell: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
            let modal_cell: Rc<RefCell<Option<Signal<bool>>>> = Rc::new(RefCell::new(None));
            let tab_mount: Rc<RefCell<Option<Signal<usize>>>> = Rc::clone(&tab_cell);
            let col_mount: Rc<RefCell<Option<Signal<bool>>>> = Rc::clone(&col_cell);
            let modal_mount: Rc<RefCell<Option<Signal<bool>>>> = Rc::clone(&modal_cell);
            let _: NodeId = app.mount(move || {
                let (root, tab_sig, col_sig, modal_sig): (
                    NodeId,
                    Signal<usize>,
                    Signal<bool>,
                    Signal<bool>,
                ) = mount_layout_nav_overlays_domain(tokens);
                *tab_mount.borrow_mut() = Some(tab_sig);
                *col_mount.borrow_mut() = Some(col_sig);
                *modal_mount.borrow_mut() = Some(modal_sig);
                root
            });
            let _: FrameStats = app.step_frame().expect("nav init frame");
            let _: FrameStats = app.step_frame().expect("nav settle frame");
            let init_tag: String = format!("nav_overlays/{vp_name}/{mode_name}/closed");
            assert_all_rules_clean(&app, &init_tag);
            if let Some(tab_sig) = *tab_cell.borrow() {
                let _: bool = tab_sig.set(1);
            }
            if let Some(col_sig) = *col_cell.borrow() {
                let _: bool = col_sig.set(true);
            }
            if let Some(modal_sig) = *modal_cell.borrow() {
                let _: bool = modal_sig.set(true);
            }
            settle_transitions(&mut app, 0.45);
            let open_tag: String = format!("nav_overlays/{vp_name}/{mode_name}/modal_open");
            assert_all_rules_clean(&app, &open_tag);
            if let Some(modal_sig) = *modal_cell.borrow() {
                let _: bool = modal_sig.set(false);
            }
            settle_transitions(&mut app, 0.45);
            assert_eq!(EuvOverlayStack::active_count(), 0);
            let closed_tag: String = format!("nav_overlays/{vp_name}/{mode_name}/modal_closed");
            assert_all_rules_clean(&app, &closed_tag);
        }
    }
    reset_audit_runtime();
}

#[test]
fn rich_content_and_ai_dev_domain_audits_clean_desktop_mobile_light_dark() {
    reset_audit_runtime();
    let viewports: [(u32, u32, &str); 2] = [(1280, 800, "desktop"), (360, 800, "mobile")];
    let modes: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];
    for (w, h, vp_name) in viewports.into_iter() {
        for (mode, mode_name) in modes.into_iter() {
            reset_audit_runtime();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut app: App = create_audit_app(w, h, tokens.get_palette().get_background());
            let open_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
            let open_mount: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&open_slot);
            let _: NodeId = app.mount(move || {
                let (root, details_sig): (NodeId, Signal<bool>) = mount_rich_ai_dev_domain(tokens);
                open_mount.set(Some(details_sig));
                root
            });
            let _: FrameStats = app.step_frame().expect("rich init frame");
            let _: FrameStats = app.step_frame().expect("rich settle frame");
            let init_tag: String = format!("rich_ai_dev/{vp_name}/{mode_name}/initial");
            assert_all_rules_clean(&app, &init_tag);
            if let Some(details_sig) = open_slot.get() {
                let _: bool = details_sig.set(true);
            }
            let _: FrameStats = app.step_frame().expect("rich expanded frame");
            let _: FrameStats = app.step_frame().expect("rich expanded settle");
            let post_tag: String = format!("rich_ai_dev/{vp_name}/{mode_name}/expanded");
            assert_all_rules_clean(&app, &post_tag);
        }
    }
    reset_audit_runtime();
}

#[test]
fn media_charts_and_studio_domain_audits_clean_desktop_mobile_light_dark() {
    reset_audit_runtime();
    let viewports: [(u32, u32, &str); 2] = [(1280, 800, "desktop"), (360, 800, "mobile")];
    let modes: [(ThemeMode, &str); 2] = [(ThemeMode::Light, "light"), (ThemeMode::Dark, "dark")];
    for (w, h, vp_name) in viewports.into_iter() {
        for (mode, mode_name) in modes.into_iter() {
            reset_audit_runtime();
            let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
            let mut app: App = create_audit_app(w, h, tokens.get_palette().get_background());
            let _: NodeId = app.mount(move || mount_media_charts_studio_domain(tokens));
            let _: FrameStats = app.step_frame().expect("media init frame");
            let _: FrameStats = app.step_frame().expect("media settle frame");
            let tag: String = format!("media_studio/{vp_name}/{mode_name}");
            assert_all_rules_clean(&app, &tag);
        }
    }
    reset_audit_runtime();
}

#[test]
fn live_34_theme_switch_and_60_frame_soak_audit_clean_across_all_23_rules() {
    reset_audit_runtime();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tokens: ThemeTokens = theme_state.current_tokens();
    let mut app: App = create_audit_app(1280, 800, init_tokens.get_palette().get_background());
    let theme_mount: UiThemeState = theme_state.clone();
    let switch_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let switch_mount: Rc<Cell<Option<Signal<bool>>>> = Rc::clone(&switch_slot);
    let root: NodeId = app.mount(move || {
        UiThemeState::provide(theme_mount.clone());
        let sw: Signal<bool> = Signal::new(false);
        switch_mount.set(Some(sw));
        let tab: Signal<usize> = Signal::new(0);
        let input_sig: Signal<String> = Signal::new("Theme Soak".to_string());
        let root_st = move || -> Style {
            let live: ThemeTokens = UiThemeState::use_live_tokens(init_tokens);
            style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(live.get_palette().get_background())
                Layout::Overflow(Overflow::Scroll)
            }
        };
        let tabs_soak: NodeId = EuvTabs::new(
            vec!["Alpha".to_string(), "Beta".to_string()],
            tab,
            init_tokens,
        )
        .mount();
        view! {
            scroll {
                bind_style: root_st
                EuvHeader {
                    title: "34-Theme Live Audit".to_string()
                    subtitle: "Zero drift across schemes, modes, and 60 soak frames".to_string()
                    tokens: init_tokens
                }
                EuvButton {
                    label: "Interactive Trigger".to_string()
                    tokens: init_tokens
                    on_click: move |_: &Event| {
                        let _: bool = sw.set(!sw.get_untracked());
                    }
                }
                EuvInput {
                    value: input_sig
                    placeholder: "Search".to_string()
                    tokens: init_tokens
                }
                EuvSwitch {
                    checked: sw
                    label: "Toggle State".to_string()
                    tokens: init_tokens
                }
                { tabs_soak }
                EuvMathCanvas {
                    expression: "E = mc^2".to_string()
                    tokens: init_tokens
                }
                EuvDevInspectorHud {
                    snapshot: EuvInspectorSnapshot::default()
                    tokens: init_tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("soak init frame");
    let modes: [ThemeMode; 2] = [ThemeMode::Light, ThemeMode::Dark];
    let mut switched: usize = 0;
    let mut prev_tokens: ThemeTokens = init_tokens;
    for scheme in DesignScheme::all() {
        for mode in modes.into_iter() {
            theme_state.select_scheme(scheme);
            let pref: ThemeModePreference = match mode {
                ThemeMode::Light => ThemeModePreference::Light,
                ThemeMode::Dark => ThemeModePreference::Dark,
            };
            theme_state.set_mode_preference(pref, false);
            let next_tokens: ThemeTokens = theme_state.current_tokens();
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    UiThemeState::remap_subtree_in_place(tree, root, prev_tokens, next_tokens);
                },
                (),
            );
            prev_tokens = next_tokens;
            let live_bg: Color = next_tokens.get_palette().get_background();
            let _: &mut AppConfig = app.get_mut_config().set_clear_color(live_bg);
            let _: FrameStats = app.step_frame().expect("theme switch frame");
            switched += 1;
        }
    }
    assert_eq!(switched, 34);
    settle_transitions(&mut app, 0.45);
    assert_all_rules_clean(&app, "post_34_theme_live_switch");
    let wid: WindowId = app.get_window_state().get_id();
    let sizes: [(u32, u32, f32); 3] = [(1280, 800, 1.0), (768, 1024, 2.0), (360, 800, 2.0)];
    for frame_idx in 0..60usize {
        if frame_idx % 20 == 0 {
            let (rw, rh, dpr): (u32, u32, f32) = sizes[(frame_idx / 20) % sizes.len()];
            app.dispatch_window_event(WindowEvent::Resized(wid, rw, rh, dpr));
        }
        if frame_idx % 15 == 5
            && let Some(btn) = find_button_by_label(&app, "Interactive Trigger")
        {
            click_node_center(&mut app, btn);
        }
        app.dispatch_window_event(WindowEvent::Scroll(
            wid,
            Point::new(0.0, if frame_idx % 2 == 0 { 24.0 } else { -24.0 }),
        ));
        let _: FrameStats = app.step_frame().expect("soak frame");
    }
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -500.0)));
    settle_transitions(&mut app, 0.45);
    assert_all_rules_clean(&app, "post_60_frame_soak");
    let idle_report: UiAnomalyReport =
        UiAnomalyAuditor::audit_idle_layout_stability(&mut app, 4, 0.5)
            .expect("idle layout stability audit");
    assert_eq!(
        idle_report.get_error_count(),
        0,
        "post-soak idle layout stability failed: {:?}",
        idle_report.get_findings()
    );
    reset_audit_runtime();
}
