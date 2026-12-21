use super::*;

/// Registers every `SHOWCASE_ROUTES` entry lazily onto `router` using typed `#[component(retention = Freeze)]` pages.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
pub(crate) fn ensure_showcase_routes_registered(state: &ShowcaseState) {
    if state.get_router_ready().replace(true) {
        return;
    }
    let mut router: EuvRouter = state.get_router().clone();
    for spec in SHOWCASE_ROUTES.iter() {
        let path: &'static str = spec.get_path();
        let node_style: ShowcaseState = state.clone();
        router = router.route_component(path, spec.get_label(), move |_: &EuvRouteMatch| {
            let tok: ThemeTokens =
                ReactiveRuntime::untracked(|| node_style.get_theme().get_tokens().get());
            ShowcasePage::new(path, node_style.clone(), tok)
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
    let mut cmd_items: Vec<String> = SHOWCASE_ROUTES
        .iter()
        .map(|spec: &ShowcaseRouteSpec| {
            format!("Go to {} ({})", spec.get_label(), spec.get_section())
        })
        .collect();
    cmd_items.push(CMD_ITEM_TOGGLE_MODE.to_string());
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
            frameless: true
        }
    };
    let (cmd_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            if let Some(idx) = cmd_sel.get() {
                match SHOWCASE_ROUTES.get(idx) {
                    Some(spec) => {
                        let _: bool = cmd_route.set_if_changed(spec.get_path().to_string());
                        EuvFullscreenContext::request_shell_chrome_reveal();
                    }
                    None => {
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
    let rctx: Context = Context::current();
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
                    UiThemeState::remap_subtree_in_place(tree, cmd_modal, old_tok, next_tok);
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
pub(crate) fn mount_showcase_root(state: &ShowcaseState) -> NodeId {
    UiThemeState::provide(state.get_theme().clone());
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
        let persist_ctx: Context = Context::current();
        let fg_ctx: Context = Context::current();
        let sys_ctx: Context = Context::current();
        state.bind_persistence(&persist_ctx);
        let _: SystemEventSubscription = SystemEventSubscription::on_background(move || {
            bg_state.freeze_for_background();
        });
        let _: SystemEventSubscription = SystemEventSubscription::on_foreground(move || {
            fg_state.restore_from_foreground();
            let route: String = fg_state.get_route().get_untracked();
            let _: bool = fg_state.focus_primary_game_viewport_with_context(&route, &fg_ctx);
        });
        let _: SystemEventSubscription =
            SystemEventSubscription::on_system_event(move |system_event: &SystemEvent| {
                if matches!(system_event, SystemEvent::Terminate) {
                    sys_state.freeze_for_background();
                    let _: usize = EuvOverlayStack::dismiss_all();
                    EuvFullscreenContext::reset();
                } else if matches!(system_event, SystemEvent::Foreground) {
                    sys_state.restore_from_foreground();
                    let route: String = sys_state.get_route().get_untracked();
                    let _: bool =
                        sys_state.focus_primary_game_viewport_with_context(&route, &sys_ctx);
                } else if let SystemEvent::DeepLink(raw_uri) = system_event {
                    let stripped: &str = raw_uri
                        .trim()
                        .strip_prefix(DEEP_LINK_SCHEME_PREFIX)
                        .unwrap_or(raw_uri.trim());
                    let (path_part, query_part): (&str, &str) = stripped
                        .split('#')
                        .next()
                        .unwrap_or("")
                        .split_once('?')
                        .unwrap_or((stripped.split('#').next().unwrap_or(""), ""));
                    let trimmed: &str = path_part.trim_matches('/');
                    if trimmed.eq_ignore_ascii_case(DEEP_LINK_HOT_UPDATE_HOST) {
                        if apply_hot_update_deep_link(sys_state.get_dynamic_hub(), query_part) {
                            let _: bool = sys_state
                                .get_route()
                                .set_if_changed(ROUTE_DYNAMIC.to_string());
                            EuvFullscreenContext::request_shell_chrome_reveal();
                        }
                    } else {
                        let candidate: String = if trimmed.is_empty() {
                            ROUTE_OVERVIEW.to_string()
                        } else {
                            format!("/{trimmed}")
                        };
                        if SHOWCASE_ROUTES
                            .iter()
                            .any(|spec: &ShowcaseRouteSpec| spec.get_path() == candidate.as_str())
                        {
                            let _: bool = sys_state.get_route().set_if_changed(candidate);
                            EuvFullscreenContext::request_shell_chrome_reveal();
                        }
                    }
                }
                let next_seq: u32 = sys_count_sig.get_untracked().saturating_add(1);
                let _: bool = sys_count_sig.set(next_seq);
                let entry: String = format!("#{next_seq}: {system_event:?}");
                let _: bool = {
                    if let Some(mut updated_value) = sys_log_sig.try_get_untracked() {
                        {
                            let items: &mut Vec<String> = &mut updated_value;
                            items.insert(0, entry);
                            if items.len() > SYS_EVENTS_LOG_LIMIT {
                                items.truncate(SYS_EVENTS_LOG_LIMIT);
                            }
                        }
                        sys_log_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            });
        on!(ShowcasePulseEvent => move |ev: &ShowcasePulseEvent| {
                            let src: String = ev.get_source().clone();
                            let _: bool = {
                    if let Some(mut updated_value) = global_banner.try_get_untracked() {
                        {
        let b: &mut ShowcaseGlobalBanner = &mut updated_value;
        let next_pulses: u32 = b.get_pulses().saturating_add(1);
                                b.set_pulses(next_pulses);
                                b.set_last_source(src);
        }
                        global_banner.set(updated_value)
                    } else {
                        false
                    }
                };
                        })
    });
    let build_root_children = move || -> Vec<NodeId> {
        let tokens: ThemeTokens =
            ReactiveRuntime::untracked(|| state_c.get_theme().get_tokens().get());
        let hub: DynamicUpdateHub = state_c.get_dynamic_hub().clone();
        let cmd_open: Signal<bool> = state_c.get_cmd_palette_open();
        let column_quaternary_style: Style = style! {
            Layout::Position(Position::Absolute)
            Width::Size(Length::Number(0.0))
            Height::Size(Length::Number(0.0))
        };
        let cmd_slot: NodeId = view! {
            column {
                style: column_quaternary_style
            }
        };
        let cmd_mounted: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let cmd_state_lazy: ShowcaseState = state_c.clone();
        let rctx: Context = Context::current();
        let cmd_ctx: Context = rctx.clone();
        let (cmd_lazy_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                if !cmd_open.get() || cmd_mounted.get() {
                    return;
                }
                cmd_mounted.set(true);
                let live_tok: ThemeTokens =
                    ReactiveRuntime::untracked(|| cmd_state_lazy.get_theme().get_tokens().get());
                let modal_node: NodeId = Context::with(cmd_ctx.clone(), || {
                    mount_lazy_cmd_palette_modal(&cmd_state_lazy, live_tok)
                });
                cmd_ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let dirty_mask: u16 = DIRTY_CHILDREN + DIRTY_LAYOUT + DIRTY_PAINT;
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
        let render_native_shell = move || -> NodeId {
            let shell_node: NodeId = mount_native_app_shell(&state_shell, &hub_shell, tokens);
            shell_node
        };
        let global_wasm_slot: NodeId = view! {
            slot {
                id: WASM_GLOBAL_ROOT_SLOT
                hub: hub
                style: c_full_col()
                fallback: render_native_shell
            }
        };
        vec![global_wasm_slot, cmd_slot]
    };
    let column_tertiary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    };
    let root_node: NodeId = view! {
        column {
            style: column_tertiary_style
            bind_children: build_root_children
        }
    };
    let root_ctx: Context = Context::current();
    root_ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(root_node, ev_scope);
        },
        (),
    );
    root_node
}

/// Mounts a flush full-width opaque bottom dock backing surface with a `1px` top border extending cleanly through `safe_area.bottom` on mobile/tablet portrait viewports so scrolled cards never peek underneath the bottom navigation bar, collapsing automatically whenever scroll auto-hide hides the chrome bar.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state providing reactive theme tokens.
/// - `Signal<bool>` - Reactive shell chrome-hidden signal synchronized with `EuvAppShell`.
/// - `ThemeTokens` - Initial design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted flush bottom dock backing surface node.
#[must_use]
fn mount_mobile_bottom_dock_skirt(
    state_shell: &ShowcaseState,
    chrome_hidden_sig: Signal<bool>,
    tokens: ThemeTokens,
) -> NodeId {
    let ctx: Context = Context::current();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let kb_sig: Signal<bool> = ctx.get_keyboard_visible();
    let fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let theme_state: UiThemeState = state_shell.get_theme().clone();
    let theme_border: UiThemeState = state_shell.get_theme().clone();
    let skirt_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let vp_w: f32 = vp.get_width();
        let vp_h: f32 = vp.get_height();
        let safe: SafeAreaInsets = safe_sig.get();
        let live: ThemeTokens = theme_state.get_tokens().get();
        let is_mobile_bottom_band: bool = vp_w < DESKTOP_LAYOUT_BREAKPOINT
            && !(vp_w > vp_h && vp_h < MOBILE_BOTTOM_DOCK_LANDSCAPE_RAIL_MAX_H);
        let visible: bool =
            is_mobile_bottom_band && !fs_sig.get() && !kb_sig.get() && !chrome_hidden_sig.get();
        if !visible {
            return style! {
                Layout::Display(Display::None)
                Interact::PointerEvents(PointerEvents::None)
            };
        }
        let float_gap: f32 = if vp_w < MOBILE_BOTTOM_DOCK_COMPACT_MAX_W {
            MOBILE_BOTTOM_DOCK_FLOAT_COMPACT
        } else {
            MOBILE_BOTTOM_DOCK_FLOAT_WIDE
        };
        let dock_h: f32 = MOBILE_BOTTOM_DOCK_HEIGHT
            + float_gap
            + safe.get_bottom().max(0.0)
            + MOBILE_BOTTOM_DOCK_TOP_BLEED;
        style! {
            Layout::Display(Display::Flex)
            Flex::Direction(FlexDirection::Column)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(None, Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(dock_h))
            Paint::Background(live.get_palette().get_card())
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME - 1))
        }
    };
    let top_border_style = move || -> Style {
        let live: ThemeTokens = theme_border.get_tokens().get();
        let border_w: f32 = live.get_geometry().get_border_width().max(1.0);
        style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(border_w))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(live.get_palette().get_border())
            Interact::PointerEvents(PointerEvents::None)
        }
    };
    let _: ThemeTokens = tokens;
    view! {
        column {
            bind_style: skirt_style
            a11y_label: MOBILE_BOTTOM_DOCK_A11Y
            view {
                bind_style: top_border_style
            }
        }
    }
}

