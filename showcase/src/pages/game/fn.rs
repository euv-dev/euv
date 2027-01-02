use super::*;

/// Mounts the 2D physics & sprite engine studio with a full-width interactive arena viewport and a single fullscreen toggle button.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted game engine showcase page node.
pub(crate) fn mount_game_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_game_host().clone();
    let fs_2d_open: Signal<bool> = state.get_game_fullscreen_open();
    let viewport: NodeId = host.mount_viewport(style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    });
    state.record_primary_game_viewport(ROUTE_GAME, viewport);
    bind_node_input_focus_handler(state, viewport, false);
    if state.get_game_playability_stats().get().get_ticks() == 0 {
        state
            .get_game_pointer_state()
            .set(Game2dPointerState::default());
    }
    let fs_enter_btn: NodeId = mount_game_fullscreen_enter_button(fs_2d_open, tokens);
    let vp_sig: Signal<Size> = EuvHooks::use_viewport_size();
    let vp_frame_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let height_val: f32 = adaptive_viewport_height(vp_sig.get().get_height());
        EuvFullscreenButton::game_viewport_frame_style(live, height_val)
    };
    let viewport_frame: NodeId = view! {
        column {
            bind_style: vp_frame_style
            { viewport }
            { fs_enter_btn }
        }
    };
    mount_game_pointer_aim(state, viewport);
    let fs_2d_portal: NodeId =
        mount_game_fullscreen_portal(fs_2d_open, &host, viewport, tokens, state, ROUTE_GAME);
    let audio_bar: NodeId = mount_game_audio_controls_row(
        state,
        viewport_frame,
        ROUTE_GAME,
        GAME_HUD_CONTROLS_HINT,
        tokens,
    );
    let card_col_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let arena_col: NodeId = view! {
        column {
            style: card_col_style
            { viewport_frame }
            { audio_bar }
        }
    };
    view! {
        EuvPage {
            title: GAME_TITLE.to_string()
            subtitle: GAME_SUBTITLE.to_string()
            tokens: tokens
            { arena_col }
            { fs_2d_portal }
        }
    }
}

/// Mounts the single corner icon-only fullscreen entry button overlaid on a game viewport frame, hidden automatically while fullscreen is active.
///
/// # Arguments
///
/// - `Signal<bool>` - Fullscreen visibility toggle signal.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted corner fullscreen entry button node.
pub(crate) fn mount_game_fullscreen_enter_button(
    open: Signal<bool>,
    tokens: ThemeTokens,
) -> NodeId {
    let corner_style: Style = style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(SPACE_SM), Some(SPACE_SM), None, None))
        Layout::ZIndex(ZIndex::Layer(2))
    };
    EuvFullscreenButton::enter(tokens)
        .fullscreen_sig(open)
        .hide_when_fullscreen(open)
        .style(corner_style)
        .mount()
}

