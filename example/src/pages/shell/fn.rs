use super::*;

/// Registers all 16 showcase routes lazily onto `router` using typed `#[component(retention = Freeze)]` pages.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
pub(crate) fn ensure_showcase_routes_registered(state: &ShowcaseState) {
    if state.get_router_ready().replace(true) {
        return;
    }
    let all_routes: [(&'static str, &'static str); 16] = [
        (ROUTE_OVERVIEW, NAV_LABEL_OVERVIEW),
        (ROUTE_CHARTS, NAV_LABEL_CHARTS),
        (ROUTE_MARKDOWN, NAV_LABEL_MARKDOWN),
        (ROUTE_REACTIVE, NAV_LABEL_REACTIVE),
        (ROUTE_RENDER, NAV_LABEL_RENDER),
        (ROUTE_WINDOW, NAV_LABEL_WINDOW),
        (ROUTE_FORMS, NAV_LABEL_FORMS),
        (ROUTE_THEMES, NAV_LABEL_THEMES),
        (ROUTE_DATA, NAV_LABEL_DATA),
        (ROUTE_GAME, NAV_LABEL_GAME),
        (ROUTE_GAME_3D, NAV_LABEL_GAME_3D),
        (ROUTE_MEDIA, NAV_LABEL_MEDIA),
        (ROUTE_LAB, NAV_LABEL_LAB),
        (ROUTE_OVERLAYS, NAV_LABEL_OVERLAYS),
        (ROUTE_DYNAMIC, NAV_LABEL_DYNAMIC),
        (ROUTE_STRESS, NAV_LABEL_STRESS),
    ];
    let mut router: EuvRouter = state.get_router().clone();
    for (path, label) in all_routes.into_iter() {
        let st: ShowcaseState = state.clone();
        router = router.route_component(path, label, move |_: &EuvRouteMatch| {
            let tok: ThemeTokens = untracked(|| st.get_theme().get_tokens().get());
            ShowcasePage::new(path, st.clone(), tok)
        });
    }
    let _: EuvRouter = router;
}

/// Lazily mounts the global Command Palette `EuvCommand` + `EuvModal` subtree on first open so Frame 1 mounts zero hidden portals.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens at first open.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvModal` handle with selection and in-place theme-remap scopes attached.
pub(crate) fn mount_lazy_cmd_palette_modal(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let cmd_query: Signal<String> = state.get_cmd_palette_query();
    let cmd_items: Vec<String> = vec![
        CMD_ITEM_OVERVIEW.to_string(),
        CMD_ITEM_MARKDOWN.to_string(),
        CMD_ITEM_LAB.to_string(),
        CMD_ITEM_GAME_3D.to_string(),
        CMD_ITEM_MEDIA.to_string(),
        CMD_ITEM_DYNAMIC.to_string(),
        CMD_ITEM_STRESS.to_string(),
        CMD_ITEM_WINDOW.to_string(),
        CMD_ITEM_THEMES.to_string(),
        CMD_ITEM_CHARTS.to_string(),
        CMD_ITEM_TOGGLE_MODE.to_string(),
    ];
    let cmd_sel: Signal<Option<usize>> = Signal::new(None);
    let cmd_route: Signal<String> = state.get_route();
    let cmd_state: ShowcaseState = state.clone();
    let cmd_list: NodeId = view! {
        EuvCommand {
            items: cmd_items
            selected: cmd_sel
            tokens: tokens
            query: cmd_query
            placeholder: CMD_PLACEHOLDER
        }
    };
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(idx) = cmd_sel.get() {
                match idx {
                    0 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_OVERVIEW.to_string());
                    }
                    1 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_MARKDOWN.to_string());
                    }
                    2 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_LAB.to_string());
                    }
                    3 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_GAME_3D.to_string());
                    }
                    4 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_MEDIA.to_string());
                    }
                    5 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_DYNAMIC.to_string());
                    }
                    6 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_STRESS.to_string());
                    }
                    7 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_WINDOW.to_string());
                    }
                    8 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_THEMES.to_string());
                    }
                    9 => {
                        let _: bool = cmd_route.set_if_changed(ROUTE_CHARTS.to_string());
                    }
                    _ => {
                        cmd_state.toggle_theme_mode();
                    }
                }
                let _: bool = cmd_sel.set_if_changed(None);
                let _: bool = cmd_open.set_if_changed(false);
            }
        })
    });
    let cmd_modal: NodeId = view! {
        EuvModal {
            open: cmd_open
            title: CMD_MODAL_TITLE.to_string()
            body: cmd_list
            tokens: tokens
        }
    };
    let rctx: Context = current_context();
    let cmd_theme_sig: Memo<ThemeTokens> = state.get_theme().get_tokens();
    let prev_cmd_tok: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(tokens));
    let cmd_theme_ctx: Context = rctx.clone();
    let (cmd_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_tok: ThemeTokens = cmd_theme_sig.get();
            let old_tok: ThemeTokens = prev_cmd_tok.replace(next_tok);
            if old_tok == next_tok {
                return;
            }
            cmd_theme_ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    remap_subtree_theme_in_place(tree, cmd_modal, old_tok, next_tok);
                },
                (),
            );
        })
    });
    rctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(cmd_modal, cmd_scope);
            tree.attach_scope(cmd_modal, cmd_theme_scope);
        },
        (),
    );
    cmd_modal
}