/// Mounts the native dual-mode `EuvAppShell` (Desktop `>= 960px`: full-width topbar + permanent left sidebar + zero bottom nav; Mobile `< 960px`: compact topbar + overlay drawer + flush bottom navigation dock).
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `&DynamicUpdateHub` - Active OTA dynamic route hub.
/// - `ThemeTokens` - Active design tokens at mount time.
///
/// # Returns
///
/// - `NodeId` - Mounted `EuvAppShell` root handle.
pub(crate) fn mount_native_app_shell(
    state_shell: &ShowcaseState,
    hub_shell: &DynamicUpdateHub,
    tokens: ThemeTokens,
) -> NodeId {
    let hub_sidebar: DynamicUpdateHub = hub_shell.clone();
    let route_sidebar: Signal<String> = state_shell.get_route();
    let dynamic_route_list: Memo<Vec<(String, String)>> = Memo::new(move || {
        let _: u64 = hub_sidebar.routes_signal().get();
        hub_sidebar
            .registered_routes()
            .into_iter()
            .filter(|route_path: &String| route_path != ROUTE_DYNAMIC_PANEL)
            .map(|route_path: String| {
                let label: String = hub_sidebar
                    .page_title(&route_path)
                    .filter(|title_str: &String| !title_str.is_empty())
                    .unwrap_or_else(|| route_path.clone());
                (route_path, label)
            })
            .collect()
    });
    let build_sidebar_children = move || -> Vec<NodeId> {
        let mut nav_items: Vec<EuvNavItem> = ShowcaseState::nav_items();
        for (dyn_route, label) in dynamic_route_list.get().into_iter() {
            if !nav_items
                .iter()
                .any(|item: &EuvNavItem| item.get_path().as_str() == dyn_route.as_str())
            {
                nav_items.push(EuvNavItem::new(dyn_route, label).section(NAV_SEC_RUNTIME));
            }
        }
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let sidebar_node: NodeId = view! {
            EuvSidebarNav {
                items: nav_items
                active_route: route_sidebar
                tokens: live_tok
            }
        };
        vec![sidebar_node]
    };
    let nav_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    let nav: NodeId = view! {
        column {
            style: nav_col_style
            bind_children: build_sidebar_children
        }
    };
    let bottom_items: Vec<EuvNavItem> = vec![
        EuvNavItem::new(ROUTE_OVERVIEW.to_string(), BNAV_HOME_LABEL.to_string())
            .section(BNAV_HOME_ICON),
        EuvNavItem::new(ROUTE_MARKDOWN.to_string(), BNAV_DOCS_LABEL.to_string())
            .section(BNAV_DOCS_ICON),
        EuvNavItem::new(ROUTE_LAB.to_string(), BNAV_CASES_LABEL.to_string())
            .section(BNAV_CASES_ICON),
        EuvNavItem::new(ROUTE_STRESS.to_string(), BNAV_STRESS_LABEL.to_string())
            .section(BNAV_STRESS_ICON),
        EuvNavItem::new(ROUTE_GAME_3D.to_string(), BNAV_3D_LABEL.to_string()).section(BNAV_3D_ICON),
    ];
    let bottom_nav: NodeId = view! {
        EuvBottomNav {
            items: bottom_items
            active_route: state_shell.get_route()
            tokens: tokens
        }
    };
    let swipe_order: Vec<String> = showcase_swipe_order();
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
    let breadcrumb_sig: Signal<String> =
        Signal::new(ShowcaseState::breadcrumb_for_route(&cur_target));
    let page_pad_sig: Signal<Edges> = Signal::new(Edges::all(SPACE_LG));
    let router_sync_in: EuvRouter = router.clone();
    let router_path_sig: Signal<String> = router.get_current_path();
    let reduced_motion_sig: Signal<bool> = state_shell.get_reduced_motion();
    let ui_context: Context = Context::current();
    let route_focus_state: ShowcaseState = state_shell.clone();
    let route_focus_ctx: Context = Context::current();
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let target: String = route_sig.get();
            let is_game_route: bool = target == ROUTE_GAME
                || target == ROUTE_GAME_3D
                || target == ROUTE_WATER
                || target == ROUTE_BLENDER;
            if is_game_route {
                let input_focused: bool = route_focus_ctx.get_scene().with_read(
                    |tree: &SceneTree| {
                        tree.get_focus()
                            .focused_node()
                            .and_then(|focused_id: NodeId| tree.get_node(focused_id))
                            .is_some_and(|node: &SceneNode| {
                                matches!(node.get_kind(), NodeKind::Input(_))
                            })
                    },
                    false,
                );
                if input_focused {
                    route_focus_state.get_input_focus_opt_out().set(true);
                }
            }
            if router_sync_in.get_current_path().get_untracked() != target {
                router_sync_in.push(&target);
            }
            let _: bool =
                breadcrumb_sig.set_if_changed(ShowcaseState::breadcrumb_for_route(&target));
        });
        let _: Effect = Effect::new(move || {
            ThemeTokens::set_reduced_motion(reduced_motion_sig.get());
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
            let tok: ThemeTokens =
                ReactiveRuntime::untracked(|| state_for_outlet.get_theme().get_tokens().get());
            let route_path: String = matched.get_path().to_string();
            let route_scope: String = format!("route:{route_path}");
            let outlet_state: ShowcaseState = state_for_outlet.clone();
            let route_content = move || mount_route_by_name(&route_path, &outlet_state, tok);
            EuvErrorBoundary::new(route_scope, tok)
                .content(route_content)
                .mount()
        })
        .with_theme(state_shell.get_theme().clone())
        .with_page_padding(page_pad_sig)
        .with_route_order(swipe_order.clone())
        .with_double_back_exit(true)
        .mount();
    ui_context.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page_node, sync_scope);
        },
        (),
    );
    let scheme_menu_open: Signal<bool> = Signal::new(false);
    let (top_actions, palette_btn_desk): (NodeId, NodeId) =
        mount_topbar_actions(state_shell, scheme_menu_open, tokens, true);
    let (mobile_actions, palette_btn_mob): (NodeId, NodeId) =
        mount_topbar_actions(state_shell, scheme_menu_open, tokens, false);
    let brand_route_sig: Signal<String> = state_shell.get_route();
    let on_brand_home = move |_: &Event| {
        let _: bool = brand_route_sig.set_if_changed(ROUTE_OVERVIEW.to_string());
        EuvFullscreenContext::request_shell_chrome_reveal();
    };
    let vp_sig_shell: Signal<Size> = ui_context.get_viewport_size();
    let host: PlatformKind = ui_context.get_platform();
    let touch_host: bool = host.is_mobile_or_tablet()
        || matches!(
            host,
            PlatformKind::Web
                | PlatformKind::MiniApp
                | PlatformKind::QuickApp
                | PlatformKind::Wearable
        );
    let init_auto_hide_effective: bool = touch_host
        && (host != PlatformKind::Web
            || vp_sig_shell.get_untracked().get_width() < DESKTOP_LAYOUT_BREAKPOINT)
        && state_shell.get_auto_hide_chrome().get_untracked();
    let effective_auto_hide_sig: Signal<bool> = Signal::new(init_auto_hide_effective);
    let state_auto_hide_pref: Signal<bool> = state_shell.get_auto_hide_chrome();
    let (auto_hide_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let vp_w: f32 = vp_sig_shell.get().get_width();
            let pref_enabled: bool = state_auto_hide_pref.get();
            let next_effective: bool = touch_host
                && (host != PlatformKind::Web || vp_w < DESKTOP_LAYOUT_BREAKPOINT)
                && pref_enabled;
            let _: bool = effective_auto_hide_sig.set_if_changed(next_effective);
        })
    });
    let chrome_hidden_sig: Signal<bool> = Signal::new(false);
    let shell_node: NodeId = view! {
        EuvAppShell {
            brand: SHOWCASE_BRAND.to_string()
            sidebar: nav
            main_content: page_node
            tokens: tokens
            theme: state_shell.get_theme().clone()
            page_padding: page_pad_sig
            route: state_shell.get_route()
            breadcrumb: breadcrumb_sig
            on_brand_click: on_brand_home
            top_bar_actions: top_actions
            mobile_header_actions: mobile_actions
            bottom_nav: bottom_nav
            swipe_routes: swipe_order
            swipe_routes_enabled: state_shell.get_swipe_routing()
            show_fps: true
            show_fps_signal: state_shell.get_show_fps_hud()
            auto_hide_chrome_on_scroll: init_auto_hide_effective
            auto_hide_chrome_signal: effective_auto_hide_sig
            chrome_hidden_signal: chrome_hidden_sig
        }
    };
    ui_context.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(shell_node, auto_hide_scope);
        },
        (),
    );
    let mobile_bottom_dock_skirt: NodeId =
        mount_mobile_bottom_dock_skirt(state_shell, chrome_hidden_sig, tokens);
    let scheme_portal: NodeId = mount_topbar_scheme_dropdown_portal(
        state_shell,
        scheme_menu_open,
        tokens,
        vec![palette_btn_desk, palette_btn_mob],
    );
    let column_secondary_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    };
    let mut root_node: NodeId = NodeId::default();
    let root: NodeId = view! {
        column {
            node_ref: root_node
            style: column_secondary_style
            { shell_node }
            { mobile_bottom_dock_skirt }
            { scheme_portal }
        }
    };
    let pointer_state: ShowcaseState = state_shell.clone();
    let pointer_scene: SceneHandle = ui_context.get_scene().clone();
    let input_scene: SceneHandle = pointer_scene.clone();
    let input_handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        let target: NodeId = event.get_target();
        let input_clicked: bool = input_scene.with_read(
            |tree: &SceneTree| {
                let mut cursor: Option<NodeId> = Some(target);
                while let Some(node_id) = cursor {
                    let Some(node) = tree.get_node(node_id) else {
                        return false;
                    };
                    if matches!(node.get_kind(), NodeKind::Input(_)) {
                        return true;
                    }
                    cursor = node.parent_id();
                }
                false
            },
            false,
        );
        pointer_state.get_input_focus_opt_out().set(input_clicked);
        pointer_state.get_game_audio().unlock_from_user_gesture();
    }));
    chain_pointer_event_handler(
        &pointer_scene,
        page_node,
        EventKind::PointerDown(Point::default()),
        input_handler,
    );
    root
}