/// Mounts a reusable edge-to-edge fullscreen portal overlay hosting any 2D/3D `GameEngineHost` with a single safe-area-aware exit button and Escape/Back dismissal.
///
/// # Arguments
///
/// - `Signal<bool>` - Fullscreen visibility toggle signal.
/// - `&GameEngineHost` - Target game engine host.
/// - `NodeId` - Embedded inline viewport hidden while fullscreen is active to avoid redundant rendering.
/// - `ThemeTokens` - Active design tokens.
/// - `&ShowcaseState` - Shared showcase state owning viewport focus.
/// - `&'static str` - Route path owning the fullscreen portal.
///
/// # Returns
///
/// - `NodeId` - Mounted fullscreen portal handle.
pub(crate) fn mount_game_fullscreen_portal(
    open: Signal<bool>,
    host: &GameEngineHost,
    inline_viewport: NodeId,
    tokens: ThemeTokens,
    state: &ShowcaseState,
    route: &'static str,
) -> NodeId {
    let mut ctx: Context = Context::current();
    EuvFullscreenContext::bind(&ctx);
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let fs_viewport: NodeId = host.mount_viewport(style! {
        Layout::Position(Position::Absolute)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
    });
    bind_node_input_focus_handler(state, fs_viewport, false);
    if route == ROUTE_GAME {
        mount_game_pointer_aim(state, fs_viewport);
    }
    let init_dark: ThemeTokens = ThemeTokens::resolve(
        UiThemeState::live_tokens_untracked(tokens).get_scheme(),
        ThemeMode::Dark,
    );
    let init_dark_p: ThemePalette = init_dark.get_palette();
    let audio_btn: NodeId = mount_game_audio_toggle_button(state, tokens, false);
    let exit_btn: NodeId = EuvFullscreenButton::exit(tokens)
        .fullscreen_sig(open)
        .mount();
    let corner_cluster_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let (top_inset, right_inset): (f32, f32) =
            EuvFullscreenButton::resolve_corner_insets(vp, safe_sig.get());
        let max_w: f32 = (vp.get_width() - right_inset * 2.0).max(0.0);
        style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(top_inset), Some(right_inset), None, None))
            Width::Max(Length::Number(max_w))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
            Layout::ZIndex(ZIndex::Layer(2))
        }
    };
    let portal_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Layout::Display(Display::None)
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(0.0))
        Space::Margin(Edges::all(0.0))
        Paint::Background(init_dark_p.get_background())
        Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
        Paint::Radius(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            { fs_viewport }
            row {
                bind_style: corner_cluster_style
                { audio_btn }
                { exit_btn }
            }
        }
    };
    let fs_audio: GameAudioSession = state.get_game_audio().clone();
    let fs_muted_sig: Signal<bool> = state.get_game_audio_muted();
    ctx.on_key(portal, move |ui_event: &Event| {
        fs_audio.unlock_from_user_gesture();
        match ui_event.get_kind() {
            EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _) if open.get_untracked() => {
                let _: bool = open.set_if_changed(false);
            }
            EventKind::KeyDown(KeyCode::Character('m') | KeyCode::Character('M'), _)
                if open.get_untracked() =>
            {
                let next_muted: bool = !fs_muted_sig.get_untracked();
                let _: bool = fs_muted_sig.set_if_changed(next_muted);
                fs_audio.set_muted(next_muted);
                if !next_muted {
                    fs_audio.resume();
                }
            }
            _ => {}
        }
    });
    let handle: SceneHandle = ctx.get_scene().clone();
    let ctx_portal: Context = ctx.clone();
    let focus_ctx: Context = ctx.clone();
    EuvFullscreenContext::bind(&ctx);
    let prev_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
    let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let in_enter_watch: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
    let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
    let global_fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
    let focus_state: ShowcaseState = state.clone();
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            if fs_cleanup.replace(false) {
                EuvFullscreenContext::exit();
            }
        });
        let _: Effect = EuvOverlayStack::bind_signal(open, FS_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
        let _: Effect = Effect::new(move || {
            let global_active: bool = global_fs_sig.get();
            let ctx_active: bool = ctx_fs_sig.get();
            if !in_enter_watch.get() && open.get_untracked() && (!global_active || !ctx_active) {
                let _: bool = open.set(false);
            }
        });
        Effect::new(move || {
            let is_open: bool = open.get();
            if is_open == prev_fs.replace(is_open) {
                return;
            }
            if is_open {
                handle.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(portal);
                        if let Some(item_count) = tree.get_node_mut(inline_viewport) {
                            let mut computed_style: Style = item_count.get_style();
                            computed_style.get_mut_layout().set_display(Display::None);
                            item_count.set_style(computed_style);
                            tree.mark_dirty(inline_viewport, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(portal) {
                            let mut element_style: Style = node_entry.get_style();
                            element_style.get_mut_layout().set_display(Display::Flex);
                            element_style
                                .get_mut_paint()
                                .set_pointer_events(PointerEvents::Auto);
                            node_entry.set_style(element_style);
                        }
                        EuvFullscreenButton::animate_portal_enter(tree, portal);
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(portal, dirty_layout | DIRTY_PAINT);
                        Context::notify_frame_needed();
                    },
                    (),
                );
                if !fs_acquired.get() {
                    in_enter_guard.set(true);
                    let entered: bool = EuvFullscreenContext::enter_for_portal(&ctx_portal, portal);
                    in_enter_guard.set(false);
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        handle.with_write(
                            |tree: &mut SceneTree| {
                                if let Some(item_count) = tree.get_node_mut(inline_viewport) {
                                    let mut computed_style: Style = item_count.get_style();
                                    computed_style.get_mut_layout().set_display(Display::Flex);
                                    item_count.set_style(computed_style);
                                    tree.mark_dirty(inline_viewport, DIRTY_LAYOUT | DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                        EuvFullscreenButton::animate_portal_exit(&ctx_portal, portal, false);
                        prev_fs.set(false);
                        let _: bool = open.set(false);
                        return;
                    }
                }
                focus_state.record_primary_game_viewport(route, fs_viewport);
                let _: bool =
                    focus_state.focus_primary_game_viewport_with_context(route, &focus_ctx);
            } else {
                if fs_acquired.replace(false) {
                    EuvFullscreenContext::exit();
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(inline_viewport) {
                            let mut computed_style: Style = item_count.get_style();
                            computed_style.get_mut_layout().set_display(Display::Flex);
                            item_count.set_style(computed_style);
                            tree.mark_dirty(inline_viewport, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
                EuvFullscreenButton::animate_portal_exit(&ctx_portal, portal, false);
                focus_state.record_primary_game_viewport(route, inline_viewport);
                let _: bool =
                    focus_state.focus_primary_game_viewport_with_context(route, &focus_ctx);
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[portal]);
            tree.attach_scope(portal, scope);
        },
        (),
    );
    portal
}

/// Mounts the shared theme-consistent `Sound On / Muted` toggle button used in both inline toolbars and fullscreen corner chrome across `/game`, `/game3d`, and `/water`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state owning the shared `GameAudioSession`.
/// - `ThemeTokens` - Active design tokens.
/// - `bool` - Whether to fill the available toolbar width.
///
/// # Returns
///
/// - `NodeId` - Mounted sound toggle button node.
pub(crate) fn mount_game_audio_toggle_button(
    state: &ShowcaseState,
    tokens: ThemeTokens,
    fill_width: bool,
) -> NodeId {
    let audio_toggle: GameAudioSession = state.get_game_audio().clone();
    let muted_sig: Signal<bool> = state.get_game_audio_muted();
    let mute_hovered: Signal<bool> = Signal::new(false);
    let mute_pressed: Signal<bool> = Signal::new(false);
    let mute_label = move || -> String {
        if muted_sig.get() {
            GAME_AUDIO_LABEL_MUTED.to_string()
        } else {
            GAME_AUDIO_LABEL_ON.to_string()
        }
    };
    let mute_btn_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let geo: ThemeGeometry = live.get_geometry();
        let surf: SurfaceColors = pal.interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            mute_hovered.get(),
            mute_pressed.get(),
        );
        let width_len: Length = if fill_width {
            Length::Percent(100.0)
        } else {
            Length::FitContent
        };
        style! {
            Flex::Direction(FlexDirection::Row)
            Width::Size(width_len)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(geo.get_control_sm()))
            Flex::Shrink(FlexFactor::One)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::Center)
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(geo.get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(geo.get_radius_md()))
            Interact::Cursor(CursorIcon::Pointer)
        }
    };
    let mute_text_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let surf: SurfaceColors = pal.interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            mute_hovered.get(),
            mute_pressed.get(),
        );
        style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::Color(surf.get_fg())
        }
    };
    let on_mute_click = move |_: &Event| {
        audio_toggle.unlock_from_user_gesture();
        let next_muted: bool = !muted_sig.get_untracked();
        let _: bool = muted_sig.set_if_changed(next_muted);
        audio_toggle.set_muted(next_muted);
        if !next_muted {
            audio_toggle.resume();
        }
    };
    let on_mute_enter = move |_: &Event| {
        let _: bool = mute_hovered.set_if_changed(true);
    };
    let on_mute_leave = move |_: &Event| {
        let _: bool = mute_hovered.set_if_changed(false);
        let _: bool = mute_pressed.set_if_changed(false);
    };
    let on_mute_down = move |_: &Event| {
        let _: bool = mute_pressed.set_if_changed(true);
    };
    let on_mute_up = move |_: &Event| {
        let _: bool = mute_pressed.set_if_changed(false);
    };
    let mut txt_node: NodeId = NodeId::default();
    let btn_node: NodeId = view! {
        row {
            bind_style: mute_btn_style
            focusable: true
            role: A11yRole::Button
            a11y_label: GAME_AUDIO_LABEL_ON.to_string()
            on_pointer_enter: on_mute_enter
            on_pointer_leave: on_mute_leave
            on_pointer_down: on_mute_down
            on_pointer_up: on_mute_up
            on_click: on_mute_click
            text {
                node_ref: txt_node
                bind_style: mute_text_style
                { mute_label }
            }
        }
    };
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(tree, &[btn_node, txt_node]);
        },
        (),
    );
    btn_node
}

