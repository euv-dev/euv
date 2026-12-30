use super::*;

/// Replays the last software-rendered water paint while a route resume defers simulation, avoiding a redundant full-resolution optical raster pass without changing the displayed pixels.
///
/// # Arguments
///
/// - `&GameEngineHost` - Water engine host whose resume-defer state gates cache replay.
/// - `&Rc<RefCell<Option<GyroLiquidGameScene>>>` - Shared lazy water scene cell used to invalidate replay after physical state changes.
/// - `NodeId` - Water viewport canvas whose original painter is wrapped.
fn cache_water_viewport_resume_paint(
    host: &GameEngineHost,
    scene_cell: &Rc<RefCell<Option<GyroLiquidGameScene>>>,
    viewport: NodeId,
) {
    let scene: SceneHandle = Context::current().get_scene().clone();
    let original_painter: Option<CanvasDrawCallback> = scene.with_read(
        |tree: &SceneTree| {
            tree.get_node(viewport)
                .and_then(|node: &SceneNode| node.canvas_callback())
        },
        None,
    );
    let Some(original_painter) = original_painter else {
        return;
    };
    let cache: Rc<RefCell<Option<WaterResumePaintCache>>> = Rc::new(RefCell::new(None));
    let cache_paint: Rc<RefCell<Option<WaterResumePaintCache>>> = Rc::clone(&cache);
    let host_paint: GameEngineHost = host.clone();
    let scene_cell_paint: Rc<RefCell<Option<GyroLiquidGameScene>>> = Rc::clone(scene_cell);
    let wrapped_painter: CanvasDrawCallback = Rc::new(RefCell::new(
        move |bounds: Rect, display_list: &mut DisplayList| {
            let current_state: Option<(GyroLiquidStats, f32)> = match scene_cell_paint.try_borrow()
            {
                Ok(guard) => guard
                    .as_ref()
                    .map(|scene: &GyroLiquidGameScene| (scene.stats(), scene.resolution_scale())),
                Err(_) => None,
            };
            if current_state.is_none()
                && let Ok(mut slot) = cache_paint.try_borrow_mut()
            {
                *slot = None;
            }
            let render_scale: f32 = display_list.get_scale_factor();
            let workload_scale: f32 =
                GameRenderContext::new(bounds, display_list).scene_workload_scale();
            let direct_gpu: bool = display_list.get_direct_gpu_scene_enabled();
            if direct_gpu {
                if let Ok(mut slot) = cache_paint.try_borrow_mut() {
                    *slot = None;
                }
            } else if host_paint.is_resume_defer_active()
                && let Ok(cache_guard) = cache_paint.as_ref().try_borrow()
                && let Some(cached) = cache_guard.as_ref()
                && let Some((current_stats, current_resolution_scale)) = current_state
                && cached.get_bounds().get_width() == bounds.get_width()
                && cached.get_bounds().get_height() == bounds.get_height()
                && cached.get_render_scale() == render_scale
                && cached.get_workload_scale() == workload_scale
                && cached.get_resolution_scale() == current_resolution_scale
                && cached.get_stats() == current_stats
            {
                let dx: f32 = bounds.get_x() - cached.get_bounds().get_x();
                let dy: f32 = bounds.get_y() - cached.get_bounds().get_y();
                for command in cached.get_commands() {
                    let mut replayed: DrawCommand = command.clone();
                    if let DrawCommand::SharedImage { rect, .. } = &mut replayed {
                        *rect = Rect::new(
                            rect.get_x() + dx,
                            rect.get_y() + dy,
                            rect.get_width(),
                            rect.get_height(),
                        );
                    }
                    display_list.push(replayed);
                }
                return;
            }
            let command_start: usize = display_list.get_commands().len();
            if let Ok(mut painter) = original_painter.try_borrow_mut() {
                painter(bounds, display_list);
            } else {
                return;
            }
            if direct_gpu || display_list.get_direct_gpu_scene_enabled() {
                if let Ok(mut slot) = cache_paint.try_borrow_mut() {
                    *slot = None;
                }
                return;
            }
            let commands: &[DrawCommand] = &display_list.get_commands()[command_start..];
            let cacheable: bool = !commands.is_empty()
                && commands.iter().all(|command: &DrawCommand| {
                    matches!(command, DrawCommand::SharedImage { .. })
                });
            if !cacheable {
                if let Ok(mut slot) = cache_paint.try_borrow_mut() {
                    *slot = None;
                }
                return;
            }
            let painted_state: Option<(GyroLiquidStats, f32)> = match scene_cell_paint.try_borrow()
            {
                Ok(guard) => guard
                    .as_ref()
                    .map(|scene: &GyroLiquidGameScene| (scene.stats(), scene.resolution_scale())),
                Err(_) => None,
            };
            let Some((painted_stats, painted_resolution_scale)) = painted_state else {
                if let Ok(mut slot) = cache_paint.try_borrow_mut() {
                    *slot = None;
                }
                return;
            };
            if let Ok(mut slot) = cache_paint.try_borrow_mut() {
                if let Some(cached) = slot.as_mut() {
                    cached.set_bounds(bounds);
                    cached.set_render_scale(render_scale);
                    cached.set_workload_scale(workload_scale);
                    cached.set_resolution_scale(painted_resolution_scale);
                    cached.set_stats(painted_stats);
                    cached.get_mut_commands().clear();
                    cached.get_mut_commands().extend_from_slice(commands);
                } else {
                    *slot = Some(WaterResumePaintCache {
                        bounds,
                        render_scale,
                        workload_scale,
                        resolution_scale: painted_resolution_scale,
                        stats: painted_stats,
                        commands: commands.to_vec(),
                    });
                }
            }
        },
    ));
    scene.with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(viewport) {
                node.set_canvas_painter(Some(wrapped_painter));
            }
        },
        (),
    );
}

