use super::*;

var! {
    const TEST_BG: Color = Color::hex(0x0F172A);
    const TEST_FG: Color = Color::hex(0xF8FAFC);
}

style! {
    c_card {
        direction: column
        padding: Edges::all(12.0)
        gap: 8.0
        radius: 8.0
        align: AlignItems::Start
        justify: JustifyContent::Start
        background: TEST_BG
        border: (1.0, TEST_FG)
    }
    c_panel {
        direction: column
        padding: Edges::all(12.0)
        gap: 8.0
        radius: 8.0
        overflow: Overflow::Hidden
        background: TEST_BG
        border: (1.0, TEST_FG)
    }
}

fn demo_badge() -> NodeId {
    view! {
        row {
            style: {
                padding: Edges::symmetric(4.0, 8.0)
                background: TEST_BG
                radius: 6.0
            }
            text {
                style: {
                    color: TEST_FG
                }
                "Native"
            }
        }
    }
}

#[test]
fn view_style_tokens_watch_and_computed_macros_work_end_to_end() {
    reset_reactive_runtime();
    let count: Signal<i32> = Signal::new(3);
    let doubled: Memo<i32> = computed!((count) -> i32 => move |n: i32| n * 2);
    let observed: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let observed_c: Rc<Cell<i32>> = observed.clone();
    let _eff: Effect = watch!((doubled) => move |v: i32| {
        observed_c.set(v);
    });
    assert_eq!(observed.get(), 6);
    let _: bool = count.set(5);
    assert_eq!(observed.get(), 10);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let _: NodeId = app.mount(|| {
        view! {
            column {
                style: {
                    c_card()
                    width: Length::Px(300.0)
                }
                text {
                    style: {
                        color: TEST_FG
                    }
                    { move || format!("Value: {}", doubled.get()) }
                }
                demo_badge {}
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
    assert!(stats.get_draw_commands() >= 3);
}

#[test]
fn style_macro_supports_full_layout_rules_and_matches_builder_api() {
    reset_reactive_runtime();
    let mut win_a: WindowConfig = WindowConfig::default();
    win_a
        .set_size(280, 160)
        .set_render(RenderConfig::software());
    let mut cfg_a: AppConfig = AppConfig::default();
    cfg_a.set_window(win_a);
    let cfg_b: AppConfig = cfg_a.clone();
    let mut app_macro: App = App::headless(cfg_a).unwrap();
    let _: NodeId = app_macro.mount(|| {
        view! {
            column {
                style: {
                    c_panel()
                    width: Length::Px(240.0)
                }
                text {
                    style: {
                        color: TEST_FG
                    }
                    "Native Macro Parity"
                }
            }
        }
    });
    let mut app_builder: App = App::headless(cfg_b).unwrap();
    let _: NodeId = app_builder.mount(|| {
        let panel_style: Style = Style::default()
            .column()
            .padding(Edges::all(12.0))
            .gap(8.0)
            .radius(8.0)
            .overflow(Overflow::Hidden)
            .background(TEST_BG)
            .border(1.0, TEST_FG)
            .width(Length::Px(240.0));
        let mut ctx: Context = current_context();
        let col: NodeId = ctx.view(panel_style);
        let txt: NodeId = ctx.text(
            "Native Macro Parity".to_string(),
            Style::default().color(TEST_FG),
        );
        ctx.append(col, txt);
        col
    });
    let stats_macro: FrameStats = app_macro.step_frame().unwrap();
    let stats_builder: FrameStats = app_builder.step_frame().unwrap();
    assert_ne!(stats_macro.get_frame_hash(), 0);
    assert_eq!(stats_macro.get_frame_hash(), stats_builder.get_frame_hash());
}

#[test]
fn view_slot_and_page_slot_macros_support_live_component_and_page_updates() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 260).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let _: NodeId = app.mount(|| {
        view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    gap: 8.0
                }
                slot {
                    id: "macro_banner"
                    text {
                        style: {
                            color: TEST_FG
                        }
                        "Macro Fallback Banner"
                    }
                }
                page_slot {
                    route: "/macro-page"
                    text {
                        style: {
                            color: TEST_FG
                        }
                        "Macro Fallback Page"
                    }
                }
            }
        }
    });
    let f0: FrameStats = app.step_frame().unwrap();
    assert_ne!(f0.get_frame_hash(), 0);
    let mut comp_upd: DynamicComponentUpdate = DynamicComponentUpdate::new(
        "macro_banner".to_string(),
        1,
        DynamicNodeSpec::badge("Live Macro Banner v1".to_string()),
    );
    comp_upd.sign();
    assert_eq!(hub.apply_component(comp_upd).unwrap(), 1);
    let f1: FrameStats = app.step_frame().unwrap();
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    let mut page_upd: DynamicPageUpdate = DynamicPageUpdate::new(
        "/macro-page".to_string(),
        "Macro Page v1".to_string(),
        1,
        DynamicNodeSpec::card("Live Macro Page v1".to_string()),
    );
    page_upd.sign();
    assert_eq!(hub.apply_page(page_upd).unwrap(), 1);
    let f2: FrameStats = app.step_frame().unwrap();
    assert_ne!(f2.get_frame_hash(), f1.get_frame_hash());
}

