use super::*;

/// Mounts the 2D physics & sprite engine studio with a wide arena viewport beside the simulation and arcade-control rail.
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
    let host_btn: GameEngineHost = host.clone();
    let host_wave: GameEngineHost = host.clone();
    let viewport: NodeId = host.mount_viewport(style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
    });
    let vp_sig: Signal<Size> = use_viewport_size();
    let vp_frame_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let height_val: f32 = adaptive_viewport_height(vp_sig.get().get_height());
        style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            Height(Length::Px(height_val))
            Overflow::Hidden
            Border::new(live.get_geometry().get_border_width(), live.get_palette().get_border())
            Radius(live.get_geometry().get_radius_md())
        }
    };
    let viewport_frame: NodeId = view! {
        column {
            bind_style: vp_frame_style
            { viewport }
        }
    };
    let fs_2d_open: Signal<bool> = Signal::new(false);
    let fs_2d_portal: NodeId =
        mount_game_fullscreen_portal(fs_2d_open, &host, viewport, None, GAME_CARD_TITLE, tokens);
    let on_step_physics = move |_: &UiEvent| {
        let _: u32 = host_btn.step(0.051);
    };
    let on_spawn_wave = move |_: &UiEvent| {
        host_wave.ingest_event(&WindowEvent::KeyDown(
            WindowId::new(1),
            KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
        ));
        let _: u32 = host_wave.step(1.0 / 60.0);
        host_wave.ingest_event(&WindowEvent::KeyUp(
            WindowId::new(1),
            KeyEvent::new(KeyCode::Character('r'), Modifiers::default(), false),
        ));
    };
    let on_open_fs = move |_: &UiEvent| {
        let _: bool = fs_2d_open.set_if_changed(true);
    };
    let hint_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let ctrl_left: NodeId =
        mount_game_control_button(BTN_GAME_LEFT, &host, KeyCode::ArrowLeft, tokens);
    let ctrl_up: NodeId = mount_game_control_button(BTN_GAME_UP, &host, KeyCode::ArrowUp, tokens);
    let ctrl_down: NodeId =
        mount_game_control_button(BTN_GAME_DOWN, &host, KeyCode::ArrowDown, tokens);
    let ctrl_right: NodeId =
        mount_game_control_button(BTN_GAME_RIGHT, &host, KeyCode::ArrowRight, tokens);
    let ctrl_dash: NodeId =
        mount_game_control_button(BTN_GAME_DASH, &host, KeyCode::Character('e'), tokens);
    let arena_card: NodeId = view! {
        EuvCard {
            title: GAME_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: GAME_CARD_SUB
            { viewport_frame }
            text {
                bind_style: hint_style
                { GAME_HUD_CONTROLS_HINT }
            }
        }
    };
    let sim_card: NodeId = view! {
        EuvCard {
            title: GAME_SIM_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: GAME_SIM_CARD_SUB
            EuvActionRow {
                EuvButton {
                    label: BTN_STEP_PHYSICS.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_step_physics
                }
                EuvButton {
                    label: BTN_SPAWN_WAVE.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_spawn_wave
                }
                EuvButton {
                    label: BTN_GAME_FULLSCREEN.to_string()
                    tokens: tokens
                    small()
                    on_click: on_open_fs
                }
            }
        }
    };
    let input_card: NodeId = view! {
        EuvCard {
            title: GAME_INPUT_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: GAME_INPUT_CARD_SUB
            EuvActionRow {
                { ctrl_left }
                { ctrl_up }
                { ctrl_down }
                { ctrl_right }
                { ctrl_dash }
            }
        }
    };
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let rail: NodeId = view! {
        column {
            style: column_style
            { sim_card }
            { input_card }
        }
    };
    let studio: NodeId = mount_studio_layout(arena_card, rail);
    view! {
        EuvPage {
            title: GAME_TITLE.to_string()
            subtitle: GAME_SUBTITLE.to_string()
            tokens: tokens
            { studio }
            { fs_2d_portal }
        }
    }
}