/// Binds explicit Input presses to the game-route focus opt-out state.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning focus opt-out state.
/// - `NodeId` - Mounted route root whose Input descendants should be bound.
fn bind_route_input_focus_handlers(state: &ShowcaseState, root: NodeId) {
    let scene: SceneHandle = Context::current().get_scene().clone();
    let inputs: Vec<NodeId> = scene.with_read(
        |tree: &SceneTree| {
            let mut collected: Vec<NodeId> = Vec::new();
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() || !matches!(node.get_kind(), NodeKind::Input(_)) {
                    continue;
                }
                let node_id: NodeId = NodeId::new(idx as u32, node.get_generation());
                if tree.is_in_subtree(node_id, root) {
                    collected.push(node_id);
                }
            }
            collected
        },
        Vec::new(),
    );
    for input in inputs {
        bind_node_input_focus_handler(state, input, true);
    }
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
pub(crate) fn mount_active_route(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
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
    let builder: fn(&ShowcaseState, ThemeTokens) -> NodeId = SHOWCASE_ROUTES
        .iter()
        .find(|spec: &&ShowcaseRouteSpec| spec.get_path() == route)
        .map(|spec: &ShowcaseRouteSpec| spec.get_mount())
        .unwrap_or(mount_overview_page);
    let page: NodeId = builder(state, tokens);
    bind_route_input_focus_handlers(state, page);
    page
}

/// Builds the horizontal swipe route order: the five bottom-nav destinations first, then every remaining registry route in sidebar order.
///
/// # Returns
///
/// - `Vec<String>` - Ordered swipe route paths.
pub(crate) fn showcase_swipe_order() -> Vec<String> {
    let mut order: Vec<String> = BOTTOM_NAV_ROUTES
        .iter()
        .map(|path: &&str| (*path).to_string())
        .collect();
    for spec in SHOWCASE_ROUTES.iter() {
        if !BOTTOM_NAV_ROUTES.contains(&spec.get_path()) {
            order.push(spec.get_path().to_string());
        }
    }
    order
}