/// Mounts a unified game controls toolbar (left-aligned quick actions + right-aligned Sound On/Muted toggle) above a compact controls hint, with user-gesture Web Audio unlock and automatic silence on route leave or app backgrounding.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state owning the shared `GameAudioSession`.
/// - `NodeId` - Interactive route frame whose first key gesture unlocks Web Audio.
/// - `&'static str` - Route path owning this game page (`/game`, `/game3d`, or `/water`).
/// - `&'static str` - Compact controls hint displayed beneath the action toolbar.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted controls stack with attached audio lifecycle cleanup scope.
pub(crate) fn mount_game_audio_controls_row(
    state: &ShowcaseState,
    interaction_root: NodeId,
    active_route: &'static str,
    controls_hint: &'static str,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = Context::current();
    let audio_session: GameAudioSession = state.get_game_audio().clone();
    let muted_sig: Signal<bool> = state.get_game_audio_muted();
    let route_sig: Signal<String> = state.get_route();
    let app_state_sig: Signal<AppState> = ctx.get_app_state();
    let unlock_key: GameAudioSession = audio_session.clone();
    let mute_key_sig: Signal<bool> = muted_sig;
    ctx.on_key(interaction_root, move |ui_event: &Event| {
        unlock_key.unlock_from_user_gesture();
        if matches!(
            ui_event.get_kind(),
            EventKind::KeyDown(KeyCode::Character('m') | KeyCode::Character('M'), _)
        ) {
            let next_muted: bool = !mute_key_sig.get_untracked();
            let _: bool = mute_key_sig.set_if_changed(next_muted);
            unlock_key.set_muted(next_muted);
            if !next_muted {
                unlock_key.resume();
            }
        }
    });
    let actions: &[GameQuickAction] = match active_route {
        ROUTE_GAME => &[
            GameQuickAction::Fire,
            GameQuickAction::Dash,
            GameQuickAction::Pause,
            GameQuickAction::Reset,
        ],
        ROUTE_GAME_3D => &[
            GameQuickAction::Boost,
            GameQuickAction::Camera,
            GameQuickAction::Vehicle,
        ],
        ROUTE_WATER => &[
            GameQuickAction::TiltLeft,
            GameQuickAction::TiltRight,
            GameQuickAction::Splash,
        ],
        _ => &[],
    };
    let mut toolbar_buttons: Vec<NodeId> =
        mount_game_quick_action_buttons(state, active_route, actions, tokens);
    let mute_btn: NodeId = mount_game_audio_toggle_button(state, tokens, true);
    toolbar_buttons.push(mute_btn);
    let expanded_cols: u16 = toolbar_buttons.len().clamp(2, 5) as u16;
    let toolbar_node: NodeId = EuvResponsiveGrid::new(tokens)
        .cols_compact(2)
        .cols_medium(4)
        .cols_expanded(expanded_cols)
        .gap(SPACE_XS)
        .children(toolbar_buttons)
        .mount();
    let hint_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(18.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let fullscreen_sig: Signal<bool> = match active_route {
        ROUTE_GAME => state.get_game_fullscreen_open(),
        ROUTE_GAME_3D => state.get_engine3d_fullscreen_open(),
        ROUTE_WATER => state.get_water_fullscreen_open(),
        _ => Signal::new(false),
    };
    let controls_col_style = move || -> Style {
        let display: Display = if fullscreen_sig.get() {
            Display::None
        } else {
            Display::Flex
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let controls_node: NodeId = view! {
        column {
            bind_style: controls_col_style
            { toolbar_node }
            text {
                bind_style: hint_style
                { controls_hint }
            }
        }
    };
    let audio_cleanup: GameAudioSession = audio_session.clone();
    let audio_effect: GameAudioSession = audio_session;
    let was_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let cleanup_active: Rc<Cell<bool>> = Rc::clone(&was_active);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        ReactiveRuntime::on_cleanup(move || {
            if cleanup_active.replace(false) {
                audio_cleanup.silence_and_pause();
            }
        });
        Effect::new(move || {
            let cur_route: String = route_sig.get();
            let cur_app_state: AppState = app_state_sig.get();
            let is_muted: bool = muted_sig.get();
            let route_matches: bool = cur_route == active_route;
            let on_any_game_route: bool =
                cur_route == ROUTE_GAME || cur_route == ROUTE_GAME_3D || cur_route == ROUTE_WATER;
            if route_matches && cur_app_state == AppState::Active {
                was_active.set(true);
                audio_effect.set_muted(is_muted);
                if !is_muted {
                    audio_effect.resume();
                }
            } else if cur_app_state != AppState::Active || !on_any_game_route {
                if was_active.replace(false) {
                    audio_effect.silence_and_pause();
                }
            } else {
                was_active.set(false);
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(controls_node, scope);
        },
        (),
    );
    controls_node
}

/// Chains an additional pointer handler after the node's existing handler.
///
/// # Arguments
///
/// - `&SceneHandle` - Scene containing the target node.
/// - `NodeId` - Node whose pointer handler should be extended.
/// - `EventKind` - Pointer event slot to extend.
/// - `EventHandler` - Additional callback invoked after the existing callback.
pub(crate) fn chain_pointer_event_handler(
    scene: &SceneHandle,
    node_id: NodeId,
    kind: EventKind,
    extra: EventHandler,
) {
    let previous: Option<EventHandler> = scene.with_read(
        |tree: &SceneTree| {
            tree.get_node(node_id)
                .and_then(|node: &SceneNode| node.get_handlers().handler_for(&kind))
        },
        None,
    );
    let combined: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        if let Some(handler) = previous.as_ref()
            && let Ok(mut callback) = handler.try_borrow_mut()
        {
            callback(event);
        }
        if let Ok(mut callback) = extra.try_borrow_mut() {
            callback(event);
        }
    }));
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(node_id) {
                match &kind {
                    EventKind::PointerDown(_) => {
                        let _: &mut EventHandlers =
                            node.get_mut_handlers().set_on_pointer_down(Some(combined));
                    }
                    EventKind::PointerMove(_) => {
                        let _: &mut EventHandlers =
                            node.get_mut_handlers().set_on_pointer_move(Some(combined));
                    }
                    EventKind::PointerUp(_) => {
                        let _: &mut EventHandlers =
                            node.get_mut_handlers().set_on_pointer_up(Some(combined));
                    }
                    EventKind::PointerCancel => {
                        let _: &mut EventHandlers = node
                            .get_mut_handlers()
                            .set_on_pointer_cancel(Some(combined));
                    }
                    EventKind::PointerLeave => {
                        let _: &mut EventHandlers =
                            node.get_mut_handlers().set_on_pointer_leave(Some(combined));
                    }
                    _ => {}
                }
            }
        },
        (),
    );
}