/// Mounts a reusable fullscreen portal overlay hosting any 2D/3D `GameEngineHost` with safe exit, Back support, and touch controls.
///
/// # Arguments
///
/// - `Signal<bool>` - Fullscreen visibility toggle signal.
/// - `&GameEngineHost` - Target game engine host.
/// - `NodeId` - Embedded inline viewport hidden while fullscreen is active to avoid redundant rendering.
/// - `Option<Signal<u8>>` - Optional 3D camera mode signal for fullscreen camera toggling.
/// - `&str` - Title shown in the fullscreen HUD bar.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted fullscreen portal handle.
pub(crate) fn mount_game_fullscreen_portal(
    open: Signal<bool>,
    host: &GameEngineHost,
    inline_viewport: NodeId,
    cam_mode_opt: Option<Signal<u8>>,
    title: &str,
    tokens: ThemeTokens,
) -> NodeId {
    let ctx: Context = current_context();
    bind_fullscreen_context(&ctx);
    let fs_viewport: NodeId = host.mount_viewport(style! {
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinHeight(Length::Px(0.0))
        Width(Length::Percent(100.0))
        Overflow::Hidden
        StopScrollPropagation(true)
        StopEventPropagation(true)
    });
    let ctrl_left: NodeId =
        mount_game_control_button(FS_CTRL_LEFT, host, KeyCode::ArrowLeft, tokens);
    let ctrl_up: NodeId = mount_game_control_button(
        if cam_mode_opt.is_some() {
            FS_CTRL_DRIVE
        } else {
            FS_CTRL_UP
        },
        host,
        KeyCode::ArrowUp,
        tokens,
    );
    let ctrl_down: NodeId = mount_game_control_button(
        if cam_mode_opt.is_some() {
            FS_CTRL_REVERSE
        } else {
            FS_CTRL_DOWN
        },
        host,
        KeyCode::ArrowDown,
        tokens,
    );
    let ctrl_right: NodeId =
        mount_game_control_button(FS_CTRL_RIGHT, host, KeyCode::ArrowRight, tokens);
    let extra_ctrl: NodeId = if let Some(cam_sig) = cam_mode_opt {
        let on_cam = move |_: &UiEvent| {
            let next: u8 = (cam_sig.get_untracked() + 1) % 4;
            let _: bool = cam_sig.set_if_changed(next);
        };
        view! {
            EuvButton {
                label: FS_CTRL_CAMERA.to_string()
                tokens: tokens
                outline()
                small()
                on_click: on_cam
            }
        }
    } else {
        mount_game_control_button(FS_CTRL_DASH, host, KeyCode::Character('e'), tokens)
    };
    let on_exit = move |_: &UiEvent| {
        let _: bool = open.set_if_changed(false);
    };
    let init_dark: ThemeTokens =
        ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark);
    let init_dark_p: ThemePalette = init_dark.get_palette();
    let init_dark_g: ThemeGeometry = init_dark.get_geometry();
    let paint_exit_icon = move |bounds: Rect, display_list: &mut DisplayList| {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark);
        draw_euv_icon(
            EuvIconName::Minimize,
            bounds,
            display_list,
            dark_tok.get_palette().get_foreground(),
        );
    };
    let exit_btn_style = move || -> Style {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(use_live_tokens(tokens).get_scheme(), ThemeMode::Dark);
        let dark_p: ThemePalette = dark_tok.get_palette();
        let dark_g: ThemeGeometry = dark_tok.get_geometry();
        style! {
            FlexDirection::Row
            Width(Length::Px(FS_EXIT_BTN_SIZE))
            Height(Length::Px(FS_EXIT_BTN_SIZE))
            JustifyContent::Center
            AlignItems::Center
            Radius(dark_g.get_radius_md())
            Background(dark_p.get_card())
            Border::new(dark_g.get_border_width(), dark_p.get_border())
            CursorIcon::Pointer
        }
    };
    let title_str: String = title.to_string();
    let mut top_bar_id: NodeId = NodeId::default();
    let mut bottom_bar_id: NodeId = NodeId::default();
    let portal_style: Style = style! {
        FlexDirection::Column
        Display::None
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(Edges::all(0.0))
        Margin(Edges::all(0.0))
        Background(init_dark_p.get_background())
        Border::new(0.0, COLOR_TRANSPARENT)
        Radius(0.0)
        Overflow::Hidden
        PointerEvents::None
        StopScrollPropagation(true)
        StopEventPropagation(true)
        ZIndex(Z_INDEX_FULLSCREEN)
    };
    let row_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(0.0)
        JustifyContent::SpaceBetween
        AlignItems::Center
        Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
        Background(init_dark_p.get_background().with_alpha(236))
    };
    let text_style: Style = style! {
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        FontSize(14.0)
        FontWeight::SemiBold
        TextColor(init_dark_p.get_foreground())
        TextOverflow::Ellipsis
    };
    let canvas_style: Style = style! {
        Width(Length::Px(FS_EXIT_ICON_SIZE))
        Height(Length::Px(FS_EXIT_ICON_SIZE))
    };
    let row_secondary_style: Style = style! {
        Width(Length::Percent(100.0))
        FlexShrink(0.0)
        Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
        Background(init_dark_p.get_background().with_alpha(232))
        Border::new(init_dark_g.get_border_width(), init_dark_p.get_border())
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            row {
                node_ref: top_bar_id
                style: row_style
                text {
                    style: text_style
                    { title_str }
                }
                row {
                    bind_style: exit_btn_style
                    role: A11yRole::Button
                    a11y_label: BTN_EXIT_FULLSCREEN.to_string()
                    on_click: on_exit
                    canvas {
                        caching: CanvasCaching::RetainedStatic
                        style: canvas_style
                        painter: paint_exit_icon
                    }
                }
            }
            { fs_viewport }
            row {
                node_ref: bottom_bar_id
                style: row_secondary_style
                EuvActionRow {
                    { ctrl_left }
                    { ctrl_up }
                    { ctrl_down }
                    { ctrl_right }
                    { extra_ctrl }
                }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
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
            let fs_lay: FullscreenSafeLayout =
                resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
            if is_open != prev_fs.replace(is_open) {
                if is_open {
                    if !fs_acquired.replace(true) {
                        enter_fullscreen();
                    }
                } else if fs_acquired.replace(false) {
                    exit_fullscreen();
                }
            }
            handle.with_write(
                |tree: &mut SceneTree| {
                    tree.cancel_subtree_transitions(portal);
                    if let Some(item_count) = tree.get_node_mut(inline_viewport) {
                        let mut computed_style: Style = item_count.get_style();
                        computed_style.get_mut_layout().set_display(if is_open {
                            Display::None
                        } else {
                            Display::Flex
                        });
                        item_count.set_style(computed_style);
                        tree.mark_dirty(inline_viewport, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(node_entry) = tree.get_node_mut(portal) {
                        let mut element_style: Style = node_entry.get_style();
                        element_style.get_mut_layout().set_display(if is_open {
                            Display::Flex
                        } else {
                            Display::None
                        });
                        element_style
                            .get_mut_paint()
                            .set_pointer_events(if is_open {
                                PointerEvents::Auto
                            } else {
                                PointerEvents::None
                            })
                            .set_opacity(1.0)
                            .set_transform(Transform2D::default());
                        node_entry.set_style(element_style);
                    }
                    if let Some(normal_vec) = tree.get_node_mut(top_bar_id) {
                        let mut resolved_style: Style = normal_vec.get_style();
                        resolved_style
                            .get_mut_layout()
                            .set_padding(fs_lay.get_header_padding());
                        normal_vec.set_style(resolved_style);
                        tree.mark_dirty(top_bar_id, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    if let Some(total_len) = tree.get_node_mut(bottom_bar_id) {
                        let mut node_style: Style = total_len.get_style();
                        node_style
                            .get_mut_layout()
                            .set_padding(fs_lay.get_footer_padding());
                        total_len.set_style(node_style);
                        tree.mark_dirty(bottom_bar_id, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(portal, dirty_l | DIRTY_PAINT);
                },
                (),
            );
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

/// Mounts a press-and-hold cross-platform touch/mouse game control button driving `code` on `host`.
///
/// # Arguments
///
/// - `&str` - Button label.
/// - `&GameEngineHost` - Target game host.
/// - `KeyCode` - Virtual key bound to this button.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted holdable button node.
pub(crate) fn mount_game_control_button(
    label: &str,
    host: &GameEngineHost,
    code: KeyCode,
    tokens: ThemeTokens,
) -> NodeId {
    let host_down: GameEngineHost = host.clone();
    let host_up: GameEngineHost = host.clone();
    let host_click: GameEngineHost = host.clone();
    let on_click = move |_: &UiEvent| {
        pulse_game_key(&host_click, code);
    };
    let node: NodeId = view! {
        EuvButton {
            label: label.to_string()
            tokens: tokens
            outline()
            small()
            on_click: on_click
        }
    };
    let mut ctx: Context = current_context();
    ctx.on_pointer_down(node, move |_: &UiEvent| {
        host_down.press_key(code);
    });
    ctx.on_pointer_up(node, move |_: &UiEvent| {
        host_up.release_key(code);
    });
    node
}

/// Pulses a single directional or action key on `host` for mobile touch/button game controls.
///
/// # Arguments
///
/// - `&GameEngineHost` - Target game engine host.
/// - `KeyCode` - Virtual key code to pulse.
pub(crate) fn pulse_game_key(host: &GameEngineHost, code: KeyCode) {
    host.press_key(code);
    let _: u32 = host.step(0.08);
    host.release_key(code);
}