/// Computes normalized 24x24 viewbox origin, unit scale, and Lucide-grade stroke width centered inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Tuple `(ox, oy, u, stroke_width)`.
pub(crate) fn topbar_icon_basis(bounds: Rect) -> (f32, f32, f32, f32) {
    let width_val: f32 = bounds.get_width().max(8.0);
    let height_val: f32 = bounds.get_height().max(8.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let tex_u: f32 = side / 24.0;
    let stroke_width: f32 = (1.75 * tex_u).clamp(1.2, 2.0);
    (ox, oy, tex_u, stroke_width)
}

/// Emits an anti-aliased line segment with precision rounded endcaps into `dl`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
pub(crate) fn push_rounded_stroke(
    display_list: &mut DisplayList,
    from: Point,
    to: Point,
    color: Color,
    width: f32,
) {
    display_list.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
}

/// Renders a Lucide-grade 24x24 search magnifying glass icon into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_topbar_search_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = topbar_icon_basis(bounds);
    let lens_d: f32 = 13.6 * tex_u;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(ox + 4.0 * tex_u, oy + 4.0 * tex_u, lens_d, lens_d),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(stroke_width, color),
    });
    push_rounded_stroke(
        display_list,
        Point::new(ox + 15.2 * tex_u, oy + 15.2 * tex_u),
        Point::new(ox + 20.2 * tex_u, oy + 20.2 * tex_u),
        color,
        stroke_width,
    );
}

/// Renders a Lucide / SF-Symbols grade 24x24 Sun icon (hollow center circle + 8 evenly-spaced rounded rays) into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_theme_sun_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = topbar_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * tex_u;
    let cy: f32 = oy + 12.0 * tex_u;
    let core_r: f32 = 4.2 * tex_u;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - core_r, cy - core_r, core_r * 2.0, core_r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(stroke_width, color),
    });
    let r_in: f32 = 7.0 * tex_u;
    let r_out: f32 = 9.4 * tex_u;
    for idx in 0..8_u8 {
        let ang: f32 = (idx as f32) * (PI * 0.25);
        let (cos_a, sin_a): (f32, f32) = (ang.cos(), ang.sin());
        push_rounded_stroke(
            display_list,
            Point::new(cx + r_in * cos_a, cy + r_in * sin_a),
            Point::new(cx + r_out * cos_a, cy + r_out * sin_a),
            color,
            stroke_width,
        );
    }
}

/// Renders a Lucide `MoonStar`-grade 24x24 crescent moon (exact circle-circle analytical arcs + 4-point star sparkle) into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_theme_moon_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = topbar_icon_basis(bounds);
    let c1x: f32 = 11.8;
    let c1y: f32 = 12.4;
    let r1: f32 = 8.2;
    let c2x: f32 = 16.4;
    let c2y: f32 = 8.2;
    let r2: f32 = 6.6;
    let dx: f32 = c2x - c1x;
    let dy: f32 = c2y - c1y;
    let dist: f32 = (dx * dx + dy * dy).sqrt();
    let base_ang: f32 = dy.atan2(dx);
    let alpha_val: f32 = (r1 * r1 - r2 * r2 + dist * dist) / (2.0 * dist);
    let alpha1: f32 = (alpha_val / r1).clamp(-1.0, 1.0).acos();
    let theta1_top: f32 = base_ang - alpha1;
    let theta1_bot: f32 = base_ang + alpha1;
    let theta1_end: f32 = theta1_top + 2.0 * PI;
    let p_top_x: f32 = c1x + r1 * theta1_top.cos();
    let p_top_y: f32 = c1y + r1 * theta1_top.sin();
    let p_bot_x: f32 = c1x + r1 * theta1_bot.cos();
    let p_bot_y: f32 = c1y + r1 * theta1_bot.sin();
    let p_top: Point = Point::new(ox + p_top_x * tex_u, oy + p_top_y * tex_u);
    let p_bot: Point = Point::new(ox + p_bot_x * tex_u, oy + p_bot_y * tex_u);
    let outer_steps: usize = 20;
    let mut prev_outer: Point = p_bot;
    for step in 1..=outer_steps {
        let next_pt: Point = if step == outer_steps {
            p_top
        } else {
            let blend_factor: f32 = (step as f32) / (outer_steps as f32);
            let ang: f32 = theta1_bot + (theta1_end - theta1_bot) * blend_factor;
            Point::new(
                ox + (c1x + r1 * ang.cos()) * tex_u,
                oy + (c1y + r1 * ang.sin()) * tex_u,
            )
        };
        display_list.push(DrawCommand::Line {
            from: prev_outer,
            to: next_pt,
            color,
            width: stroke_width,
        });
        prev_outer = next_pt;
    }
    let mut theta2_top: f32 = (p_top_y - c2y).atan2(p_top_x - c2x);
    let theta2_bot: f32 = (p_bot_y - c2y).atan2(p_bot_x - c2x);
    if theta2_top < theta2_bot {
        theta2_top += 2.0 * PI;
    }
    let inner_steps: usize = 14;
    let mut prev_inner: Point = p_top;
    for step in 1..=inner_steps {
        let next_pt: Point = if step == inner_steps {
            p_bot
        } else {
            let time_step: f32 = (step as f32) / (inner_steps as f32);
            let ang: f32 = theta2_top + (theta2_bot - theta2_top) * time_step;
            Point::new(
                ox + (c2x + r2 * ang.cos()) * tex_u,
                oy + (c2y + r2 * ang.sin()) * tex_u,
            )
        };
        display_list.push(DrawCommand::Line {
            from: prev_inner,
            to: next_pt,
            color,
            width: stroke_width,
        });
        prev_inner = next_pt;
    }
    let star_x: f32 = ox + 17.8 * tex_u;
    let star_y: f32 = oy + 6.4 * tex_u;
    let star_arm: f32 = 2.1 * tex_u;
    let star_sw: f32 = (1.45 * tex_u).clamp(1.05, 1.75);
    push_rounded_stroke(
        display_list,
        Point::new(star_x, star_y - star_arm),
        Point::new(star_x, star_y + star_arm),
        color,
        star_sw,
    );
    push_rounded_stroke(
        display_list,
        Point::new(star_x - star_arm, star_y),
        Point::new(star_x + star_arm, star_y),
        color,
        star_sw,
    );
}

/// Renders a Lucide / SF-Symbols grade 24x24 8-tooth precision cog gear icon with concentric hollow hub into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_gear_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = topbar_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * tex_u;
    let cy: f32 = oy + 12.0 * tex_u;
    let body_r: f32 = 6.3 * tex_u;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - body_r, cy - body_r, body_r * 2.0, body_r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(stroke_width, color),
    });
    let tooth_in: f32 = 6.0 * tex_u;
    let tooth_out: f32 = 9.0 * tex_u;
    let tooth_w: f32 = (stroke_width * 1.35).clamp(1.6, 2.7);
    for idx in 0..8_u8 {
        let ang: f32 = (idx as f32) * (PI * 0.25);
        let (cos_a, sin_a): (f32, f32) = (ang.cos(), ang.sin());
        display_list.push(DrawCommand::Line {
            from: Point::new(cx + tooth_in * cos_a, cy + tooth_in * sin_a),
            to: Point::new(cx + tooth_out * cos_a, cy + tooth_out * sin_a),
            color,
            width: tooth_w,
        });
    }
    let hole_r: f32 = 2.8 * tex_u;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(cx - hole_r, cy - hole_r, hole_r * 2.0, hole_r * 2.0),
        color: COLOR_TRANSPARENT,
        radius: CornerRadius::all(RADIUS_PILL),
        border: Border::new(stroke_width, color),
    });
}

/// Returns the clean human-readable display name for one of the 17 built-in `DesignScheme` presets.
///
/// # Arguments
///
/// - `DesignScheme` - Target design scheme variant.
///
/// # Returns
///
/// - `&'static str` - Human-readable scheme title.
pub(crate) fn scheme_display_label(scheme: DesignScheme) -> &'static str {
    scheme.display_label()
}

