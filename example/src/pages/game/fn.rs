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
pub fn mount_game_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_game_host().clone();
    let fs_2d_open: Signal<bool> = state.get_game_fullscreen_open();
    let viewport: NodeId = host.mount_viewport(style! {
        Size::Width(Length::Percent(100.0))
        Size::Height(Length::Percent(100.0))
    });
    let fs_enter_btn: NodeId = mount_game_fullscreen_enter_button(fs_2d_open, tokens);
    let vp_sig: Signal<Size> = use_viewport_size();
    let vp_frame_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let height_val: f32 = adaptive_viewport_height(vp_sig.get().get_height());
        style! {
            Flex::Direction(Column)
            Size::Width(Length::Percent(100.0))
            Size::Height(Length::Number(height_val))
            Layout::Overflow(Hidden)
            Paint::Border(Border::new(live.get_geometry().get_border_width(), live.get_palette().get_border()))
            Paint::Radius(live.get_geometry().get_radius_md())
        }
    };
    let viewport_frame: NodeId = view! {
        column {
            bind_style: vp_frame_style
            { viewport }
            { fs_enter_btn }
        }
    };
    let fs_2d_portal: NodeId = mount_game_fullscreen_portal(fs_2d_open, &host, viewport, tokens);
    let audio_bar: NodeId =
        mount_game_audio_controls_row(state, viewport, ROUTE_GAME, GAME_HUD_CONTROLS_HINT, tokens);
    let card_col_style: Style = style! {
        Size::Width(Length::Percent(100.0))
        Space::Gap(SPACE_SM)
    };
    let arena_card: NodeId = view! {
        EuvCard {
            title: GAME_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: GAME_CARD_SUB
            column {
                style: card_col_style
                { viewport_frame }
                { audio_bar }
            }
        }
    };
    view! {
        EuvPage {
            title: GAME_TITLE.to_string()
            subtitle: GAME_SUBTITLE.to_string()
            tokens: tokens
            { arena_card }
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
        Layout::Position(Absolute)
        Space::Inset(Inset::new(Some(SPACE_SM), Some(SPACE_SM), None, None))
        Layout::ZIndex(2)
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
///
/// # Returns
///
/// - `NodeId` - Mounted fullscreen portal handle.
pub(crate) fn mount_game_fullscreen_portal(
    open: Signal<bool>,
    host: &GameEngineHost,
    inline_viewport: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = current_context();
    bind_fullscreen_context(&ctx);
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let fs_viewport: NodeId = host.mount_viewport(style! {
        Layout::Position(Absolute)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Size::Width(Length::Percent(100.0))
        Size::Height(Length::Percent(100.0))
        Layout::Overflow(Hidden)
        Interact::StopScroll(true)
        Interact::StopEvent(true)
    });
    let init_dark: ThemeTokens =
        ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark);
    let init_dark_p: ThemePalette = init_dark.get_palette();
    let exit_btn: NodeId = EuvFullscreenButton::exit(tokens)
        .fullscreen_sig(open)
        .mount();
    let exit_wrap_style = move || -> Style {
        let (top_inset, right_inset): (f32, f32) =
            resolve_fullscreen_corner_insets(vp_sig.get(), safe_sig.get());
        style! {
            Layout::Position(Absolute)
            Space::Inset(Inset::new(Some(top_inset), Some(right_inset), None, None))
            Layout::ZIndex(2)
        }
    };
    let portal_style: Style = style! {
        Flex::Direction(Column)
        Layout::Display(None)
        Layout::Position(Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Size::Width(Length::Percent(100.0))
        Size::Height(Length::Percent(100.0))
        Space::Padding(Edges::all(0.0))
        Space::Margin(Edges::all(0.0))
        Paint::Background(init_dark_p.get_background())
        Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
        Paint::Radius(0.0)
        Layout::Overflow(Hidden)
        Interact::PointerEvents(None)
        Interact::StopScroll(true)
        Interact::StopEvent(true)
        Layout::ZIndex(Z_INDEX_FULLSCREEN)
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            { fs_viewport }
            view {
                bind_style: exit_wrap_style
                { exit_btn }
            }
        }
    };
    ctx.on_key(portal, move |ui_event: &Event| {
        if matches!(
            ui_event.get_kind(),
            EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
        ) && open.get_untracked()
        {
            let _: bool = open.set_if_changed(false);
        }
    });
    let handle: SceneHandle = ctx.get_scene().clone();
    let ctx_portal: Context = ctx.clone();
    let prev_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        on_cleanup(move || {
            if fs_cleanup.replace(false) {
                exit_fullscreen();
            }
        });
        let _: Effect = EuvOverlayStack::bind_signal(open, FS_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
        Effect::new(move || {
            let is_open: bool = open.get();
            if is_open == prev_fs.replace(is_open) {
                return;
            }
            if is_open {
                if !fs_acquired.replace(true) {
                    enter_fullscreen();
                }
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
                        animate_fullscreen_portal_enter(tree, portal);
                        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        tree.mark_dirty(portal, dirty_layout | DIRTY_PAINT);
                        notify_frame_needed();
                    },
                    (),
                );
            } else {
                if fs_acquired.replace(false) {
                    exit_fullscreen();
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
                animate_fullscreen_portal_exit(&ctx_portal, portal, false);
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(portal, scope);
        },
        (),
    );
    portal
}

/// Mounts a compact game audio controls row with a reactive Sound On/Muted toggle, user-gesture Web Audio unlock, and automatic silence on route leave or app backgrounding.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state owning the shared `GameAudioSession`.
/// - `NodeId` - Active game viewport node whose first pointer/key gesture unlocks Web Audio.
/// - `&'static str` - Route path owning this game page (`/game`, `/game3d`, or `/water`).
/// - `&'static str` - Compact controls hint displayed alongside the mute toggle.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted controls row with attached audio lifecycle cleanup scope.
pub(crate) fn mount_game_audio_controls_row(
    state: &ShowcaseState,
    viewport: NodeId,
    active_route: &'static str,
    controls_hint: &'static str,
    tokens: ThemeTokens,
) -> NodeId {
    let mut ctx: Context = current_context();
    let audio_session: GameAudioSession = state.get_game_audio().clone();
    let muted_sig: Signal<bool> = state.get_game_audio_muted();
    let route_sig: Signal<String> = state.get_route();
    let app_state_sig: Signal<AppState> = ctx.get_app_state();
    let unlock_ptr: GameAudioSession = audio_session.clone();
    ctx.on_pointer_down(viewport, move |_: &Event| {
        unlock_ptr.unlock_from_user_gesture();
    });
    let unlock_key: GameAudioSession = audio_session.clone();
    let mute_key_sig: Signal<bool> = muted_sig;
    ctx.on_key(viewport, move |ui_event: &Event| {
        unlock_key.unlock_from_user_gesture();
        if matches!(
            ui_event.get_kind(),
            EventKind::KeyDown(KeyCode::Character('m') | KeyCode::Character('M'), _)
        ) {
            let next_muted: bool = !mute_key_sig.get_untracked();
            let _: bool = mute_key_sig.set_if_changed(next_muted);
            unlock_key.set_muted(next_muted);
        }
    });
    let audio_toggle: GameAudioSession = audio_session.clone();
    let mute_label = move || -> String {
        if muted_sig.get() {
            GAME_AUDIO_LABEL_MUTED.to_string()
        } else {
            GAME_AUDIO_LABEL_ON.to_string()
        }
    };
    let mute_btn_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let geo: ThemeGeometry = live.get_geometry();
        let surf: SurfaceColors = if muted_sig.get() {
            pal.surface(SurfaceRole::Secondary)
        } else {
            pal.surface(SurfaceRole::Primary)
        };
        style! {
            Flex::Direction(Row)
            Flex::AlignItems(Center)
            Flex::JustifyContent(Center)
            Flex::Shrink(0.0)
            Size::Height(Length::Number(geo.get_control_sm()))
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Paint::Radius(geo.get_radius_sm())
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(geo.get_border_width(), surf.get_border()))
            Interact::Cursor(Pointer)
        }
    };
    let mute_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let pal: ThemePalette = live.get_palette();
        let surf: SurfaceColors = if muted_sig.get() {
            pal.surface(SurfaceRole::Secondary)
        } else {
            pal.surface(SurfaceRole::Primary)
        };
        style! {
            Text::Size(11.5)
            Text::Weight(SemiBold)
            Text::Color(surf.get_fg())
        }
    };
    let on_mute_click = move |_: &Event| {
        audio_toggle.unlock_from_user_gesture();
        let next_muted: bool = !muted_sig.get_untracked();
        let _: bool = muted_sig.set_if_changed(next_muted);
        audio_toggle.set_muted(next_muted);
    };
    let hint_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Flex::Grow(1.0)
            Flex::Shrink(1.0)
            Size::MinWidth(Length::Number(0.0))
            Text::Size(12.0)
            Text::Family(Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
        }
    };
    let row_style: Style = style! {
        Flex::Direction(Row)
        Size::Width(Length::Percent(100.0))
        Flex::AlignItems(Center)
        Space::Gap(SPACE_SM)
    };
    let row_node: NodeId = view! {
        row {
            style: row_style
            text {
                bind_style: hint_style
                { controls_hint }
            }
            view {
                bind_style: mute_btn_style
                role: A11yRole::Group
                a11y_label: GAME_AUDIO_LABEL_ON.to_string()
                on_click: on_mute_click
                text {
                    bind_style: mute_text_style
                    { mute_label }
                }
            }
        }
    };
    let audio_cleanup: GameAudioSession = audio_session.clone();
    let audio_effect: GameAudioSession = audio_session;
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        on_cleanup(move || {
            audio_cleanup.silence_and_pause();
        });
        Effect::new(move || {
            let cur_route: String = route_sig.get();
            let cur_app_state: AppState = app_state_sig.get();
            let is_muted: bool = muted_sig.get();
            audio_effect.set_muted(is_muted);
            if cur_route != active_route || cur_app_state != AppState::Active {
                audio_effect.silence_and_pause();
            } else if !is_muted {
                audio_effect.resume();
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(row_node, scope);
        },
        (),
    );
    row_node
}