style! {
    c_extended {
        direction: row
        min_width: Length::Px(120.0)
        min_height: Length::Px(40.0)
        max_height: Length::Px(160.0)
        flex_shrink: 0.0
        aspect_ratio: 2.0
        cursor: CursorIcon::Pointer
        text_align: TextAlign::Center
        font_family: FontFamily::Monospace
        gradient: LinearGradient::new(90.0, TEST_BG, TEST_FG)
        shadow: Shadow::new(0.0, 2.0, 6.0, 0.0, Color::rgba(0, 0, 0, 40))
    }
}

#[test]
fn reactive_shorthand_and_extended_view_style_macros_work() {
    reset_reactive_runtime();
    let count: Signal<i32> = Signal::new(4);
    let tripled: Memo<i32> = computed!(move || count.get() * 3);
    let seen: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let seen_c: Rc<Cell<i32>> = seen.clone();
    let _eff: Effect = watch!(move || {
        seen_c.set(tripled.get());
    });
    assert_eq!(seen.get(), 12);
    let _: bool = count.set(7);
    assert_eq!(seen.get(), 21);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 180).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let _: NodeId = app.mount(|| {
        view! {
            column {
                style: {
                    c_extended()
                    min_width: Length::Px(160.0)
                    flex_shrink: 0.0
                    cursor: CursorIcon::Pointer
                }
                on_hover: |_ev: &UiEvent| {}
                on_key: |_ev: &UiEvent| {}
                text {
                    style: {
                        font_family: FontFamily::Monospace
                        text_align: TextAlign::Center
                        color: TEST_FG
                    }
                    "Shorthand Ready"
                }
            }
        }
    });
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
}

style! {
    c_param_pill(bg: Color, radius: f32) {
        direction: row
        padding: Edges::symmetric(6.0, 12.0)
        background: bg
        radius: radius
        pointer_events: PointerEvents::Auto
        stop_scroll_propagation: true
        stop_event_propagation: true
    }
}

#[derive(Props)]
struct MockCard {
    title: String,
    #[prop(custom)]
    subtitle: Option<String>,
    #[prop(custom)]
    elevated: bool,
    #[prop(custom)]
    children: Vec<NodeId>,
}

impl MockCard {
    fn elevated(mut self) -> Self {
        self.elevated = true;
        self
    }

    fn subtitle(mut self, sub: String) -> Self {
        self.subtitle = Some(sub);
        self
    }

    fn tag_pair(mut self, prefix: &str, suffix: &str) -> Self {
        self.subtitle = Some(format!("{prefix}-{suffix}"));
        self
    }

    fn child(mut self, id: NodeId) -> Self {
        self.children.push(id);
        self
    }
}

impl Lifecycle for MockCard {}

impl Component for MockCard {
    fn render(&self) -> NodeId {
        let title: String = self.title.clone();
        let subtitle: Option<String> = self.subtitle.clone();
        let elevated: bool = self.elevated;
        let children: Vec<NodeId> = self.children.clone();
        view! {
            column {
                style: {
                    padding: Edges::all(12.0)
                    gap: 6.0
                    background: TEST_BG
                    radius: if elevated { 12.0 } else { 6.0 }
                }
                text {
                    style: {
                        color: TEST_FG
                    }
                    { title }
                }
                if let Some(sub) = subtitle {
                    text {
                        style: {
                            color: TEST_FG
                        }
                        { sub }
                    }
                }
                ..children
            }
        }
    }
}