/// Renders a Lucide-grade 24×24 `Palette` vector icon with an active theme accent swatch dot into `dl`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
/// - `Color` - Active theme primary accent color rendered inside the swatch dot.
pub(crate) fn draw_topbar_palette_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
    accent: Color,
) {
    let (ox, oy, tex_u, stroke_width): (f32, f32, f32, f32) = topbar_icon_basis(bounds);
    let cx: f32 = ox + 12.0 * tex_u;
    let cy: f32 = oy + 12.0 * tex_u;
    let red_val: f32 = 8.8 * tex_u;
    let start_ang: f32 = 0.56;
    let end_ang: f32 = 2.0 * PI - 0.12;
    let p_start: Point = Point::new(
        cx + red_val * start_ang.cos(),
        cy + red_val * start_ang.sin(),
    );
    let arc_steps: usize = 22;
    let mut prev: Point = p_start;
    for source_val in 1..=arc_steps {
        let blend_factor: f32 = (source_val as f32) / (arc_steps as f32);
        let alpha_val: f32 = start_ang + (end_ang - start_ang) * blend_factor;
        let cur: Point = Point::new(
            cx + red_val * alpha_val.cos(),
            cy + red_val * alpha_val.sin(),
        );
        display_list.push(DrawCommand::Line {
            from: prev,
            to: cur,
            color,
            width: stroke_width,
        });
        prev = cur;
    }
    let notch: [Point; 7] = [
        prev,
        Point::new(ox + 17.6 * tex_u, oy + 11.4 * tex_u),
        Point::new(ox + 15.6 * tex_u, oy + 12.2 * tex_u),
        Point::new(ox + 14.8 * tex_u, oy + 13.6 * tex_u),
        Point::new(ox + 15.6 * tex_u, oy + 15.0 * tex_u),
        Point::new(ox + 17.4 * tex_u, oy + 15.8 * tex_u),
        p_start,
    ];
    for item_index in 0..6usize {
        display_list.push(DrawCommand::Line {
            from: notch[item_index],
            to: notch[item_index + 1],
            color,
            width: stroke_width,
        });
    }
    let dot_r: f32 = (1.35 * tex_u).max(1.0);
    for &(dx, dy) in [(7.6_f32, 10.0_f32), (11.2, 6.8), (15.6, 8.6)].iter() {
        display_list.push(DrawCommand::Circle {
            center: Point::new(ox + dx * tex_u, oy + dy * tex_u),
            radius: dot_r,
            color,
        });
    }
    let swatch_r: f32 = (2.15 * tex_u).max(1.5);
    display_list.push(DrawCommand::Circle {
        center: Point::new(ox + 9.2 * tex_u, oy + 15.2 * tex_u),
        radius: swatch_r,
        color: accent,
    });
}

