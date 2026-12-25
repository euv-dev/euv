use super::*;

#[test]
fn find_scope_shortcut_routing_handles_focus_selection_hover_modal_and_escape() {
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("headless app");
    let hits_a: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let hits_b: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let hits_modal: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::new(RefCell::new(Vec::new()));
    let esc_input_hits: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let hits_a_cb: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::clone(&hits_a);
    let hits_b_cb: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::clone(&hits_b);
    let hits_m_cb: Rc<RefCell<Vec<(KeyCode, bool, bool)>>> = Rc::clone(&hits_modal);
    let esc_in_cb: Rc<Cell<usize>> = Rc::clone(&esc_input_hits);
    let scope_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scope_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let text_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let child_b_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let find_in_a_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let unrelated_in_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_portal_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let hidden_scope_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sa_c: Rc<Cell<NodeId>> = Rc::clone(&scope_a_cell);
    let sb_c: Rc<Cell<NodeId>> = Rc::clone(&scope_b_cell);
    let ta_c: Rc<Cell<NodeId>> = Rc::clone(&text_a_cell);
    let cb_c: Rc<Cell<NodeId>> = Rc::clone(&child_b_cell);
    let fia_c: Rc<Cell<NodeId>> = Rc::clone(&find_in_a_cell);
    let uin_c: Rc<Cell<NodeId>> = Rc::clone(&unrelated_in_cell);
    let mp_c: Rc<Cell<NodeId>> = Rc::clone(&modal_portal_cell);
    let hs_c: Rc<Cell<NodeId>> = Rc::clone(&hidden_scope_cell);
    let _: NodeId = app.mount(move || {
        let ctx: Context = Context::current();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.create_view(
                    Style::default()
                        .column()
                        .width(Length::Number(800.0))
                        .height(Length::Number(600.0)),
                );
                let mut hidden_st: Style = Style::default()
                    .width(Length::Number(200.0))
                    .height(Length::Number(80.0));
                let _: &mut LayoutStyle = hidden_st.get_mut_layout().set_display(Display::None);
                let hidden_scope: NodeId = tree.create_view(hidden_st);
                if let Some(hn) = tree.get_node_mut(hidden_scope) {
                    hn.get_mut_interaction().set_find_scope(true);
                    hn.get_mut_handlers()
                        .set_on_key_down(Some(Rc::new(RefCell::new(move |_: &Event| {}))));
                }
                let scope_a: NodeId = tree.create_view(
                    Style::default()
                        .column()
                        .width(Length::Number(360.0))
                        .height(Length::Number(140.0)),
                );
                let mut text_a_st: Style = Style::default().font_size(14.0);
                let _: &mut TextStyle = text_a_st
                    .get_mut_text()
                    .set_text_select(Some(TextSelectMode::SelectAndCopy));
                let text_a: NodeId = tree.create_text("alpha beta gamma".to_string(), text_a_st);
                let mut find_in_st: InputNodeState = InputNodeState::default();
                let _: &mut InputNodeState = find_in_st.set_value("alpha".to_string());
                let _: bool = find_in_st.select_all();
                let find_in_a: NodeId = tree.create_node(
                    NodeKind::Input(find_in_st),
                    Style::default()
                        .width(Length::Number(160.0))
                        .height(Length::Number(26.0)),
                );
                if let Some(in_n) = tree.get_node_mut(find_in_a) {
                    in_n.get_mut_interaction().set_focusable(true);
                    in_n.get_mut_handlers()
                        .set_on_key_down(Some(Rc::new(RefCell::new(move |ev: &Event| {
                            if matches!(ev.get_kind(), EventKind::KeyDown(KeyCode::Escape, _)) {
                                esc_in_cb.set(esc_in_cb.get() + 1);
                            }
                        }))));
                }
                if let Some(sa_n) = tree.get_node_mut(scope_a) {
                    sa_n.get_mut_interaction().set_find_scope(true);
                    sa_n.get_mut_handlers()
                        .set_on_key_down(Some(Rc::new(RefCell::new(move |ev: &Event| {
                            if let EventKind::KeyDown(c, m) = *ev.get_kind() {
                                hits_a_cb.borrow_mut().push((
                                    c,
                                    m.get_ctrl() || m.get_meta(),
                                    m.get_shift(),
                                ));
                            }
                        }))));
                }
                tree.append_children(scope_a, &[text_a, find_in_a]);
                let scope_b: NodeId = tree.create_view(
                    Style::default()
                        .column()
                        .width(Length::Number(360.0))
                        .height(Length::Number(140.0)),
                );
                let child_b: NodeId = tree.create_view(
                    Style::default()
                        .width(Length::Number(120.0))
                        .height(Length::Number(32.0)),
                );
                if let Some(cb_n) = tree.get_node_mut(child_b) {
                    cb_n.get_mut_interaction().set_focusable(true);
                }
                if let Some(sb_n) = tree.get_node_mut(scope_b) {
                    sb_n.get_mut_interaction().set_find_scope(true);
                    sb_n.get_mut_handlers()
                        .set_on_key_down(Some(Rc::new(RefCell::new(move |ev: &Event| {
                            if let EventKind::KeyDown(c, m) = *ev.get_kind() {
                                hits_b_cb.borrow_mut().push((
                                    c,
                                    m.get_ctrl() || m.get_meta(),
                                    m.get_shift(),
                                ));
                            }
                        }))));
                }
                tree.append_child(scope_b, child_b);
                let unrelated_in: NodeId = tree.create_node(
                    NodeKind::Input(InputNodeState::default()),
                    Style::default()
                        .width(Length::Number(200.0))
                        .height(Length::Number(28.0)),
                );
                if let Some(un_n) = tree.get_node_mut(unrelated_in) {
                    un_n.get_mut_interaction().set_focusable(true);
                }
                let mut modal_st: Style = Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Percent(100.0));
                let _: &mut LayoutStyle = modal_st.get_mut_layout().set_display(Display::None);
                let modal_portal: NodeId = tree.create_node(NodeKind::Portal, modal_st);
                if let Some(mp_n) = tree.get_node_mut(modal_portal) {
                    let mut a11y: A11yProps = A11yProps::new(A11yRole::Dialog, "Modal".to_string());
                    let _: &mut A11yProps = a11y.set_modal(true);
                    *mp_n.get_mut_a11y() = Some(a11y);
                }
                let modal_card: NodeId = tree.create_view(
                    Style::default()
                        .width(Length::Number(400.0))
                        .height(Length::Number(300.0)),
                );
                if let Some(mc_n) = tree.get_node_mut(modal_card) {
                    mc_n.get_mut_interaction().set_find_scope(true);
                    mc_n.get_mut_handlers()
                        .set_on_key_down(Some(Rc::new(RefCell::new(move |ev: &Event| {
                            if let EventKind::KeyDown(c, m) = *ev.get_kind() {
                                hits_m_cb.borrow_mut().push((
                                    c,
                                    m.get_ctrl() || m.get_meta(),
                                    m.get_shift(),
                                ));
                            }
                        }))));
                }
                tree.append_child(modal_portal, modal_card);
                tree.append_children(
                    root,
                    &[hidden_scope, scope_a, scope_b, unrelated_in, modal_portal],
                );
                sa_c.set(scope_a);
                sb_c.set(scope_b);
                ta_c.set(text_a);
                cb_c.set(child_b);
                fia_c.set(find_in_a);
                uin_c.set(unrelated_in);
                mp_c.set(modal_portal);
                hs_c.set(hidden_scope);
                root
            },
            NodeId::default(),
        )
    });
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().expect("initial frame");
    let ctrl_f: KeyEvent = KeyEvent::new(
        KeyCode::Character('f'),
        Modifiers::new(false, true, false, false),
        false,
    );
    let cmd_f: KeyEvent = KeyEvent::new(
        KeyCode::Character('F'),
        Modifiers::new(false, false, false, true),
        false,
    );
    let shift_f3: KeyEvent = KeyEvent::new(
        KeyCode::F3,
        Modifiers::new(true, false, false, false),
        false,
    );
    let esc_key: KeyEvent = KeyEvent::new(KeyCode::Escape, Modifiers::default(), false);
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    assert_eq!(hits_a.borrow().len(), 1);
    assert_eq!(hits_a.borrow()[0], (KeyCode::Character('f'), true, false));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(unrelated_in_cell.get()));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    assert_eq!(hits_a.borrow().len(), 1);
    assert!(hits_b.borrow().is_empty());
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_hovered(Some(child_b_cell.get()));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, cmd_f));
    assert_eq!(hits_b.borrow().len(), 1);
    assert_eq!(hits_b.borrow()[0], (KeyCode::Character('F'), true, false));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: bool = tree.select_all_text(text_a_cell.get());
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, shift_f3));
    assert_eq!(hits_a.borrow().len(), 2);
    assert_eq!(hits_a.borrow()[1], (KeyCode::F3, false, true));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.clear_text_selection();
            tree.get_mut_focus().set_hovered(None);
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(find_in_a_cell.get()));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    assert_eq!(esc_input_hits.get(), 1);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(child_b_cell.get()));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(wid, esc_key));
    assert_eq!(hits_b.borrow().len(), 2);
    assert_eq!(hits_b.borrow()[1], (KeyCode::Escape, false, false));
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
            if let Some(mp) = tree.get_node_mut(modal_portal_cell.get()) {
                let _: &mut LayoutStyle = mp
                    .get_mut_style()
                    .get_mut_layout()
                    .set_display(Display::Flex);
            }
            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
            tree.mark_dirty(modal_portal_cell.get(), dirty_l | DIRTY_PAINT);
        },
        (),
    );
    let _: FrameStats = app.step_frame().expect("modal frame");
    app.dispatch_window_event(WindowEvent::KeyDown(wid, ctrl_f));
    assert_eq!(hits_modal.borrow().len(), 1);
    assert!(scope_a_cell.get() != scope_b_cell.get());
    assert!(hidden_scope_cell.get() != NodeId::default());
}