#[test]
fn view_v2_control_flow_spread_components_fragments_and_parity_work() {
    reset_reactive_runtime();
    let mut win_a: WindowConfig = WindowConfig::default();
    win_a
        .set_size(360, 520)
        .set_render(RenderConfig::software());
    let mut cfg_a: AppConfig = AppConfig::default();
    cfg_a.set_window(win_a);
    let cfg_b: AppConfig = cfg_a.clone();
    let mut app_macro: App = App::headless(cfg_a).unwrap();
    let active: Signal<bool> = Signal::new(false);
    let active_s: Signal<bool> = active;
    let active_t: Signal<bool> = active;
    let items_sig: Signal<Vec<&'static str>> = Signal::new(vec!["One", "Two"]);
    let items_c: Signal<Vec<&'static str>> = items_sig;
    let captured_input: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let captured_card: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cap_in_c: Rc<Cell<NodeId>> = captured_input.clone();
    let cap_card_c: Rc<Cell<NodeId>> = captured_card.clone();
    let _: NodeId = app_macro.mount(move || {
        let tags: [&str; 2] = ["Alpha", "Beta"];
        let mode: u8 = 2;
        let extra: Vec<NodeId> = vec![view! {
            text {
                style: {
                    color: TEST_FG
                }
                "SpreadItem"
            }
        }];
        let sibling_after_bare_comp: NodeId = view! {
            text {
                style: {
                    color: TEST_FG
                }
                "AfterBareComp"
            }
        };
        let mut local_input: NodeId = NodeId::default();
        let mut local_card: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Px(340.0)
                    gap: 8.0
                }
                MockCard {
                    title: "Bare Sibling"
                }
                { sibling_after_bare_comp }
                MockCard {
                    title: "Macro Card"
                    elevated()
                    tag_pair("Typed", "Pair")
                    subtitle: "Typed Sub".to_string()
                    node_ref: local_card
                    for label in tags.iter().copied() {
                        row {
                            style: c_param_pill(TEST_BG, 8.0)
                            text {
                                style: {
                                    color: TEST_FG
                                }
                                { label }
                            }
                        }
                    }
                    match mode {
                        1 => text { style: { color: TEST_FG } "Mode1" },
                        2 => fragment {
                            text { style: { color: TEST_FG } "Mode2A" }
                            text { style: { color: TEST_FG } "Mode2B" }
                        },
                        _ => text { style: { color: TEST_FG } "Other" },
                    }
                    if true {
                        ..extra
                    }
                }
                row {
                    bind_style: move || {
                        Style::default()
                        .row()
                        .padding(Edges::all(4.0))
                        .background(if active_s.get() { TEST_FG } else { TEST_BG })
                    }
                    bind_children: move || {
                        items_c
                        .get()
                        .into_iter()
                        .map(|label: &str| {
                            view! {
                                text {
                                    style: {
                                        color: TEST_FG
                                    }
                                    { label }
                                }
                            }
                        })
                        .collect()
                    }
                }
                text {
                    bind_style: move || {
                        Style::default().color(if active_t.get() { TEST_BG } else { TEST_FG })
                    }
                    { move || format!("Active={}", active_t.get()) }
                }
                input {
                    node_ref: local_input
                    value: "hello"
                    placeholder: "type..."
                    password: true
                    multiline: false
                    disabled: false
                    caret: 2usize
                    focusable: true
                    role: A11yRole::TextInput
                    a11y_label: "Secret"
                    a11y_hint: "Enter secret"
                    a11y_value: "hello"
                    a11y_disabled: false
                    a11y_checked: Some(true)
                    on_pointer_enter: |_ev: &UiEvent| {}
                    on_pointer_leave: |_ev: &UiEvent| {}
                    on_focus: |_ev: &UiEvent| {}
                    on_blur: |_ev: &UiEvent| {}
                }
            }
        };
        cap_in_c.set(local_input);
        cap_card_c.set(local_card);
        root
    });
    assert_ne!(captured_input.get(), NodeId::default());
    assert_ne!(captured_card.get(), NodeId::default());
    let f0: FrameStats = app_macro.step_frame().unwrap();
    assert_ne!(f0.get_frame_hash(), 0);
    let _: bool = active.set(true);
    let _: bool = items_sig.set(vec!["One", "Two", "Three"]);
    let f1: FrameStats = app_macro.step_frame().unwrap();
    assert_ne!(f1.get_frame_hash(), f0.get_frame_hash());
    let mut app_in_ctx: App = App::headless(cfg_b.clone()).unwrap();
    let _: NodeId = app_in_ctx.mount(|| {
        view! {
            row {
                style: {
                    padding: Edges::all(8.0)
                    gap: 6.0
                    background: TEST_BG
                    inset: (Some(0.0), None, None, Some(0.0))
                }
                text { style: { color: TEST_FG } "A" }
                text { style: { color: TEST_FG } "B" }
            }
        }
    });
    let mut app_builder: App = App::headless(cfg_b).unwrap();
    let _: NodeId = app_builder.mount(|| {
        let mut ctx: Context = current_context();
        let row_id: NodeId = ctx.view(
            Style::default()
                .row()
                .padding(Edges::all(8.0))
                .gap(6.0)
                .background(TEST_BG)
                .inset(Some(0.0), None, None, Some(0.0)),
        );
        let a: NodeId = ctx.text("A".to_string(), Style::default().color(TEST_FG));
        let b: NodeId = ctx.text("B".to_string(), Style::default().color(TEST_FG));
        ctx.append_many(row_id, &[a, b]);
        row_id
    });
    let f2: FrameStats = app_in_ctx.step_frame().unwrap();
    let f3: FrameStats = app_builder.step_frame().unwrap();
    assert_ne!(f2.get_frame_hash(), 0);
    assert_eq!(f2.get_frame_hash(), f3.get_frame_hash());
}