/// Mounts the viewport-clamped scrollable floating 17-Scheme Theme Color Dropdown portal anchored beneath the showcase topbar Palette icon button.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `Signal<bool>` - Controlled dropdown open state signal.
/// - `ThemeTokens` - Base design tokens.
/// - `Vec<NodeId>` - Desktop and Mobile Palette button node handles.
///
/// # Returns
///
/// - `NodeId` - Mounted floating scheme dropdown portal handle.
pub(crate) fn mount_topbar_scheme_dropdown_portal(
    state: &ShowcaseState,
    open_sig: Signal<bool>,
    tokens: ThemeTokens,
    triggers: Vec<NodeId>,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let scheme_sig: Signal<DesignScheme> = state.get_theme().get_scheme();
    let mode_sig: Signal<ThemeMode> = state.get_theme().get_mode();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let palette: ThemePalette = init_tok.get_palette();
    let geometry: ThemeGeometry = init_tok.get_geometry();
    let card_s: SurfaceColors = palette.surface(SurfaceRole::Card);
    let menu_r: f32 = geometry.get_radius_lg();
    let item_r: f32 = ThemeTokens::concentric_radius(menu_r, CONTROL_INSET);
    let all_schemes: [DesignScheme; 17] = DesignScheme::all();
    let init_scheme: DesignScheme = scheme_sig.get_untracked();
    let init_mode: ThemeMode = mode_sig.get_untracked();
    let hovered_idx: Signal<Option<usize>> = Signal::new(None);
    let mut item_handles: Vec<(DesignScheme, [NodeId; 4])> = Vec::with_capacity(all_schemes.len());
    let mut item_nodes: Vec<NodeId> = Vec::with_capacity(all_schemes.len());
    for (idx, scheme) in all_schemes.into_iter().enumerate() {
        let is_sel: bool = scheme == init_scheme;
        let (init_bg, init_fg): (Color, Color) = if is_sel {
            let ps: SurfaceColors = palette.surface(SurfaceRole::Primary);
            (ps.get_bg(), ps.get_fg())
        } else {
            (COLOR_TRANSPARENT, card_s.get_fg())
        };
        let init_swatch: Color = ThemeTokens::resolve(scheme, init_mode)
            .get_palette()
            .get_primary();
        let lbl_str: &'static str = scheme_display_label(scheme);
        let on_pick = move |_: &Event| {
            let _: bool = scheme_sig.set_if_changed(scheme);
            let _: bool = open_sig.set_if_changed(false);
        };
        let paint_check = move |bounds: Rect, display_list: &mut DisplayList| {
            if scheme_sig.get_untracked() == scheme {
                let lp: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
                let fg: Color = lp.surface(SurfaceRole::Primary).get_fg();
                EuvIcon::draw(EuvIconName::Check, bounds, display_list, fg);
            }
        };
        let mut dot_id: NodeId = NodeId::default();
        let mut txt_id: NodeId = NodeId::default();
        let mut chk_id: NodeId = NodeId::default();
        let row_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SCHEME_DROPDOWN_ITEM_HEIGHT))
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(init_bg)
            Paint::Radius(Length::Number(item_r))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopEvent(Toggle::On)
        };
        let view_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(init_swatch)
            Paint::Border(Border::new(1.0, palette.get_border()))
            Paint::Radius(Length::Number(RADIUS_PILL))
        };
        let text_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(if is_sel { FontWeight::SemiBold } else { FontWeight::Normal })
            Text::Color(init_fg)
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let canvas_secondary_style: Style = style! {
            Width::Size(Length::Number(13.0))
            Height::Size(Length::Number(13.0))
            Flex::Shrink(FlexFactor::None)
        };
        let row_id: NodeId = view! {
            row {
                style: row_secondary_style
                role: A11yRole::MenuItem
                a11y_label: lbl_str.to_string()
                on_click: on_pick
                view {
                    node_ref: dot_id
                    style: view_style
                }
                text {
                    node_ref: txt_id
                    style: text_style
                    { lbl_str }
                }
                canvas {
                    node_ref: chk_id
                    style: canvas_secondary_style
                    painter: paint_check
                }
            }
        };
        ctx.on_pointer_enter(row_id, move |_: &Event| {
            let _: bool = hovered_idx.set_if_changed(Some(idx));
        });
        ctx.on_pointer_leave(row_id, move |_: &Event| {
            if hovered_idx.get_untracked() == Some(idx) {
                let _: bool = hovered_idx.set_if_changed(None);
            }
        });
        item_handles.push((scheme, [row_id, dot_id, txt_id, chk_id]));
        item_nodes.push(row_id);
    }
    let mut card: NodeId = NodeId::default();
    let mut scroll_list: NodeId = NodeId::default();
    let portal_style: Style = style! {
        Layout::Display(Display::None)
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(SCHEME_DROPDOWN_Z_INDEX))
    };
    let column_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(SHELL_DESKTOP_HEADER_HEIGHT + 6.0), None, None, Some(8.0)))
        Width::Size(Length::Number(SCHEME_DROPDOWN_WIDTH))
        Space::Padding(Edges::all(CONTROL_INSET))
        Paint::Background(card_s.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), card_s.get_border()))
        Paint::Radius(Length::Number(menu_r))
        Layout::Overflow(Overflow::Hidden)
        Interact::StopEvent(Toggle::On)
    };
    let scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Max(Length::Number(SCHEME_DROPDOWN_MAX_HEIGHT))
        Space::Gap(Length::Number(CONTROL_INSET))
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            column {
                node_ref: card
                style: column_style
                role: A11yRole::Menu
                a11y_label: BTN_SCHEME_A11Y.to_string()
                scroll {
                    node_ref: scroll_list
                    style: scroll_style
                    ..item_nodes
                }
            }
        }
    };
    ctx.on_click(portal, move |ui_event: &Event| {
        if ui_event.get_target() == portal {
            let _: bool = open_sig.set_if_changed(false);
        }
    });
    for key_target in [portal, card].into_iter() {
        ctx.on_key(key_target, move |interaction_event: &Event| {
            let is_esc: bool = matches!(
                interaction_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape, _)
            ) || matches!(
                interaction_event.get_kind(),
                EventKind::KeyDown(KeyCode::Back, _)
            );
            if is_esc && open_sig.get_untracked() {
                let _: bool = open_sig.set_if_changed(false);
            }
        });
    }
    let sc_pos: SceneHandle = ctx.get_scene().clone();
    let sc_paint: SceneHandle = sc_pos.clone();
    let owned_nodes: Vec<NodeId> = {
        let mut node_id: Vec<NodeId> = Vec::with_capacity(item_handles.len() * 4 + 3);
        node_id.push(portal);
        node_id.push(card);
        node_id.push(scroll_list);
        for &(_, [rid, did, tid, cid]) in item_handles.iter() {
            node_id.push(rid);
            node_id.push(did);
            node_id.push(tid);
            node_id.push(cid);
        }
        node_id
    };
    let shared_handles: Rc<[(DesignScheme, [NodeId; 4])]> = Rc::from(item_handles);
    let prev_open: Cell<bool> = Cell::new(false);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = EuvOverlayStack::bind_signal(
            open_sig,
            SCHEME_DROPDOWN_OVERLAY_NAME,
            SCHEME_DROPDOWN_Z_INDEX,
        );
        let _: Effect = Effect::new(move || {
            let is_open: bool = open_sig.get();
            let was_open: bool = prev_open.replace(is_open);
            let box_size: Size = vp_sig.get();
            let safe: SafeAreaInsets = safe_sig.get();
            let vp_w: f32 = box_size.get_width().max(320.0);
            let vp_h: f32 = box_size.get_height().max(320.0);
            let margin: f32 = SCHEME_DROPDOWN_EDGE_MARGIN;
            let safe_l: f32 = safe.get_left().max(0.0);
            let safe_r: f32 = safe.get_right().max(0.0);
            let safe_t: f32 = safe.get_top().max(0.0);
            let safe_b: f32 = safe.get_bottom().max(0.0);
            let menu_w: f32 =
                SCHEME_DROPDOWN_WIDTH.min((vp_w - safe_l - safe_r - margin * 2.0).max(160.0));
            let anchor_opt: Option<Rect> = sc_pos.with_read(
                |tree: &SceneTree| {
                    for &tid in triggers.iter() {
                        if tree.is_node_visible(tid)
                            && let Some(red_val) = tree.node_screen_bounds(tid)
                            && red_val.get_width() > 4.0
                            && red_val.get_height() > 4.0
                        {
                            return Some(red_val);
                        }
                    }
                    None
                },
                None,
            );
            let (raw_left, raw_top): (f32, f32) = match anchor_opt {
                Some(radius_val) => (
                    radius_val.get_x() + radius_val.get_width() - menu_w,
                    radius_val.get_y() + radius_val.get_height() + 6.0,
                ),
                None => (
                    vp_w - safe_r - menu_w - margin,
                    SHELL_DESKTOP_HEADER_HEIGHT + safe_t + 6.0,
                ),
            };
            let min_left: f32 = safe_l + margin;
            let max_left: f32 = (vp_w - safe_r - menu_w - margin).max(min_left);
            let left: f32 = raw_left.clamp(min_left, max_left);
            let min_top: f32 = safe_t + margin;
            let top_clamped: f32 = raw_top.max(min_top);
            let avail_h: f32 = (vp_h - safe_b - top_clamped - margin).max(120.0);
            let max_h: f32 = SCHEME_DROPDOWN_MAX_HEIGHT.min(avail_h).max(120.0);
            let max_top: f32 = (vp_h - safe_b - max_h - margin).max(min_top);
            let top: f32 = top_clamped.min(max_top);
            let inner_max_h: f32 = (max_h - CONTROL_INSET * 2.0).max(96.0);
            if !is_open {
                let _: bool = hovered_idx.set_if_changed(None);
            }
            sc_pos.mutate(move |tree: &mut SceneTree| {
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                if let Some(item_count) = tree.get_node_mut(scroll_list) {
                    item_count
                        .get_mut_style()
                        .get_mut_layout()
                        .set_max_height(Length::Number(inner_max_h));
                    tree.mark_dirty(scroll_list, dirty_all);
                }
                if let Some(node_entry) = tree.get_node_mut(card) {
                    let lay: &mut LayoutStyle = node_entry.get_mut_style().get_mut_layout();
                    lay.set_left(Some(left))
                        .set_top(Some(top))
                        .set_width(Length::Number(menu_w));
                    tree.mark_dirty(card, dirty_all);
                }
                if !is_open {
                    tree.clear_subtree_hover(portal);
                    if was_open {
                        ThemeTokens::cancel_transition(tree, card);
                    }
                }
                if let Some(normal_vec) = tree.get_node_mut(portal) {
                    let computed_style: &mut Style = normal_vec.get_mut_style();
                    computed_style.get_mut_layout().set_display(if is_open {
                        Display::Flex
                    } else {
                        Display::None
                    });
                    computed_style
                        .get_mut_paint()
                        .set_pointer_events(if is_open {
                            PointerEvents::Auto
                        } else {
                            PointerEvents::None
                        });
                    tree.mark_dirty(portal, dirty_all);
                }
                if is_open && !was_open {
                    ThemeTokens::start_dropdown_enter_transition(tree, card);
                }
            });
        });
        Effect::new(move || {
            let cur_scheme: DesignScheme = scheme_sig.get();
            let cur_mode: ThemeMode = mode_sig.get();
            let hov: Option<usize> = hovered_idx.get();
            let tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let lp: ThemePalette = tok.get_palette();
            let lg: ThemeGeometry = tok.get_geometry();
            let cs: SurfaceColors = lp.surface(SurfaceRole::Card);
            let ps: SurfaceColors = lp.surface(SurfaceRole::Primary);
            let handles_ref: Rc<[(DesignScheme, [NodeId; 4])]> = Rc::clone(&shared_handles);
            sc_paint.mutate(move |tree: &mut SceneTree| {
                if let Some(total_len) = tree.get_node_mut(card) {
                    total_len
                        .get_mut_style()
                        .get_mut_paint()
                        .set_background(Some(cs.get_bg()))
                        .set_border(Border::new(lg.get_border_width(), cs.get_border()))
                        .set_shadow(None);
                    tree.mark_dirty(card, DIRTY_PAINT);
                }
                for (idx, &(sc_item, [rid, did, tid, cid])) in handles_ref.iter().enumerate() {
                    let is_sel: bool = sc_item == cur_scheme;
                    let is_hov: bool = hov == Some(idx);
                    let opt_surface: SurfaceColors =
                        lp.interaction_colors(InteractionRole::OptionItem, is_sel, is_hov, false);
                    let bg: Color = opt_surface.get_bg();
                    let fg: Color = opt_surface.get_fg();
                    let sw_col: Color = ThemeTokens::resolve(sc_item, cur_mode)
                        .get_palette()
                        .get_primary();
                    let sw_border: Color = if is_sel {
                        ps.get_fg().with_alpha(160)
                    } else {
                        lp.get_border()
                    };
                    if let Some(item_count_primary) = tree.get_node_mut(rid) {
                        item_count_primary
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(bg));
                        if let Some(a11y) = item_count_primary.get_mut_a11y().as_mut() {
                            let _: &mut A11yProps = a11y.set_checked(Some(is_sel));
                        }
                        tree.mark_dirty(rid, DIRTY_PAINT);
                    }
                    if let Some(item_count_secondary) = tree.get_node_mut(did) {
                        item_count_secondary
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(sw_col))
                            .set_border(Border::new(lg.get_border_width(), sw_border));
                        tree.mark_dirty(did, DIRTY_PAINT);
                    }
                    if let Some(item_count_next) = tree.get_node_mut(tid) {
                        item_count_next
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(fg)
                            .set_weight(if is_sel {
                                FontWeight::SemiBold
                            } else {
                                FontWeight::Normal
                            });
                        tree.mark_dirty(tid, DIRTY_PAINT);
                    }
                    tree.mark_dirty(cid, DIRTY_PAINT);
                }
            });
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(portal, scope);
        },
        (),
    );
    portal
}

