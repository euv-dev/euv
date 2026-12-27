use super::*;

/// Mounts the 3D Open-World RT Engine studio with a full-width Cinematic RT viewport, single fullscreen toggle button, and keyboard/screen controls.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted 3D engine showcase page handle.
pub(crate) fn mount_game3d_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_game3d_host().clone();
    let quality_sig: Signal<RenderQualityConfig> = state.get_engine3d_quality();
    let preset_idx: Signal<usize> = state.get_engine3d_preset_idx();
    let rt_idx: Signal<usize> = state.get_engine3d_rt_idx();
    let res_scale: Signal<f32> = state.get_engine3d_res_scale();
    let status_sig: Signal<String> = state.get_engine3d_import_status();
    let tsr_idx: Signal<usize> = state.get_engine3d_tsr_idx();
    let fs_3d_open: Signal<bool> = state.get_engine3d_fullscreen_open();
    let vehicle_idx: Signal<usize> = state.get_engine3d_vehicle_idx();
    let speed_sig: Signal<u16> = state.get_engine3d_speed_kmh();
    let boost_pct_sig: Signal<u8> = state.get_engine3d_boost_pct();
    let drive_state_sig: Signal<u8> = state.get_engine3d_drive_state();
    let camera_mode_sig: Signal<u8> = state.get_engine3d_camera_mode();
    let time_preset_sig: Signal<u8> = state.get_engine3d_time_preset_idx();
    let weather_sig: Signal<u8> = state.get_engine3d_weather_idx();
    let telemetry_text = move || -> String {
        let car_name: &str = if vehicle_idx.get() == 1 {
            GAME3D_VEHICLE_SHELBY
        } else {
            GAME3D_VEHICLE_AVENTADOR
        };
        let kmh: u16 = speed_sig.get();
        let nitro: u8 = boost_pct_sig.get();
        let state_bits: u8 = drive_state_sig.get();
        let mode_str: &str = if (state_bits & 8) != 0 {
            GAME3D_DRIVE_STATE_PAUSED
        } else if (state_bits & 3) == 3 {
            GAME3D_DRIVE_STATE_BOOST_DRIFT
        } else if (state_bits & 1) != 0 {
            GAME3D_DRIVE_STATE_BOOST
        } else if (state_bits & 2) != 0 {
            GAME3D_DRIVE_STATE_DRIFT
        } else if (state_bits & 4) != 0 {
            GAME3D_DRIVE_STATE_REVERSE
        } else {
            GAME3D_DRIVE_STATE_CRUISE
        };
        let cam_label: &str = CameraMode3D::from_u8(camera_mode_sig.get()).label();
        let time_label: &str = TimeOfDayPreset3D::from_u8(time_preset_sig.get()).label();
        let weather_label: &str = WeatherPreset3D::from_u8(weather_sig.get()).label();
        format!(
            "{car_name} · {kmh} km/h · Nitro {nitro}% · {mode_str} · {cam_label} · {time_label} · {weather_label}"
        )
    };
    let telemetry_style = move || -> Style {
        let live: ThemeTokens = UiThemeState::use_live_tokens(tokens);
        style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(20.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Family(FontFamily::Monospace)
            Text::Overflow(TextOverflow::Ellipsis)
            Text::Color(live.get_palette().get_foreground())
        }
    };
    let viewport: NodeId = host.mount_viewport(style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
    });
    state.record_primary_game_viewport(ROUTE_GAME_3D, viewport);
    bind_node_input_focus_handler(state, viewport, false);
    let fs_enter_btn: NodeId = mount_game_fullscreen_enter_button(fs_3d_open, tokens);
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
    let fs_3d_portal: NodeId =
        mount_game_fullscreen_portal(fs_3d_open, &host, viewport, tokens, state, ROUTE_GAME_3D);
    let ctx: Context = Context::current();
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let p_idx: usize = preset_idx.get();
            let preset: QualityPreset = match p_idx {
                0 => QualityPreset::Low,
                1 => QualityPreset::Medium,
                2 => QualityPreset::High,
                3 => QualityPreset::Ultra,
                _ => QualityPreset::Cinematic,
            };
            let runtime_ref: RayTracingMode = match rt_idx.get() {
                0 => RayTracingMode::Off,
                1 => RayTracingMode::ShadowsOnly,
                2 => RayTracingMode::ShadowsAndReflections,
                _ => RayTracingMode::FullPathTracedGi,
            };
            let scale_pct: f32 = res_scale.get();
            let t_idx: usize = tsr_idx.get();
            let mut config_spec: RenderQualityConfig = if preset == QualityPreset::Cinematic {
                Engine3dSignals::max_quality_config()
            } else {
                RenderQualityConfig::from_preset(preset)
            };
            config_spec.set_ray_tracing(runtime_ref);
            match t_idx {
                1 => {
                    config_spec.set_anti_aliasing(AntiAliasingMode::Tsr);
                    config_spec.set_resolution_scale(0.67);
                }
                2 => {
                    config_spec.set_anti_aliasing(AntiAliasingMode::Tsr);
                    config_spec.set_resolution_scale(0.50);
                }
                _ => {
                    config_spec.set_resolution_scale((scale_pct / 100.0).clamp(0.40, 1.25));
                }
            }
            let _: bool = quality_sig.set_if_changed(config_spec);
        })
    });
    let status_text = move || -> String { status_sig.get() };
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
    let audio_bar: NodeId = mount_game_audio_controls_row(
        state,
        viewport_frame,
        ROUTE_GAME_3D,
        GAME3D_CONTROLS_HINT,
        tokens,
    );
    let mut sync_host_id: NodeId = NodeId::default();
    let column_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    let main_col: NodeId = view! {
        column {
            node_ref: sync_host_id
            style: column_style
            { viewport_frame }
            { audio_bar }
            text {
                bind_style: telemetry_style
                { telemetry_text }
            }
            text {
                bind_style: hint_style
                { status_text }
            }
        }
    };
    let page: NodeId = view! {
        EuvPage {
            title: GAME3D_TITLE.to_string()
            subtitle: GAME3D_SUBTITLE.to_string()
            tokens: tokens
            { main_col }
            { fs_3d_portal }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(sync_host_id, sync_scope);
        },
        (),
    );
    page
}