#[event]
#[derive(Debug, PartialEq)]
struct MacroTestEvent {
    value: u32,
}

#[store]
#[derive(Debug, Default, PartialEq)]
struct MacroTestStore {
    total: u32,
}

#[derive(Clone)]
struct MacroFreezeCard {
    mounted_hits: Rc<Cell<u32>>,
    frozen_hits: Rc<Cell<u32>>,
    resumed_hits: Rc<Cell<u32>>,
}

#[component(retention = Freeze)]
impl MacroFreezeCard {
    fn on_mount(&self, _node: NodeId) {
        self.mounted_hits.set(self.mounted_hits.get() + 1);
    }

    fn on_freeze(&self, _node: NodeId) {
        self.frozen_hits.set(self.frozen_hits.get() + 1);
    }

    fn on_resume(&self, _node: NodeId) {
        self.resumed_hits.set(self.resumed_hits.get() + 1);
    }

    fn render(&self) -> NodeId {
        let card_style: Style = style! {
            FlexDirection::Column
            AlignItems::Center
            Overflow::Hidden
            width: Length::Px(180.0)
            padding: Edges::all(12.0)
            background: TEST_BG
        };
        view! {
            view {
                style: card_style
                text {
                    style: {
                        color: TEST_FG
                    }
                    "Macro Component"
                }
            }
        }
    }
}

#[test]
fn inline_style_event_global_local_state_and_component_macros_work_end_to_end() {
    reset_reactive_runtime();
    let inline_st: Style = style! {
        AlignItems::Center
        Overflow::Hidden
        FlexDirection::Row
        width: Length::Px(120.0)
    };
    assert_eq!(inline_st.get_layout().get_align_items(), AlignItems::Center);
    assert_eq!(inline_st.get_layout().get_overflow(), Overflow::Hidden);
    assert_eq!(
        inline_st.get_layout().get_flex_direction(),
        FlexDirection::Row
    );
    assert_eq!(inline_st.get_layout().get_width(), Length::Px(120.0));
    let store_sig: Signal<MacroTestStore> =
        state!(global MacroTestStore = MacroTestStore { total: 5 });
    let looked_up_store: Option<Signal<MacroTestStore>> = state!(global MacroTestStore);
    assert_eq!(looked_up_store, Some(store_sig));
    let watched_total: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let watched_total_c: Rc<Cell<u32>> = watched_total.clone();
    let _g_watch: Option<Effect> = watch!(global MacroTestStore => move |_prev: &MacroTestStore, next: &MacroTestStore| {
        watched_total_c.set(next.total);
    });
    let _ev_sub: Effect = on!(MacroTestEvent => move |ev: &MacroTestEvent| {
        let _: bool = store_sig.update(|s: &mut MacroTestStore| s.total += ev.value);
    });
    let local_num: LocalState<u32> = state!(10_u32);
    emit!(MacroTestEvent {
        value: local_num.get_untracked(),
    });
    assert_eq!(store_sig.get_untracked().total, 15);
    assert_eq!(watched_total.get(), 15);
    let mounted_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let frozen_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let resumed_hits: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let card: MacroFreezeCard = MacroFreezeCard {
        mounted_hits: mounted_hits.clone(),
        frozen_hits: frozen_hits.clone(),
        resumed_hits: resumed_hits.clone(),
    };
    assert_eq!(card.retention_policy(), PageRetention::Freeze);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let card_c: MacroFreezeCard = card.clone();
    let root_id: NodeId = app.mount(move || card_c.mount());
    assert_eq!(mounted_hits.get(), 1);
    app.get_scene().freeze_subtree(root_id);
    assert_eq!(frozen_hits.get(), 1);
    app.get_scene().resume_subtree(root_id);
    assert_eq!(resumed_hits.get(), 1);
    let stats: FrameStats = app.step_frame().unwrap();
    assert_ne!(stats.get_frame_hash(), 0);
}

