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
    let scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>> =
        Rc::clone(state.get_water_scene_cell());
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let fs_open_sig: Signal<bool> = state.get_water_fullscreen_open();
    let motion_sig: Signal<DeviceMotionSample> = use_device_motion();
    state.get_water_motion_sig().set(Some(motion_sig));
    let existing_water_scene: Option<GyroLiquidGameScene> =
        if let Ok(guard) = scene_cell.try_borrow() {
            guard.as_ref().cloned()
        } else {
            None
        };
    if let Some(existing_scene) = existing_water_scene {
        existing_scene.bind_device_motion(motion_sig);
        let _: bool = stats_sig.set_if_changed(existing_scene.stats());
    }
    let viewport: NodeId = host.mount_viewport(style! {
        Size::Width(Length::Percent(100.0))
        Size::Height(Length::Percent(100.0))
    });
    #[cfg(target_arch = "wasm32")]
    {
        let mut ctx_perm: Context = current_context();
        let perm_status_sig: Signal<String> = state.get_water_sensor_perm_status();
        let cell_perm: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(&scene_cell);
        let requested_once: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        ctx_perm.on_pointer_down(viewport, move |_: &Event| {
            if requested_once.replace(true) {
                return;
            }
            let perm_scene: Option<GyroLiquidGameScene> = if let Ok(guard) = cell_perm.try_borrow()
            {
                guard.as_ref().cloned()
            } else {
                None
            };
            if let Some(scene_perm) = perm_scene {
                scene_perm.set_sensor_mode(FluidSensorMode::Auto);
            }
            let granted: bool = request_web_motion_permission();
            let msg: &str = if granted {
                WATER_PERM_WEB_GRANTED
            } else {
                WATER_PERM_WEB_UNAVAILABLE
            };
            let _: bool = perm_status_sig.set_if_changed(msg.to_string());
        });
    }
    let fs_enter_btn: NodeId = mount_game_fullscreen_enter_button(fs_open_sig, tokens);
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
    let fs_portal: NodeId = mount_water_fullscreen_portal(state, viewport, tokens);
    let audio_bar: NodeId =
        mount_game_audio_controls_row(state, viewport, ROUTE_WATER, WATER_CONTROLS_HINT, tokens);
    let main_card: NodeId = mount_water_viewport_card(stats_sig, viewport_frame, audio_bar, tokens);
    let ctx: Context = current_context();
    let sync_scope: Scope = create_water_sync_scope(state, &scene_cell, motion_sig);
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

/// Creates the reactive effect scope syncing live `use_device_motion()`, fill ratio, viscosity preset, and buoyant body toggles directly into the lazily hydrated `GyroLiquidGameScene`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `&Rc<RefCell<Option<GyroLiquidGameScene>>>` - Shared lazy liquid physics scene cell.
/// - `Signal<DeviceMotionSample>` - Reactive hardware device motion signal.
///
/// # Returns
///
/// - `Scope` - Ownership scope to attach to the `/water` page root node.
fn create_water_sync_scope(
    state: &ShowcaseState,
    scene_cell: &Rc<RefCell<Option<GyroLiquidGameScene>>>,
    motion_sig: Signal<DeviceMotionSample>,
) -> Scope {
    let host: GameEngineHost = state.get_water_host().clone();
    let fill_pct_sig: Signal<f32> = state.get_water_fill_pct();
    let visc_idx_sig: Signal<usize> = state.get_water_viscosity_idx();
    let buoyant_sig: Signal<bool> = state.get_water_buoyant_enabled();
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let cell_motion: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(scene_cell);
    let host_motion: GameEngineHost = host.clone();
    let cell_fill: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(scene_cell);
    let host_fill: GameEngineHost = host.clone();
    let cell_visc: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(scene_cell);
    let host_visc: GameEngineHost = host.clone();
    let cell_buoy: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(scene_cell);
    let host_buoy: GameEngineHost = host;
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let sample: DeviceMotionSample = motion_sig.get();
            if sample.get_sensor_active() {
                let scene_opt: Option<GyroLiquidGameScene> =
                    if let Ok(guard) = cell_motion.try_borrow() {
                        guard.as_ref().cloned()
                    } else {
                        None
                    };
                if let Some(scene_motion) = scene_opt {
                    scene_motion.set_sensor_mode(FluidSensorMode::Auto);
                    scene_motion.set_device_motion(None);
                    if host_motion.is_paused() {
                        let _: u32 = host_motion.step(WATER_STEP_DT);
                    }
                    let _: bool = stats_sig.set_if_changed(scene_motion.stats());
                }
            }
        });
        let _: Effect = Effect::new(move || {
            let pct: f32 = fill_pct_sig
                .get()
                .clamp(WATER_FILL_MIN_PCT, WATER_FILL_MAX_PCT);
            let target_ratio: f32 = (pct / 100.0).clamp(FLUID_MIN_FILL_RATIO, FLUID_MAX_FILL_RATIO);
            let scene_opt: Option<GyroLiquidGameScene> = if let Ok(guard) = cell_fill.try_borrow() {
                guard.as_ref().cloned()
            } else {
                None
            };
            if let Some(scene_fill) = scene_opt
                && (scene_fill.stats().get_fill_ratio() - target_ratio).abs() > 0.005
            {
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
            let scene_opt: Option<GyroLiquidGameScene> = if let Ok(guard) = cell_visc.try_borrow() {
                guard.as_ref().cloned()
            } else {
                None
            };
            if let Some(scene_visc) = scene_opt {
                scene_visc.set_viscosity(visc);
                scene_visc.set_surface_tension(tension);
                if prev_visc_idx.replace(idx) != idx {
                    let _: u32 = host_visc.step(WATER_STEP_DT);
                    let _: bool = stats_sig.set_if_changed(scene_visc.stats());
                }
            }
        });
        Effect::new(move || {
            let enabled: bool = buoyant_sig.get();
            let scene_opt: Option<GyroLiquidGameScene> = if let Ok(guard) = cell_buoy.try_borrow() {
                guard.as_ref().cloned()
            } else {
                None
            };
            if let Some(scene_buoy) = scene_opt {
                let cur_enabled: bool = scene_buoy.stats().get_buoyant_body_count() > 0;
                if cur_enabled != enabled {
                    scene_buoy.set_buoyant_bodies_enabled(enabled);
                    let _: u32 = host_buoy.step(WATER_STEP_DT);
                    let _: bool = stats_sig.set_if_changed(scene_buoy.stats());
                }
            }
        })
    });
    scope
}