/// Resolves the live reactive `Style` for a square topbar icon button with hover-invariant border and foreground.
///
/// # Arguments
///
/// - `ThemeTokens` - Fallback base theme tokens.
/// - `Signal<bool>` - Reactive pointer hover state signal.
/// - `Signal<bool>` - Reactive pointer press state signal.
/// - `bool` - Whether hover mutates the resting button background fill.
///
/// # Returns
///
/// - `Style` - Resolved button style with resting background recess and hover/press surface tint.
fn resolve_topbar_icon_btn_style(
    tokens: ThemeTokens,
    hov_sig: Signal<bool>,
    press_sig: Signal<bool>,
    allow_hover_bg: bool,
) -> Style {
    let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
    let live_p: ThemePalette = live_tok.get_palette();
    let live_g: ThemeGeometry = live_tok.get_geometry();
    let is_hov: bool = allow_hover_bg && hov_sig.get();
    let is_press: bool = allow_hover_bg && press_sig.get();
    let surface: SurfaceColors =
        live_p.interaction_colors(InteractionRole::OutlineSurface, false, is_hov, is_press);
    let btn_bg: Color = if is_hov || is_press {
        surface.get_bg()
    } else {
        live_p.get_background()
    };
    style! {
        Flex::Direction(FlexDirection::Row)
        Width::Size(Length::Number(TOPBAR_CONTROL_SIZE))
        Height::Size(Length::Number(TOPBAR_CONTROL_SIZE))
        Flex::Shrink(FlexFactor::None)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Background(btn_bg)
        Paint::Border(Border::new(live_g.get_border_width(), surface.get_border()))
        Paint::Radius(Length::Number(live_g.get_radius_md()))
        Interact::Cursor(CursorIcon::Pointer)
    }
    .disable_auto_interactive_tint(!allow_hover_bg)
}