#[test]
fn selectable_and_selection_color_work_in_style_and_view_macros() {
    reset_reactive_runtime();
    let tint: Color = Color::rgba(37, 99, 235, 96);
    let styled: Style = style! {
        selectable: true
        selection_color: tint
    };
    assert!(styled.get_text().get_selectable());
    assert_eq!(styled.get_text().selection_color(), Some(tint));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let captured_txt: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cap_c: Rc<Cell<NodeId>> = captured_txt.clone();
    let _: NodeId = app.mount(move || {
        let mut txt_id: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: {
                    selectable: true
                    selection_color: tint
                }
                text {
                    node_ref: txt_id
                    style: {
                        color: TEST_FG
                    }
                    "Selectable Macro Text"
                }
            }
        };
        cap_c.set(txt_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let target: NodeId = captured_txt.get();
    let is_sel: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.is_node_selectable(target), false);
    assert!(is_sel);
    let (sel_copy, sel_all, sel_none): (NodeId, NodeId, NodeId) = {
        let copy_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let all_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let none_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let cc: Rc<Cell<NodeId>> = Rc::clone(&copy_cell);
        let ac: Rc<Cell<NodeId>> = Rc::clone(&all_cell);
        let nc: Rc<Cell<NodeId>> = Rc::clone(&none_cell);
        let _: NodeId = app.mount(move || {
            let mut copy_id: NodeId = NodeId::default();
            let mut all_id: NodeId = NodeId::default();
            let mut none_id: NodeId = NodeId::default();
            let root: NodeId = view! {
                column {
                    style: {
                        text_select: TextSelectMode::SelectAndCopy
                    }
                    text {
                        node_ref: copy_id
                        "Copyable"
                    }
                    text {
                        node_ref: all_id
                        style: {
                            text_select: TextSelectMode::All
                        }
                        "Select All"
                    }
                    text {
                        node_ref: none_id
                        style: {
                            text_select: TextSelectMode::None
                        }
                        "Opt Out"
                    }
                }
            };
            cc.set(copy_id);
            ac.set(all_id);
            nc.set(none_id);
            root
        });
        (copy_cell.get(), all_cell.get(), none_cell.get())
    };
    let modes: (TextSelectMode, TextSelectMode, TextSelectMode) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.effective_text_select_mode(sel_copy),
                tree.effective_text_select_mode(sel_all),
                tree.effective_text_select_mode(sel_none),
            )
        },
        (
            TextSelectMode::None,
            TextSelectMode::None,
            TextSelectMode::SelectAndCopy,
        ),
    );
    assert_eq!(
        modes,
        (
            TextSelectMode::SelectAndCopy,
            TextSelectMode::All,
            TextSelectMode::None
        )
    );
}

#[derive(Clone)]
struct MacroSystemLifecycleCard {
    log: Rc<RefCell<Vec<String>>>,
}

#[component]
impl MacroSystemLifecycleCard {
    fn on_appear(&self) {
        let Self { log } = self;
        log.borrow_mut().push("appear".to_string());
    }

    fn on_disappear(&self) {
        let Self { log } = self;
        log.borrow_mut().push("disappear".to_string());
    }

    fn on_foreground(&self) {
        let Self { log } = self;
        log.borrow_mut().push("foreground".to_string());
    }

    fn on_background(&self) {
        let Self { log } = self;
        log.borrow_mut().push("background".to_string());
    }

    fn on_inactive(&self) {
        let Self { log } = self;
        log.borrow_mut().push("inactive".to_string());
    }

    fn on_terminate(&self) {
        let Self { log } = self;
        log.borrow_mut().push("terminate".to_string());
    }

    fn on_system_event(&self, event: &SystemEvent) {
        let Self { log } = self;
        if let SystemEvent::DeepLink(uri) = event {
            log.borrow_mut().push(format!("deeplink:{uri}"));
        }
    }

    fn render(&self) -> NodeId {
        view! {
            column {
                style: {
                    width: Length::Px(200.0)
                }
                text {
                    style: {
                        color: TEST_FG
                    }
                    "System Lifecycle Component"
                }
            }
        }
    }
}

#[test]
fn component_macro_wires_system_lifecycle_hooks_and_subtree_visibility() {
    reset_reactive_runtime();
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let card: MacroSystemLifecycleCard = MacroSystemLifecycleCard { log: log.clone() };
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let card_c: MacroSystemLifecycleCard = card.clone();
    let root_id: NodeId = app.mount(move || card_c.mount());
    let _: FrameStats = app.step_frame().unwrap();
    app.dispatch_system_event(SystemEvent::Background);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "inactive".to_string(),
            "disappear".to_string(),
            "background".to_string(),
        ]
    );
    app.dispatch_system_event(SystemEvent::Foreground);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "inactive".to_string(),
            "disappear".to_string(),
            "background".to_string(),
            "appear".to_string(),
            "foreground".to_string(),
        ]
    );
    app.dispatch_system_event(SystemEvent::DeepLink("euv://macro/test".to_string()));
    app.get_context().emit_subtree_disappear(root_id);
    app.get_context().emit_subtree_appear(root_id);
    app.dispatch_system_event(SystemEvent::Terminate);
    assert_eq!(
        log.borrow().as_slice(),
        &[
            "inactive".to_string(),
            "disappear".to_string(),
            "background".to_string(),
            "appear".to_string(),
            "foreground".to_string(),
            "deeplink:euv://macro/test".to_string(),
            "disappear".to_string(),
            "appear".to_string(),
            "inactive".to_string(),
            "disappear".to_string(),
            "terminate".to_string(),
        ]
    );
}