/// Mounts the real-time Gyroscope Liquid Water Studio page with a full-width interactive liquid vessel, single fullscreen toggle button, 6-DOF `SystemEventSubscription::use_device_motion()` synchronization, and read-only live telemetry.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/water` showcase page handle.
pub(crate) fn mount_water_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_water_host().clone();
    let scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>> =
        Rc::clone(state.get_water_scene_cell());
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let fs_open_sig: Signal<bool> = state.get_water_fullscreen_open();
    let motion_sig: Signal<DeviceMotionSample> = SystemEventSubscription::use_device_motion();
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
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    });
    cache_water_viewport_resume_paint(&host, &scene_cell, viewport);
    state.record_primary_game_viewport(ROUTE_WATER, viewport);
    bind_node_input_focus_handler(state, viewport, false);
    mount_water_pointer_interaction(state, viewport);
    let fs_enter_btn: NodeId = mount_game_fullscreen_enter_button(fs_open_sig, tokens);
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
    mount_water_motion_permission(
        state,
        viewport,
        viewport,
        SystemEventSubscription::request_web_motion_permission,
    );
    let fs_portal: NodeId = mount_water_fullscreen_portal(state, viewport, tokens);
    let audio_bar: NodeId = mount_game_audio_controls_row(
        state,
        viewport_frame,
        ROUTE_WATER,
        WATER_CONTROLS_HINT,
        tokens,
    );
    let main_card: NodeId = mount_water_viewport_card(
        stats_sig,
        state.get_water_sensor_perm_status(),
        viewport_frame,
        audio_bar,
        tokens,
    );
    let ctx: Context = Context::current();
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

/// Binds retryable browser motion permission requests to a liquid viewport press.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state owning the lazy liquid scene and permission status.
/// - `NodeId` - Interactive liquid viewport receiving pointer events.
/// - `NodeId` - Liquid canvas node that must be the explicit press target.
/// - `F` - Cross-platform motion permission requester.
pub(crate) fn mount_water_motion_permission<F>(
    state: &ShowcaseState,
    interaction_root: NodeId,
    viewport: NodeId,
    requester: F,
) where
    F: Fn() -> bool + 'static,
{
    let scene: SceneHandle = Context::current().get_scene().clone();
    let perm_status_sig: Signal<String> = state.get_water_sensor_perm_status();
    let cell_perm: Rc<RefCell<Option<GyroLiquidGameScene>>> =
        Rc::clone(state.get_water_scene_cell());
    let handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        if event.get_target() != viewport {
            return;
        }
        let perm_scene: Option<GyroLiquidGameScene> = if let Ok(guard) = cell_perm.try_borrow() {
            guard.as_ref().cloned()
        } else {
            None
        };
        if let Some(scene_perm) = perm_scene {
            scene_perm.set_sensor_mode(FluidSensorMode::Auto);
        }
        let granted: bool = requester();
        let msg: &str = if granted {
            WATER_PERM_WEB_GRANTED
        } else {
            WATER_PERM_WEB_UNAVAILABLE
        };
        let _: bool = perm_status_sig.set_if_changed(msg.to_string());
    }));
    chain_pointer_event_handler(
        &scene,
        interaction_root,
        EventKind::PointerDown(Point::default()),
        handler,
    );
}