/// Mounts one uniform topbar action cluster (command palette, 17-scheme Palette dropdown trigger, Light/Dark toggle, Settings gear) whose square icon buttons share the shell control-line height and `radius_md`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `Signal<bool>` - Controlled scheme dropdown visibility signal.
/// - `ThemeTokens` - Active design tokens at mount time.
/// - `bool` - Whether to include the settings navigation button.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted action row handle and Palette trigger button handle.
pub(crate) fn mount_topbar_actions(
    state: &ShowcaseState,
    scheme_menu_open: Signal<bool>,
    tokens: ThemeTokens,
    include_settings: bool,
) -> (NodeId, NodeId) {
    let cmd_open: Signal<bool> = state.get_cmd_palette_open();
    let st_mode: ShowcaseState = state.clone();
    let route_sig: Signal<String> = state.get_route();
    let search_hov: Signal<bool> = Signal::new(false);
    let search_press: Signal<bool> = Signal::new(false);
    let palette_hov: Signal<bool> = Signal::new(false);
    let palette_press: Signal<bool> = Signal::new(false);
    let mode_hov: Signal<bool> = Signal::new(false);
    let mode_press: Signal<bool> = Signal::new(false);
    let settings_hov: Signal<bool> = Signal::new(false);
    let settings_press: Signal<bool> = Signal::new(false);
    let allow_hover_bg: bool = Context::current().get_platform().is_mobile_or_tablet();
    let search_btn_style = move || -> Style {
        let style_val: Style =
            resolve_topbar_icon_btn_style(tokens, search_hov, search_press, allow_hover_bg);
        style_val
    };
    let palette_btn_style = move || -> Style {
        let style_val: Style =
            resolve_topbar_icon_btn_style(tokens, palette_hov, palette_press, allow_hover_bg);
        style_val
    };
    let mode_btn_style = move || -> Style {
        let style_val: Style =
            resolve_topbar_icon_btn_style(tokens, mode_hov, mode_press, allow_hover_bg);
        style_val
    };
    let settings_btn_style = move || -> Style {
        let style_val: Style =
            resolve_topbar_icon_btn_style(tokens, settings_hov, settings_press, allow_hover_bg);
        style_val
    };
    let on_search_enter = move |_: &Event| {
        let _: bool = search_hov.set_if_changed(true);
    };
    let on_search_leave = move |_: &Event| {
        let _: bool = search_hov.set_if_changed(false);
        let _: bool = search_press.set_if_changed(false);
    };
    let on_search_down = move |_: &Event| {
        let _: bool = search_press.set_if_changed(true);
    };
    let on_search_up = move |_: &Event| {
        let _: bool = search_press.set_if_changed(false);
    };
    let on_palette_enter = move |_: &Event| {
        let _: bool = palette_hov.set_if_changed(true);
    };
    let on_palette_leave = move |_: &Event| {
        let _: bool = palette_hov.set_if_changed(false);
        let _: bool = palette_press.set_if_changed(false);
    };
    let on_palette_down = move |_: &Event| {
        let _: bool = palette_press.set_if_changed(true);
    };
    let on_palette_up = move |_: &Event| {
        let _: bool = palette_press.set_if_changed(false);
    };
    let on_mode_enter = move |_: &Event| {
        let _: bool = mode_hov.set_if_changed(true);
    };
    let on_mode_leave = move |_: &Event| {
        let _: bool = mode_hov.set_if_changed(false);
        let _: bool = mode_press.set_if_changed(false);
    };
    let on_mode_down = move |_: &Event| {
        let _: bool = mode_press.set_if_changed(true);
    };
    let on_mode_up = move |_: &Event| {
        let _: bool = mode_press.set_if_changed(false);
    };
    let on_settings_enter = move |_: &Event| {
        let _: bool = settings_hov.set_if_changed(true);
    };
    let on_settings_leave = move |_: &Event| {
        let _: bool = settings_hov.set_if_changed(false);
        let _: bool = settings_press.set_if_changed(false);
    };
    let on_settings_down = move |_: &Event| {
        let _: bool = settings_press.set_if_changed(true);
    };
    let on_settings_up = move |_: &Event| {
        let _: bool = settings_press.set_if_changed(false);
    };
    let paint_search = move |bounds: Rect, display_list: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_topbar_search_icon(bounds, display_list, live_p.get_foreground());
    };
    let paint_palette = move |bounds: Rect, draw_commands: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_topbar_palette_icon(
            bounds,
            draw_commands,
            live_p.get_foreground(),
            live_p.get_primary(),
        );
    };
    let paint_mode = move |bounds: Rect, command_list: &mut DisplayList| {
        let live_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
        let fg: Color = live_tok.get_palette().get_foreground();
        match live_tok.get_mode() {
            ThemeMode::Dark => draw_theme_sun_icon(bounds, command_list, fg),
            ThemeMode::Light => draw_theme_moon_icon(bounds, command_list, fg),
        }
    };
    let paint_settings = move |bounds: Rect, display_list_primary: &mut DisplayList| {
        let live_p: ThemePalette = UiThemeState::live_tokens_untracked(tokens).get_palette();
        draw_gear_icon(bounds, display_list_primary, live_p.get_foreground());
    };
    let on_open_cmd = move |_: &Event| {
        let _: bool = scheme_menu_open.set_if_changed(false);
        let _: bool = cmd_open.set_if_changed(true);
    };
    let on_toggle_scheme = move |_: &Event| {
        let _: bool = scheme_menu_open.set(!scheme_menu_open.get_untracked());
    };
    let on_toggle_mode = move |_: &Event| {
        st_mode.toggle_theme_mode();
    };
    let on_open_settings = move |_: &Event| {
        let _: bool = scheme_menu_open.set_if_changed(false);
        let _: bool = route_sig.set_if_changed(ROUTE_SETTINGS.to_string());
        EuvFullscreenContext::request_shell_chrome_reveal();
    };
    let mut search_btn: NodeId = NodeId::default();
    let mut search_icon_canvas: NodeId = NodeId::default();
    let mut palette_btn: NodeId = NodeId::default();
    let mut palette_icon_canvas: NodeId = NodeId::default();
    let mut mode_btn: NodeId = NodeId::default();
    let mut mode_icon_canvas: NodeId = NodeId::default();
    let row_style: Style = style! {
        Space::Gap(Length::Number(SPACE_XS))
        Flex::AlignItems(AlignItems::Center)
    };
    let canvas_style: Style = style! {
        Width::Size(Length::Number(TOPBAR_ICON_SIZE))
        Height::Size(Length::Number(TOPBAR_ICON_SIZE))
    };
    let mut settings_pair: Option<(NodeId, NodeId)> = None;
    let mut extra_action_nodes: Vec<NodeId> = Vec::new();
    let update_snap_sig: Signal<ReleaseUpdateSnapshot> = state.get_release_update_snapshot();
    let on_open_update_settings = move |_: &Event| {
        let _: bool = scheme_menu_open.set_if_changed(false);
        let _: bool = route_sig.set_if_changed(ROUTE_SETTINGS.to_string());
        EuvFullscreenContext::request_shell_chrome_reveal();
    };
    let update_pill_style = move || -> Style {
        let snap: ReleaseUpdateSnapshot = update_snap_sig.get();
        let active: bool = matches!(
            snap.get_phase(),
            ReleaseUpdatePhase::Downloading | ReleaseUpdatePhase::Verifying
        ) || snap.get_full_app_wasm_active();
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live_tok.get_palette();
        style! {
            Layout::Display(if active { Display::Flex } else { Display::None })
            Width::Size(Length::FitContent)
            Height::Size(Length::Number(28.0))
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(pal.get_primary())
            Interact::Cursor(CursorIcon::Pointer)
        }
        .disable_auto_interactive_tint(!allow_hover_bg)
    };
    let update_pill_text_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(live_tok.get_palette().get_primary_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let update_pill_text = move || -> String {
        let snap: ReleaseUpdateSnapshot = update_snap_sig.get();
        if snap.get_phase() == ReleaseUpdatePhase::Verifying {
            TOPBAR_UPDATE_VERIFYING.to_string()
        } else if snap.get_phase() == ReleaseUpdatePhase::Downloading {
            if let Some(pct) = snap.progress_percent() {
                format!("{pct}%")
            } else {
                TOPBAR_UPDATE_DOWNLOADING.to_string()
            }
        } else if snap.get_full_app_wasm_active() {
            let eff: &str = snap.effective_version().trim_start_matches('v');
            format!("v{eff} {TOPBAR_HOT_UPDATE_SUFFIX}")
        } else {
            TOPBAR_UPDATE_DOWNLOADING.to_string()
        }
    };
    let update_pill: NodeId = view! {
        row {
            bind_style: update_pill_style
            role: A11yRole::Button
            a11y_label: BTN_UPDATE_PROGRESS_A11Y.to_string()
            on_click: on_open_update_settings
            text {
                bind_style: update_pill_text_style
                { update_pill_text }
            }
        }
    };
    if include_settings {
        let mut settings_icon_canvas: NodeId = NodeId::default();
        let settings_btn: NodeId = view! {
            row {
                bind_style: settings_btn_style
                role: A11yRole::Button
                a11y_label: BTN_SETTINGS_A11Y.to_string()
                on_pointer_enter: on_settings_enter
                on_pointer_leave: on_settings_leave
                on_pointer_down: on_settings_down
                on_pointer_up: on_settings_up
                on_click: on_open_settings
                canvas {
                    node_ref: settings_icon_canvas
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_settings
                }
            }
        };
        settings_pair = Some((settings_btn, settings_icon_canvas));
        extra_action_nodes.push(settings_btn);
    }
    let cluster: NodeId = view! {
        row {
            style: row_style
            { update_pill }
            row {
                node_ref: search_btn
                bind_style: search_btn_style
                role: A11yRole::Button
                a11y_label: BTN_SEARCH_A11Y.to_string()
                on_pointer_enter: on_search_enter
                on_pointer_leave: on_search_leave
                on_pointer_down: on_search_down
                on_pointer_up: on_search_up
                on_click: on_open_cmd
                canvas {
                    node_ref: search_icon_canvas
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_search
                }
            }
            row {
                node_ref: palette_btn
                bind_style: palette_btn_style
                role: A11yRole::Button
                a11y_label: BTN_SCHEME_A11Y.to_string()
                on_pointer_enter: on_palette_enter
                on_pointer_leave: on_palette_leave
                on_pointer_down: on_palette_down
                on_pointer_up: on_palette_up
                on_click: on_toggle_scheme
                canvas {
                    node_ref: palette_icon_canvas
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_palette
                }
            }
            row {
                node_ref: mode_btn
                bind_style: mode_btn_style
                role: A11yRole::Button
                a11y_label: BTN_MODE_A11Y.to_string()
                on_pointer_enter: on_mode_enter
                on_pointer_leave: on_mode_leave
                on_pointer_down: on_mode_down
                on_pointer_up: on_mode_up
                on_click: on_toggle_mode
                canvas {
                    node_ref: mode_icon_canvas
                    style: canvas_style
                    caching: CanvasCaching::RetainedStatic
                    painter: paint_mode
                }
            }
            ..extra_action_nodes
        }
    };
    let mut owned_nodes: Vec<NodeId> = vec![
        update_pill,
        search_btn,
        search_icon_canvas,
        palette_btn,
        palette_icon_canvas,
        mode_btn,
        mode_icon_canvas,
    ];
    let mut icon_canvases: Vec<NodeId> =
        vec![search_icon_canvas, palette_icon_canvas, mode_icon_canvas];
    if let Some((settings_btn, settings_icon_canvas)) = settings_pair {
        owned_nodes.push(settings_btn);
        owned_nodes.push(settings_icon_canvas);
        icon_canvases.push(settings_icon_canvas);
    }
    let init_tok: ThemeTokens = UiThemeState::live_tokens_untracked(tokens);
    let prev_tok: Cell<ThemeTokens> = Cell::new(init_tok);
    let ctx: Context = Context::current();
    let sc_icons: SceneHandle = ctx.get_scene().clone();
    let shared_canvases: Rc<[NodeId]> = Rc::from(icon_canvases);
    let (icon_theme_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
            let old_tok: ThemeTokens = prev_tok.replace(live_tok);
            if old_tok.key() == live_tok.key() {
                return;
            }
            let mode_changed: bool = old_tok.get_mode() != live_tok.get_mode();
            let scheme_changed: bool = old_tok.get_scheme() != live_tok.get_scheme();
            let canvases_ref: Rc<[NodeId]> = Rc::clone(&shared_canvases);
            sc_icons.mutate(move |tree: &mut SceneTree| {
                for &cid in canvases_ref.iter() {
                    tree.mark_dirty(cid, DIRTY_PAINT);
                }
                if mode_changed {
                    ThemeTokens::start_icon_transition(tree, mode_icon_canvas);
                }
                if scheme_changed {
                    ThemeTokens::start_icon_transition(tree, palette_icon_canvas);
                }
            });
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(cluster, icon_theme_scope);
        },
        (),
    );
    (cluster, palette_btn)
}