#[test]
fn euv_attr_macro_and_dsl_schemas_work_end_to_end() {
    reset_reactive_runtime();
    let _: fn() = StyleProps::width;
    let _: fn() = StyleProps::columns;
    let _: fn() = ViewElement::element;
    let _: fn() = ColumnElement::style;
    let _: fn() = RowElement::on_click;
    let _: fn() = GridElement::bind_children;
    let _: fn() = ScrollElement::style;
    let _: fn() = PortalElement::style;
    let _: fn() = FragmentElement::node_ref;
    let _: fn() = TextElement::style;
    let _: fn() = InputElement::value;
    let _: fn() = ImageElement::source;
    let _: fn() = CanvasElement::painter;
    let _: fn() = CanvasElement::caching;
    let _: fn() = SlotElement::id;
    let _: fn() = PageSlotElement::route;
    {
        #[euv(
            title = "Macro Entry",
            width = 320,
            height = 200,
            render = software,
            headless = true,
            fullscreen = false
        )]
        fn app() -> NodeId {
            view! {
                column {
                    style: {
                        width: Length::Percent(100.0)
                        padding: Edges::all(8.0)
                    }
                    text {
                        style: {
                            color: TEST_FG
                        }
                        "Entry Macro Ready"
                    }
                }
            }
        }
        main();
    }
    {
        #[euv(headless = true, render = software)]
        fn main() -> NodeId {
            view! {
                text {
                    "Main Node Entry"
                }
            }
        }
        main();
    }
    {
        #[euv]
        fn bootstrap() -> Result<App, PlatformError> {
            let mut win: WindowConfig = WindowConfig::default();
            win.set_size(240, 120).set_render(RenderConfig::software());
            let mut cfg: AppConfig = AppConfig::default();
            cfg.set_window(win);
            let mut app: App = App::headless(cfg)?;
            let _: NodeId = app.mount(|| view! { text { "Bootstrap Entry" } });
            Ok(app)
        }
        main();
    }
}

#[derive(Clone, Props)]
struct PureRenderOnlyBadge {
    label: String,
}

#[component]
impl PureRenderOnlyBadge {
    fn render(&self) -> NodeId {
        let label_text: String = self.label.clone();
        view! {
            text {
                { label_text }
            }
        }
    }
}

#[test]
fn component_needs_lifecycle_fast_path_and_canvas_caching_dsl_work() {
    reset_reactive_runtime();
    const {
        assert!(!<PureRenderOnlyBadge as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroFreezeCard as Component>::NEEDS_LIFECYCLE);
    }
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let badge_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let static_canvas_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dyn_canvas_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_c: Rc<Cell<NodeId>> = Rc::clone(&badge_cell);
    let static_c: Rc<Cell<NodeId>> = Rc::clone(&static_canvas_cell);
    let dyn_c: Rc<Cell<NodeId>> = Rc::clone(&dyn_canvas_cell);
    let _: NodeId = app.mount(move || {
        let badge: NodeId = view! {
            PureRenderOnlyBadge {
                label: "ZeroAlloc".to_string()
            }
        };
        let mut static_cv: NodeId = NodeId::default();
        let mut dyn_cv: NodeId = NodeId::default();
        let draw_icon: fn(Rect, &mut DisplayList) = |_rect: Rect, _dl: &mut DisplayList| {};
        let draw_anim: fn(Rect, &mut DisplayList) = |_rect: Rect, _dl: &mut DisplayList| {};
        let root: NodeId = view! {
            column {
                { badge }
                canvas {
                    node_ref: static_cv
                    caching: CanvasCaching::RetainedStatic
                    style: {
                        width: Length::Px(24.0)
                        height: Length::Px(24.0)
                    }
                    painter: draw_icon
                }
                canvas {
                    node_ref: dyn_cv
                    style: {
                        width: Length::Px(24.0)
                        height: Length::Px(24.0)
                    }
                    painter: draw_anim
                }
            }
        };
        badge_c.set(badge);
        static_c.set(static_cv);
        dyn_c.set(dyn_cv);
        root
    });
    let badge_id: NodeId = badge_cell.get();
    let static_id: NodeId = static_canvas_cell.get();
    let dyn_id: NodeId = dyn_canvas_cell.get();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(!tree.has_extras(badge_id));
            assert!(!tree.has_lifecycle(badge_id));
            assert_eq!(
                tree.get_node(static_id).map(SceneNode::get_kind),
                Some(&NodeKind::Canvas(CanvasCaching::RetainedStatic))
            );
            assert_eq!(
                tree.get_node(dyn_id).map(SceneNode::get_kind),
                Some(&NodeKind::Canvas(CanvasCaching::DynamicPerFrame))
            );
        },
        (),
    );
}

