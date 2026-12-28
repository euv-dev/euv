use super::*;

fn walk_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path: PathBuf = entry.path();
            if path.is_dir() {
                walk_rs_files(&path, out);
            } else if path.extension().and_then(OsStr::to_str) == Some("rs") {
                out.push(path);
            }
        }
    }
}

fn has_descendant_with_bg(tree: &SceneTree, root: NodeId, expected: Color) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if node.style_ref().get_paint().background_color() == Some(expected) {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

fn has_descendant_with_text_color(tree: &SceneTree, root: NodeId, expected: Color) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if matches!(node.get_kind(), NodeKind::Text(_) | NodeKind::Input(_))
                && node.style_ref().get_text().get_color() == expected
            {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

fn has_descendant_with_border_color(tree: &SceneTree, root: NodeId, expected: Color) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            let b: Border = node.style_ref().get_paint().get_border();
            if b.get_width() > 0.0 && b.get_color() == expected {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

fn has_descendant_with_radius(tree: &SceneTree, root: NodeId, expected: f32) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if (node.style_ref().get_paint().get_radius().get_top_left() - expected).abs() < 0.05 {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

#[test]
fn part_styles_api_contract_and_precedence() {
    let empty: EuvPartStyles = EuvPartStyles::new();
    assert!(empty.is_empty());
    assert_eq!(empty.get(EuvUiPart::Root), None);
    let root_bg: Color = Color::hex(0x112233);
    let override_bg: Color = Color::hex(0x445566);
    let label_fg: Color = Color::hex(0xFFAA00);
    let custom_bg: Color = Color::hex(0x7700AA);
    let mut parts: EuvPartStyles = EuvPartStyles::new()
        .with(
            EuvUiPart::Root,
            style! {
                Paint::Background(root_bg)
                Paint::Radius(Length::Number(17.0))
            },
        )
        .with(
            EuvUiPart::Label,
            style! {
                Text::Color(label_fg)
            },
        );
    let _: &mut EuvPartStyles = parts.set(
        EuvUiPart::Custom("hero"),
        style! {
            Paint::Background(custom_bg)
        },
    );
    assert!(!parts.is_empty());
    assert_eq!(
        parts
            .get(EuvUiPart::Custom("hero"))
            .and_then(|st: Style| st.get_paint().background_color()),
        Some(custom_bg)
    );
    let base: Style = style! {
        Paint::Background(Color::hex(0x000000))
        Paint::Radius(Length::Number(4.0))
    };
    let applied_root: Style = parts.apply_root(
        base,
        Some(style! {
            Paint::Background(override_bg)
        }),
    );
    assert_eq!(
        applied_root.get_paint().background_color(),
        Some(override_bg)
    );
    assert_eq!(
        applied_root.get_paint().get_radius(),
        CornerRadius::all(17.0)
    );
    let other: EuvPartStyles = EuvPartStyles::new().with(
        EuvUiPart::Label,
        style! {
            Text::Size(Length::Number(21.0))
        },
    );
    let merged: EuvPartStyles = parts.merge_other(other);
    let label_applied: Style = merged.apply(EuvUiPart::Label, Style::default());
    assert_eq!(label_applied.get_text().get_color(), label_fg);
    assert_eq!(label_applied.get_text().get_font_size(), 21.0);
}

#[test]
fn structural_audit_every_component_declares_style_and_parts() {
    let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src_dir: PathBuf = manifest_dir.join("src");
    let mut files: Vec<PathBuf> = Vec::new();
    walk_rs_files(&src_dir, &mut files);
    files.sort();
    let mut total_components: usize = 0;
    let mut missing: Vec<String> = Vec::new();
    for file in files.into_iter() {
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let lines: Vec<&str> = content.lines().collect();
        let mut idx: usize = 0;
        while idx < lines.len() {
            if lines[idx].trim() == "#[component]" {
                let mut struct_idx: usize = idx + 1;
                while struct_idx < lines.len()
                    && !lines[struct_idx].trim_start().starts_with("pub struct ")
                {
                    struct_idx += 1;
                }
                if struct_idx < lines.len() {
                    total_components += 1;
                    let header: &str = lines[struct_idx].trim_start();
                    let name: &str = header
                        .strip_prefix("pub struct ")
                        .and_then(|rest: &str| {
                            rest.split(|ch: char| ch == '{' || ch.is_whitespace() || ch == '<')
                                .next()
                        })
                        .unwrap_or("unknown");
                    let mut depth: i32 = 0;
                    let mut started: bool = false;
                    let mut has_style: bool = false;
                    let mut has_parts: bool = false;
                    let mut scan: usize = struct_idx;
                    while scan < lines.len() {
                        let ln: &str = lines[scan];
                        if ln.contains("style: Option<Style>") {
                            has_style = true;
                        }
                        if ln.contains("parts: EuvPartStyles") {
                            has_parts = true;
                        }
                        for ch in ln.chars() {
                            if ch == '{' {
                                depth += 1;
                                started = true;
                            } else if ch == '}' {
                                depth -= 1;
                            }
                        }
                        if started && depth <= 0 {
                            break;
                        }
                        scan += 1;
                    }
                    if !has_style || !has_parts {
                        missing.push(format!(
                            "{name} (style={has_style}, parts={has_parts}) in {}",
                            file.display()
                        ));
                    }
                    idx = scan;
                }
            }
            idx += 1;
        }
    }
    assert!(
        total_components >= 179,
        "expected at least 179 #[component] structs, found {total_components}"
    );
    assert!(
        missing.is_empty(),
        "components missing style or parts ({}):\n{}",
        missing.len(),
        missing.join("\n")
    );
}

#[test]
fn button_input_card_modal_switch_tabs_overrides_survive_interaction_and_theme_switch() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let btn_bg: Color = Color::hex(0x2B194D);
    let btn_label_fg: Color = Color::hex(0xFFE66D);
    let inp_bg: Color = Color::hex(0x162A3A);
    let card_title_fg: Color = Color::hex(0xE63946);
    let modal_backdrop_bg: Color = Color::rgba(15, 25, 45, 210);
    let modal_panel_bg: Color = Color::hex(0x1B1F3B);
    let modal_title_fg: Color = Color::hex(0xA8FF60);
    let switch_track_bg: Color = Color::hex(0x3D1E6D);
    let switch_thumb_bg: Color = Color::hex(0xFF9F1C);
    let tabs_track_bg: Color = Color::hex(0x1D3557);
    let tabs_active_bg: Color = Color::hex(0xE76F51);
    let alert_title_fg: Color = Color::hex(0x2A9D8F);
    let inp_sig: Signal<String> = Signal::new("hello".to_string());
    let modal_open: Signal<bool> = Signal::new(true);
    let sw_sig: Signal<bool> = Signal::new(true);
    let tab_sig: Signal<usize> = Signal::new(0);
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let inp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let inp_cap: Rc<Cell<NodeId>> = Rc::clone(&inp_ref);
    let card_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let card_cap: Rc<Cell<NodeId>> = Rc::clone(&card_ref);
    let modal_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let modal_cap: Rc<Cell<NodeId>> = Rc::clone(&modal_ref);
    let sw_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sw_cap: Rc<Cell<NodeId>> = Rc::clone(&sw_ref);
    let tabs_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let tabs_cap: Rc<Cell<NodeId>> = Rc::clone(&tabs_ref);
    let alert_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let alert_cap: Rc<Cell<NodeId>> = Rc::clone(&alert_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(900, 700).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let btn: NodeId = EuvButton::new("Styled Button".to_string(), init_tok)
            .style(style! {
                Paint::Background(btn_bg)
                Paint::Radius(Length::Number(19.0))
            })
            .parts(EuvPartStyles::new().with(
                EuvUiPart::Label,
                style! {
                    Text::Color(btn_label_fg)
                },
            ))
            .mount();
        let inp: NodeId = EuvInput::new(inp_sig, "Placeholder".to_string(), init_tok)
            .style(style! {
                Paint::Background(inp_bg)
            })
            .mount();
        let card: NodeId = EuvCard::new("Card Title".to_string(), init_tok)
            .parts(EuvPartStyles::new().with(
                EuvUiPart::Title,
                style! {
                    Text::Color(card_title_fg)
                },
            ))
            .mount();
        let modal_body: NodeId = view! {
            text {
                "Body"
            }
        };
        let modal: NodeId =
            EuvModal::new(modal_open, "Modal Title".to_string(), modal_body, init_tok)
                .parts(
                    EuvPartStyles::new()
                        .with(
                            EuvUiPart::Backdrop,
                            style! {
                                Paint::Background(modal_backdrop_bg)
                            },
                        )
                        .with(
                            EuvUiPart::Panel,
                            style! {
                                Paint::Background(modal_panel_bg)
                            },
                        )
                        .with(
                            EuvUiPart::Title,
                            style! {
                                Text::Color(modal_title_fg)
                            },
                        ),
                )
                .mount();
        let sw: NodeId = EuvSwitch::new(sw_sig, "Toggle".to_string(), init_tok)
            .parts(
                EuvPartStyles::new()
                    .with(
                        EuvUiPart::Track,
                        style! {
                            Paint::Background(switch_track_bg)
                        },
                    )
                    .with(
                        EuvUiPart::Thumb,
                        style! {
                            Paint::Background(switch_thumb_bg)
                        },
                    ),
            )
            .mount();
        let tabs: NodeId = EuvTabs::new(
            vec!["One".to_string(), "Two".to_string()],
            tab_sig,
            init_tok,
        )
        .parts(
            EuvPartStyles::new()
                .with(
                    EuvUiPart::Track,
                    style! {
                        Paint::Background(tabs_track_bg)
                    },
                )
                .with(
                    EuvUiPart::ActiveItem,
                    style! {
                        Paint::Background(tabs_active_bg)
                    },
                ),
        )
        .mount();
        let alert: NodeId = EuvAlert::new(
            "Alert Title".to_string(),
            "Alert desc".to_string(),
            EuvTone::Primary,
            init_tok,
        )
        .parts(EuvPartStyles::new().with(
            EuvUiPart::Title,
            style! {
                Text::Color(alert_title_fg)
            },
        ))
        .mount();
        btn_cap.set(btn);
        inp_cap.set(inp);
        card_cap.set(card);
        modal_cap.set(modal);
        sw_cap.set(sw);
        tabs_cap.set(tabs);
        alert_cap.set(alert);
        view! {
            column {
                { btn }
                { inp }
                { card }
                { modal }
                { sw }
                { tabs }
                { alert }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = theme.get_scheme().set(DesignScheme::Cupertino);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let _: bool = sw_sig.set(false);
    let _: bool = tab_sig.set(1);
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let btn_id: NodeId = btn_ref.get();
            assert_eq!(
                tree.get_node(btn_id)
                    .unwrap()
                    .style_ref()
                    .get_paint()
                    .background_color(),
                Some(btn_bg)
            );
            assert!(has_descendant_with_radius(tree, btn_id, 19.0));
            assert!(has_descendant_with_text_color(tree, btn_id, btn_label_fg));
            assert!(has_descendant_with_bg(tree, inp_ref.get(), inp_bg));
            assert!(has_descendant_with_text_color(
                tree,
                card_ref.get(),
                card_title_fg
            ));
            assert!(has_descendant_with_bg(
                tree,
                modal_ref.get(),
                modal_backdrop_bg
            ));
            assert!(has_descendant_with_bg(
                tree,
                modal_ref.get(),
                modal_panel_bg
            ));
            assert!(has_descendant_with_text_color(
                tree,
                modal_ref.get(),
                modal_title_fg
            ));
            assert!(has_descendant_with_bg(tree, sw_ref.get(), switch_track_bg));
            assert!(has_descendant_with_bg(tree, sw_ref.get(), switch_thumb_bg));
            assert!(has_descendant_with_bg(tree, tabs_ref.get(), tabs_track_bg));
            assert!(has_descendant_with_bg(tree, tabs_ref.get(), tabs_active_bg));
            assert!(has_descendant_with_text_color(
                tree,
                alert_ref.get(),
                alert_title_fg
            ));
        },
        (),
    );
    UiThemeState::clear_provided();
}

#[test]
fn partial_merge_components_and_router_apply_full_root_style_and_parts() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let page_bg: Color = Color::hex(0x102030);
    let md_border: Color = Color::hex(0xAA44CC);
    let img_bg: Color = Color::hex(0x203040);
    let mermaid_bg: Color = Color::hex(0x304050);
    let code_header_bg: Color = Color::hex(0x221133);
    let link_fg: Color = Color::hex(0xFF5500);
    let outlet_bg: Color = Color::hex(0x0A1B2C);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 600).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let page_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let page_cap: Rc<Cell<NodeId>> = Rc::clone(&page_ref);
    let md_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let md_cap: Rc<Cell<NodeId>> = Rc::clone(&md_ref);
    let img_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let img_cap: Rc<Cell<NodeId>> = Rc::clone(&img_ref);
    let mermaid_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let mermaid_cap: Rc<Cell<NodeId>> = Rc::clone(&mermaid_ref);
    let code_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let code_cap: Rc<Cell<NodeId>> = Rc::clone(&code_ref);
    let link_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let link_cap: Rc<Cell<NodeId>> = Rc::clone(&link_ref);
    let outlet_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let outlet_cap: Rc<Cell<NodeId>> = Rc::clone(&outlet_ref);
    let _: NodeId = app.mount(move || {
        let page: NodeId = EuvPage::new("Page".to_string(), "Sub".to_string(), tokens)
            .style(style! {
                Paint::Background(page_bg)
            })
            .mount();
        let md: NodeId = EuvMarkdown::new("# Hello".to_string(), tokens)
            .style(style! {
                Paint::Border(Border::new(2.0, md_border))
            })
            .mount();
        let img_asset: ImageAsset = ImageAsset::sample_photo("sample");
        let img: NodeId = EuvImage::new(img_asset, tokens)
            .style(style! {
                Paint::Background(img_bg)
            })
            .mount();
        let mermaid: NodeId = EuvMermaid::new("graph TD\nA-->B".to_string(), tokens)
            .style(style! {
                Paint::Background(mermaid_bg)
            })
            .mount();
        let code: NodeId = EuvCodeBlock::new("let x: i32 = 1;".to_string(), tokens)
            .parts(EuvPartStyles::new().with(
                EuvUiPart::Header,
                style! {
                    Paint::Background(code_header_bg)
                },
            ))
            .mount();
        let router: EuvRouter =
            EuvRouter::new("/home").route("/home", "Home", |_: &EuvRouteMatch| {
                view! {
                    text {
                        "Home"
                    }
                }
            });
        let link_st: Style = style! {
            Text::Color(link_fg)
        };
        let router_for_link: EuvRouter = router.clone();
        let link: NodeId = view! {
            EuvLink {
                to: "/home"
                label: "Go Home"
                router: router_for_link
                tokens: tokens
                style: link_st
            }
        };
        let outlet: NodeId = router
            .outlet(|_: &EuvRouteMatch| {
                view! {
                    text {
                        "404"
                    }
                }
            })
            .style(style! {
                Paint::Background(outlet_bg)
            })
            .mount();
        page_cap.set(page);
        md_cap.set(md);
        img_cap.set(img);
        mermaid_cap.set(mermaid);
        code_cap.set(code);
        link_cap.set(link);
        outlet_cap.set(outlet);
        view! {
            column {
                { page }
                { md }
                { img }
                { mermaid }
                { code }
                { link }
                { outlet }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(has_descendant_with_bg(tree, page_ref.get(), page_bg));
            assert!(has_descendant_with_border_color(
                tree,
                md_ref.get(),
                md_border
            ));
            assert!(has_descendant_with_bg(tree, img_ref.get(), img_bg));
            assert!(has_descendant_with_bg(tree, mermaid_ref.get(), mermaid_bg));
            assert!(has_descendant_with_bg(tree, code_ref.get(), code_header_bg));
            assert!(has_descendant_with_text_color(
                tree,
                link_ref.get(),
                link_fg
            ));
            assert!(has_descendant_with_bg(tree, outlet_ref.get(), outlet_bg));
        },
        (),
    );
}

fn has_descendant_with_padding(tree: &SceneTree, root: NodeId, expected: Edges) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if node.style_ref().get_layout().get_padding() == expected {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

fn has_descendant_wrapping_text(tree: &SceneTree, root: NodeId, needle: &str) -> bool {
    let mut stack: Vec<NodeId> = vec![root];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(content) = node.get_kind()
                && content.contains(needle)
                && node.style_ref().get_text().get_overflow() == TextOverflow::Wrap
            {
                return true;
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    false
}

fn display_list_has_fill_color(dl: &DisplayList, expected: Color) -> bool {
    dl.get_commands().iter().any(|cmd: &DrawCommand| match cmd {
        DrawCommand::FillRoundedRect { color, .. } => *color == expected,
        _ => false,
    })
}

fn assert_button_style_preserved(
    app_ref: &App,
    btn_id: NodeId,
    btn_bg: Color,
    btn_border: Color,
    btn_label_fg: Color,
    phase: &str,
) {
    app_ref.get_scene().with_read(
        |tree: &SceneTree| {
            let node: &SceneNode = tree.get_node(btn_id).unwrap();
            assert_eq!(
                node.style_ref().get_paint().background_color(),
                Some(btn_bg),
                "{phase}: root bg clobbered"
            );
            assert_eq!(
                node.style_ref().get_paint().get_border().get_color(),
                btn_border,
                "{phase}: root border clobbered"
            );
            assert!(
                has_descendant_with_radius(tree, btn_id, 18.0),
                "{phase}: root radius clobbered"
            );
            assert!(
                has_descendant_with_text_color(tree, btn_id, btn_label_fg),
                "{phase}: label text color clobbered"
            );
        },
        (),
    );
}

#[test]
fn button_hover_press_release_and_theme_switch_preserve_custom_overrides() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let btn_bg: Color = Color::hex(0x3B1D5E);
    let btn_border: Color = Color::hex(0xE07A5F);
    let btn_label_fg: Color = Color::hex(0xF2CC8F);
    let btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let btn_cap: Rc<Cell<NodeId>> = Rc::clone(&btn_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(480, 240).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let btn: NodeId = EuvButton::new("Hover Safe".to_string(), init_tok)
            .style(style! {
                Paint::Background(btn_bg)
                Paint::Border(Border::new(2.0, btn_border))
                Paint::Radius(Length::Number(18.0))
            })
            .parts(EuvPartStyles::new().with(
                EuvUiPart::Label,
                style! {
                    Text::Color(btn_label_fg)
                },
            ))
            .mount();
        btn_cap.set(btn);
        view! {
            row {
                { btn }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let btn_id: NodeId = btn_ref.get();
    let center: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            let b: Rect = tree.get_node(btn_id).unwrap().get_layout_box().get_bounds();
            Point::new(
                b.get_x() + b.get_width() * 0.5,
                b.get_y() + b.get_height() * 0.5,
            )
        },
        Point::default(),
    );
    let wid: WindowId = app.get_window_state().get_id();
    assert_button_style_preserved(&app, btn_id, btn_bg, btn_border, btn_label_fg, "initial");
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_button_style_preserved(&app, btn_id, btn_bg, btn_border, btn_label_fg, "hover");
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_button_style_preserved(&app, btn_id, btn_bg, btn_border, btn_label_fg, "pressed");
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::mouse(center.get_x(), center.get_y()),
    ));
    let _: FrameStats = app.step_frame().unwrap();
    assert_button_style_preserved(&app, btn_id, btn_bg, btn_border, btn_label_fg, "released");
    let _: bool = theme.get_scheme().set(DesignScheme::Material);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    assert_button_style_preserved(
        &app,
        btn_id,
        btn_bg,
        btn_border,
        btn_label_fg,
        "theme_switched",
    );
    UiThemeState::clear_provided();
}

#[test]
fn reactive_controls_and_chat_preserve_custom_styles_across_state_and_theme_changes() {
    ReactiveRuntime::reset();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    UiThemeState::provide(theme.clone());
    let init_tok: ThemeTokens = theme.current_tokens();
    let cb_indicator_bg: Color = Color::hex(0x4A148C);
    let cb_label_fg: Color = Color::hex(0xFFB703);
    let slider_track_col: Color = Color::hex(0x1B263B);
    let slider_fill_col: Color = Color::hex(0x00B4D8);
    let slider_thumb_col: Color = Color::hex(0xFF006E);
    let seg_track_bg: Color = Color::hex(0x2B2D42);
    let seg_active_bg: Color = Color::hex(0xEF233C);
    let sel_trigger_bg: Color = Color::hex(0x14213D);
    let sel_menu_bg: Color = Color::hex(0x1E3A5F);
    let dd_trigger_bg: Color = Color::hex(0x283618);
    let dd_menu_bg: Color = Color::hex(0x3A5A40);
    let nav_sidebar_bg: Color = Color::hex(0x101828);
    let nav_active_bg: Color = Color::hex(0x7F56D9);
    let acc_header_bg: Color = Color::hex(0x2A1A4A);
    let acc_body_fg: Color = Color::hex(0x80ED99);
    let bc_item_fg: Color = Color::hex(0xFF9E00);
    let toast_panel_bg: Color = Color::hex(0x5C1A1B);
    let toast_label_fg: Color = Color::hex(0xFFF3B0);
    let chat_msg_bg: Color = Color::hex(0x1A2238);
    let chat_comp_bg: Color = Color::hex(0x1C2541);
    let eb_panel_bg: Color = Color::hex(0x311432);
    let eb_title_fg: Color = Color::hex(0xFFD166);
    let eb_pad: Edges = Edges::all(26.0);
    let fs_btn_bg: Color = Color::hex(0x0B3954);
    let cb_sig: Signal<bool> = Signal::new(true);
    let slider_sig: Signal<f32> = Signal::new(50.0);
    let seg_sig: Signal<usize> = Signal::new(0);
    let sel_sig: Signal<usize> = Signal::new(0);
    let sel_open: Signal<bool> = Signal::new(true);
    let dd_open: Signal<bool> = Signal::new(true);
    let nav_route: Signal<String> = Signal::new("/a".to_string());
    let acc_open: Signal<Option<usize>> = Signal::new(Some(0));
    let toast_vis: Signal<bool> = Signal::new(true);
    let chat_text: Signal<String> = Signal::new("Hello custom chat".to_string());
    let chat_draft: Signal<String> = Signal::new("Draft".to_string());
    let chat_streaming: Signal<bool> = Signal::new(false);
    let cb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let cb_cap: Rc<Cell<NodeId>> = Rc::clone(&cb_ref);
    let seg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let seg_cap: Rc<Cell<NodeId>> = Rc::clone(&seg_ref);
    let sel_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sel_cap: Rc<Cell<NodeId>> = Rc::clone(&sel_ref);
    let dd_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let dd_cap: Rc<Cell<NodeId>> = Rc::clone(&dd_ref);
    let nav_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let nav_cap: Rc<Cell<NodeId>> = Rc::clone(&nav_ref);
    let acc_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let acc_cap: Rc<Cell<NodeId>> = Rc::clone(&acc_ref);
    let bc_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let bc_cap: Rc<Cell<NodeId>> = Rc::clone(&bc_ref);
    let toast_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let toast_cap: Rc<Cell<NodeId>> = Rc::clone(&toast_ref);
    let chat_msg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chat_msg_cap: Rc<Cell<NodeId>> = Rc::clone(&chat_msg_ref);
    let chat_comp_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let chat_comp_cap: Rc<Cell<NodeId>> = Rc::clone(&chat_comp_ref);
    let eb_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let eb_cap: Rc<Cell<NodeId>> = Rc::clone(&eb_ref);
    let fs_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let fs_cap: Rc<Cell<NodeId>> = Rc::clone(&fs_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1000, 900).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let cb: NodeId = EuvCheckbox::new(cb_sig, "Check".to_string(), init_tok)
            .parts(
                EuvPartStyles::new()
                    .with(
                        EuvUiPart::Indicator,
                        style! { Paint::Background(cb_indicator_bg) },
                    )
                    .with(EuvUiPart::Label, style! { Text::Color(cb_label_fg) }),
            )
            .mount();
        let slider: NodeId = EuvSlider::new(slider_sig, 0.0, 100.0, init_tok)
            .parts(
                EuvPartStyles::new()
                    .with(
                        EuvUiPart::Track,
                        style! { Paint::Background(slider_track_col) },
                    )
                    .with(
                        EuvUiPart::Fill,
                        style! { Paint::Background(slider_fill_col) },
                    )
                    .with(
                        EuvUiPart::Thumb,
                        style! { Paint::Background(slider_thumb_col) },
                    ),
            )
            .mount();
        let seg: NodeId = EuvSegmented::new(
            vec!["Alpha".to_string(), "Beta".to_string()],
            seg_sig,
            init_tok,
        )
        .parts(
            EuvPartStyles::new()
                .with(EuvUiPart::Track, style! { Paint::Background(seg_track_bg) })
                .with(
                    EuvUiPart::ActiveItem,
                    style! { Paint::Background(seg_active_bg) },
                ),
        )
        .mount();
        let sel: NodeId = EuvSelect::new(
            vec!["Opt1".to_string(), "Opt2".to_string()],
            sel_sig,
            sel_open,
            init_tok,
        )
        .parts(
            EuvPartStyles::new()
                .with(
                    EuvUiPart::Trigger,
                    style! { Paint::Background(sel_trigger_bg) },
                )
                .with(EuvUiPart::Menu, style! { Paint::Background(sel_menu_bg) }),
        )
        .mount();
        let dd: NodeId = EuvDropdown::new(
            "Actions".to_string(),
            vec!["Act1".to_string(), "Act2".to_string()],
            init_tok,
        )
        .open(dd_open)
        .parts(
            EuvPartStyles::new()
                .with(
                    EuvUiPart::Trigger,
                    style! { Paint::Background(dd_trigger_bg) },
                )
                .with(EuvUiPart::Menu, style! { Paint::Background(dd_menu_bg) }),
        )
        .mount();
        let nav: NodeId = EuvSidebarNav::new(
            vec![
                EuvNavItem::new("/a".to_string(), "Item A".to_string()),
                EuvNavItem::new("/b".to_string(), "Item B".to_string()),
            ],
            nav_route,
            init_tok,
        )
        .parts(
            EuvPartStyles::new()
                .with(
                    EuvUiPart::Sidebar,
                    style! { Paint::Background(nav_sidebar_bg) },
                )
                .with(
                    EuvUiPart::ActiveItem,
                    style! { Paint::Background(nav_active_bg) },
                ),
        )
        .mount();
        let acc: NodeId = EuvAccordion::new(
            vec![
                EuvAccordionItem::new("Sec 1".to_string(), "Body 1".to_string()),
                EuvAccordionItem::new("Sec 2".to_string(), "Body 2".to_string()),
            ],
            acc_open,
            init_tok,
        )
        .parts(
            EuvPartStyles::new()
                .with(
                    EuvUiPart::Header,
                    style! { Paint::Background(acc_header_bg) },
                )
                .with(EuvUiPart::Body, style! { Text::Color(acc_body_fg) }),
        )
        .mount();
        let bc: NodeId = EuvBreadcrumb::new(vec!["Home".to_string(), "Docs".to_string()], init_tok)
            .parts(EuvPartStyles::new().with(EuvUiPart::Label, style! { Text::Color(bc_item_fg) }))
            .mount();
        let toast: NodeId =
            EuvToast::new(toast_vis, "Saved".to_string(), EuvTone::Success, init_tok)
                .parts(
                    EuvPartStyles::new()
                        .with(
                            EuvUiPart::Panel,
                            style! { Paint::Background(toast_panel_bg) },
                        )
                        .with(EuvUiPart::Label, style! { Text::Color(toast_label_fg) }),
                )
                .mount();
        let chat_msg: NodeId =
            EuvChatMessage::new(ChatRole::Assistant, chat_text, chat_streaming, init_tok)
                .style(style! { Paint::Background(chat_msg_bg) })
                .mount();
        let chat_comp: NodeId = EuvChatComposer::new(chat_draft, chat_streaming, init_tok)
            .style(style! { Paint::Background(chat_comp_bg) })
            .mount();
        let eb: NodeId = EuvErrorBoundary::new("eb-styled".to_string(), init_tok)
            .fallback_padding(eb_pad)
            .parts(
                EuvPartStyles::new()
                    .with(EuvUiPart::Panel, style! { Paint::Background(eb_panel_bg) })
                    .with(EuvUiPart::Title, style! { Text::Color(eb_title_fg) }),
            )
            .content(|| {
                panic!(
                    "中文错误边界长文本测试：确保在窄容器中自动换行且不会被裁切显示完整错误信息"
                );
            })
            .mount();
        let fs_btn: NodeId = EuvFullscreenButton::enter(init_tok)
            .style(style! { Paint::Background(fs_btn_bg) })
            .mount();
        cb_cap.set(cb);
        seg_cap.set(seg);
        sel_cap.set(sel);
        dd_cap.set(dd);
        nav_cap.set(nav);
        acc_cap.set(acc);
        bc_cap.set(bc);
        toast_cap.set(toast);
        chat_msg_cap.set(chat_msg);
        chat_comp_cap.set(chat_comp);
        eb_cap.set(eb);
        fs_cap.set(fs_btn);
        view! {
            column {
                { cb }
                { slider }
                { seg }
                { sel }
                { dd }
                { nav }
                { acc }
                { bc }
                { toast }
                { chat_msg }
                { chat_comp }
                { eb }
                { fs_btn }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = cb_sig.set(false);
    let _: bool = slider_sig.set(40.0);
    let _: bool = seg_sig.set(1);
    let _: bool = sel_sig.set(1);
    let _: bool = nav_route.set("/b".to_string());
    let _: bool = acc_open.set(Some(1));
    let _: bool = chat_streaming.set(true);
    let _: bool = theme.get_scheme().set(DesignScheme::Fluent);
    let _: bool = theme.get_mode().set(ThemeMode::Dark);
    let _: FrameStats = app.step_frame().unwrap();
    let dl: &DisplayList = app.get_renderer().get_display_list();
    assert!(display_list_has_fill_color(dl, slider_track_col));
    assert!(display_list_has_fill_color(dl, slider_fill_col));
    assert!(display_list_has_fill_color(dl, slider_thumb_col));
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(has_descendant_with_bg(tree, cb_ref.get(), cb_indicator_bg));
            assert!(has_descendant_with_text_color(
                tree,
                cb_ref.get(),
                cb_label_fg
            ));
            assert!(has_descendant_with_bg(tree, seg_ref.get(), seg_track_bg));
            assert!(has_descendant_with_bg(tree, seg_ref.get(), seg_active_bg));
            assert!(has_descendant_with_bg(tree, sel_ref.get(), sel_trigger_bg));
            assert!(has_descendant_with_bg(tree, sel_ref.get(), sel_menu_bg));
            assert!(has_descendant_with_bg(tree, dd_ref.get(), dd_trigger_bg));
            assert!(has_descendant_with_bg(tree, dd_ref.get(), dd_menu_bg));
            assert!(has_descendant_with_bg(tree, nav_ref.get(), nav_sidebar_bg));
            assert!(has_descendant_with_bg(tree, nav_ref.get(), nav_active_bg));
            assert!(has_descendant_with_bg(tree, acc_ref.get(), acc_header_bg));
            assert!(has_descendant_with_text_color(
                tree,
                acc_ref.get(),
                acc_body_fg
            ));
            assert!(has_descendant_with_text_color(
                tree,
                bc_ref.get(),
                bc_item_fg
            ));
            assert!(has_descendant_with_bg(
                tree,
                toast_ref.get(),
                toast_panel_bg
            ));
            assert!(has_descendant_with_text_color(
                tree,
                toast_ref.get(),
                toast_label_fg
            ));
            assert!(has_descendant_with_bg(
                tree,
                chat_msg_ref.get(),
                chat_msg_bg
            ));
            assert!(has_descendant_with_bg(
                tree,
                chat_comp_ref.get(),
                chat_comp_bg
            ));
            assert!(has_descendant_with_bg(tree, eb_ref.get(), eb_panel_bg));
            assert!(has_descendant_with_text_color(
                tree,
                eb_ref.get(),
                eb_title_fg
            ));
            assert!(has_descendant_with_padding(tree, eb_ref.get(), eb_pad));
            assert!(has_descendant_wrapping_text(
                tree,
                eb_ref.get(),
                "中文错误边界长文本测试"
            ));
            assert!(has_descendant_with_bg(tree, fs_ref.get(), fs_btn_bg));
        },
        (),
    );
    UiThemeState::clear_provided();
}

#[test]
fn all_partial_merge_media_components_apply_full_root_style_and_parts() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let svg_bg: Color = Color::hex(0x112244);
    let svg_border: Color = Color::hex(0x22AA88);
    let gif_bg: Color = Color::hex(0x221144);
    let gif_border: Color = Color::hex(0xCC55AA);
    let live_bg: Color = Color::hex(0x114422);
    let live_border: Color = Color::hex(0xDD9922);
    let video_bg: Color = Color::hex(0x441122);
    let video_border: Color = Color::hex(0x44CCFF);
    let gif_sig: Signal<GifAnimation> = Signal::new(GifAnimation::sample_neon_gif());
    let live_sig: Signal<LivePhotoAsset> = Signal::new(LivePhotoAsset::sample_live_photo());
    let video_sig: Signal<VideoTrack> = Signal::new(VideoTrack::sample_hdr_video());
    let svg_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let svg_cap: Rc<Cell<NodeId>> = Rc::clone(&svg_ref);
    let gif_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let gif_cap: Rc<Cell<NodeId>> = Rc::clone(&gif_ref);
    let live_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let live_cap: Rc<Cell<NodeId>> = Rc::clone(&live_ref);
    let video_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let video_cap: Rc<Cell<NodeId>> = Rc::clone(&video_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(800, 800).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let svg_id: NodeId = EuvSvgView::new(SvgDocument::sample_svg(), "SVG".to_string(), tokens)
            .style(style! {
                Paint::Background(svg_bg)
                Paint::Border(Border::new(2.0, svg_border))
                Paint::Radius(Length::Number(17.0))
            })
            .mount();
        let gif_id: NodeId = EuvGifPlayer::new(gif_sig, tokens)
            .style(style! {
                Paint::Background(gif_bg)
                Paint::Border(Border::new(2.0, gif_border))
                Paint::Radius(Length::Number(19.0))
            })
            .mount();
        let live_id: NodeId = EuvLivePhoto::new(live_sig, tokens)
            .style(style! {
                Paint::Background(live_bg)
                Paint::Border(Border::new(2.0, live_border))
                Paint::Radius(Length::Number(21.0))
            })
            .mount();
        let video_id: NodeId = EuvVideoPlayer::new(video_sig, tokens)
            .style(style! {
                Paint::Background(video_bg)
                Paint::Border(Border::new(2.0, video_border))
                Paint::Radius(Length::Number(23.0))
            })
            .mount();
        svg_cap.set(svg_id);
        gif_cap.set(gif_id);
        live_cap.set(live_id);
        video_cap.set(video_id);
        view! {
            column {
                { svg_id }
                { gif_id }
                { live_id }
                { video_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            assert!(has_descendant_with_bg(tree, svg_ref.get(), svg_bg));
            assert!(has_descendant_with_border_color(
                tree,
                svg_ref.get(),
                svg_border
            ));
            assert!(has_descendant_with_radius(tree, svg_ref.get(), 17.0));
            assert!(has_descendant_with_bg(tree, gif_ref.get(), gif_bg));
            assert!(has_descendant_with_border_color(
                tree,
                gif_ref.get(),
                gif_border
            ));
            assert!(has_descendant_with_radius(tree, gif_ref.get(), 19.0));
            assert!(has_descendant_with_bg(tree, live_ref.get(), live_bg));
            assert!(has_descendant_with_border_color(
                tree,
                live_ref.get(),
                live_border
            ));
            assert!(has_descendant_with_radius(tree, live_ref.get(), 21.0));
            assert!(has_descendant_with_bg(tree, video_ref.get(), video_bg));
            assert!(has_descendant_with_border_color(
                tree,
                video_ref.get(),
                video_border
            ));
            assert!(has_descendant_with_radius(tree, video_ref.get(), 23.0));
        },
        (),
    );
}

#[test]
fn media_height_style_sizes_inner_viewport_without_clipping_card() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let card_bg: Color = Color::hex(0x1E293B);
    let img_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let img_cap: Rc<Cell<NodeId>> = Rc::clone(&img_ref);
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(400, 600).clone());
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let _: NodeId = app.mount(move || {
        let img_id: NodeId = EuvImage::new(ImageAsset::sample_photo("Test Photo"), tokens)
            .style(style! {
                Height::Size(Length::Number(148.0))
                Paint::Background(card_bg)
            })
            .mount();
        img_cap.set(img_id);
        let root_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        view! {
            column {
                style: root_style
                { img_id }
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            let root_id: NodeId = img_ref.get();
            assert!(has_descendant_with_bg(tree, root_id, card_bg));
            let card_rect: Rect = tree
                .get_node(root_id)
                .expect("media card exists")
                .get_layout_box()
                .get_bounds();
            assert!(
                card_rect.get_height() > 180.0,
                "outer media card height {} should expand beyond 148px viewport + header",
                card_rect.get_height()
            );
            for child_id in tree.children_vec(root_id) {
                if let Some(child_node) = tree.get_node(child_id) {
                    let child_rect: Rect = child_node.get_layout_box().get_bounds();
                    let child_bottom: f32 = child_rect.get_y() + child_rect.get_height();
                    let card_bottom: f32 = card_rect.get_y() + card_rect.get_height();
                    assert!(
                        child_bottom <= card_bottom + 1.0,
                        "child bottom {child_bottom} overflows card bottom {card_bottom}"
                    );
                }
            }
        },
        (),
    );
}
