use super::*;

/// Mounts the real-time Gyroscope Liquid Water Studio page with a full-width interactive liquid vessel, single fullscreen toggle button, 6-DOF `use_device_motion()` synchronization, and read-only live telemetry.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/water` showcase page handle.
pub fn mount_water_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_water_host().clone();
    let scene: GyroLiquidGameScene = state.get_or_init_water_scene();
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let fs_open_sig: Signal<bool> = state.get_water_fullscreen_open();
    let motion_sig: Signal<DeviceMotionSample> = use_device_motion();
    scene.bind_device_motion(motion_sig);
    let _: bool = stats_sig.set_if_changed(scene.stats());
    let viewport: NodeId = host.mount_viewport(style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
    });
    #[cfg(target_arch = "wasm32")]
    {
        let mut ctx_perm: Context = current_context();
        let perm_status_sig: Signal<String> = state.get_water_sensor_perm_status();
        let scene_perm: GyroLiquidGameScene = scene.clone();
        let requested_once: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        ctx_perm.on_pointer_down(viewport, move |_: &UiEvent| {
            if requested_once.replace(true) {
                return;
            }
            scene_perm.set_sensor_mode(FluidSensorMode::Auto);
            let granted: bool = request_web_motion_permission();
            let msg: &str = if granted {
                WATER_PERM_WEB_GRANTED
            } else {
                WATER_PERM_WEB_UNAVAILABLE
            };
            let _: bool = perm_status_sig.set_if_changed(msg.to_string());
        });
    }
    let fs_enter_btn: NodeId =
        mount_game_fullscreen_enter_button(BTN_WATER_FULLSCREEN, fs_open_sig, tokens);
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
            { fs_enter_btn }
        }
    };
    let fs_portal: NodeId = mount_water_fullscreen_portal(state, viewport, tokens);
    let main_card: NodeId = mount_water_viewport_card(stats_sig, viewport_frame, tokens);
    let ctx: Context = current_context();
    let sync_scope: Scope = create_water_sync_scope(state, &scene, motion_sig);
    let page: NodeId = view! {
        EuvPage {
            title: WATER_TITLE.to_string()
            subtitle: WATER_SUBTITLE.to_string()
            tokens: tokens
            { main_card }
            { fs_portal }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page, sync_scope);
        },
        (),
    );
    page
}

/// Creates the reactive effect scope syncing live `use_device_motion()`, fill ratio, viscosity preset, and buoyant body toggles directly into `GyroLiquidGameScene`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `&GyroLiquidGameScene` - Shareable liquid physics scene handle.
/// - `Signal<DeviceMotionSample>` - Reactive hardware device motion signal.
///
/// # Returns
///
/// - `Scope` - Ownership scope to attach to the `/water` page root node.
fn create_water_sync_scope(
    state: &ShowcaseState,
    scene: &GyroLiquidGameScene,
    motion_sig: Signal<DeviceMotionSample>,
) -> Scope {
    let host: GameEngineHost = state.get_water_host().clone();
    let fill_pct_sig: Signal<f32> = state.get_water_fill_pct();
    let visc_idx_sig: Signal<usize> = state.get_water_viscosity_idx();
    let buoyant_sig: Signal<bool> = state.get_water_buoyant_enabled();
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let scene_motion: GyroLiquidGameScene = scene.clone();
    let host_motion: GameEngineHost = host.clone();
    let scene_fill: GyroLiquidGameScene = scene.clone();
    let host_fill: GameEngineHost = host.clone();
    let scene_visc: GyroLiquidGameScene = scene.clone();
    let host_visc: GameEngineHost = host.clone();
    let scene_buoy: GyroLiquidGameScene = scene.clone();
    let host_buoy: GameEngineHost = host;
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let sample: DeviceMotionSample = motion_sig.get();
            if sample.get_sensor_active() {
                scene_motion.set_sensor_mode(FluidSensorMode::Auto);
                scene_motion.set_device_motion(None);
                if host_motion.is_paused() {
                    let _: u32 = host_motion.step(WATER_STEP_DT);
                }
                let _: bool = stats_sig.set_if_changed(scene_motion.stats());
            }
        });
        let _: Effect = Effect::new(move || {
            let pct: f32 = fill_pct_sig
                .get()
                .clamp(WATER_FILL_MIN_PCT, WATER_FILL_MAX_PCT);
            let target_ratio: f32 = (pct / 100.0).clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
            if (scene_fill.stats().get_fill_ratio() - target_ratio).abs() > 0.005 {
                scene_fill.set_fill_ratio(target_ratio);
                let _: u32 = host_fill.step(WATER_STEP_DT);
                let _: bool = stats_sig.set_if_changed(scene_fill.stats());
            }
        });
        let prev_visc_idx: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let _: Effect = Effect::new(move || {
            let idx: usize = visc_idx_sig.get();
            let (visc, tension): (f32, f32) = match idx {
                1 => (WATER_VISC_SCALE_OIL, WATER_TENSION_OIL),
                2 => (WATER_VISC_SCALE_HONEY, WATER_TENSION_HONEY),
                _ => (WATER_VISC_SCALE_WATER, WATER_TENSION_WATER),
            };
            scene_visc.set_viscosity(visc);
            scene_visc.set_surface_tension(tension);
            if prev_visc_idx.replace(idx) != idx {
                let _: u32 = host_visc.step(WATER_STEP_DT);
                let _: bool = stats_sig.set_if_changed(scene_visc.stats());
            }
        });
        Effect::new(move || {
            let enabled: bool = buoyant_sig.get();
            let cur_enabled: bool = scene_buoy.stats().get_buoyant_body_count() > 0;
            if cur_enabled != enabled {
                scene_buoy.set_buoyant_bodies_enabled(enabled);
                let _: u32 = host_buoy.step(WATER_STEP_DT);
                let _: bool = stats_sig.set_if_changed(scene_buoy.stats());
            }
        })
    });
    scope
}