#[derive(Clone, Props)]
struct MacroStyledCard {
    title: String,
    style: Option<Style>,
}

#[component]
impl MacroStyledCard {
    fn render(&self) -> NodeId {
        let Self { title, style } = self;
        let card_st: Style = style! {
            width: Length::Percent(100.0)
            padding: Edges::all(8.0)
        }
        .with_overrides(*style);
        view! {
            column {
                style: card_st
                text {
                    { title.as_str() }
                }
            }
        }
    }
}

#[test]
fn custom_component_accepts_inline_style_block_and_merges_overrides() {
    reset_reactive_runtime();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).unwrap();
    let inline_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let expr_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let none_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let ic: Rc<Cell<NodeId>> = Rc::clone(&inline_slot);
    let ec: Rc<Cell<NodeId>> = Rc::clone(&expr_slot);
    let nc: Rc<Cell<NodeId>> = Rc::clone(&none_slot);
    let _: NodeId = app.mount(move || {
        let mut inline_id: NodeId = NodeId::default();
        let mut expr_id: NodeId = NodeId::default();
        let mut none_id: NodeId = NodeId::default();
        let preset: Style = style! {
            max_width: Length::Px(260.0)
            gap: 10.0
        };
        let root: NodeId = view! {
            column {
                MacroStyledCard {
                    node_ref: inline_id
                    title: "Inline"
                    style: {
                        width: Length::Px(180.0)
                        padding: Edges::all(16.0)
                        text_select: TextSelectMode::SelectAndCopy
                    }
                }
                MacroStyledCard {
                    node_ref: expr_id
                    title: "Preset"
                    style: preset
                }
                MacroStyledCard {
                    node_ref: none_id
                    title: "Default"
                    style: None
                }
            }
        };
        ic.set(inline_id);
        ec.set(expr_id);
        nc.set(none_id);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    let inline_id: NodeId = inline_slot.get();
    let expr_id: NodeId = expr_slot.get();
    let none_id: NodeId = none_slot.get();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let st_inline: Style = tree.get_node(inline_id).unwrap().get_style();
            assert_eq!(st_inline.get_layout().get_width(), Length::Px(180.0));
            assert_eq!(st_inline.get_layout().get_padding(), Edges::all(16.0));
            assert_eq!(
                st_inline.get_text().text_select_mode(),
                Some(TextSelectMode::SelectAndCopy)
            );
            let st_expr: Style = tree.get_node(expr_id).unwrap().get_style();
            assert_eq!(st_expr.get_layout().get_width(), Length::Percent(100.0));
            assert_eq!(st_expr.get_layout().get_max_width(), Length::Px(260.0));
            assert!((st_expr.get_layout().get_row_gap() - 10.0).abs() < 0.01);
            let st_none: Style = tree.get_node(none_id).unwrap().get_style();
            assert_eq!(st_none.get_layout().get_width(), Length::Percent(100.0));
            assert_eq!(st_none.get_layout().get_padding(), Edges::all(8.0));
        },
        (),
    );
}

fn collect_workspace_markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            let name: &str = path.file_name().and_then(OsStr::to_str).unwrap_or("");
            if matches!(name, "target" | "node_modules" | ".git") {
                continue;
            }
            collect_workspace_markdown_files(&path, out);
        } else if path.extension().and_then(OsStr::to_str) == Some("md") {
            out.push(path);
        }
    }
}