/// Binds a node pointer press to the game-route Input focus opt-out state.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning focus opt-out state.
/// - `NodeId` - Input or interactive viewport node to bind.
/// - `bool` - `true` for Input opt-out, `false` for viewport opt-in.
pub(crate) fn bind_node_input_focus_handler(state: &ShowcaseState, node_id: NodeId, opt_out: bool) {
    let already_bound: bool = if let Ok(nodes) = state.get_input_focus_handler_nodes().try_borrow()
    {
        nodes.contains(&node_id)
    } else {
        false
    };
    if already_bound {
        return;
    }
    let scene: SceneHandle = Context::current().get_scene().clone();
    let focus_state: ShowcaseState = state.clone();
    let handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        focus_state.get_input_focus_opt_out().set(opt_out);
    }));
    chain_pointer_event_handler(
        &scene,
        node_id,
        EventKind::PointerDown(Point::default()),
        handler,
    );
    if let Ok(mut nodes) = state.get_input_focus_handler_nodes().try_borrow_mut() {
        nodes.push(node_id);
    }
}

/// Resolves the accessible label for an inline quick action.
///
/// # Arguments
///
/// - `GameQuickAction` - Quick action to label.
///
/// # Returns
///
/// - `&'static str` - Canonical visible and accessible button label.
fn game_quick_action_label(action: GameQuickAction) -> &'static str {
    match action {
        GameQuickAction::Fire => GAME_ACTION_FIRE,
        GameQuickAction::Dash => GAME_ACTION_DASH,
        GameQuickAction::Pause => GAME_ACTION_PAUSE,
        GameQuickAction::Reset => GAME_ACTION_RESET,
        GameQuickAction::Boost => GAME3D_ACTION_BOOST,
        GameQuickAction::Camera => GAME3D_ACTION_CAMERA,
        GameQuickAction::Vehicle => GAME3D_ACTION_VEHICLE,
        GameQuickAction::TiltLeft => WATER_ACTION_TILT_LEFT,
        GameQuickAction::TiltRight => WATER_ACTION_TILT_RIGHT,
        GameQuickAction::Splash => WATER_ACTION_SPLASH,
    }
}

