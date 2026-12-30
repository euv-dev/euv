use super::*;

var! {
    const TEST_BG: Color = Color::hex(0x0F172A);
    const TEST_FG: Color = Color::hex(0xF8FAFC);
}

style! {
    c_card {
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(12.0))
        Space::Gap(Length::Number(8.0))
        Paint::Radius(Length::Number(8.0))
        Flex::AlignItems(AlignItems::Start)
        Flex::JustifyContent(JustifyContent::Start)
        Paint::Background(TEST_BG)
        Paint::Border(Border::new(1.0, TEST_FG))
    }
    c_panel {
        Flex::Direction(FlexDirection::Column)
        Space::Padding(Edges::all(12.0))
        Space::Gap(Length::Number(8.0))
        Paint::Radius(Length::Number(8.0))
        Layout::Overflow(Overflow::Hidden)
        Paint::Background(TEST_BG)
        Paint::Border(Border::new(1.0, TEST_FG))
    }
}

fn demo_badge() -> NodeId {
    let row_secondary_style: Style = style! {
        Space::Padding(Edges::symmetric(4.0, 8.0))
        Paint::Background(TEST_BG)
        Paint::Radius(Length::Number(6.0))
    };
    let text_seventeenth_style: Style = style! {
        Text::Color(TEST_FG)
    };
    view! {
        row {
            style: row_secondary_style
            text {
                style: text_seventeenth_style
                "Native"
            }
        }
    }
}