/// Mounts the primary full-width interactive liquid vessel card with live audio controls, controls hint, and live SI telemetry.
///
/// # Arguments
///
/// - `Signal<GyroLiquidStats>` - Reactive telemetry signal.
/// - `NodeId` - Adaptive-height mounted liquid viewport frame with corner fullscreen toggle.
/// - `NodeId` - Mounted game audio mute toggle and controls hint row.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted main vessel card handle.
fn mount_water_viewport_card(
    stats_sig: Signal<GyroLiquidStats>,
    viewport_frame: NodeId,
    audio_bar: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let telemetry_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Size::Width(Length::Percent(100.0))
            Size::Height(Length::Number(20.0))
            Layout::Overflow(Hidden)
            Text::Size(12.0)
            Text::Family(Monospace)
            Text::Color(live.get_palette().get_muted_foreground())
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
        Size::Width(Length::Percent(100.0))
        Space::Gap(SPACE_SM)
        Layout::Overflow(Hidden)
    };
    view! {
        EuvCard {
            title: WATER_VESSEL_TITLE.to_string()
            tokens: tokens
            subtitle: WATER_VESSEL_SUB
            column {
                style: column_style
                { viewport_frame }
                { audio_bar }
                text {
                    bind_style: telemetry_style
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
    let hud_telemetry = move || -> String {
        let source_val: GyroLiquidStats = stats_sig.get();
        format!(
            "{} · {:+.1}°",
            WATER_FS_TITLE,
            source_val.get_tilt_angle_deg()
        )
    };
    let hud_chip_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_geometry: ThemeGeometry = live_tok.get_geometry();
        let chip_surface: SurfaceColors =
            resolve_toolbar_action_surface(live_palette, false, false);
        let fs_lay: FullscreenSafeLayout =
            resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
        let hp: Edges = fs_lay.get_header_padding();
        style! {
            Layout::Position(Absolute)
            Space::Inset(Inset::new(Some(hp.get_top()), None, None, Some(hp.get_left())))
            Flex::Direction(Row)
            Size::Height(Length::Number(live_geometry.get_control_sm()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Paint::Radius(live_geometry.get_radius_sm())
            Paint::Background(chip_surface.get_bg())
            Paint::Border(Border::new(live_geometry.get_border_width(), chip_surface.get_border()))
            Paint::Shadow(live_geometry.get_shadow_xs())
            Flex::AlignItems(Center)
            Interact::PointerEvents(None)
        }
    };
    let hud_chip_text_style = move || -> Style {
        let live_palette: ThemePalette = use_live_tokens(tokens).get_palette();
        let chip_surface: SurfaceColors =
            resolve_toolbar_action_surface(live_palette, false, false);
        style! {
            Text::Size(12.5)
            Text::Weight(SemiBold)
            Text::Color(chip_surface.get_fg())
            Text::Overflow(Clip)
        }
    };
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
    let init_dark_p: ThemePalette =
        ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark)
            .get_palette();
    let portal_style: Style = style! {
        Flex::Direction(Column)
        Layout::Display(None)
        Layout::Position(Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Size::Width(Length::Percent(100.0))
        Size::Height(Length::Percent(100.0))
        Space::Padding(Edges::all(0.0))
        Space::Margin(Edges::all(0.0))
        Paint::Background(init_dark_p.get_media_surface())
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
            row {
                bind_style: hud_chip_style
                text {
                    bind_style: hud_chip_text_style
                    { hud_telemetry }
                }
            }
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
        let _: Effect =
            EuvOverlayStack::bind_signal(open, WATER_FS_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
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