/// Emits a one-frame virtual key press for click-triggered game actions.
///
/// # Arguments
///
/// - `&GameEngineHost` - Game host receiving the virtual key edge.
/// - `KeyCode` - Key to press and release before the next simulation step.
fn pulse_game_key(host: &GameEngineHost, code: KeyCode) {
    host.press_key(code);
    host.release_key(code);
}

/// Applies a route-specific inline quick action or held trigger state.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning the active game host and signals.
/// - `&'static str` - Route receiving the action.
/// - `GameQuickAction` - Action to apply.
/// - `bool` - Whether a holdable control is pressed or released.
fn apply_game_quick_action(
    state: &ShowcaseState,
    route: &'static str,
    action: GameQuickAction,
    pressed: bool,
) {
    match route {
        ROUTE_GAME => match action {
            GameQuickAction::Fire => {
                if pressed {
                    state.get_game_host().press_key(KeyCode::Space);
                } else {
                    state.get_game_host().release_key(KeyCode::Space);
                }
            }
            GameQuickAction::Dash => pulse_game_key(state.get_game_host(), KeyCode::Character('e')),
            GameQuickAction::Pause => {
                pulse_game_key(state.get_game_host(), KeyCode::Character('p'))
            }
            GameQuickAction::Reset => {
                pulse_game_key(state.get_game_host(), KeyCode::Character('r'))
            }
            _ => {}
        },
        ROUTE_GAME_3D => match action {
            GameQuickAction::Boost => {
                let _: bool = state.get_engine3d_touch_boost().set_if_changed(pressed);
            }
            GameQuickAction::Camera => {
                let camera_sig: Signal<u8> = state.get_engine3d_camera_mode();
                let next_mode: u8 = camera_sig.get_untracked().wrapping_add(1) % 4;
                let _: bool = camera_sig.set_if_changed(next_mode);
            }
            GameQuickAction::Vehicle => {
                let vehicle_sig: Signal<usize> = state.get_engine3d_vehicle_idx();
                let next_vehicle: usize = vehicle_sig.get_untracked().wrapping_add(1) % 2;
                let _: bool = vehicle_sig.set_if_changed(next_vehicle);
            }
            _ => {}
        },
        ROUTE_WATER => {
            let next_stats: Option<GyroLiquidStats> =
                if let Ok(guard) = state.get_water_scene_cell().try_borrow() {
                    guard.as_ref().map(|scene: &GyroLiquidGameScene| {
                        match action {
                            GameQuickAction::TiltLeft => {
                                scene.set_sensor_mode(FluidSensorMode::VirtualTilt);
                                scene.rotate_container_by(-PI / 12.0);
                            }
                            GameQuickAction::TiltRight => {
                                scene.set_sensor_mode(FluidSensorMode::VirtualTilt);
                                scene.rotate_container_by(PI / 12.0);
                            }
                            GameQuickAction::Splash => {
                                scene.apply_shake_impulse(0.0, 14.0);
                            }
                            _ => {}
                        }
                        scene.stats()
                    })
                } else {
                    None
                };
            if let Some(stats) = next_stats {
                let _: bool = state.get_water_stats().set_if_changed(stats);
                Context::notify_frame_needed();
            }
        }
        _ => {}
    }
}