#[test]
fn view_style_tokens_watch_and_computed_macros_work_end_to_end() {
    ReactiveRuntime::reset();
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
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let column_tenth_style: Style = style! {
            c_card()
            Width::Size(Length::Number(300.0))
        };
        let text_sixteenth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_tenth_style
                text {
                    style: text_sixteenth_style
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
    ReactiveRuntime::reset();
    let mut win_a: WindowConfig = WindowConfig::default();
    win_a
        .set_size(280, 160)
        .set_render(RenderConfig::software());
    let mut cfg_a: AppConfig = AppConfig::default();
    cfg_a.set_window(win_a);
    let mut cfg_b: AppConfig = cfg_a.clone();
    let _: &mut AppConfig = cfg_a.set_mode(AppMode::Headless);
    let mut app_macro: App = App::new(cfg_a).unwrap();
    let _: NodeId = app_macro.mount(|| {
        let column_ninth_style: Style = style! {
            c_panel()
            Width::Size(Length::Number(240.0))
        };
        let text_fifteenth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_ninth_style
                text {
                    style: text_fifteenth_style
                    "Native Macro Parity"
                }
            }
        }
    });
    let _: &mut AppConfig = cfg_b.set_mode(AppMode::Headless);
    let mut app_builder: App = App::new(cfg_b).unwrap();
    let _: NodeId = app_builder.mount(|| {
        let panel_style: Style = Style::default()
            .column()
            .padding(Edges::all(12.0))
            .gap(8.0)
            .radius(8.0)
            .overflow(Overflow::Hidden)
            .background(TEST_BG)
            .border(1.0, TEST_FG)
            .width(Length::Number(240.0));
        let mut ctx: Context = Context::current();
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
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 260).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let hub: DynamicUpdateHub = app.get_dynamic_hub().clone();
    let _: NodeId = app.mount(|| {
        let column_eighth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(8.0))
        };
        let text_fourteenth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_eighth_style
                slot {
                    id: "macro_banner"
                    text {
                        style: text_fourteenth_style
                        "Macro Fallback Banner"
                    }
                }
                page_slot {
                    route: "/macro-page"
                    text {
                        style: text_fourteenth_style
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
        Flex::Direction(FlexDirection::Row)
        Width::Min(Length::Number(120.0))
        Height::Min(Length::Number(40.0))
        Height::Max(Length::Number(160.0))
        Flex::Shrink(FlexFactor::None)
        Aspect::Ratio(Ratio::Number(2.0))
        Interact::Cursor(CursorIcon::Pointer)
        Text::Align(TextAlign::Center)
        Text::Family(FontFamily::Monospace)
        Paint::Gradient(LinearGradient::new(90.0, TEST_BG, TEST_FG))
        Paint::Shadow(Shadow::new(0.0, 2.0, 6.0, 0.0, Color::rgba(0, 0, 0, 40)))
    }
}

#[test]
fn reactive_shorthand_and_extended_view_style_macros_work() {
    ReactiveRuntime::reset();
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
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let _: NodeId = app.mount(|| {
        let column_seventh_style: Style = style! {
            c_extended()
            Width::Min(Length::Number(160.0))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let text_thirteenth_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Align(TextAlign::Center)
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_seventh_style
                on_hover: |_ev: &Event| {}
                on_key: |_ev: &Event| {}
                text {
                    style: text_thirteenth_style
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
        Flex::Direction(FlexDirection::Row)
        Space::Padding(Edges::symmetric(6.0, 12.0))
        Paint::Background(bg)
        Paint::Radius(Length::Number(radius))
        Interact::PointerEvents(PointerEvents::Auto)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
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
        let column_sixth_style: Style = style! {
            Space::Padding(Edges::all(12.0))
            Space::Gap(Length::Number(6.0))
            Paint::Background(TEST_BG)
            Paint::Radius(Length::Number(if elevated { 12.0 } else { 6.0 }))
        };
        let text_twelfth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_sixth_style
                text {
                    style: text_twelfth_style
                    { title }
                }
                if let Some(sub) = subtitle {
                    text {
                        style: text_twelfth_style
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
    ReactiveRuntime::reset();
    let mut win_a: WindowConfig = WindowConfig::default();
    win_a
        .set_size(360, 520)
        .set_render(RenderConfig::software());
    let mut cfg_a: AppConfig = AppConfig::default();
    cfg_a.set_window(win_a);
    let mut cfg_b: AppConfig = cfg_a.clone();
    let _: &mut AppConfig = cfg_a.set_mode(AppMode::Headless);
    let mut app_macro: App = App::new(cfg_a).unwrap();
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
        let extra: Vec<NodeId> = vec![{
            let text_eleventh_style: Style = style! {
                Text::Color(TEST_FG)
            };
            view! {
                text {
                    style: text_eleventh_style
                    "SpreadItem"
                }
            }
        }];
        let text_tenth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        let sibling_after_bare_comp: NodeId = view! {
            text {
                style: text_tenth_style
                "AfterBareComp"
            }
        };
        let mut local_input: NodeId = NodeId::default();
        let mut local_card: NodeId = NodeId::default();
        let column_fifth_style: Style = style! {
            Width::Size(Length::Number(340.0))
            Space::Gap(Length::Number(8.0))
        };
        let text_ninth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        let root: NodeId = view! {
            column {
                style: column_fifth_style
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
                                style: text_ninth_style
                                { label }
                            }
                        }
                    }
                    match mode {
                        1 => text { style: text_ninth_style
                        "Mode1" },
                        2 => fragment {
                            text { style: text_ninth_style
                            "Mode2A" }
                            text { style: text_ninth_style
                            "Mode2B" }
                        },
                        _ => text { style: text_ninth_style
                        "Other" },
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
                            let text_eighth_style: Style = style! {
                                Text::Color(TEST_FG)
                            };
                            view! {
                                text {
                                    style: text_eighth_style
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
                    on_pointer_enter: |_ev: &Event| {}
                    on_pointer_leave: |_ev: &Event| {}
                    on_focus: |_ev: &Event| {}
                    on_blur: |_ev: &Event| {}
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
    let mut app_in_ctx: App = App::new({
        let mut headless_cfg: AppConfig = cfg_b.clone();
        let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless);
        headless_cfg
    })
    .unwrap();
    let _: NodeId = app_in_ctx.mount(|| {
        let row_style: Style = style! {
            Space::Padding(Edges::all(8.0))
            Space::Gap(Length::Number(6.0))
            Paint::Background(TEST_BG)
            Space::Inset(Inset::new(Some(0.0), None, None, Some(0.0)))
        };
        let text_seventh_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            row {
                style: row_style
                text { style: text_seventh_style
                "A" }
                text { style: text_seventh_style
                "B" }
            }
        }
    });
    let _: &mut AppConfig = cfg_b.set_mode(AppMode::Headless);
    let mut app_builder: App = App::new(cfg_b).unwrap();
    let _: NodeId = app_builder.mount(|| {
        let mut ctx: Context = Context::current();
        let row_id: NodeId = ctx.view(
            Style::default()
                .row()
                .padding(Edges::all(8.0))
                .gap(6.0)
                .background(TEST_BG)
                .inset(Some(0.0), None, None, Some(0.0)),
        );
        let node_id: NodeId = ctx.text("A".to_string(), Style::default().color(TEST_FG));
        let target_node_id: NodeId = ctx.text("B".to_string(), Style::default().color(TEST_FG));
        ctx.append_many(row_id, &[node_id, target_node_id]);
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

#[component(lifecycle)]
#[derive(Clone)]
struct MacroFreezeCard {
    mounted_hits: Rc<Cell<u32>>,
    frozen_hits: Rc<Cell<u32>>,
    resumed_hits: Rc<Cell<u32>>,
}

impl Lifecycle for MacroFreezeCard {
    fn retention_policy(&self) -> PageRetention {
        PageRetention::Freeze
    }

    fn on_mount(&self, _node: NodeId) {
        self.mounted_hits.set(self.mounted_hits.get() + 1);
    }

    fn on_freeze(&self, _node: NodeId) {
        self.frozen_hits.set(self.frozen_hits.get() + 1);
    }

    fn on_resume(&self, _node: NodeId) {
        self.resumed_hits.set(self.resumed_hits.get() + 1);
    }
}

impl MacroFreezeCard {
    fn render(&self) -> NodeId {
        let card_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::AlignItems(AlignItems::Center)
            Layout::Overflow(Overflow::Hidden)
            Width::Size(Length::Number(180.0))
            Space::Padding(Edges::all(12.0))
            Paint::Background(TEST_BG)
        };
        let text_sixth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            view {
                style: card_style
                text {
                    style: text_sixth_style
                    "Macro Component"
                }
            }
        }
    }
}

#[test]
fn inline_style_event_global_local_state_and_component_macros_work_end_to_end() {
    ReactiveRuntime::reset();
    let inline_st: Style = style! {
        Flex::AlignItems(AlignItems::Center)
        Layout::Overflow(Overflow::Hidden)
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Number(120.0))
    };
    assert_eq!(inline_st.get_layout().get_align_items(), AlignItems::Center);
    assert_eq!(inline_st.get_layout().get_overflow(), Overflow::Hidden);
    assert_eq!(
        inline_st.get_layout().get_flex_direction(),
        FlexDirection::Row
    );
    assert_eq!(inline_st.get_layout().get_width(), Length::Number(120.0));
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
                let _: bool = {
            if let Some(mut updated_value) = store_sig.try_get_untracked() {
                {
    let s: &mut MacroTestStore = &mut updated_value;
    s.total += ev.value;
    }
                store_sig.set(updated_value)
            } else {
                false
            }
        };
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
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
    ReactiveRuntime::reset();
    let tint: Color = Color::rgba(37, 99, 235, 96);
    let styled: Style = style! {
        Text::Selectable(Toggle::On)
        Text::SelectionColor(tint)
    };
    assert!(styled.get_text().get_selectable());
    assert_eq!(styled.get_text().selection_color(), Some(tint));
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let captured_txt: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cap_c: Rc<Cell<NodeId>> = captured_txt.clone();
    let _: NodeId = app.mount(move || {
        let mut txt_id: NodeId = NodeId::default();
        let column_quaternary_style: Style = style! {
            Text::Selectable(Toggle::On)
            Text::SelectionColor(tint)
        };
        let text_fifth_style: Style = style! {
            Text::Color(TEST_FG)
        };
        let root: NodeId = view! {
            column {
                style: column_quaternary_style
                text {
                    node_ref: txt_id
                    style: text_fifth_style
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
            let column_tertiary_style: Style = style! {
                Text::SelectMode(TextSelectMode::SelectAndCopy)
            };
            let text_tertiary_style: Style = style! {
                Text::SelectMode(TextSelectMode::All)
            };
            let text_quaternary_style: Style = style! {
                Text::SelectMode(TextSelectMode::None)
            };
            let root: NodeId = view! {
                column {
                    style: column_tertiary_style
                    text {
                        node_ref: copy_id
                        "Copyable"
                    }
                    text {
                        node_ref: all_id
                        style: text_tertiary_style
                        "Select All"
                    }
                    text {
                        node_ref: none_id
                        style: text_quaternary_style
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

#[component(lifecycle)]
#[derive(Clone)]
struct MacroSystemLifecycleCard {
    log: Rc<RefCell<Vec<String>>>,
}

impl Lifecycle for MacroSystemLifecycleCard {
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
}

impl MacroSystemLifecycleCard {
    fn render(&self) -> NodeId {
        let column_secondary_style: Style = style! {
            Width::Size(Length::Number(200.0))
        };
        let text_secondary_style: Style = style! {
            Text::Color(TEST_FG)
        };
        view! {
            column {
                style: column_secondary_style
                text {
                    style: text_secondary_style
                    "System Lifecycle Component"
                }
            }
        }
    }
}

#[test]
fn component_macro_wires_system_lifecycle_hooks_and_subtree_visibility() {
    ReactiveRuntime::reset();
    let log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let card: MacroSystemLifecycleCard = MacroSystemLifecycleCard { log: log.clone() };
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
    ReactiveRuntime::reset();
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
            let column_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::all(8.0))
            };
            let text_style: Style = style! {
                Text::Color(TEST_FG)
            };
            view! {
                column {
                    style: column_style
                    text {
                        style: text_style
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
            let mut config_spec: AppConfig = AppConfig::default();
            config_spec.set_window(win);
            let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
            let mut app: App = App::new(config_spec)?;
            let _: NodeId = app.mount(|| view! { text { "Bootstrap Entry" } });
            Ok(app)
        }
        main();
    }
    {
        #[euv(guest = true)]
        fn guest_bootstrap() -> Result<App, PlatformError> {
            let mut win: WindowConfig = WindowConfig::default();
            win.set_size(240, 120).set_render(RenderConfig::software());
            let mut config_spec: AppConfig = AppConfig::default();
            config_spec.set_window(win);
            let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
            let mut app: App = App::new(config_spec)?;
            let _: NodeId = app.mount(|| view! { text { "Guest Entry" } });
            Ok(app)
        }
        main();
    }
}

#[component]
#[derive(Clone, Props)]
struct PureRenderOnlyBadge {
    label: String,
}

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
    ReactiveRuntime::reset();
    const {
        assert!(!<PureRenderOnlyBadge as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroFreezeCard as Component>::NEEDS_LIFECYCLE);
    }
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
        let draw_icon: fn(Rect, &mut DisplayList) =
            |_rect: Rect, _display_list: &mut DisplayList| {};
        let draw_anim: fn(Rect, &mut DisplayList) =
            |_rect: Rect, _draw_commands: &mut DisplayList| {};
        let canvas_style: Style = style! {
            Width::Size(Length::Number(24.0))
            Height::Size(Length::Number(24.0))
        };
        let root: NodeId = view! {
            column {
                { badge }
                canvas {
                    node_ref: static_cv
                    caching: CanvasCaching::RetainedStatic
                    style: canvas_style
                    painter: draw_icon
                }
                canvas {
                    node_ref: dyn_cv
                    style: canvas_style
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

#[component]
#[derive(Clone, Props)]
struct MacroStyledCard {
    title: String,
    style: Option<Style>,
}

impl MacroStyledCard {
    fn render(&self) -> NodeId {
        let Self { title, style } = self;
        let card_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(8.0))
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
    ReactiveRuntime::reset();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(400, 300).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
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
            Width::Max(Length::Number(260.0))
            Space::Gap(Length::Number(10.0))
        };
        let macro_styled_card_style: Style = style! {
            Width::Size(Length::Number(180.0))
            Space::Padding(Edges::all(16.0))
            Text::SelectMode(TextSelectMode::SelectAndCopy)
        };
        let root: NodeId = view! {
            column {
                MacroStyledCard {
                    node_ref: inline_id
                    title: "Inline"
                    style: macro_styled_card_style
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
            assert_eq!(st_inline.get_layout().get_width(), Length::Number(180.0));
            assert_eq!(st_inline.get_layout().get_padding(), Edges::all(16.0));
            assert_eq!(
                st_inline.get_text().text_select_mode(),
                Some(TextSelectMode::SelectAndCopy)
            );
            let st_expr: Style = tree.get_node(expr_id).unwrap().get_style();
            assert_eq!(st_expr.get_layout().get_width(), Length::Percent(100.0));
            assert_eq!(st_expr.get_layout().get_max_width(), Length::Number(260.0));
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
            let blue_val: u8 = bytes[end];
            if in_str {
                if esc {
                    esc = false;
                } else if blue_val == b'\\' {
                    esc = true;
                } else if blue_val == b'"' {
                    in_str = false;
                }
            } else if blue_val == b'"' {
                in_str = true;
            } else if blue_val == b'{' {
                depth += 1;
            } else if blue_val == b'}' {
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
        let mut component_stack: Vec<bool> = Vec::new();
        let mut item_index: usize = 0;
        let mut prev_tok: String = String::new();
        let mut prev2_tok: String = String::new();
        while item_index < blen {
            let byte_val: u8 = bbytes[item_index];
            if byte_val == b'/' && item_index + 1 < blen && bbytes[item_index + 1] == b'/' {
                while item_index < blen && bbytes[item_index] != b'\n' {
                    item_index += 1;
                }
                continue;
            }
            if byte_val == b'"' {
                item_index += 1;
                while item_index < blen {
                    if bbytes[item_index] == b'\\' {
                        item_index += 2;
                    } else if bbytes[item_index] == b'"' {
                        item_index += 1;
                        break;
                    } else {
                        item_index += 1;
                    }
                }
                prev2_tok = prev_tok;
                prev_tok = "\"\"".to_string();
                continue;
            }
            if byte_val == b'{' {
                let is_style: bool = prev2_tok == "style" && (prev_tok == ":" || prev_tok == "!");
                let is_component: bool = prev_tok
                    .chars()
                    .next()
                    .is_some_and(|ch: char| ch.is_ascii_uppercase());
                style_stack.push(is_style);
                component_stack.push(is_component);
                prev2_tok = prev_tok;
                prev_tok = "{".to_string();
                item_index += 1;
                continue;
            }
            if byte_val == b'}' {
                let _: Option<bool> = style_stack.pop();
                let _: Option<bool> = component_stack.pop();
                prev2_tok = prev_tok;
                prev_tok = "}".to_string();
                item_index += 1;
                continue;
            }
            if byte_val.is_ascii_alphabetic() || byte_val == b'_' {
                let start: usize = item_index;
                item_index += 1;
                while item_index < blen
                    && (bbytes[item_index].is_ascii_alphanumeric() || bbytes[item_index] == b'_')
                {
                    item_index += 1;
                }
                let ident: &str = &block[start..item_index];
                let mut probe: usize = item_index;
                while probe < blen && (bbytes[probe] == b' ' || bbytes[probe] == b'\t') {
                    probe += 1;
                }
                let is_prop_colon: bool = probe < blen
                    && bbytes[probe] == b':'
                    && (probe + 1 >= blen || bbytes[probe + 1] != b':');
                let in_component_props: bool = component_stack.last().copied().unwrap_or(false);
                if is_prop_colon
                    && !in_component_props
                    && !style_stack.iter().any(|flag_value: &bool| *flag_value)
                    && STYLE_KEYS.contains(&ident)
                {
                    let line_no: usize = text[..pos + start]
                        .bytes()
                        .filter(|char_item: &u8| *char_item == b'\n')
                        .count()
                        + 1;
                    violations.push(format!("L{line_no}:{ident}"));
                }
                prev2_tok = prev_tok;
                prev_tok = ident.to_string();
                continue;
            }
            if !byte_val.is_ascii_whitespace() {
                prev2_tok = prev_tok;
                prev_tok = (byte_val as char).to_string();
            }
            item_index += 1;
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

#[component(retention = Destroy)]
struct MacroDestroyRetentionCard {
    label: String,
}

impl MacroDestroyRetentionCard {
    fn render(&self) -> NodeId {
        let txt: String = self.label.clone();
        view! {
            text {
                { txt }
            }
        }
    }
}

#[component(retention = Alive)]
struct MacroAliveGenericCard<T>
where
    T: ToString + 'static,
{
    payload: T,
}

impl<T> MacroAliveGenericCard<T>
where
    T: ToString + 'static,
{
    fn render(&self) -> NodeId {
        let txt: String = self.payload.to_string();
        view! {
            text {
                { txt }
            }
        }
    }
}

#[test]
fn struct_component_attr_supports_retention_lifecycle_and_generics() {
    ReactiveRuntime::reset();
    const {
        assert!(!<PureRenderOnlyBadge as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroFreezeCard as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroSystemLifecycleCard as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroDestroyRetentionCard as Component>::NEEDS_LIFECYCLE);
        assert!(<MacroAliveGenericCard<u32> as Component>::NEEDS_LIFECYCLE);
    }
    let destroy_card: MacroDestroyRetentionCard = MacroDestroyRetentionCard {
        label: "ephemeral".to_string(),
    };
    assert_eq!(destroy_card.retention_policy(), PageRetention::Destroy);
    let alive_card: MacroAliveGenericCard<u32> = MacroAliveGenericCard { payload: 42 };
    assert_eq!(alive_card.retention_policy(), PageRetention::Alive);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(240, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let app: App = App::new(config_spec).unwrap();
    let mounted_ids: (NodeId, NodeId) = Context::with(app.get_context().clone(), || {
        let id_a: NodeId = destroy_card.mount();
        let id_b: NodeId = alive_card.mount();
        (id_a, id_b)
    });
    let texts: (Option<String>, Option<String>) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let text_a: Option<String> = match tree.get_node(mounted_ids.0).map(SceneNode::get_kind)
            {
                Some(NodeKind::Text(txt)) => Some(txt.clone()),
                _ => None,
            };
            let text_b: Option<String> = match tree.get_node(mounted_ids.1).map(SceneNode::get_kind)
            {
                Some(NodeKind::Text(txt)) => Some(txt.clone()),
                _ => None,
            };
            (text_a, text_b)
        },
        (None, None),
    );
    assert_eq!(
        texts,
        (Some("ephemeral".to_string()), Some("42".to_string()))
    );
}

#[test]
fn style_macro_seven_domain_enums_shorthands_dynamic_exprs_and_size_coexistence() {
    let geometry_box: Size = Size::new(640.0, 360.0);
    let dyn_dir: FlexDirection = FlexDirection::Column;
    let dyn_overflow: Overflow = Overflow::Hidden;
    let use_fixed: bool = true;
    let bg: Color = Color::hex(0x1E293B);
    let fg: Color = Color::hex(0xF8FAFC);
    let border: Border = Border::new(1.0, fg);
    let ring: Border = Border::new(2.0, Color::hex(0x38BDF8));
    let tf: Transform2D = Transform2D::new(2.0, 4.0, 1.0, 1.0, 0.0);
    let macro_style: Style = style! {
        Flex::Direction(dyn_dir)
        Flex::Wrap(FlexWrap::Wrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::AlignSelf(AlignSelf::Stretch)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::Grow(FlexFactor::Number(1.5))
        Flex::Shrink(FlexFactor::None)
        Flex::Basis(Length::Auto)
        Layout::Display(Display::Flex)
        Layout::Position(Position::Relative)
        Layout::Overflow(dyn_overflow)
        Layout::ZIndex(ZIndex::Layer(5))
        Layout::Transform(tf)
        if use_fixed { Width::Size(Length::Number(geometry_box.get_width())) } else { Width::Size(Length::Auto) }
        Height::Size(Length::FitContent)
        Width::Min(Length::Number(120.0))
        Height::Min(Length::Number(40.0))
        Width::Max(Length::Percent(100.0))
        Height::Max(Length::Number(geometry_box.get_height()))
        Aspect::Ratio(Ratio::Number(1.75))
        Space::Padding(Edges::all(12.0))
        Space::Margin(Edges::symmetric(4.0, 8.0))
        Space::RowGap(Length::Number(6.0))
        Space::ColumnGap(Length::Number(10.0))
        Space::Inset(Inset::new(Some(2.0), None, Some(4.0), None))
        Paint::Background(bg)
        Paint::Border(border)
        Paint::FocusRing(ring)
        Paint::Radius(Length::Number(8.0))
        Paint::Opacity(Opacity::Number(0.9))
        Text::Color(fg)
        Text::Size(Length::Number(14.0))
        Text::Weight(FontWeight::Medium)
        Text::Family(FontFamily::Monospace)
        Text::Align(TextAlign::Center)
        Text::Overflow(TextOverflow::Ellipsis)
        Text::LineHeight(LineHeight::Number(1.5))
        Text::LetterSpacing(Length::Number(0.25))
        Text::Italic(Toggle::On)
        Text::Underline(Toggle::On)
        Text::Strikethrough(Toggle::Off)
        Text::SelectMode(TextSelectMode::None)
        Interact::Cursor(CursorIcon::Pointer)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    };
    let fluent_style: Style = Style::default()
        .direction(FlexDirection::Column)
        .wrap(FlexWrap::Wrap)
        .align(AlignItems::Center)
        .align_self(AlignSelf::Stretch)
        .justify(JustifyContent::SpaceBetween)
        .flex_grow(1.5)
        .flex_shrink(0.0)
        .flex_basis(Length::Auto)
        .display(Display::Flex)
        .position(Position::Relative)
        .overflow(Overflow::Hidden)
        .z_index(5)
        .transform(tf)
        .width(Length::Number(640.0))
        .height(Length::FitContent)
        .min_width(Length::Number(120.0))
        .min_height(Length::Number(40.0))
        .max_width(Length::Percent(100.0))
        .max_height(Length::Number(360.0))
        .aspect_ratio(1.75)
        .padding(Edges::all(12.0))
        .margin(Edges::symmetric(4.0, 8.0))
        .row_gap(6.0)
        .column_gap(10.0)
        .inset(Some(2.0), None, Some(4.0), None)
        .background(bg)
        .border(1.0, fg)
        .focus_ring(ring)
        .radius(8.0)
        .opacity(0.9)
        .color(fg)
        .font_size(14.0)
        .font_weight(FontWeight::Medium)
        .font_family(FontFamily::Monospace)
        .text_align(TextAlign::Center)
        .text_overflow(TextOverflow::Ellipsis)
        .line_height(1.5)
        .letter_spacing(0.25)
        .italic(true)
        .underline(true)
        .strikethrough(false)
        .text_select(TextSelectMode::None)
        .cursor(CursorIcon::Pointer)
        .pointer_events(PointerEvents::None)
        .stop_scroll_propagation(true)
        .stop_event_propagation(true);
    assert_eq!(macro_style, fluent_style);
}