/// Mounts the primary full-width interactive liquid vessel card with read-only controls hint and live SI telemetry.
///
/// # Arguments
///
/// - `Signal<GyroLiquidStats>` - Reactive telemetry signal.
/// - `NodeId` - Adaptive-height mounted liquid viewport frame with corner fullscreen toggle.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted main vessel card handle.
fn mount_water_viewport_card(
    stats_sig: Signal<GyroLiquidStats>,
    viewport_frame: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let hint_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let telemetry_text = move || -> String {
        let live_stats: GyroLiquidStats = stats_sig.get();
        let sensor_label: &str = if live_stats.get_sensor_active() {
            WATER_STATUS_HARDWARE_IMU
        } else {
            WATER_STATUS_VIRTUAL_TILT
        };
        format!(
            "{sensor_label} · Tilt {:+.1}° · Gravity ({:+.2}, {:+.2}) m/s² · {} Particles · {} Bubbles · {} Bodies · Sim {:.2}ms · Render {:.2}ms",
            live_stats.get_tilt_angle_deg(),
            live_stats.get_gravity_x(),
            live_stats.get_gravity_y(),
            live_stats.get_particle_count(),
            live_stats.get_bubble_count(),
            live_stats.get_buoyant_body_count(),
            live_stats.get_sim_time_ms(),
            live_stats.get_render_time_ms(),
        )
    };
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
        Overflow::Hidden
    };
    view! {
        EuvCard {
            title: WATER_VESSEL_TITLE.to_string()
            tokens: tokens
            subtitle: WATER_VESSEL_SUB
            column {
                style: column_style
                { viewport_frame }
                text {
                    bind_style: hint_style
                    { WATER_CONTROLS_HINT }
                }
                text {
                    bind_style: hint_style
                    { telemetry_text }
                }
            }
        }
    }
}