/// Builds theme-consistent OutlineSurface quick-action buttons for balanced toolbar distribution.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state receiving action dispatches.
/// - `&'static str` - Route owning the action row.
/// - `&[GameQuickAction]` - Ordered actions to mount.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `Vec<NodeId>` - Mounted quick-action button nodes.
fn mount_game_quick_action_buttons(
    state: &ShowcaseState,
    route: &'static str,
    actions: &[GameQuickAction],
    tokens: ThemeTokens,
) -> Vec<NodeId> {
    actions
        .iter()
        .copied()
        .map(|action: GameQuickAction| {
            let hovered_sig: Signal<bool> = Signal::new(false);
            let pressed_sig: Signal<bool> = Signal::new(false);
            let label: &'static str = game_quick_action_label(action);
            let button_style = move || -> Style {
                let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let palette: ThemePalette = live.get_palette();
                let geometry: ThemeGeometry = live.get_geometry();
                let hovered: bool = hovered_sig.get();
                let pressed: bool = pressed_sig.get();
                let surface: SurfaceColors = palette.interaction_colors(
                    InteractionRole::OutlineSurface,
                    false,
                    hovered,
                    pressed,
                );
                style! {
                    Flex::Direction(FlexDirection::Row)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Height::Size(Length::Number(geometry.get_control_sm()))
                    Flex::Shrink(FlexFactor::One)
                    Flex::AlignItems(AlignItems::Center)
                    Flex::JustifyContent(JustifyContent::Center)
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(surface.get_bg())
                    Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
                    Paint::Radius(Length::Number(geometry.get_radius_md()))
                    Interact::Cursor(CursorIcon::Pointer)
                }
            };
            let text_style = move || -> Style {
                let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
                let palette: ThemePalette = live.get_palette();
                let hovered: bool = hovered_sig.get();
                let pressed: bool = pressed_sig.get();
                let surface: SurfaceColors = palette.interaction_colors(
                    InteractionRole::OutlineSurface,
                    false,
                    hovered,
                    pressed,
                );
                style! {
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Hidden)
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Overflow(TextOverflow::Ellipsis)
                    Text::Color(surface.get_fg())
                }
            };
            let focus_state: ShowcaseState = state.clone();
            let down_state: ShowcaseState = state.clone();
            let up_state: ShowcaseState = state.clone();
            let leave_state: ShowcaseState = state.clone();
            let click_state: ShowcaseState = state.clone();
            let on_enter = move |_: &Event| {
                let _: bool = hovered_sig.set_if_changed(true);
            };
            let on_leave = move |_: &Event| {
                let _: bool = hovered_sig.set_if_changed(false);
                let _: bool = pressed_sig.set_if_changed(false);
                if matches!(action, GameQuickAction::Fire | GameQuickAction::Boost) {
                    apply_game_quick_action(&leave_state, route, action, false);
                }
            };
            let on_down = move |_: &Event| {
                let _: bool = pressed_sig.set_if_changed(true);
                down_state.get_input_focus_opt_out().set(false);
                let _: bool = down_state.focus_primary_game_viewport(route);
                if matches!(action, GameQuickAction::Fire | GameQuickAction::Boost) {
                    apply_game_quick_action(&down_state, route, action, true);
                }
            };
            let on_up = move |_: &Event| {
                let _: bool = pressed_sig.set_if_changed(false);
                if matches!(action, GameQuickAction::Fire | GameQuickAction::Boost) {
                    apply_game_quick_action(&up_state, route, action, false);
                }
            };
            let on_click = move |_: &Event| {
                if !matches!(action, GameQuickAction::Fire | GameQuickAction::Boost) {
                    apply_game_quick_action(&click_state, route, action, true);
                }
            };
            let mut button_node: NodeId = NodeId::default();
            let mounted: NodeId = view! {
                row {
                    node_ref: button_node
                    bind_style: button_style
                    focusable: true
                    role: A11yRole::Button
                    a11y_label: label.to_string()
                    on_pointer_enter: on_enter
                    on_pointer_leave: on_leave
                    on_pointer_down: on_down
                    on_pointer_up: on_up
                    on_click: on_click
                    text {
                        bind_style: text_style
                        { label }
                    }
                }
            };
            let cancel_state: ShowcaseState = state.clone();
            Context::current().on_pointer_cancel(button_node, move |_: &Event| {
                let _: bool = pressed_sig.set_if_changed(false);
                if matches!(action, GameQuickAction::Fire | GameQuickAction::Boost) {
                    apply_game_quick_action(&cancel_state, route, action, false);
                }
                let _: bool = focus_state.focus_primary_game_viewport(route);
            });
            mounted
        })
        .collect()
}