fn find_loose_style_keys_in_markdown_view_blocks(text: &str) -> Vec<String> {
    const STYLE_KEYS: &[&str] = &[
        "direction",
        "display",
        "position",
        "inset",
        "width",
        "height",
        "min_width",
        "min_height",
        "max_width",
        "max_height",
        "aspect_ratio",
        "padding",
        "margin",
        "gap",
        "background",
        "gradient",
        "shadow",
        "focus_ring",
        "cursor",
        "pointer_events",
        "stop_scroll_propagation",
        "stop_event_propagation",
        "color",
        "radius",
        "align",
        "justify",
        "flex_grow",
        "flex_shrink",
        "flex_wrap",
        "overflow",
        "font_size",
        "font_weight",
        "font_family",
        "italic",
        "text_align",
        "text_overflow",
        "selectable",
        "text_select",
        "selection_color",
        "opacity",
        "z_index",
        "border",
        "columns",
        "grid",
        "height_px",
        "border_radius",
        "border_width",
        "border_color",
        "align_items",
        "justify_content",
        "bg",
        "text_color",
        "backdrop_blur",
        "flex",
    ];
    let bytes: &[u8] = text.as_bytes();
    let len: usize = bytes.len();
    let mut violations: Vec<String> = Vec::new();
    let mut search_idx: usize = 0;
    while let Some(rel) = text[search_idx..].find("view!") {
        let pos: usize = search_idx + rel;
        let after: usize = pos + 5;
        let mut brace: usize = after;
        while brace < len && bytes[brace].is_ascii_whitespace() {
            brace += 1;
        }
        if brace >= len || bytes[brace] != b'{' {
            search_idx = after;
            continue;
        }
        let mut depth: usize = 0;
        let mut end: usize = brace;
        let mut in_str: bool = false;
        let mut esc: bool = false;
        while end < len {
            let b: u8 = bytes[end];
            if in_str {
                if esc {
                    esc = false;
                } else if b == b'\\' {
                    esc = true;
                } else if b == b'"' {
                    in_str = false;
                }
            } else if b == b'"' {
                in_str = true;
            } else if b == b'{' {
                depth += 1;
            } else if b == b'}' {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            end += 1;
        }
        let block: &str = &text[brace..=end.min(len - 1)];
        let bbytes: &[u8] = block.as_bytes();
        let blen: usize = bbytes.len();
        let mut style_stack: Vec<bool> = Vec::new();
        let mut i: usize = 0;
        let mut prev_tok: String = String::new();
        let mut prev2_tok: String = String::new();
        while i < blen {
            let b: u8 = bbytes[i];
            if b == b'/' && i + 1 < blen && bbytes[i + 1] == b'/' {
                while i < blen && bbytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if b == b'"' {
                i += 1;
                while i < blen {
                    if bbytes[i] == b'\\' {
                        i += 2;
                    } else if bbytes[i] == b'"' {
                        i += 1;
                        break;
                    } else {
                        i += 1;
                    }
                }
                prev2_tok = prev_tok;
                prev_tok = "\"\"".to_string();
                continue;
            }
            if b == b'{' {
                let is_style: bool = prev2_tok == "style" && (prev_tok == ":" || prev_tok == "!");
                style_stack.push(is_style);
                prev2_tok = prev_tok;
                prev_tok = "{".to_string();
                i += 1;
                continue;
            }
            if b == b'}' {
                let _: Option<bool> = style_stack.pop();
                prev2_tok = prev_tok;
                prev_tok = "}".to_string();
                i += 1;
                continue;
            }
            if b.is_ascii_alphabetic() || b == b'_' {
                let start: usize = i;
                i += 1;
                while i < blen && (bbytes[i].is_ascii_alphanumeric() || bbytes[i] == b'_') {
                    i += 1;
                }
                let ident: &str = &block[start..i];
                let mut probe: usize = i;
                while probe < blen && (bbytes[probe] == b' ' || bbytes[probe] == b'\t') {
                    probe += 1;
                }
                let is_prop_colon: bool = probe < blen
                    && bbytes[probe] == b':'
                    && (probe + 1 >= blen || bbytes[probe + 1] != b':');
                if is_prop_colon
                    && !style_stack.iter().any(|s: &bool| *s)
                    && STYLE_KEYS.contains(&ident)
                {
                    let line_no: usize = text[..pos + start]
                        .bytes()
                        .filter(|c: &u8| *c == b'\n')
                        .count()
                        + 1;
                    violations.push(format!("L{line_no}:{ident}"));
                }
                prev2_tok = prev_tok;
                prev_tok = ident.to_string();
                continue;
            }
            if !b.is_ascii_whitespace() {
                prev2_tok = prev_tok;
                prev_tok = (b as char).to_string();
            }
            i += 1;
        }
        search_idx = end + 1;
    }
    violations
}

#[test]
fn workspace_markdown_view_blocks_have_zero_loose_style_props() {
    let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root: &Path = manifest_dir.parent().unwrap();
    let mut md_files: Vec<PathBuf> = Vec::new();
    collect_workspace_markdown_files(workspace_root, &mut md_files);
    assert!(!md_files.is_empty());
    let mut all_violations: Vec<String> = Vec::new();
    for path in md_files.iter() {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        for hit in find_loose_style_keys_in_markdown_view_blocks(&content) {
            all_violations.push(format!("{}:{hit}", path.display()));
        }
    }
    assert!(
        all_violations.is_empty(),
        "Found unconverged loose style props inside markdown view! blocks: {all_violations:?}"
    );
}