/// Mounts the fully reactive showcase application shell with lazy `PageRetention::Freeze` routing and cross-component events.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive root container handle.
pub fn mount_showcase_root(state: &ShowcaseState) -> NodeId {
    provide_theme(state.get_theme().clone());
    ensure_showcase_routes_registered(state);
    let global_banner: Signal<ShowcaseGlobalBanner> =
        state!(global ShowcaseGlobalBanner = ShowcaseGlobalBanner::default());
    let state_c: ShowcaseState = state.clone();
    let bg_state: ShowcaseState = state.clone();
    let fg_state: ShowcaseState = state.clone();
    let sys_state: ShowcaseState = state.clone();
    let sys_log_sig: Signal<Vec<String>> = state.get_system_event_log();
    let sys_count_sig: Signal<u32> = state.get_system_event_count();
    let (ev_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: SystemEventSubscription = on_background(move || {
            bg_state.freeze_for_background();
        });
        let _: SystemEventSubscription = on_foreground(move || {
            fg_state.restore_from_foreground();
        });
        let _: SystemEventSubscription = on_system_event(move |ev: &SystemEvent| {
            if matches!(ev, SystemEvent::Terminate) {
                sys_state.freeze_for_background();
                let _: usize = EuvOverlayStack::dismiss_all();
                reset_fullscreen_state();
            } else if matches!(ev, SystemEvent::Foreground) {
                sys_state.restore_from_foreground();
            }
            let next_seq: u32 = sys_count_sig.get_untracked().saturating_add(1);
            let _: bool = sys_count_sig.set(next_seq);
            let entry: String = format!("#{next_seq}: {ev:?}");
            let _: bool = sys_log_sig.update(|items: &mut Vec<String>| {
                items.insert(0, entry);
                if items.len() > SYS_EVENTS_LOG_LIMIT {
                    items.truncate(SYS_EVENTS_LOG_LIMIT);
                }
            });
        });
        on!(ShowcasePulseEvent => move |ev: &ShowcasePulseEvent| {
            let src: String = ev.get_source().clone();
            let _: bool = global_banner.update(|b: &mut ShowcaseGlobalBanner| {
                let next_pulses: u32 = b.get_pulses().saturating_add(1);
                b.set_pulses(next_pulses);
                b.set_last_source(src);
            });
        })
    });
    let root_node: NodeId = view! {
        column {
            style: {
                width: Length::Percent(100.0)
                height: Length::Percent(100.0)
            }
            bind_children: move || {
                let tokens: ThemeTokens = untracked(|| state_c.get_theme().get_tokens().get());
                let hub: DynamicUpdateHub = state_c.get_dynamic_hub().clone();
                let _: u64 = hub.routes_signal().get();
                let cmd_open: Signal<bool> = state_c.get_cmd_palette_open();
                let cmd_slot: NodeId = view! {
                    column {
                        style: {
                            position: Position::Absolute
                            width: Length::Px(0.0)
                            height: Length::Px(0.0)
                        }
                    }
                };
                let cmd_mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                let cmd_state_lazy: ShowcaseState = state_c.clone();
                let rctx: Context = current_context();
                let cmd_ctx: Context = rctx.clone();
                let (cmd_lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        if !cmd_open.get() || cmd_mounted.get() {
                            return;
                        }
                        cmd_mounted.set(true);
                        let live_tok: ThemeTokens =
                        untracked(|| cmd_state_lazy.get_theme().get_tokens().get());
                        let modal_node: NodeId = with_context(cmd_ctx.clone(), || {
                            mount_lazy_cmd_palette_modal(&cmd_state_lazy, live_tok)
                        });
                        cmd_ctx.get_scene().with_write(
                            |tree: &mut SceneTree| {
                                let dirty_mask: u16 =
                                DIRTY_CHILDREN + DIRTY_LAYOUT + DIRTY_PAINT;
                                tree.append_child(cmd_slot, modal_node);
                                tree.mark_dirty(cmd_slot, dirty_mask);
                            },
                            (),
                        );
                    })
                });
                rctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(cmd_slot, cmd_lazy_scope);
                    },
                    (),
                );
                let state_shell: ShowcaseState = state_c.clone();
                let hub_shell: DynamicUpdateHub = hub.clone();
                let global_wasm_slot: NodeId = view! {
                    slot {
                        id: WASM_GLOBAL_ROOT_SLOT
                        hub: hub
                        style: c_full_col()
                        fallback: move || {
                            let mut nav_items: Vec<EuvNavItem> = ShowcaseState::nav_items();
                            for dyn_route in hub_shell.registered_routes().into_iter() {
                                if dyn_route == ROUTE_DYNAMIC_PANEL {
                                    continue;
                                }
                                if !nav_items
                                .iter()
                                .any(|item: &EuvNavItem| item.get_path().as_str() == dyn_route.as_str())
                                {
                                    let label: String = hub_shell
                                    .page_title(&dyn_route)
                                    .filter(|t: &String| !t.is_empty())
                                    .unwrap_or_else(|| dyn_route.clone());
                                    nav_items.push(EuvNavItem::new(dyn_route, label).section(NAV_SEC_RUNTIME));
                                }
                            }
                            let nav: NodeId = view! {
                                EuvSidebarNav {
                                    items: nav_items
                                    active_route: state_shell.get_route()
                                    tokens: tokens
                                }
                            };
                            let bottom_items: Vec<EuvNavItem> = vec![
                                EuvNavItem::new(
                                    ROUTE_OVERVIEW.to_string(),
                                    BNAV_HOME_LABEL.to_string(),
                                )
                                .section(BNAV_HOME_ICON),
                                EuvNavItem::new(
                                    ROUTE_MARKDOWN.to_string(),
                                    BNAV_DOCS_LABEL.to_string(),
                                )
                                .section(BNAV_DOCS_ICON),
                                EuvNavItem::new(ROUTE_LAB.to_string(), BNAV_CASES_LABEL.to_string())
                                .section(BNAV_CASES_ICON),
                                EuvNavItem::new(
                                    ROUTE_STRESS.to_string(),
                                    BNAV_STRESS_LABEL.to_string(),
                                )
                                .section(BNAV_STRESS_ICON),
                                EuvNavItem::new(
                                    ROUTE_GAME_3D.to_string(),
                                    BNAV_3D_LABEL.to_string(),
                                )
                                .section(BNAV_3D_ICON),
                            ];
                            let bottom_nav: NodeId = view! {
                                EuvBottomNav {
                                    items: bottom_items
                                    active_route: state_shell.get_route()
                                    tokens: tokens
                                }
                            };
                            let swipe_order: Vec<String> = vec![
                                ROUTE_OVERVIEW.to_string(),
                                ROUTE_MARKDOWN.to_string(),
                                ROUTE_LAB.to_string(),
                                ROUTE_STRESS.to_string(),
                                ROUTE_GAME_3D.to_string(),
                                ROUTE_CHARTS.to_string(),
                                ROUTE_FORMS.to_string(),
                                ROUTE_MEDIA.to_string(),
                                ROUTE_OVERLAYS.to_string(),
                                ROUTE_THEMES.to_string(),
                                ROUTE_DATA.to_string(),
                                ROUTE_REACTIVE.to_string(),
                                ROUTE_RENDER.to_string(),
                                ROUTE_WINDOW.to_string(),
                                ROUTE_GAME.to_string(),
                                ROUTE_DYNAMIC.to_string(),
                            ];
                            let state_for_outlet: ShowcaseState = state_shell.clone();
                            let router: EuvRouter = state_shell
                            .get_router()
                            .clone()
                            .with_dynamic_hub(hub_shell.clone());
                            let route_sig: Signal<String> = state_shell.get_route();
                            let cur_target: String = route_sig.get_untracked();
                            if router.get_current_path().get_untracked() != cur_target {
                                router.replace(&cur_target);
                            }
                            let breadcrumb_sig: Signal<String> = Signal::new(
                                ShowcaseState::breadcrumb_for_route(&cur_target),
                            );
                            let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_LG));
                            let router_sync_in: EuvRouter = router.clone();
                            let router_path_sig: Signal<String> = router.get_current_path();
                            let sctx: Context = current_context();
                            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                                let _: Effect = Effect::new(move || {
                                    let target: String = route_sig.get();
                                    if router_sync_in.get_current_path().get_untracked() != target {
                                        router_sync_in.push(&target);
                                    }
                                    let _: bool = breadcrumb_sig
                                    .set_if_changed(ShowcaseState::breadcrumb_for_route(&target));
                                });
                                Effect::new(move || {
                                    let rp: String = router_path_sig.get();
                                    if route_sig.get_untracked() != rp {
                                        let _: bool = route_sig.set_if_changed(rp);
                                    }
                                })
                            });
                            let page_node: NodeId = router
                            .outlet(move |matched: &EuvRouteMatch| {
                                let tok: ThemeTokens = untracked(|| {
                                    state_for_outlet.get_theme().get_tokens().get()
                                });
                                mount_route_by_name(matched.get_path(), &state_for_outlet, tok)
                            })
                            .with_theme(state_shell.get_theme().clone())
                            .with_page_padding(page_pad_sig)
                            .with_route_order(swipe_order.clone())
                            .with_double_back_exit(true)
                            .mount();
                            sctx.get_scene().with_write(
                                |tree: &mut SceneTree| {
                                    tree.attach_scope(page_node, sync_scope);
                                },
                                (),
                            );
                            let st_dark_top: ShowcaseState = state_shell.clone();
                            let st_scheme_top: ShowcaseState = state_shell.clone();
                            let st_dark_mobile: ShowcaseState = state_shell.clone();
                            let st_scheme_mobile: ShowcaseState = state_shell.clone();
                            let icon_btn_style_desk = move || -> Style {
                                let live_tok: ThemeTokens = use_live_tokens(tokens);
                                let live_p: ThemePalette = live_tok.get_palette();
                                let live_g: ThemeGeometry = live_tok.get_geometry();
                                Style::default()
                                .row()
                                .width(Length::Px(30.0))
                                .height(Length::Px(30.0))
                                .justify(JustifyContent::Center)
                                .align(AlignItems::Center)
                                .background(live_p.get_background())
                                .border(live_g.get_border_width(), live_p.get_border())
                                .radius(live_g.get_radius_md())
                                .cursor(CursorIcon::Pointer)
                            };
                            let icon_btn_style_mob = move || -> Style {
                                let live_tok: ThemeTokens = use_live_tokens(tokens);
                                let live_p: ThemePalette = live_tok.get_palette();
                                let live_g: ThemeGeometry = live_tok.get_geometry();
                                Style::default()
                                .row()
                                .width(Length::Px(28.0))
                                .height(Length::Px(28.0))
                                .justify(JustifyContent::Center)
                                .align(AlignItems::Center)
                                .background(live_p.get_background())
                                .border(live_g.get_border_width(), live_p.get_border())
                                .radius(live_g.get_radius_md())
                                .cursor(CursorIcon::Pointer)
                            };
                            let paint_search_desk = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
                                draw_euv_icon(EuvIconName::Search, bounds, dl, live_p.get_foreground());
                            };
                            let paint_search_mob = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
                                draw_euv_icon(EuvIconName::Search, bounds, dl, live_p.get_foreground());
                            };
                            let paint_scheme_desk = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
                                draw_euv_icon(EuvIconName::Palette, bounds, dl, live_p.get_primary());
                            };
                            let paint_scheme_mob = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
                                draw_euv_icon(EuvIconName::Palette, bounds, dl, live_p.get_primary());
                            };
                            let paint_mode_desk = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_tok: ThemeTokens = live_tokens_untracked(tokens);
                                let live_p: ThemePalette = live_tok.get_palette();
                                let glyph: EuvIconName = match live_tok.get_mode() {
                                    ThemeMode::Dark => EuvIconName::Sun,
                                    ThemeMode::Light => EuvIconName::Moon,
                                };
                                draw_euv_icon(glyph, bounds, dl, live_p.get_foreground());
                            };
                            let paint_mode_mob = move |bounds: Rect, dl: &mut DisplayList| {
                                let live_tok: ThemeTokens = live_tokens_untracked(tokens);
                                let live_p: ThemePalette = live_tok.get_palette();
                                let glyph: EuvIconName = match live_tok.get_mode() {
                                    ThemeMode::Dark => EuvIconName::Sun,
                                    ThemeMode::Light => EuvIconName::Moon,
                                };
                                draw_euv_icon(glyph, bounds, dl, live_p.get_foreground());
                            };
                            let on_open_cmd_desktop = move |_: &UiEvent| {
                                let _: bool = cmd_open.set_if_changed(true);
                            };
                            let on_open_cmd_mobile = move |_: &UiEvent| {
                                let _: bool = cmd_open.set_if_changed(true);
                            };
                            let on_cycle_scheme_desktop = move |_: &UiEvent| {
                                st_scheme_top.next_scheme();
                            };
                            let on_cycle_scheme_mobile = move |_: &UiEvent| {
                                st_scheme_mobile.next_scheme();
                            };
                            let on_toggle_mode_desktop = move |_: &UiEvent| {
                                st_dark_top.toggle_theme_mode();
                            };
                            let on_toggle_mode_mobile = move |_: &UiEvent| {
                                st_dark_mobile.toggle_theme_mode();
                            };
                            let top_actions: NodeId = view! {
                                row {
                                    style: {
                                        gap: SPACE_XS
                                        align: AlignItems::Center
                                    }
                                    row {
                                        bind_style: icon_btn_style_desk
                                        role: A11yRole::Button
                                        a11y_label: BTN_SEARCH_A11Y.to_string()
                                        on_click: on_open_cmd_desktop
                                        canvas {
                                            style: {
                                                width: Length::Px(15.0)
                                                height: Length::Px(15.0)
                                            }
                                            painter: paint_search_desk
                                        }
                                    }
                                    row {
                                        bind_style: icon_btn_style_desk
                                        role: A11yRole::Button
                                        a11y_label: BTN_SCHEME_A11Y.to_string()
                                        on_click: on_cycle_scheme_desktop
                                        canvas {
                                            style: {
                                                width: Length::Px(15.0)
                                                height: Length::Px(15.0)
                                            }
                                            painter: paint_scheme_desk
                                        }
                                    }
                                    row {
                                        bind_style: icon_btn_style_desk
                                        role: A11yRole::Button
                                        a11y_label: BTN_MODE_A11Y.to_string()
                                        on_click: on_toggle_mode_desktop
                                        canvas {
                                            style: {
                                                width: Length::Px(15.0)
                                                height: Length::Px(15.0)
                                            }
                                            painter: paint_mode_desk
                                        }
                                    }
                                }
                            };
                            let mobile_actions: NodeId = view! {
                                row {
                                    style: {
                                        gap: SPACE_XS
                                        align: AlignItems::Center
                                    }
                                    row {
                                        bind_style: icon_btn_style_mob
                                        role: A11yRole::Button
                                        a11y_label: BTN_SEARCH_A11Y.to_string()
                                        on_click: on_open_cmd_mobile
                                        canvas {
                                            style: {
                                                width: Length::Px(14.0)
                                                height: Length::Px(14.0)
                                            }
                                            painter: paint_search_mob
                                        }
                                    }
                                    row {
                                        bind_style: icon_btn_style_mob
                                        role: A11yRole::Button
                                        a11y_label: BTN_SCHEME_A11Y.to_string()
                                        on_click: on_cycle_scheme_mobile
                                        canvas {
                                            style: {
                                                width: Length::Px(14.0)
                                                height: Length::Px(14.0)
                                            }
                                            painter: paint_scheme_mob
                                        }
                                    }
                                    row {
                                        bind_style: icon_btn_style_mob
                                        role: A11yRole::Button
                                        a11y_label: BTN_MODE_A11Y.to_string()
                                        on_click: on_toggle_mode_mobile
                                        canvas {
                                            style: {
                                                width: Length::Px(14.0)
                                                height: Length::Px(14.0)
                                            }
                                            painter: paint_mode_mob
                                        }
                                    }
                                }
                            };
                            view! {
                                EuvAppShell {
                                    brand: SHOWCASE_BRAND.to_string()
                                    sidebar: nav
                                    main_content: page_node
                                    tokens: tokens
                                    theme: state_shell.get_theme().clone()
                                    page_padding: page_pad_sig
                                    route: state_shell.get_route()
                                    breadcrumb: breadcrumb_sig
                                    top_bar_actions: top_actions
                                    mobile_header_actions: mobile_actions
                                    bottom_nav: bottom_nav
                                    swipe_routes: swipe_order
                                    show_fps: true
                                    auto_hide_chrome_on_scroll: true
                                }
                            }
                        }
                    }
                };
                vec![global_wasm_slot, cmd_slot]
            }
        }
    };
    let root_ctx: Context = current_context();
    root_ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, ev_scope);
        },
        (),
    );
    root_node
}