/// Updates viewport-local pointer aim while preserving the last valid in-arena position.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning pointer aim state.
/// - `&SceneHandle` - Scene used to resolve viewport bounds.
/// - `NodeId` - Interactive arena viewport node.
/// - `Point` - Root-logical pointer position.
/// - `bool` - Whether the pointer remains pressed inside the arena.
/// - `bool` - `true` when triggered by a fresh `PointerDown` edge inside the arena.
fn update_game_pointer_aim(
    state: &ShowcaseState,
    scene: &SceneHandle,
    viewport: NodeId,
    point: Point,
    active: bool,
    is_down_edge: bool,
) {
    let bounds: Option<Rect> =
        scene.with_read(|tree: &SceneTree| tree.node_screen_bounds(viewport), None);
    let Some(bounds): Option<Rect> = bounds else {
        return;
    };
    let local: Point = Point::new(
        point.get_x() - bounds.get_x(),
        point.get_y() - bounds.get_y(),
    );
    let inside: bool = local.get_x() >= 0.0
        && local.get_y() >= 0.0
        && local.get_x() <= bounds.get_width()
        && local.get_y() <= bounds.get_height();
    let current: Game2dPointerState = state.get_game_pointer_state().get();
    if inside {
        state.get_game_pointer_state().set(Game2dPointerState {
            position: local,
            active,
            valid: true,
            pending_click: current.get_pending_click() || is_down_edge,
        });
    } else if active && current.get_active() {
        let clamped: Point = Point::new(
            local.get_x().clamp(0.0, bounds.get_width().max(1.0)),
            local.get_y().clamp(0.0, bounds.get_height().max(1.0)),
        );
        state.get_game_pointer_state().set(Game2dPointerState {
            position: clamped,
            active: true,
            valid: true,
            pending_click: current.get_pending_click(),
        });
    } else if current.get_active() {
        let mut next: Game2dPointerState = current;
        next.set_active(false);
        state.get_game_pointer_state().set(next);
    }
}