/// Creates the reactive effect scope syncing live `SystemEventSubscription::use_device_motion()`, fill ratio, viscosity preset, and buoyant body toggles directly into the lazily hydrated `GyroLiquidGameScene`.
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

/// Mounts the primary full-width interactive liquid vessel card with live audio controls, controls hint, motion permission status, and live SI telemetry.
///
/// # Arguments
///
/// - `Signal<GyroLiquidStats>` - Reactive telemetry signal.
/// - `Signal<String>` - Reactive motion permission status signal.
/// - `NodeId` - Adaptive-height mounted liquid viewport frame with corner fullscreen toggle.
/// - `NodeId` - Mounted game audio mute toggle and controls hint row.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted main vessel card handle.
fn mount_water_viewport_card(
    stats_sig: Signal<GyroLiquidStats>,
    permission_sig: Signal<String>,
    viewport_frame: NodeId,
    audio_bar: NodeId,
    tokens: ThemeTokens,
) -> NodeId {
    let permission_text = move || -> String { permission_sig.get() };
    let permission_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(20.0))
            Width::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let telemetry_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(20.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.0))
            Text::Family(FontFamily::Monospace)
            Text::Overflow(TextOverflow::Ellipsis)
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
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
        Layout::Overflow(Overflow::Hidden)
    };
    view! {
        column {
            style: column_style
            { viewport_frame }
            { audio_bar }
            text {
                bind_style: permission_style
                { permission_text }
            }
            text {
                bind_style: telemetry_style
                { telemetry_text }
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
    let scene_cell: Rc<RefCell<Option<GyroLiquidGameScene>>> =
        Rc::clone(state.get_water_scene_cell());
    let stats_sig: Signal<GyroLiquidStats> = state.get_water_stats();
    let permission_sig: Signal<String> = state.get_water_sensor_perm_status();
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
    cache_water_viewport_resume_paint(&host, &scene_cell, fs_viewport);
    bind_node_input_focus_handler(state, fs_viewport, false);
    mount_water_pointer_interaction(state, fs_viewport);
    mount_water_motion_permission(
        state,
        fs_viewport,
        fs_viewport,
        SystemEventSubscription::request_web_motion_permission,
    );
    let hud_telemetry = move || -> String {
        if !open.get() {
            return String::new();
        }
        let source_val: GyroLiquidStats = stats_sig.get();
        format!(
            "{} · {:+.1}°",
            WATER_FS_TITLE,
            source_val.get_tilt_angle_deg()
        )
    };
    let top_bar_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let safe: SafeAreaInsets = safe_sig.get();
        let fs_lay: FullscreenSafeLayout =
            EuvChromeLayoutPolicy::resolve_fullscreen_safe_layout(vp, safe);
        let hp: Edges = fs_lay.get_header_padding();
        let (top_inset, right_inset): (f32, f32) =
            EuvFullscreenButton::resolve_corner_insets(vp, safe);
        let left_inset: f32 = hp.get_left().max(SPACE_SM);
        let bar_w: f32 = (vp.get_width() - left_inset - right_inset).max(0.0);
        style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(top_inset), Some(right_inset), None, Some(left_inset)))
            Width::Size(Length::Number(bar_w))
            Width::Max(Length::Number(bar_w))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Layout::ZIndex(ZIndex::Layer(2))
        }
    };
    let hud_chip_style = move || -> Style {
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_geometry: ThemeGeometry = live_tok.get_geometry();
        let chip_surface: SurfaceColors =
            EuvFullscreenButton::resolve_toolbar_action_surface(live_palette, false, false);
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(live_geometry.get_control_sm()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Paint::Radius(Length::Number(live_geometry.get_radius_sm()))
            Paint::Background(chip_surface.get_bg())
            Paint::Border(Border::new(live_geometry.get_border_width(), chip_surface.get_border()))
            Flex::AlignItems(AlignItems::Center)
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
        }
    };
    let hud_chip_text_style = move || -> Style {
        let live_palette: ThemePalette = UiThemeState::use_live_tokens(tokens).get_palette();
        let chip_surface: SurfaceColors =
            EuvFullscreenButton::resolve_toolbar_action_surface(live_palette, false, false);
        style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(chip_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    let hud_permission = move || -> String { permission_sig.get() };
    let hud_permission_style = move || -> Style {
        if permission_sig.get().is_empty() {
            return style! { Layout::Display(Display::None) };
        }
        let live_tok: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        let live_palette: ThemePalette = live_tok.get_palette();
        let live_geometry: ThemeGeometry = live_tok.get_geometry();
        let chip_surface: SurfaceColors =
            EuvFullscreenButton::resolve_toolbar_action_surface(live_palette, false, false);
        let fs_lay: FullscreenSafeLayout =
            EuvChromeLayoutPolicy::resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
        let footer: Edges = fs_lay.get_footer_padding();
        let max_width: f32 =
            (vp_sig.get().get_width() - footer.get_left() - footer.get_right()).max(0.0);
        style! {
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(None, Some(footer.get_right()), Some(footer.get_bottom()), Some(footer.get_left())))
            Width::Max(Length::Number(max_width))
            Height::Size(Length::Number(26.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_XS))
            Paint::Radius(Length::Number(live_geometry.get_radius_sm()))
            Paint::Background(chip_surface.get_bg())
            Paint::Border(Border::new(live_geometry.get_border_width(), chip_surface.get_border()))
            Text::Size(Length::Number(11.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::Color(chip_surface.get_fg())
            Interact::PointerEvents(PointerEvents::None)
        }
    };
    let audio_btn: NodeId = mount_game_audio_toggle_button(state, tokens, false);
    let exit_btn: NodeId = EuvFullscreenButton::exit(tokens)
        .fullscreen_sig(open)
        .mount();
    let corner_cluster_style = move || -> Style {
        let vp: Size = vp_sig.get();
        let safe: SafeAreaInsets = safe_sig.get();
        let fs_lay: FullscreenSafeLayout =
            EuvChromeLayoutPolicy::resolve_fullscreen_safe_layout(vp, safe);
        let left_inset: f32 = fs_lay.get_header_padding().get_left().max(SPACE_SM);
        let (_, right_inset): (f32, f32) = EuvFullscreenButton::resolve_corner_insets(vp, safe);
        let max_w: f32 = (vp.get_width() - left_inset - right_inset).max(0.0);
        style! {
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::Shrink(FlexFactor::None)
            Width::Max(Length::Number(max_w))
            Space::Gap(Length::Number(SPACE_XS))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::Auto)
        }
    };
    let init_dark_p: ThemePalette = ThemeTokens::resolve(
        UiThemeState::live_tokens_untracked(tokens).get_scheme(),
        ThemeMode::Dark,
    )
    .get_palette();
    let portal_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Layout::Display(Display::None)
        Layout::Position(Position::Fixed)
        Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Space::Padding(Edges::all(0.0))
        Space::Margin(Edges::all(0.0))
        Paint::Background(init_dark_p.get_media_surface())
        Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
        Paint::Radius(Length::Number(0.0))
        Layout::Overflow(Overflow::Hidden)
        Interact::PointerEvents(PointerEvents::None)
        Interact::StopScroll(Toggle::On)
        Interact::StopEvent(Toggle::On)
        Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
    };
    let mut hud_chip: NodeId = NodeId::default();
    let mut hud_chip_text: NodeId = NodeId::default();
    let mut hud_permission_node: NodeId = NodeId::default();
    let portal: NodeId = view! {
        portal {
            style: portal_style
            { fs_viewport }
            row {
                bind_style: top_bar_style
                row {
                    node_ref: hud_chip
                    bind_style: hud_chip_style
                    text {
                        node_ref: hud_chip_text
                        bind_style: hud_chip_text_style
                        { hud_telemetry }
                    }
                }
                row {
                    bind_style: corner_cluster_style
                    { audio_btn }
                    { exit_btn }
                }
            }
            text {
                node_ref: hud_permission_node
                bind_style: hud_permission_style
                { hud_permission }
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
        let _: Effect =
            EuvOverlayStack::bind_signal(open, WATER_FS_OVERLAY_NAME, Z_INDEX_FULLSCREEN);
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
                focus_state.record_primary_game_viewport(ROUTE_WATER, fs_viewport);
                let _: bool =
                    focus_state.focus_primary_game_viewport_with_context(ROUTE_WATER, &focus_ctx);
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
                focus_state.record_primary_game_viewport(ROUTE_WATER, inline_viewport);
                let _: bool =
                    focus_state.focus_primary_game_viewport_with_context(ROUTE_WATER, &focus_ctx);
            }
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            UiThemeState::mark_owned(
                tree,
                &[portal, hud_chip, hud_chip_text, hud_permission_node],
            );
            tree.attach_scope(portal, scope);
        },
        (),
    );
    portal
}