/// Mounts the showcase page corresponding to the active route in `state`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page container handle.
pub fn mount_active_route(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let route: String = state.get_route().get_untracked();
    mount_route_by_name(&route, state, tokens)
}

/// Dispatches a route string to its corresponding declarative showcase page builder.
///
/// # Arguments
///
/// - `&str` - Active route path.
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active resolved design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted page container handle.
pub(crate) fn mount_route_by_name(
    route: &str,
    state: &ShowcaseState,
    tokens: ThemeTokens,
) -> NodeId {
    match route {
        ROUTE_CHARTS => mount_charts_page(state, tokens),
        ROUTE_MARKDOWN => mount_markdown_page(state, tokens),
        ROUTE_REACTIVE => mount_reactive_page(state, tokens),
        ROUTE_RENDER => mount_render_page(state, tokens),
        ROUTE_WINDOW => mount_window_page(state, tokens),
        ROUTE_FORMS => mount_forms_page(state, tokens),
        ROUTE_THEMES => mount_themes_page(state, tokens),
        ROUTE_DATA => mount_data_page(state, tokens),
        ROUTE_GAME => mount_game_page(state, tokens),
        ROUTE_GAME_3D => mount_game3d_page(state, tokens),
        ROUTE_MEDIA => mount_media_page(state, tokens),
        ROUTE_LAB => mount_lab_page(state, tokens),
        ROUTE_OVERLAYS => mount_overlays_page(state, tokens),
        ROUTE_DYNAMIC => mount_dynamic_page(state, tokens),
        ROUTE_STRESS => mount_stress_page(state, tokens),
        _ => mount_overview_page(state, tokens),
    }
}
