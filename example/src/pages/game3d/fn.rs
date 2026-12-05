use super::*;

/// Mounts a compact, theme-token-driven press-and-hold driving action trigger (`Boost` or `Drift`) safe for both touch and pointer input.
///
/// # Arguments
///
/// - `&str` - Visible trigger label.
/// - `&str` - Accessible button description.
/// - `Signal<bool>` - Reactive held-state signal bound to the simulation input.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted hold-action trigger node.
fn mount_game3d_hold_trigger(
    label: &str,
    a11y: &str,
    active_sig: Signal<bool>,
    tokens: ThemeTokens,
) -> NodeId {
    let label_text: String = label.to_string();
    let label_a11y: String = a11y.to_string();
    let hovered_sig: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = active_sig.set_if_changed(false);
    };
    let on_down = move |_: &UiEvent| {
        let _: bool = active_sig.set_if_changed(true);
    };
    let on_up = move |_: &UiEvent| {
        let _: bool = active_sig.set_if_changed(false);
    };
    let on_cancel = move |_: &UiEvent| {
        let _: bool = active_sig.set_if_changed(false);
    };
    let trigger_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let is_active: bool = active_sig.get();
        let surface: SurfaceColors = live_p.interaction_colors(
            InteractionRole::SecondarySurface,
            is_active,
            hovered_sig.get(),
            is_active,
        );
        style! {
            FlexDirection::Row
            FlexShrink(0.0)
            Height(Length::Px(34.0))
            Padding(Edges::symmetric(0.0, SPACE_MD))
            JustifyContent::Center
            AlignItems::Center
            Radius(live_g.get_radius_md())
            Background(surface.get_bg())
            Border::new(live_g.get_border_width(), surface.get_border())
            CursorIcon::Pointer
            PointerEvents::Auto
            StopEventPropagation(true)
        }
    };
    let trigger_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let surface: SurfaceColors = live.get_palette().interaction_colors(
            InteractionRole::SecondarySurface,
            active_sig.get(),
            false,
            false,
        );
        style! {
            FontSize(12.5)
            FontWeight::SemiBold
            TextColor(surface.get_fg())
            TextOverflow::Clip
        }
    };
    let mut trigger_node: NodeId = NodeId::default();
    let node: NodeId = view! {
        row {
            node_ref: trigger_node
            bind_style: trigger_style
            role: A11yRole::Switch
            a11y_label: label_a11y
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_pointer_down: on_down
            on_pointer_up: on_up
            text {
                bind_style: trigger_text_style
                { label_text }
            }
        }
    };
    let mut ctx: Context = current_context();
    ctx.on_pointer_cancel(trigger_node, on_cancel);
    node
}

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
pub fn mount_game3d_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let host: GameEngineHost = state.get_game3d_host().clone();
    let quality_sig: Signal<RenderQualityConfig> = state.get_engine3d_quality();
    let preset_idx: Signal<usize> = state.get_engine3d_preset_idx();
    let rt_idx: Signal<usize> = state.get_engine3d_rt_idx();
    let res_scale: Signal<f32> = state.get_engine3d_res_scale();
    let status_sig: Signal<String> = state.get_engine3d_import_status();
    let tsr_idx: Signal<usize> = state.get_engine3d_tsr_idx();
    let fs_3d_open: Signal<bool> = state.get_engine3d_fullscreen_open();
    let vehicle_idx: Signal<usize> = state.get_engine3d_vehicle_idx();
    let touch_boost: Signal<bool> = state.get_engine3d_touch_boost();
    let touch_drift: Signal<bool> = state.get_engine3d_touch_drift();
    let speed_sig: Signal<u16> = state.get_engine3d_speed_kmh();
    let boost_pct_sig: Signal<u8> = state.get_engine3d_boost_pct();
    let drive_state_sig: Signal<u8> = state.get_engine3d_drive_state();
    let vehicle_options: Vec<String> = vec![
        GAME3D_VEHICLE_AVENTADOR.to_string(),
        GAME3D_VEHICLE_SHELBY.to_string(),
    ];
    let vehicle_pill: NodeId = view! {
        EuvSegmented {
            options: vehicle_options
            selected: vehicle_idx
            tokens: tokens
        }
    };
    let boost_btn: NodeId =
        mount_game3d_hold_trigger(BTN_GAME3D_BOOST, GAME3D_A11Y_BOOST, touch_boost, tokens);
    let drift_btn: NodeId =
        mount_game3d_hold_trigger(BTN_GAME3D_DRIFT, GAME3D_A11Y_DRIFT, touch_drift, tokens);
    let vehicle_bar_style: Style = style! {
        FlexDirection::Row
        FlexWrap::Wrap
        Width(Length::Percent(100.0))
        JustifyContent::SpaceBetween
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let vehicle_left_style: Style = style! {
        FlexDirection::Row
        FlexGrow(1.0)
        FlexShrink(1.0)
        AlignItems::Center
        Gap(SPACE_SM)
        MinWidth(Length::Px(220.0))
    };
    let drive_actions_style: Style = style! {
        FlexDirection::Row
        FlexShrink(0.0)
        AlignItems::Center
        Gap(SPACE_XS)
    };
    let vehicle_label_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FlexShrink(0.0)
            FontSize(12.5)
            FontWeight::Medium
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let vehicle_pill_slot_style: Style = style! {
        FlexDirection::Column
        FlexGrow(1.0)
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        MaxWidth(Length::Px(320.0))
    };
    let vehicle_action_bar: NodeId = view! {
        row {
            style: vehicle_bar_style
            row {
                style: vehicle_left_style
                text {
                    bind_style: vehicle_label_style
                    { GAME3D_VEHICLE_LABEL }
                }
                column {
                    style: vehicle_pill_slot_style
                    { vehicle_pill }
                }
            }
            row {
                style: drive_actions_style
                { boost_btn }
                { drift_btn }
            }
        }
    };
    let telemetry_text = move || -> String {
        let kmh: u16 = speed_sig.get();
        let nitro: u8 = boost_pct_sig.get();
        let mode_str: &str = match drive_state_sig.get() {
            1 => GAME3D_DRIVE_STATE_BOOST,
            2 => GAME3D_DRIVE_STATE_DRIFT,
            3 => GAME3D_DRIVE_STATE_BOOST_DRIFT,
            _ => GAME3D_DRIVE_STATE_CRUISE,
        };
        format!("{kmh} km/h · Nitro {nitro}% · {mode_str}")
    };
    let telemetry_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.5)
            FontWeight::SemiBold
            FontFamily::Monospace
            TextColor(live.get_palette().get_foreground())
        }
    };
    let viewport: NodeId = host.mount_viewport(style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
    });
    let fs_enter_btn: NodeId =
        mount_game_fullscreen_enter_button(BTN_GAME3D_FULLSCREEN, fs_3d_open, tokens);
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
    let fs_3d_portal: NodeId = mount_game_fullscreen_portal(fs_3d_open, &host, viewport, tokens);
    let ctx: Context = current_context();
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
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let mut sync_host_id: NodeId = NodeId::default();
    let column_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let main_card: NodeId = view! {
        EuvCard {
            title: GAME3D_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: GAME3D_CARD_SUB
            column {
                node_ref: sync_host_id
                style: column_style
                { viewport_frame }
                { vehicle_action_bar }
                text {
                    bind_style: telemetry_style
                    { telemetry_text }
                }
                text {
                    bind_style: hint_style
                    { GAME3D_CONTROLS_HINT }
                }
                text {
                    bind_style: hint_style
                    { status_text }
                }
            }
        }
    };
    let page: NodeId = view! {
        EuvPage {
            title: GAME3D_TITLE.to_string()
            subtitle: GAME3D_SUBTITLE.to_string()
            tokens: tokens
            { main_card }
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
