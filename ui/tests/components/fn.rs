use super::*;

#[test]
fn ui_components_render_deterministically_across_desktop_and_mobile_breakpoints() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let active_route: Signal<String> = Signal::new("/home".to_string());
    let switch_on: Signal<bool> = Signal::new(false);
    let modal_open: Signal<bool> = Signal::new(false);
    let input_val: Signal<String> = Signal::new(String::new());
    let selected_seg: Signal<usize> = Signal::new(0);
    let clicks: Signal<u32> = Signal::new(0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(900, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![
                    EuvNavItem::new("/home".to_string(), "Home".to_string()),
                    EuvNavItem::new("/render".to_string(), "Render".to_string()),
                ]
                active_route: active_route
                tokens: tokens
            }
        };
        let column_group_tau_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_LG))
        };
        let content: NodeId = view! {
            column {
                style: column_group_tau_style
                EuvHeader {
                    title: "Dashboard".to_string()
                    subtitle: "Unified native UI".to_string()
                    tokens: tokens
                }
                EuvCard {
                    title: "Controls".to_string()
                    tokens: tokens
                    subtitle: "Cross-platform UI primitives"
                    EuvBadge {
                        label: "v0.39".to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                    }
                    EuvButton {
                        label: "Action".to_string()
                        tokens: tokens
                        on_click: move |_: &Event| {
                            let _: bool = clicks.set(clicks.get_untracked() + 1);
                        }
                    }
                    EuvField {
                        label: "Username".to_string()
                        control: view! { EuvInput {
                            value: input_val
                            placeholder: "Enter name".to_string()
                            tokens: tokens
                        } }
                        tokens: tokens
                    }
                    EuvSwitch {
                        checked: switch_on
                        label: "Hardware GPU".to_string()
                        tokens: tokens
                    }
                    EuvSegmented {
                        options: vec!["Software".to_string(), "Hardware".to_string()]
                        selected: selected_seg
                        tokens: tokens
                    }
                    EuvProgress {
                        value: 0.75
                        tokens: tokens
                    }
                }
                EuvModal {
                    open: modal_open
                    title: "Dialog".to_string()
                    body: view! { text { "Modal body" } }
                    tokens: tokens
                }
            }
        };
        view! {
            EuvAppShell {
                brand: "euv-ui".to_string()
                sidebar: nav
                main_content: content
                tokens: tokens
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 12);
    let scroll_y: Signal<f32> = Signal::new(3200.0);
    let vlist: EuvVirtualList =
        EuvVirtualList::new(10_000, 32.0, scroll_y, tokens).viewport_height(320.0);
    let (start, end): (usize, usize) = vlist.visible_range();
    assert_eq!(start, 97);
    assert_eq!(end, 113);
    vlist.scroll_by(320.0);
    let (next_start, next_end): (usize, usize) = vlist.visible_range();
    assert_eq!(next_start, 107);
    assert_eq!(next_end, 123);
}

#[test]
fn full_production_component_suite_and_hooks_mount_and_render_cleanly() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = use_theme(DesignScheme::Cupertino, ThemeMode::Dark);
    let tokens: ThemeTokens = theme.get_tokens().get();
    let mut i18n: I18nCatalog = use_i18n("zh-CN".to_string());
    i18n.insert("zh-CN".to_string(), "save".to_string(), "保存".to_string());
    assert_eq!(i18n.translate("save"), "保存");
    let mut router: Router = use_router("/dashboard".to_string());
    router.push("/settings".to_string());
    assert_eq!(router.get_current().get_untracked(), "/settings");
    let _gesture: GestureRecognizer = use_gesture();
    let toggle_sig: Signal<bool> = Signal::new(false);
    let text_sig: Signal<String> = Signal::new("Notes".to_string());
    let num_sig: Signal<i64> = Signal::new(5);
    let radio_sig: Signal<usize> = Signal::new(1);
    let slider_sig: Signal<f32> = Signal::new(50.0);
    let select_sig: Signal<usize> = Signal::new(0);
    let select_open: Signal<bool> = Signal::new(false);
    let rating_sig: Signal<usize> = Signal::new(4);
    let page_sig: Signal<usize> = Signal::new(1);
    let step_sig: Signal<usize> = Signal::new(1);
    let acc_sig: Signal<Option<usize>> = Signal::new(Some(0));
    let toc_sig: Signal<usize> = Signal::new(0);
    let drawer_open: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let pop_open: Signal<bool> = Signal::new(false);
    let dd_open: Signal<bool> = Signal::new(false);
    let dd_sel: Signal<Option<usize>> = Signal::new(None);
    let notif_vis: Signal<bool> = Signal::new(true);
    let loading_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1024, 768).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let bp_sig: Signal<Breakpoint> = use_breakpoint();
        let (_safe_sig, _mode_sig): (Signal<SafeAreaInsets>, Signal<ThemeMode>) = use_window();
        assert!(!bp_sig.get_untracked().is_compact());
        let euv_icon_style: Style = style! {
            Text::Color(tokens.get_palette().get_primary())
        };
        let euv_skeleton_style: Style = style! {
            Width::Size(Length::Number(140.0))
            Height::Size(Length::Number(16.0))
        };
        let left_p: NodeId = view! {
            EuvPanel {
                title: "Inspector".to_string()
                tokens: tokens
                EuvAvatar {
                    initials: "EV".to_string()
                    size: 36.0
                    tokens: tokens
                }
                EuvIcon {
                    symbol: "*".to_string()
                    size: 18.0
                    style: euv_icon_style
                }
                EuvTag {
                    label: "Native".to_string()
                    tone: EuvTone::Success
                    tokens: tokens
                }
                EuvTypography {
                    text: "Title".to_string()
                    variant: EuvTypographyVariant::H2
                    tokens: tokens
                }
                EuvEmpty {
                    title: "No items".to_string()
                    description: "Add one".to_string()
                    tokens: tokens
                }
                EuvSkeleton {
                    tokens: tokens
                    style: euv_skeleton_style
                }
                EuvSpinner {
                    size: 24.0
                    tokens: tokens
                }
            }
        };
        let euv_scroll_area_style: Style = style! {
            Height::Size(Length::Number(240.0))
        };
        let right_p: NodeId = view! {
            EuvScrollArea {
                tokens: tokens
                style: euv_scroll_area_style
                EuvTimeline {
                    items: vec![EuvTimelineItem::new(
                        "Boot".to_string(),
                        "00:01".to_string(),
                        "Metal ready".to_string(),
                    )]
                    tokens: tokens
                }
                EuvList {
                    items: vec!["Item A".to_string(), "Item B".to_string()]
                    tokens: tokens
                }
                EuvTree {
                    roots: vec![EuvTreeNode::new(
                        "Workspace".to_string(),
                        vec![EuvTreeNode::new("core".to_string(), Vec::new())],
                    )]
                    tokens: tokens
                }
            }
        };
        let btn_a: NodeId = view! {
            EuvButton {
                label: "A".to_string()
                tokens: tokens
            }
        };
        let btn_b: NodeId = view! {
            EuvToggle {
                pressed: toggle_sig
                label: "Pin".to_string()
                tokens: tokens
            }
        };
        let pop_trig: NodeId = view! {
            EuvButton {
                label: "Info".to_string()
                tokens: tokens
            }
        };
        let pop_body: NodeId = view! { text { "Popover details" } };
        let tip_trig: NodeId = view! {
            EuvButton {
                label: "Help".to_string()
                tokens: tokens
            }
        };
        let drawer_body: NodeId = view! { text { "Drawer body" } };
        let sheet_body: NodeId = view! { text { "Sheet body" } };
        let euv_grid_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(2))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let euv_textarea_style: Style = style! {
            Height::Size(Length::Number(72.0))
        };
        view! {
            EuvPageContainer {
                tokens: tokens
                EuvNavbar {
                    brand: "euv Studio".to_string()
                    tokens: tokens
                    EuvKbd {
                        key: "Cmd+K".to_string()
                        tokens: tokens
                    }
                }
                EuvButtonGroup {
                    children: vec![btn_a, btn_b]
                    tokens: tokens
                }
                EuvSplitter {
                    ratio_percent: 35.0
                    primary: left_p
                    secondary: right_p
                    tokens: tokens
                }
                EuvGrid {
                    style: euv_grid_style
                    EuvForm {
                        tokens: tokens
                        EuvLabel {
                            text: "Bio".to_string()
                            required: true
                            tokens: tokens
                        }
                        EuvTextarea {
                            value: text_sig
                            placeholder: "Write...".to_string()
                            tokens: tokens
                            style: euv_textarea_style
                        }
                        EuvNumberInput {
                            value: num_sig
                            tokens: tokens
                            range(0, 20)
                            step: 1
                        }
                        EuvRadioGroup {
                            options: vec!["CPU".to_string(), "GPU".to_string()]
                            selected: radio_sig
                            tokens: tokens
                        }
                        EuvSlider {
                            value: slider_sig
                            min: 0.0
                            max: 100.0
                            tokens: tokens
                        }
                        EuvSelect {
                            options: vec!["Metal".to_string(), "Vulkan".to_string()]
                            selected: select_sig
                            open: select_open
                            tokens: tokens
                        }
                        EuvRating {
                            value: rating_sig
                            max_stars: 5
                            tokens: tokens
                        }
                    }
                    EuvSpace::column(SPACE_SM) {
                        EuvBreadcrumb {
                            segments: vec!["Home".to_string(), "UI".to_string()]
                            tokens: tokens
                        }
                        EuvPagination {
                            current: page_sig
                            total_pages: 5
                            tokens: tokens
                        }
                        EuvSteps {
                            labels: vec!["Build".to_string(), "Test".to_string()]
                            active: step_sig
                            tokens: tokens
                        }
                        EuvAccordion {
                            items: vec![EuvAccordionItem::new(
                                "FAQ".to_string(),
                                "Zero WebView".to_string(),
                            )]
                            open_index: acc_sig
                            tokens: tokens
                        }
                        EuvToc {
                            headings: vec!["Intro".to_string(), "API".to_string()]
                            active: toc_sig
                            tokens: tokens
                        }
                    }
                }
                EuvSpace::row(SPACE_SM) {
                    EuvPopover {
                        open: pop_open
                        trigger: pop_trig
                        content: pop_body
                        tokens: tokens
                    }
                    EuvTooltip {
                        text: "Shortcut".to_string()
                        trigger: tip_trig
                        tokens: tokens
                    }
                    EuvDropdown {
                        label: "Actions".to_string()
                        items: vec!["Export".to_string(), "Share".to_string()]
                        tokens: tokens
                        open: dd_open
                        selected: dd_sel
                    }
                }
                EuvFooter {
                    text: "euv 0.39 Native".to_string()
                    tokens: tokens
                }
                EuvDrawer {
                    open: drawer_open
                    title: "Settings".to_string()
                    body: drawer_body
                    tokens: tokens
                }
                EuvSheet {
                    open: sheet_open
                    title: "Actions".to_string()
                    body: sheet_body
                    tokens: tokens
                }
                EuvNotification {
                    visible: notif_vis
                    title: "Build OK".to_string()
                    message: "7 targets verified".to_string()
                    tokens: tokens
                    tone: EuvTone::Success
                }
                EuvLoading {
                    active: loading_sig
                    label: "Syncing...".to_string()
                    tokens: tokens
                }
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 40);
}

#[test]
fn interactive_widgets_and_virtual_scroll_list_respond_to_events_and_update_pixels() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let clicks: Signal<u32> = Signal::new(0);
    let switch_on: Signal<bool> = Signal::new(false);
    let check_on: Signal<bool> = Signal::new(false);
    let toggle_on: Signal<bool> = Signal::new(false);
    let input_val: Signal<String> = Signal::new(String::new());
    let scroll_y: Signal<f32> = Signal::new(0.0);
    let mut btn_id: NodeId = NodeId::new(0, 0);
    let mut sw_id: NodeId = NodeId::new(0, 0);
    let mut chk_id: NodeId = NodeId::new(0, 0);
    let mut tog_id: NodeId = NodeId::new(0, 0);
    let mut inp_id: NodeId = NodeId::new(0, 0);
    let mut list_id: NodeId = NodeId::new(0, 0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 560).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let vlist: EuvVirtualList =
            EuvVirtualList::new(10_000, 28.0, scroll_y, tokens).viewport_height(140.0);
        list_id = vlist.mount_with(move |idx: usize| {
            let row_seventh_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(28.0))
            };
            let text_sixth_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Color(tokens.get_palette().get_foreground())
            };
            view! {
                row {
                    style: row_seventh_style
                    text {
                        style: text_sixth_style
                        { format!("Virtual Item #{idx}") }
                    }
                }
            }
        });
        let column_group_sigma_style: Style = style! {
            Width::Size(Length::Number(640.0))
            Height::Size(Length::Number(560.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(tokens.get_palette().get_background())
        };
        view! {
            column {
                style: column_group_sigma_style
                EuvButton {
                    label: "Increment".to_string()
                    tokens: tokens
                    node_ref: btn_id
                    on_click: move |_: &Event| {
                        let _: bool = clicks.set(clicks.get_untracked() + 1);
                    }
                }
                EuvSwitch {
                    checked: switch_on
                    label: "Hardware GPU".to_string()
                    tokens: tokens
                    node_ref: sw_id
                }
                EuvCheckbox {
                    checked: check_on
                    label: "Enable telemetry".to_string()
                    tokens: tokens
                    node_ref: chk_id
                }
                EuvToggle {
                    pressed: toggle_on
                    label: "Pin panel".to_string()
                    tokens: tokens
                    node_ref: tog_id
                }
                EuvInput {
                    value: input_val
                    placeholder: "Type here".to_string()
                    tokens: tokens
                    node_ref: inp_id
                }
                { list_id }
            }
        }
    });
    let before: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let targets: [NodeId; 5] = [btn_id, sw_id, chk_id, tog_id, inp_id];
    for target in targets.into_iter() {
        let center: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let bounds: Rect = tree
                    .get_node(target)
                    .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                    .unwrap_or_default();
                Point::new(
                    bounds.get_x() + bounds.get_width() * 0.5,
                    bounds.get_y() + bounds.get_height() * 0.5,
                )
            },
            Point::default(),
        );
        let point_coords: PointerEvent = PointerEvent::new(
            1,
            PointerDevice::Mouse,
            center,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
        app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
    }
    app.dispatch_window_event(WindowEvent::TextInput(wid, "euv!".to_string()));
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
    ));
    let list_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bounds: Rect = tree
                .get_node(list_id)
                .map(|target_node: &SceneNode| target_node.get_layout_box().get_bounds())
                .unwrap_or_default();
            Point::new(
                bounds.get_x() + bounds.get_width() * 0.5,
                bounds.get_y() + bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(list_center.get_x(), list_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 280.0)));
    let after: FrameStats = app.step_frame().unwrap();
    assert_eq!(clicks.get_untracked(), 1);
    assert!(switch_on.get_untracked());
    assert!(check_on.get_untracked());
    assert!(toggle_on.get_untracked());
    assert_eq!(input_val.get_untracked(), "euv");
    assert!((scroll_y.get_untracked() - 280.0).abs() < 0.01);
    assert_ne!(before.get_frame_hash(), 0);
    assert_ne!(after.get_frame_hash(), 0);
    assert_ne!(before.get_frame_hash(), after.get_frame_hash());
}

#[test]
fn shadcn_extra_components_and_responsive_shell_adapt_across_mobile_tablet_desktop() {
    let viewports: [(u32, u32, Breakpoint, ThemeMode); 5] = [
        (360, 800, Breakpoint::Compact, ThemeMode::Light),
        (390, 844, Breakpoint::Compact, ThemeMode::Dark),
        (768, 1024, Breakpoint::Medium, ThemeMode::Dark),
        (1280, 800, Breakpoint::Expanded, ThemeMode::Light),
        (1440, 900, Breakpoint::Expanded, ThemeMode::Dark),
    ];
    for (vw, vh, expected_bp, mode) in viewports.into_iter() {
        ReactiveRuntime::reset();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let route: Signal<String> = Signal::new("/home".to_string());
        let alert_open: Signal<bool> = Signal::new(true);
        let alert_confirmed: Signal<bool> = Signal::new(false);
        let coll_open: Signal<bool> = Signal::new(true);
        let tg_sel: Signal<usize> = Signal::new(0);
        let otp: Signal<String> = Signal::new("123456".to_string());
        let cmd_q: Signal<String> = Signal::new(String::new());
        let cmd_sel: Signal<Option<usize>> = Signal::new(None);
        let hover_open: Signal<bool> = Signal::new(true);
        let cal_day: Signal<u32> = Signal::new(15);
        let menu_act: Signal<Option<usize>> = Signal::new(Some(0));
        let car_idx: Signal<usize> = Signal::new(0);
        let ctx_open: Signal<bool> = Signal::new(true);
        let ctx_sel: Signal<Option<usize>> = Signal::new(None);
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vw, vh).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let _: NodeId = app.mount(move || {
            assert_eq!(use_breakpoint().get_untracked(), expected_bp);
            let vp_size: Size = use_viewport_size().get_untracked();
            assert!((vp_size.get_width() - (vw as f32)).abs() < 1.0);
            let nav: NodeId = view! {
                EuvSidebarNav {
                    items: vec![EuvNavItem::new("/home".to_string(), "Home".to_string())]
                    active_route: route
                    tokens: tokens
                }
            };
            let coll_body: NodeId = view! { text { "Collapsible content" } };
            let aspect_child: NodeId = view! { text { "16:9 Media" } };
            let column_group_rho_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            };
            let body: NodeId = view! {
                column {
                    style: column_group_rho_style
                    EuvMenubar {
                        menus: vec!["File".to_string(), "Edit".to_string(), "View".to_string()]
                        active_menu: menu_act
                        tokens: tokens
                    }
                    EuvToggleGroup {
                        options: vec!["Left".to_string(), "Center".to_string(), "Right".to_string()]
                        selected: tg_sel
                        tokens: tokens
                    }
                    EuvInputOtp {
                        value: otp
                        length: 6
                        tokens: tokens
                    }
                    EuvCollapsible {
                        open: coll_open
                        title: "Details".to_string()
                        content: coll_body
                        tokens: tokens
                    }
                    EuvCommand {
                        items: vec!["Build".to_string(), "Deploy".to_string()]
                        selected: cmd_sel
                        tokens: tokens
                        query: cmd_q
                        placeholder: "Search..."
                    }
                    EuvHoverCard {
                        trigger_label: "@shadcn".to_string()
                        title: "shadcn/ui".to_string()
                        tokens: tokens
                        open: hover_open
                        description: "Design system parity."
                    }
                    EuvContextMenu {
                        trigger_label: "Canvas Surface".to_string()
                        items: vec!["Inspect".to_string(), "Duplicate".to_string()]
                        tokens: tokens
                        open: ctx_open
                        selected: ctx_sel
                    }
                    EuvCalendar {
                        month_label: "November 2026".to_string()
                        days_in_month: 30
                        selected_day: cal_day
                        tokens: tokens
                    }
                    EuvAspectRatio {
                        ratio: 16.0 / 9.0
                        child: aspect_child
                        tokens: tokens
                    }
                    EuvCarousel {
                        slides: vec!["Slide A".to_string(), "Slide B".to_string()]
                        active_slide: car_idx
                        tokens: tokens
                    }
                    EuvAlertDialog {
                        open: alert_open
                        title: "Confirm".to_string()
                        confirmed: alert_confirmed
                        tokens: tokens
                        description: "Proceed?"
                        labels("Cancel", "Continue")
                    }
                }
            };
            view! {
                EuvAppShell {
                    brand: "shadcn-euv".to_string()
                    sidebar: nav
                    main_content: body
                    tokens: tokens
                }
            }
        });
        let stats: FrameStats = app.step_frame().unwrap();
        assert_ne!(stats.get_frame_hash(), 0);
        assert!(stats.get_draw_commands() >= 30);
        let overflows: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut bad: Vec<String> = Vec::new();
                for node in tree.get_nodes().iter() {
                    if !node.get_alive()
                        || node.get_style().get_layout().get_display() == Display::None
                    {
                        continue;
                    }
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    if rect_bounds.get_width() > 0.0 && rect_bounds.right() > (vw as f32) + 1.5 {
                        bad.push(format!(
                            "kind={:?} bounds={:?}",
                            node.get_kind(),
                            rect_bounds
                        ));
                    }
                }
                bad
            },
            Vec::new(),
        );
        assert_eq!(
            overflows.len(),
            0,
            "unexpected horizontal overflow at viewport {vw}x{vh}: {:?}",
            overflows
        );
    }
}

#[test]
fn hover_bubbling_and_hover_card_pointer_enter_leave_update_visual_state() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let hover_open: Signal<bool> = Signal::new(false);
    let mut btn_node: NodeId = NodeId::new(0, 0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let column_group_pi_style: Style = style! {
            Width::Size(Length::Number(640.0))
            Height::Size(Length::Number(480.0))
            Space::Padding(Edges::all(24.0))
            Space::Gap(Length::Number(16.0))
        };
        view! {
            column {
                style: column_group_pi_style
                EuvButton {
                    label: "Hover Target".to_string()
                    tokens: tokens
                    node_ref: btn_node
                }
                EuvHoverCard {
                    trigger_label: "@hover".to_string()
                    title: "Preview".to_string()
                    tokens: tokens
                    open: hover_open
                    description: "Triggered on hover"
                }
            }
        }
    });
    let idle: FrameStats = app.step_frame().unwrap();
    let btn_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree
                .get_node(btn_node)
                .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                .unwrap_or_default();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(btn_center.get_x(), btn_center.get_y()),
    ));
    let hovered: FrameStats = app.step_frame().unwrap();
    let is_btn_hovered: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(btn_node)
                .map(|target_node: &SceneNode| target_node.get_interaction().get_hovered())
                .unwrap_or(false)
        },
        false,
    );
    assert!(is_btn_hovered);
    assert_ne!(idle.get_frame_hash(), hovered.get_frame_hash());
}

#[test]
fn full_media_component_suite_renders_image_svg_gif_live_video_audio_pdf_and_html() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let gif_sig: Signal<GifAnimation> = Signal::new(GifAnimation::sample_neon_gif());
    let live_sig: Signal<LivePhotoAsset> = Signal::new(LivePhotoAsset::sample_live_photo());
    let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
    let audio_sig: Signal<AudioTrack> = Signal::new(AudioTrack::sample_synth_wav());
    let pdf_sig: Signal<PdfDocument> = Signal::new(PdfDocument::sample_pdf());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 1400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        view! {
            EuvPage {
                title: "Media Test".to_string()
                subtitle: "All 8 media types".to_string()
                tokens: tokens
                EuvImage {
                    asset: ImageAsset::sample_photo("Sample")
                    tokens: tokens
                }
                EuvSvgView {
                    document: SvgDocument::sample_svg()
                    label: "SVG".to_string()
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
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 40);
}

#[test]
fn rating_tooltip_context_menu_and_input_external_sync_update_pixels() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let rating: Signal<usize> = Signal::new(1);
    let text_sig: Signal<String> = Signal::new("init".to_string());
    let ctx_open: Signal<bool> = Signal::new(false);
    let ctx_sel: Signal<Option<usize>> = Signal::new(None);
    let mut tip_wrap: NodeId = NodeId::new(0, 0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let trig: NodeId = view! {
            EuvButton {
                label: "Tip Trigger".to_string()
                tokens: tokens
            }
        };
        let column_group_omicron_style: Style = style! {
            Width::Size(Length::Number(640.0))
            Height::Size(Length::Number(480.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(12.0))
        };
        view! {
            column {
                style: column_group_omicron_style
                EuvRating {
                    value: rating
                    max_stars: 5
                    tokens: tokens
                }
                EuvInput {
                    value: text_sig
                    placeholder: "External sync".to_string()
                    tokens: tokens
                }
                EuvTooltip {
                    text: "Hover Hint".to_string()
                    trigger: trig
                    tokens: tokens
                    node_ref: tip_wrap
                }
                EuvContextMenu {
                    trigger_label: "Target".to_string()
                    items: vec!["Copy".to_string(), "Paste".to_string()]
                    tokens: tokens
                    open: ctx_open
                    selected: ctx_sel
                }
            }
        }
    });
    let frame0: FrameStats = app.step_frame().unwrap();
    let _: bool = rating.set(5);
    let frame1: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame0.get_frame_hash(), frame1.get_frame_hash());
    let _: bool = text_sig.set("synced_externally".to_string());
    let frame2: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame1.get_frame_hash(), frame2.get_frame_hash());
    let tip_center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let rect_bounds: Rect = tree
                .get_node(tip_wrap)
                .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds())
                .unwrap_or_default();
            Point::new(
                rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(tip_center.get_x(), tip_center.get_y()),
    ));
    let frame3: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame2.get_frame_hash(), frame3.get_frame_hash());
    let _: bool = ctx_open.set(true);
    let frame4: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame3.get_frame_hash(), frame4.get_frame_hash());
}

#[test]
fn color_picker_time_picker_tag_input_interactive_tree_and_breadcrumb_work() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let color_sig: Signal<Color> = Signal::new(Color::hex(0x2563EB));
    let time_sig: Signal<(u8, u8)> = Signal::new((9, 30));
    let tags_sig: Signal<Vec<String>> = Signal::new(vec!["rust".to_string(), "native".to_string()]);
    let tree_sel: Signal<Option<String>> = Signal::new(None);
    let crumb_active: Signal<usize> = Signal::new(2);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let column_group_xi_style: Style = style! {
            Width::Size(Length::Number(800.0))
            Height::Size(Length::Number(900.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(12.0))
            Paint::Background(tokens.get_palette().get_background())
        };
        view! {
            column {
                style: column_group_xi_style
                EuvBreadcrumb {
                    segments: vec!["Home".to_string(), "Forms".to_string(), "Pickers".to_string()]
                    tokens: tokens
                    active: crumb_active
                }
                EuvColorPicker {
                    value: color_sig
                    tokens: tokens
                }
                EuvTimePicker {
                    value: time_sig
                    tokens: tokens
                }
                EuvTagInput {
                    tags: tags_sig
                    tokens: tokens
                    placeholder: "Add tag..."
                }
                EuvTree {
                    roots: vec![EuvTreeNode::new(
                        "Root".to_string(),
                        vec![EuvTreeNode::new("Child".to_string(), Vec::new())],
                    )]
                    tokens: tokens
                    selected: tree_sel
                }
            }
        }
    });
    let frame0: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame0.get_frame_hash(), 0);
    let _: bool = color_sig.set(Color::hex(0x16A34A));
    let _: bool = time_sig.set((14, 45));
    let _: bool = {
        if let Some(mut updated_value) = tags_sig.try_get_untracked() {
            {
                let items: &mut Vec<String> = &mut updated_value;
                items.push("gpu".to_string());
            }
            tags_sig.set(updated_value)
        } else {
            false
        }
    };
    let _: bool = tree_sel.set(Some("Child".to_string()));
    let _: bool = crumb_active.set(1);
    let frame1: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame0.get_frame_hash(), frame1.get_frame_hash());
    assert_eq!(tags_sig.get_untracked().len(), 3);
    assert_eq!(time_sig.get_untracked(), (14, 45));
}

#[test]
fn buttons_center_without_overflow_and_dropdowns_match_trigger_width() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let dd_open: Signal<bool> = Signal::new(true);
    let dd_sel: Signal<Option<usize>> = Signal::new(None);
    let sel_open: Signal<bool> = Signal::new(true);
    let sel_idx: Signal<usize> = Signal::new(0);
    let ctx_open: Signal<bool> = Signal::new(true);
    let ctx_sel: Signal<Option<usize>> = Signal::new(None);
    let date_open: Signal<bool> = Signal::new(true);
    let date_day: Signal<u32> = Signal::new(18);
    let mut grid_btn: NodeId = NodeId::default();
    let mut dd_node: NodeId = NodeId::default();
    let mut sel_node: NodeId = NodeId::default();
    let mut ctx_node: NodeId = NodeId::default();
    let mut date_node: NodeId = NodeId::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let b1: NodeId = EuvButton::new("Shadcn".to_string(), tokens)
            .outline()
            .small()
            .mount();
        let b2: NodeId = EuvButton::new("Linear".to_string(), tokens)
            .outline()
            .small()
            .mount();
        grid_btn = b1;
        let dd: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec!["Duplicate".to_string(), "Archive".to_string()],
            tokens,
        )
        .open(dd_open)
        .selected(dd_sel)
        .mount();
        dd_node = dd;
        let sel: NodeId = EuvSelect::new(
            vec!["Software".to_string(), "Hardware".to_string()],
            sel_idx,
            sel_open,
            tokens,
        )
        .mount();
        sel_node = sel;
        let cm: NodeId = EuvContextMenu::new(
            "Target Surface".to_string(),
            vec!["Inspect".to_string(), "Copy".to_string()],
            tokens,
        )
        .open(ctx_open)
        .selected(ctx_sel)
        .mount();
        ctx_node = cm;
        let dp: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), date_day, date_open, tokens).mount();
        date_node = dp;
        let column_group_nu_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let grid_style: Style = style! {
            Layout::GridColumns(GridTracks::Count(2))
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: column_group_nu_style
                grid {
                    style: grid_style
                    { b1 }
                    { b2 }
                }
                { dd }
                { sel }
                { cm }
                { dp }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (btn_b, txt_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let bn: &SceneNode = tree.get_node(grid_btn).unwrap();
            let tid: NodeId = tree.first_child(grid_btn).unwrap();
            let tn: &SceneNode = tree.get_node(tid).unwrap();
            (
                bn.get_layout_box().get_bounds(),
                tn.get_layout_box().get_bounds(),
            )
        },
        (Rect::default(), Rect::default()),
    );
    assert!(txt_b.get_x() >= btn_b.get_x() && txt_b.right() <= btn_b.right() + 1.0);
    assert!(txt_b.get_y() >= btn_b.get_y() && txt_b.bottom() <= btn_b.bottom() + 1.0);
    let btn_cx: f32 = btn_b.get_x() + btn_b.get_width() * 0.5;
    let txt_cx: f32 = txt_b.get_x() + txt_b.get_width() * 0.5;
    let btn_cy: f32 = btn_b.get_y() + btn_b.get_height() * 0.5;
    let txt_cy: f32 = txt_b.get_y() + txt_b.get_height() * 0.5;
    assert!(
        (btn_cx - txt_cx).abs() < 1.5 && (btn_cy - txt_cy).abs() < 1.5,
        "button text must be centered horizontally & vertically: btn={btn_b:?} txt={txt_b:?}"
    );
    let wrappers: [(&str, NodeId); 4] = [
        ("EuvDropdown", dd_node),
        ("EuvSelect", sel_node),
        ("EuvContextMenu", ctx_node),
        ("EuvDatePicker", date_node),
    ];
    for (name, wid_node) in wrappers.into_iter() {
        let (trig_w, menu_w): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let ch: Vec<NodeId> = tree.children_vec(wid_node);
                let tw: f32 = tree
                    .get_node(ch[0])
                    .unwrap()
                    .get_layout_box()
                    .get_bounds()
                    .get_width();
                let mw: f32 = tree
                    .get_node(ch[1])
                    .unwrap()
                    .get_layout_box()
                    .get_bounds()
                    .get_width();
                (tw, mw)
            },
            (0.0, 0.0),
        );
        assert!(
            trig_w > 100.0 && (trig_w - menu_w).abs() <= 1.0,
            "{name} dropdown menu width ({menu_w}) must align 1:1 with trigger width ({trig_w})"
        );
    }
}

#[test]
fn router_lazy_mounting_freeze_destroy_alive_and_double_back_exit_work() {
    ReactiveRuntime::reset();
    let home_builds: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let freeze_builds: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let destroy_builds: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let alive_builds: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let freeze_effect_runs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let alive_effect_runs: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let shared_counter: Signal<u32> = Signal::new(1);
    let modal_open: Signal<bool> = Signal::new(false);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let hb: Rc<Cell<u32>> = home_builds.clone();
    let frame_pixels: Rc<Cell<u32>> = freeze_builds.clone();
    let db: Rc<Cell<u32>> = destroy_builds.clone();
    let ab: Rc<Cell<u32>> = alive_builds.clone();
    let fe: Rc<Cell<u32>> = freeze_effect_runs.clone();
    let ae: Rc<Cell<u32>> = alive_effect_runs.clone();
    let router: EuvRouter = EuvRouter::new("/")
        .route_with_retention(
            "/",
            "Home",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                hb.set(hb.get() + 1);
                let column_group_mu_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                };
                view! {
                    column {
                        style: column_group_mu_style
                        text { "Home Root" }
                    }
                }
            },
        )
        .route_with_retention(
            "/freeze",
            "Freeze",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                frame_pixels.set(frame_pixels.get() + 1);
                let fe_in: Rc<Cell<u32>> = fe.clone();
                let _: Effect = Effect::new(move || {
                    let _: u32 = shared_counter.get();
                    fe_in.set(fe_in.get() + 1);
                });
                view! { text { "Frozen Page" } }
            },
        )
        .route_with_retention(
            "/destroy",
            "Destroy",
            PageRetention::Destroy,
            move |_: &EuvRouteMatch| {
                db.set(db.get() + 1);
                view! { text { "Destroyed Page" } }
            },
        )
        .route_with_retention(
            "/alive",
            "Alive",
            PageRetention::Alive,
            move |_: &EuvRouteMatch| {
                ab.set(ab.get() + 1);
                let ae_in: Rc<Cell<u32>> = ae.clone();
                let _: Effect = Effect::new(move || {
                    let _: u32 = shared_counter.get();
                    ae_in.set(ae_in.get() + 1);
                });
                view! { text { "Alive Page" } }
            },
        );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(420, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let router_m: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_m.outlet(|_: &EuvRouteMatch| view! { text { "Fallback" } });
            let _: &mut EuvRouterOutlet = outlet_val.set_double_back_exit(true);
            outlet_val
        }
        .mount();
        let modal: NodeId = view! {
            EuvModal {
                open: modal_open
                title: "Overlay".to_string()
                body: view! { text { "Body" } }
                tokens: tokens
            }
        };
        let column_group_lambda_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: column_group_lambda_style
                { outlet }
                { modal }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(home_builds.get(), 1);
    assert_eq!(freeze_builds.get(), 0);
    assert_eq!(destroy_builds.get(), 0);
    assert_eq!(alive_builds.get(), 0);
    router.push("/freeze");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(freeze_builds.get(), 1);
    assert_eq!(freeze_effect_runs.get(), 1);
    router.push("/alive");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(alive_builds.get(), 1);
    assert_eq!(alive_effect_runs.get(), 1);
    router.push("/destroy");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(destroy_builds.get(), 1);
    for item_val in 2..=12 {
        let _: bool = shared_counter.set(item_val);
    }
    assert_eq!(freeze_effect_runs.get(), 1);
    assert!(alive_effect_runs.get() >= 10);
    router.push("/freeze");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(freeze_builds.get(), 1);
    assert_eq!(freeze_effect_runs.get(), 2);
    router.push("/destroy");
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_eq!(destroy_builds.get(), 2);
    let _: bool = modal_open.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert!(!modal_open.get_untracked());
    assert_eq!(router.get_current_path().get_untracked(), "/destroy");
    assert!(app.get_running());
    while router.get_can_go_back().get_untracked() {
        app.dispatch_window_event(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
        ));
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(router.get_current_path().get_untracked(), "/");
    assert!(app.get_running());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(app.get_running());
    assert!(!app.get_context().get_exit_requested().get_untracked());
    let prompt_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Text(token_val) if token_val == DOUBLE_BACK_EXIT_PROMPT)
                    && scene_node.get_layout_box().get_bounds().get_width() > 0.0
                    && scene_node.get_layout_box().get_bounds().get_height() > 0.0
            })
        },
        false,
    );
    assert!(prompt_visible);
    for _ in 0..50 {
        let _: FrameStats = app.step_game_frame(0.05).unwrap();
    }
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_game_frame(0.05).unwrap();
    assert!(app.get_running());
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Back, Modifiers::default(), false),
    ));
    assert!(app.get_context().get_exit_requested().get_untracked());
    assert!(!app.get_running());
}

#[test]
fn eva_code_block_full_markdown_suite_and_fullscreen_swipe_gesture_work() {
    ReactiveRuntime::reset();
    let light_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Light);
    let dark_eva: CodeThemePalette = CodeThemePalette::resolve(ThemeMode::Dark);
    assert_eq!(light_eva.get_background(), Color::hex(0xEBEEF5));
    assert_eq!(light_eva.get_keyword(), Color::hex(0x7C4DFF));
    assert_eq!(light_eva.get_function(), Color::hex(0x437AED));
    assert_eq!(dark_eva.get_background(), Color::hex(0x282C34));
    assert_eq!(dark_eva.get_keyword(), Color::hex(0xA78CFA));
    assert_eq!(dark_eva.get_function(), Color::hex(0x6495EE));
    let tokens_dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let copied: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let copied_c: Rc<Cell<usize>> = copied.clone();
    let route: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route
                tokens: tokens_dark
            }
        };
        let md_src: String = "# Eva Studio\n\n> [!TIP]\n> Exact VS Code Eva Dark Bold.\n\n- [x] Ready\n- [ ] Pending\n\n| Key | Value |\n| :--- | ---: |\n| Theme | Eva Dark |\n\n```rust\nfn main() { let x: i32 = 42; }\n```\n\n<details>\n<summary>More</summary>\nDetails body\n</details>\n".to_string();
        let column_group_kappa_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let body: NodeId = view! {
            column {
                style: column_group_kappa_style
                EuvCodeBlock {
                    code: "pub fn hello() -> i32 { 42 }".to_string()
                    tokens: tokens_dark
                    language: "rust"
                    filename: "lib.rs"
                    line_numbers: true
                    on_copy: move |txt: &str| {
                        copied_c.set(txt.len());
                    }
                }
                EuvMarkdown {
                    source: md_src
                    tokens: tokens_dark
                }
            }
        };
        view! {
            EuvAppShell {
                brand: "Eva Docs".to_string()
                sidebar: nav
                main_content: body
                tokens: tokens_dark
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let f0: FrameStats = app.step_frame().unwrap();
    assert_ne!(f0.get_frame_hash(), 0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(1, 220.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(1, 330.0, 404.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(1, 330.0, 404.0),
    ));
    let f1: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    assert!(EuvOverlayStack::active_count() >= 1);
    assert!(EuvOverlayStack::dismiss_top());
}

#[test]
fn floating_bottom_nav_is_centered_with_side_margins_and_bottom_lift() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(768, 1024).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                ]
                active_route: route
                tokens: tokens
            }
        };
        let bottom: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                    EuvNavItem::new("/lab".to_string(), "Cases".to_string()),
                    EuvNavItem::new("/stress".to_string(), "Stress".to_string()),
                    EuvNavItem::new("/game3d".to_string(), "3D RT".to_string()),
                ]
                active_route: route
                tokens: tokens
            }
        };
        let column_group_iota_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let body: NodeId = view! {
            column {
                style: column_group_iota_style
                text { "Floating Dock Body" }
            }
        };
        view! {
            EuvAppShell {
                brand: "Floating Dock".to_string()
                sidebar: nav
                main_content: body
                tokens: tokens
                route: route
                bottom_nav: bottom
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let desktop_dock_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                let lay: LayoutStyle = scene_node.get_style().get_layout();
                scene_node.get_alive()
                    && lay.get_position() == Position::Fixed
                    && lay.get_z_index() == Z_INDEX_CHROME
                    && lay.get_display() != Display::None
            })
        },
        false,
    );
    assert!(!desktop_dock_visible);
    for (vp_w, vp_h) in [(768_u32, 1024_u32), (390_u32, 844_u32)].into_iter() {
        app.dispatch_window_event(WindowEvent::Resized(wid, vp_w, vp_h, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        let dock_bounds: Option<Rect> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes().iter().find_map(|target_node: &SceneNode| {
                    let lay: LayoutStyle = target_node.get_style().get_layout();
                    let rect_bounds: Rect = target_node.get_layout_box().get_bounds();
                    if target_node.get_alive()
                        && lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() != Display::None
                        && (rect_bounds.get_height() - 60.0).abs() < 1.0
                    {
                        Some(rect_bounds)
                    } else {
                        None
                    }
                })
            },
            None,
        );
        let dock: Rect = dock_bounds.expect("floating bottom nav dock must exist on mobile");
        let w_f: f32 = vp_w as f32;
        let h_f: f32 = vp_h as f32;
        assert!(dock.get_width() <= w_f - 18.0 && dock.get_width() <= 540.5);
        assert!(dock.get_x() >= 9.0 && w_f - dock.right() >= 9.0);
        assert!(((dock.get_x() + dock.get_width() * 0.5) - w_f * 0.5).abs() <= 1.5);
        assert!(h_f - dock.bottom() >= 9.0);
    }
}

#[test]
fn compact_desktop_routes_glide_vertically_without_sliding() {
    for platform in [
        PlatformKind::MacOs,
        PlatformKind::Windows,
        PlatformKind::Linux,
    ] {
        ReactiveRuntime::reset();
        set_reduced_motion(false);
        let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
        let mounted: EuvRouter = router.clone();
        let mut window: WindowConfig = WindowConfig::default();
        window
            .set_size(390, 844)
            .set_render(RenderConfig::software());
        let mut config: AppConfig = AppConfig::default();
        config.set_window(window);
        let mut app: App = App::with_platform(
            config,
            Box::new(HeadlessPlatform::emulating(
                platform,
                1.0,
                SafeAreaInsets::default(),
            )),
        )
        .unwrap();
        let outlet: NodeId = app.mount(move || {
            {
                let mut outlet_val: EuvRouterOutlet =
                    mounted.outlet(|_: &EuvRouteMatch| view! { column {} });
                let _: &mut EuvRouterOutlet =
                    outlet_val.set_route_order(vec!["/".to_string(), "/next".to_string()]);
                outlet_val
            }
            .mount()
        });
        let _: FrameStats = app.step_frame().unwrap();
        router.push("/next");
        for _ in 0..4 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let visible: Vec<PaintStyle> = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.children_iter(outlet)
                    .filter_map(|id: NodeId| {
                        let node: &SceneNode = tree.get_node(id)?;
                        let style: &Style = node.style_ref();
                        (style.get_layout().get_display() != Display::None)
                            .then(|| style.get_paint())
                    })
                    .collect()
            },
            Vec::new(),
        );
        assert_eq!(visible.len(), 1, "{platform:?}");
        let paint: PaintStyle = visible[0];
        assert_eq!(paint.get_transform().get_translate_x(), 0.0);
        assert!(paint.get_transform().get_translate_y() > 0.0);
        assert!(paint.get_opacity() > 0.0 && paint.get_opacity() < 1.0);
    }
}

#[test]
fn coupled_route_transition_moves_outgoing_and_incoming_edge_to_edge_1_to_1() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let router_c: EuvRouter = router.clone();
    let theme_c: UiThemeState = theme.clone();
    let order: Vec<String> = vec!["/".to_string(), "/docs".to_string(), "/lab".to_string()];
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let mut app: App = App::with_platform(
        config_spec,
        Box::new(HeadlessPlatform::emulating(
            PlatformKind::Ios,
            1.0,
            SafeAreaInsets::default(),
        )),
    )
    .unwrap();
    let outlet_id: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_c.outlet(move |matrix_elems: &EuvRouteMatch| {
                    let label: String = format!("Page {}", matrix_elems.get_path());
                    let column_group_theta_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(900.0))
                    };
                    let text_fifth_style: Style = style! {
                        Text::Size(Length::Number(16.0))
                        Text::Color(tokens.get_palette().get_foreground())
                    };
                    view! {
                        column {
                            style: column_group_theta_style
                            text {
                                style: text_fifth_style
                                { label }
                            }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_c));
            let _: &mut EuvRouterOutlet = outlet_val.set_route_order(order);
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let outlet_w: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(outlet_id)
                .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_bounds().get_width())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((outlet_w - 800.0).abs() <= 1.0);
    router.push("/docs");
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mid_fwd: Vec<(f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(outlet_id);
            children
                .into_iter()
                .filter_map(|cid: NodeId| {
                    let node: &SceneNode = tree.get_node(cid)?;
                    if !node.get_alive()
                        || node.get_style().get_layout().get_display() == Display::None
                    {
                        return None;
                    }
                    let paint: PaintStyle = node.get_style().get_paint();
                    Some((paint.get_transform().get_translate_x(), paint.get_opacity()))
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(mid_fwd.len(), 2);
    let mut xs_fwd: Vec<f32> = mid_fwd
        .iter()
        .map(|point_val: &(f32, f32)| point_val.0)
        .collect();
    xs_fwd.sort_by(|alpha_val: &f32, blue_val: &f32| alpha_val.total_cmp(blue_val));
    assert!(xs_fwd[0] < -10.0);
    assert!(xs_fwd[1] > 10.0);
    assert!(((xs_fwd[1] - xs_fwd[0]) - outlet_w).abs() <= 2.0);
    assert!(
        mid_fwd
            .iter()
            .all(|palette_val: &(f32, f32)| (palette_val.1 - 1.0).abs() < 0.01)
    );
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    router.push("/");
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mid_back: Vec<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(outlet_id);
            children
                .into_iter()
                .filter_map(|cid: NodeId| {
                    let node: &SceneNode = tree.get_node(cid)?;
                    if !node.get_alive()
                        || node.get_style().get_layout().get_display() == Display::None
                    {
                        return None;
                    }
                    Some(
                        node.get_style()
                            .get_paint()
                            .get_transform()
                            .get_translate_x(),
                    )
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(mid_back.len(), 2);
    let mut xs_back: Vec<f32> = mid_back;
    xs_back.sort_by(|first_val: &f32, byte_val: &f32| first_val.total_cmp(byte_val));
    assert!(xs_back[0] < -10.0);
    assert!(xs_back[1] > 10.0);
    assert!(((xs_back[1] - xs_back[0]) - outlet_w).abs() <= 2.0);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = app.get_context().get_swipe_drag_offset().set(-160.0);
    let _: FrameStats = app.step_frame().unwrap();
    let drag_xs: Vec<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let children: Vec<NodeId> = tree.children_vec(outlet_id);
            children
                .into_iter()
                .filter_map(|cid: NodeId| {
                    let node: &SceneNode = tree.get_node(cid)?;
                    if !node.get_alive()
                        || node.get_style().get_layout().get_display() == Display::None
                    {
                        return None;
                    }
                    Some(
                        node.get_style()
                            .get_paint()
                            .get_transform()
                            .get_translate_x(),
                    )
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(drag_xs.len(), 2);
    let mut sorted_drag: Vec<f32> = drag_xs;
    sorted_drag.sort_by(|area_val: &f32, bounds_val: &f32| area_val.total_cmp(bounds_val));
    assert!((sorted_drag[0] - (-160.0)).abs() <= 1.0);
    assert!((sorted_drag[1] - (outlet_w - 160.0)).abs() <= 1.0);
}

#[test]
fn router_preserves_per_page_scroll_on_freeze_and_theme_toggle_and_resets_on_destroy() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let mounts_a: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let mounts_c: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let ma: Rc<Cell<u32>> = Rc::clone(&mounts_a);
    let mc: Rc<Cell<u32>> = Rc::clone(&mounts_c);
    let theme_route_c: UiThemeState = theme.clone();
    let router: EuvRouter = EuvRouter::new("/a")
        .with_default_retention(PageRetention::Freeze)
        .route_with_retention(
            "/c",
            "Destroy Page",
            PageRetention::Destroy,
            move |_: &EuvRouteMatch| {
                mc.set(mc.get() + 1);
                let tok: ThemeTokens =
                    ReactiveRuntime::untracked(|| theme_route_c.get_tokens().get());
                let rows: Vec<NodeId> = (0usize..36usize)
                    .map(|idx: usize| {
                        let row_sixth_style: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Height::Size(Length::Number(32.0))
                            Paint::Background(tok.get_palette().get_card())
                        };
                        let text_quaternary_style: Style = style! {
                            Text::Color(tok.get_palette().get_foreground())
                        };
                        view! {
                            row {
                                style: row_sixth_style
                                text {
                                    style: text_quaternary_style
                                    { format!("/c row {}", idx) }
                                }
                            }
                        }
                    })
                    .collect();
                let column_group_eta_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(4.0))
                };
                view! {
                    column {
                        style: column_group_eta_style
                        ..rows
                    }
                }
            },
        );
    let router_c: EuvRouter = router.clone();
    let theme_c: UiThemeState = theme.clone();
    let theme_outlet: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 400).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let outlet_id: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_c.outlet(move |matrix_elems: &EuvRouteMatch| {
                    if matrix_elems.get_path() == "/a" {
                        ma.set(ma.get() + 1);
                    }
                    let tok: ThemeTokens =
                        ReactiveRuntime::untracked(|| theme_c.get_tokens().get());
                    let rows: Vec<NodeId> = (0usize..36usize)
                        .map(|idx: usize| {
                            let row_fifth_style: Style = style! {
                                Width::Size(Length::Percent(100.0))
                                Height::Size(Length::Number(32.0))
                                Paint::Background(tok.get_palette().get_card())
                            };
                            let text_tertiary_style: Style = style! {
                                Text::Color(tok.get_palette().get_foreground())
                            };
                            view! {
                                row {
                                    style: row_fifth_style
                                    text {
                                        style: text_tertiary_style
                                        { format!("{} row {}", matrix_elems.get_path(), idx) }
                                    }
                                }
                            }
                        })
                        .collect();
                    let column_group_zeta_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Space::Gap(Length::Number(4.0))
                    };
                    view! {
                        column {
                            style: column_group_zeta_style
                            ..rows
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_outlet));
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mounts_a.get(), 1);
    let scroll_a: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(outlet_id).unwrap(),
        NodeId::default(),
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(scroll_a) {
                node.get_mut_layout_box()
                    .set_scroll_offset(Point::new(0.0, 220.0));
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    theme.select_scheme(DesignScheme::AntDesign);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mounts_a.get(), 1);
    let scroll_after_theme: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_a)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((scroll_after_theme - 220.0).abs() <= 1.0);
    router.push("/b");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    router.push("/a");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(mounts_a.get(), 1);
    let scroll_after_resume: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_a)
                .map(|target_node: &SceneNode| {
                    target_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!((scroll_after_resume - 220.0).abs() <= 1.0);
    router.push("/c");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(mounts_c.get(), 1);
    let scroll_c1: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_iter(outlet_id)
                .find(|cid: &NodeId| {
                    tree.get_node(*cid)
                        .map(|cn: &SceneNode| {
                            cn.get_alive()
                                && cn.get_style().get_layout().get_display() != Display::None
                        })
                        .unwrap_or(false)
                })
                .unwrap()
        },
        NodeId::default(),
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(scroll_c1) {
                node.get_mut_layout_box()
                    .set_scroll_offset(Point::new(0.0, 180.0));
            }
        },
        (),
    );
    router.push("/a");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    router.push("/c");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(mounts_c.get(), 2);
    let scroll_c2_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_iter(outlet_id)
                .find_map(|cid: NodeId| {
                    let cn: &SceneNode = tree.get_node(cid)?;
                    if cn.get_alive() && cn.get_style().get_layout().get_display() != Display::None
                    {
                        Some(cn.get_layout_box().get_scroll_offset().get_y())
                    } else {
                        None
                    }
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(scroll_c2_y.abs() <= 0.5);
}

#[test]
fn code_block_supports_hv_scroll_fullscreen_modal_clipboard_and_selectable() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut lines: Vec<String> = Vec::with_capacity(32);
    lines.push(
        "pub fn very_long_function_signature_demonstrating_horizontal_scroll(alpha: usize, beta: usize, gamma: usize, delta: usize) -> usize {"
            .to_string(),
    );
    for idx in 1..31 {
        lines.push(format!(
            "    let accumulator_{idx}: usize = alpha + beta + gamma + delta + {idx};"
        ));
    }
    lines.push("    accumulator_30".to_string());
    lines.push("}".to_string());
    let sample_code: String = lines.join("\n");
    let copied_len: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let copied_c: Rc<Cell<usize>> = Rc::clone(&copied_len);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 600).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let column_group_epsilon_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(12.0))
        };
        view! {
            column {
                style: column_group_epsilon_style
                EuvCodeBlock {
                    code: sample_code
                    tokens: tokens
                    language: "rust"
                    filename: "long_scroll.rs"
                    line_numbers: true
                    max_height: 200.0
                    size_mode: EuvCodeBlockSizeMode::Fixed
                    selectable: true
                    on_copy: move |s: &str| {
                        copied_c.set(s.len());
                    }
                }
            }
        }
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, has_selectable_code, fs_btn_pt, copy_btn_pt, card_h, closed_portal_ok): (
        f32,
        f32,
        bool,
        Option<Point>,
        Option<Point>,
        f32,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut mx: f32 = 0.0;
            let mut my: f32 = 0.0;
            let mut sel_ok: bool = false;
            let mut fs_pt: Option<Point> = None;
            let mut cp_pt: Option<Point> = None;
            let mut root_card_h: f32 = 0.0;
            let mut portal_hidden: bool = false;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                let lay: LayoutStyle = item_count.get_style().get_layout();
                if matches!(item_count.get_kind(), NodeKind::Portal) {
                    portal_hidden = lay.get_display() == Display::None
                        && lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_FULLSCREEN;
                }
                if matches!(item_count.get_kind(), NodeKind::ScrollView) {
                    let lb: LayoutBox = item_count.get_layout_box();
                    let cur_mx: f32 = (lb.get_content_size().get_width()
                        - lb.get_content_bounds().get_width())
                    .max(0.0);
                    let cur_my: f32 = (lb.get_content_size().get_height()
                        - lb.get_content_bounds().get_height())
                    .max(0.0);
                    mx = mx.max(cur_mx);
                    my = my.max(cur_my);
                    if root_card_h == 0.0
                        && let Some(pid) = item_count.parent_id()
                        && let Some(pnode) = tree.get_node(pid)
                    {
                        root_card_h = pnode.get_layout_box().get_bounds().get_height();
                    }
                }
                if let NodeKind::Text(blend_factor) = item_count.get_kind()
                    && blend_factor.contains("very_long_function_signature")
                    && tree.is_node_selectable(nid)
                {
                    sel_ok = true;
                }
                if let Some(a11y) = item_count.a11y_props_ref() {
                    if a11y.get_label() == "Fullscreen"
                        && let Some(blue_val) = tree.node_screen_bounds(nid)
                    {
                        fs_pt = Some(Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        ));
                    }
                    if a11y.get_label() == "Copy"
                        && let Some(byte_val) = tree.node_screen_bounds(nid)
                    {
                        cp_pt = Some(Point::new(
                            byte_val.get_x() + byte_val.get_width() * 0.5,
                            byte_val.get_y() + byte_val.get_height() * 0.5,
                        ));
                    }
                }
            }
            (mx, my, sel_ok, fs_pt, cp_pt, root_card_h, portal_hidden)
        },
        (0.0, 0.0, false, None, None, 0.0, false),
    );
    assert!(max_x > 20.0);
    assert!(max_y > 20.0);
    assert!(has_selectable_code);
    assert!(card_h > 40.0 && card_h < 280.0);
    assert!(closed_portal_ok);
    let cp_pt: Point = copy_btn_pt.expect("copy button must exist");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(cp_pt.get_x(), cp_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(cp_pt.get_x(), cp_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(copied_len.get() > 100);
    let fs_pt: Point = fs_btn_pt.expect("fullscreen button must exist");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fs_pt.get_x(), fs_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fs_pt.get_x(), fs_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(EuvOverlayStack::active_count() >= 1);
    let (has_close_btn, open_portal_ok): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let close_ok: bool = tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && scene_node
                        .a11y_props_ref()
                        .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Close")
            });
            let portal_vis: bool = tree.get_nodes().iter().any(|target_node: &SceneNode| {
                target_node.get_alive()
                    && matches!(target_node.get_kind(), NodeKind::Portal)
                    && target_node.get_style().get_layout().get_display() == Display::Flex
                    && target_node.get_style().get_layout().get_position() == Position::Fixed
                    && target_node.get_style().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
            });
            (close_ok, portal_vis)
        },
        (false, false),
    );
    assert!(has_close_btn);
    assert!(open_portal_ok);
    assert!(EuvOverlayStack::dismiss_top());
    for _ in 0..25 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    assert!(!is_fullscreen_active());
    let portal_rehidden: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|node_entry: &SceneNode| {
                node_entry.get_alive()
                    && matches!(node_entry.get_kind(), NodeKind::Portal)
                    && node_entry.get_style().get_layout().get_display() == Display::None
            })
        },
        false,
    );
    assert!(portal_rehidden);
}

#[test]
fn full_markdown_and_vector_mermaid_parse_and_render_all_constructs() {
    ReactiveRuntime::reset();
    let inlines: Vec<EuvMarkdownInline> = EuvMarkdown::parse_inlines(
        "**bold** *italic* ***both*** ~~del~~ ==mark== ^2^ ~2~ `code` $x^2 + \\alpha$ [^1] <kbd>K</kbd> :rocket: <https://euv-dev.github.io/euv/>",
    );
    assert!(
        inlines
            .iter()
            .any(|step_index: &EuvMarkdownInline| matches!(step_index, EuvMarkdownInline::Bold(_)))
    );
    assert!(
        inlines
            .iter()
            .any(|cursor_index: &EuvMarkdownInline| matches!(
                cursor_index,
                EuvMarkdownInline::Italic(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_primary: &EuvMarkdownInline| matches!(
                item_index_primary,
                EuvMarkdownInline::BoldItalic(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_secondary: &EuvMarkdownInline| matches!(
                item_index_secondary,
                EuvMarkdownInline::Strike(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_next: &EuvMarkdownInline| matches!(
                item_index_next,
                EuvMarkdownInline::Highlight(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_alt: &EuvMarkdownInline| matches!(
                item_index_alt,
                EuvMarkdownInline::Superscript(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_inner: &EuvMarkdownInline| matches!(
                item_index_inner,
                EuvMarkdownInline::Subscript(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_local: &EuvMarkdownInline| matches!(
                item_index_local,
                EuvMarkdownInline::Math(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_cur: &EuvMarkdownInline| matches!(
                item_index_cur,
                EuvMarkdownInline::FootnoteRef(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_slot: &EuvMarkdownInline| matches!(
                item_index_slot,
                EuvMarkdownInline::Kbd(_)
            ))
    );
    assert!(
        inlines
            .iter()
            .any(|item_index_2: &EuvMarkdownInline| matches!(
                item_index_2,
                EuvMarkdownInline::Link { .. }
            ))
    );
    assert_eq!(resolve_emoji_shortcode("rocket"), Some("🚀"));
    let math_out: String = format_latex_math("\\frac{-b \\pm \\sqrt{b^2 - 4ac}}{2a} \\to \\infty");
    assert!(math_out.contains('±'));
    assert!(math_out.contains('√'));
    assert!(math_out.contains('→'));
    assert!(math_out.contains('∞'));
    assert!(matches!(
        parse_mermaid_diagram("flowchart LR\nA[Start] --> B{Decide}\nB -->|Yes| C((Done))"),
        MermaidDiagram::Flowchart { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("sequenceDiagram\nAlice->>Bob: Hello\nBob-->>Alice: Hi"),
        MermaidDiagram::Sequence { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("stateDiagram-v2\n[*] --> Idle\nIdle --> Running: go"),
        MermaidDiagram::State { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("classDiagram\nclass Engine {\n+render()\n}\nEngine <|-- Native"),
        MermaidDiagram::Class { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("erDiagram\nUSER ||--o{ ORDER : places"),
        MermaidDiagram::Er { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("pie title Budget\n\"Layout\" : 20\n\"Paint\" : 80"),
        MermaidDiagram::Pie { .. }
    ));
    assert!(matches!(
        parse_mermaid_diagram("gantt\ntitle Plan\nsection Core\nTask A :done, 2026-01-01, 10d"),
        MermaidDiagram::Gantt { .. }
    ));
    let full_doc: &str = "# Title {#custom}\n\nParagraph with [Ref][r] and [^1].\n\n> [!NOTE]\n> Note line\n\n> [!WARNING]\n> Warn line\n\n$$\\sum_{k=1}^{\\infty} \\frac{1}{k^2} = \\frac{\\pi^2}{6}$$\n\nTerm\n: Definition line\n\n```mermaid\nflowchart TD\nA[Input] --> B[Output]\n```\n\n```mermaid\npie title Share\n\"A\" : 40\n\"B\" : 60\n```\n\n[r]: https://euv-dev.github.io/euv/\n[^1]: Footnote body.\n";
    let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(full_doc);
    assert!(
        blocks
            .iter()
            .any(|blue_val_primary: &EuvMarkdownBlock| matches!(
                blue_val_primary,
                EuvMarkdownBlock::MathBlock(_)
            ))
    );
    assert!(
        blocks
            .iter()
            .any(|blue_val_secondary: &EuvMarkdownBlock| matches!(
                blue_val_secondary,
                EuvMarkdownBlock::DefinitionList(_)
            ))
    );
    assert!(
        blocks
            .iter()
            .any(|blue_val_next: &EuvMarkdownBlock| matches!(
                blue_val_next,
                EuvMarkdownBlock::Footnotes(_)
            ))
    );
    assert_eq!(
        blocks
            .iter()
            .filter(|blue_val_alt: &&EuvMarkdownBlock| matches!(
                blue_val_alt,
                EuvMarkdownBlock::Mermaid { .. }
            ))
            .count(),
        2
    );
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let scroll_sixth_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let euv_card_style: Style = style! {
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        view! {
            scroll {
                style: scroll_sixth_style
                EuvCard {
                    title: "Selectable Card".to_string()
                    tokens: tokens
                    style: euv_card_style
                    EuvAlert {
                        title: "Selectable Alert".to_string()
                        description: "Alert description text".to_string()
                        tone: EuvTone::Primary
                        tokens: tokens
                        style: euv_card_style
                    }
                }
                EuvMarkdown {
                    source: full_doc.to_string()
                    tokens: tokens
                    selectable: true
                }
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 20);
    let (card_sel, alert_sel): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut c_ok: bool = false;
            let mut a_ok: bool = false;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if let NodeKind::Text(blend_factor) = item_count.get_kind() {
                    if blend_factor == "Selectable Card" && tree.is_node_selectable(nid) {
                        c_ok = true;
                    }
                    if blend_factor == "Alert description text" && tree.is_node_selectable(nid) {
                        a_ok = true;
                    }
                }
            }
            (c_ok, a_ok)
        },
        (false, false),
    );
    assert!(card_sel);
    assert!(alert_sel);
}

#[test]
fn bottom_nav_uses_disciplined_radii_and_slides_active_indicator() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(768, 1024).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route
                tokens: tokens
            }
        };
        let bottom: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                    EuvNavItem::new("/lab".to_string(), "Cases".to_string()),
                    EuvNavItem::new("/stress".to_string(), "Stress".to_string()),
                    EuvNavItem::new("/game3d".to_string(), "3D".to_string()),
                ]
                active_route: route
                tokens: tokens
            }
        };
        let column_group_delta_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let body: NodeId = view! {
            column {
                style: column_group_delta_style
                text { "Dock Test" }
            }
        };
        view! {
            EuvAppShell {
                brand: "Dock".to_string()
                sidebar: nav
                main_content: body
                tokens: tokens
                route: route
                bottom_nav: bottom
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (dock_radius, ind_node, ind_radius, ind_cy, tab_cy): (f32, NodeId, f32, f32, f32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut d_rad: f32 = 999.0;
                let mut i_id: NodeId = NodeId::default();
                let mut i_rad: f32 = 999.0;
                let mut i_cy: f32 = 0.0;
                let mut t_cy: f32 = 0.0;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let lay: LayoutStyle = item_count.get_style().get_layout();
                    let rect_bounds: Rect = item_count.get_layout_box().get_bounds();
                    if lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && (rect_bounds.get_height() - 60.0).abs() < 1.0
                    {
                        d_rad = item_count
                            .get_style()
                            .get_paint()
                            .get_radius()
                            .get_top_left();
                    }
                    if lay.get_position() == Position::Absolute
                        && lay.get_z_index() == 0
                        && lay.get_height() == Length::Percent(100.0)
                        && rect_bounds.get_height() >= 40.0
                    {
                        i_id = NodeId::new(idx as u32, item_count.get_generation());
                        i_cy = rect_bounds.get_y() + rect_bounds.get_height() * 0.5;
                        if let Some(child_id) = tree.first_child(i_id)
                            && let Some(child_n) = tree.get_node(child_id)
                        {
                            i_rad = child_n.get_style().get_paint().get_radius().get_top_left();
                        }
                    }
                    if lay.get_z_index() == 1
                        && lay.get_height() == Length::Percent(100.0)
                        && rect_bounds.get_height() >= 40.0
                        && t_cy == 0.0
                    {
                        t_cy = rect_bounds.get_y() + rect_bounds.get_height() * 0.5;
                    }
                }
                (d_rad, i_id, i_rad, i_cy, t_cy)
            },
            (999.0, NodeId::default(), 999.0, 0.0, 0.0),
        );
    assert!(dock_radius <= 14.0);
    assert!(ind_radius <= 10.0);
    assert!((ind_cy - tab_cy).abs() <= 1.0);
    let expected_muted: Color = tokens.get_palette().get_muted_foreground();
    let expected_primary_fg: Color = tokens.get_palette().get_primary_foreground();
    let _: bool = app
        .get_context()
        .get_swipe_drag_offset()
        .set_if_changed(-480.0);
    let _: FrameStats = app.step_frame().unwrap();
    let home_color_mid_drag: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().find_map(|scene_node: &SceneNode| {
                if scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Text(token_val) if token_val == "Home")
                    && (scene_node.get_style().get_text().get_font_size() - 10.5).abs() < 0.2
                {
                    Some(scene_node.get_style().get_text().get_color())
                } else {
                    None
                }
            })
        },
        None,
    );
    assert_eq!(home_color_mid_drag, Some(expected_muted));
    let _: bool = app
        .get_context()
        .get_swipe_drag_offset()
        .set_if_changed(0.0);
    let _: FrameStats = app.step_frame().unwrap();
    let home_color_settled: Option<Color> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().find_map(|target_node: &SceneNode| {
                if target_node.get_alive()
                    && matches!(target_node.get_kind(), NodeKind::Text(target_val) if target_val == "Home")
                    && (target_node.get_style().get_text().get_font_size() - 10.5).abs() < 0.2
                {
                    Some(target_node.get_style().get_text().get_color())
                } else {
                    None
                }
            })
        },
        None,
    );
    assert_eq!(home_color_settled, Some(expected_primary_fg));
    let _: bool = route.set_if_changed("/lab".to_string());
    for _ in 0..4 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mid_tx: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(ind_node)
                .map(|node_entry: &SceneNode| {
                    node_entry
                        .get_style()
                        .get_paint()
                        .get_transform()
                        .get_translate_x()
                })
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!(mid_tx < -5.0);
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let end_tx: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(ind_node)
                .map(|normal_vec: &SceneNode| {
                    normal_vec
                        .get_style()
                        .get_paint()
                        .get_transform()
                        .get_translate_x()
                })
                .unwrap_or(99.0)
        },
        99.0,
    );
    assert!(end_tx.abs() <= 0.5);
}

#[test]
fn bottom_nav_active_label_stays_contrasting_after_route_switch_and_dark_toggle() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let init_tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let route: Signal<String> = Signal::new("/".to_string());
    let theme_shell: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(768, 1024).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                ]
                active_route: route
                tokens: init_tokens
            }
        };
        let bottom: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                ]
                active_route: route
                tokens: init_tokens
            }
        };
        let column_group_gamma_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let body: NodeId = view! {
            column {
                style: column_group_gamma_style
                text { "Theme Switch Body" }
            }
        };
        view! {
            EuvAppShell {
                brand: "ThemeDock".to_string()
                sidebar: nav
                main_content: body
                tokens: init_tokens
                theme: theme_shell
                route: route
                bottom_nav: bottom
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = route.set_if_changed("/markdown".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = route.set_if_changed("/".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let dark_tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let expected_dark_fg: Color = dark_tokens.get_palette().get_primary_foreground();
    let expected_dark_primary: Color = dark_tokens.get_palette().get_primary();
    let expected_dark_dock_bg: Color = dark_tokens.get_palette().get_card().with_alpha(252);
    let (home_color, dock_bg, pill_bg): (Option<Color>, Option<Color>, Option<Color>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut h_col: Option<Color> = None;
                let mut d_bg: Option<Color> = None;
                let mut p_bg: Option<Color> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    let lay: LayoutStyle = item_count.get_style().get_layout();
                    let rect_bounds: Rect = item_count.get_layout_box().get_bounds();
                    if lay.get_position() == Position::Fixed
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && (rect_bounds.get_height() - 60.0).abs() < 1.0
                    {
                        d_bg = item_count.get_style().get_paint().background_color();
                    }
                    if lay.get_position() == Position::Absolute
                        && lay.get_z_index() == 0
                        && lay.get_height() == Length::Percent(100.0)
                        && rect_bounds.get_height() >= 40.0
                        && let Some(child_id) = tree.first_child(nid)
                        && let Some(child_n) = tree.get_node(child_id)
                    {
                        p_bg = child_n.get_style().get_paint().background_color();
                    }
                    if matches!(item_count.get_kind(), NodeKind::Text(token_val) if token_val == "Home")
                        && (item_count.get_style().get_text().get_font_size() - 10.5).abs() < 0.2
                    {
                        h_col = Some(item_count.get_style().get_text().get_color());
                    }
                }
                (h_col, d_bg, p_bg)
            },
            (None, None, None),
        );
    assert_eq!(home_color, Some(expected_dark_fg));
    assert_eq!(pill_bg, Some(expected_dark_primary));
    assert_eq!(dock_bg, Some(expected_dark_dock_bg));
    clear_provided_theme();
}

#[test]
fn mermaid_state_cycle_and_markdown_heading_emoji_and_def_list_render_cleanly() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let state_src: &str = "stateDiagram-v2\n    [*] --> Active\n    Active --> Frozen: Leave Route\n    Frozen --> Active: Resume Coalesced\n    Active --> [*]: Destroy\n";
    let md_src: &str = "# Markdown Studio :rocket:\n\n`PageRetention::Freeze`\n: Suspends inactive routes cleanly.\n\n$$x = 1$$\n";
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(800, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let column_group_beta_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: column_group_beta_style
                EuvMermaid {
                    source: state_src.to_string()
                    tokens: tokens
                }
                EuvMarkdown {
                    source: md_src.to_string()
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (
        mermaid_cb,
        mermaid_bounds,
        has_rocket_h1,
        has_literal_rocket,
        has_clean_term,
        has_literal_tick,
    ): (Option<CanvasDrawCallback>, Rect, bool, bool, bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut cb_opt: Option<CanvasDrawCallback> = None;
            let mut cb_rect: Rect = Rect::default();
            let mut rocket_ok: bool = false;
            let mut lit_rocket: bool = false;
            let mut clean_term: bool = false;
            let mut lit_tick: bool = false;
            for item_count in tree.get_nodes().iter() {
                if !item_count.get_alive() {
                    continue;
                }
                if matches!(item_count.get_kind(), NodeKind::Canvas(_))
                    && item_count.get_layout_box().get_bounds().get_height() >= 120.0
                    && cb_opt.is_none()
                {
                    cb_opt = item_count.canvas_callback();
                    cb_rect = item_count.get_layout_box().get_bounds();
                }
                if let NodeKind::Text(blend_factor) = item_count.get_kind() {
                    if blend_factor.contains("Markdown Studio 🚀") {
                        rocket_ok = true;
                    }
                    if blend_factor.contains(":rocket:") {
                        lit_rocket = true;
                    }
                    if blend_factor == "PageRetention::Freeze" {
                        clean_term = true;
                    }
                    if blend_factor.contains("`PageRetention::Freeze`") {
                        lit_tick = true;
                    }
                }
            }
            (cb_opt, cb_rect, rocket_ok, lit_rocket, clean_term, lit_tick)
        },
        (None, Rect::default(), false, false, false, false),
    );
    assert!(has_rocket_h1);
    assert!(!has_literal_rocket);
    assert!(has_clean_term);
    assert!(!has_literal_tick);
    let paint_cb: CanvasDrawCallback = mermaid_cb.expect("mermaid canvas painter must exist");
    let mut display_list: DisplayList = DisplayList::default();
    (paint_cb.borrow_mut())(mermaid_bounds, &mut display_list);
    let mut active_r: Option<Rect> = None;
    let mut frozen_r: Option<Rect> = None;
    let mut leave_r: Option<Rect> = None;
    let mut resume_r: Option<Rect> = None;
    let mut destroy_r: Option<Rect> = None;
    for cmd in display_list.get_commands().iter() {
        if let DrawCommand::TextRun { text, rect, .. } = cmd {
            match text.as_str() {
                "Active" => active_r = Some(*rect),
                "Frozen" => frozen_r = Some(*rect),
                "Leave Route" => leave_r = Some(*rect),
                "Resume Coalesced" => resume_r = Some(*rect),
                "Destroy" => destroy_r = Some(*rect),
                _ => {}
            }
        }
    }
    let rect_bounds: Rect = active_r.expect("Active label must be drawn");
    let clip_bounds: Rect = frozen_r.expect("Frozen label must be drawn");
    let region_bounds: Rect = leave_r.expect("Leave Route label must be drawn");
    let red_val: Rect = resume_r.expect("Resume Coalesced label must be drawn");
    let delta_val: Rect = destroy_r.expect("Destroy label must be drawn");
    assert!(rect_bounds.get_y() < clip_bounds.get_y());
    for (pos_x, pos_y) in [
        (region_bounds, red_val),
        (region_bounds, delta_val),
        (red_val, delta_val),
        (delta_val, rect_bounds),
        (delta_val, clip_bounds),
    ]
    .into_iter()
    {
        let hit: bool = pos_x.get_x() < pos_y.right()
            && pos_x.right() > pos_y.get_x()
            && pos_x.get_y() < pos_y.bottom()
            && pos_x.bottom() > pos_y.get_y();
        assert!(!hit);
    }
}

#[component(lifecycle)]
#[derive(Clone, Debug, New)]
struct AppearTrackedPage {
    label: String,
    appear_hits: Rc<Cell<u32>>,
    disappear_hits: Rc<Cell<u32>>,
}

impl Lifecycle for AppearTrackedPage {
    fn retention_policy(&self) -> PageRetention {
        PageRetention::Freeze
    }

    fn on_appear(&self) {
        self.appear_hits.set(self.appear_hits.get() + 1);
    }

    fn on_disappear(&self) {
        self.disappear_hits.set(self.disappear_hits.get() + 1);
    }
}

impl AppearTrackedPage {
    fn render(&self) -> NodeId {
        let title: String = self.label.clone();
        let column_group_alpha_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: column_group_alpha_style
                text {
                    { title }
                }
            }
        }
    }
}

#[test]
fn router_outlet_emits_subtree_appear_and_disappear_hooks_on_route_transitions() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let a_appear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let a_disappear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let b_comp_appear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let b_comp_disappear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let b_hook_appear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let b_hook_disappear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let c_appear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let c_disappear: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let aa: Rc<Cell<u32>> = Rc::clone(&a_appear);
    let ad: Rc<Cell<u32>> = Rc::clone(&a_disappear);
    let bca: Rc<Cell<u32>> = Rc::clone(&b_comp_appear);
    let bcd: Rc<Cell<u32>> = Rc::clone(&b_comp_disappear);
    let bha: Rc<Cell<u32>> = Rc::clone(&b_hook_appear);
    let bhd: Rc<Cell<u32>> = Rc::clone(&b_hook_disappear);
    let ca: Rc<Cell<u32>> = Rc::clone(&c_appear);
    let cd: Rc<Cell<u32>> = Rc::clone(&c_disappear);
    let router: EuvRouter = EuvRouter::new("/a")
        .with_default_retention(PageRetention::Freeze)
        .route_with_retention(
            "/a",
            "Page A",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let aa_in: Rc<Cell<u32>> = Rc::clone(&aa);
                let ad_in: Rc<Cell<u32>> = Rc::clone(&ad);
                let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                    aa_in.set(aa_in.get() + 1);
                });
                let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                    ad_in.set(ad_in.get() + 1);
                });
                view! {
                    column {
                        text { "Page A" }
                    }
                }
            },
        )
        .route_with_retention(
            "/b",
            "Page B",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let bha_in: Rc<Cell<u32>> = Rc::clone(&bha);
                let bhd_in: Rc<Cell<u32>> = Rc::clone(&bhd);
                let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                    bha_in.set(bha_in.get() + 1);
                });
                let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                    bhd_in.set(bhd_in.get() + 1);
                });
                AppearTrackedPage::new("Page B".to_string(), Rc::clone(&bca), Rc::clone(&bcd))
                    .mount()
            },
        )
        .route_with_retention(
            "/c",
            "Page C",
            PageRetention::Destroy,
            move |_: &EuvRouteMatch| {
                let ca_in: Rc<Cell<u32>> = Rc::clone(&ca);
                let cd_in: Rc<Cell<u32>> = Rc::clone(&cd);
                let _: SystemEventSubscription = SystemEventSubscription::on_appear(move || {
                    ca_in.set(ca_in.get() + 1);
                });
                let _: SystemEventSubscription = SystemEventSubscription::on_disappear(move || {
                    cd_in.set(cd_in.get() + 1);
                });
                view! {
                    column {
                        text { "Page C" }
                    }
                }
            },
        );
    let router_c: EuvRouter = router.clone();
    let theme_outlet: UiThemeState = theme.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 480).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_c.outlet(move |_: &EuvRouteMatch| view! { column {} });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_outlet));
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(a_appear.get(), 1);
    assert_eq!(a_disappear.get(), 0);
    assert_eq!(b_comp_appear.get(), 0);
    assert_eq!(b_hook_appear.get(), 0);
    router.push("/b");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(a_appear.get(), 1);
    assert_eq!(a_disappear.get(), 1);
    assert_eq!(b_comp_appear.get(), 1);
    assert_eq!(b_hook_appear.get(), 1);
    assert_eq!(b_comp_disappear.get(), 0);
    assert_eq!(b_hook_disappear.get(), 0);
    let _: bool = theme.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(b_comp_appear.get(), 1);
    assert_eq!(b_comp_disappear.get(), 0);
    router.push("/a");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(b_comp_disappear.get(), 1);
    assert_eq!(b_hook_disappear.get(), 1);
    assert_eq!(a_appear.get(), 2);
    assert_eq!(a_disappear.get(), 1);
    router.push("/c");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(a_disappear.get(), 2);
    assert_eq!(c_appear.get(), 1);
    assert_eq!(c_disappear.get(), 0);
    router.push("/a");
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(c_disappear.get(), 1);
    assert_eq!(a_appear.get(), 3);
}

fn find_a11y_button_center(app: &App, label: &str, nth: usize) -> Option<Point> {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut matched: usize = 0;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive()
                    || item_count.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == label)
                {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 0.0
                        && blue_val.get_height() > 0.0
                    {
                        if matched == nth {
                            return Some(Point::new(
                                blue_val.get_x() + blue_val.get_width() * 0.5,
                                blue_val.get_y() + blue_val.get_height() * 0.5,
                            ));
                        }
                        matched += 1;
                    }
                }
            }
            None
        },
        None,
    )
}

fn click_point_in_ui(app: &mut App, point_coords: Point) {
    let wid: WindowId = app.get_window_state().get_id();
    let cursor_point: PointerEvent =
        PointerEvent::mouse(point_coords.get_x(), point_coords.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cursor_point));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cursor_point));
    let _: FrameStats = app.step_frame().unwrap();
}

#[test]
fn fullscreen_code_and_mermaid_edge_to_edge_hides_app_shell_chrome_and_restores_on_exit_and_dispose()
 {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let clicks: Signal<u32> = Signal::new(0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let clicks_cb: Signal<u32> = clicks;
    let _: NodeId = app.mount(move || {
        let on_ping = move |_: &Event| {
            let _: bool = clicks_cb.set(clicks_cb.get_untracked() + 1);
        };
        let sidebar: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route_sig
                tokens: tokens
            }
        };
        let bottom_nav: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()).section("H"),
                    EuvNavItem::new("/docs".to_string(), "Docs".to_string()).section("D"),
                ]
                active_route: route_sig
                tokens: tokens
            }
        };
        let column_twentieth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let main_col: NodeId = view! {
            column {
                style: column_twentieth_style
                EuvButton {
                    label: "UnderlyingPing".to_string()
                    tokens: tokens
                    on_click: on_ping
                }
                EuvCodeBlock {
                    code: "fn main() {\n    println!(\"true edge-to-edge fullscreen\");\n}".to_string()
                    tokens: tokens
                    language: "rust"
                    line_numbers: true
                }
                EuvMermaid {
                    source: "flowchart LR\n    A[Start] --> B[End]".to_string()
                    tokens: tokens
                }
            }
        };
        view! {
            EuvAppShell {
                brand: "Euv Studio".to_string()
                sidebar: sidebar
                main_content: main_col
                tokens: tokens
                bottom_nav: bottom_nav
                show_fps: true
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let badge_radii: Vec<(f32, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(f32, f32, f32)> = Vec::new();
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::Canvas(_))
                    && let Some(pid) = node.parent_id()
                    && let Some(pnode) = tree.get_node(pid)
                    && matches!(
                        pnode.a11y_props_ref().map(|alpha_val_primary: &A11yProps| alpha_val_primary.get_label().as_str()),
                        Some("Menu" | "Euv Studio")
                    )
                    && matches!(pnode.style_ref().get_layout().get_width(), Length::Number(weight_val) if (weight_val - SHELL_TOPBAR_CONTROL_HEIGHT).abs() < 0.5)
                {
                    let lay: LayoutStyle = pnode.style_ref().get_layout();
                    let rad: f32 = pnode.style_ref().get_paint().get_radius().get_top_left();
                    let width_val: f32 = match lay.get_width() {
                        Length::Number(px) => px,
                        _ => 0.0,
                    };
                    let height_val: f32 = match lay.get_height() {
                        Length::Number(px) => px,
                        _ => 0.0,
                    };
                    out.push((width_val, height_val, rad));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(badge_radii.len() >= 3);
    let first_badge: (f32, f32, f32) = badge_radii[0];
    assert!(first_badge.2 < 12.0);
    for entry in badge_radii.iter() {
        assert_eq!(*entry, first_badge);
    }
    let code_fs_pt: Point =
        find_a11y_button_center(&app, "Fullscreen", 0).expect("code fullscreen icon button");
    click_point_in_ui(&mut app, code_fs_pt);
    assert!(is_fullscreen_active());
    assert!(app.is_immersive_fullscreen());
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (portal_bounds, chrome_hidden): (Option<Rect>, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut fs_rect: Option<Rect> = None;
            let mut any_visible_chrome: bool = false;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = item_count.style_ref().get_layout();
                let paint: PaintStyle = item_count.style_ref().get_paint();
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_display() != Display::None {
                    any_visible_chrome = true;
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && lay.get_z_index() == Z_INDEX_FULLSCREEN
                    && lay.get_display() == Display::Flex
                {
                    assert_eq!(lay.get_position(), Position::Fixed);
                    assert_eq!(lay.get_padding(), Edges::all(0.0));
                    assert_eq!(lay.get_margin(), Edges::all(0.0));
                    assert_eq!(paint.get_radius(), CornerRadius::all(0.0));
                    assert_eq!(paint.get_border().get_width(), 0.0);
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    fs_rect = tree.node_screen_bounds(nid);
                }
            }
            (fs_rect, !any_visible_chrome)
        },
        (None, false),
    );
    let fs_rect: Rect = portal_bounds.expect("edge-to-edge code fullscreen portal");
    assert!((fs_rect.get_x() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_y() - 0.0).abs() < 0.5);
    assert!((fs_rect.get_width() - 390.0).abs() < 0.5);
    assert!((fs_rect.get_height() - 844.0).abs() < 0.5);
    assert!(chrome_hidden);
    let close_pt: Point =
        find_a11y_button_center(&app, "Close", 0).expect("code fullscreen close icon button");
    click_point_in_ui(&mut app, close_pt);
    for _ in 0..25 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!is_fullscreen_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    let (chrome_restored, any_open_fs_portal): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut visible_chrome: usize = 0;
            let mut open_fs: bool = false;
            for node_entry in tree.get_nodes().iter() {
                if !node_entry.get_alive() {
                    continue;
                }
                let lay: LayoutStyle = node_entry.style_ref().get_layout();
                if lay.get_z_index() == Z_INDEX_CHROME && lay.get_display() == Display::Flex {
                    visible_chrome += 1;
                }
                if matches!(node_entry.get_kind(), NodeKind::Portal)
                    && lay.get_z_index() == Z_INDEX_FULLSCREEN
                    && lay.get_display() != Display::None
                {
                    open_fs = true;
                }
            }
            (visible_chrome >= 2, open_fs)
        },
        (false, true),
    );
    assert!(chrome_restored);
    assert!(!any_open_fs_portal);
    let ping_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                    if normal_vec.get_alive()
                        && matches!(normal_vec.get_kind(), NodeKind::Text(token_val) if token_val == "UnderlyingPing")
                    {
                        let nid: NodeId = NodeId::new(idx as u32, normal_vec.get_generation());
                        if let Some(blue_val) = tree.node_screen_bounds(nid) {
                            return Some(Point::new(
                                blue_val.get_x() + blue_val.get_width() * 0.5,
                                blue_val.get_y() + blue_val.get_height() * 0.5,
                            ));
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("underlying button must be hittable");
    click_point_in_ui(&mut app, ping_pt);
    assert_eq!(clicks.get_untracked(), 1);
    let mermaid_fs_pt: Point =
        find_a11y_button_center(&app, "Fullscreen", 1).expect("mermaid fullscreen icon button");
    click_point_in_ui(&mut app, mermaid_fs_pt);
    assert!(is_fullscreen_active());
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let mermaid_rect: Rect = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, total_len) in tree.get_nodes().iter().enumerate() {
                    if total_len.get_alive()
                        && matches!(total_len.get_kind(), NodeKind::Portal)
                        && total_len.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                        && total_len.style_ref().get_layout().get_display() == Display::Flex
                    {
                        let nid: NodeId = NodeId::new(idx as u32, total_len.get_generation());
                        return tree.node_screen_bounds(nid);
                    }
                }
                None
            },
            None,
        )
        .expect("edge-to-edge mermaid fullscreen portal");
    assert!((mermaid_rect.get_x() - 0.0).abs() < 0.5);
    assert!((mermaid_rect.get_y() - 0.0).abs() < 0.5);
    assert!((mermaid_rect.get_width() - 390.0).abs() < 0.5);
    assert!((mermaid_rect.get_height() - 844.0).abs() < 0.5);
    assert!(EuvOverlayStack::dismiss_top());
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!is_fullscreen_active());
    assert_eq!(EuvOverlayStack::active_count(), 0);
    click_point_in_ui(&mut app, ping_pt);
    assert_eq!(clicks.get_untracked(), 2);
    let (disposable_scope, ()): (Scope, ()) = Scope::run(|_: Scope| {
        let sig: Signal<bool> = Signal::new(true);
        let _: Effect = EuvOverlayStack::bind_signal(sig, "DisposableFs", Z_INDEX_FULLSCREEN);
        enter_fullscreen();
        ReactiveRuntime::on_cleanup(move || {
            exit_fullscreen();
        });
    });
    assert!(is_fullscreen_active());
    assert_eq!(EuvOverlayStack::active_count(), 1);
    disposable_scope.dispose();
    assert!(!is_fullscreen_active());
    assert_eq!(EuvOverlayStack::active_count(), 0);
}

#[test]
fn reactive_safe_area_updates_app_shell_header_and_content_on_atomic_island_change() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route_sig
                tokens: tokens
            }
        };
        let column_nineteenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let content: NodeId = view! {
            column {
                style: column_nineteenth_style
                text {
                    "SafeAreaMarker"
                }
            }
        };
        view! {
            EuvAppShell {
                brand: "SafeApp".to_string()
                sidebar: sidebar
                main_content: content
                tokens: tokens
                show_fps: true
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn find_y(tree: &SceneTree, needle: &str) -> f32 {
        for (idx, item_count) in tree.get_nodes().iter().enumerate() {
            if item_count.get_alive()
                && item_count.style_ref().get_layout().get_display() != Display::None
                && matches!(item_count.get_kind(), NodeKind::Text(token_val) if token_val == needle)
            {
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if let Some(blue_val) = tree.node_screen_bounds(nid) {
                    return blue_val.get_y();
                }
            }
        }
        -1.0
    }
    fn find_a11y_rect(tree: &SceneTree, label: &str) -> Option<Rect> {
        for (idx, item_count) in tree.get_nodes().iter().enumerate() {
            if item_count.get_alive()
                && item_count.style_ref().get_layout().get_display() != Display::None
                && item_count
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == label)
            {
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if tree.is_node_visible(nid)
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_height() > 0.0
                {
                    return Some(blue_val);
                }
            }
        }
        None
    }
    fn find_topbar_height(tree: &SceneTree) -> f32 {
        for (idx, item_count) in tree.get_nodes().iter().enumerate() {
            if item_count.get_alive()
                && item_count.style_ref().get_layout().get_display() != Display::None
                && matches!(item_count.get_kind(), NodeKind::Text(token_val) if token_val == "SafeApp")
            {
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if let Some(title_row) = tree.get_node(nid).and_then(SceneNode::parent_id)
                    && let Some(bar_node) = tree.get_node(title_row).and_then(SceneNode::parent_id)
                    && let Some(blue_val) = tree.node_screen_bounds(bar_node)
                {
                    return blue_val.get_height();
                }
            }
        }
        -1.0
    }
    let (cold_content_y, cold_bar_h): (f32, f32) = app.get_scene().with_read(
        |scene_tree: &SceneTree| {
            (
                find_y(scene_tree, "SafeAreaMarker"),
                find_topbar_height(scene_tree),
            )
        },
        (-1.0, -1.0),
    );
    assert!((cold_bar_h - MOBILE_HEADER_HEIGHT).abs() < 0.5);
    assert!((cold_bar_h - 44.0).abs() < 0.5);
    assert!(cold_content_y >= MOBILE_HEADER_HEIGHT);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(56.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (title_y_island, content_y_island, island_bar_h, menu_rect, fps_rect): (
        f32,
        f32,
        f32,
        Option<Rect>,
        Option<Rect>,
    ) = app.get_scene().with_read(
        |tree_ref: &SceneTree| {
            (
                find_y(tree_ref, "SafeApp"),
                find_y(tree_ref, "SafeAreaMarker"),
                find_topbar_height(tree_ref),
                find_a11y_rect(tree_ref, "Menu"),
                find_a11y_rect(tree_ref, "Live FPS"),
            )
        },
        (-1.0, -1.0, -1.0, None, None),
    );
    let expected_island_bar_h: f32 =
        56.0 + SHELL_BRAND_TARGET_HEIGHT + SHELL_TOPBAR_SAFE_TOP_GAP * 2.0;
    assert!((expected_island_bar_h - 100.0).abs() < 0.5);
    assert!((island_bar_h - expected_island_bar_h).abs() < 0.5);
    assert!(title_y_island >= 56.0);
    let menu_b: Rect = menu_rect.expect("visible Menu control");
    let fps_b: Rect = fps_rect.expect("visible Live FPS control");
    assert!(menu_b.get_y() >= 56.0);
    assert!(fps_b.get_y() >= 56.0);
    assert!(menu_b.get_y() - 56.0 <= SHELL_BRAND_PAD_V + SHELL_TOPBAR_SAFE_TOP_GAP + 0.5);
    assert!(fps_b.get_y() - 56.0 <= SHELL_BRAND_PAD_V + SHELL_TOPBAR_SAFE_TOP_GAP + 0.5);
    assert!(content_y_island >= expected_island_bar_h);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: FrameStats = app.step_frame().unwrap();
    let (restored_content_y, restored_bar_h): (f32, f32) = app.get_scene().with_read(
        |blend_factor: &SceneTree| {
            (
                find_y(blend_factor, "SafeAreaMarker"),
                find_topbar_height(blend_factor),
            )
        },
        (-1.0, -1.0),
    );
    assert!((restored_content_y - cold_content_y).abs() < 1.0);
    assert!((restored_bar_h - 44.0).abs() < 0.5);
}

#[test]
fn rapid_overlays_and_interrupted_route_swipe_never_leave_ui_unclickable() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let modal_open: Signal<bool> = Signal::new(false);
    let drawer_open: Signal<bool> = Signal::new(false);
    let sheet_open: Signal<bool> = Signal::new(false);
    let alert_open: Signal<bool> = Signal::new(false);
    let alert_confirmed: Signal<bool> = Signal::new(false);
    let select_open: Signal<bool> = Signal::new(false);
    let select_idx: Signal<usize> = Signal::new(0);
    let dropdown_open: Signal<bool> = Signal::new(false);
    let clicks: Signal<u32> = Signal::new(0);
    let router: EuvRouter = EuvRouter::new("/a")
        .route("/a", "A", move |_: &EuvRouteMatch| {
            let on_click = move |_: &Event| {
                let _: bool = clicks.set(clicks.get_untracked() + 1);
            };
            let column_eighteenth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: column_eighteenth_style
                    EuvButton {
                        label: "ResponsiveTarget".to_string()
                        tokens: tokens
                        on_click: on_click
                    }
                    EuvDropdown {
                        label: "QuickMenu".to_string()
                        items: vec!["One".to_string(), "Two".to_string()]
                        tokens: tokens
                        open: dropdown_open
                    }
                    EuvSelect {
                        options: vec!["Alpha".to_string(), "Beta".to_string()]
                        selected: select_idx
                        open: select_open
                        tokens: tokens
                    }
                }
            }
        })
        .route("/b", "B", move |_: &EuvRouteMatch| {
            view! {
                column {
                    text { "RouteB" }
                }
            }
        });
    let router_m: EuvRouter = router.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(420, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_m.outlet(move |_: &EuvRouteMatch| view! { column {} });
            let _: &mut EuvRouterOutlet =
                outlet_val.set_route_order(vec!["/a".to_string(), "/b".to_string()]);
            outlet_val
        }
        .mount();
        let modal_body: NodeId = view! { text { "ModalBody" } };
        let drawer_body: NodeId = view! { text { "DrawerBody" } };
        let sheet_body: NodeId = view! { text { "SheetBody" } };
        let column_seventeenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: column_seventeenth_style
                { outlet }
                EuvModal {
                    open: modal_open
                    title: "M".to_string()
                    body: modal_body
                    tokens: tokens
                }
                EuvDrawer {
                    open: drawer_open
                    title: "D".to_string()
                    body: drawer_body
                    tokens: tokens
                }
                EuvSheet {
                    open: sheet_open
                    title: "S".to_string()
                    body: sheet_body
                    tokens: tokens
                }
                EuvAlertDialog {
                    open: alert_open
                    confirmed: alert_confirmed
                    title: "A".to_string()
                    description: "Desc".to_string()
                    tokens: tokens
                }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..8 {
        let _: bool = modal_open.set(true);
        let _: bool = drawer_open.set(true);
        let _: bool = sheet_open.set(true);
        let _: bool = alert_open.set(true);
        let _: bool = dropdown_open.set(true);
        let _: bool = select_open.set(true);
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = modal_open.set(false);
        let _: bool = drawer_open.set(false);
        let _: bool = sheet_open.set(false);
        let _: bool = alert_open.set(false);
        let _: bool = dropdown_open.set(false);
        let _: bool = select_open.set(false);
        let _: FrameStats = app.step_frame().unwrap();
    }
    for _ in 0..18 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(EuvOverlayStack::active_count(), 0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            for _ in 0..6 {
                let _: bool = tree.tick_transitions(0.05);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let any_visible_portal: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_nodes().iter().any(|scene_node: &SceneNode| {
                scene_node.get_alive()
                    && matches!(scene_node.get_kind(), NodeKind::Portal)
                    && scene_node.style_ref().get_layout().get_display() != Display::None
            })
        },
        true,
    );
    assert!(!any_visible_portal);
    let _: bool = app.get_context().get_swipe_drag_offset().set(-140.0);
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Inactive));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Background));
    let _: bool = app.get_context().get_swipe_drag_offset().set(0.0);
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::Foreground));
    let _: FrameStats = app.step_frame().unwrap();
    let target_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if item_count.get_alive()
                        && matches!(item_count.get_kind(), NodeKind::Text(token_val) if token_val == "ResponsiveTarget")
                    {
                        let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                        if let Some(blue_val) = tree.node_screen_bounds(nid) {
                            return Some(Point::new(
                                blue_val.get_x() + blue_val.get_width() * 0.5,
                                blue_val.get_y() + blue_val.get_height() * 0.5,
                            ));
                        }
                    }
                }
                None
            },
            None,
        )
        .expect("target button must be visible after interrupted swipe");
    click_point_in_ui(&mut app, target_pt);
    assert_eq!(clicks.get_untracked(), 1);
}

#[test]
fn horizontal_scroll_and_route_swipe_isolation_for_code_block_table_and_scroll_area() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    EuvOverlayStack::clear();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let code_a_scroll_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_b_scroll_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let table_scroll_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let vscroll_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_a_c: Rc<Cell<NodeId>> = Rc::clone(&code_a_scroll_ref);
    let code_b_c: Rc<Cell<NodeId>> = Rc::clone(&code_b_scroll_ref);
    let table_c: Rc<Cell<NodeId>> = Rc::clone(&table_scroll_ref);
    let vscroll_c: Rc<Cell<NodeId>> = Rc::clone(&vscroll_ref);
    let router: EuvRouter = EuvRouter::new("/page-a")
        .route("/page-a", "PageA", move |_: &EuvRouteMatch| {
            let wide_line: String =
                "let horizontal_isolation_probe_value: usize = compute_wide_expression_alpha(100, 200, 300, 400, 500, 600, 700, 800, 900, 1000, 1100, 1200);"
                    .to_string();
            let code_a: NodeId = EuvCodeBlock::new(wide_line.clone(), tokens)
                .language("rs")
                .mount();
            let code_b: NodeId = EuvCodeBlock::new(wide_line, tokens)
                .language("rs")
                .mount();
            let md_table: NodeId = EuvMarkdownTable::new(
                vec![
                    "ColumnOne".to_string(),
                    "ColumnTwo".to_string(),
                    "ColumnThree".to_string(),
                    "ColumnFour".to_string(),
                    "ColumnFive".to_string(),
                    "ColumnSix".to_string(),
                ],
                vec![EuvMarkdownAlign::Left; 6],
                vec![vec![
                    "Val1".to_string(),
                    "Val2".to_string(),
                    "Val3".to_string(),
                    "Val4".to_string(),
                    "Val5".to_string(),
                    "Val6".to_string(),
                ]],
                tokens,
            )
            .mount();
            let data_tbl: NodeId = EuvDataTable::new(
                vec![
                    "Name".to_string(),
                    "Role".to_string(),
                    "Status".to_string(),
                    "Score".to_string(),
                ],
                vec![vec![
                    "Engine".to_string(),
                    "Core".to_string(),
                    "Active".to_string(),
                    "120".to_string(),
                ]],
                tokens,
            )
            .mount();
            let mut area: EuvScrollArea = EuvScrollArea::new(tokens).style(style! {
                Height::Size(Length::Number(110.0))
            });
            for item_index in 0..8usize {
                let text_secondary_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(tokens.get_palette().get_foreground())
                };
                let item: NodeId = view! {
                    text {
                        style: text_secondary_style
                        { format!("ScrollItem-{item_index}-wide-content-line-for-horizontal-clamp-check") }
                    }
                };
                area = area.child(item);
            }
            let scroll_area: NodeId = area.mount();
            let ctx: Context = Context::current();
            ctx.get_scene().with_read(
                |tree: &SceneTree| {
                    fn find_innermost_scroll(tree: &SceneTree, root_id: NodeId) -> NodeId {
                        let mut found: NodeId = NodeId::default();
                        let mut stack: Vec<NodeId> = vec![root_id];
                        while let Some(cur) = stack.pop() {
                            if let Some(item_count) = tree.get_node(cur) {
                                if matches!(item_count.get_kind(), NodeKind::Portal) {
                                    continue;
                                }
                                if item_count.style_ref().get_layout().get_overflow() == Overflow::Scroll {
                                    found = cur;
                                }
                                for ch in tree.children_iter(cur).rev() {
                                    stack.push(ch);
                                }
                            }
                        }
                        found
                    }
                    code_a_c.set(find_innermost_scroll(tree, code_a));
                    code_b_c.set(find_innermost_scroll(tree, code_b));
                    table_c.set(find_innermost_scroll(tree, md_table));
                    vscroll_c.set(find_innermost_scroll(tree, scroll_area));
                },
                (),
            );
            let column_sixteenth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: column_sixteenth_style
                    { code_a }
                    { code_b }
                    { md_table }
                    { data_tbl }
                    { scroll_area }
                }
            }
        })
        .route("/page-b", "PageB", move |_: &EuvRouteMatch| {
            let column_fifteenth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            let text_style: Style = style! {
                Text::Size(Length::Number(14.0))
                Text::Color(tokens.get_palette().get_foreground())
            };
            view! {
                column {
                    style: column_fifteenth_style
                    text {
                        style: text_style
                        { "Page B" }
                    }
                }
            }
        });
    let r_mount: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                r_mount.outlet(move |_: &EuvRouteMatch| view! { column {} });
            let _: &mut EuvRouterOutlet =
                outlet_val.set_route_order(vec!["/page-a".to_string(), "/page-b".to_string()]);
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let code_a_scroll: NodeId = code_a_scroll_ref.get();
    let code_b_scroll: NodeId = code_b_scroll_ref.get();
    let table_scroll: NodeId = table_scroll_ref.get();
    let vscroll_node: NodeId = vscroll_ref.get();
    assert_ne!(code_a_scroll, NodeId::default());
    assert_ne!(code_b_scroll, NodeId::default());
    assert_ne!(table_scroll, NodeId::default());
    assert_ne!(vscroll_node, NodeId::default());
    let (chaining_enabled, code_a_pt, vscroll_pt): (bool, Point, Point) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let stop_a: bool = tree
                    .get_node(code_a_scroll)
                    .map(|scene_node: &SceneNode| {
                        scene_node
                            .style_ref()
                            .get_paint()
                            .get_stop_scroll_propagation()
                    })
                    .unwrap_or(true);
                let stop_b: bool = tree
                    .get_node(code_b_scroll)
                    .map(|target_node: &SceneNode| {
                        target_node
                            .style_ref()
                            .get_paint()
                            .get_stop_scroll_propagation()
                    })
                    .unwrap_or(true);
                let stop_t: bool = tree
                    .get_node(table_scroll)
                    .map(|node_entry: &SceneNode| {
                        node_entry
                            .style_ref()
                            .get_paint()
                            .get_stop_scroll_propagation()
                    })
                    .unwrap_or(true);
                let stop_v: bool = tree
                    .get_node(vscroll_node)
                    .map(|item_count: &SceneNode| {
                        item_count
                            .style_ref()
                            .get_paint()
                            .get_stop_scroll_propagation()
                    })
                    .unwrap_or(true);
                let ca_b: Rect = tree.node_screen_bounds(code_a_scroll).unwrap_or_default();
                let vs_b: Rect = tree.node_screen_bounds(vscroll_node).unwrap_or_default();
                (
                    !stop_a && !stop_b && !stop_t && !stop_v,
                    Point::new(
                        ca_b.get_x() + ca_b.get_width() * 0.5,
                        ca_b.get_y() + ca_b.get_height() * 0.5,
                    ),
                    Point::new(
                        vs_b.get_x() + vs_b.get_width() * 0.5,
                        vs_b.get_y() + vs_b.get_height() * 0.5,
                    ),
                )
            },
            (false, Point::default(), Point::default()),
        );
    assert!(chaining_enabled);
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(code_a_pt.get_x(), code_a_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(80.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (ax1, bx1, tx1): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ax: f32 = tree
                .get_node(code_a_scroll)
                .map(|normal_vec: &SceneNode| {
                    normal_vec.get_layout_box().get_scroll_offset().get_x()
                })
                .unwrap_or(-1.0);
            let bx: f32 = tree
                .get_node(code_b_scroll)
                .map(|total_len: &SceneNode| total_len.get_layout_box().get_scroll_offset().get_x())
                .unwrap_or(-1.0);
            let tx: f32 = tree
                .get_node(table_scroll)
                .map(|scene_node_primary: &SceneNode| {
                    scene_node_primary
                        .get_layout_box()
                        .get_scroll_offset()
                        .get_x()
                })
                .unwrap_or(-1.0);
            (ax, bx, tx)
        },
        (-1.0, -1.0, -1.0),
    );
    assert!(ax1 > 10.0);
    assert!(bx1.abs() < 0.01);
    assert!(tx1.abs() < 0.01);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(9, code_a_pt.get_x(), code_a_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(9, code_a_pt.get_x() - 60.0, code_a_pt.get_y()),
    ));
    let swipe_during_code_drag: f32 = app.get_context().get_swipe_drag_offset().get_untracked();
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(9, code_a_pt.get_x() - 60.0, code_a_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(swipe_during_code_drag.abs() < 0.01);
    let (ax_touch, bx_touch): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ax: f32 = tree
                .get_node(code_a_scroll)
                .map(|scene_node_secondary: &SceneNode| {
                    scene_node_secondary
                        .get_layout_box()
                        .get_scroll_offset()
                        .get_x()
                })
                .unwrap_or(-1.0);
            let bx: f32 = tree
                .get_node(code_b_scroll)
                .map(|scene_node_next: &SceneNode| {
                    scene_node_next.get_layout_box().get_scroll_offset().get_x()
                })
                .unwrap_or(-1.0);
            (ax, bx)
        },
        (-1.0, -1.0),
    );
    assert!(ax_touch > ax1);
    assert!(bx_touch.abs() < 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(vscroll_pt.get_x(), vscroll_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 20.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let vx: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(vscroll_node)
                .map(|scene_node_alt: &SceneNode| {
                    scene_node_alt.get_layout_box().get_scroll_offset().get_x()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    assert!(vx.abs() < 0.01);
    for _ in 0..45 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let ax_before_swipe: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(code_a_scroll)
                .map(|scene_node_inner: &SceneNode| {
                    scene_node_inner
                        .get_layout_box()
                        .get_scroll_offset()
                        .get_x()
                })
                .unwrap_or(-1.0)
        },
        -1.0,
    );
    let _: bool = app.get_context().get_swipe_drag_offset().set(-120.0);
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = app.get_context().get_swipe_drag_offset().set(0.0);
    let _: FrameStats = app.step_frame().unwrap();
    let (ax2, bx2): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ax: f32 = tree
                .get_node(code_a_scroll)
                .map(|scene_node_local: &SceneNode| {
                    scene_node_local
                        .get_layout_box()
                        .get_scroll_offset()
                        .get_x()
                })
                .unwrap_or(-1.0);
            let bx: f32 = tree
                .get_node(code_b_scroll)
                .map(|scene_node_cur: &SceneNode| {
                    scene_node_cur.get_layout_box().get_scroll_offset().get_x()
                })
                .unwrap_or(-1.0);
            (ax, bx)
        },
        (-1.0, -1.0),
    );
    assert!((ax2 - ax_before_swipe).abs() < 0.01);
    assert!(bx2.abs() < 0.01);
}

#[test]
fn auto_fill_wrapped_button_row_packs_and_fills_every_row_without_trailing_gap() {
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(720, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let narrow_row_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let narrow_btns_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let wide_btns_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let group_btns_ref: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let probe_b_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nr_c: Rc<Cell<NodeId>> = Rc::clone(&narrow_row_ref);
    let nb_c: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&narrow_btns_ref);
    let wb_c: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&wide_btns_ref);
    let gb_c: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&group_btns_ref);
    let pb_c: Rc<Cell<NodeId>> = Rc::clone(&probe_b_ref);
    let _: NodeId = app.mount(move || {
        let labels: [&str; 5] = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"];
        let mut narrow_btns: Vec<NodeId> = Vec::with_capacity(5);
        for label_text in labels.iter() {
            narrow_btns.push(
                EuvButton::new((*label_text).to_string(), tokens)
                    .style(style! {
                        Width::Min(Length::Number(110.0))
                    })
                    .mount(),
            );
        }
        *nb_c.borrow_mut() = narrow_btns.clone();
        let mut action_narrow: EuvActionRow = EuvActionRow::default();
        for &cid in narrow_btns.iter() {
            action_narrow = action_narrow.child(cid);
        }
        let narrow_row_id: NodeId = action_narrow.mount();
        nr_c.set(narrow_row_id);
        let mut group_btns: Vec<NodeId> = Vec::with_capacity(5);
        for caption_label in labels.iter() {
            group_btns.push(
                EuvButton::new((*caption_label).to_string(), tokens)
                    .style(style! {
                        Width::Min(Length::Number(110.0))
                    })
                    .mount(),
            );
        }
        *gb_c.borrow_mut() = group_btns.clone();
        let group_id: NodeId = EuvButtonGroup::new(group_btns, tokens)
            .wrap_fill(true)
            .mount();
        let mut wide_btns: Vec<NodeId> = Vec::with_capacity(5);
        for label_text_primary in labels.iter() {
            wide_btns.push(
                EuvButton::new((*label_text_primary).to_string(), tokens)
                    .style(style! {
                        Width::Min(Length::Number(110.0))
                    })
                    .mount(),
            );
        }
        *wb_c.borrow_mut() = wide_btns.clone();
        let mut action_wide: EuvActionRow = EuvActionRow::default();
        for &cid in wide_btns.iter() {
            action_wide = action_wide.child(cid);
        }
        let wide_row_id: NodeId = action_wide.mount();
        let mut probe_b: NodeId = NodeId::default();
        let column_twelfth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let column_thirteenth_style: Style = style! {
            Width::Size(Length::Number(360.0))
        };
        let column_fourteenth_style: Style = style! {
            Width::Size(Length::Number(720.0))
        };
        let row_quaternary_style: Style = style! {
            Width::Size(Length::Number(360.0))
            Flex::Wrap(FlexWrap::Wrap)
            Space::Gap(Length::Number(8.0))
        };
        let view_fifth_style: Style = style! {
            Width::Min(Length::Number(100.0))
            Height::Size(Length::Number(24.0))
            Flex::Grow(FlexFactor::One)
        };
        let root: NodeId = view! {
            column {
                style: column_twelfth_style
                column {
                    style: column_thirteenth_style
                    { narrow_row_id }
                }
                column {
                    style: column_thirteenth_style
                    { group_id }
                }
                column {
                    style: column_fourteenth_style
                    { wide_row_id }
                }
                row {
                    style: row_quaternary_style
                    view {
                        style: view_fifth_style
                    }
                    view {
                        node_ref: probe_b
                        style: view_fifth_style
                    }
                }
            }
        };
        pb_c.set(probe_b);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let narrow_row_id: NodeId = narrow_row_ref.get();
    let narrow_ids: Vec<NodeId> = narrow_btns_ref.borrow().clone();
    let wide_ids: Vec<NodeId> = wide_btns_ref.borrow().clone();
    let group_ids: Vec<NodeId> = group_btns_ref.borrow().clone();
    let probe_b_id: NodeId = probe_b_ref.get();
    let (row_style_ok, narrow_rects, wide_rects, group_rects, core_wrap_grows): (
        bool,
        Vec<Rect>,
        Vec<Rect>,
        Vec<Rect>,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let row_ok: bool = tree
                .get_node(narrow_row_id)
                .map(|scene_node: &SceneNode| {
                    let lay: LayoutStyle = scene_node.style_ref().get_layout();
                    lay.get_flex_direction() == FlexDirection::Row
                        && lay.get_flex_wrap() == FlexWrap::Wrap
                        && lay.get_width() == Length::Percent(100.0)
                })
                .unwrap_or(false);
            let all_grow: bool = narrow_ids
                .iter()
                .chain(group_ids.iter())
                .all(|id: &NodeId| {
                    tree.get_node(*id)
                        .map(|target_node: &SceneNode| {
                            let lay: LayoutStyle = target_node.style_ref().get_layout();
                            (lay.get_flex_grow() - 1.0).abs() < 0.01
                                && lay.get_min_width() == Length::Number(110.0)
                        })
                        .unwrap_or(false)
                });
            let n_r: Vec<Rect> = narrow_ids
                .iter()
                .map(|id: &NodeId| tree.node_screen_bounds(*id).unwrap_or_default())
                .collect();
            let w_r: Vec<Rect> = wide_ids
                .iter()
                .map(|id: &NodeId| tree.node_screen_bounds(*id).unwrap_or_default())
                .collect();
            let g_r: Vec<Rect> = group_ids
                .iter()
                .map(|id: &NodeId| tree.node_screen_bounds(*id).unwrap_or_default())
                .collect();
            let probe_r: Rect = tree.node_screen_bounds(probe_b_id).unwrap_or_default();
            let wrap_grow_active: bool =
                (probe_r.get_x() + probe_r.get_width() - 360.0).abs() <= 1.0;
            (row_ok && all_grow, n_r, w_r, g_r, wrap_grow_active)
        },
        (false, Vec::new(), Vec::new(), Vec::new(), false),
    );
    assert!(row_style_ok);
    assert_eq!(narrow_rects.len(), 5);
    assert_eq!(wide_rects.len(), 5);
    assert_eq!(group_rects.len(), 5);
    let y0: f32 = narrow_rects[0].get_y();
    assert!((narrow_rects[1].get_y() - y0).abs() < 1.0);
    assert!((narrow_rects[2].get_y() - y0).abs() < 1.0);
    let y1: f32 = narrow_rects[3].get_y();
    assert!(y1 > y0 + 20.0);
    assert!((narrow_rects[4].get_y() - y1).abs() < 1.0);
    let row1_right: f32 = narrow_rects[2].get_x() + narrow_rects[2].get_width();
    let row2_right: f32 = narrow_rects[4].get_x() + narrow_rects[4].get_width();
    assert!(row1_right <= 360.5);
    assert!(row2_right <= 360.5);
    let wy0: f32 = wide_rects[0].get_y();
    for wr in wide_rects.iter() {
        assert!((wr.get_y() - wy0).abs() < 1.0);
    }
    assert!(core_wrap_grows);
    assert!((row1_right - 360.0).abs() <= 1.0);
    assert!((row2_right - 360.0).abs() <= 1.0);
    let g_r1_right: f32 = group_rects[2].get_x() + group_rects[2].get_width();
    let g_r2_right: f32 = group_rects[4].get_x() + group_rects[4].get_width();
    assert!((g_r1_right - 356.0).abs() <= 2.0);
    assert!((g_r2_right - 356.0).abs() <= 2.0);
}

fn inspect_bottom_nav_geometry(app: &App) -> (Rect, Option<(Rect, f32, Display)>, Vec<Rect>) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut dock_rect: Rect = Rect::default();
            let mut ind_info: Option<(Rect, f32, Display)> = None;
            let mut tabs: Vec<Rect> = Vec::new();
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                let lay: LayoutStyle = item_count.style_ref().get_layout();
                let rect_bounds: Rect = tree
                    .node_screen_bounds(nid)
                    .unwrap_or_else(|| item_count.get_layout_box().get_bounds());
                if lay.get_position() == Position::Fixed
                    && lay.get_z_index() == Z_INDEX_CHROME
                    && (rect_bounds.get_height() - 60.0).abs() < 1.5
                {
                    dock_rect = rect_bounds;
                }
                if lay.get_position() == Position::Absolute
                    && lay.get_z_index() == 0
                    && lay.get_height() == Length::Percent(100.0)
                    && (rect_bounds.get_height() >= 40.0 || lay.get_display() == Display::None)
                {
                    let tx: f32 = item_count
                        .style_ref()
                        .get_paint()
                        .get_transform()
                        .get_translate_x();
                    ind_info = Some((rect_bounds, tx, lay.get_display()));
                }
                if lay.get_z_index() == 1
                    && lay.get_height() == Length::Percent(100.0)
                    && rect_bounds.get_width() > 10.0
                    && rect_bounds.get_height() >= 40.0
                {
                    tabs.push(rect_bounds);
                }
            }
            tabs.sort_by(|clip_bounds: &Rect, region_bounds: &Rect| {
                clip_bounds.get_x().total_cmp(&region_bounds.get_x())
            });
            (dock_rect, ind_info, tabs)
        },
        (Rect::default(), None, Vec::new()),
    )
}

fn assert_pill_aligned_to_tab(app: &App, expected_tab_idx: usize, vp_w: f32) {
    let (dock, ind_opt, tabs): (Rect, Option<(Rect, f32, Display)>, Vec<Rect>) =
        inspect_bottom_nav_geometry(app);
    assert_eq!(tabs.len(), 5);
    assert!(dock.get_x() >= 0.0);
    assert!(dock.right() <= vp_w + 0.5);
    let (ind, tx, disp): (Rect, f32, Display) =
        ind_opt.expect("active indicator node must exist in bottom nav");
    assert_eq!(disp, Display::Flex);
    assert!(tx.abs() <= 0.5);
    let tab: Rect = tabs[expected_tab_idx];
    assert!((ind.get_x() - tab.get_x()).abs() <= 0.5);
    assert!((ind.get_width() - tab.get_width()).abs() <= 0.5);
    assert!((ind.get_y() - tab.get_y()).abs() <= 0.5);
    assert!((ind.get_height() - tab.get_height()).abs() <= 0.5);
    assert!(ind.get_x() >= dock.get_x() - 0.5);
    assert!(ind.right() <= dock.right() + 0.5);
}

#[test]
fn bottom_nav_resize_orientation_dpr_and_safe_area_keep_active_pill_locked_with_zero_drift() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/stress".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(360, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let nav: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Home".to_string())]
                active_route: route
                tokens: tokens
            }
        };
        let bottom: NodeId = view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()),
                    EuvNavItem::new("/markdown".to_string(), "Docs".to_string()),
                    EuvNavItem::new("/lab".to_string(), "Cases".to_string()),
                    EuvNavItem::new("/stress".to_string(), "Stress".to_string()),
                    EuvNavItem::new("/game3d".to_string(), "3D".to_string()),
                ]
                active_route: route
                tokens: tokens
            }
        };
        let column_eleventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let body: NodeId = view! {
            column {
                style: column_eleventh_style
                text { "Resize Regression" }
            }
        };
        view! {
            EuvAppShell {
                brand: "Dock".to_string()
                sidebar: nav
                main_content: body
                tokens: tokens
                route: route
                bottom_nav: bottom
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_pill_aligned_to_tab(&app, 3, 360.0);
    let resize_steps: [(u32, u32, f32, usize); 6] = [
        (480, 800, 1.0, 3),
        (768, 1024, 2.0, 3),
        (360, 800, 3.0, 3),
        (390, 844, 3.0, 3),
        (844, 390, 3.0, 3),
        (360, 800, 1.0, 3),
    ];
    for (width_val, height_val, dpr, idx) in resize_steps.iter().copied() {
        app.queue_window_command(WindowCommand::SetSize(wid, width_val, height_val));
        app.dispatch_window_event(WindowEvent::Resized(wid, width_val, height_val, dpr));
        let _: FrameStats = app.step_frame().unwrap();
        assert_pill_aligned_to_tab(&app, idx, width_val as f32);
    }
    app.queue_window_command(WindowCommand::SetSize(wid, 1280, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, desktop_ind, desktop_tabs): (Rect, Option<(Rect, f32, Display)>, Vec<Rect>) =
        inspect_bottom_nav_geometry(&app);
    assert!(desktop_tabs.is_empty());
    assert!(desktop_ind.is_none());
    let route_checks: [(&str, usize, u32, u32); 5] = [
        ("/", 0, 480, 800),
        ("/game3d", 4, 844, 390),
        ("/lab", 2, 768, 1024),
        ("/markdown", 1, 360, 800),
        ("/game3d", 4, 360, 800),
    ];
    for (path, tab_idx, span_width, span_height) in route_checks.iter().copied() {
        let _: bool = route.set_if_changed(path.to_string());
        for _ in 0..30 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        app.queue_window_command(WindowCommand::SetSize(wid, span_width, span_height));
        app.dispatch_window_event(WindowEvent::Resized(wid, span_width, span_height, 2.0));
        let _: FrameStats = app.step_frame().unwrap();
        assert_pill_aligned_to_tab(&app, tab_idx, span_width as f32);
    }
    let _: bool = route.set_if_changed("/".to_string());
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    app.queue_window_command(WindowCommand::SetSize(wid, 844, 390));
    app.dispatch_window_event(WindowEvent::Resized(wid, 844, 390, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_pill_aligned_to_tab(&app, 0, 844.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(59.0, 34.0, 24.0, 24.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_pill_aligned_to_tab(&app, 0, 844.0);
    let _: bool = route.set_if_changed("/overlays".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let (_, hidden_opt, _): (Rect, Option<(Rect, f32, Display)>, Vec<Rect>) =
        inspect_bottom_nav_geometry(&app);
    let (_, _, hidden_disp): (Rect, f32, Display) =
        hidden_opt.expect("indicator node must remain alive when hidden");
    assert_eq!(hidden_disp, Display::None);
    let _: bool = route.set_if_changed("/lab".to_string());
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_pill_aligned_to_tab(&app, 2, 844.0);
}

#[test]
fn standalone_bottom_nav_tabs_segmented_drawer_and_sheet_resize_without_drift_or_jitter() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route: Signal<String> = Signal::new("/b".to_string());
    let box_w: Signal<f32> = Signal::new(300.0);
    let tab_active: Signal<usize> = Signal::new(0);
    let seg_active: Signal<usize> = Signal::new(0);
    let drawer_open: Signal<bool> = Signal::new(true);
    let sheet_open: Signal<bool> = Signal::new(true);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(420, 760).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let host_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tabs_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let seg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let host_c: Rc<Cell<NodeId>> = Rc::clone(&host_ref);
    let tabs_c: Rc<Cell<NodeId>> = Rc::clone(&tabs_ref);
    let seg_c: Rc<Cell<NodeId>> = Rc::clone(&seg_ref);
    let _: NodeId = app.mount(move || {
        let host_style = move || -> Style {
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(box_w.get()))
                Height::Size(Length::Number(60.0))
            }
        };
        let tabs_node: NodeId = view! {
            EuvTabs {
                labels: vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()]
                active: tab_active
                tokens: tokens
            }
        };
        let seg_node: NodeId = view! {
            EuvSegmented {
                options: vec!["One".to_string(), "Two".to_string(), "Three".to_string()]
                selected: seg_active
                tokens: tokens
            }
        };
        let drawer_body: NodeId = view! { text { "Drawer content" } };
        let sheet_body: NodeId = view! { text { "Sheet content" } };
        tabs_c.set(tabs_node);
        seg_c.set(seg_node);
        let mut host_id: NodeId = NodeId::default();
        let column_tenth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let root: NodeId = view! {
            column {
                style: column_tenth_style
                row {
                    node_ref: host_id
                    bind_style: host_style
                    EuvBottomNav {
                        items: vec![
                            EuvNavItem::new("/a".to_string(), "A".to_string()),
                            EuvNavItem::new("/b".to_string(), "B".to_string()),
                            EuvNavItem::new("/c".to_string(), "C".to_string()),
                        ]
                        active_route: route
                        tokens: tokens
                    }
                }
                { tabs_node }
                { seg_node }
                EuvDrawer {
                    open: drawer_open
                    title: "Drawer".to_string()
                    body: drawer_body
                    tokens: tokens
                }
                EuvSheet {
                    open: sheet_open
                    title: "Sheet".to_string()
                    body: sheet_body
                    tokens: tokens
                }
            }
        };
        host_c.set(host_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    for next_w in [300.0_f32, 520.0, 260.0, 400.0].iter().copied() {
        let _: bool = box_w.set_if_changed(next_w);
        let _: FrameStats = app.step_frame().unwrap();
        let (ind_opt, tabs): (Option<Rect>, Vec<Rect>) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut ind: Option<Rect> = None;
                let mut t_list: Vec<Rect> = Vec::new();
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    let lay: LayoutStyle = item_count.style_ref().get_layout();
                    let rect_bounds: Rect = tree
                        .node_screen_bounds(nid)
                        .unwrap_or_else(|| item_count.get_layout_box().get_bounds());
                    if lay.get_position() == Position::Absolute
                        && lay.get_z_index() == 0
                        && lay.get_height() == Length::Percent(100.0)
                        && rect_bounds.get_height() >= 40.0
                    {
                        ind = Some(rect_bounds);
                    }
                    if lay.get_z_index() == 1
                        && lay.get_height() == Length::Percent(100.0)
                        && rect_bounds.get_width() > 10.0
                        && rect_bounds.get_height() >= 40.0
                    {
                        t_list.push(rect_bounds);
                    }
                }
                t_list.sort_by(|clip_bounds: &Rect, region_bounds: &Rect| {
                    clip_bounds.get_x().total_cmp(&region_bounds.get_x())
                });
                (ind, t_list)
            },
            (None, Vec::new()),
        );
        assert_eq!(tabs.len(), 3);
        let ind: Rect = ind_opt.expect("standalone bottom nav indicator must exist");
        assert!((ind.get_x() - tabs[1].get_x()).abs() <= 0.5);
        assert!((ind.get_width() - tabs[1].get_width()).abs() <= 0.5);
    }
    fn read_child_widths(alpha_val: &App, parent: NodeId) -> Vec<f32> {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                tree.children_iter(parent)
                    .filter_map(|cid: NodeId| {
                        tree.get_node(cid).map(|scene_node: &SceneNode| {
                            scene_node.get_layout_box().get_bounds().get_width()
                        })
                    })
                    .collect()
            },
            Vec::new(),
        )
    }
    let tabs_w0: Vec<f32> = read_child_widths(&app, tabs_ref.get());
    let seg_w0: Vec<f32> = read_child_widths(&app, seg_ref.get());
    let _: bool = tab_active.set_if_changed(2);
    let _: bool = seg_active.set_if_changed(2);
    let _: FrameStats = app.step_frame().unwrap();
    let tabs_w1: Vec<f32> = read_child_widths(&app, tabs_ref.get());
    let seg_w1: Vec<f32> = read_child_widths(&app, seg_ref.get());
    assert_eq!(tabs_w0.len(), 3);
    assert_eq!(seg_w0.len(), 3);
    for idx in 0..3 {
        assert!((tabs_w0[idx] - tabs_w1[idx]).abs() <= 0.1);
        assert!((seg_w0[idx] - seg_w1[idx]).abs() <= 0.1);
    }
    app.queue_window_command(WindowCommand::SetSize(wid, 960, 620));
    app.dispatch_window_event(WindowEvent::Resized(wid, 960, 620, 2.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_ne!(host_ref.get(), NodeId::default());
}

#[test]
fn ui_scrollable_widgets_chain_overscroll_and_non_overflow_to_parent_page() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let page_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let table_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let short_area_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let short_vlist_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let long_vlist_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let slider_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let long_scroll_sig: Signal<f32> = Signal::new(0.0);
    let short_scroll_sig: Signal<f32> = Signal::new(0.0);
    let slider_sig: Signal<f32> = Signal::new(40.0);
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_ref);
    let code_c: Rc<Cell<NodeId>> = Rc::clone(&code_ref);
    let table_c: Rc<Cell<NodeId>> = Rc::clone(&table_ref);
    let sa_c: Rc<Cell<NodeId>> = Rc::clone(&short_area_ref);
    let sv_c: Rc<Cell<NodeId>> = Rc::clone(&short_vlist_ref);
    let lv_c: Rc<Cell<NodeId>> = Rc::clone(&long_vlist_ref);
    let sl_c: Rc<Cell<NodeId>> = Rc::clone(&slider_ref);
    let _: NodeId = app.mount(move || {
        let wide_code: String =
            "let scroll_chain_probe: usize = compute_wide_horizontal_code_block_sample(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);"
                .to_string();
        let code_block: NodeId = EuvCodeBlock::new(wide_code, tokens).language("rs").mount();
        let md_table: NodeId = EuvMarkdownTable::new(
            vec![
                "ColA".to_string(),
                "ColB".to_string(),
                "ColC".to_string(),
                "ColD".to_string(),
                "ColE".to_string(),
                "ColF".to_string(),
            ],
            vec![EuvMarkdownAlign::Left; 6],
            vec![vec![
                "1".to_string(),
                "2".to_string(),
                "3".to_string(),
                "4".to_string(),
                "5".to_string(),
                "6".to_string(),
            ]],
            tokens,
        )
        .mount();
        let short_area: NodeId = EuvScrollArea::new(tokens)
            .style(style! {
                Height::Size(Length::Number(120.0))
            })
            .child(view! { text { "Only one short line" } })
            .mount();
        let short_vlist: NodeId = EuvVirtualList::new(2, 24.0, short_scroll_sig, tokens)
            .viewport_height(100.0)
            .mount_with_handle(move |item_index: usize| {
                let row_tertiary_style: Style = style! {
                    Height::Size(Length::Number(24.0))
                };
                view! {
                    row {
                        style: row_tertiary_style
                        text { { format!("ShortRow {item_index}") } }
                    }
                }
            })
            .root();
        let long_vlist: NodeId = EuvVirtualList::new(10, 24.0, long_scroll_sig, tokens)
            .viewport_height(120.0)
            .mount_with_handle(move |outer_index: usize| {
                let row_secondary_style: Style = style! {
                    Height::Size(Length::Number(24.0))
                };
                view! {
                    row {
                        style: row_secondary_style
                        text { { format!("LongRow {outer_index}") } }
                    }
                }
            })
            .root();
        let slider: NodeId = view! {
            EuvSlider {
                value: slider_sig
                min: 0.0
                max: 100.0
                tokens: tokens
            }
        };
        let mut page_id: NodeId = NodeId::default();
        let scroll_fifth_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(390.0))
            Height::Size(Length::Number(640.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let view_quaternary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1200.0))
        };
        let root: NodeId = view! {
            scroll {
                node_ref: page_id
                style: scroll_fifth_style
                { code_block }
                { md_table }
                { short_area }
                { short_vlist }
                { long_vlist }
                { slider }
                view {
                    style: view_quaternary_style
                }
            }
        };
        page_c.set(page_id);
        code_c.set(code_block);
        table_c.set(md_table);
        sa_c.set(short_area);
        sv_c.set(short_vlist);
        lv_c.set(long_vlist);
        sl_c.set(slider);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_ref.get();
    fn node_center(alpha_val: &App, id: NodeId) -> Point {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let rect_bounds: Rect = tree.node_screen_bounds(id).unwrap_or_default();
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    rect_bounds.get_y() + rect_bounds.get_height() * 0.5,
                )
            },
            Point::default(),
        )
    }
    fn page_y(alpha_val: &App, page_id: NodeId) -> f32 {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(page_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_y()
            },
            0.0,
        )
    }
    let targets: [NodeId; 5] = [
        code_ref.get(),
        table_ref.get(),
        short_area_ref.get(),
        short_vlist_ref.get(),
        slider_ref.get(),
    ];
    for target in targets.iter().copied() {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(page_id, Point::default());
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let point_coords: Point = node_center(&app, target);
        assert!(point_coords.get_y() > 0.0 && point_coords.get_y() < 640.0);
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(point_coords.get_x(), point_coords.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 45.0)));
        let _: FrameStats = app.step_frame().unwrap();
        assert!(page_y(&app, page_id) >= 40.0);
    }
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::new(0.0, 50.0));
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let lv_pt: Point = node_center(&app, long_vlist_ref.get());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(lv_pt.get_x(), lv_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -25.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(long_scroll_sig.get_untracked().abs() <= 0.5);
    assert!((page_y(&app, page_id) - 25.0).abs() <= 0.5);
    let lv_pt2: Point = node_center(&app, long_vlist_ref.get());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(lv_pt2.get_x(), lv_pt2.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 60.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!((long_scroll_sig.get_untracked() - 60.0).abs() <= 1.0);
    assert!((page_y(&app, page_id) - 25.0).abs() <= 0.5);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 200.0)));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(long_scroll_sig.get_untracked() >= 118.0);
    assert!(page_y(&app, page_id) >= 140.0);
}

#[test]
fn canonical_euv_brand_logo_image_decodes_valid_rgba_dimensions_and_pixels() {
    assert_eq!(
        EUV_BRAND_LOGO_URL,
        "https://devhub.vip/pages/docs/img/euv.png"
    );
    let logo_ref: &'static ImageBuffer = euv_brand_logo_image_ref();
    let logo: ImageBuffer = euv_brand_logo_image();
    let logo_second: ImageBuffer = euv_brand_logo_image();
    assert!(logo.get_id() > 0);
    assert_eq!(logo.get_id(), logo_ref.get_id());
    assert_eq!(logo.get_id(), logo_second.get_id());
    assert_eq!(logo.get_pixels().as_ptr(), logo_ref.get_pixels().as_ptr());
    assert_eq!(
        logo.get_pixels().as_ptr(),
        logo_second.get_pixels().as_ptr()
    );
    assert_eq!(logo.get_width(), EUV_BRAND_LOGO_SIZE);
    assert_eq!(logo.get_height(), EUV_BRAND_LOGO_SIZE);
    let expected_bytes: usize = (EUV_BRAND_LOGO_SIZE as usize) * (EUV_BRAND_LOGO_SIZE as usize) * 4;
    assert_eq!(logo.get_pixels().len(), expected_bytes);
    let (rgba_chunks, remainder): (&[[u8; 4]], &[u8]) = logo.get_pixels().as_chunks::<4>();
    assert!(remainder.is_empty());
    let opaque_count: usize = rgba_chunks
        .iter()
        .filter(|px: &&[u8; 4]| px[3] > 200)
        .count();
    let transparent_count: usize = rgba_chunks
        .iter()
        .filter(|px: &&[u8; 4]| px[3] == 0)
        .count();
    let colorful_count: usize = rgba_chunks
        .iter()
        .filter(|px: &&[u8; 4]| px[3] > 200 && px[0] > 180 && px[1] > 100)
        .count();
    assert!(opaque_count > 1000);
    assert!(transparent_count > 1000);
    assert!(colorful_count > 500);
}

#[test]
fn markdown_fullscreenable_components_scroll_over_canvas_center_inline_and_fullscreen() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let md_src: String = [
        "```mermaid",
        "flowchart TD",
        "    S0[Client Mobile App Gateway] --> S1[Edge Load Balancer Cluster]",
        "    S1 --> S2[Auth Token Verification Node]",
        "    S1 --> S3[Rate Limiter Enforcement Node]",
        "    S1 --> S4[Realtime Telemetry Collector]",
        "    S2 --> S5[Primary Order Orchestrator]",
        "    S3 --> S5",
        "    S4 --> S6[Metrics Aggregation Pipeline]",
        "    S5 --> S7[Inventory Reservation Engine]",
        "    S5 --> S8[Payment Settlement Gateway]",
        "    S6 --> S9[Observability Alert Dispatcher]",
        "    S7 --> S10[Warehouse Fulfillment Service]",
        "    S8 --> S10",
        "    S10 --> S11[Customer Notification Broker]",
        "    S9 --> S11",
        "    S11 --> S12[Audit Ledger Archive Store]",
        "```",
        "",
        "| Service | Region | Latency P50 | Latency P99 | Throughput RPS | Health Status |",
        "| :--- | :--- | ---: | ---: | ---: | :--- |",
        "| gateway-api | us-east-1 | 4.2ms | 18.6ms | 48200 | Healthy |",
        "| order-core | eu-west-1 | 6.8ms | 24.1ms | 31900 | Healthy |",
        "| ledger-db | ap-east-1 | 9.5ms | 33.4ms | 19400 | Healthy |",
        "",
        "```rust",
        "pub fn compute_wide_pipeline_checksum(alpha_stream: &[u64], beta_stream: &[u64], gamma_seed: u64, delta_mask: u64) -> u64 {",
        "    let combined_total: u64 = alpha_stream.iter().zip(beta_stream.iter()).fold(gamma_seed, |acc: u64, pair: (&u64, &u64)| (acc ^ pair.0).wrapping_add(*pair.1) & delta_mask);",
        "    combined_total",
        "}",
        "```",
    ]
    .join("\n");
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let page_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_c: Rc<Cell<NodeId>> = Rc::clone(&page_slot);
    let _: NodeId = app.mount(move || {
        let mut page_id: NodeId = NodeId::default();
        let scroll_quaternary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(390.0))
            Height::Size(Length::Number(640.0))
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let view_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1200.0))
            Flex::Shrink(FlexFactor::None)
        };
        let root: NodeId = view! {
            scroll {
                node_ref: page_id
                style: scroll_quaternary_style
                EuvMarkdown {
                    source: md_src
                    tokens: tokens
                }
                view {
                    style: view_tertiary_style
                }
            }
        };
        page_c.set(page_id);
        root
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let page_id: NodeId = page_slot.get();
    let (mermaid_scroll_id, mermaid_canvas_id, mermaid_center, mermaid_fs_btn): (
        NodeId,
        NodeId,
        Point,
        Point,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_sc: Option<NodeId> = None;
            let mut found_cv: Option<NodeId> = None;
            let mut fs_pt: Option<Point> = None;
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if matches!(item_count.get_kind(), NodeKind::Canvas(_))
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_width() > 380.0
                    && blue_val.get_height() > 420.0
                    && let Some(pid) = item_count.parent_id()
                    && let Some(pnode) = tree.get_node(pid)
                    && matches!(pnode.get_kind(), NodeKind::ScrollView)
                {
                    found_sc = Some(pid);
                    found_cv = Some(nid);
                }
                if fs_pt.is_none()
                    && let Some(a11y) = item_count.a11y_props_ref()
                    && a11y.get_role() == A11yRole::Button
                    && a11y.get_label() == "Fullscreen"
                    && let Some(byte_val) = tree.node_screen_bounds(nid)
                    && byte_val.get_y() < 120.0
                {
                    fs_pt = Some(Point::new(
                        byte_val.get_x() + byte_val.get_width() * 0.5,
                        byte_val.get_y() + byte_val.get_height() * 0.5,
                    ));
                }
            }
            let node_id: NodeId = found_sc.expect("inline mermaid scroll view");
            let cv: NodeId = found_cv.expect("inline mermaid canvas");
            let sc_b: Rect = tree
                .node_screen_bounds(node_id)
                .expect("inline scroll bounds");
            let cv_b: Rect = tree.node_screen_bounds(cv).expect("inline canvas bounds");
            let vis_l: f32 = sc_b.get_x().max(cv_b.get_x());
            let vis_t: f32 = sc_b.get_y().max(cv_b.get_y());
            let vis_r: f32 = sc_b.right().min(cv_b.right());
            let vis_b: f32 = sc_b.bottom().min(cv_b.bottom());
            let point_coords: Point = Point::new((vis_l + vis_r) * 0.5, (vis_t + vis_b) * 0.5);
            assert!(cv_b.contains(point_coords));
            assert_eq!(LayoutEngine::hit_test_tree(tree, point_coords), Some(cv));
            (
                node_id,
                cv,
                point_coords,
                fs_pt.expect("mermaid fullscreen button"),
            )
        },
        (
            NodeId::default(),
            NodeId::default(),
            Point::default(),
            Point::default(),
        ),
    );
    assert!(mermaid_canvas_id != NodeId::default());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(72.0, 0.0)));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 68.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let inline_wheel_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mermaid_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    let page_y_from_inline_wheel: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(inline_wheel_off.get_x() > 30.0);
    assert!(inline_wheel_off.get_y() > 30.0);
    let _: f32 = page_y_from_inline_wheel;
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(mermaid_scroll_id, Point::default());
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(21, mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(21, mermaid_center.get_x() - 88.0, mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(21, mermaid_center.get_x() - 88.0, mermaid_center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let inline_touch_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mermaid_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(inline_touch_x > 35.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(22, mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(22, mermaid_center.get_x(), mermaid_center.get_y() - 90.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(22, mermaid_center.get_x(), mermaid_center.get_y() - 90.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let inline_touch_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mermaid_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(inline_touch_y > 35.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(mermaid_scroll_id, Point::default());
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(mermaid_center.get_x() - 68.0, mermaid_center.get_y() - 12.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(mermaid_center.get_x() - 68.0, mermaid_center.get_y() - 12.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let inline_mouse_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mermaid_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(inline_mouse_off.get_x() > 25.0);
    let mermaid_max_y: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let lb: LayoutBox = tree.get_node(mermaid_scroll_id).unwrap().get_layout_box();
            (lb.get_content_size().get_height() - lb.get_content_bounds().get_height()).max(0.0)
        },
        0.0,
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(mermaid_scroll_id, Point::new(0.0, mermaid_max_y));
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after_wheel_chain: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_after_wheel_chain >= 60.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(mermaid_scroll_id, Point::new(0.0, mermaid_max_y));
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(23, mermaid_center.get_x(), mermaid_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(23, mermaid_center.get_x(), mermaid_center.get_y() - 95.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(23, mermaid_center.get_x(), mermaid_center.get_y() - 95.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let page_y_after_touch_chain: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(page_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_y()
        },
        0.0,
    );
    assert!(page_y_after_touch_chain >= 35.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1.0)));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let extra_h_scroll_ids: Vec<(NodeId, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut out: Vec<(NodeId, f32)> = Vec::new();
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if !node_entry.get_alive() || !matches!(node_entry.get_kind(), NodeKind::ScrollView)
                {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                if nid == page_id || nid == mermaid_scroll_id || !tree.is_node_visible(nid) {
                    continue;
                }
                let lb: LayoutBox = node_entry.get_layout_box();
                let mx: f32 = (lb.get_content_size().get_width()
                    - lb.get_content_bounds().get_width())
                .max(0.0);
                if mx > 60.0
                    && let Some(bounds_val) = tree.node_screen_bounds(nid)
                {
                    out.push((nid, bounds_val.get_y()));
                }
            }
            out
        },
        Vec::new(),
    );
    assert!(extra_h_scroll_ids.len() >= 2);
    for (idx, (sc_id, raw_y)) in extra_h_scroll_ids.iter().copied().enumerate() {
        let target_page_y: f32 = (raw_y - 120.0).max(0.0);
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1.0)));
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(page_id, Point::new(0.0, target_page_y));
                tree.set_scroll_offset(sc_id, Point::default());
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let cursor_point: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let rect_bounds: Rect =
                    tree.node_screen_bounds(sc_id).expect("extra scroll bounds");
                let vis_t: f32 = rect_bounds.get_y().max(8.0);
                let vis_b: f32 = rect_bounds.bottom().min(632.0);
                Point::new(
                    rect_bounds.get_x() + rect_bounds.get_width() * 0.5,
                    (vis_t + vis_b) * 0.5,
                )
            },
            Point::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(cursor_point.get_x(), cursor_point.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(70.0, 0.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let wheel_x: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(sc_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x()
            },
            0.0,
        );
        assert!(wheel_x > 30.0);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(sc_id, Point::default());
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let finger: u64 = 30 + (idx as u64);
        app.dispatch_window_event(WindowEvent::PointerDown(
            wid,
            PointerEvent::touch(finger, cursor_point.get_x(), cursor_point.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::touch(finger, cursor_point.get_x() - 85.0, cursor_point.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::PointerUp(
            wid,
            PointerEvent::touch(finger, cursor_point.get_x() - 85.0, cursor_point.get_y()),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        let touch_x: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(sc_id)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset()
                    .get_x()
            },
            0.0,
        );
        assert!(touch_x > 30.0);
    }
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 1.0)));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(page_id, Point::default());
            tree.set_scroll_offset(mermaid_scroll_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(mermaid_fs_btn.get_x(), mermaid_fs_btn.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(mermaid_fs_btn.get_x(), mermaid_fs_btn.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(is_fullscreen_active());
    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if !app
            .get_scene()
            .with_read(SceneTree::has_active_transitions, false)
        {
            break;
        }
    }
    assert!(
        !app.get_scene()
            .with_read(SceneTree::has_active_transitions, true)
    );
    fn find_fs_mermaid(alpha_val: &App) -> (NodeId, NodeId, Point, Size) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut portal_id: Option<NodeId> = None;
                for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                    if !normal_vec.get_alive() {
                        continue;
                    }
                    let lay: LayoutStyle = normal_vec.style_ref().get_layout();
                    if matches!(normal_vec.get_kind(), NodeKind::Portal)
                        && lay.get_z_index() == Z_INDEX_FULLSCREEN
                        && lay.get_display() == Display::Flex
                    {
                        portal_id = Some(NodeId::new(idx as u32, normal_vec.get_generation()));
                        break;
                    }
                }
                let pid: NodeId = portal_id.expect("open mermaid fullscreen portal");
                let mut stack: Vec<NodeId> = vec![pid];
                let mut sc_opt: Option<NodeId> = None;
                let mut cv_opt: Option<NodeId> = None;
                while let Some(cur) = stack.pop() {
                    if let Some(node) = tree.get_node(cur) {
                        if matches!(node.get_kind(), NodeKind::ScrollView) && sc_opt.is_none() {
                            sc_opt = Some(cur);
                        }
                        if matches!(node.get_kind(), NodeKind::Canvas(_))
                            && let Some(second_val) = tree.node_screen_bounds(cur)
                            && second_val.get_width() > 200.0
                            && second_val.get_height() > 200.0
                        {
                            cv_opt = Some(cur);
                        }
                        for ch in tree.children_iter(cur) {
                            stack.push(ch);
                        }
                    }
                }
                let target_node_id: NodeId = sc_opt.expect("fullscreen mermaid scroll");
                let cv: NodeId = cv_opt.expect("fullscreen mermaid canvas");
                let sc_b: Rect = tree
                    .node_screen_bounds(target_node_id)
                    .expect("fs scroll bounds");
                let cv_b: Rect = tree.node_screen_bounds(cv).expect("fs canvas bounds");
                let vis_l: f32 = sc_b.get_x().max(cv_b.get_x());
                let vis_t: f32 = sc_b.get_y().max(cv_b.get_y());
                let vis_r: f32 = sc_b.right().min(cv_b.right());
                let vis_b: f32 = sc_b.bottom().min(cv_b.bottom());
                let sample_point: Point = Point::new((vis_l + vis_r) * 0.5, (vis_t + vis_b) * 0.5);
                assert!(cv_b.contains(sample_point));
                assert_eq!(LayoutEngine::hit_test_tree(tree, sample_point), Some(cv));
                (
                    target_node_id,
                    cv,
                    sample_point,
                    Size::new(cv_b.get_width(), cv_b.get_height()),
                )
            },
            (
                NodeId::default(),
                NodeId::default(),
                Point::default(),
                Size::default(),
            ),
        )
    }
    fn find_fs_btn(alpha_val: &App, label: &str) -> Point {
        alpha_val
            .get_scene()
            .with_read(
                |tree: &SceneTree| {
                    for (idx, normal_vec) in tree.get_nodes().iter().enumerate() {
                        if !normal_vec.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, normal_vec.get_generation());
                        if !tree.is_node_visible(nid) {
                            continue;
                        }
                        if let Some(a11y) = normal_vec.a11y_props_ref()
                            && a11y.get_role() == A11yRole::Button
                            && a11y.get_label() == label
                            && let Some(second_val) = tree.node_screen_bounds(nid)
                        {
                            return Some(Point::new(
                                second_val.get_x() + second_val.get_width() * 0.5,
                                second_val.get_y() + second_val.get_height() * 0.5,
                            ));
                        }
                    }
                    None
                },
                None,
            )
            .expect("fullscreen toolbar button")
    }
    let (fs_scroll_id, _, fs_center, base_fs_size): (NodeId, NodeId, Point, Size) =
        find_fs_mermaid(&app);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_center.get_x(), fs_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(60.0, 64.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let fs_wheel_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(fs_wheel_off.get_x() > 30.0);
    assert!(fs_wheel_off.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(fs_scroll_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::touch(40, fs_center.get_x(), fs_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::touch(40, fs_center.get_x() - 88.0, fs_center.get_y() - 84.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::touch(40, fs_center.get_x() - 88.0, fs_center.get_y() - 84.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let fs_touch_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(fs_touch_off.get_x() > 30.0);
    assert!(fs_touch_off.get_y() > 30.0);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(fs_scroll_id, Point::default());
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(fs_center.get_x(), fs_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(fs_center.get_x() - 74.0, fs_center.get_y() - 70.0),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(fs_center.get_x() - 74.0, fs_center.get_y() - 70.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let fs_mouse_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!(fs_mouse_off.get_x() > 30.0);
    assert!(fs_mouse_off.get_y() > 30.0);
    let zoom_in_pt: Point = find_fs_btn(&app, "Zoom In");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(zoom_in_pt.get_x(), zoom_in_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(zoom_in_pt.get_x(), zoom_in_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, zoomed_size): (NodeId, NodeId, Point, Size) = find_fs_mermaid(&app);
    assert!(zoomed_size.get_width() > base_fs_size.get_width() * 1.2);
    assert!(zoomed_size.get_height() > base_fs_size.get_height() * 1.2);
    let reset_pt: Point = find_fs_btn(&app, "Reset Zoom");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(reset_pt.get_x(), reset_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(reset_pt.get_x(), reset_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, reset_size): (NodeId, NodeId, Point, Size) = find_fs_mermaid(&app);
    assert!((reset_size.get_width() - base_fs_size.get_width()).abs() <= 1.0);
    let reset_off: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(fs_scroll_id)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::new(99.0, 99.0),
    );
    assert!(reset_off.get_x().abs() <= 0.5);
    assert!(reset_off.get_y().abs() <= 0.5);
    let close_pt: Point = find_fs_btn(&app, "Close");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(close_pt.get_x(), close_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(close_pt.get_x(), close_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!is_fullscreen_active());
}

#[test]
fn code_block_size_modes_expand_and_scroll_cleanly_across_mobile_and_desktop() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    assert_eq!(
        EuvCodeBlockSizeMode::default(),
        EuvCodeBlockSizeMode::AutoExpand
    );
    assert_eq!(
        EuvCodeBlock::new("let x: i32 = 1;".to_string(), tokens).get_size_mode(),
        EuvCodeBlockSizeMode::AutoExpand
    );
    assert_eq!(
        EuvMarkdown::new("```rust\nlet x: i32 = 1;\n```".to_string(), tokens)
            .get_code_block_size_mode(),
        EuvCodeBlockSizeMode::AutoExpand
    );
    let mut lines: Vec<String> = Vec::with_capacity(36);
    lines.push(
        "pub fn evaluate_layout_constraints_wide(vp_w: f32, vp_h: f32, dpr: f32, inset_top: f32) -> f32 {"
            .to_string(),
    );
    for idx in 1..35 {
        lines.push(format!(
            "    let row_{idx}: f32 = (vp_w + vp_h) * dpr + inset_top + {idx}.0;"
        ));
    }
    lines.push("    row_34".to_string());
    lines.push("}".to_string());
    let sample_code: String = lines.join("\n");
    fn measure_mode(
        sample_code: &str,
        tokens: ThemeTokens,
        vp_w: u32,
        vp_h: u32,
        mode: Option<EuvCodeBlockSizeMode>,
    ) -> (f32, f32, f32, f32, f32, f32, f32, f32) {
        ReactiveRuntime::reset();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let code_src: String = sample_code.to_string();
        let card_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let code_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let card_c: Rc<Cell<NodeId>> = Rc::clone(&card_slot);
        let code_c: Rc<Cell<NodeId>> = Rc::clone(&code_slot);
        let _: NodeId = app.mount(move || {
            let mut callback_fn: EuvCodeBlock = EuvCodeBlock::new(code_src, tokens)
                .language("rust")
                .line_numbers(true)
                .max_height(180.0);
            if let Some(matrix_elems) = mode {
                callback_fn = callback_fn.size_mode(matrix_elems);
            }
            let cb_id: NodeId = callback_fn.mount();
            let mut card_id: NodeId = NodeId::default();
            let scroll_tertiary_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(vp_w as f32))
                Height::Size(Length::Number(vp_h as f32))
                Space::Padding(Edges::all(12.0))
            };
            let column_ninth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(12.0))
                Layout::Overflow(Overflow::Hidden)
            };
            let root: NodeId = view! {
                scroll {
                    style: scroll_tertiary_style
                    column {
                        node_ref: card_id
                        style: column_ninth_style
                        { cb_id }
                    }
                }
            };
            card_c.set(card_id);
            code_c.set(cb_id);
            root
        });
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_frame().unwrap();
        let card_id: NodeId = card_slot.get();
        let code_id: NodeId = code_slot.get();
        let (card_inner_w, code_w, code_h, sc_ids, max_x, max_y, sc_pt): (
            f32,
            f32,
            f32,
            Vec<NodeId>,
            f32,
            f32,
            Point,
        ) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let card_b: Rect = tree
                    .get_node(card_id)
                    .unwrap()
                    .get_layout_box()
                    .get_content_bounds();
                let code_b: Rect = tree
                    .get_node(code_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let mut found_scs: Vec<NodeId> = Vec::new();
                let mut stack: Vec<NodeId> = vec![code_id];
                while let Some(cur) = stack.pop() {
                    if let Some(item_count) = tree.get_node(cur) {
                        if matches!(item_count.get_kind(), NodeKind::Portal) {
                            continue;
                        }
                        if matches!(item_count.get_kind(), NodeKind::ScrollView) {
                            found_scs.push(cur);
                        }
                        for ch in tree.children_iter(cur).rev() {
                            stack.push(ch);
                        }
                    }
                }
                assert!(!found_scs.is_empty(), "code block scroll view");
                let mut mx: f32 = 0.0;
                let mut my: f32 = 0.0;
                let mut target_sc: NodeId = found_scs[0];
                for &scale_factor in found_scs.iter() {
                    let lb: LayoutBox = tree.get_node(scale_factor).unwrap().get_layout_box();
                    let cur_mx: f32 = (lb.get_content_size().get_width()
                        - lb.get_content_bounds().get_width())
                    .max(0.0);
                    let cur_my: f32 = (lb.get_content_size().get_height()
                        - lb.get_content_bounds().get_height())
                    .max(0.0);
                    if cur_mx > mx {
                        mx = cur_mx;
                        target_sc = scale_factor;
                    }
                    my = my.max(cur_my);
                }
                let outer_sb: Rect = tree
                    .node_screen_bounds(found_scs[0])
                    .expect("outer scroll bounds");
                let sb: Rect = tree
                    .node_screen_bounds(target_sc)
                    .expect("scroll screen bounds");
                let vis_b: f32 = sb
                    .bottom()
                    .min(outer_sb.bottom() - 4.0)
                    .min(vp_h as f32 - 8.0);
                let vis_r: f32 = sb
                    .right()
                    .min(outer_sb.right() - 4.0)
                    .min(vp_w as f32 - 8.0);
                let point_coords: Point =
                    Point::new((sb.get_x() + vis_r) * 0.5, (sb.get_y() + vis_b) * 0.5);
                (
                    card_b.get_width(),
                    code_b.get_width(),
                    code_b.get_height(),
                    found_scs,
                    mx,
                    my,
                    point_coords,
                )
            },
            (0.0, 0.0, 0.0, Vec::new(), 0.0, 0.0, Point::default()),
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(sc_pt.get_x(), sc_pt.get_y()),
        ));
        if max_x > 10.0 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(70.0, 0.0)));
        }
        if max_y > 10.0 {
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 70.0)));
        }
        let _: FrameStats = app.step_frame().unwrap();
        let (moved_x, moved_y): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut sx: f32 = 0.0;
                let mut sy: f32 = 0.0;
                for &dpi_scale in sc_ids.iter() {
                    let off: Point = tree
                        .get_node(dpi_scale)
                        .unwrap()
                        .get_layout_box()
                        .get_scroll_offset();
                    sx = sx.max(off.get_x());
                    sy = sy.max(off.get_y());
                }
                (sx, sy)
            },
            (0.0, 0.0),
        );
        (
            card_inner_w,
            code_w,
            code_h,
            max_x,
            max_y,
            moved_x,
            moved_y,
            sc_pt.get_x(),
        )
    }
    let (m_card_w, m_def_w, m_def_h, m_def_mx, m_def_my, m_def_sx, m_def_sy, _): (
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) = measure_mode(&sample_code, tokens, 360, 640, None);
    assert!(m_def_w <= m_card_w + 1.0);
    assert!(m_def_h < 260.0);
    assert!(m_def_my > 200.0);
    assert!(m_def_mx > 100.0);
    assert!(m_def_sx > 30.0);
    assert!(m_def_sy > 30.0);
    let (d_card_w, d_def_w, d_def_h, d_def_mx, d_def_my, _, d_def_sy, _): (
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) = measure_mode(&sample_code, tokens, 1280, 800, None);
    assert!(d_def_w <= d_card_w + 1.0);
    assert!(d_def_w > 900.0);
    assert!(d_def_h < 260.0);
    assert!(d_def_mx <= 0.5);
    assert!(d_def_my > 200.0);
    assert!(d_def_sy > 30.0);
    let (m_ah_card, m_ah_w, m_ah_h, m_ah_mx, m_ah_my, m_ah_sx, _, _): (
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) = measure_mode(
        &sample_code,
        tokens,
        360,
        640,
        Some(EuvCodeBlockSizeMode::AutoExpandHeight),
    );
    assert!(m_ah_w <= m_ah_card + 1.0);
    assert!(m_ah_h > 500.0);
    assert!(m_ah_my <= 0.5);
    assert!(m_ah_mx > 100.0);
    assert!(m_ah_sx > 30.0);
    let (_, m_aw_w, m_aw_h, m_aw_mx, m_aw_my, _, m_aw_sy, _): (
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) = measure_mode(
        &sample_code,
        tokens,
        360,
        640,
        Some(EuvCodeBlockSizeMode::AutoExpandWidth),
    );
    assert!(m_aw_w > 700.0);
    assert!(m_aw_mx <= 0.5);
    assert!(m_aw_h < 260.0);
    assert!(m_aw_my > 200.0);
    assert!(m_aw_sy > 30.0);
    let (m_fx_card, m_fx_w, m_fx_h, m_fx_mx, m_fx_my, m_fx_sx, m_fx_sy, _): (
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
        f32,
    ) = measure_mode(
        &sample_code,
        tokens,
        360,
        640,
        Some(EuvCodeBlockSizeMode::Fixed),
    );
    assert!(m_fx_w <= m_fx_card + 1.0);
    assert!(m_fx_h < 260.0);
    assert!(m_fx_mx > 100.0);
    assert!(m_fx_my > 200.0);
    assert!(m_fx_sx > 30.0);
    assert!(m_fx_sy > 30.0);
    let md_doc: String = format!("```rust\n{sample_code}\n```");
    fn measure_md(
        md_doc: &str,
        tokens: ThemeTokens,
        mode: Option<EuvCodeBlockSizeMode>,
    ) -> (f32, f32) {
        ReactiveRuntime::reset();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(360, 640).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let doc: String = md_doc.to_string();
        let _: NodeId = app.mount(move || {
            let mut md: EuvMarkdown = EuvMarkdown::new(doc, tokens);
            if let Some(matrix_elems) = mode {
                md = md.code_block_size_mode(matrix_elems);
            }
            let md_id: NodeId = md.mount();
            let scroll_secondary_style: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Number(360.0))
                Height::Size(Length::Number(640.0))
                Space::Padding(Edges::all(12.0))
            };
            view! {
                scroll {
                    style: scroll_secondary_style
                    { md_id }
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut best_h: f32 = 0.0;
                let mut best_my: f32 = 0.0;
                for item_count in tree.get_nodes().iter() {
                    if !item_count.get_alive()
                        || !matches!(item_count.get_kind(), NodeKind::ScrollView)
                    {
                        continue;
                    }
                    let lb: LayoutBox = item_count.get_layout_box();
                    let width_val: f32 = lb.get_bounds().get_width();
                    if width_val < 350.0 && best_h == 0.0 {
                        best_h = lb.get_bounds().get_height();
                        best_my = (lb.get_content_size().get_height()
                            - lb.get_content_bounds().get_height())
                        .max(0.0);
                    }
                }
                (best_h, best_my)
            },
            (0.0, 0.0),
        )
    }
    let (md_def_h, md_def_my): (f32, f32) = measure_md(&md_doc, tokens, None);
    assert!(md_def_h <= 380.0);
    assert!(md_def_my > 100.0);
    let (md_fix_h, md_fix_my): (f32, f32) =
        measure_md(&md_doc, tokens, Some(EuvCodeBlockSizeMode::Fixed));
    assert!(md_fix_h <= 380.0);
    assert!(md_fix_my > 100.0);
}

#[test]
fn doc_kit_toc_pager_section_nav_and_meta_bar_work_reactively() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let active_route: Signal<String> = Signal::new("/guide/intro".to_string());
    let active_slug: Signal<String> = Signal::new("overview".to_string());
    let selected_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let toc_log: Rc<RefCell<Vec<String>>> = selected_log.clone();
    let pager_log: Rc<RefCell<Vec<String>>> = selected_log.clone();
    let nav_log: Rc<RefCell<Vec<String>>> = selected_log.clone();
    let toc_items: Vec<EuvDocTocItem> = vec![
        EuvDocTocItem::new(2, "overview".to_string(), "Overview".to_string()),
        EuvDocTocItem::new(3, "architecture".to_string(), "Architecture".to_string()),
        EuvDocTocItem::new(4, "benchmarks".to_string(), "Benchmarks".to_string()),
    ];
    let groups: Vec<EuvDocSectionGroup> = vec![
        EuvDocSectionGroup::new(
            "Guide".to_string(),
            vec![
                EuvNavItem::new("/guide/intro".to_string(), "Introduction".to_string()),
                EuvNavItem::new("/guide/layout".to_string(), "Layout Engine".to_string()),
            ],
        ),
        EuvDocSectionGroup::new(
            "API".to_string(),
            vec![EuvNavItem::new(
                "/api/signals".to_string(),
                "Reactive Signals".to_string(),
            )],
        )
        .collapsed(true),
    ];
    let prev_link: Option<EuvDocPagerLink> = Some(EuvDocPagerLink::new(
        "/".to_string(),
        "Welcome".to_string(),
        "Home".to_string(),
    ));
    let next_link: Option<EuvDocPagerLink> = Some(EuvDocPagerLink::new(
        "/guide/layout".to_string(),
        "Layout Engine".to_string(),
        "Guide".to_string(),
    ));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1024, 768).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        let on_toc = move |slug: &str| {
            toc_log.borrow_mut().push(format!("toc:{slug}"));
        };
        let on_pager = move |route: &str| {
            pager_log.borrow_mut().push(format!("pager:{route}"));
        };
        let on_nav = move |route: &str| {
            nav_log.borrow_mut().push(format!("nav:{route}"));
        };
        let column_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(16.0))
        };
        view! {
            column {
                style: column_eighth_style
                EuvDocMetaBar {
                    section: "Guide".to_string()
                    reading_minutes: 4
                    word_count: 820
                    tokens: tokens
                    updated: "2026-11-28"
                    source_path: "/guide/intro"
                }
                EuvDocSectionNav {
                    groups: groups.clone()
                    active_route: active_route
                    tokens: tokens
                    on_select: on_nav
                }
                EuvDocToc {
                    items: toc_items.clone()
                    active_slug: active_slug
                    tokens: tokens
                    title: "On this page"
                    on_select: on_toc
                }
                EuvDocPager {
                    prev: prev_link.clone()
                    next: next_link.clone()
                    active_route: active_route
                    tokens: tokens
                    prev_label: "Previous Article"
                    next_label: "Next Article"
                    on_navigate: on_pager
                }
            }
        }
    });
    let frame_a: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_a.get_frame_hash(), 0);
    assert!(frame_a.get_draw_commands() >= 20);
    let _: bool = active_slug.set_if_changed("architecture".to_string());
    let _: bool = active_route.set_if_changed("/guide/layout".to_string());
    let frame_b: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_b.get_frame_hash(), 0);
    assert_ne!(frame_a.get_frame_hash(), frame_b.get_frame_hash());
}

#[test]
fn mermaid_complete_flowchart_and_eleven_diagram_families_parse_and_render() {
    let tokens_light: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens_dark: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let fc_src: &str = "flowchart LR\n%% comment line\nsubgraph outer [Outer Layer]\n  direction TB\n  subgraph inner [Inner Core]\n    A[Box] --> B(Rounded) --> C([Stadium])\n    C -.->|dashed| D[[Subroutine]]\n    D ==>|thick| E[(Database)]\n  end\n  E ---|plain| F((Circle))\n  F -.- G(((Double)))\n  G === H{Decision}\n  H <--> I{{Hexagon}}\n  I --o J[/Para/]\n  J --x K[\\ParaAlt\\]\n  K o--o L[/Trap\\]\n  L x--x M[\\TrapAlt/]\n  M -- label --> N>Flag]:::accent\n  A & B --> C & D\nend\nclassDef accent fill:#7c4dff,stroke:#437aed,color:#ffffff\nclass A,B accent\nstyle E fill:#282c34,stroke:#00bec4,color:#ebeef5\nclick A \"https://example.com\" _blank\n";
    let fc_diag: MermaidDiagram = parse_mermaid_diagram(fc_src);
    match &fc_diag {
        MermaidDiagram::Flowchart(fc) => {
            assert_eq!(fc.get_direction(), MermaidFlowDirection::LeftRight);
            assert!(fc.get_nodes().len() >= 14);
            assert!(fc.get_edges().len() >= 15);
            assert_eq!(fc.get_subgraphs().len(), 2);
            assert_eq!(fc.get_subgraphs()[1].get_parent(), Some(0));
            assert_eq!(
                fc.get_subgraphs()[0].get_direction(),
                MermaidFlowDirection::TopDown
            );
            assert!(!fc.get_class_defs().is_empty());
            let shapes: Vec<MermaidNodeShape> = fc
                .get_nodes()
                .iter()
                .map(|item_count: &MermaidFlowNode| item_count.get_shape())
                .collect();
            for expected in [
                MermaidNodeShape::Box,
                MermaidNodeShape::Rounded,
                MermaidNodeShape::Stadium,
                MermaidNodeShape::Subroutine,
                MermaidNodeShape::Cylinder,
                MermaidNodeShape::Circle,
                MermaidNodeShape::DoubleCircle,
                MermaidNodeShape::Diamond,
                MermaidNodeShape::Hexagon,
                MermaidNodeShape::Parallelogram,
                MermaidNodeShape::ParallelogramAlt,
                MermaidNodeShape::Trapezoid,
                MermaidNodeShape::TrapezoidAlt,
                MermaidNodeShape::Asymmetric,
            ] {
                assert!(shapes.contains(&expected));
            }
            let styles: Vec<MermaidEdgeStyle> = fc
                .get_edges()
                .iter()
                .map(|event_ref: &MermaidFlowEdge| event_ref.get_style())
                .collect();
            for expected in [
                MermaidEdgeStyle::Solid,
                MermaidEdgeStyle::Dashed,
                MermaidEdgeStyle::Thick,
                MermaidEdgeStyle::Plain,
                MermaidEdgeStyle::DashedPlain,
                MermaidEdgeStyle::ThickPlain,
                MermaidEdgeStyle::Bidir,
                MermaidEdgeStyle::CircleEnd,
                MermaidEdgeStyle::CrossEnd,
                MermaidEdgeStyle::CircleBoth,
                MermaidEdgeStyle::CrossBoth,
            ] {
                assert!(styles.contains(&expected));
            }
            let node_a: &MermaidFlowNode = fc
                .get_nodes()
                .iter()
                .find(|node_entry: &&MermaidFlowNode| node_entry.get_id() == "A")
                .unwrap();
            assert_eq!(node_a.try_get_fill().as_deref(), Some("#7c4dff"));
            assert_eq!(
                node_a.try_get_click_url().as_deref(),
                Some("https://example.com")
            );
            let node_e: &MermaidFlowNode = fc
                .get_nodes()
                .iter()
                .find(|normal_vec: &&MermaidFlowNode| normal_vec.get_id() == "E")
                .unwrap();
            assert_eq!(node_e.try_get_fill().as_deref(), Some("#282c34"));
        }
        other => panic!("expected Flowchart, got {other:?}"),
    }
    let seq_src: &str = "sequenceDiagram\nautonumber\nactor U as User\nparticipant API as Gateway\nparticipant DB as Postgres\nU->>+API: POST /login\nNote left of U: Credentials\nalt valid\n  API-->>DB: Query user\n  activate DB\n  DB-)API: Async ack\n  deactivate DB\n  API--xU: Expired\nelse retry\n  loop 3x\n    API->DB: Ping\n  end\nend\nNote over API,DB: Shared audit\npar notify\n  API->>U: Email\nand metrics\n  API->>DB: Record\nend\nopt extra\n  API--)-U: Done\nend\n";
    let seq_diag: MermaidDiagram = parse_mermaid_diagram(seq_src);
    match &seq_diag {
        MermaidDiagram::Sequence(seq) => {
            assert!(seq.get_autonumber());
            assert_eq!(seq.get_participants().len(), 3);
            assert!(seq.get_actor_flags()[0]);
            assert!(!seq.get_activations().is_empty());
            assert!(seq.get_blocks().len() >= 4);
            assert!(
                seq.get_messages()
                    .iter()
                    .any(
                        |metric_val: &MermaidSequenceMessage| metric_val.get_is_note()
                            && metric_val.get_note_placement() == MermaidSeqNotePlacement::LeftOf
                    )
            );
            assert!(
                seq.get_messages()
                    .iter()
                    .any(|mid_val: &MermaidSequenceMessage| mid_val.get_is_note()
                        && mid_val.get_note_placement() == MermaidSeqNotePlacement::Over)
            );
        }
        other => panic!("expected Sequence, got {other:?}"),
    }
    let state_src: &str = "stateDiagram-v2\n[*] --> Active\nstate fork_state <<fork>>\nstate Active {\n  [*] --> Running\n  Running --> Paused: pause\n}\nnote right of Active: Heartbeat live\nActive --> fork_state\nfork_state --> [*]\n";
    let state_diag: MermaidDiagram = parse_mermaid_diagram(state_src);
    assert!(
        matches!(state_diag, MermaidDiagram::State(ref fc) if !fc.get_subgraphs().is_empty() && fc.get_nodes().iter().any(|item_count_primary: &MermaidFlowNode| item_count_primary.get_shape() == MermaidNodeShape::ForkJoin) && fc.get_nodes().iter().any(|item_count_secondary: &MermaidFlowNode| item_count_secondary.get_shape() == MermaidNodeShape::Note))
    );
    let class_src: &str = "classDiagram\nclass Renderer {\n  <<interface>>\n  +render(frame)\n  -flush()\n}\nclass GpuRenderer {\n  #device\n  ~queue\n}\nRenderer <|.. GpuRenderer : implements\nGpuRenderer *-- CommandPool : owns\nGpuRenderer o-- Atlas : caches\n";
    let class_diag: MermaidDiagram = parse_mermaid_diagram(class_src);
    match &class_diag {
        MermaidDiagram::Class(cls) => {
            assert!(cls.get_classes().len() >= 3);
            assert_eq!(cls.get_classes()[0].get_stereotype(), "<<interface>>");
            assert_eq!(cls.get_relations().len(), 3);
            assert_eq!(
                cls.get_relations()[0].get_rel_kind(),
                MermaidClassRelKind::Realization
            );
            assert_eq!(
                cls.get_relations()[1].get_rel_kind(),
                MermaidClassRelKind::Composition
            );
            assert_eq!(
                cls.get_relations()[2].get_rel_kind(),
                MermaidClassRelKind::Aggregation
            );
        }
        other => panic!("expected Class, got {other:?}"),
    }
    let er_src: &str = "erDiagram\nUSER ||--o{ ORDER : places\nORDER }|..|{ LINE_ITEM : contains\nUSER {\n  uuid id PK\n  string email UK\n}\nORDER {\n  uuid id PK\n  uuid user_id FK\n}\n";
    let er_diag: MermaidDiagram = parse_mermaid_diagram(er_src);
    match &er_diag {
        MermaidDiagram::Er(er) => {
            assert!(er.get_entities().len() >= 3);
            assert_eq!(er.get_relations().len(), 2);
            assert!(!er.get_relations()[0].get_dashed());
            assert!(er.get_relations()[1].get_dashed());
        }
        other => panic!("expected Er, got {other:?}"),
    }
    let pie_diag: MermaidDiagram =
        parse_mermaid_diagram("pie title Traffic\n\"Native\" : 65\n\"WASM\" : 25\n\"TUI\" : 10\n");
    assert!(
        matches!(pie_diag, MermaidDiagram::Pie(ref palette_val) if palette_val.get_slices().len() == 3)
    );
    let gantt_diag: MermaidDiagram = parse_mermaid_diagram(
        "gantt\ntitle Release Plan\nsection Core\nParser :done, p1, 0, 3d\nRelease :milestone, m1, 3, 1d\n",
    );
    assert!(
        matches!(gantt_diag, MermaidDiagram::Gantt(ref green_val) if green_val.get_tasks().iter().any(|token_val: &MermaidGanttTask| token_val.get_status() == MermaidGanttStatus::Milestone))
    );
    let timeline_diag: MermaidDiagram = parse_mermaid_diagram(
        "timeline\ntitle Roadmap\nsection 2026\nQ1 : Layout : Shaper\nQ2 : Docs : Mermaid\n",
    );
    assert!(
        matches!(timeline_diag, MermaidDiagram::Timeline(ref target_val) if target_val.get_events().len() == 2)
    );
    let mindmap_diag: MermaidDiagram = parse_mermaid_diagram(
        "mindmap\n  root((euv))\n    Core\n      Layout\n      Signals\n    Docs\n      Mermaid\n",
    );
    assert!(
        matches!(mindmap_diag, MermaidDiagram::Mindmap(ref match_entry) if match_entry.get_nodes().len() == 6)
    );
    let xy_diag: MermaidDiagram = parse_mermaid_diagram(
        "xychart-beta\ntitle Frame Time\nx-axis [Q1, Q2, Q3, Q4]\ny-axis \"ms\" 0 --> 20\nbar [12, 9, 6, 4]\nline [11, 8, 5, 3]\n",
    );
    assert!(
        matches!(xy_diag, MermaidDiagram::XyChart(ref xy) if xy.get_series().len() == 2 && xy.get_x_labels().len() == 4)
    );
    let git_diag: MermaidDiagram = parse_mermaid_diagram(
        "gitGraph\ncommit id: \"init\"\nbranch feat\ncheckout feat\ncommit id: \"docs\" tag: \"v1\"\ncheckout main\nmerge feat\n",
    );
    assert!(
        matches!(git_diag, MermaidDiagram::GitGraph(ref geometry_val) if geometry_val.get_branches().len() >= 2 && geometry_val.get_commits().len() >= 3)
    );
    let all_diagrams: Vec<MermaidDiagram> = vec![
        fc_diag,
        seq_diag,
        state_diag,
        class_diag,
        er_diag,
        pie_diag,
        gantt_diag,
        timeline_diag,
        mindmap_diag,
        xy_diag,
        git_diag,
    ];
    for diag in all_diagrams.iter() {
        let sz: Size = EuvMermaid::measure(diag);
        assert!(sz.get_width() > 60.0 && sz.get_width().is_finite());
        assert!(sz.get_height() > 60.0 && sz.get_height().is_finite());
        let mut dl_light: DisplayList = DisplayList::default();
        EuvMermaid::draw(
            diag,
            Rect::new(0.0, 0.0, sz.get_width(), sz.get_height()),
            &mut dl_light,
            tokens_light,
        );
        assert!(dl_light.get_commands().len() >= 6);
        let mut dl_dark: DisplayList = DisplayList::default();
        EuvMermaid::draw(
            diag,
            Rect::new(0.0, 0.0, sz.get_width(), sz.get_height()),
            &mut dl_dark,
            tokens_dark,
        );
        assert!(dl_dark.get_commands().len() >= 6);
    }
}

#[test]
fn markdown_complete_syntax_code_meta_indented_echart_and_tables_render() {
    ReactiveRuntime::reset();
    let (lang, title, hl): (String, Option<String>, Vec<usize>) =
        parse_code_fence_info("rust title=\"main.rs\" {1,3-5}");
    assert_eq!(lang, "rust");
    assert_eq!(title.as_deref(), Some("main.rs"));
    assert_eq!(hl, vec![1, 3, 4, 5]);
    assert_eq!(
        EuvMarkdown::heading_slug("Hello, World! 2026"),
        "hello-world-2026"
    );
    let echart_opt: EuvChartOption = parse_markdown_echart_option(
        "{\"type\":\"bar\",\"title\":\"FPS\",\"labels\":[\"A\",\"B\"],\"series\":[{\"name\":\"Native\",\"data\":[120,144]}]}",
    );
    assert!(echart_opt.title.is_some());
    assert!(!echart_opt.get_x_axes().is_empty());
    assert!(!echart_opt.get_series().is_empty());
    let md_src: &str = "# Full Markdown Suite\n\nCheck https://devhub.vip and ==mark== ^2^ ~0~ <kbd>Cmd+K</kbd> $E=mc^2$ [^fn1] :rocket:.\n\n> [!NOTE]\n> Primary note callout.\n\n> [!TIP]\n> Helpful tip.\n\n> [!IMPORTANT]\n> Key invariant.\n\n> [!WARNING]\n> Watch bounds.\n\n> [!CAUTION]\n> Destructive action.\n\n> Outer quote\n> > Nested quote\n\nTerm\n: Definition body\n\n| **Name** | `Expr` | Score |\n| :--- | :---: | ---: |\n| A \\| B | **ok** | 99 |\n\n```rust filename=\"lib.rs\" {1,2}\nfn alpha() {}\nfn beta() {}\n```\n\n    let indented_code: i32 = 7;\n\n```echart\ntype: line\ntitle: Trend\nlabels: [M1, M2, M3]\nseries: Throughput = [42, 68, 95]\n```\n\n<details open>\n<summary>Expanded Details</summary>\nHidden body line\n</details>\n\n::: details Collapsed Block\nInside container\n:::\n\n$$\n\\sum_{i=1}^{n} x_i\n$$\n\n[^fn1]: Footnote detail.\n";
    let blocks: Vec<EuvMarkdownBlock> = parse_markdown_blocks(md_src);
    assert!(
        blocks
            .iter()
            .any(|blue_val_primary: &EuvMarkdownBlock| matches!(
                blue_val_primary,
                EuvMarkdownBlock::CodeBlock {
                    language,
                    title: Some(token_val),
                    highlight_lines,
                    ..
                } if language == "rust" && token_val == "lib.rs" && *highlight_lines == vec![1, 2]
            ))
    );
    assert!(
        blocks
            .iter()
            .any(|blue_val_secondary: &EuvMarkdownBlock| matches!(
                blue_val_secondary,
                EuvMarkdownBlock::CodeBlock { code, .. } if code.contains("indented_code")
            ))
    );
    assert!(
        blocks
            .iter()
            .any(|blue_val_next: &EuvMarkdownBlock| matches!(
                blue_val_next,
                EuvMarkdownBlock::EChart { source } if source.contains("Throughput")
            ))
    );
    assert!(blocks.iter().any(|blue_val_alt: &EuvMarkdownBlock| matches!(
        blue_val_alt,
        EuvMarkdownBlock::Table { rows, .. } if rows.first().and_then(|text_value: &Vec<String>| text_value.first()).map(|label_str: &String| label_str.as_str()) == Some("A | B")
    )));
    assert!(blocks.iter().any(|blue_val_inner: &EuvMarkdownBlock| matches!(
        blue_val_inner,
        EuvMarkdownBlock::Details { open: true, summary, .. } if summary == "Expanded Details"
    )));
    assert!(blocks.iter().any(|blue_val_local: &EuvMarkdownBlock| matches!(
        blue_val_local,
        EuvMarkdownBlock::Details { open: false, summary, .. } if summary == "Collapsed Block"
    )));
    let inlines: Vec<EuvMarkdownInline> =
        EuvMarkdown::parse_inlines("Visit https://devhub.vip and <kbd>Esc</kbd> ==hi==");
    assert!(inlines.iter().any(|seg: &EuvMarkdownInline| matches!(
        seg,
        EuvMarkdownInline::Link { url, .. } if url == "https://devhub.vip"
    )));
    assert!(inlines.iter().any(|seg: &EuvMarkdownInline| matches!(
        seg,
        EuvMarkdownInline::Kbd(entry_index) if entry_index == "Esc"
    )));
    assert!(inlines.iter().any(|seg: &EuvMarkdownInline| matches!(
        seg,
        EuvMarkdownInline::Highlight(half_extent) if half_extent == "hi"
    )));
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(960, 1200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(move || {
        view! {
            EuvMarkdown {
                source: md_src.to_string()
                tokens: tokens
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 20);
}

#[test]
fn euv_table_and_markdown_table_support_fullscreen_2d_scroll_and_zero_ellipsis() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let table_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let md_table_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let table_c: Rc<Cell<NodeId>> = Rc::clone(&table_ref);
    let md_c: Rc<Cell<NodeId>> = Rc::clone(&md_table_ref);
    let _: NodeId = app.mount(move || {
        let headers: Vec<String> = vec![
            "Architecture Module".to_string(),
            "Layout Strategy".to_string(),
            "Throughput Budget".to_string(),
            "Zero Ellipsis Policy".to_string(),
            "Platform Coverage".to_string(),
        ];
        let mut rows: Vec<Vec<String>> = Vec::with_capacity(18);
        for idx in 0..18 {
            rows.push(vec![
                format!("Deterministic Subtree Cache Module {idx}"),
                format!("Surgical Partial Damage Pipeline Stage {idx}"),
                format!("240Hz Native Frame Budget Target {idx}"),
                format!("Unclipped Complete Cell Content String {idx}"),
                format!("Web Android iOS macOS Windows Linux Row {idx}"),
            ]);
        }
        let table_node: NodeId = EuvTable::new(headers.clone(), rows.clone(), tokens).mount();
        let md_headers: Vec<String> = vec![
            "**Component**".to_string(),
            "`Pipeline`".to_string(),
            "Verification Policy".to_string(),
            "Unclipped Description".to_string(),
            "Supported Targets".to_string(),
        ];
        let mut md_rows: Vec<Vec<String>> = Vec::with_capacity(18);
        for idx in 0..18 {
            md_rows.push(vec![
                format!("**EuvMarkdownTable** Entry {idx}"),
                format!("`scroll_chain_v2_{idx}`"),
                format!("Complete Unclipped Cell Text Value {idx}"),
                format!("Dynamic column width without any ellipsis truncation {idx}"),
                format!("Desktop Mobile Web HarmonyOS Wearable {idx}"),
            ]);
        }
        let md_node: NodeId =
            EuvMarkdownTable::new(md_headers, vec![EuvMarkdownAlign::Left; 5], md_rows, tokens)
                .mount();
        table_c.set(table_node);
        md_c.set(md_node);
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(390.0))
            Height::Size(Length::Number(640.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            scroll {
                style: scroll_style
                { table_node }
                { md_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn assert_table_cells_zero_ellipsis(
        alpha_val: &App,
        table_root: NodeId,
        expected_cell_prefix: &str,
    ) {
        let (cell_count, ellipsis_count): (usize, usize) = alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut scroll_id_opt: Option<NodeId> = None;
                for cid in tree.children_iter(table_root) {
                    if let Some(cn) = tree.get_node(cid)
                        && matches!(cn.get_kind(), NodeKind::ScrollView)
                    {
                        scroll_id_opt = Some(cid);
                        break;
                    }
                }
                let scroll_id: NodeId = scroll_id_opt.expect("table must contain body ScrollView");
                let mut stack: Vec<NodeId> = vec![scroll_id];
                let mut cells: usize = 0;
                let mut ellipsized: usize = 0;
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if let NodeKind::Text(blend_factor) = node.get_kind() {
                            if blend_factor.contains(expected_cell_prefix) {
                                cells += 1;
                            }
                            if node.style_ref().get_text().get_overflow() == TextOverflow::Ellipsis
                            {
                                ellipsized += 1;
                            }
                        }
                        stack.extend(tree.children_iter(nid));
                    }
                }
                (cells, ellipsized)
            },
            (0, 0),
        );
        assert!(cell_count >= 18);
        assert_eq!(ellipsis_count, 0);
    }
    fn find_table_body_scroll(alpha_val: &App, table_root: NodeId) -> (NodeId, Rect) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                for cid in tree.children_iter(table_root) {
                    if let Some(cn) = tree.get_node(cid)
                        && matches!(cn.get_kind(), NodeKind::ScrollView)
                    {
                        let rect_bounds: Rect = tree.node_screen_bounds(cid).unwrap_or_default();
                        return (cid, rect_bounds);
                    }
                }
                (NodeId::default(), Rect::default())
            },
            (NodeId::default(), Rect::default()),
        )
    }
    fn scroll_offset_of(alpha_val: &App, nid: NodeId) -> Point {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(nid)
                    .map(|scene_node: &SceneNode| scene_node.get_layout_box().get_scroll_offset())
                    .unwrap_or_default()
            },
            Point::default(),
        )
    }
    let table_id: NodeId = table_ref.get();
    let md_id: NodeId = md_table_ref.get();
    assert_table_cells_zero_ellipsis(&app, table_id, "Deterministic Subtree Cache Module");
    assert_table_cells_zero_ellipsis(&app, md_id, "Complete Unclipped Cell Text Value");
    let (inline_scroll, inline_rect): (NodeId, Rect) = find_table_body_scroll(&app, table_id);
    assert!(inline_rect.get_width() > 200.0 && inline_rect.get_height() > 100.0);
    let inline_center: Point = Point::new(
        inline_rect.get_x() + inline_rect.get_width() * 0.5,
        inline_rect.get_y() + inline_rect.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(inline_center.get_x(), inline_center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(140.0, 0.0)));
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let inline_off: Point = scroll_offset_of(&app, inline_scroll);
    assert!(inline_off.get_x() > 40.0);
    assert!(inline_off.get_y() > 40.0);
    for table_idx in 0..2 {
        let fs_btn: Point = find_a11y_button_center(&app, "Fullscreen", table_idx)
            .expect("table toolbar must expose visible Fullscreen button");
        click_point_in_ui(&mut app, fs_btn);
        assert!(is_fullscreen_active());
        assert_eq!(EuvOverlayStack::active_count(), 1);
        for _ in 0..16_usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        let (portal_rect, fs_scroll_opt, fs_ellipsis): (
            Option<Rect>,
            Option<(NodeId, Rect)>,
            usize,
        ) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut p_rect: Option<Rect> = None;
                let mut fs_sv: Option<(NodeId, Rect)> = None;
                let mut ellip: usize = 0;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    if matches!(item_count.get_kind(), NodeKind::Portal)
                        && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                        && item_count.style_ref().get_layout().get_display() == Display::Flex
                    {
                        let pid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                        p_rect = tree.node_screen_bounds(pid);
                        let mut stack: Vec<NodeId> = vec![pid];
                        while let Some(cur) = stack.pop() {
                            if let Some(cn) = tree.get_node(cur) {
                                if matches!(cn.get_kind(), NodeKind::ScrollView) {
                                    if let Some(sb) = tree.node_screen_bounds(cur) {
                                        fs_sv = Some((cur, sb));
                                    }
                                    let mut sv_stack: Vec<NodeId> = tree.children_vec(cur);
                                    while let Some(sn) = sv_stack.pop() {
                                        if let Some(tn) = tree.get_node(sn) {
                                            if matches!(tn.get_kind(), NodeKind::Text(_))
                                                && tn.style_ref().get_text().get_overflow()
                                                    == TextOverflow::Ellipsis
                                            {
                                                ellip += 1;
                                            }
                                            sv_stack.extend(tree.children_iter(sn));
                                        }
                                    }
                                }
                                stack.extend(tree.children_iter(cur));
                            }
                        }
                    }
                }
                (p_rect, fs_sv, ellip)
            },
            (None, None, 0),
        );
        let pr: Rect = portal_rect.expect("fullscreen table portal must fill viewport");
        assert!((pr.get_width() - 390.0).abs() <= 0.5);
        assert!((pr.get_height() - 640.0).abs() <= 0.5);
        assert_eq!(fs_ellipsis, 0);
        let (fs_sv_id, fs_sv_rect): (NodeId, Rect) =
            fs_scroll_opt.expect("fullscreen table modal must contain 2D ScrollView");
        let fs_pt: Point = Point::new(
            fs_sv_rect.get_x() + fs_sv_rect.get_width() * 0.5,
            fs_sv_rect.get_y() + fs_sv_rect.get_height() * 0.5,
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(fs_pt.get_x(), fs_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(160.0, 0.0)));
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 160.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let fs_off: Point = scroll_offset_of(&app, fs_sv_id);
        assert!(fs_off.get_x() > 40.0);
        assert!(fs_off.get_y() > 40.0);
        let close_btn: Point = find_a11y_button_center(&app, "Close", 0)
            .expect("fullscreen table modal must expose Close button");
        click_point_in_ui(&mut app, close_btn);
        assert!(!is_fullscreen_active());
        assert_eq!(EuvOverlayStack::active_count(), 0);
        for _ in 0..16_usize {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
    }
}

#[test]
fn navigation_menu_active_highlight_uniform_spacing_and_sonner_no_double_gap() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let palette: ThemePalette = tokens.get_palette();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 640).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let active_sig: Signal<Option<usize>> = Signal::new(None);
    let messages_sig: Signal<Vec<(String, String)>> = Signal::new(Vec::new());
    let nav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let below_nav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let above_sonner_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sonner_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let below_sonner_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_c: Rc<Cell<NodeId>> = Rc::clone(&nav_ref);
    let bnav_c: Rc<Cell<NodeId>> = Rc::clone(&below_nav_ref);
    let ason_c: Rc<Cell<NodeId>> = Rc::clone(&above_sonner_ref);
    let son_c: Rc<Cell<NodeId>> = Rc::clone(&sonner_ref);
    let bson_c: Rc<Cell<NodeId>> = Rc::clone(&below_sonner_ref);
    let _: NodeId = app.mount(move || {
        let nav_node: NodeId = EuvNavigationMenu::new(
            vec![
                (
                    "Architecture".to_string(),
                    "Arena signals + scene graph.".to_string(),
                ),
                (
                    "3D Engine".to_string(),
                    "PBR + BVH ray tracing.".to_string(),
                ),
            ],
            active_sig,
            tokens,
        )
        .mount();
        let sonner_node: NodeId = EuvSonner::new(messages_sig, tokens).mount();
        let mut below_nav: NodeId = NodeId::default();
        let mut above_sonner: NodeId = NodeId::default();
        let mut below_sonner: NodeId = NodeId::default();
        let column_seventh_style: Style = style! {
            Width::Size(Length::Number(480.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let view_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(32.0))
        };
        let view_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(24.0))
        };
        let root: NodeId = view! {
            column {
                style: column_seventh_style
                { nav_node }
                view {
                    node_ref: below_nav
                    style: view_style
                    text { "Below Nav" }
                }
                view {
                    node_ref: above_sonner
                    style: view_secondary_style
                    text { "Above Sonner" }
                }
                { sonner_node }
                view {
                    node_ref: below_sonner
                    style: view_secondary_style
                    text { "Below Sonner" }
                }
            }
        };
        nav_c.set(nav_node);
        bnav_c.set(below_nav);
        ason_c.set(above_sonner);
        son_c.set(sonner_node);
        bson_c.set(below_sonner);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn bounds_of(alpha_val: &App, nid: NodeId) -> Rect {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| tree.node_screen_bounds(nid).unwrap_or_default(),
            Rect::default(),
        )
    }
    let nav_b0: Rect = bounds_of(&app, nav_ref.get());
    let below_b0: Rect = bounds_of(&app, below_nav_ref.get());
    assert!(((below_b0.get_y() - nav_b0.bottom()) - SPACE_MD).abs() <= 0.5);
    let sonner_disp0: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(sonner_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(sonner_disp0, Display::None);
    let as_b0: Rect = bounds_of(&app, above_sonner_ref.get());
    let bs_b0: Rect = bounds_of(&app, below_sonner_ref.get());
    assert!(((bs_b0.get_y() - as_b0.bottom()) - SPACE_MD).abs() <= 0.5);
    let arch_pt: Point =
        find_a11y_button_center(&app, "Architecture", 0).expect("Architecture tab must be visible");
    click_point_in_ui(&mut app, arch_pt);
    assert_eq!(active_sig.get_untracked(), Some(0));
    let (tab_row_b, _panel_b, active_bg, active_checked, inactive_bg, inactive_checked): (
        Rect,
        Rect,
        Option<Color>,
        Option<bool>,
        Option<Color>,
        Option<bool>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let nav_kids: Vec<NodeId> = tree.children_vec(nav_ref.get());
            let row_id: NodeId = nav_kids[0];
            let panel_id: NodeId = nav_kids[1];
            let row_kids: Vec<NodeId> = tree.children_vec(row_id);
            let t0: &SceneNode = tree.get_node(row_kids[0]).unwrap();
            let t1: &SceneNode = tree.get_node(row_kids[1]).unwrap();
            (
                tree.node_screen_bounds(row_id).unwrap_or_default(),
                tree.node_screen_bounds(panel_id).unwrap_or_default(),
                t0.style_ref().get_paint().background_color(),
                t0.a11y_props()
                    .and_then(|alpha_val: A11yProps| alpha_val.checked_state()),
                t1.style_ref().get_paint().background_color(),
                t1.a11y_props()
                    .and_then(|first_val: A11yProps| first_val.checked_state()),
            )
        },
        (Rect::default(), Rect::default(), None, None, None, None),
    );
    assert_eq!(active_bg, Some(palette.get_primary()));
    assert_eq!(active_checked, Some(true));
    assert_eq!(inactive_bg, Some(palette.get_muted()));
    assert_eq!(inactive_checked, Some(false));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let settled_panel_b: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            let nav_kids: Vec<NodeId> = tree.children_vec(nav_ref.get());
            tree.node_screen_bounds(nav_kids[1]).unwrap_or_default()
        },
        Rect::default(),
    );
    let below_b1: Rect = bounds_of(&app, below_nav_ref.get());
    assert!(
        (below_b1.get_y() - below_b0.get_y()).abs() <= 0.5,
        "floating EuvNavigationMenu portal must not displace sibling below_nav: before={} after={}",
        below_b0.get_y(),
        below_b1.get_y()
    );
    assert!(
        settled_panel_b.get_y() >= tab_row_b.bottom() - 0.5,
        "floating EuvNavigationMenu portal must anchor below trigger row: panel={} tab_bottom={}",
        settled_panel_b.get_y(),
        tab_row_b.bottom()
    );
    let _: bool = messages_sig.set_if_changed(vec![(
        "Saved".to_string(),
        "Saved successfully".to_string(),
    )]);
    let _: FrameStats = app.step_frame().unwrap();
    let sonner_disp1: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(sonner_ref.get())
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(sonner_disp1, Display::Flex);
    let _: bool = messages_sig.set_if_changed(Vec::new());
    let _: FrameStats = app.step_frame().unwrap();
    let as_b2: Rect = bounds_of(&app, above_sonner_ref.get());
    let bs_b2: Rect = bounds_of(&app, below_sonner_ref.get());
    assert!(((bs_b2.get_y() - as_b2.bottom()) - SPACE_MD).abs() <= 0.5);
}

#[test]
fn app_shell_topbar_reacts_to_theme_mode_and_design_scheme_switches() {
    for use_explicit_theme in [true, false] {
        ReactiveRuntime::reset();
        let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Dark);
        let init_tokens: ThemeTokens = theme_state.current_tokens();
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(390, 844).set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let action_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let action_btn_c: Rc<Cell<NodeId>> = Rc::clone(&action_btn_ref);
        let ts_mount: UiThemeState = theme_state.clone();
        let _: NodeId = app.mount(move || {
            provide_theme(ts_mount.clone());
            let btn_style = move || -> Style {
                let tok: ThemeTokens = use_live_tokens(init_tokens);
                let pal: ThemePalette = tok.get_palette();
                let geo: ThemeGeometry = tok.get_geometry();
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Number(28.0))
                    Height::Size(Length::Number(28.0))
                    Paint::Background(pal.get_background())
                    Paint::Border(Border::new(geo.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geo.get_radius_md()))
                }
            };
            let mut action_id: NodeId = NodeId::default();
            let mob_actions: NodeId = view! {
                row {
                    node_ref: action_id
                    bind_style: btn_style
                    role: A11yRole::Button
                    a11y_label: "ThemeAction".to_string()
                }
            };
            action_btn_c.set(action_id);
            let sidebar: NodeId = view! { column { text { "Sidebar" } } };
            let content: NodeId = view! { column { text { "Body" } } };
            let mut shell: EuvAppShell =
                EuvAppShell::new("Acme".to_string(), sidebar, content, init_tokens)
                    .mobile_header_actions(mob_actions)
                    .show_fps(true);
            if use_explicit_theme {
                shell = shell.theme(ts_mount);
            }
            shell.mount()
        });
        let _: FrameStats = app.step_frame().unwrap();
        fn read_topbar_colors(
            alpha_val: &App,
            action_id: NodeId,
        ) -> (Option<Color>, Option<Color>, Color, Option<Color>, Color) {
            alpha_val.get_scene().with_read(
                |tree: &SceneTree| {
                    let mut bar_bg: Option<Color> = None;
                    let mut div_bg: Option<Color> = None;
                    let mut title_fg: Color = Color::rgba(0, 0, 0, 0);
                    for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                        if !item_count.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                        if item_count.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                            && item_count.style_ref().get_layout().get_display() == Display::Flex
                            && tree.child_count(nid) == 2
                        {
                            let kids: Vec<NodeId> = tree.children_vec(nid);
                            let c0: NodeId = kids[0];
                            let c1: NodeId = kids[1];
                            if let Some(bar_n) = tree.get_node(c0) {
                                bar_bg = bar_n.style_ref().get_paint().background_color();
                            }
                            if let Some(div_n) = tree.get_node(c1) {
                                div_bg = div_n.style_ref().get_paint().background_color();
                            }
                            let mut stack: Vec<NodeId> = vec![c0];
                            while let Some(cur) = stack.pop() {
                                if let Some(tn) = tree.get_node(cur) {
                                    if let NodeKind::Text(blend_factor) = tn.get_kind()
                                        && blend_factor.as_str() == "Acme"
                                    {
                                        title_fg = tn.style_ref().get_text().get_color();
                                        break;
                                    }
                                    stack.extend(tree.children_iter(cur));
                                }
                            }
                            break;
                        }
                    }
                    let act_n: &SceneNode = tree.get_node(action_id).unwrap();
                    let act_bg: Option<Color> = act_n.style_ref().get_paint().background_color();
                    let act_border: Color = act_n.style_ref().get_paint().get_border().get_color();
                    (bar_bg, div_bg, title_fg, act_bg, act_border)
                },
                (
                    None,
                    None,
                    Color::rgba(0, 0, 0, 0),
                    None,
                    Color::rgba(0, 0, 0, 0),
                ),
            )
        }
        let targets: [(DesignScheme, ThemeMode); 4] = [
            (DesignScheme::Shadcn, ThemeMode::Dark),
            (DesignScheme::Stripe, ThemeMode::Dark),
            (DesignScheme::Stripe, ThemeMode::Light),
            (DesignScheme::Material, ThemeMode::Light),
        ];
        for (scheme, mode) in targets.into_iter() {
            theme_state.select_scheme(scheme);
            let _: bool = theme_state.get_mode().set_if_changed(mode);
            let _: FrameStats = app.step_frame().unwrap();
            let expected: ThemePalette = ThemeTokens::resolve(scheme, mode).get_palette();
            let (bar_bg, div_bg, title_fg, act_bg, act_border): (
                Option<Color>,
                Option<Color>,
                Color,
                Option<Color>,
                Color,
            ) = read_topbar_colors(&app, action_btn_ref.get());
            assert_eq!(bar_bg, Some(expected.get_card()));
            assert_eq!(div_bg, Some(expected.get_border()));
            assert_eq!(title_fg, expected.get_foreground());
            assert_eq!(act_bg, Some(expected.get_background()));
            assert_eq!(act_border, expected.get_border());
        }
    }
}

#[test]
fn app_shell_twitter_style_auto_hide_chrome_on_scroll_and_restore() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
            EuvNavItem::new("/cases".to_string(), "Cases".to_string()),
            EuvNavItem::new("/stress".to_string(), "Stress".to_string()),
            EuvNavItem::new("/lab".to_string(), "Lab".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let column_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2400.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let body: NodeId = view! {
            column {
                style: column_sixth_style
                text { "Scrollable Feed Top" }
            }
        };
        EuvAppShell::new("Feed".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn read_chrome_and_viewport(
        alpha_val: &App,
    ) -> (Display, PointerEvents, Display, PointerEvents, f32, f32) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found_top: bool = false;
                let mut top_disp: Display = Display::None;
                let mut top_pe: PointerEvents = PointerEvents::None;
                let mut bot_disp: Display = Display::None;
                let mut bot_pe: PointerEvents = PointerEvents::None;
                let mut main_h: f32 = 0.0;
                let mut feed_top_y: f32 = f32::NAN;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    let lay: LayoutStyle = item_count.style_ref().get_layout();
                    let paint: PaintStyle = item_count.style_ref().get_paint();
                    if !found_top
                        && lay.get_z_index() == Z_INDEX_CHROME
                        && tree.child_count(nid) == 2
                    {
                        found_top = true;
                        top_disp = lay.get_display();
                        top_pe = paint.get_pointer_events();
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME && lay.get_position() == Position::Fixed
                    {
                        bot_disp = lay.get_display();
                        bot_pe = paint.get_pointer_events();
                    }
                    if matches!(item_count.get_kind(), NodeKind::ScrollView)
                        && lay.get_z_index() != Z_INDEX_CHROME
                    {
                        let height_val: f32 = item_count.get_layout_box().get_bounds().get_height();
                        if height_val > main_h {
                            main_h = height_val;
                        }
                    }
                    if matches!(item_count.get_kind(), NodeKind::Text(t) if t == "Scrollable Feed Top")
                        && let Some(bounds) = tree.node_screen_bounds(nid)
                    {
                        feed_top_y = bounds.get_y();
                    }
                }
                (top_disp, top_pe, bot_disp, bot_pe, main_h, feed_top_y)
            },
            (
                Display::None,
                PointerEvents::None,
                Display::None,
                PointerEvents::None,
                0.0,
                f32::NAN,
            ),
        )
    }
    let (td0, tp0, bd0, bp0, h0, y0): (Display, PointerEvents, Display, PointerEvents, f32, f32) =
        read_chrome_and_viewport(&app);
    assert_eq!(td0, Display::Flex);
    assert_eq!(tp0, PointerEvents::Auto);
    assert_eq!(bd0, Display::Flex);
    assert_eq!(bp0, PointerEvents::Auto);
    assert!((h0 - 844.0).abs() <= 1.0);
    assert!(y0 >= MOBILE_HEADER_HEIGHT + 1.0);
    assert_pill_aligned_to_tab(&app, 0, 390.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 10.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (td_j, tp_j, bd_j, bp_j, _, y_j): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(td_j, Display::Flex);
    assert_eq!(tp_j, PointerEvents::Auto);
    assert_eq!(bd_j, Display::Flex);
    assert_eq!(bp_j, PointerEvents::Auto);
    assert!((y_j - (y0 - 10.0)).abs() <= 0.5);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, tp_mid, _, bp_mid, h_expanded, y_mid): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(tp_mid, PointerEvents::None);
    assert_eq!(bp_mid, PointerEvents::None);
    assert!((h_expanded - h0).abs() <= 0.5);
    assert!((y_mid - (y_j - 140.0)).abs() <= 0.5);
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_hid, tp_hid, bd_hid, bp_hid, h_hid, y_hid): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(td_hid, Display::None);
    assert_eq!(tp_hid, PointerEvents::None);
    assert_eq!(bd_hid, Display::None);
    assert_eq!(bp_hid, PointerEvents::None);
    assert!((h_hid - h0).abs() <= 0.5);
    assert!((y_hid - y_mid).abs() <= 0.5);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -36.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_rev, tp_rev, bd_rev, bp_rev, h_rev, y_rev): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(td_rev, Display::Flex);
    assert_eq!(tp_rev, PointerEvents::Auto);
    assert_eq!(bd_rev, Display::Flex);
    assert_eq!(bp_rev, PointerEvents::Auto);
    assert!((h_rev - h0).abs() <= 0.5);
    assert!((y_rev - (y_hid + 36.0)).abs() <= 0.5);
    assert_pill_aligned_to_tab(&app, 0, 390.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_hid2, _, bd_hid2, _, _, _): (Display, PointerEvents, Display, PointerEvents, f32, f32) =
        read_chrome_and_viewport(&app);
    assert_eq!(td_hid2, Display::None);
    assert_eq!(bd_hid2, Display::None);
    let _: bool = route_sig.set_if_changed("/lab".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_rt, tp_rt, bd_rt, bp_rt, h_rt, _): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(td_rt, Display::Flex);
    assert_eq!(tp_rt, PointerEvents::Auto);
    assert_eq!(bd_rt, Display::Flex);
    assert_eq!(bp_rt, PointerEvents::Auto);
    assert!((h_rt - 844.0).abs() <= 1.0);
    assert_pill_aligned_to_tab(&app, 4, 390.0);
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -36.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_up, tp_up, bd_up, bp_up, _, _): (
        Display,
        PointerEvents,
        Display,
        PointerEvents,
        f32,
        f32,
    ) = read_chrome_and_viewport(&app);
    assert_eq!(td_up, Display::Flex);
    assert_eq!(tp_up, PointerEvents::Auto);
    assert_eq!(bd_up, Display::Flex);
    assert_eq!(bp_up, PointerEvents::Auto);
    assert_pill_aligned_to_tab(&app, 4, 390.0);
}

#[test]
fn app_shell_sidebar_overflow_scrolls_with_bottom_safe_area_clearance() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/item-0".to_string());
    let footer_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let footer_c: Rc<Cell<NodeId>> = Rc::clone(&footer_ref);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let mut nav_items: Vec<EuvNavItem> = Vec::with_capacity(28);
        for idx in 0..28_usize {
            nav_items.push(EuvNavItem::new(
                format!("/item-{idx}"),
                format!("Section {idx}"),
            ));
        }
        let sidebar: NodeId = EuvSidebarNav::new(nav_items, route_sig, tokens).mount();
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(40.0))
            Flex::AlignItems(AlignItems::Center)
        };
        let footer: NodeId = view! {
            row {
                style: row_style
                text { "Sidebar Footer End" }
            }
        };
        footer_c.set(footer);
        let body: NodeId = view! { column { text { "Main Page" } } };
        EuvAppShell::new("Euv Studio".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .sidebar_footer(footer)
            .mount()
    });
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let brand_pt: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                if matches!(item_count.get_kind(), NodeKind::Text(source_val) if source_val == "Euv Studio") {
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if let Some(blue_val) = tree.node_screen_bounds(nid)
                        && blue_val.get_width() > 1.0
                        && blue_val.get_height() > 1.0
                        && blue_val.get_y() < 120.0
                    {
                        return Point::new(
                            blue_val.get_x() + blue_val.get_width() * 0.5,
                            blue_val.get_y() + blue_val.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(80.0, 64.0)
        },
        Point::new(80.0, 64.0),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(brand_pt.get_x(), brand_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(brand_pt.get_x(), brand_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(brand_pt.get_x(), brand_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (drawer_scroll_id, drawer_max_y): (NodeId, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut fid: NodeId = NodeId::default();
            let mut max_y: f32 = 0.0;
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if !node_entry.get_alive() {
                    continue;
                }
                if matches!(node_entry.get_kind(), NodeKind::ScrollView)
                    && node_entry.style_ref().get_layout().get_display() != Display::None
                {
                    let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                    if tree
                        .get_node(footer_ref.get())
                        .and_then(SceneNode::parent_id)
                        == Some(nid)
                    {
                        fid = nid;
                        let lb: LayoutBox = node_entry.get_layout_box();
                        max_y = (lb.get_content_size().get_height()
                            - lb.get_content_bounds().get_height())
                        .max(0.0);
                        break;
                    }
                }
            }
            (fid, max_y)
        },
        (NodeId::default(), 0.0),
    );
    assert_ne!(drawer_scroll_id, NodeId::default());
    assert!(drawer_max_y > 100.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 2000.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (scrolled_y, footer_bottom): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let sy: f32 = tree
                .get_node(drawer_scroll_id)
                .map(|scene_node: &SceneNode| {
                    scene_node.get_layout_box().get_scroll_offset().get_y()
                })
                .unwrap_or(0.0);
            let frame_pixels: f32 = tree
                .node_screen_bounds(footer_ref.get())
                .map(|rect_bounds: Rect| rect_bounds.bottom())
                .unwrap_or(9999.0);
            (sy, frame_pixels)
        },
        (0.0, 9999.0),
    );
    assert!(scrolled_y > 100.0);
    assert!(
        (844.0 - 34.0 - 2.0..=844.0 - 34.0 + 0.5).contains(&footer_bottom),
        "mobile sidebar footer bottom {footer_bottom:.1} must clear bottom safe area cleanly without excess padding"
    );
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 600, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(0.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (rail_scroll_id, rail_max_y): (NodeId, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let pid: NodeId = tree
                .get_node(footer_ref.get())
                .and_then(SceneNode::parent_id)
                .unwrap_or_default();
            let my: f32 = tree
                .get_node(pid)
                .map(|target_node: &SceneNode| {
                    let lb: LayoutBox = target_node.get_layout_box();
                    (lb.get_content_size().get_height() - lb.get_content_bounds().get_height())
                        .max(0.0)
                })
                .unwrap_or(0.0);
            (pid, my)
        },
        (NodeId::default(), 0.0),
    );
    assert_ne!(rail_scroll_id, NodeId::default());
    assert!(rail_max_y > 100.0);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(100.0, 300.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 2000.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let rail_footer_bottom: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(footer_ref.get())
                .map(|clip_bounds: Rect| clip_bounds.bottom())
                .unwrap_or(9999.0)
        },
        9999.0,
    );
    assert!(
        (600.0 - 34.0 - 2.0..=600.0 - 34.0 + 0.5).contains(&rail_footer_bottom),
        "desktop sidebar footer bottom {rail_footer_bottom:.1} must clear bottom safe area cleanly without excess padding"
    );
}

#[test]
fn app_shell_brand_click_opens_sidebar_by_default_and_custom_hook_keeps_menu_button() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win.clone());
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let body: NodeId = view! { column { text { "Body" } } };
        EuvAppShell::new("Euv Studio".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (title_pt, portal_id): (Point, NodeId) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut t_pt: Point = Point::default();
            let mut p_id: NodeId = NodeId::default();
            for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                if !item_count.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                if matches!(item_count.get_kind(), NodeKind::Text(source_val) if source_val == "Euv Studio")
                    && let Some(blue_val) = tree.node_screen_bounds(nid)
                    && blue_val.get_width() > 1.0
                    && blue_val.get_y() < 60.0
                {
                    t_pt = Point::new(
                        blue_val.get_x() + blue_val.get_width() * 0.5,
                        blue_val.get_y() + blue_val.get_height() * 0.5,
                    );
                }
                if matches!(item_count.get_kind(), NodeKind::Portal)
                    && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_DRAWER
                {
                    p_id = nid;
                }
            }
            (t_pt, p_id)
        },
        (Point::default(), NodeId::default()),
    );
    assert_ne!(portal_id, NodeId::default());
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(title_pt.get_x(), title_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(title_pt.get_x(), title_pt.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(title_pt.get_x(), title_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let drawer_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(portal_id)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(drawer_disp, Display::Flex);
    let custom_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let custom_hits_c: Rc<Cell<usize>> = Rc::clone(&custom_hits);
    let mut cfg2: AppConfig = AppConfig::default();
    cfg2.set_window(win);
    let _: &mut AppConfig = cfg2.set_mode(AppMode::Headless);
    let mut app2: App = App::new(cfg2).unwrap();
    let wid2: WindowId = app2.get_window_state().get_id();
    let route2: Signal<String> = Signal::new("/".to_string());
    let _: NodeId = app2.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route2, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route2, tokens).mount();
        let body: NodeId = view! { column { text { "Body" } } };
        EuvAppShell::new("Euv Studio".to_string(), sidebar, body, tokens)
            .route(route2)
            .bottom_nav(bottom)
            .on_brand_click(move |_: &Event| {
                custom_hits_c.set(custom_hits_c.get() + 1);
            })
            .mount()
    });
    let _: FrameStats = app2.step_frame().unwrap();
    let (title_pt2, menu_pt2, portal_id2): (Point, Point, NodeId) = app2.get_scene().with_read(
        |tree: &SceneTree| {
            let mut t_pt: Point = Point::default();
            let mut m_pt: Point = Point::default();
            let mut p_id: NodeId = NodeId::default();
            for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                if !node_entry.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                if matches!(node_entry.get_kind(), NodeKind::Text(scale_val) if scale_val == "Euv Studio")
                    && let Some(byte_val) = tree.node_screen_bounds(nid)
                    && byte_val.get_width() > 1.0
                    && byte_val.get_y() < 60.0
                {
                    t_pt = Point::new(
                        byte_val.get_x() + byte_val.get_width() * 0.5,
                        byte_val.get_y() + byte_val.get_height() * 0.5,
                    );
                }
                if node_entry.a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == "Menu")
                    && let Some(bounds_val) = tree.node_screen_bounds(nid)
                    && bounds_val.get_width() > 1.0
                {
                    m_pt = Point::new(
                        bounds_val.get_x() + bounds_val.get_width() * 0.5,
                        bounds_val.get_y() + bounds_val.get_height() * 0.5,
                    );
                }
                if matches!(node_entry.get_kind(), NodeKind::Portal)
                    && node_entry.style_ref().get_layout().get_z_index() == Z_INDEX_DRAWER
                {
                    p_id = nid;
                }
            }
            (t_pt, m_pt, p_id)
        },
        (Point::default(), Point::default(), NodeId::default()),
    );
    app2.dispatch_window_event(WindowEvent::PointerMove(
        wid2,
        PointerEvent::mouse(title_pt2.get_x(), title_pt2.get_y()),
    ));
    app2.dispatch_window_event(WindowEvent::PointerDown(
        wid2,
        PointerEvent::mouse(title_pt2.get_x(), title_pt2.get_y()),
    ));
    app2.dispatch_window_event(WindowEvent::PointerUp(
        wid2,
        PointerEvent::mouse(title_pt2.get_x(), title_pt2.get_y()),
    ));
    let _: FrameStats = app2.step_frame().unwrap();
    assert_eq!(custom_hits.get(), 1);
    app2.dispatch_window_event(WindowEvent::PointerMove(
        wid2,
        PointerEvent::mouse(menu_pt2.get_x(), menu_pt2.get_y()),
    ));
    app2.dispatch_window_event(WindowEvent::PointerDown(
        wid2,
        PointerEvent::mouse(menu_pt2.get_x(), menu_pt2.get_y()),
    ));
    app2.dispatch_window_event(WindowEvent::PointerUp(
        wid2,
        PointerEvent::mouse(menu_pt2.get_x(), menu_pt2.get_y()),
    ));
    let _: FrameStats = app2.step_frame().unwrap();
    let drawer_disp2: Display = app2.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(portal_id2)
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(drawer_disp2, Display::Flex);
}

#[test]
fn app_shell_reactive_auto_hide_fps_and_swipe_signals_toggle_live() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let auto_hide_sig: Signal<bool> = Signal::new(true);
    let show_fps_sig: Signal<bool> = Signal::new(true);
    let swipe_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let column_fifth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2200.0))
        };
        let body: NodeId = view! {
            column {
                style: column_fifth_style
                text { "Scrollable Content" }
            }
        };
        EuvAppShell::new("Feed".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .swipe_routes(vec!["/".to_string(), "/docs".to_string()])
            .swipe_routes_enabled(swipe_sig)
            .show_fps_signal(show_fps_sig)
            .auto_hide_chrome_signal(auto_hide_sig)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn read_fps_disp(alpha_val: &App) -> Display {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                for item_count in tree.get_nodes().iter() {
                    if item_count.get_alive()
                        && item_count
                            .a11y_props_ref()
                            .is_some_and(|ap: &A11yProps| ap.get_label() == "Live FPS")
                    {
                        return item_count.style_ref().get_layout().get_display();
                    }
                }
                Display::None
            },
            Display::None,
        )
    }
    fn read_bot_disp(alpha_val: &App) -> Display {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                for item_count in tree.get_nodes().iter() {
                    if item_count.get_alive()
                        && item_count.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                        && item_count.style_ref().get_layout().get_position() == Position::Fixed
                        && item_count
                            .style_ref()
                            .get_layout()
                            .bottom_offset()
                            .is_some()
                    {
                        return item_count.style_ref().get_layout().get_display();
                    }
                }
                Display::None
            },
            Display::None,
        )
    }
    assert_eq!(read_fps_disp(&app), Display::Flex);
    let _: bool = show_fps_sig.set_if_changed(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_fps_disp(&app), Display::None);
    let _: bool = show_fps_sig.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_fps_disp(&app), Display::Flex);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(read_bot_disp(&app), Display::None);
    let _: bool = auto_hide_sig.set_if_changed(false);
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(read_bot_disp(&app), Display::Flex);
    let mut swipe_1: GestureEvent = GestureEvent::default();
    swipe_1
        .set_kind(GestureEventKind::SwipeLeft)
        .set_origin(Point::new(320.0, 400.0))
        .set_delta(Point::new(-140.0, 0.0))
        .set_sequence(1);
    let _: bool = app.get_context().get_gesture().set(Some(swipe_1));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(route_sig.get_untracked(), "/");
    let _: bool = swipe_sig.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let mut swipe_2: GestureEvent = GestureEvent::default();
    swipe_2
        .set_kind(GestureEventKind::SwipeLeft)
        .set_origin(Point::new(320.0, 400.0))
        .set_delta(Point::new(-140.0, 0.0))
        .set_sequence(2);
    let _: bool = app.get_context().get_gesture().set(Some(swipe_2));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(route_sig.get_untracked(), "/docs");
}

#[test]
fn router_page_switch_prewarms_and_preserves_scroll_focus_timeline_and_retained_layers() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mounts_a: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let input_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let anim_card_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ma: Rc<Cell<u32>> = Rc::clone(&mounts_a);
    let inp_c: Rc<Cell<NodeId>> = Rc::clone(&input_a_cell);
    let anim_c: Rc<Cell<NodeId>> = Rc::clone(&anim_card_cell);
    let router: EuvRouter = EuvRouter::new("/a")
        .with_default_retention(PageRetention::Freeze)
        .route("/a", "Page A", move |_: &EuvRouteMatch| {
            ma.set(ma.get().saturating_add(1));
            let mut ctx: Context = Context::current();
            let mut inp_state: InputNodeState = InputNodeState::default();
            inp_state.set_value("draft-a".to_string());
            let input_node: NodeId = ctx.input(
                inp_state,
                style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(36.0))
                },
            );
            let anim_card: NodeId = ctx.view(style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(64.0))
                Paint::Background(tokens.get_palette().get_card())
            });
            let tall_filler: NodeId = ctx.view(style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1400.0))
            });
            let col: NodeId = ctx.view(style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            });
            ctx.append_many(col, &[input_node, anim_card, tall_filler]);
            inp_c.set(input_node);
            anim_c.set(anim_card);
            col
        })
        .route("/b", "Page B", move |_: &EuvRouteMatch| {
            let column_quaternary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(800.0))
            };
            view! {
                column {
                    style: column_quaternary_style
                    text { "Page B content" }
                }
            }
        });
    let router_c: EuvRouter = router.clone();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(640, 420).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let outlet_id: NodeId = app.mount(move || {
        router_c
            .outlet(|_: &EuvRouteMatch| view! { text { "Fallback" } })
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mounts_a.get(), 1);
    assert!(router.retained_layer_prewarm_count() >= 1);
    let layer_gen_before: u64 = router
        .retained_layer("/a")
        .expect("initial /a layer should be prewarmed")
        .get_layer_generation();
    let wrapper_a: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.first_child(outlet_id).unwrap(),
        NodeId::default(),
    );
    let input_a: NodeId = input_a_cell.get();
    let anim_a: NodeId = anim_card_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(wrapper_a, Point::new(0.0, 240.0));
            tree.get_mut_focus().set_focused(Some(input_a));
            let mut transform_val: NodeTransition =
                NodeTransition::fade(anim_a, 0.2, 1.0, 1.2, false);
            transform_val.set_elapsed(0.35);
            tree.start_transition(transform_val);
        },
        (),
    );
    let prewarm_app_report: PagePrewarmReport =
        app.prewarm_page_resources("/a", wrapper_a, &["Page A"]);
    assert!(prewarm_app_report.get_layout_nodes_warmed() >= 4);
    assert!(prewarm_app_report.get_scroll_layers_preserved() >= 1);
    router.push("/b");
    for _ in 0..24 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(router.retained_layer_prewarm_count() >= 2);
    router.push("/a");
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mounts_a.get(), 1);
    assert!(router.retained_layer_reuse_count() >= 1);
    let layer_after: RetainedScrollLayer = router
        .retained_layer("/a")
        .expect("/a retained layer must remain registered");
    assert_eq!(layer_after.get_layer_generation(), layer_gen_before);
    let (scroll_y, focused_now, resumed_elapsed): (f32, Option<NodeId>, Option<f32>) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let sy: f32 = tree
                    .get_node(wrapper_a)
                    .map(|scene_node: &SceneNode| {
                        scene_node.get_layout_box().get_scroll_offset().get_y()
                    })
                    .unwrap_or(-1.0);
                let foc: Option<NodeId> = tree.get_focus().focused_node();
                let el: Option<f32> = tree
                    .get_transitions()
                    .iter()
                    .find(|blend_factor: &&NodeTransition| blend_factor.get_node() == anim_a)
                    .map(|time_step: &NodeTransition| time_step.get_elapsed());
                (sy, foc, el)
            },
            (-1.0, None, None),
        );
    assert!((scroll_y - 240.0).abs() <= 1.0);
    assert!(focused_now.is_none());
    let draft_val: String = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_a)
                .and_then(|node: &SceneNode| match node.get_kind() {
                    NodeKind::Input(st) => Some(st.get_value().to_string()),
                    _ => None,
                })
                .unwrap_or_default()
        },
        String::new(),
    );
    assert_eq!(draft_val, "draft-a");
    assert!(resumed_elapsed.is_some_and(|error_val: f32| error_val >= 0.34));
}

#[test]
fn app_shell_dual_pc_mobile_layout_breakpoints_sidebar_bottom_nav_and_safe_area() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/docs".to_string());
    let pad_sig: Signal<Edges> = Signal::new(Edges::default());
    let drawer_sig: Signal<bool> = Signal::new(false);
    let mode_sig: Signal<EuvShellLayoutMode> = Signal::new(EuvShellLayoutMode::Mobile);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let sidebar_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sidebar_c: Rc<Cell<NodeId>> = Rc::clone(&sidebar_ref);
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()).section("START"),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()).section("GUIDE"),
            EuvNavItem::new("/settings".to_string(), "Settings".to_string()).section("SYSTEM"),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        sidebar_c.set(sidebar);
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let column_tertiary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(2200.0))
        };
        let body: NodeId = view! {
            column {
                style: column_tertiary_style
                text { "Dual Layout Body" }
            }
        };
        EuvAppShell::new("Euv Studio".to_string(), sidebar, body, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .page_padding(pad_sig)
            .drawer_open(drawer_sig)
            .layout_mode(mode_sig)
            .auto_hide_chrome_on_scroll(true)
            .show_fps(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn inspect_shell_state(
        alpha_val: &App,
        sb_id: NodeId,
    ) -> (Option<Rect>, Display, PointerEvents, Display, f32, f32) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let rail_rect: Option<Rect> = tree
                    .get_node(sb_id)
                    .and_then(SceneNode::parent_id)
                    .and_then(|pid: NodeId| {
                        let pn: &SceneNode = tree.get_node(pid)?;
                        if pn.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                            && pn.style_ref().get_layout().get_display() == Display::Flex
                        {
                            tree.node_screen_bounds(pid)
                        } else {
                            None
                        }
                    });
                let mut bot_disp: Display = Display::None;
                let mut bot_pe: PointerEvents = PointerEvents::None;
                let mut drawer_disp: Display = Display::None;
                let mut top_h: f32 = 0.0;
                let mut top_pad_t: f32 = 0.0;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    let lay: LayoutStyle = item_count.style_ref().get_layout();
                    let paint: PaintStyle = item_count.style_ref().get_paint();
                    if lay.get_z_index() == Z_INDEX_CHROME && lay.get_position() == Position::Fixed
                    {
                        bot_disp = lay.get_display();
                        bot_pe = paint.get_pointer_events();
                    }
                    if matches!(item_count.get_kind(), NodeKind::Portal)
                        && lay.get_z_index() == Z_INDEX_DRAWER
                    {
                        drawer_disp = lay.get_display();
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && !matches!(item_count.get_kind(), NodeKind::ScrollView)
                        && tree.child_count(nid) == 2
                        && let Some(bar_id) = tree.first_child(nid)
                        && let Some(bar_n) = tree.get_node(bar_id)
                    {
                        top_h = tree
                            .node_screen_bounds(bar_id)
                            .map(|rect_bounds: Rect| rect_bounds.get_height())
                            .unwrap_or(0.0);
                        top_pad_t = bar_n.style_ref().get_layout().get_padding().get_top();
                    }
                }
                (rail_rect, bot_disp, bot_pe, drawer_disp, top_h, top_pad_t)
            },
            (
                None,
                Display::None,
                PointerEvents::None,
                Display::None,
                0.0,
                0.0,
            ),
        )
    }
    for (vw, vh) in [(1440_u32, 900_u32), (1024_u32, 768_u32), (960_u32, 800_u32)].into_iter() {
        app.queue_window_command(WindowCommand::SetSize(wid, vw, vh));
        app.dispatch_window_event(WindowEvent::Resized(wid, vw, vh, 1.0));
        let _: FrameStats = app.step_frame().unwrap();
        assert_eq!(mode_sig.get_untracked(), EuvShellLayoutMode::Desktop);
        let (rail_opt, bot_disp, bot_pe, drawer_disp, top_h, top_pad_t): (
            Option<Rect>,
            Display,
            PointerEvents,
            Display,
            f32,
            f32,
        ) = inspect_shell_state(&app, sidebar_ref.get());
        let rail: Rect = rail_opt.expect("permanent left sidebar must be docked on desktop");
        let expected_body_h: f32 = (vh as f32) - SHELL_DESKTOP_HEADER_HEIGHT - 1.0;
        assert!(rail.get_width() >= 220.0);
        assert!((rail.get_width() - SHELL_DESKTOP_SIDEBAR_WIDTH).abs() <= 0.5);
        assert!(rail.get_x().abs() <= 0.5);
        assert!((rail.get_height() - expected_body_h).abs() <= 1.5);
        let sidebar_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(sidebar_ref.get())
                    .map(|rect_bounds: Rect| rect_bounds.get_y())
                    .unwrap_or(0.0)
            },
            0.0,
        );
        assert!(sidebar_y >= SHELL_DESKTOP_HEADER_HEIGHT - 0.5);
        assert_eq!(bot_disp, Display::None);
        assert_eq!(bot_pe, PointerEvents::None);
        assert_eq!(drawer_disp, Display::None);
        assert!((top_h - SHELL_DESKTOP_HEADER_HEIGHT).abs() <= 0.5);
        assert!(top_pad_t.abs() <= 0.1);
        assert!((pad_sig.get_untracked().get_bottom() - SPACE_MD).abs() <= 0.5);
    }
    let _: bool = drawer_sig.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!drawer_sig.get_untracked());
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let sidebar_y_before: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(sidebar_ref.get())
                .map(|r: Rect| r.get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(700.0, 400.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 140.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (rail_after_scroll, bot_after_scroll, _, _, top_h_after_scroll, _): (
        Option<Rect>,
        Display,
        PointerEvents,
        Display,
        f32,
        f32,
    ) = inspect_shell_state(&app, sidebar_ref.get());
    let rail_full: Rect =
        rail_after_scroll.expect("pc sidebar stays visible when scrolling desktop page");
    assert!((rail_full.get_height() - (900.0 - SHELL_DESKTOP_HEADER_HEIGHT - 1.0)).abs() <= 1.5);
    assert!(
        (top_h_after_scroll - SHELL_DESKTOP_HEADER_HEIGHT).abs() <= 0.5,
        "desktop topbar must remain persistently visible on scroll, got height {top_h_after_scroll}"
    );
    let sidebar_y_after: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.node_screen_bounds(sidebar_ref.get())
                .map(|r: Rect| r.get_y())
                .unwrap_or(0.0)
        },
        0.0,
    );
    assert!((sidebar_y_after - sidebar_y_before).abs() <= 0.5);
    assert_eq!(bot_after_scroll, Display::None);
    app.queue_window_command(WindowCommand::SetSize(wid, 959, 800));
    app.dispatch_window_event(WindowEvent::Resized(wid, 959, 800, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mode_sig.get_untracked(), EuvShellLayoutMode::Mobile);
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mode_sig.get_untracked(), EuvShellLayoutMode::Mobile);
    let (mob_rail, mob_bot, mob_bot_pe, mob_drawer, mob_top_h, mob_pad_t): (
        Option<Rect>,
        Display,
        PointerEvents,
        Display,
        f32,
        f32,
    ) = inspect_shell_state(&app, sidebar_ref.get());
    assert!(mob_rail.is_none());
    assert_eq!(mob_bot, Display::Flex);
    assert_eq!(mob_bot_pe, PointerEvents::Auto);
    assert_eq!(mob_drawer, Display::None);
    assert!((mob_top_h - MOBILE_HEADER_HEIGHT).abs() <= 0.5);
    assert!(mob_pad_t.abs() <= 0.1);
    assert!(pad_sig.get_untracked().get_bottom() > 60.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, _, safe_top_h, safe_pad_t): (
        Option<Rect>,
        Display,
        PointerEvents,
        Display,
        f32,
        f32,
    ) = inspect_shell_state(&app, sidebar_ref.get());
    let expected_safe_h: f32 = 47.0 + SHELL_BRAND_TARGET_HEIGHT + SHELL_TOPBAR_SAFE_TOP_GAP * 2.0;
    assert!((safe_top_h - expected_safe_h).abs() <= 0.5);
    assert!((safe_pad_t - (47.0 + SHELL_TOPBAR_SAFE_TOP_GAP)).abs() <= 0.5);
    let _: bool = drawer_sig.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    let (_, _, _, open_drawer_disp, _, _): (
        Option<Rect>,
        Display,
        PointerEvents,
        Display,
        f32,
        f32,
    ) = inspect_shell_state(&app, sidebar_ref.get());
    assert_eq!(open_drawer_disp, Display::Flex);
    app.queue_window_command(WindowCommand::SetSize(wid, 1440, 900));
    app.dispatch_window_event(WindowEvent::Resized(wid, 1440, 900, 1.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, SafeAreaInsets::default()));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(mode_sig.get_untracked(), EuvShellLayoutMode::Desktop);
    assert!(!drawer_sig.get_untracked());
    assert_eq!(route_sig.get_untracked(), "/docs");
    let (restored_rail, restored_bot, _, restored_drawer, _, _): (
        Option<Rect>,
        Display,
        PointerEvents,
        Display,
        f32,
        f32,
    ) = inspect_shell_state(&app, sidebar_ref.get());
    assert!(restored_rail.is_some());
    assert_eq!(restored_bot, Display::None);
    assert_eq!(restored_drawer, Display::None);
}

#[test]
fn app_shell_fullscreen_exit_immediately_restores_pc_and_mobile_chrome() {
    ReactiveRuntime::reset();
    reset_fullscreen_state();
    clear_provided_theme();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1440, 900).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let sidebar_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sidebar_c: Rc<Cell<NodeId>> = Rc::clone(&sidebar_ref);
    let _: NodeId = app.mount(move || {
        let items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/docs".to_string(), "Docs".to_string()),
        ];
        let sb: NodeId = EuvSidebarNav::new(items.clone(), route_sig, tokens).mount();
        sidebar_c.set(sb);
        let bn: NodeId = EuvBottomNav::new(items, route_sig, tokens).mount();
        let body: NodeId = view! { column { text { "FS Body" } } };
        EuvAppShell::new("Euv Studio".to_string(), sb, body, tokens)
            .route(route_sig)
            .bottom_nav(bn)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn chrome_counts(alpha_val: &App, sb_id: NodeId) -> (bool, bool, bool) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let rail_vis: bool = tree
                    .get_node(sb_id)
                    .and_then(SceneNode::parent_id)
                    .and_then(|pid: NodeId| tree.get_node(pid))
                    .is_some_and(|pn: &SceneNode| {
                        pn.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                            && pn.style_ref().get_layout().get_display() == Display::Flex
                    });
                let mut top_vis: bool = false;
                let mut bot_vis: bool = false;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    let lay: LayoutStyle = item_count.style_ref().get_layout();
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && lay.get_display() == Display::Flex
                        && item_count.style_ref().get_paint().get_pointer_events()
                            == PointerEvents::Auto
                    {
                        if lay.get_position() == Position::Fixed {
                            bot_vis = true;
                        } else if tree.child_count(nid) == 2 {
                            top_vis = true;
                        }
                    }
                }
                (top_vis, rail_vis, bot_vis)
            },
            (false, false, false),
        )
    }
    assert_eq!(chrome_counts(&app, sidebar_ref.get()), (true, true, false));
    enter_fullscreen();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        chrome_counts(&app, sidebar_ref.get()),
        (false, false, false)
    );
    exit_fullscreen();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(chrome_counts(&app, sidebar_ref.get()), (true, true, false));
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(chrome_counts(&app, sidebar_ref.get()), (true, false, true));
    enter_fullscreen();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(
        chrome_counts(&app, sidebar_ref.get()),
        (false, false, false)
    );
    exit_fullscreen();
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(chrome_counts(&app, sidebar_ref.get()), (true, false, true));
}

#[test]
fn doc_pager_pc_50_50_split_single_slot_and_compact_height() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let active_route: Signal<String> = Signal::new("/guide/mid".to_string());
    let prev_link: EuvDocPagerLink = EuvDocPagerLink::new(
        "/guide/start".to_string(),
        "Getting Started".to_string(),
        "Guide".to_string(),
    );
    let next_link: EuvDocPagerLink = EuvDocPagerLink::new(
        "/guide/architecture-deep-dive".to_string(),
        "Architecture Deep Dive & Multi-Backend Rendering Pipeline".to_string(),
        "Guide".to_string(),
    );
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1200, 800).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let both_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let prev_only_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let next_only_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let both_c: Rc<Cell<NodeId>> = Rc::clone(&both_ref);
    let prev_c: Rc<Cell<NodeId>> = Rc::clone(&prev_only_ref);
    let next_c: Rc<Cell<NodeId>> = Rc::clone(&next_only_ref);
    let _: NodeId = app.mount(move || {
        let both_node: NodeId = EuvDocPager::new(
            Some(prev_link.clone()),
            Some(next_link.clone()),
            active_route,
            tokens,
        )
        .prev_label("上一页")
        .next_label("下一页")
        .mount();
        let prev_only_node: NodeId =
            EuvDocPager::new(Some(prev_link.clone()), None, active_route, tokens)
                .prev_label("上一页")
                .mount();
        let next_only_node: NodeId =
            EuvDocPager::new(None, Some(next_link.clone()), active_route, tokens)
                .next_label("下一页")
                .mount();
        both_c.set(both_node);
        prev_c.set(prev_only_node);
        next_c.set(next_only_node);
        let column_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(20.0))
            Space::Gap(Length::Number(16.0))
        };
        view! {
            column {
                style: column_secondary_style
                { both_node }
                { prev_only_node }
                { next_only_node }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn measure_children(alpha_val: &App, parent: NodeId) -> (Rect, Vec<Rect>) {
        alpha_val.get_scene().with_read(
            |tree: &SceneTree| {
                let pb: Rect = tree.node_screen_bounds(parent).unwrap_or_default();
                let kids: Vec<Rect> = tree
                    .children_vec(parent)
                    .into_iter()
                    .filter(|&cid: &NodeId| tree.is_node_visible(cid))
                    .map(|cid: NodeId| tree.node_screen_bounds(cid).unwrap_or_default())
                    .collect();
                (pb, kids)
            },
            (Rect::default(), Vec::new()),
        )
    }
    let (both_rect, both_kids): (Rect, Vec<Rect>) = measure_children(&app, both_ref.get());
    assert_eq!(both_kids.len(), 2);
    let expected_half_w: f32 = (both_rect.get_width() - SPACE_MD) * 0.5;
    assert!(
        (both_kids[0].get_width() - expected_half_w).abs() <= 2.0,
        "prev width {:.1} != expected 50% {:.1}",
        both_kids[0].get_width(),
        expected_half_w
    );
    assert!(
        (both_kids[1].get_width() - expected_half_w).abs() <= 2.0,
        "next width {:.1} != expected 50% {:.1}",
        both_kids[1].get_width(),
        expected_half_w
    );
    assert!((both_kids[0].get_y() - both_kids[1].get_y()).abs() <= 1.0);
    assert!(both_kids[1].get_x() > both_kids[0].get_x() + both_kids[0].get_width());
    for card_r in both_kids.iter() {
        assert!(
            card_r.get_height() >= 40.0 && card_r.get_height() <= 68.0,
            "pager card height {:.1} outside compact range [40, 68]",
            card_r.get_height()
        );
    }
    let (prev_only_rect, prev_only_kids): (Rect, Vec<Rect>) =
        measure_children(&app, prev_only_ref.get());
    assert_eq!(prev_only_kids.len(), 2);
    assert!(
        (prev_only_kids[0].get_width() - expected_half_w).abs() <= 2.0,
        "single prev button stretched to {:.1} instead of 50% {:.1}",
        prev_only_kids[0].get_width(),
        expected_half_w
    );
    assert!(prev_only_kids[0].get_width() < prev_only_rect.get_width() * 0.55);
    let (next_only_rect, next_only_kids): (Rect, Vec<Rect>) =
        measure_children(&app, next_only_ref.get());
    assert_eq!(next_only_kids.len(), 2);
    assert!(
        (next_only_kids[1].get_width() - expected_half_w).abs() <= 2.0,
        "single next button stretched to {:.1} instead of 50% {:.1}",
        next_only_kids[1].get_width(),
        expected_half_w
    );
    assert!(
        next_only_kids[1].get_x() >= next_only_rect.get_x() + next_only_rect.get_width() * 0.48
    );
    let wid: WindowId = app.get_window_state().get_id();
    app.queue_window_command(WindowCommand::SetSize(wid, 390, 844));
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 1.0));
    let _: FrameStats = app.step_frame().unwrap();
    let (mob_rect, mob_kids): (Rect, Vec<Rect>) = measure_children(&app, both_ref.get());
    assert_eq!(mob_kids.len(), 2);
    assert!(mob_kids[1].get_y() > mob_kids[0].get_y() + mob_kids[0].get_height());
    assert!((mob_kids[0].get_width() - mob_rect.get_width()).abs() <= 2.0);
    assert!((mob_kids[1].get_width() - mob_rect.get_width()).abs() <= 2.0);
}

#[test]
fn app_shell_sidebar_last_item_bottom_gap_is_compact_on_desktop_and_mobile() {
    let cases: [(u32, u32, f32, bool, &str); 5] = [
        (1280, 600, 0.0, false, "/tmp/euv_sidebar_desktop_0.png"),
        (1280, 600, 34.0, false, "/tmp/euv_sidebar_desktop_34.png"),
        (390, 844, 0.0, true, "/tmp/euv_sidebar_mobile_0.png"),
        (390, 844, 20.0, true, "/tmp/euv_sidebar_mobile_20.png"),
        (390, 844, 34.0, true, "/tmp/euv_sidebar_mobile_34.png"),
    ];
    let dump_png: bool = var("EUV_DUMP_SIDEBAR_PNG").ok().as_deref() == Some("1");
    for (vp_w, vp_h, bottom_inset, is_mobile, png_path) in cases {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        reset_fullscreen_state();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
        let route_sig: Signal<String> = Signal::new("/item-0".to_string());
        let mut win: WindowConfig = WindowConfig::default();
        win.set_size(vp_w, vp_h)
            .set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let nav_items: Vec<EuvNavItem> = (0..22)
            .map(|item_index: usize| {
                EuvNavItem::new(
                    format!("/item-{item_index}"),
                    format!("Section Item {item_index}"),
                )
            })
            .collect();
        let _: NodeId = app.mount(move || {
            let sidebar: NodeId = view! {
                EuvSidebarNav {
                    items: nav_items.clone()
                    active_route: route_sig
                    tokens: tokens
                }
            };
            let column_style: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            let main_content: NodeId = view! {
                column {
                    style: column_style
                    text { "Main Viewport" }
                }
            };
            view! {
                EuvAppShell {
                    brand: "SidebarGapCheck".to_string()
                    sidebar: sidebar
                    main_content: main_content
                    tokens: tokens
                }
            }
        });
        let _: FrameStats = app.step_frame().unwrap();
        if bottom_inset > 0.0 {
            app.dispatch_window_event(WindowEvent::SafeAreaChanged(
                wid,
                SafeAreaInsets::new(0.0, 0.0, bottom_inset, 0.0),
            ));
            let _: FrameStats = app.step_frame().unwrap();
        }
        if is_mobile {
            let menu_pt: Point =
                find_a11y_button_center(&app, "Menu", 0).expect("mobile menu button");
            click_point_in_ui(&mut app, menu_pt);
            for _ in 0..24 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
        }
        let scroll_id: NodeId = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut found: Option<NodeId> = None;
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive()
                        || !matches!(item_count.get_kind(), NodeKind::ScrollView)
                    {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let rect_bounds: Rect = tree.node_screen_bounds(nid).unwrap_or_default();
                    if rect_bounds.get_width() >= 200.0
                        && rect_bounds.get_width() <= 320.0
                        && rect_bounds.get_height() >= 200.0
                    {
                        found = Some(nid);
                    }
                }
                found.expect("visible sidebar scroll container")
            },
            NodeId::default(),
        );
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(scroll_id, Point::new(0.0, 10_000.0));
            },
            (),
        );
        let _: FrameStats = app.step_frame().unwrap();
        let (scroll_bottom, last_item_bottom): (f32, f32) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let sb: Rect = tree.node_screen_bounds(scroll_id).unwrap_or_default();
                let mut last_b: f32 = 0.0;
                for (idx, node_entry) in tree.get_nodes().iter().enumerate() {
                    if !node_entry.get_alive() {
                        continue;
                    }
                    if matches!(node_entry.get_kind(), NodeKind::Text(token_val) if token_val == "Section Item 21") {
                        let nid: NodeId = NodeId::new(idx as u32, node_entry.get_generation());
                        let row_id: NodeId = tree
                            .get_node(nid)
                            .and_then(SceneNode::parent_id)
                            .unwrap_or(nid);
                        last_b = tree.node_screen_bounds(row_id).unwrap_or_default().bottom();
                    }
                }
                (sb.bottom(), last_b)
            },
            (0.0, 0.0),
        );
        let vp_gap: f32 = (vp_h as f32) - last_item_bottom;
        let expected_gap: f32 = bottom_inset.max(SIDEBAR_BOTTOM_SPACER_PX);
        assert!(
            scroll_bottom <= (vp_h as f32) + 0.5,
            "sidebar scroll bottom {scroll_bottom:.1}px must stay within viewport height {vp_h}px"
        );
        assert!(
            (vp_gap - expected_gap).abs() <= 1.0,
            "sidebar bottom gap {vp_gap:.1}px diverged from expected {expected_gap:.1}px for {vp_w}x{vp_h} inset={bottom_inset}"
        );
        if dump_png && let Some(frame_pixels) = app.get_renderer().framebuffer() {
            let mut buf: Vec<u8> = format!(
                "P6\n{} {}\n255\n",
                frame_pixels.get_width(),
                frame_pixels.get_height()
            )
            .into_bytes();
            for px in frame_pixels.get_pixels().as_chunks::<4>().0 {
                buf.push(px[0]);
                buf.push(px[1]);
                buf.push(px[2]);
            }
            let _: bool = write(png_path, buf).is_ok();
        }
    }
}

#[test]
fn app_shell_managed_router_outlet_updates_initial_route_page_padding_outside_scene_write() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Ios,
        3.0,
        SafeAreaInsets::default(),
    ));
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    let router: EuvRouter = EuvRouter::new("/").route_with_retention(
        "/",
        "Overview",
        PageRetention::Freeze,
        move |_: &EuvRouteMatch| {
            view! {
                text { "Overview Root Heading" }
            }
        },
    );
    let r_mount: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let sidebar: NodeId = view! {
            EuvSidebarNav {
                items: vec![EuvNavItem::new("/".to_string(), "Overview".to_string())]
                active_route: route_sig
                tokens: tokens
            }
        };
        let bottom_nav: NodeId = view! {
            EuvBottomNav {
                items: vec![EuvNavItem::new("/".to_string(), "Overview".to_string()).section("H")]
                active_route: route_sig
                tokens: tokens
            }
        };
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet = r_mount.outlet(move |_: &EuvRouteMatch| {
                view! { text { "Fallback" } }
            });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(pad_sig));
            outlet_val
        }
        .mount();
        EuvAppShell::new("Euv Studio".to_string(), sidebar, outlet, tokens)
            .route(route_sig)
            .bottom_nav(bottom_nav)
            .page_padding(pad_sig)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.set_exact_physical_viewport(1206, 2622, 3.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(
        wid,
        SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    let expected_top: f32 = pad_sig.get_untracked().get_top();
    assert!(
        expected_top > 40.0,
        "expected overlay topbar page_padding > 40, got {expected_top}"
    );
    let scroll_top_pad: Option<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                if matches!(node.get_kind(), NodeKind::ScrollView)
                    && node.style_ref().get_layout().get_padding().get_top() > 40.0
                {
                    return Some(node.style_ref().get_layout().get_padding().get_top());
                }
            }
            None
        },
        None,
    );
    assert!(
        scroll_top_pad.is_some_and(|top: f32| (top - expected_top).abs() < 0.5),
        "initial mounted Overview ScrollView failed to sync page_padding ({scroll_top_pad:?} vs {expected_top})"
    );
}

#[test]
fn bottom_nav_fresh_mount_on_vertical_rail_viewport_preserves_column_direction() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(466, 678).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 21.0, 0.0);
    let backend: Box<dyn PlatformBackend> =
        Box::new(HeadlessPlatform::emulating(PlatformKind::Ios, 3.0, safe));
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, safe));
    let _: NodeId = app.mount(move || {
        view! {
            EuvBottomNav {
                items: vec![
                    EuvNavItem::new("/".to_string(), "Home".to_string()).section("H"),
                    EuvNavItem::new("/docs".to_string(), "Docs".to_string()).section("D"),
                    EuvNavItem::new("/stress".to_string(), "Stress".to_string()).section("S"),
                ]
                active_route: route_sig
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let pres: NavDockPresentation =
        EuvChromeLayoutPolicy::resolve_nav_dock_presentation(Size::new(466.0, 678.0), safe);
    assert_eq!(pres.get_orientation(), NavDockOrientation::Vertical);
    let tab_ys: Vec<f32> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut ys: Vec<f32> = Vec::new();
            for (idx, n) in tree.get_nodes().iter().enumerate() {
                if !n.get_alive() {
                    continue;
                }
                if n.a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Tab)
                {
                    let nid: NodeId = NodeId::new(idx as u32, n.get_generation());
                    if let Some(b) = tree.node_screen_bounds(nid) {
                        ys.push(b.get_y());
                    }
                }
            }
            ys
        },
        Vec::new(),
    );
    assert_eq!(tab_ys.len(), 3);
    assert!(
        tab_ys[1] > tab_ys[0] + 20.0 && tab_ys[2] > tab_ys[1] + 20.0,
        "freshly mounted vertical rail tabs collapsed horizontally: y={tab_ys:?}"
    );
}

#[test]
fn webview_sheet_matches_euv_sheet_enter_exit_retarget_and_frame_sync_spec() {
    let _bridge_guard: MutexGuard<'_, ()> = WEBVIEW_BRIDGE_TEST_LOCK
        .lock()
        .unwrap_or_else(|err: PoisonError<MutexGuard<'_, ()>>| err.into_inner());
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Ios,
        3.0,
        safe_insets,
    ));
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_out: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let _: NodeId = app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Embedded Docs".to_string()
                tokens: tokens
            }
        };
        scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let scrim_id: NodeId = scrim_cell.get();
    let panel_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_iter(scrim_id).next().unwrap_or_default(),
        NodeId::default(),
    );
    assert_ne!(panel_id, NodeId::default());
    let init_display: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scrim_id)
                .map(|node_ref: &SceneNode| node_ref.style_ref().get_layout().get_display())
                .unwrap_or(Display::Flex)
        },
        Display::Flex,
    );
    assert_eq!(init_display, Display::None);
    assert!(SystemCapabilities::active_webview_sheet_target().is_none());
    assert!(SystemCapabilities::last_webview_sheet_frame().is_none());

    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let (enter_disp, enter_pe, enter_op, enter_ty, enter_active_trans, active_wv_node): (
        Display,
        PointerEvents,
        f32,
        f32,
        bool,
        Option<NodeId>,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            let panel_ref: &SceneNode = tree.get_node(panel_id).unwrap();
            (
                scrim_ref.style_ref().get_layout().get_display(),
                scrim_ref.style_ref().get_paint().get_pointer_events(),
                scrim_ref.style_ref().get_paint().get_opacity(),
                panel_ref
                    .style_ref()
                    .get_paint()
                    .get_transform()
                    .get_translate_y(),
                tree.has_active_transitions(),
                tree.active_webview_node(),
            )
        },
        (Display::None, PointerEvents::None, 0.0, 0.0, false, None),
    );
    assert_eq!(enter_disp, Display::Flex);
    assert_eq!(enter_pe, PointerEvents::Auto);
    assert!(
        enter_active_trans,
        "opening WebView sheet must run enter transitions"
    );
    assert!(
        enter_op > 0.0 && enter_op < 0.95,
        "opening scrim must fade in smoothly rather than popping to 1.0, got {enter_op:.3}"
    );
    assert!(
        enter_ty > 40.0,
        "opening panel must slide in from below viewport, got ty={enter_ty:.1}"
    );
    assert!(active_wv_node.is_some());
    assert_eq!(
        SystemCapabilities::active_webview_sheet_target().map(|pair: (String, String)| pair.0),
        Some("https://euv-dev.github.io/euv/".to_string())
    );
    let enter_frame_opt: Option<(Rect, f32)> = SystemCapabilities::last_webview_sheet_frame();
    assert!(
        enter_frame_opt.is_some(),
        "opening WebView must sync initial viewport frame"
    );
    let (enter_rect, enter_alpha): (Rect, f32) = enter_frame_opt.unwrap();
    assert!(enter_rect.get_width() > 300.0 && enter_rect.get_height() > 200.0);
    assert!(enter_alpha > 0.0 && enter_alpha < 0.95);

    for _ in 0..30 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (settled_op, settled_ty, settled_trans): (f32, f32, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            let panel_ref: &SceneNode = tree.get_node(panel_id).unwrap();
            (
                scrim_ref.style_ref().get_paint().get_opacity(),
                panel_ref
                    .style_ref()
                    .get_paint()
                    .get_transform()
                    .get_translate_y(),
                tree.has_active_transitions(),
            )
        },
        (0.0, 0.0, true),
    );
    assert!(!settled_trans);
    assert!((settled_op - 1.0).abs() < 0.01);
    assert!(settled_ty.abs() < 0.5);
    let (settled_rect, settled_alpha): (Rect, f32) =
        SystemCapabilities::last_webview_sheet_frame().unwrap();
    assert!(settled_rect.get_y() < enter_rect.get_y() - 30.0);
    assert!((settled_alpha - 1.0).abs() < 0.01);

    let _: bool = open_sig.set(false);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let (exit_disp, exit_pe, exit_op, exit_ty, exit_active_trans): (
        Display,
        PointerEvents,
        f32,
        f32,
        bool,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            let panel_ref: &SceneNode = tree.get_node(panel_id).unwrap();
            (
                scrim_ref.style_ref().get_layout().get_display(),
                scrim_ref.style_ref().get_paint().get_pointer_events(),
                scrim_ref.style_ref().get_paint().get_opacity(),
                panel_ref
                    .style_ref()
                    .get_paint()
                    .get_transform()
                    .get_translate_y(),
                tree.has_active_transitions(),
            )
        },
        (Display::None, PointerEvents::Auto, 0.0, 0.0, false),
    );
    assert_eq!(
        exit_disp,
        Display::Flex,
        "closing WebView sheet must stay visible while exit animation runs"
    );
    assert_eq!(
        exit_pe,
        PointerEvents::None,
        "closing WebView sheet must immediately release pointer events"
    );
    assert!(
        exit_active_trans,
        "closing WebView sheet must run exit transitions"
    );
    assert!(
        exit_op > 0.05 && exit_op < 0.98,
        "closing scrim must fade out smoothly, got {exit_op:.3}"
    );
    assert!(
        exit_ty > 10.0,
        "closing panel must slide downward smoothly, got ty={exit_ty:.1}"
    );
    let (exit_rect, exit_alpha): (Rect, f32) =
        SystemCapabilities::last_webview_sheet_frame().unwrap();
    assert!(exit_rect.get_y() > settled_rect.get_y() + 5.0);
    assert!(exit_alpha < 0.98 && exit_alpha > 0.05);

    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let (reopen_op, reopen_ty, reopen_trans): (f32, f32, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
            let panel_ref: &SceneNode = tree.get_node(panel_id).unwrap();
            (
                scrim_ref.style_ref().get_paint().get_opacity(),
                panel_ref
                    .style_ref()
                    .get_paint()
                    .get_transform()
                    .get_translate_y(),
                tree.has_active_transitions(),
            )
        },
        (0.0, 0.0, false),
    );
    assert!(
        reopen_trans,
        "reopening mid-close must retarget enter transitions"
    );
    assert!(
        reopen_op >= exit_op - 0.05,
        "mid-close reopen must continue from live opacity ({exit_op:.3}) without snapping to 0, got {reopen_op:.3}"
    );
    assert!(
        reopen_ty <= exit_ty + 5.0,
        "mid-close reopen must retarget from live ty ({exit_ty:.1}) without snapping back to full height, got {reopen_ty:.1}"
    );

    let _: bool = open_sig.set(false);
    for _ in 0..35 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (final_disp, final_wv_node, final_trans): (Display, Option<NodeId>, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let scrim_ref: &SceneNode = tree.get_node(scrim_id).unwrap();
                (
                    scrim_ref.style_ref().get_layout().get_display(),
                    tree.active_webview_node(),
                    tree.has_active_transitions(),
                )
            },
            (Display::Flex, None, true),
        );
    assert_eq!(final_disp, Display::None);
    assert!(final_wv_node.is_none());
    assert!(!final_trans);
    assert!(SystemCapabilities::active_webview_sheet_target().is_none());
    assert!(SystemCapabilities::last_webview_sheet_frame().is_none());

    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut lazy_win: WindowConfig = WindowConfig::default();
    lazy_win
        .set_size(430, 844)
        .set_render(RenderConfig::software());
    let mut lazy_cfg: AppConfig = AppConfig::default();
    lazy_cfg.set_window(lazy_win);
    let _: &mut AppConfig = lazy_cfg.set_mode(AppMode::Headless);
    let mut lazy_app: App = App::new(lazy_cfg).unwrap();
    let lazy_tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let lazy_open_sig: Signal<bool> = Signal::new(true);
    let lazy_url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let lazy_scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let lazy_scrim_out: Rc<Cell<NodeId>> = Rc::clone(&lazy_scrim_cell);
    let _: NodeId = lazy_app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: lazy_open_sig
                url: lazy_url_sig
                title: "Lazy Open".to_string()
                tokens: lazy_tokens
            }
        };
        lazy_scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = lazy_app.step_game_frame(1.0 / 60.0).unwrap();
    let lazy_scrim_id: NodeId = lazy_scrim_cell.get();
    let (disp_now, op_now, trans_now): (Display, f32, bool) = lazy_app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_ref: &SceneNode = tree.get_node(lazy_scrim_id).unwrap();
            (
                scrim_ref.style_ref().get_layout().get_display(),
                scrim_ref.style_ref().get_paint().get_opacity(),
                tree.has_active_transitions(),
            )
        },
        (Display::None, 1.0, false),
    );
    assert_eq!(disp_now, Display::Flex);
    assert!(
        trans_now,
        "mounting WebView sheet already open must still run enter animation"
    );
    assert!(op_now > 0.0 && op_now < 0.95);
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
}

#[test]
fn app_shell_chrome_z_index_paints_above_scrolled_content_backdrop_blur() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("shell zindex app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let root_out: Rc<Cell<NodeId>> = Rc::clone(&root_cell);
    let _: NodeId = app.mount(move || {
        let sidebar_node: NodeId = view! {
            text {
                "Home"
            }
        };
        let body_node: NodeId = view! {
            text {
                "Page Content"
            }
        };
        let shell_node: NodeId = view! {
            EuvAppShell {
                brand: "Euv".to_string()
                sidebar: sidebar_node
                main_content: body_node
                tokens: tokens
                route_signal: Some(route_sig)
            }
        };
        root_out.set(shell_node);
        shell_node
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("shell frame");
    let root_id: NodeId = root_cell.get();
    let (top_slot_z, body_row_z, top_bar_z, drawer_portal_z): (i32, i32, i32, i32) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(root_id);
                let first_id: NodeId = kids[0];
                let first_z: i32 = tree
                    .get_node(first_id)
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_z_index())
                    .unwrap_or(0);
                let body_z: i32 = kids
                    .get(1)
                    .and_then(|id: &NodeId| tree.get_node(*id))
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_z_index())
                    .unwrap_or(0);
                let bar_z: i32 = tree
                    .children_vec(first_id)
                    .iter()
                    .filter_map(|id: &NodeId| tree.get_node(*id))
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_z_index())
                    .max()
                    .unwrap_or(0);
                let max_portal_z: i32 = kids
                    .iter()
                    .filter_map(|id: &NodeId| tree.get_node(*id))
                    .filter(|node: &&SceneNode| matches!(node.get_kind(), NodeKind::Portal))
                    .map(|node: &SceneNode| node.style_ref().get_layout().get_z_index())
                    .max()
                    .unwrap_or(0);
                (first_z, body_z, bar_z, max_portal_z)
            },
            (0, 0, 0, 0),
        );
    assert!(top_slot_z > body_row_z);
    assert!(top_bar_z >= Z_INDEX_CHROME);
    assert!(drawer_portal_z >= Z_INDEX_DRAWER);
    ReactiveRuntime::reset();
}

#[test]
fn webview_sheet_zero_dt_open_survives_and_header_is_single_aligned_row_without_protocol_badge() {
    let _bridge_guard: MutexGuard<'_, ()> = WEBVIEW_BRIDGE_TEST_LOCK
        .lock()
        .unwrap_or_else(|err: PoisonError<MutexGuard<'_, ()>>| err.into_inner());
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(430, 844)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("webview sheet app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_out: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let _: NodeId = app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Showcase Docs".to_string()
                tokens: tokens
            }
        };
        scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("closed frame");
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(0.0).expect("zero-dt open frame");
    let scrim_id: NodeId = scrim_cell.get();
    let (has_active_node, scrim_op): (bool, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let op: f32 = tree
                .get_node(scrim_id)
                .map(|node: &SceneNode| node.style_ref().get_paint().get_opacity())
                .unwrap_or(0.0);
            (tree.active_webview_node().is_some(), op)
        },
        (false, 0.0),
    );
    assert!(has_active_node);
    assert!(scrim_op >= 0.02);
    assert!(SystemCapabilities::active_webview_sheet_target().is_some());
    let _: bool = open_sig.set(false);
    let _: FrameStats = app.step_game_frame(0.02).expect("mid-close frame");
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(0.0).expect("rapid reopen frame");
    assert!(app.get_scene().with_read(
        |tree: &SceneTree| tree.active_webview_node().is_some(),
        false
    ));
    for _ in 0..24usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("settle frame");
    }
    let (addr_rect, btn_rects, has_protocol_badge): (Option<Rect>, Vec<Rect>, bool) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let panel_id: NodeId = tree.children_vec(scrim_id)[0];
                let header_id: NodeId = tree.children_vec(panel_id)[1];
                let header_kids: Vec<NodeId> = tree.children_vec(header_id);
                assert_eq!(header_kids.len(), 2);
                let pill_id: NodeId = header_kids[0];
                let controls_id: NodeId = header_kids[1];
                let mut found_badge: bool = false;
                for kid in tree.children_vec(pill_id).into_iter() {
                    if let Some(node) = tree.get_node(kid)
                        && let NodeKind::Text(txt) = node.get_kind()
                        && (txt == "HTTPS" || txt == "HTTP" || txt == "WEB")
                    {
                        found_badge = true;
                    }
                }
                let buttons: Vec<Rect> = tree
                    .children_vec(controls_id)
                    .into_iter()
                    .filter_map(|id: NodeId| tree.node_screen_bounds(id))
                    .collect();
                (tree.node_screen_bounds(pill_id), buttons, found_badge)
            },
            (None, Vec::new(), true),
        );
    assert!(!has_protocol_badge);
    let pill_bounds: Rect = addr_rect.expect("address pill bounds");
    let pill_cy: f32 = pill_bounds.get_y() + pill_bounds.get_height() * 0.5;
    assert_eq!(btn_rects.len(), 3);
    for btn in btn_rects.iter() {
        let btn_cy: f32 = btn.get_y() + btn.get_height() * 0.5;
        assert!((pill_cy - btn_cy).abs() <= 1.0);
        assert!(btn.get_x() >= pill_bounds.right() - 0.5);
    }
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
    ReactiveRuntime::reset();
}

#[test]
fn wrapped_header_h1_accent_bars_stretch_full_height_and_timeline_dot_aligns() {
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(240, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("header timeline app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let hdr_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let md_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tl_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hdr_out: Rc<Cell<NodeId>> = Rc::clone(&hdr_cell);
    let md_out: Rc<Cell<NodeId>> = Rc::clone(&md_cell);
    let tl_out: Rc<Cell<NodeId>> = Rc::clone(&tl_cell);
    let _: NodeId = app.mount(move || {
        let hdr_node: NodeId = view! {
            EuvHeader {
                title: "Multi-Line Wrapped Showcase Architecture Title Heading".to_string()
                tokens: tokens
            }
        };
        let md_node: NodeId = view! {
            EuvMarkdown {
                source: "# Multi-Line Wrapped Markdown Heading Level One Title".to_string()
                tokens: tokens
            }
        };
        let tl_items: Vec<EuvTimelineItem> = vec![
            EuvTimelineItem::new(
                "v0.54.0 Release".to_string(),
                "2026-12-05".to_string(),
                "Aligned dot and title row".to_string(),
            ),
            EuvTimelineItem::new(
                "v0.53.0 Release".to_string(),
                "2026-11-20".to_string(),
                "Second timeline milestone".to_string(),
            ),
        ];
        let tl_node: NodeId = view! {
            EuvTimeline {
                items: tl_items
                tokens: tokens
            }
        };
        hdr_out.set(hdr_node);
        md_out.set(md_node);
        tl_out.set(tl_node);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(220.0))
            Space::Gap(Length::Number(SPACE_MD))
        };
        view! {
            column {
                style: root_st
                { hdr_node }
                { md_node }
                { tl_node }
            }
        }
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("layout frame");
    let hdr_id: NodeId = hdr_cell.get();
    let (accent_h, title_h): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let row_id: NodeId = tree.children_vec(hdr_id)[0];
            let kids: Vec<NodeId> = tree.children_vec(row_id);
            let bar_r: Rect = tree.node_screen_bounds(kids[0]).unwrap();
            let txt_r: Rect = tree.node_screen_bounds(kids[1]).unwrap();
            (bar_r.get_height(), txt_r.get_height())
        },
        (0.0, 0.0),
    );
    assert!(title_h > 40.0);
    assert!(accent_h >= title_h - 2.0);
    let md_id: NodeId = md_cell.get();
    let (md_bar_h, md_txt_h): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let h1_root: NodeId = tree.children_vec(md_id)[0];
            let h1_row: NodeId = tree.children_vec(h1_root)[0];
            let kids: Vec<NodeId> = tree.children_vec(h1_row);
            let bar_r: Rect = tree.node_screen_bounds(kids[0]).unwrap();
            let txt_r: Rect = tree.node_screen_bounds(kids[1]).unwrap();
            (bar_r.get_height(), txt_r.get_height())
        },
        (0.0, 0.0),
    );
    assert!(md_txt_h > 40.0);
    assert!(md_bar_h >= md_txt_h - 2.0);
    let tl_id: NodeId = tl_cell.get();
    let tl_checks: Vec<(f32, f32, f32, f32)> = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.children_vec(tl_id)
                .into_iter()
                .map(|row_id: NodeId| {
                    let row_kids: Vec<NodeId> = tree.children_vec(row_id);
                    let dot_r: Rect = tree.node_screen_bounds(row_kids[0]).unwrap();
                    let col_r: Rect = tree.node_screen_bounds(row_kids[1]).unwrap();
                    let title_id: NodeId = tree.children_vec(row_kids[1])[0];
                    let title_r: Rect = tree.node_screen_bounds(title_id).unwrap();
                    let dot_cy: f32 = dot_r.get_y() + dot_r.get_height() * 0.5;
                    let first_line_cy: f32 = title_r.get_y() + 14.0 * 1.4 * 0.5;
                    (dot_r.get_x(), col_r.get_x(), dot_cy, first_line_cy)
                })
                .collect()
        },
        Vec::new(),
    );
    assert_eq!(tl_checks.len(), 2);
    for (dot_x, col_x, dot_cy, first_line_cy) in tl_checks.into_iter() {
        assert!(dot_x < col_x);
        assert!((dot_cy - first_line_cy).abs() <= 2.0);
    }
    ReactiveRuntime::reset();
}

#[test]
fn ui_consistency_field_reactive_error_hover_card_stack_command_scroll_and_doc_toc_stretch() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 820).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let err_sig: Signal<Option<String>> = Signal::new(Some("Invalid address".to_string()));
    let val_sig: Signal<String> = Signal::new("bad".to_string());
    let hover_open: Signal<bool> = Signal::new(false);
    let sw_sig: Signal<bool> = Signal::new(false);
    let chk_sig: Signal<bool> = Signal::new(false);
    let rad_sig: Signal<usize> = Signal::new(0);
    let col_open: Signal<bool> = Signal::new(false);
    let cmd_q: Signal<String> = Signal::new(String::new());
    let cmd_sel: Signal<Option<usize>> = Signal::new(None);
    let toc_slug: Signal<String> = Signal::new("wrap-heading".to_string());
    let field_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cmd_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toc_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chk_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let field_out: Rc<Cell<NodeId>> = Rc::clone(&field_cell);
    let cmd_out: Rc<Cell<NodeId>> = Rc::clone(&cmd_cell);
    let toc_out: Rc<Cell<NodeId>> = Rc::clone(&toc_cell);
    let sw_out: Rc<Cell<NodeId>> = Rc::clone(&sw_cell);
    let chk_out: Rc<Cell<NodeId>> = Rc::clone(&chk_cell);
    let _: NodeId = app.mount(move || {
        let input_node: NodeId = view! {
            EuvInput {
                value: val_sig
                placeholder: "email".to_string()
                tokens: tokens
            }
        };
        let field_node: NodeId = view! {
            EuvField {
                label: "Email".to_string()
                control: input_node
                error_signal: err_sig
                tokens: tokens
            }
        };
        let sw_node: NodeId = view! {
            EuvSwitch {
                checked: sw_sig
                label: "Switch".to_string()
                tokens: tokens
            }
        };
        let chk_node: NodeId = view! {
            EuvCheckbox {
                checked: chk_sig
                label: "Checkbox".to_string()
                tokens: tokens
            }
        };
        let rad_node: NodeId = view! {
            EuvRadioGroup {
                options: vec!["Alpha".to_string(), "Beta".to_string()]
                selected: rad_sig
                tokens: tokens
            }
        };
        let col_body: NodeId = view! {
            text {
                { "Body" }
            }
        };
        let col_node: NodeId = view! {
            EuvCollapsible {
                open: col_open
                title: "Details".to_string()
                content: col_body
                tokens: tokens
            }
        };
        let hover_card_node: NodeId = view! {
            EuvHoverCard {
                trigger_label: "@euv".to_string()
                title: "Euv".to_string()
                open: hover_open
                description: "Native UI".to_string()
                tokens: tokens
            }
        };
        let cmd_node: NodeId = view! {
            EuvCommand {
                query: cmd_q
                items: vec!["One".to_string(), "Two".to_string()]
                selected: cmd_sel
                tokens: tokens
            }
        };
        let toc_node: NodeId = view! {
            EuvDocToc {
                items: vec![EuvDocTocItem::new(
                    2,
                    "wrap-heading".to_string(),
                    "Extremely Long Wrapped Documentation Heading Title For Rail Stretch Verification"
                    .to_string(),
                )]
                active_slug: toc_slug
                tokens: tokens
            }
        };
        field_out.set(field_node);
        cmd_out.set(cmd_node);
        toc_out.set(toc_node);
        sw_out.set(sw_node);
        chk_out.set(chk_node);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Number(220.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: root_st
                { field_node }
                { sw_node }
                { chk_node }
                { rad_node }
                { col_node }
                { hover_card_node }
                { cmd_node }
                { toc_node }
            }
        }
    });
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("frame 1");
    let field_id: NodeId = field_cell.get();
    let initial_err_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(field_id);
            tree.get_node(kids[2])
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::None,
    );
    assert_eq!(initial_err_disp, Display::Flex);
    let _: bool = err_sig.set(None);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("frame 2");
    let cleared_err_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(field_id);
            tree.get_node(kids[2])
                .unwrap()
                .style_ref()
                .get_layout()
                .get_display()
        },
        Display::Flex,
    );
    assert_eq!(cleared_err_disp, Display::None);
    let _: bool = hover_open.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("hover open");
    assert!(EuvOverlayStack::dismiss_top());
    assert!(!hover_open.get_untracked());
    let cmd_id: NodeId = cmd_cell.get();
    let cmd_stops_scroll: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_stop: bool = false;
            let mut stack: Vec<NodeId> = vec![cmd_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if node.style_ref().paint_ref().get_stop_scroll_propagation() {
                        found_stop = true;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            found_stop
        },
        true,
    );
    assert!(!cmd_stops_scroll);
    let toc_id: NodeId = toc_cell.get();
    let (bar_h, lbl_h, row_align, bar_align): (f32, f32, AlignItems, AlignSelf) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(toc_id);
                let first_row: NodeId = kids[1];
                let row_kids: Vec<NodeId> = tree.children_vec(first_row);
                let bar_r: Rect = tree.node_screen_bounds(row_kids[0]).unwrap();
                let txt_r: Rect = tree.node_screen_bounds(row_kids[1]).unwrap();
                let row_a: AlignItems = tree
                    .get_node(first_row)
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_align_items();
                let bar_a: AlignSelf = tree
                    .get_node(row_kids[0])
                    .unwrap()
                    .style_ref()
                    .get_layout()
                    .get_align_self();
                (bar_r.get_height(), txt_r.get_height(), row_a, bar_a)
            },
            (0.0, 0.0, AlignItems::Center, AlignSelf::Auto),
        );
    assert_eq!(row_align, AlignItems::Center);
    assert_eq!(bar_align, AlignSelf::Center);
    assert!(bar_h >= 14.0);
    assert!(lbl_h > 0.0);
    let sw_id: NodeId = sw_cell.get();
    let chk_id: NodeId = chk_cell.get();
    let (sw_hov, chk_hov): (bool, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(sw_id).unwrap().hover_paint().is_some(),
                tree.get_node(chk_id).unwrap().hover_paint().is_some(),
            )
        },
        (false, false),
    );
    assert!(sw_hov);
    assert!(chk_hov);
    ReactiveRuntime::reset();
}

#[test]
fn fill_button_inside_column_never_collapses_below_control_height() {
    ReactiveRuntime::reset();
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(390, 844)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("column fill button app");
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let expected_min_h: f32 = tokens.get_geometry().get_control_md();
    let btn_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_capture: Rc<Cell<NodeId>> = Rc::clone(&btn_slot);
    let _: NodeId = app.mount(move || {
        let col_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::all(SPACE_MD))
        };
        let fill_btn: NodeId = view! {
            EuvButton {
                label: "Column Fill Action".to_string()
                tokens: tokens
                fill: true
            }
        };
        btn_capture.set(fill_btn);
        view! {
            column {
                style: col_style
                { fill_btn }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("column fill layout frame");
    let btn_bounds: Rect = app.get_scene().with_read(
        |tree: &SceneTree| tree.node_screen_bounds(btn_slot.get()).unwrap_or_default(),
        Rect::default(),
    );
    assert!(
        btn_bounds.get_height() >= expected_min_h - 0.5,
        "EuvButton(fill=true) inside Column must never collapse vertically: {btn_bounds:?}"
    );
    assert!(
        btn_bounds.get_width() >= 72.0,
        "EuvButton(fill=true) inside Column must keep readable width: {btn_bounds:?}"
    );
    ReactiveRuntime::reset();
}

#[test]
fn router_inactive_app_state_preserves_webview_sheet_enter_transitions() {
    ReactiveRuntime::reset();
    set_reduced_motion(false);
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let router_mount: EuvRouter = router.clone();
    let theme_mount: UiThemeState = theme.clone();
    let order: Vec<String> = vec!["/".to_string(), "/sheet".to_string()];
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_capture: Rc<Cell<NodeId>> = Rc::clone(&scrim_slot);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).expect("inactive router webview app");
    let _: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_mount.outlet(move |route_match: &EuvRouteMatch| {
                    let page_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Percent(100.0))
                    };
                    if route_match.get_path() == "/sheet" {
                        let sheet_node: NodeId = view! {
                            EuvWebViewSheet {
                                open: open_sig
                                url: url_sig
                                title: "Inactive State Sheet".to_string()
                                tokens: tokens
                            }
                        };
                        scrim_capture.set(sheet_node);
                        view! {
                            column {
                                style: page_style
                                text { "Sheet Route" }
                                { sheet_node }
                            }
                        }
                    } else {
                        view! {
                            column {
                                style: page_style
                                text { "Home Route" }
                            }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_mount));
            let _: &mut EuvRouterOutlet = outlet_val.set_route_order(order);
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().expect("home initial frame");
    router.push("/sheet");
    for _ in 0..16usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("navigate frame");
    }
    app.dispatch_system_event(SystemEvent::Inactive);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("inactive frame");
    let _: bool = open_sig.set(true);
    for _ in 0..40usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("sheet enter frame");
    }
    let scrim_id: NodeId = scrim_slot.get();
    let (scrim_disp, scrim_op, panel_bounds): (Display, f32, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let scrim_node: &SceneNode = tree.get_node(scrim_id).expect("scrim node");
            let disp: Display = scrim_node.style_ref().get_layout().get_display();
            let op: f32 = scrim_node.style_ref().get_paint().get_opacity();
            let panel_id: NodeId = tree.children_vec(scrim_id)[0];
            let p_rect: Rect = tree.node_screen_bounds(panel_id).unwrap_or_default();
            (disp, op, p_rect)
        },
        (Display::None, 0.0, Rect::default()),
    );
    assert_eq!(scrim_disp, Display::Flex);
    assert!(
        scrim_op >= 0.99,
        "EuvWebViewSheet enter transition must settle to full opacity when AppState::Inactive, got {scrim_op}"
    );
    assert!(
        panel_bounds.get_y() < 600.0 && panel_bounds.get_height() >= 200.0,
        "EuvWebViewSheet panel must settle on-screen instead of off-screen, got {panel_bounds:?}"
    );
    let _: bool = open_sig.set(false);
    ReactiveRuntime::reset();
}

#[test]
fn app_shell_route_switch_reveals_hidden_chrome_with_managed_outlet_and_desktop() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let route_sig: Signal<String> = Signal::new("/".to_string());
    let pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_MD));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(390, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let router: EuvRouter = EuvRouter::new("/")
        .route_with_retention(
            "/",
            "Home",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let home_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(2400.0))
                };
                view! {
                    column {
                        style: home_style
                        text { "Home Feed" }
                    }
                }
            },
        )
        .route_with_retention(
            "/game3d",
            "Game 3D",
            PageRetention::Freeze,
            move |_: &EuvRouteMatch| {
                let game_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(420.0))
                };
                view! {
                    column {
                        style: game_style
                        text { "Game 3D Stage" }
                    }
                }
            },
        );
    let router_for_sync: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let nav_items: Vec<EuvNavItem> = vec![
            EuvNavItem::new("/".to_string(), "Home".to_string()),
            EuvNavItem::new("/game3d".to_string(), "Game 3D".to_string()),
        ];
        let sidebar: NodeId = EuvSidebarNav::new(nav_items.clone(), route_sig, tokens).mount();
        let bottom: NodeId = EuvBottomNav::new(nav_items, route_sig, tokens).mount();
        let outlet: NodeId = {
            let mut outlet_val: EuvRouterOutlet =
                router_for_sync.outlet(move |_: &EuvRouteMatch| {
                    view! { text { "Fallback" } }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_page_padding(Some(pad_sig));
            outlet_val
        }
        .mount();
        let _: Effect = Effect::new(move || {
            let target_path: String = route_sig.get();
            router_for_sync.push(&target_path);
        });
        EuvAppShell::new("App".to_string(), sidebar, outlet, tokens)
            .route(route_sig)
            .bottom_nav(bottom)
            .page_padding(pad_sig)
            .auto_hide_chrome_on_scroll(true)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn read_bars(app_ref: &App) -> (Display, PointerEvents, Display, PointerEvents) {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut top_disp: Display = Display::None;
                let mut top_pe: PointerEvents = PointerEvents::None;
                let mut bot_disp: Display = Display::None;
                let mut bot_pe: PointerEvents = PointerEvents::None;
                for (idx, node) in tree.get_nodes().iter().enumerate() {
                    if !node.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                    let lay: LayoutStyle = node.style_ref().get_layout();
                    let paint: PaintStyle = node.style_ref().get_paint();
                    if lay.get_z_index() == Z_INDEX_CHROME
                        && !matches!(node.get_kind(), NodeKind::ScrollView)
                        && tree.child_count(nid) == 2
                        && lay.get_display() == Display::Flex
                    {
                        top_disp = lay.get_display();
                        top_pe = paint.get_pointer_events();
                    }
                    if lay.get_z_index() == Z_INDEX_CHROME && lay.get_position() == Position::Fixed
                    {
                        bot_disp = lay.get_display();
                        bot_pe = paint.get_pointer_events();
                    }
                }
                (top_disp, top_pe, bot_disp, bot_pe)
            },
            (
                Display::None,
                PointerEvents::None,
                Display::None,
                PointerEvents::None,
            ),
        )
    }
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(195.0, 320.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 160.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_h, tp_h, bd_h, bp_h): (Display, PointerEvents, Display, PointerEvents) =
        read_bars(&app);
    assert_eq!(td_h, Display::None);
    assert_eq!(tp_h, PointerEvents::None);
    assert_eq!(bd_h, Display::None);
    assert_eq!(bp_h, PointerEvents::None);
    let _: bool = route_sig.set_if_changed("/game3d".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_r, tp_r, bd_r, bp_r): (Display, PointerEvents, Display, PointerEvents) =
        read_bars(&app);
    assert_eq!(td_r, Display::Flex);
    assert_eq!(tp_r, PointerEvents::Auto);
    assert_eq!(bd_r, Display::Flex);
    assert_eq!(bp_r, PointerEvents::Auto);
    app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, 1.0));
    let _: bool = route_sig.set_if_changed("/".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(720.0, 360.0),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 180.0)));
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_dh, tp_dh, _, _): (Display, PointerEvents, Display, PointerEvents) = read_bars(&app);
    assert_eq!(td_dh, Display::Flex);
    assert_eq!(tp_dh, PointerEvents::Auto);
    let _: bool = route_sig.set_if_changed("/game3d".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    for _ in 0..28 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let (td_dr, tp_dr, _, _): (Display, PointerEvents, Display, PointerEvents) = read_bars(&app);
    assert_eq!(td_dr, Display::Flex);
    assert_eq!(tp_dr, PointerEvents::Auto);
}

#[test]
fn setting_row_with_switch_and_segmented_never_collapses_copy_column_or_inflates_height() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let dark_sig: Signal<bool> = Signal::new(false);
    let check_sig: Signal<bool> = Signal::new(true);
    let seg_sig: Signal<usize> = Signal::new(0);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 820).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let mut sw_row_id: NodeId = NodeId::default();
    let mut cb_row_id: NodeId = NodeId::default();
    let mut seg_row_id: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let dark_sw: NodeId = view! {
            EuvSwitch {
                checked: dark_sig
                label: String::new()
                tokens: tokens
            }
        };
        sw_row_id = EuvSettingRow::new("Dark Mode".to_string(), dark_sw, tokens)
            .description("Synchronized live across all retained pages and overlays")
            .mount();
        let cb: NodeId = view! {
            EuvCheckbox {
                checked: check_sig
                label: String::new()
                tokens: tokens
            }
        };
        cb_row_id = EuvSettingRow::new("Auto Save".to_string(), cb, tokens)
            .description("Persist changes immediately to local preferences")
            .mount();
        let seg: NodeId = view! {
            EuvSegmented {
                options: vec![
                    "inherit".to_string(),
                    "share".to_string(),
                    "branch".to_string(),
                ]
                selected: seg_sig
                tokens: tokens
            }
        };
        seg_row_id = EuvSettingRow::new("Workspace Isolation".to_string(), seg, tokens)
            .description("inherit shares working copy; share/branch isolate writes")
            .divider(false)
            .mount();
        let modal_col: NodeId = EuvSection::new("Theme Mode & Motion".to_string(), tokens)
            .subtitle("Synchronized live across all 34 light/dark theme pairs")
            .child(sw_row_id)
            .child(cb_row_id)
            .child(seg_row_id)
            .mount();
        let wrap_style: Style = style! {
            Width::Size(Length::Number(614.0))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_MD))
        };
        view! {
            column {
                style: wrap_style
                { modal_col }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let check_row = move |tree: &SceneTree, row_root: NodeId, expected_title: &str| {
        let row_h: f32 = tree
            .get_node(row_root)
            .unwrap()
            .get_layout_box()
            .get_bounds()
            .get_height();
        assert!(
            row_h > 24.0 && row_h < 140.0,
            "EuvSettingRow '{expected_title}' height must stay compact, got {row_h}"
        );
        let mut stack: Vec<NodeId> = vec![row_root];
        let mut found_title: bool = false;
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if let NodeKind::Text(t) = node.get_kind()
                    && t == expected_title
                {
                    let b: Rect = node.get_layout_box().get_bounds();
                    assert!(
                        b.get_width() >= 120.0 && b.get_height() < 60.0,
                        "EuvSettingRow title '{expected_title}' must not collapse: {b:?}"
                    );
                    found_title = true;
                }
                stack.extend(tree.children_iter(nid));
            }
        }
        assert!(found_title, "missing title '{expected_title}'");
    };
    app.get_scene().with_read(
        |tree: &SceneTree| {
            check_row(tree, sw_row_id, "Dark Mode");
            check_row(tree, cb_row_id, "Auto Save");
            check_row(tree, seg_row_id, "Workspace Isolation");
        },
        (),
    );
}

#[test]
fn chat_message_thread_and_composer_cover_interactive_actions_auto_height_status_and_keys() {
    ReactiveRuntime::reset();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1024, 900).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("chat headless app");
    let user_text_sig: Signal<String> = Signal::new("Initial prompt".to_string());
    let user_stream_sig: Signal<bool> = Signal::new(false);
    let asst_text_sig: Signal<String> = Signal::new(
        "Check [docs](https://example.com) and [1].\n\n```rust\nfn demo() -> u32 { 7 }\n```"
            .to_string(),
    );
    let asst_stream_sig: Signal<bool> = Signal::new(false);
    let cite_sig: Signal<Vec<CitationSource>> = Signal::new(vec![CitationSource::new(
        1,
        "Ref".to_string(),
        "https://example.com/ref".to_string(),
        "Reference snippet".to_string(),
    )]);
    let copied_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let copied_user: Rc<RefCell<Vec<String>>> = Rc::clone(&copied_log);
    let copied_asst: Rc<RefCell<Vec<String>>> = Rc::clone(&copied_log);
    let regen_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let regen_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&regen_log);
    let fb_log: Rc<RefCell<Vec<(String, ChatFeedbackKind)>>> = Rc::new(RefCell::new(Vec::new()));
    let fb_cb: Rc<RefCell<Vec<(String, ChatFeedbackKind)>>> = Rc::clone(&fb_log);
    let link_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let link_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&link_log);
    let cite_log: Rc<RefCell<Vec<usize>>> = Rc::new(RefCell::new(Vec::new()));
    let cite_cb: Rc<RefCell<Vec<usize>>> = Rc::clone(&cite_log);
    let attach_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let attach_cb: Rc<Cell<usize>> = Rc::clone(&attach_clicks);
    let sent_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent_log);
    let stop_clicks: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let stop_cb: Rc<Cell<usize>> = Rc::clone(&stop_clicks);
    let thread_msgs: Signal<Vec<ChatMessageData>> = Signal::new(vec![
        ChatMessageData::new(
            "t1".to_string(),
            ChatRole::User,
            "User".to_string(),
            "09:00".to_string(),
            "Thread user prompt".to_string(),
        ),
        ChatMessageData::new(
            "t2".to_string(),
            ChatRole::Assistant,
            "Assistant".to_string(),
            "09:01".to_string(),
            "Thread reply\n\n```rust\nlet v: u32 = 1;\n```".to_string(),
        ),
    ]);
    let draft_sig: Signal<String> = Signal::new("Draft message".to_string());
    let composer_stream_sig: Signal<bool> = Signal::new(false);
    let status_sig: Signal<String> = Signal::new("Ready".to_string());
    let model_sig: Signal<usize> = Signal::new(0);
    let theme_mount: UiThemeState = theme_state.clone();
    let root_id: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let user_msg: NodeId =
            EuvChatMessage::new(ChatRole::User, user_text_sig, user_stream_sig, tokens)
                .message_id("u1")
                .timestamp("09:00")
                .token_usage("120 tok")
                .attachments(vec![ChatAttachment::new(
                    "notes.txt".to_string(),
                    "text/plain".to_string(),
                    String::new(),
                )])
                .on_copy(move |raw: &str| {
                    copied_user.borrow_mut().push(raw.to_string());
                })
                .mount();
        let asst_msg: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, asst_text_sig, asst_stream_sig, tokens)
                .message_id("a1")
                .timestamp("09:01")
                .token_usage("340 tok")
                .code_blocks_collapsed_by_default(true)
                .citations(cite_sig)
                .tool_calls(vec![
                    ChatToolCall::new(
                        "tc1".to_string(),
                        "search".to_string(),
                        "2 hits".to_string(),
                        ChatToolStatus::Succeeded,
                    ),
                    ChatToolCall::new(
                        "tc2".to_string(),
                        "lint".to_string(),
                        String::new(),
                        ChatToolStatus::Running,
                    ),
                ])
                .attachments(vec![ChatAttachment::new(
                    "report.md".to_string(),
                    "text/markdown".to_string(),
                    "4 KB".to_string(),
                )])
                .on_link_click(move |url: &str| {
                    link_cb.borrow_mut().push(url.to_string());
                })
                .on_citation_click(move |idx: usize, _: Option<&CitationSource>| {
                    cite_cb.borrow_mut().push(idx);
                })
                .on_copy(move |raw: &str| {
                    copied_asst.borrow_mut().push(raw.to_string());
                })
                .on_regenerate(move |mid: &str| {
                    regen_cb.borrow_mut().push(mid.to_string());
                })
                .on_feedback(move |mid: &str, kind: ChatFeedbackKind| {
                    fb_cb.borrow_mut().push((mid.to_string(), kind));
                })
                .mount();
        let auto_thread: NodeId = EuvChatThread::new(thread_msgs, tokens)
            .auto_height(true)
            .code_blocks_collapsed_by_default(true)
            .mount();
        let scroll_thread: NodeId = EuvChatThread::new(thread_msgs, tokens)
            .auto_height(false)
            .max_height(120.0)
            .code_blocks_collapsed_by_default(false)
            .mount();
        let composer: NodeId = EuvChatComposer::new(draft_sig, composer_stream_sig, tokens)
            .models(vec!["Alpha".to_string(), "Beta".to_string()])
            .selected_model(model_sig)
            .status_text(status_sig)
            .attachments(vec![
                ChatAttachment::new(
                    "clip.png".to_string(),
                    "image/png".to_string(),
                    "8 KB".to_string(),
                ),
                ChatAttachment::new(
                    "raw.bin".to_string(),
                    "application/octet-stream".to_string(),
                    String::new(),
                ),
            ])
            .on_attach(move || {
                attach_cb.set(attach_cb.get() + 1);
            })
            .on_send(move |txt: &str| {
                sent_cb.borrow_mut().push(txt.to_string());
            })
            .on_stop(move || {
                stop_cb.set(stop_cb.get() + 1);
            })
            .mount();
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { user_msg }
                { asst_msg }
                { auto_thread }
                { scroll_thread }
                { composer }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("chat frame 1");
    let _: bool = user_text_sig.set("Updated prompt".to_string());
    let _: bool = status_sig.set("2.4k tokens".to_string());
    let _: FrameStats = app.step_frame().expect("chat frame 2");
    let find_all_buttons = move |app_ref: &App, target_label: &str| -> Vec<NodeId> {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![root_id];
                let mut found: Vec<NodeId> = Vec::new();
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid)
                        && node.get_alive()
                        && node.a11y_props_ref().is_some_and(|a: &A11yProps| {
                            a.get_role() == A11yRole::Button && a.get_label() == target_label
                        })
                    {
                        found.push(nid);
                    }
                    for kid in tree.children_vec(nid).into_iter().rev() {
                        stack.push(kid);
                    }
                }
                found
            },
            Vec::new(),
        )
    };
    let top_children: Vec<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.children_vec(root_id), Vec::new());
    for &msg_root in top_children.iter().take(2) {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(msg_root).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerEnter)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(msg_root, EventKind::PointerEnter));
                }
            },
            (),
        );
    }
    let _: FrameStats = app.step_frame().expect("chat hover enter");
    for label in [
        CHAT_BTN_COPY,
        CHAT_BTN_REGENERATE,
        CHAT_BTN_GOOD,
        CHAT_BTN_BAD,
        CHAT_BTN_ATTACH,
        "Alpha",
    ] {
        for btn_id in find_all_buttons(&app, label).into_iter() {
            app.get_scene().with_read(
                |tree: &SceneTree| {
                    if let Some(h) = tree.get_node(btn_id).and_then(|n: &SceneNode| {
                        n.get_handlers()
                            .handler_for(&EventKind::Click(Point::default()))
                    }) && let Ok(mut f) = h.try_borrow_mut()
                    {
                        f(&Event::new(btn_id, EventKind::Click(Point::default())));
                    }
                },
                (),
            );
        }
        let _: FrameStats = app.step_frame().expect("chat btn click");
    }
    assert!(!copied_log.borrow().is_empty());
    assert_eq!(regen_log.borrow().as_slice(), &["a1".to_string()]);
    assert_eq!(fb_log.borrow().len(), 2);
    assert_eq!(attach_clicks.get(), 1);
    assert_eq!(model_sig.get_untracked(), 1);
    for &msg_root in top_children.iter().take(2) {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(msg_root).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerLeave)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(msg_root, EventKind::PointerLeave));
                }
            },
            (),
        );
    }
    let scroll_node_opt: Option<NodeId> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![top_children[3]];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid)
                    && matches!(node.get_kind(), NodeKind::ScrollView)
                {
                    return Some(nid);
                }
                for kid in tree.children_vec(nid).into_iter() {
                    stack.push(kid);
                }
            }
            None
        },
        None,
    );
    let scroll_nid: NodeId = scroll_node_opt.expect("scrollable chat thread");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            if let Some(h) = tree.get_node(scroll_nid).and_then(|n: &SceneNode| {
                n.get_handlers()
                    .handler_for(&EventKind::Scroll(Point::default()))
            }) && let Ok(mut f) = h.try_borrow_mut()
            {
                f(&Event::new(
                    scroll_nid,
                    EventKind::Scroll(Point::new(0.0, -40.0)),
                ));
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("thread unpin");
    for btn_id in find_all_buttons(&app, CHAT_BTN_JUMP_LATEST).into_iter() {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(btn_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(btn_id, EventKind::Click(Point::default())));
                }
            },
            (),
        );
    }
    let input_nid: NodeId = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| {
                let mut stack: Vec<NodeId> = vec![root_id];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid)
                        && matches!(node.get_kind(), NodeKind::Input(_))
                    {
                        return Some(nid);
                    }
                    for kid in tree.children_vec(nid).into_iter() {
                        stack.push(kid);
                    }
                }
                None
            },
            None,
        )
        .expect("composer input");
    app.get_scene().with_read(
        |tree: &SceneTree| {
            if let Some(h) = tree.get_node(input_nid).and_then(|n: &SceneNode| {
                n.get_handlers()
                    .handler_for(&EventKind::KeyDown(KeyCode::Enter, Modifiers::default()))
            }) && let Ok(mut f) = h.try_borrow_mut()
            {
                f(&Event::new(
                    input_nid,
                    EventKind::KeyDown(KeyCode::Enter, Modifiers::new(true, false, false, false)),
                ));
                f(&Event::new(
                    input_nid,
                    EventKind::KeyDown(KeyCode::Enter, Modifiers::default()),
                ));
            }
        },
        (),
    );
    assert_eq!(sent_log.borrow().as_slice(), &["Draft message".to_string()]);
    let _: bool = composer_stream_sig.set(true);
    let _: FrameStats = app.step_frame().expect("composer streaming");
    for btn_id in find_all_buttons(&app, CHAT_BTN_STOP).into_iter() {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(btn_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(btn_id, EventKind::Click(Point::default())));
                }
            },
            (),
        );
    }
    assert_eq!(stop_clicks.get(), 1);
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("chat dark theme switch");
}

#[test]
fn vscode_explorer_full_palette_manifest_git_status_and_row_interactions() {
    let cleaned: String = strip_jsonc(
        "{\n  // line comment\n  \"label\": \"a\\\"b // keep 中文\",\n  /* block comment */ \"arr\": [1, 2, ],\n  \"utf8\": \"你好\",\n}\n",
    );
    assert!(cleaned.contains("\"a\\\"b // keep 中文\""));
    assert!(cleaned.contains("[1, 2 ]"));
    assert_eq!(
        parse_vscode_hex_color("#abc"),
        Some(Color::rgb(0xAA, 0xBB, 0xCC))
    );
    assert_eq!(
        parse_vscode_hex_color("#abcd"),
        Some(Color::rgba(0xAA, 0xBB, 0xCC, 0xDD))
    );
    assert_eq!(
        parse_vscode_hex_color("#112233"),
        Some(Color::rgb(0x11, 0x22, 0x33))
    );
    assert_eq!(
        parse_vscode_hex_color("#11223388"),
        Some(Color::rgba(0x11, 0x22, 0x33, 0x88))
    );
    assert_eq!(parse_vscode_hex_color("#12"), None);
    assert_eq!(parse_vscode_hex_color("#zzzzzz"), None);
    let norm: PathBuf = normalize_rel_path(Path::new("/a/b/c"), "./../icons\\file_rust.svg");
    assert_eq!(norm, PathBuf::from("/a/b/icons/file_rust.svg"));
    let porcelain: &str = concat!(
        "?? untracked/u.rs\n",
        "!! ignored/i.log\n",
        "UU conflict/c.rs\n",
        "M  staged/s.rs\n",
        " M work/w.rs\n",
        "A  added/a.rs\n",
        "D  deleted/d.rs\n",
        "R  old.rs -> renamed/r.rs\n",
        "C  src.rs -> copied/cp.rs\n",
        " M \"quoted/my file.rs\"\n",
    );
    let git_map: BTreeMap<String, VscodeGitStatus> =
        VscodeIconTheme::parse_git_porcelain(porcelain);
    assert_eq!(
        git_map.get("untracked/u.rs"),
        Some(&VscodeGitStatus::Untracked)
    );
    assert_eq!(
        git_map.get("ignored/i.log"),
        Some(&VscodeGitStatus::Ignored)
    );
    assert_eq!(
        git_map.get("conflict/c.rs"),
        Some(&VscodeGitStatus::Conflicting)
    );
    assert_eq!(
        git_map.get("staged/s.rs"),
        Some(&VscodeGitStatus::StagedModified)
    );
    assert_eq!(git_map.get("work/w.rs"), Some(&VscodeGitStatus::Modified));
    assert_eq!(git_map.get("added/a.rs"), Some(&VscodeGitStatus::Added));
    assert_eq!(git_map.get("deleted/d.rs"), Some(&VscodeGitStatus::Deleted));
    assert_eq!(git_map.get("renamed/r.rs"), Some(&VscodeGitStatus::Renamed));
    assert_eq!(
        git_map.get("quoted/my file.rs"),
        Some(&VscodeGitStatus::Modified)
    );
    let full_theme_json: &str = r##"{
        "colors": {
            "sideBar.background": "#181a1f",
            "sideBarSectionHeader.background": "#1e2228",
            "sideBar.foreground": "#d0d7de",
            "sideBarSectionHeader.foreground": "#e6edf3",
            "icon.foreground": "#8b949e",
            "list.hoverBackground": "#21262d88",
            "list.activeSelectionBackground": "#264f78",
            "list.activeSelectionForeground": "#ffffff",
            "list.inactiveSelectionBackground": "#30363d",
            "tree.indentGuidesStroke": "#30363d",
            "gitDecoration.addedResourceForeground": "#3fb950",
            "gitDecoration.untrackedResourceForeground": "#56d364",
            "gitDecoration.modifiedResourceForeground": "#d29922",
            "gitDecoration.stageModifiedResourceForeground": "#e3b341",
            "gitDecoration.deletedResourceForeground": "#f85149",
            "gitDecoration.renamedResourceForeground": "#58a6ff",
            "gitDecoration.conflictingResourceForeground": "#bc8cff",
            "gitDecoration.ignoredResourceForeground": "#6e7681"
        }
    }"##;
    let _bad_pal: VscodeExplorerPalette =
        VscodeExplorerPalette::from_vscode_theme_json("not json", ThemeMode::Light);
    let _no_col_pal: VscodeExplorerPalette =
        VscodeExplorerPalette::from_vscode_theme_json("{}", ThemeMode::Dark);
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        let pal: VscodeExplorerPalette =
            VscodeExplorerPalette::from_vscode_theme_json(full_theme_json, mode)
                .with_surface_bg(Color::rgb(24, 26, 31), mode);
        for st in [
            VscodeGitStatus::Clean,
            VscodeGitStatus::Ignored,
            VscodeGitStatus::Untracked,
            VscodeGitStatus::Added,
            VscodeGitStatus::Modified,
            VscodeGitStatus::StagedModified,
            VscodeGitStatus::Renamed,
            VscodeGitStatus::Deleted,
            VscodeGitStatus::Conflicting,
        ] {
            let _: Color = pal.color_for_git_status(st);
        }
    }
    let tmp_dir: PathBuf = PathBuf::from(var("TMPDIR").unwrap_or("/tmp".to_string()))
        .join("euv_vscode_explorer_cov_test");
    let icons_dir: PathBuf = tmp_dir.join("icons");
    let ext_dir: PathBuf = tmp_dir.join("ext_pkg");
    let _: Result<(), _> = fs::create_dir_all(&icons_dir);
    let _: Result<(), _> = fs::create_dir_all(&ext_dir);
    let svg_path: PathBuf = icons_dir.join("sample.svg");
    let _: Result<(), _> = write(
        &svg_path,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><rect width=\"16\" height=\"16\" fill=\"#4f46e5\"/></svg>",
    );
    let _: Result<(), _> = write(
        ext_dir.join("package.json"),
        r#"{"contributes":{"languages":[{"id":"customlang","extensions":[".cust"],"filenames":["Custfile"]}]}}"#,
    );
    let manifest_json: &str = r#"{
        "iconDefinitions": {
            "_file": { "iconPath": "./icons/sample.svg" },
            "_folder": { "iconPath": "./icons/sample.svg" },
            "_folder_open": { "iconPath": "./icons/sample.svg" },
            "_root": { "iconPath": "./icons/sample.svg" },
            "_root_open": { "iconPath": "./icons/sample.svg" },
            "_dts": { "iconPath": "./icons/sample.svg" },
            "_cust": { "iconPath": "./icons/sample.svg" }
        },
        "file": "_file",
        "folder": "_folder",
        "folderExpanded": "_folder_open",
        "rootFolder": "_root",
        "rootFolderExpanded": "_root_open",
        "folderNames": { "src": "_folder" },
        "folderNamesExpanded": { "src": "_folder_open" },
        "fileNames": { "Cargo.toml": "_file" },
        "fileExtensions": { "d.ts": "_dts" },
        "languageIds": { "customlang": "_cust" },
        "light": {
            "file": "_file",
            "folder": "_folder",
            "folderExpanded": "_folder_open",
            "rootFolder": "_root",
            "rootFolderExpanded": "_root_open",
            "folderNames": { "src": "_folder" },
            "folderNamesExpanded": { "src": "_folder_open" },
            "fileNames": { "Cargo.toml": "_file" },
            "fileExtensions": { "d.ts": "_dts" },
            "languageIds": { "customlang": "_cust" }
        }
    }"#;
    let mut custom_theme: VscodeIconTheme =
        VscodeIconTheme::from_manifest_json("custom", &tmp_dir, manifest_json);
    custom_theme.load_language_contributions_from_dir(&tmp_dir);
    custom_theme.ingest_package_languages_json("invalid");
    assert!(
        custom_theme
            .resolve_folder_icon_path("root", false, true, ThemeMode::Light)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_folder_icon_path("root", true, true, ThemeMode::Dark)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_folder_icon_path("src", false, false, ThemeMode::Light)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_folder_icon_path("src", true, false, ThemeMode::Dark)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_file_icon_path("types.d.ts", ThemeMode::Light)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_file_icon_path("demo.cust", ThemeMode::Dark)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_file_icon_path("Custfile", ThemeMode::Light)
            .is_some()
    );
    assert!(
        custom_theme
            .resolve_file_icon_path("unknown.zzz", ThemeMode::Dark)
            .is_some()
    );
    assert!(VscodeIconTheme::rasterize_svg_icon(&svg_path, 16, false).is_some());
    assert!(VscodeIconTheme::rasterize_svg_icon(&svg_path, 16, true).is_some());
    assert!(VscodeIconTheme::rasterize_svg_icon(&tmp_dir.join("missing.svg"), 16, false).is_none());
    let mut dl: DisplayList = DisplayList::default();
    let guide_gray: Color = Color::rgb(128, 128, 128);
    VscodeIconTheme::draw_indent_guides(3, Rect::new(0.0, 0.0, 200.0, 22.0), &mut dl, guide_gray);
    draw_vscode_fallback_icon(
        true,
        false,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        guide_gray,
    );
    draw_vscode_fallback_icon(
        true,
        true,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        guide_gray,
    );
    draw_vscode_fallback_icon(
        false,
        false,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        &mut dl,
        guide_gray,
    );
    assert!(!dl.is_empty());
    let empty_theme: VscodeIconTheme = VscodeIconTheme::with_builtin_languages("empty");
    ReactiveRuntime::reset();
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(320, 400).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("vscode fallback app");
    let pal: VscodeExplorerPalette = VscodeExplorerPalette::eva_defaults(ThemeMode::Dark);
    let clicked: Rc<RefCell<Vec<(String, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let clicked_cb: Rc<RefCell<Vec<(String, bool)>>> = Rc::clone(&clicked);
    let root_id: NodeId = app.mount(move || {
        let rows: Vec<EuvVscodeExplorerRow> = vec![
            EuvVscodeExplorerRow::new(
                "src".to_string(),
                "src".to_string(),
                String::new(),
                0,
                true,
                true,
                VscodeGitStatus::Modified,
            ),
            EuvVscodeExplorerRow::new(
                "src/lib.rs".to_string(),
                "lib.rs".to_string(),
                "M".to_string(),
                1,
                false,
                false,
                VscodeGitStatus::Modified,
            ),
            EuvVscodeExplorerRow::new(
                "docs".to_string(),
                "docs".to_string(),
                String::new(),
                0,
                true,
                false,
                VscodeGitStatus::Untracked,
            ),
            EuvVscodeExplorerRow::new(
                "bad.rs".to_string(),
                "bad.rs".to_string(),
                "!".to_string(),
                2,
                false,
                false,
                VscodeGitStatus::Conflicting,
            ),
        ];
        let mounted: Vec<NodeId> = VscodeIconTheme::mount_explorer_rows(
            &rows,
            Some("src/lib.rs"),
            ThemeMode::Dark,
            pal,
            &empty_theme,
            move |p: &str, is_d: bool| {
                clicked_cb.borrow_mut().push((p.to_string(), is_d));
            },
        );
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Column)
        };
        let host: NodeId = view! {
            column {
                style: col_st
            }
        };
        Context::current().append_many(host, mounted.as_slice());
        host
    });
    let _: FrameStats = app.step_frame().expect("fallback explorer frame");
    let kids: Vec<NodeId> = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.children_vec(root_id), Vec::new());
    for &row_id in kids.iter() {
        app.get_scene().with_read(
            |tree: &SceneTree| {
                if let Some(h) = tree.get_node(row_id).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerEnter)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(row_id, EventKind::PointerEnter));
                }
                if let Some(h) = tree.get_node(row_id).and_then(|n: &SceneNode| {
                    n.get_handlers().handler_for(&EventKind::PointerLeave)
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(row_id, EventKind::PointerLeave));
                }
                if let Some(h) = tree.get_node(row_id).and_then(|n: &SceneNode| {
                    n.get_handlers()
                        .handler_for(&EventKind::Click(Point::default()))
                }) && let Ok(mut f) = h.try_borrow_mut()
                {
                    f(&Event::new(row_id, EventKind::Click(Point::default())));
                }
            },
            (),
        );
    }
    let _: FrameStats = app.step_frame().expect("fallback explorer clicks");
    assert_eq!(clicked.borrow().len(), 4);
    let _: Result<(), _> = fs::remove_dir_all(&tmp_dir);
}

#[test]
fn floating_dropdowns_zero_layout_shift_zero_close_void_and_escape_card_clip() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(960, 760)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless floating dropdown app");
    let sel_idx: Signal<usize> = Signal::new(0);
    let sel_open: Signal<bool> = Signal::new(false);
    let dd_open: Signal<bool> = Signal::new(false);
    let pop_open: Signal<bool> = Signal::new(false);
    let combo_idx: Signal<usize> = Signal::new(0);
    let combo_open: Signal<bool> = Signal::new(false);
    let date_day: Signal<u32> = Signal::new(12);
    let date_open: Signal<bool> = Signal::new(false);
    let ctx_open: Signal<bool> = Signal::new(false);
    let hover_open: Signal<bool> = Signal::new(false);
    let multi_sel: Signal<Vec<usize>> = Signal::new(vec![0]);
    let multi_open: Signal<bool> = Signal::new(false);
    let rich_val: Signal<String> = Signal::new("opt_a".to_string());
    let rich_open: Signal<bool> = Signal::new(false);
    let casc_path: Signal<Vec<String>> = Signal::new(Vec::new());
    let casc_open: Signal<bool> = Signal::new(false);
    type FloatingDropdownCase = (&'static str, Signal<bool>, NodeId, NodeId, bool, bool);
    type FloatingDropdownCases = Rc<RefCell<Vec<FloatingDropdownCase>>>;
    let widget_refs: FloatingDropdownCases = Rc::new(RefCell::new(Vec::new()));
    let refs_mount: FloatingDropdownCases = Rc::clone(&widget_refs);
    let _: NodeId = app.mount(move || {
        let mut cards: Vec<NodeId> = Vec::with_capacity(10);
        let mk_card = move |widget_id: NodeId, marker_label: &str| -> (NodeId, NodeId) {
            let mut marker_id: NodeId = NodeId::default();
            let marker_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(28.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            };
            let txt_st: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Color(tokens.get_palette().get_foreground())
            };
            let inner_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let body: NodeId = view! {
                column {
                    style: inner_st
                    { widget_id }
                    row {
                        node_ref: marker_id
                        style: marker_st
                        text {
                            style: txt_st
                            { marker_label }
                        }
                    }
                }
            };
            let card: NodeId = EuvCard::new("Card".to_string(), tokens)
                .children(vec![body])
                .mount();
            (card, marker_id)
        };
        let sel_w: NodeId = EuvSelect::new(
            vec!["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
            sel_idx,
            sel_open,
            tokens,
        )
        .mount();
        let (sel_card, sel_marker): (NodeId, NodeId) = mk_card(sel_w, "below-select");
        cards.push(sel_card);
        refs_mount
            .borrow_mut()
            .push(("EuvSelect", sel_open, sel_w, sel_marker, true, true));
        let dd_w: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec![
                "Edit".to_string(),
                "Duplicate".to_string(),
                "Archive".to_string(),
            ],
            tokens,
        )
        .open(dd_open)
        .mount();
        let (dd_card, dd_marker): (NodeId, NodeId) = mk_card(dd_w, "below-dropdown");
        cards.push(dd_card);
        refs_mount
            .borrow_mut()
            .push(("EuvDropdown", dd_open, dd_w, dd_marker, true, true));
        let pop_trig: NodeId = EuvButton::new("Open Popover".to_string(), tokens)
            .outline()
            .small()
            .on_click(move |_: &Event| {
                let _: bool = pop_open.set(!pop_open.get_untracked());
            })
            .mount();
        let pop_txt_st: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Color(tokens.get_palette().get_foreground())
        };
        let pop_body: NodeId = view! {
            text {
                style: pop_txt_st
                { "Popover floating content" }
            }
        };
        let pop_w: NodeId = EuvPopover::new(pop_open, pop_trig, pop_body, tokens).mount();
        let (pop_card, pop_marker): (NodeId, NodeId) = mk_card(pop_w, "below-popover");
        cards.push(pop_card);
        refs_mount
            .borrow_mut()
            .push(("EuvPopover", pop_open, pop_w, pop_marker, false, true));
        let combo_w: NodeId = EuvCombobox::new(
            vec!["Rust".to_string(), "Zig".to_string(), "Gleam".to_string()],
            combo_idx,
            combo_open,
            tokens,
        )
        .mount();
        let (combo_card, combo_marker): (NodeId, NodeId) = mk_card(combo_w, "below-combobox");
        cards.push(combo_card);
        refs_mount.borrow_mut().push((
            "EuvCombobox",
            combo_open,
            combo_w,
            combo_marker,
            true,
            true,
        ));
        let date_w: NodeId =
            EuvDatePicker::new("Nov 2026".to_string(), date_day, date_open, tokens).mount();
        let (date_card, date_marker): (NodeId, NodeId) = mk_card(date_w, "below-datepicker");
        cards.push(date_card);
        refs_mount
            .borrow_mut()
            .push(("EuvDatePicker", date_open, date_w, date_marker, true, true));
        let ctx_w: NodeId = EuvContextMenu::new(
            "Surface".to_string(),
            vec!["Copy".to_string(), "Inspect".to_string()],
            tokens,
        )
        .open(ctx_open)
        .mount();
        let (ctx_card, ctx_marker): (NodeId, NodeId) = mk_card(ctx_w, "below-context-menu");
        cards.push(ctx_card);
        refs_mount
            .borrow_mut()
            .push(("EuvContextMenu", ctx_open, ctx_w, ctx_marker, true, true));
        let hover_w: NodeId = EuvHoverCard::new("@euv".to_string(), "Euv UI".to_string(), tokens)
            .description("Native Rust UI")
            .open(hover_open)
            .mount();
        let (hover_card, hover_marker): (NodeId, NodeId) = mk_card(hover_w, "below-hover-card");
        cards.push(hover_card);
        refs_mount.borrow_mut().push((
            "EuvHoverCard",
            hover_open,
            hover_w,
            hover_marker,
            false,
            false,
        ));
        let multi_w: NodeId = EuvMultiSelect::new(
            vec![
                "Web".to_string(),
                "Desktop".to_string(),
                "Mobile".to_string(),
            ],
            multi_sel,
            multi_open,
            tokens,
        )
        .mount();
        let (multi_card, multi_marker): (NodeId, NodeId) = mk_card(multi_w, "below-multi-select");
        cards.push(multi_card);
        refs_mount.borrow_mut().push((
            "EuvMultiSelect",
            multi_open,
            multi_w,
            multi_marker,
            true,
            true,
        ));
        let rich_w: NodeId = EuvRichSelect::new(
            vec![
                EuvRichSelectOption::new("opt_a".to_string(), "Alpha Plan".to_string()),
                EuvRichSelectOption::new("opt_b".to_string(), "Beta Plan".to_string()),
            ],
            rich_val,
            rich_open,
            tokens,
        )
        .mount();
        let (rich_card, rich_marker): (NodeId, NodeId) = mk_card(rich_w, "below-rich-select");
        cards.push(rich_card);
        refs_mount
            .borrow_mut()
            .push(("EuvRichSelect", rich_open, rich_w, rich_marker, true, true));
        let casc_w: NodeId = EuvCascader::new(
            vec![
                EuvCascaderOption::new("us".to_string(), "United States".to_string()).child(
                    EuvCascaderOption::new("ca".to_string(), "California".to_string()),
                ),
            ],
            casc_path,
            casc_open,
            tokens,
        )
        .mount();
        let (casc_card, casc_marker): (NodeId, NodeId) = mk_card(casc_w, "below-cascader");
        cards.push(casc_card);
        refs_mount
            .borrow_mut()
            .push(("EuvCascader", casc_open, casc_w, casc_marker, true, true));
        let grid_st: Style = style! {
            Layout::GridColumns(GridTracks::Count(2))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
        };
        let host: NodeId = view! {
            grid {
                style: grid_st
            }
        };
        Context::current().append_many(host, cards.as_slice());
        host
    });
    let _: FrameStats = app.step_frame().expect("initial floating dropdown frame");
    let cases: Vec<FloatingDropdownCase> = widget_refs.borrow().clone();
    for (name, open_sig, widget_id, marker_id, match_width, has_backdrop) in cases.into_iter() {
        let base_marker_y: f32 = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.node_screen_bounds(marker_id)
                    .unwrap_or_default()
                    .get_y()
            },
            0.0,
        );
        let _: bool = open_sig.set(true);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                for _ in 0..5 {
                    let _: bool = tree.tick_transitions(0.05);
                }
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("open floating dropdown frame");
        let (open_marker_y, is_portal, disp_open, pe_open, trig_b, pop_b): (
            f32,
            bool,
            Display,
            PointerEvents,
            Rect,
            Rect,
        ) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(widget_id);
                let pop_node: &SceneNode = tree.get_node(kids[1]).expect("popup node");
                (
                    tree.node_screen_bounds(marker_id)
                        .unwrap_or_default()
                        .get_y(),
                    matches!(pop_node.get_kind(), NodeKind::Portal),
                    pop_node.style_ref().get_layout().get_display(),
                    pop_node.style_ref().get_paint().get_pointer_events(),
                    tree.node_screen_bounds(kids[0]).unwrap_or_default(),
                    tree.node_screen_bounds(kids[1]).unwrap_or_default(),
                )
            },
            (
                0.0,
                false,
                Display::None,
                PointerEvents::None,
                Rect::default(),
                Rect::default(),
            ),
        );
        assert!(
            (open_marker_y - base_marker_y).abs() <= 0.01,
            "{name} shifted sibling below on open: before={base_marker_y} after={open_marker_y}"
        );
        assert!(
            is_portal,
            "{name} popup must mount as NodeKind::Portal to escape EuvCard Overflow::Hidden"
        );
        assert_eq!(disp_open, Display::Flex, "{name} popup must be visible");
        assert_eq!(
            pe_open,
            PointerEvents::Auto,
            "{name} popup must accept pointer events when open"
        );
        assert!(
            pop_b.get_width() > 40.0 && pop_b.get_height() > 20.0,
            "{name} popup must have non-zero screen bounds: {pop_b:?}"
        );
        assert!(
            pop_b.get_x() >= 0.0 && pop_b.right() <= 961.0 && pop_b.get_y() >= 0.0,
            "{name} popup must be clamped within viewport: {pop_b:?}"
        );
        if match_width {
            assert!(
                (pop_b.get_width() - trig_b.get_width()).abs() <= 1.0,
                "{name} popup width ({}) must align 1:1 with trigger width ({})",
                pop_b.get_width(),
                trig_b.get_width()
            );
        }
        let _: bool = open_sig.set(false);
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let _: bool = tree.tick_transitions(0.04);
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("mid-exit floating dropdown frame");
        let (mid_marker_y, mid_pe): (f32, PointerEvents) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(widget_id);
                let pop_node: &SceneNode = tree.get_node(kids[1]).expect("popup node");
                (
                    tree.node_screen_bounds(marker_id)
                        .unwrap_or_default()
                        .get_y(),
                    pop_node.style_ref().get_paint().get_pointer_events(),
                )
            },
            (0.0, PointerEvents::Auto),
        );
        assert!(
            (mid_marker_y - base_marker_y).abs() <= 0.01,
            "{name} propped up blank void during close transition: before={base_marker_y} mid={mid_marker_y}"
        );
        assert_eq!(
            mid_pe,
            PointerEvents::None,
            "{name} must disable pointer events during close animation"
        );
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                for _ in 0..6 {
                    let _: bool = tree.tick_transitions(0.05);
                }
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("settled floating dropdown frame");
        let (end_marker_y, end_disp): (f32, Display) = app.get_scene().with_read(
            |tree: &SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(widget_id);
                let pop_node: &SceneNode = tree.get_node(kids[1]).expect("popup node");
                (
                    tree.node_screen_bounds(marker_id)
                        .unwrap_or_default()
                        .get_y(),
                    pop_node.style_ref().get_layout().get_display(),
                )
            },
            (0.0, Display::Flex),
        );
        assert!(
            (end_marker_y - base_marker_y).abs() <= 0.01,
            "{name} shifted sibling after close settled: before={base_marker_y} end={end_marker_y}"
        );
        assert_eq!(
            end_disp,
            Display::None,
            "{name} popup must hide after close transition completes"
        );
        if has_backdrop {
            let _: bool = open_sig.set(true);
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for _ in 0..5 {
                        let _: bool = tree.tick_transitions(0.05);
                    }
                },
                (),
            );
            let _: FrameStats = app.step_frame().expect("reopen for backdrop test");
            click_point_in_ui(&mut app, Point::new(2.0, 2.0));
            let _: FrameStats = app.step_frame().expect("backdrop dismiss frame");
            assert!(
                !open_sig.get_untracked(),
                "{name} must dismiss when clicking outside on transparent portal backdrop"
            );
            app.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for _ in 0..6 {
                        let _: bool = tree.tick_transitions(0.05);
                    }
                },
                (),
            );
            let _: FrameStats = app.step_frame().expect("backdrop settle frame");
        }
    }
}

#[test]
fn floating_portal_flip_above_resize_escape_and_form_input_variants_coverage() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    EuvOverlayStack::clear();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg
        .get_mut_window()
        .set_size(480, 260)
        .set_render(RenderConfig::software());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless flip portal app");
    let sel_idx: Signal<usize> = Signal::new(0);
    let sel_open: Signal<bool> = Signal::new(false);
    let in_sm: Signal<String> = Signal::new("sm".to_string());
    let in_md: Signal<String> = Signal::new("md".to_string());
    let in_lg: Signal<String> = Signal::new("lg".to_string());
    let sel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sel_mount: Rc<Cell<NodeId>> = Rc::clone(&sel_ref);
    let theme_mount: UiThemeState = theme_state.clone();
    let _: NodeId = app.mount(move || {
        provide_theme(theme_mount);
        let inp1: NodeId = EuvInput::new(in_sm, "small".to_string(), tokens)
            .size(EuvInputSize::Sm)
            .disabled(true)
            .mount();
        let inp2: NodeId = EuvInput::new(in_md, "medium".to_string(), tokens)
            .size(EuvInputSize::Md)
            .password(true)
            .mount();
        let custom_st: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let inp3: NodeId = EuvInput::new(in_lg, "large".to_string(), tokens)
            .size(EuvInputSize::Lg)
            .style(custom_st)
            .mount();
        let spacer_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(110.0))
        };
        let sel_w: NodeId = EuvSelect::new(
            vec![
                "Opt 1".to_string(),
                "Opt 2".to_string(),
                "Opt 3".to_string(),
                "Opt 4".to_string(),
            ],
            sel_idx,
            sel_open,
            tokens,
        )
        .mount();
        sel_mount.set(sel_w);
        let host_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
        };
        view! {
            column {
                style: host_st
                { inp1 }
                { inp2 }
                { inp3 }
                view {
                    style: spacer_st
                }
                { sel_w }
            }
        }
    });
    let _: FrameStats = app.step_frame().expect("flip initial frame");
    let _: bool = sel_open.set(true);
    let _: FrameStats = app.step_frame().expect("flip open above frame");
    let (trig_b, pop_b): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let kids: Vec<NodeId> = tree.children_vec(sel_ref.get());
            (
                tree.node_screen_bounds(kids[0]).unwrap_or_default(),
                tree.node_screen_bounds(kids[1]).unwrap_or_default(),
            )
        },
        (Rect::default(), Rect::default()),
    );
    assert!(pop_b.get_y() < trig_b.get_y());
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Resized(wid, 600, 320, 1.0));
    let _: FrameStats = app.step_frame().expect("resize while portal open frame");
    let bd_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(sel_ref.get())[2],
        NodeId::default(),
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let esc: Event = Event::new(
                bd_id,
                EventKind::KeyDown(KeyCode::Escape, Modifiers::default()),
            );
            if let Some(h) = tree
                .get_node(bd_id)
                .and_then(|n: &SceneNode| n.get_handlers().handler_for(esc.get_kind()))
                && let Ok(mut f) = h.try_borrow_mut()
            {
                f(&esc);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("escape dismiss backdrop frame");
    assert!(!sel_open.get_untracked());
    let _: bool = sel_open.set(true);
    let _: FrameStats = app.step_frame().expect("reopen for trigger key dismiss");
    let trig_id: NodeId = app.get_scene().with_read(
        |tree: &SceneTree| tree.children_vec(sel_ref.get())[0],
        NodeId::default(),
    );
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let back: Event = Event::new(
                trig_id,
                EventKind::KeyDown(KeyCode::Back, Modifiers::default()),
            );
            if let Some(h) = tree
                .get_node(trig_id)
                .and_then(|n: &SceneNode| n.get_handlers().handler_for(back.get_kind()))
                && let Ok(mut f) = h.try_borrow_mut()
            {
                f(&back);
            }
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("back key dismiss trigger frame");
    assert!(!sel_open.get_untracked());
    let _: bool = theme_state.get_mode().set_if_changed(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dark theme input variants frame");
}

#[test]
fn theme_mode_preference_persistence_across_restart_and_live_system_color_scheme_sync() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    for scheme in DesignScheme::all().into_iter() {
        assert_eq!(DesignScheme::from_str_id(scheme.as_str()), Some(scheme));
        assert_eq!(
            DesignScheme::from_str_id(&format!("  {}  ", scheme.as_str().to_uppercase())),
            Some(scheme)
        );
    }
    assert_eq!(DesignScheme::from_str_id("nonexistent_scheme"), None);
    let all_prefs: [ThemeModePreference; 3] = ThemeModePreference::all();
    assert_eq!(
        all_prefs,
        [
            ThemeModePreference::System,
            ThemeModePreference::Light,
            ThemeModePreference::Dark,
        ]
    );
    for pref in all_prefs.into_iter() {
        assert_eq!(ThemeModePreference::from_str_id(pref.as_str()), Some(pref));
        assert!(!pref.display_label().is_empty());
    }
    assert_eq!(ThemeModePreference::from_str_id("unknown"), None);
    assert_eq!(ThemeModePreference::System.resolve(false), ThemeMode::Light);
    assert_eq!(ThemeModePreference::System.resolve(true), ThemeMode::Dark);
    assert_eq!(ThemeModePreference::Light.resolve(true), ThemeMode::Light);
    assert_eq!(ThemeModePreference::Dark.resolve(false), ThemeMode::Dark);
    assert_eq!(
        ThemeModePreference::System.cycle(),
        ThemeModePreference::Light
    );
    assert_eq!(
        ThemeModePreference::Light.cycle(),
        ThemeModePreference::Dark
    );
    assert_eq!(
        ThemeModePreference::Dark.cycle(),
        ThemeModePreference::System
    );
    let mut custom_prefs: UiPersistedPrefs = UiPersistedPrefs::default();
    let _: &mut UiPersistedPrefs = custom_prefs
        .set_scheme(DesignScheme::Cupertino)
        .set_mode_preference(ThemeModePreference::Dark)
        .set_locale("zh-CN\n\r".to_string())
        .set_sidebar_collapsed(true)
        .set_compact_density(true);
    let encoded: String = custom_prefs.encode();
    let decoded: UiPersistedPrefs =
        UiPersistedPrefs::decode(&format!("{encoded}\n\nfuture_unknown=abc"))
            .expect("decode valid prefs with unknown key");
    assert_eq!(decoded.get_scheme(), DesignScheme::Cupertino);
    assert_eq!(decoded.get_mode_preference(), ThemeModePreference::Dark);
    assert_eq!(decoded.get_locale(), "zh-CN");
    assert!(decoded.get_sidebar_collapsed());
    assert!(decoded.get_compact_density());
    assert!(UiPersistedPrefs::decode("").is_none());
    assert!(UiPersistedPrefs::decode("malformed_no_equals").is_none());
    assert!(UiPersistedPrefs::decode("v=0\nscheme=shadcn").is_none());
    assert!(UiPersistedPrefs::decode("scheme=not_a_scheme").is_none());
    assert!(UiPersistedPrefs::decode("mode=not_a_mode").is_none());
    assert!(UiPersistedPrefs::decode("unknown_only=1").is_none());
    let shared_storage: PlatformStorageHandle = PlatformStorageHandle::in_memory();
    let mut cfg1: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg1
        .get_mut_window()
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let platform1: HeadlessPlatform = {
        let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = item_val.set_storage(shared_storage.clone());
        item_val
    }
    .with_system_dark_mode(false);
    let mut app1: App = App::with_platform(cfg1, Box::new(platform1)).expect("app1 with storage");
    let theme1: UiThemeState =
        UiThemeState::new_with_preference(DesignScheme::Shadcn, ThemeModePreference::System, false);
    let theme1_mount: UiThemeState = theme1.clone();
    let _: NodeId = app1.mount(move || {
        let ctx: Context = Context::current();
        let (loaded, persist_fx): (UiPersistedPrefs, Effect) =
            theme1_mount.enable_persistence(&ctx, UI_PREFS_DEFAULT_STORAGE_KEY);
        assert_eq!(loaded.get_scheme(), DesignScheme::Shadcn);
        assert_eq!(loaded.get_mode_preference(), ThemeModePreference::System);
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let root: NodeId = view! {
            column {
                style: root_st
            }
        };
        let (sc, _): (Scope, Effect) = Scope::run(|_: Scope| persist_fx);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, sc);
            },
            (),
        );
        root
    });
    let _: FrameStats = app1.step_frame().expect("app1 initial frame");
    assert_eq!(theme1.get_mode().get_untracked(), ThemeMode::Light);
    let wid1: WindowId = app1.get_window_state().get_id();
    app1.dispatch_window_event(WindowEvent::ThemeChanged(wid1, ThemeMode::Dark));
    let _: FrameStats = app1.step_frame().expect("app1 os dark switch");
    assert_eq!(
        theme1.get_mode().get_untracked(),
        ThemeMode::Dark,
        "System preference must follow live OS Dark change"
    );
    app1.dispatch_window_event(WindowEvent::ThemeChanged(wid1, ThemeMode::Light));
    let _: FrameStats = app1.step_frame().expect("app1 os light switch");
    assert_eq!(
        theme1.get_mode().get_untracked(),
        ThemeMode::Light,
        "System preference must follow live OS Light change"
    );
    theme1.cycle_mode_preference(false);
    assert_eq!(
        theme1.get_mode_preference().get_untracked(),
        ThemeModePreference::Light
    );
    theme1.toggle_mode();
    assert_eq!(theme1.get_mode().get_untracked(), ThemeMode::Dark);
    assert_eq!(
        theme1.get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
    theme1.select_scheme(DesignScheme::Cupertino);
    let _: FrameStats = app1
        .step_frame()
        .expect("app1 persist explicit dark cupertino");
    app1.dispatch_window_event(WindowEvent::ThemeChanged(wid1, ThemeMode::Light));
    let _: FrameStats = app1
        .step_frame()
        .expect("app1 os light ignored when locked dark");
    assert_eq!(
        theme1.get_mode().get_untracked(),
        ThemeMode::Dark,
        "Explicit Dark override must ignore OS Light change"
    );
    drop(app1);
    ReactiveRuntime::reset();
    clear_provided_theme();
    let mut cfg2: AppConfig = AppConfig::default();
    let _: &mut WindowConfig = cfg2
        .get_mut_window()
        .set_size(640, 480)
        .set_render(RenderConfig::software());
    let platform2: HeadlessPlatform = {
        let mut item_val: HeadlessPlatform = HeadlessPlatform::default();
        let _: &mut HeadlessPlatform = item_val.set_storage(shared_storage);
        item_val
    }
    .with_system_dark_mode(false);
    let mut app2: App = App::with_platform(cfg2, Box::new(platform2)).expect("app2 restarted");
    let theme2: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let theme2_mount: UiThemeState = theme2.clone();
    let _: NodeId = app2.mount(move || {
        let ctx: Context = Context::current();
        let (loaded, persist_fx): (UiPersistedPrefs, Effect) =
            theme2_mount.enable_persistence(&ctx, UI_PREFS_DEFAULT_STORAGE_KEY);
        assert_eq!(loaded.get_scheme(), DesignScheme::Cupertino);
        assert_eq!(loaded.get_mode_preference(), ThemeModePreference::Dark);
        let bind_fx: Effect = theme2_mount.bind_system_color_scheme(&ctx);
        let root_st: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        let root: NodeId = view! {
            column {
                style: root_st
            }
        };
        let (sc, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = bind_fx;
            persist_fx
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, sc);
            },
            (),
        );
        root
    });
    let _: FrameStats = app2.step_frame().expect("app2 restored frame");
    assert_eq!(theme2.get_scheme().get_untracked(), DesignScheme::Cupertino);
    assert_eq!(theme2.get_mode().get_untracked(), ThemeMode::Dark);
    assert_eq!(
        theme2.get_mode_preference().get_untracked(),
        ThemeModePreference::Dark
    );
}

#[test]
fn ui_panic_free_nan_zoom_inverted_slider_reentrant_vlist_and_nan_chart_sort() {
    ReactiveRuntime::reset();
    let zoom_nan: EuvChartZoomSlice = compute_zoom_slice(100, f32::NAN, f32::NAN);
    assert!(zoom_nan.get_start_pct().is_finite() && zoom_nan.get_end_pct().is_finite());
    let dz_nan: EuvChartDataZoom = EuvChartDataZoom::default().range(f32::NAN, f32::NAN);
    assert!(dz_nan.get_start_pct().is_finite() && dz_nan.get_end_pct().is_finite());
    let mut chart_state: EuvChartState = EuvChartState::default();
    chart_state.set_zoom(f32::NAN, f32::NAN, f32::NAN);
    assert!(chart_state.get_zoom_start_pct().is_finite());
    assert!(chart_state.get_zoom_end_pct().is_finite());
    assert!(!chart_state.zoom_by_wheel(f32::NAN, f32::NAN, f32::NAN));
    let _: bool = chart_state.zoom_by_wheel(-1.0, f32::NAN, f32::NAN);
    assert!(!chart_state.pan_by_pct(f32::NAN));
    let mut metrics: ShellViewportMetrics = ShellViewportMetrics::new(
        200.0,
        560.0,
        SafeAreaInsets::new(0.0, 44.0, 0.0, 0.0),
        true,
        false,
        false,
        true,
    );
    let chrome_layout: ResolvedChromeLayout = SideSafeRailStrategy.resolve(&metrics);
    assert!(chrome_layout.get_dock_left().is_finite());
    let _: &mut ShellViewportMetrics = metrics.set_viewport_width(0.0).set_viewport_height(0.0);
    let zero_chrome: ResolvedChromeLayout = SideSafeRailStrategy.resolve(&metrics);
    assert!(zero_chrome.get_dock_width().is_finite());
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 420).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tokens: ThemeTokens = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light)
        .get_tokens()
        .get();
    let slider_inv_sig: Signal<f32> = Signal::new(50.0);
    let slider_nan_sig: Signal<f32> = Signal::new(f32::NAN);
    let vlist_scroll: Signal<f32> = Signal::new(0.0);
    let vlist_heights: Rc<RefCell<FenwickHeightTree>> =
        Rc::new(RefCell::new(FenwickHeightTree::from_heights(vec![
            24.0, 32.0, 40.0,
        ])));
    let mut vlist: EuvVirtualList = EuvVirtualList::new(3, 24.0, vlist_scroll, tokens);
    let _: &mut EuvVirtualList = vlist.set_variable_heights(Some(Rc::clone(&vlist_heights)));
    {
        let _active_borrow: RefMut<'_, FenwickHeightTree> = vlist_heights.borrow_mut();
        assert_eq!(vlist.max_scroll_y(), 0.0);
        let _: (usize, usize) = vlist.visible_range();
    }
    vlist.scroll_by(f32::NAN);
    assert!(vlist_scroll.get_untracked().is_finite());
    let md_sig: Signal<String> = Signal::new("Hello 😀 中文".to_string());
    let md_sig_mount: Signal<String> = md_sig;
    let md_stream: Signal<bool> = Signal::new(true);
    let mut funnel_opt: EuvChartOption = EuvChartOption::default();
    let _: &mut EuvChartOption = funnel_opt.set_series(vec![EuvChartSeries::new(
        "Funnel",
        EuvChartSeriesData::Funnel(
            EuvChartFunnelSeries::new(vec![
                EuvChartFunnelStage::new("A", f32::NAN),
                EuvChartFunnelStage::new("B", 20.0),
                EuvChartFunnelStage::new("C", 80.0),
            ])
            .sort(EuvChartFunnelSort::Descending),
        ),
    )]);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = Context::current();
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(8.0))
        };
        let slider_inv: EuvSlider = EuvSlider::new(slider_inv_sig, 100.0, 0.0, tokens);
        let slider_nan: EuvSlider = EuvSlider::new(slider_nan_sig, f32::NAN, f32::NAN, tokens);
        let chart_node: NodeId = EuvEChart::new(funnel_opt.clone(), tokens).mount();
        let md_node: NodeId = EuvStreamingMarkdown::new(md_sig_mount, md_stream, tokens).mount();
        let root: NodeId = ctx.view(root_st);
        ctx.append(root, slider_inv.mount());
        ctx.append(root, slider_nan.mount());
        ctx.append(root, chart_node);
        ctx.append(root, md_node);
        root
    });
    let _: FrameStats = app.step_frame().expect("nan and inverted ui frame");
    let _: bool = md_sig.set("Hello 😀 中文\n\n- item 🚀".to_string());
    let _: bool = md_stream.set(false);
    let _: FrameStats = app.step_frame().expect("streaming markdown emoji frame");
}

#[test]
fn round4_tooltip_portal_zero_reflow_hovercard_escape_and_live_theme_hover_styles() {
    ReactiveRuntime::reset();
    clear_provided_theme();
    let theme_state: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = theme_state.current_tokens();
    let hc_open: Signal<bool> = Signal::new(false);
    let coll_open: Signal<bool> = Signal::new(false);
    let mb_active: Signal<Option<usize>> = Signal::new(None);
    let ns_sel: Signal<usize> = Signal::new(0);
    let acc_open: Signal<Option<usize>> = Signal::new(None);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(900, 700).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let tip_wrap_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hc_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let coll_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mb_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ns_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let acc_root_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tw_c: Rc<Cell<NodeId>> = Rc::clone(&tip_wrap_cell);
    let sib_c: Rc<Cell<NodeId>> = Rc::clone(&sibling_cell);
    let hc_c: Rc<Cell<NodeId>> = Rc::clone(&hc_root_cell);
    let coll_c: Rc<Cell<NodeId>> = Rc::clone(&coll_root_cell);
    let mb_c: Rc<Cell<NodeId>> = Rc::clone(&mb_root_cell);
    let ns_c: Rc<Cell<NodeId>> = Rc::clone(&ns_root_cell);
    let acc_c: Rc<Cell<NodeId>> = Rc::clone(&acc_root_cell);
    let theme_mount: UiThemeState = theme_state.clone();
    let mount_fn = move || -> NodeId {
        let mut ctx: Context = Context::current();
        provide_theme(theme_mount.clone());
        let trigger: NodeId = EuvButton::new("Info".to_string(), tokens).mount();
        let tip_wrap: NodeId =
            EuvTooltip::new("Floating hint".to_string(), trigger, tokens).mount();
        let sib_st: Style = style! {
            Height::Size(Length::Number(32.0))
            Width::Size(Length::Number(200.0))
        };
        let sibling: NodeId = ctx.view(sib_st);
        let hc: NodeId = EuvHoverCard::new("@euv".to_string(), "Euv UI".to_string(), tokens)
            .description("Native portal card".to_string())
            .open(hc_open)
            .mount();
        let coll_body: NodeId = ctx.text("Body".to_string(), Style::default());
        let coll: NodeId =
            EuvCollapsible::new(coll_open, "Details".to_string(), coll_body, tokens).mount();
        let mb: NodeId = EuvMenubar::new(
            vec!["File".to_string(), "Edit".to_string()],
            mb_active,
            tokens,
        )
        .mount();
        let ns: NodeId =
            EuvNativeSelect::new(vec!["Rust".to_string(), "Wasm".to_string()], ns_sel, tokens)
                .mount();
        let acc: NodeId = EuvAccordion::new(
            vec![
                EuvAccordionItem::new("Q1".to_string(), "A1".to_string()),
                EuvAccordionItem::new("Q2".to_string(), "A2".to_string()),
            ],
            acc_open,
            tokens,
        )
        .mount();
        tw_c.set(tip_wrap);
        sib_c.set(sibling);
        hc_c.set(hc);
        coll_c.set(coll);
        mb_c.set(mb);
        ns_c.set(ns);
        acc_c.set(acc);
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
            Space::Gap(Length::Number(8.0))
        };
        let root: NodeId = ctx.view(root_st);
        ctx.append_many(root, &[tip_wrap, sibling, hc, coll, mb, ns, acc]);
        root
    };
    let _: NodeId = app.mount(mount_fn);
    let _: FrameStats = app.step_frame().expect("initial frame");
    let sibling_id: NodeId = sibling_cell.get();
    let tip_wrap_id: NodeId = tip_wrap_cell.get();
    let hc_root_id: NodeId = hc_root_cell.get();
    let read_y = move |tree: &SceneTree| -> f32 {
        tree.get_node(sibling_id)
            .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_y())
            .unwrap_or(-1.0)
    };
    let sibling_y_before: f32 = app.get_scene().with_read(read_y, -1.0);
    let read_tip_center = move |tree: &SceneTree| -> Point {
        let rect: Rect = tree
            .get_node(tip_wrap_id)
            .map(|n: &SceneNode| n.get_layout_box().get_bounds())
            .unwrap_or_default();
        Point::new(
            rect.get_x() + rect.get_width() * 0.5,
            rect.get_y() + rect.get_height() * 0.5,
        )
    };
    let tip_pt: Point = app.get_scene().with_read(read_tip_center, Point::default());
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(tip_pt.get_x(), tip_pt.get_y()),
    ));
    let _: FrameStats = app.step_frame().expect("hover tip frame");
    let sibling_y_after: f32 = app.get_scene().with_read(read_y, -1.0);
    assert!((sibling_y_after - sibling_y_before).abs() < 0.01);
    let read_tip_pos = move |tree: &SceneTree| -> Position {
        let tip_id: NodeId = tree.children_vec(tip_wrap_id)[1];
        tree.get_node(tip_id)
            .map(|n: &SceneNode| n.style_ref().get_layout().get_position())
            .unwrap_or(Position::Relative)
    };
    assert_eq!(
        app.get_scene().with_read(read_tip_pos, Position::Relative),
        Position::Fixed
    );
    let _: bool = hc_open.set(true);
    let _: FrameStats = app.step_frame().expect("hovercard open frame");
    assert!(hc_open.get_untracked());
    let hc_trigger: NodeId = app.get_scene().with_read(
        move |tree: &SceneTree| tree.first_child(hc_root_id).unwrap_or_default(),
        NodeId::default(),
    );
    app.get_scene().with_write(
        move |tree: &mut SceneTree| {
            let _: &mut FocusManager = tree.get_mut_focus().set_focused(Some(hc_trigger));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    let _: FrameStats = app.step_frame().expect("hovercard escape frame");
    assert!(!hc_open.get_untracked());
    let scene_h_bg: SceneHandle = app.get_scene().clone();
    let scene_h_child: SceneHandle = app.get_scene().clone();
    let read_hover_bg = move |node: NodeId| -> Option<Color> {
        let reader = move |tree: &SceneTree| -> Option<Color> {
            tree.get_node(node).and_then(|n: &SceneNode| {
                n.hover_paint()
                    .and_then(|p: PaintStyle| p.background_color())
            })
        };
        scene_h_bg.with_read(reader, None)
    };
    let read_first_child = move |parent: NodeId| -> NodeId {
        let reader = move |tree: &SceneTree| -> NodeId {
            let child: NodeId = tree.first_child(parent).unwrap_or_default();
            child
        };
        scene_h_child.with_read(reader, NodeId::default())
    };
    let coll_hdr: NodeId = read_first_child(coll_root_cell.get());
    let mb_item: NodeId = read_first_child(mb_root_cell.get());
    let acc_card: NodeId = read_first_child(acc_root_cell.get());
    let acc_hdr: NodeId = read_first_child(acc_card);
    let ns_node: NodeId = ns_root_cell.get();
    let light_ns_hover: Option<Color> = read_hover_bg(ns_node);
    let light_coll_hover: Option<Color> = read_hover_bg(coll_hdr);
    let light_mb_hover: Option<Color> = read_hover_bg(mb_item);
    let light_acc_hover: Option<Color> = read_hover_bg(acc_hdr);
    assert!(light_ns_hover.is_some());
    assert!(light_coll_hover.is_some());
    assert!(light_mb_hover.is_some());
    assert!(light_acc_hover.is_some());
    let _: bool = theme_state.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().expect("dark theme switch frame");
    assert_ne!(read_hover_bg(ns_node), light_ns_hover);
    assert_ne!(read_hover_bg(coll_hdr), light_coll_hover);
    assert_ne!(read_hover_bg(mb_item), light_mb_hover);
    assert_ne!(read_hover_bg(acc_hdr), light_acc_hover);
    let read_hc_bg = move |tree: &SceneTree| -> Option<Color> {
        let popup_id: NodeId = tree.children_vec(hc_root_id)[1];
        tree.get_node(popup_id)
            .and_then(|n: &SceneNode| n.style_ref().get_paint().background_color())
    };
    let dark_card_bg: Color = theme_state.current_tokens().get_palette().get_card();
    assert_eq!(
        app.get_scene().with_read(read_hc_bg, None),
        Some(dark_card_bg)
    );
    clear_provided_theme();
}

#[test]
fn static_associated_ui_wrappers_smoke_cover_all_public_entry_points() {
    ReactiveRuntime::reset();
    let clearance: f32 = EuvChromeLayoutPolicy::compute_side_rail_signal_clearance(
        1280.0,
        800.0,
        SafeAreaInsets::default(),
    );
    assert!(clearance >= 0.0);
    let entries: Vec<LogEntry> = vec![LogEntry::new(
        1,
        "12:00:00".to_string(),
        LogLevel::Info,
        "boot".to_string(),
        "ready".to_string(),
    )];
    let formatted: String = EuvLogViewer::format_filtered_logs_text(&entries, &[0]);
    assert!(formatted.contains("ready"));
    let (short_lbl, full_lbl): (&str, &str) =
        EuvRichTextToolbar::action_labels(RichFormatAction::Bold);
    assert!(!short_lbl.is_empty() && !full_lbl.is_empty());
    let mut dl: DisplayList = DisplayList::default();
    let rect: Rect = Rect::new(0.0, 0.0, 24.0, 24.0);
    EuvFullscreenButton::draw_icon(EuvFullscreenButtonMode::Enter, rect, &mut dl, COLOR_WHITE);
    EuvFullscreenButton::draw_icon(EuvFullscreenButtonMode::Exit, rect, &mut dl, COLOR_WHITE);
    assert!(!dl.get_commands().is_empty());
    let light_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let dark_tok: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let remapped: Color = UiThemeState::remap_color(
        light_tok.get_palette().get_background(),
        light_tok,
        dark_tok,
    );
    assert_eq!(remapped, dark_tok.get_palette().get_background());
    let ratio: f32 = ThemeTokens::contrast_ratio_hex(0x000000, 0xFFFFFF);
    assert!(ratio > 20.0);
    let mixed: Color = ThemeTokens::mix_rgb_const(COLOR_BLACK, COLOR_WHITE, 128);
    assert!(mixed.get_red() >= 120 && mixed.get_red() <= 135);
}

#[test]
fn router_alive_page_desktop_exit_hides_wrapper_without_mobile_slide() {
    ReactiveRuntime::reset();
    let router: EuvRouter = EuvRouter::new("/alive")
        .route_with_retention(
            "/alive",
            "Alive",
            PageRetention::Alive,
            |_: &EuvRouteMatch| {
                view! { text { "Alive Desktop Page" } }
            },
        )
        .route_with_retention("/", "Home", PageRetention::Freeze, |_: &EuvRouteMatch| {
            view! { text { "Home Desktop Page" } }
        });
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let router_m: EuvRouter = router.clone();
    let _: NodeId = app.mount(move || {
        let mut outlet_val: EuvRouterOutlet =
            router_m.outlet(|_: &EuvRouteMatch| view! { text { "Fallback" } });
        let _: &mut EuvRouterOutlet = outlet_val.set_double_back_exit(false);
        outlet_val.mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/");
    let _: FrameStats = app.step_frame().unwrap();
    let home_visible: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut found_home: bool = false;
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(text) = node.get_kind()
                        && text == "Home Desktop Page"
                    {
                        found_home = true;
                    }
                    for child in tree.children_iter(nid) {
                        stack.push(child);
                    }
                }
            }
            found_home
        },
        false,
    );
    assert!(home_visible);
    router.push("/alive");
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(router.get_current_path().get_untracked(), "/alive");
}

#[test]
fn round10_dev_inspector_hud_renders_high_contrast_expanded_and_compact_modes() {
    ReactiveRuntime::reset();
    assert_eq!(EuvInspectorCorner::TopLeft.as_str(), "top-left");
    assert_eq!(EuvInspectorCorner::TopRight.as_str(), "top-right");
    assert_eq!(EuvInspectorCorner::BottomLeft.as_str(), "bottom-left");
    assert_eq!(EuvInspectorCorner::BottomRight.as_str(), "bottom-right");
    assert_eq!(
        EuvDevInspectorHud::fps_badge_spec(120.0).1,
        EuvTone::Success
    );
    assert_eq!(EuvDevInspectorHud::fps_badge_spec(60.0).1, EuvTone::Primary);
    assert_eq!(EuvDevInspectorHud::fps_badge_spec(35.0).1, EuvTone::Warning);
    assert_eq!(
        EuvDevInspectorHud::fps_badge_spec(18.0).1,
        EuvTone::Destructive
    );
    for mode in [ThemeMode::Light, ThemeMode::Dark] {
        ReactiveRuntime::reset();
        let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, mode);
        let mut snap_expanded: EuvInspectorSnapshot =
            EuvInspectorSnapshot::new(144.0, 6.94, 7.20, 320, 12, 18_432, 4);
        let _: &mut EuvInspectorSnapshot =
            snap_expanded.set_theme_label(format!("Shadcn {mode:?}"));
        let mut snap_compact: EuvInspectorSnapshot = EuvInspectorSnapshot::default();
        let _: &mut EuvInspectorSnapshot =
            snap_compact.set_fps(24.0).set_theme_label(String::new());
        let mut win: WindowConfig = WindowConfig::default();
        let _: &mut WindowConfig = win.set_size(960, 640).set_render(RenderConfig::software());
        let mut cfg: AppConfig = AppConfig::default();
        let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
        let mut app: App = App::new(cfg).unwrap();
        let _: NodeId = app.mount(move || {
            let mut expanded_hud: EuvDevInspectorHud =
                EuvDevInspectorHud::new(snap_expanded.clone(), tokens);
            let _: &mut EuvDevInspectorHud = expanded_hud
                .set_title("Runtime Telemetry".to_string())
                .set_corner(EuvInspectorCorner::BottomLeft);
            assert!(expanded_hud.summary_line().contains("144 FPS"));
            let mut compact_hud: EuvDevInspectorHud =
                EuvDevInspectorHud::new(snap_compact.clone(), tokens);
            let _: &mut EuvDevInspectorHud = compact_hud
                .set_compact(true)
                .set_corner(EuvInspectorCorner::TopLeft);
            let container_st: Style = style! {
                Flex::Direction(FlexDirection::Column)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(tokens.get_palette().get_background())
            };
            let root: NodeId = Context::current().view(container_st);
            let n1: NodeId = expanded_hud.render();
            let n2: NodeId = compact_hud.render();
            let mut ctx: Context = Context::current();
            ctx.append(root, n1);
            ctx.append(root, n2);
            root
        });
        let stats: FrameStats = app.step_frame().unwrap();
        assert_ne!(stats.get_frame_hash(), 0);
        let status_nodes: usize = app.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_nodes()
                    .iter()
                    .filter(|n: &&SceneNode| {
                        n.get_alive()
                            && n.a11y_props_ref()
                                .is_some_and(|a: &A11yProps| a.get_role() == A11yRole::Status)
                    })
                    .count()
            },
            0,
        );
        assert_eq!(status_nodes, 2);
    }
}

#[test]
fn round10_disabled_controls_cursor_and_composer_allow_empty_send() {
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let sw_sig: Signal<bool> = Signal::new(true);
    let cb_sig: Signal<bool> = Signal::new(false);
    let draft_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let allow_empty_sig: Signal<bool> = Signal::new(false);
    let sent_payloads: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let sent_cb: Rc<RefCell<Vec<String>>> = Rc::clone(&sent_payloads);
    let mut sw_node: NodeId = NodeId::default();
    let mut cb_node: NodeId = NodeId::default();
    let mut composer_node: NodeId = NodeId::default();
    let mut disabled_composer_node: NodeId = NodeId::default();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(900, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win).set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(|| {
        let mut ctx: Context = Context::current();
        let root_st: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_MD))
        };
        let root: NodeId = ctx.view(root_st);
        sw_node = EuvSwitch::new(sw_sig, "Locked Switch".to_string(), tokens)
            .disabled(true)
            .mount();
        cb_node = EuvCheckbox::new(cb_sig, "Locked Checkbox".to_string(), tokens)
            .disabled(true)
            .mount();
        composer_node = EuvChatComposer::new(draft_sig, streaming_sig, tokens)
            .allow_empty_send(allow_empty_sig)
            .on_send(move |text: &str| {
                sent_cb.borrow_mut().push(text.to_string());
            })
            .mount();
        disabled_composer_node =
            EuvChatComposer::new(Signal::new("draft".to_string()), Signal::new(false), tokens)
                .models(vec!["step".to_string()])
                .on_attach(|| {})
                .disabled(true)
                .mount();
        ctx.append(root, sw_node);
        ctx.append(root, cb_node);
        ctx.append(root, composer_node);
        ctx.append(root, disabled_composer_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (sw_cursor, sw_dis, cb_cursor, cb_dis, sw_box, cb_box): (
        CursorIcon,
        bool,
        CursorIcon,
        bool,
        Rect,
        Rect,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let s: &SceneNode = tree.get_node(sw_node).unwrap();
            let c: &SceneNode = tree.get_node(cb_node).unwrap();
            (
                s.style_ref().get_paint().get_cursor(),
                s.a11y_props_ref().is_some_and(A11yProps::get_disabled),
                c.style_ref().get_paint().get_cursor(),
                c.a11y_props_ref().is_some_and(A11yProps::get_disabled),
                s.get_layout_box().get_bounds(),
                c.get_layout_box().get_bounds(),
            )
        },
        (
            CursorIcon::Default,
            false,
            CursorIcon::Default,
            false,
            Rect::default(),
            Rect::default(),
        ),
    );
    assert_eq!(sw_cursor, CursorIcon::NotAllowed);
    assert!(sw_dis);
    assert_eq!(cb_cursor, CursorIcon::NotAllowed);
    assert!(cb_dis);
    let sw_pt: Point = Point::new(
        sw_box.get_x() + sw_box.get_width() * 0.5,
        sw_box.get_y() + sw_box.get_height() * 0.5,
    );
    let sw_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        sw_pt,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, sw_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, sw_ev));
    let cb_pt: Point = Point::new(
        cb_box.get_x() + cb_box.get_width() * 0.5,
        cb_box.get_y() + cb_box.get_height() * 0.5,
    );
    let cb_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        cb_pt,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, cb_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, cb_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert!(sw_sig.get_untracked());
    assert!(!cb_sig.get_untracked());
    fn find_send_btn(tree: &SceneTree, root: NodeId) -> Option<(CursorIcon, bool, Rect)> {
        let mut stack: Vec<NodeId> = vec![root];
        while let Some(nid) = stack.pop() {
            if let Some(node) = tree.get_node(nid) {
                if node
                    .a11y_props_ref()
                    .is_some_and(|a: &A11yProps| a.get_label() == CHAT_BTN_SEND)
                {
                    return Some((
                        node.style_ref().get_paint().get_cursor(),
                        node.a11y_props_ref().is_some_and(A11yProps::get_disabled),
                        node.get_layout_box().get_bounds(),
                    ));
                }
                stack.extend(tree.children_vec(nid));
            }
        }
        None
    }
    let (empty_cursor, empty_dis, _): (CursorIcon, bool, Rect) = app
        .get_scene()
        .with_read(|tree: &SceneTree| find_send_btn(tree, composer_node), None)
        .unwrap();
    assert_eq!(empty_cursor, CursorIcon::NotAllowed);
    assert!(empty_dis);
    let _: bool = allow_empty_sig.set(true);
    let _: FrameStats = app.step_frame().unwrap();
    let (ready_cursor, ready_dis, send_box): (CursorIcon, bool, Rect) = app
        .get_scene()
        .with_read(|tree: &SceneTree| find_send_btn(tree, composer_node), None)
        .unwrap();
    assert_eq!(ready_cursor, CursorIcon::Pointer);
    assert!(!ready_dis);
    let send_pt: Point = Point::new(
        send_box.get_x() + send_box.get_width() * 0.5,
        send_box.get_y() + send_box.get_height() * 0.5,
    );
    let send_ev: PointerEvent = PointerEvent::new(
        1,
        PointerDevice::Mouse,
        send_pt,
        PointerButton::Primary,
        1.0,
        Modifiers::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerDown(wid, send_ev));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, send_ev));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(sent_payloads.borrow().as_slice(), &[String::new()]);
    let disabled_attach_ok: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![disabled_composer_node];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if node
                        .a11y_props_ref()
                        .is_some_and(|a: &A11yProps| a.get_label() == CHAT_BTN_ATTACH)
                    {
                        return node.style_ref().get_paint().get_cursor() == CursorIcon::NotAllowed
                            && node.a11y_props_ref().is_some_and(A11yProps::get_disabled);
                    }
                    stack.extend(tree.children_vec(nid));
                }
            }
            false
        },
        false,
    );
    assert!(disabled_attach_ok);
}

fn measure_subtree_scroll_extents(app: &App, root: NodeId) -> (f32, f32, Vec<(NodeId, f32, f32)>) {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut max_x_any: f32 = 0.0;
            let mut max_y_any: f32 = 0.0;
            let mut nodes: Vec<(NodeId, f32, f32)> = Vec::new();
            let mut stack: Vec<NodeId> = vec![root];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    let is_scroll: bool = matches!(node.get_kind(), NodeKind::ScrollView)
                        || node.style_ref().get_layout().get_overflow() == Overflow::Scroll;
                    if is_scroll {
                        let lb: LayoutBox = node.get_layout_box();
                        let view_w: f32 = lb.get_content_bounds().get_width().max(0.0);
                        let view_h: f32 = lb.get_content_bounds().get_height().max(0.0);
                        let total_w: f32 = lb.get_content_size().get_width().max(0.0);
                        let total_h: f32 = match node.virtual_scroll_metrics() {
                            Some((_, vh)) => vh.max(lb.get_content_size().get_height()),
                            None => lb.get_content_size().get_height(),
                        };
                        let mx: f32 = (total_w - view_w).max(0.0);
                        let my: f32 = (total_h - view_h).max(0.0);
                        max_x_any = max_x_any.max(mx);
                        max_y_any = max_y_any.max(my);
                        nodes.push((nid, mx, my));
                    }
                    for child in tree.children_vec(nid).into_iter().rev() {
                        stack.push(child);
                    }
                }
            }
            (max_x_any, max_y_any, nodes)
        },
        (0.0, 0.0, Vec::new()),
    )
}

fn dispatch_wheel_at_node(app: &mut App, target: NodeId, dx: f32, dy: f32) {
    let wid: WindowId = app.get_window_state().get_id();
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree.node_screen_bounds(target).unwrap_or_default();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(dx, dy)));
    let _: FrameStats = app.step_frame().unwrap();
}

fn read_scroll_offset(app: &App, target: NodeId) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                .unwrap_or_default()
        },
        Point::default(),
    )
}

#[test]
fn scroll_area_supports_two_dimensional_scrolling_without_clamping_x() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 400).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let area_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let area_cap: Rc<Cell<NodeId>> = Rc::clone(&area_slot);
    let _: NodeId = app.mount(move || {
        let wide_tall_style: Style = style! {
            Width::Size(Length::Number(720.0))
            Height::Size(Length::Number(520.0))
            Flex::Shrink(FlexFactor::None)
        };
        let child: NodeId = view! {
            view {
                style: wide_tall_style
            }
        };
        let area: NodeId = EuvScrollArea::new(tokens)
            .style(style! {
                Width::Size(Length::Number(320.0))
                Height::Size(Length::Number(180.0))
            })
            .child(child)
            .mount();
        area_cap.set(area);
        area
    });
    let _: FrameStats = app.step_frame().unwrap();
    let area_id: NodeId = area_slot.get();
    let (max_x, max_y, _): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, area_id);
    assert!(
        max_x > 100.0 && max_y > 100.0,
        "expected 2D overflow, got max_x={max_x} max_y={max_y}"
    );
    dispatch_wheel_at_node(&mut app, area_id, 80.0, 0.0);
    dispatch_wheel_at_node(&mut app, area_id, 0.0, 90.0);
    let off: Point = read_scroll_offset(&app, area_id);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "expected 2D scroll offset preserved, got {off:?}"
    );
}

#[test]
fn diff_viewer_default_bounded_supports_two_dimensional_scrolling_in_unified_and_side_by_side() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let old_tall: String = (0..40usize)
        .map(|i: usize| {
            format!("let old_identifier_{i:02}: &str = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\";")
        })
        .collect::<Vec<String>>()
        .join("\n");
    let new_tall: String = (0..40usize)
        .map(|i: usize| {
            format!("let new_identifier_{i:02}: &str = \"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\";")
        })
        .collect::<Vec<String>>()
        .join("\n");
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(960, 1200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let slots: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
    let slots_cap: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&slots);
    let _: NodeId = app.mount(move || {
        let unified: NodeId = EuvDiffViewer::new(old_tall.clone(), new_tall.clone(), tokens)
            .mode(DiffViewMode::Unified)
            .mount();
        let sbs: NodeId = EuvDiffViewer::new(old_tall.clone(), new_tall.clone(), tokens)
            .mode(DiffViewMode::SideBySide)
            .mount();
        let short_diff: NodeId =
            EuvDiffViewer::new("let a = 1;".to_string(), "let a = 2;".to_string(), tokens)
                .mode(DiffViewMode::Unified)
                .mount();
        *slots_cap.borrow_mut() = vec![unified, sbs, short_diff];
        let col_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        };
        view! {
            column {
                style: col_st
                { unified }
                { sbs }
                { short_diff }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let mounted: Vec<NodeId> = slots.borrow().clone();
    for (idx, label) in [(0usize, "Unified"), (1usize, "SideBySide")] {
        let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
            measure_subtree_scroll_extents(&app, mounted[idx]);
        assert!(
            max_x > 10.0 && max_y > 10.0,
            "{label} EuvDiffViewer must expose both H and V overflow by default: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
        );
        let h_target: NodeId = scrollers
            .iter()
            .find(|(_, mx, _): &&(NodeId, f32, f32)| *mx > 10.0)
            .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
            .unwrap();
        let v_target: NodeId = scrollers
            .iter()
            .find(|(_, _, my): &&(NodeId, f32, f32)| *my > 10.0)
            .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
            .unwrap();
        let wid: WindowId = app.get_window_state().get_id();
        let probe_pt: Point = app.get_scene().with_read(
            |tree: &SceneTree| {
                let hb: Rect = tree.node_screen_bounds(h_target).unwrap_or_default();
                let vb: Rect = tree.node_screen_bounds(v_target).unwrap_or_default();
                Point::new(
                    hb.get_x() + hb.get_width() * 0.5,
                    vb.get_y() + vb.get_height() * 0.5,
                )
            },
            Point::default(),
        );
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(probe_pt.get_x(), probe_pt.get_y()),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(70.0, 0.0)));
        let _: FrameStats = app.step_frame().unwrap();
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
        let _: FrameStats = app.step_frame().unwrap();
        let hx: f32 = read_scroll_offset(&app, h_target).get_x();
        let vy: f32 = read_scroll_offset(&app, v_target).get_y();
        assert!(
            hx > 10.0 && vy > 10.0,
            "{label} diff scroll failed: hx={hx} vy={vy}"
        );
    }
    let short_h: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(mounted[2])
                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                .unwrap_or(999.0)
        },
        999.0,
    );
    assert!(
        short_h < 220.0,
        "short diff must shrink cleanly via Height::Max, got {short_h}"
    );
}

#[test]
fn json_tree_default_bounded_supports_two_dimensional_scrolling_on_deep_wide_payload() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let mut entries: Vec<String> = Vec::with_capacity(80);
    for idx in 0..80usize {
        entries.push(format!(
            "\"deeply_nested_configuration_entry_key_{idx:03}\": {{\"nested_payload_attribute_{idx:03}\": \"very_long_unbroken_json_string_payload_value_for_horizontal_scrolling_verification_{idx:03}_zzzzzzzzzzzzzzzzzzzzzzzz\"}}"
        ));
    }
    let json_src: String = format!("{{{}}}", entries.join(","));
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(440, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || {
        EuvJsonTree::new(json_src.clone(), tokens)
            .default_expand_depth(4)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, root_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvJsonTree must support 2D scrolling by default: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let target: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    let target_h: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(target)
                .map(|n: &SceneNode| n.get_layout_box().get_bounds().get_height())
                .unwrap_or(999.0)
        },
        999.0,
    );
    assert!(
        target_h <= 430.0,
        "EuvJsonTree rows_host must be height-bounded, got {target_h}"
    );
    dispatch_wheel_at_node(&mut app, target, 90.0, 0.0);
    dispatch_wheel_at_node(&mut app, target, 0.0, 120.0);
    let off: Point = read_scroll_offset(&app, target);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "EuvJsonTree 2D scroll offset failed: {off:?}"
    );
}

#[test]
fn log_viewer_supports_two_dimensional_scrolling_and_preserves_horizontal_offset() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let mut entries: Vec<LogEntry> = Vec::with_capacity(120);
    for idx in 0u64..120u64 {
        entries.push(LogEntry::new(
            idx + 1,
            format!("12:00:{:02}.{:03}", idx % 60, idx % 1000),
            LogLevel::Info,
            "renderer".to_string(),
            format!("streaming_log_message_payload_{idx:04}_with_very_long_horizontal_diagnostic_details_exceeding_viewport_width_zzzzzzzzzzzzzzzzzzzzzzzzzzzz"),
        ));
    }
    let entries_sig: Signal<Vec<LogEntry>> = Signal::new(entries);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(460, 640).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || {
        EuvLogViewer::new(entries_sig, tokens)
            .viewport_height(240.0)
            .row_height(26.0)
            .follow_tail(false)
            .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, root_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvLogViewer must expose 2D overflow: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let vp_node: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    dispatch_wheel_at_node(&mut app, vp_node, 80.0, 0.0);
    let after_h: Point = read_scroll_offset(&app, vp_node);
    assert!(
        after_h.get_x() > 10.0,
        "EuvLogViewer horizontal scroll failed: {after_h:?}"
    );
    dispatch_wheel_at_node(&mut app, vp_node, 0.0, 100.0);
    let (after_v_x, after_v_virt_y): (f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(vp_node)
                .map(|n: &SceneNode| {
                    let sx: f32 = n.get_layout_box().get_scroll_offset().get_x();
                    let vy: f32 = n
                        .virtual_scroll_metrics()
                        .map(|(cur_vy, _): (f32, f32)| cur_vy)
                        .unwrap_or(n.get_layout_box().get_scroll_offset().get_y());
                    (sx, vy)
                })
                .unwrap_or((0.0, 0.0))
        },
        (0.0, 0.0),
    );
    assert!(
        after_v_x > 10.0 && after_v_virt_y > 10.0,
        "EuvLogViewer vertical scroll must preserve scroll_offset.x: x={after_v_x} virt_y={after_v_virt_y}"
    );
}

#[test]
fn modal_wraps_overflowing_body_in_two_dimensional_scroll_viewport() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open_sig: Signal<bool> = Signal::new(true);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(500, 500).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let modal_id: NodeId = app.mount(move || {
        let body_st: Style = style! {
            Width::Size(Length::Number(760.0))
            Height::Size(Length::Number(960.0))
            Flex::Shrink(FlexFactor::None)
        };
        let body: NodeId = view! {
            view {
                style: body_st
            }
        };
        EuvModal::new(open_sig, "Scrollable Modal".to_string(), body, tokens).mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, modal_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvModal body must scroll in 2D: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let body_scroll: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    dispatch_wheel_at_node(&mut app, body_scroll, 80.0, 0.0);
    dispatch_wheel_at_node(&mut app, body_scroll, 0.0, 120.0);
    let off: Point = read_scroll_offset(&app, body_scroll);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "EuvModal 2D scroll offset failed: {off:?}"
    );
    set_reduced_motion(false);
}

#[test]
fn pdf_viewer_zoomed_page_surface_supports_two_dimensional_scrolling() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let mut blocks: String = String::new();
    for idx in 0..24usize {
        blocks.push_str(&format!(
            "(Paragraph {idx:02}: High-resolution native vector PDF content block spanning multiple lines for two-dimensional zoomed scrolling verification.) Tj\n"
        ));
    }
    let raw_pdf: String = format!(
        "%PDF-1.7\n1 0 obj << /Title (Zoom Scroll Spec) /Author (euv) >> endobj\n2 0 obj << /Type /Pages /Count 1 >> endobj\n3 0 obj << /Type /Page >> stream\n{blocks}endstream endobj\n%%EOF\n"
    );
    let mut doc: PdfDocument = MediaCodecRegistry::parse_pdf(raw_pdf.as_bytes()).unwrap();
    doc.adjust_zoom(1.0);
    let pdf_sig: Signal<PdfDocument> = Signal::new(doc);
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(420, 720).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let root_id: NodeId = app.mount(move || EuvPdfViewer::new(pdf_sig, tokens).mount());
    let _: FrameStats = app.step_frame().unwrap();
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, root_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvPdfViewer zoomed page surface must expose 2D overflow: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let page_scroll: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    dispatch_wheel_at_node(&mut app, page_scroll, 80.0, 0.0);
    dispatch_wheel_at_node(&mut app, page_scroll, 0.0, 120.0);
    let off: Point = read_scroll_offset(&app, page_scroll);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "EuvPdfViewer 2D scroll offset failed: {off:?}"
    );
}

#[test]
fn alert_dialog_wraps_overflowing_description_in_two_dimensional_scroll_viewport() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    set_reduced_motion(true);
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open_sig: Signal<bool> = Signal::new(true);
    let confirmed_sig: Signal<bool> = Signal::new(false);
    let mut long_desc: String = String::new();
    for idx in 0..40_usize {
        long_desc.push_str(&format!(
            "Line {idx:02}: Detailed confirmation notice explaining irreversible data migration impact across distributed storage shards.\n"
        ));
    }
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(500, 500).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let alert_id: NodeId = app.mount(move || {
        let wide_desc_style: Style = style! {
            Width::Size(Length::Number(760.0))
            Flex::Shrink(FlexFactor::None)
        };
        EuvAlertDialog::new(
            open_sig,
            "Confirm Migration".to_string(),
            confirmed_sig,
            tokens,
        )
        .description(long_desc)
        .parts(EuvPartStyles::new().with(EuvUiPart::Description, wide_desc_style))
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (card_rect, action_bottom): (Rect, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let card_id: NodeId = tree.children_iter(alert_id).next().unwrap_or_default();
            let card_b: Rect = tree.node_screen_bounds(card_id).unwrap_or_default();
            let mut max_btn_bottom: f32 = 0.0;
            let mut stack: Vec<NodeId> = vec![card_id];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if matches!(node.get_kind(), NodeKind::Text(t) if t == "Continue")
                        && let Some(b) = tree.node_screen_bounds(nid)
                    {
                        max_btn_bottom = max_btn_bottom.max(b.bottom());
                    }
                    for ch in tree.children_iter(nid) {
                        stack.push(ch);
                    }
                }
            }
            (card_b, max_btn_bottom)
        },
        (Rect::default(), 0.0),
    );
    assert!(
        card_rect.get_height() <= 500.0 * 0.82 + 1.0,
        "EuvAlertDialog panel must respect Height::Max(82%): got height={}",
        card_rect.get_height()
    );
    assert!(
        action_bottom > 0.0 && action_bottom <= card_rect.bottom() + 1.0,
        "EuvAlertDialog actions must remain visible inside panel bounds: action_bottom={action_bottom}, card_bottom={}",
        card_rect.bottom()
    );
    let (max_x, max_y, scrollers): (f32, f32, Vec<(NodeId, f32, f32)>) =
        measure_subtree_scroll_extents(&app, alert_id);
    assert!(
        max_x > 10.0 && max_y > 10.0,
        "EuvAlertDialog body must scroll in 2D: max_x={max_x} max_y={max_y} scrollers={scrollers:?}"
    );
    let body_scroll: NodeId = scrollers
        .iter()
        .find(|(_, mx, my): &&(NodeId, f32, f32)| *mx > 10.0 && *my > 10.0)
        .map(|(nid, _, _): &(NodeId, f32, f32)| *nid)
        .unwrap();
    dispatch_wheel_at_node(&mut app, body_scroll, 80.0, 0.0);
    dispatch_wheel_at_node(&mut app, body_scroll, 0.0, 120.0);
    let off: Point = read_scroll_offset(&app, body_scroll);
    assert!(
        off.get_x() > 10.0 && off.get_y() > 10.0,
        "EuvAlertDialog 2D scroll offset failed: {off:?}"
    );
    set_reduced_motion(false);
}