/// Updates viewport-local pointer interaction state for the `/water` liquid studio.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning water pointer interaction state.
/// - `&SceneHandle` - Scene used to resolve viewport bounds.
/// - `NodeId` - Interactive water viewport node.
/// - `Point` - Root-logical pointer position.
/// - `bool` - Whether the pointer remains pressed inside the water viewport.
/// - `bool` - `true` when triggered by a fresh `PointerDown` edge inside the water viewport.
fn update_water_pointer_state(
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
    let current: Game2dPointerState = state.get_water_pointer_state().get();
    if inside {
        state.get_water_pointer_state().set(Game2dPointerState {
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
        state.get_water_pointer_state().set(Game2dPointerState {
            position: clamped,
            active: true,
            valid: true,
            pending_click: current.get_pending_click(),
        });
    } else if current.get_active() {
        let mut next: Game2dPointerState = current;
        next.set_active(false);
        state.get_water_pointer_state().set(next);
    }
}

/// Clears the active water pointer press while preserving any unconsumed splash click edge.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning water pointer interaction state.
fn deactivate_water_pointer_state(state: &ShowcaseState) {
    let current: Game2dPointerState = state.get_water_pointer_state().get();
    if current.get_active() {
        let mut next: Game2dPointerState = current;
        next.set_active(false);
        state.get_water_pointer_state().set(next);
    }
}

/// Binds viewport-scoped pointer press and stir tracking onto a `/water` canvas so out-of-viewport clicks never trigger liquid SFX.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning water pointer interaction state.
/// - `NodeId` - Interactive water viewport canvas node.
fn mount_water_pointer_interaction(state: &ShowcaseState, viewport: NodeId) {
    let scene: SceneHandle = Context::current().get_scene().clone();
    let down_scene: SceneHandle = scene.clone();
    let down_state: ShowcaseState = state.clone();
    let down_handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
        if event.get_target() != viewport {
            return;
        }
        if let EventKind::PointerDown(point) = event.get_kind() {
            update_water_pointer_state(&down_state, &down_scene, viewport, *point, true, true);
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
        if !move_state.get_water_pointer_state().get().get_active() {
            return;
        }
        if let EventKind::PointerMove(point) = event.get_kind() {
            update_water_pointer_state(&move_state, &move_scene, viewport, *point, true, false);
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
        deactivate_water_pointer_state(&up_state);
    }));
    chain_pointer_event_handler(
        &scene,
        viewport,
        EventKind::PointerUp(Point::default()),
        up_handler,
    );
    let cancel_state: ShowcaseState = state.clone();
    let cancel_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        deactivate_water_pointer_state(&cancel_state);
    }));
    chain_pointer_event_handler(&scene, viewport, EventKind::PointerCancel, cancel_handler);
    let leave_state: ShowcaseState = state.clone();
    let leave_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        deactivate_water_pointer_state(&leave_state);
    }));
    chain_pointer_event_handler(&scene, viewport, EventKind::PointerLeave, leave_handler);
}