/// Clears the active pointer press while retaining the last valid aim position.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning pointer aim state.
fn deactivate_game_pointer_aim(state: &ShowcaseState) {
    let current: Game2dPointerState = state.get_game_pointer_state().get();
    if current.get_active() {
        let mut next: Game2dPointerState = current;
        next.set_active(false);
        state.get_game_pointer_state().set(next);
    }
}

/// Attaches pointer click-or-hold firing and drag aiming without replacing host handlers.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning pointer aim state.
/// - `NodeId` - Interactive arena canvas receiving pointer events.
fn mount_game_pointer_aim(state: &ShowcaseState, viewport: NodeId) {
    let scene: SceneHandle = Context::current().get_scene().clone();
    let down_scene: SceneHandle = scene.clone();
    let down_state: ShowcaseState = state.clone();
    let down_handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        if let EventKind::PointerDown(point) = event.get_kind() {
            update_game_pointer_aim(&down_state, &down_scene, viewport, *point, true, true);
        }
    }));
    chain_pointer_event_handler(
        &scene,
        viewport,
        EventKind::PointerDown(Point::default()),
        down_handler,
    );
    let move_scene: SceneHandle = scene.clone();
    let move_state: ShowcaseState = state.clone();
    let move_handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        if !move_state.get_game_pointer_state().get().get_active() {
            return;
        }
        if let EventKind::PointerMove(point) = event.get_kind() {
            update_game_pointer_aim(&move_state, &move_scene, viewport, *point, true, false);
        }
    }));
    chain_pointer_event_handler(
        &scene,
        viewport,
        EventKind::PointerMove(Point::default()),
        move_handler,
    );
    let up_state: ShowcaseState = state.clone();
    let up_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        deactivate_game_pointer_aim(&up_state);
    }));
    chain_pointer_event_handler(
        &scene,
        viewport,
        EventKind::PointerUp(Point::default()),
        up_handler,
    );
    let cancel_state: ShowcaseState = state.clone();
    let cancel_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        deactivate_game_pointer_aim(&cancel_state);
    }));
    chain_pointer_event_handler(&scene, viewport, EventKind::PointerCancel, cancel_handler);
    let leave_state: ShowcaseState = state.clone();
    let leave_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        deactivate_game_pointer_aim(&leave_state);
    }));
    chain_pointer_event_handler(&scene, viewport, EventKind::PointerLeave, leave_handler);
}
