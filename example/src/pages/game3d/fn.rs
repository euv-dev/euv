use super::*;

/// Mounts the AAA 3D Open-World Engine page with live BVH ray tracing, runtime graphics settings, and `.obj`/`.gltf` model import.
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
    let g: ThemeGeometry = tokens.get_geometry();
    let p: ThemePalette = tokens.get_palette();
    let host: GameEngineHost = state.get_game3d_host().clone();
    let quality_sig: Signal<RenderQualityConfig> = state.get_engine3d_quality();
    let preset_idx: Signal<usize> = state.get_engine3d_preset_idx();
    let rt_idx: Signal<usize> = state.get_engine3d_rt_idx();
    let res_scale: Signal<f32> = state.get_engine3d_res_scale();
    let time_sig: Signal<f32> = state.get_engine3d_time_of_day();
    let import_sig: Signal<u64> = state.get_engine3d_import_queue();
    let status_sig: Signal<String> = state.get_engine3d_import_status();
    let cam_mode_sig: Signal<u8> = state.get_engine3d_camera_mode();
    let viewport: NodeId = host.mount_viewport(
        Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Px(340.0))
            .border(g.get_border_width(), p.get_border())
            .radius(g.get_radius_md()),
    );
    let fs_3d_open: Signal<bool> = Signal::new(false);
    let fs_3d_portal: NodeId = mount_game_fullscreen_portal(
        fs_3d_open,
        &host,
        viewport,
        Some(cam_mode_sig),
        "Vice Boulevard 3D RT",
        tokens,
    );
    let res_slider: NodeId = view! {
        EuvSlider {
            value: res_scale
            min: 40.0
            max: 125.0
            tokens: tokens
        }
    };
    let sun_slider: NodeId = view! {
        EuvSlider {
            value: time_sig
            min: 6.0
            max: 23.0
            tokens: tokens
        }
    };
    let ctx: Context = current_context();
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let p_idx: usize = preset_idx.get();
            let preset: QualityPreset = match p_idx {
                0 => QualityPreset::Low,
                1 => QualityPreset::Medium,
                3 => QualityPreset::Ultra,
                4 => QualityPreset::Cinematic,
                _ => QualityPreset::High,
            };
            let rt: RayTracingMode = match rt_idx.get() {
                0 => RayTracingMode::Off,
                1 => RayTracingMode::ShadowsOnly,
                3 => RayTracingMode::FullPathTracedGi,
                _ => RayTracingMode::ShadowsAndReflections,
            };
            let scale_pct: f32 = res_scale.get();
            let mut cfg: RenderQualityConfig = RenderQualityConfig::from_preset(preset);
            cfg.set_ray_tracing(rt);
            cfg.set_resolution_scale((scale_pct / 100.0).clamp(0.40, 1.25));
            let _: bool = quality_sig.set_if_changed(cfg);
        })
    });
    let mut sync_host_id: NodeId = NodeId::default();
    let page: NodeId = view! {
        EuvPage {
            title: GAME3D_TITLE.to_string()
            subtitle: GAME3D_SUBTITLE.to_string()
            tokens: tokens
            EuvCard {
                title: GAME3D_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: GAME3D_CARD_SUB
                column {
                    node_ref: sync_host_id
                    style: {
                        width: Length::Percent(100.0)
                        gap: SPACE_MD
                    }
                    { viewport }
                    EuvActionRow {
                        { mount_game_control_button("Steer Left (A)", &host, KeyCode::ArrowLeft, false, tokens) }
                        { mount_game_control_button("Drive Fwd (W)", &host, KeyCode::ArrowUp, false, tokens) }
                        { mount_game_control_button("Reverse (S)", &host, KeyCode::ArrowDown, false, tokens) }
                        { mount_game_control_button("Steer Right (D)", &host, KeyCode::ArrowRight, false, tokens) }
                        EuvButton {
                            label: "Switch Camera".to_string()
                            tokens: tokens
                            secondary()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let next: u8 = (cam_mode_sig.get_untracked() + 1) % 4;
                                let _: bool = cam_mode_sig.set_if_changed(next);
                            }
                        }
                        EuvButton {
                            label: "Fullscreen 3D".to_string()
                            tokens: tokens
                            sm()
                            on_click: move |_: &UiEvent| {
                                let _: bool = fs_3d_open.set_if_changed(true);
                            }
                        }
                        EuvButton {
                            label: "Import .OBJ Monument".to_string()
                            tokens: tokens
                            secondary()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let cur: u64 = import_sig.get_untracked();
                                let next: u64 = if cur.is_multiple_of(2) { cur + 1 } else { cur + 2 };
                                let _: bool = import_sig.set_if_changed(next);
                            }
                        }
                        EuvButton {
                            label: "Import .glTF Tower".to_string()
                            tokens: tokens
                            outline()
                            sm()
                            on_click: move |_: &UiEvent| {
                                let cur: u64 = import_sig.get_untracked();
                                let next: u64 = if !cur.is_multiple_of(2) { cur + 1 } else { cur + 2 };
                                let _: bool = import_sig.set_if_changed(next);
                            }
                        }
                    }
                    text {
                        style: {
                            font_size: 12.0
                            color: p.get_muted_foreground()
                        }
                        { move || status_sig.get() }
                    }
                    EuvSegmented {
                        options: vec![
                            "Low".to_string(),
                            "Medium".to_string(),
                            "High".to_string(),
                            "Ultra".to_string(),
                            "Cinematic".to_string(),
                        ]
                        selected: preset_idx
                        tokens: tokens
                    }
                    EuvSegmented {
                        options: vec![
                            "RT Off".to_string(),
                            "RT Shadows".to_string(),
                            "RT Refl".to_string(),
                            "RT Full GI".to_string(),
                        ]
                        selected: rt_idx
                        tokens: tokens
                    }
                    EuvField {
                        label: "Runtime Render Resolution Scale (%)".to_string()
                        control: res_slider
                        tokens: tokens
                    }
                    EuvField {
                        label: "Time of Day / Sun Lighting (6h Dawn -> 17h Sunset -> 22h Night)".to_string()
                        control: sun_slider
                        tokens: tokens
                    }
                    { fs_3d_portal }
                }
            }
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