/// Mounts the dedicated `Z_INDEX_FULLSCREEN` edge-to-edge liquid vessel portal with SafeArea insets, `EuvOverlayStack` Escape/Back dismissal, and a single top-right Exit Fullscreen button.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `NodeId` - Inline viewport node hidden while fullscreen is active.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted edge-to-edge fullscreen portal handle.
fn mount_water_fullscreen_portal(
    state: &ShowcaseState,
    inline_viewport: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let open: Signal<bool> = state.get_water_fullscreen_open();
    let host: GameEngineHost = state.get_water_host().clone();
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let ctx: Context = current_context();
    bind_fullscreen_context(&ctx);
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let fs_viewport: NodeId = host.mount_viewport(style! {
        Position::Absolute
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Overflow::Hidden
        StopScrollPropagation(true)
        StopEventPropagation(true)
    });
    let on_fs_exit_top = move |_: &UiEvent| {
        let _: bool = open.set_if_changed(false);
    };
    let hud_telemetry = move || -> String {
        let source_val: GyroLiquidStats = stats_sig.get();
        format!(
            "{} · {:+.1}°",
            WATER_FS_TITLE,
            source_val.get_tilt_angle_deg()
        )
    };
    let hud_chip_style = move || -> Style {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(use_live_tokens(tokens).get_scheme(), ThemeMode::Dark);
        let dark_p: ThemePalette = dark_tok.get_palette();
        let dark_g: ThemeGeometry = dark_tok.get_geometry();
        let fs_lay: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
        let hp: Edges = fs_lay.get_header_padding();
        style! {
            Position::Absolute
            Inset(Some(hp.get_top()), None, None, Some(hp.get_left()))
            FlexDirection::Row
            Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Radius(WATER_FS_PILL_RADIUS)
            Background(dark_p.get_card().with_alpha(232))
            Border::new(dark_g.get_border_width(), dark_p.get_border())
            AlignItems::Center
            PointerEvents::None
        }
    };
    let hud_chip_text_style = move || -> Style {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(use_live_tokens(tokens).get_scheme(), ThemeMode::Dark);
        style! {
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(dark_tok.get_palette().get_foreground())
            TextOverflow::Clip
        }
    };
    let exit_hov: Signal<bool> = Signal::new(false);
    let exit_press: Signal<bool> = Signal::new(false);
    let on_exit_enter = move |_: &UiEvent| {
        let _: bool = exit_hov.set_if_changed(true);
    };
    let on_exit_leave = move |_: &UiEvent| {
        let _: bool = exit_hov.set_if_changed(false);
        let _: bool = exit_press.set_if_changed(false);
    };
    let on_exit_down = move |_: &UiEvent| {
        let _: bool = exit_press.set_if_changed(true);
    };
    let on_exit_up = move |_: &UiEvent| {
        let _: bool = exit_press.set_if_changed(false);
    };
    let hud_exit_icon_btn_style = move || -> Style {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(use_live_tokens(tokens).get_scheme(), ThemeMode::Dark);
        let dark_p: ThemePalette = dark_tok.get_palette();
        let dark_g: ThemeGeometry = dark_tok.get_geometry();
        let surface: SurfaceColors = dark_p.interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            exit_hov.get(),
            exit_press.get(),
        );
        let fs_lay: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
        let hp: Edges = fs_lay.get_header_padding();
        style! {
            Position::Absolute
            Inset(Some(hp.get_top()), Some(hp.get_right()), None, None)
            FlexDirection::Row
            Width(Length::Px(FS_EXIT_BTN_SIZE))
            Height(Length::Px(FS_EXIT_BTN_SIZE))
            JustifyContent::Center
            AlignItems::Center
            Radius(WATER_FS_PILL_RADIUS)
            Background(surface.get_bg().with_alpha(232))
            Border::new(dark_g.get_border_width(), surface.get_border())
            CursorIcon::Pointer
            PointerEvents::Auto
            StopEventPropagation(true)
            ZIndex(2)
        }
    };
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
    let init_dark_p: ThemePalette =
        ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark)
            .get_palette();
    let portal_style: Style = style! {
        FlexDirection::Column
        Display::None
        Position::Fixed
        Inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        Padding(Edges::all(0.0))
        Margin(Edges::all(0.0))
        Background(init_dark_p.get_media_surface())
        Border::new(0.0, COLOR_TRANSPARENT)
        Radius(0.0)
        Overflow::Hidden
        PointerEvents::None
        StopScrollPropagation(true)
        StopEventPropagation(true)
        ZIndex(Z_INDEX_FULLSCREEN)
    };
    let canvas_style: Style = style! {
        Width(Length::Px(WATER_FS_EXIT_ICON_SIZE))
        Height(Length::Px(WATER_FS_EXIT_ICON_SIZE))
    };
    let portal: NodeId = view! {
        portal {
            style: portal_style
            { fs_viewport }
            row {
                bind_style: hud_chip_style
                text {
                    bind_style: hud_chip_text_style
                    { hud_telemetry }
                }
            }
            row {
                bind_style: hud_exit_icon_btn_style
                role: A11yRole::Button
                a11y_label: BTN_WATER_EXIT_FS.to_string()
                on_pointer_enter: on_exit_enter
                on_pointer_leave: on_exit_leave
                on_pointer_down: on_exit_down
                on_pointer_up: on_exit_up
                on_click: on_fs_exit_top
                canvas {
                    caching: CanvasCaching::RetainedStatic
                    style: canvas_style
                    painter: paint_exit_icon
                }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let prev_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        on_cleanup(move || {
            if fs_cleanup.replace(false) {
                exit_fullscreen();
            }
        });
        let _: Effect =
            EuvOverlayStack::bind_signal(open, WATER_FS_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
        Effect::new(move || {
            let is_open: bool = open.get();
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
                    if !is_open {
                        tree.clear_subtree_hover(portal);
                        let _: bool = exit_hov.set_if_changed(false);
                        let _: bool = exit_press.set_if_changed(false);
                    }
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
