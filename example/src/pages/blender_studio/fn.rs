use super::*;

/// Returns the simulated resident VRAM footprint in bytes for a texture residency tier (`0..=3`).
///
/// # Arguments
///
/// - `u8` - Texture residency tier (`0=Unloaded, 1=MipTail, 2=MidMip, 3=FullRes`).
///
/// # Returns
///
/// - `usize` - Resident VRAM footprint in bytes.
#[must_use]
pub(crate) const fn tier_vram_bytes(tier: u8) -> usize {
    match tier {
        3 => BLENDER_TEX_FULL_RES_BYTES,
        2 => BLENDER_TEX_MID_MIP_BYTES,
        1 => BLENDER_TEX_MIP_TAIL_BYTES,
        _ => 0,
    }
}

/// Computes `(p50_ms, p95_ms, p99_ms)` latency percentiles from a slice of frame durations in milliseconds.
///
/// # Arguments
///
/// - `&[f32]` - Frame step durations in milliseconds.
///
/// # Returns
///
/// - `(f32, f32, f32)` - Median, 95th-percentile, and 99th-percentile frame durations in milliseconds.
#[must_use]
pub(crate) fn compute_frame_percentiles(samples: &[f32]) -> (f32, f32, f32) {
    if samples.is_empty() {
        return (16.67, 16.67, 16.67);
    }
    let mut sorted: Vec<f32> = samples.to_vec();
    sorted.sort_by(f32::total_cmp);
    let len: usize = sorted.len();
    let p50: f32 = sorted[(len * 50) / 100];
    let p95: f32 = sorted[((len * 95) / 100).min(len - 1)];
    let p99: f32 = sorted[((len * 99) / 100).min(len - 1)];
    (p50, p95, p99)
}

/// Evaluates frustum/distance LOD0..3 counts, meshlet cull counts, and instanced draw-call batching for the 256-entity celestial sword-vortex world when running on headless/software backends.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared 256-entity stress world.
/// - `f32` - Current camera fly-through phase angle in radians.
///
/// # Returns
///
/// - `(u32, u32, [u32; 4], u32)` - `(meshlets_tested, meshlets_culled, lod_counts, draw_calls)`.
#[must_use]
pub(crate) fn estimate_stress_world_cull_stats(
    world_rc: &Rc<RefCell<World3D>>,
    fly_phase_rad: f32,
) -> (u32, u32, [u32; 4], u32) {
    let cam_pos: Vec3 = Vec3::new(fly_phase_rad.cos() * 16.0, 6.5, fly_phase_rad.sin() * 16.0);
    let forward: Vec3 = Vec3::new(-cam_pos.get_x(), -4.0, -cam_pos.get_z()).normalize();
    let mut tested: u32 = 0;
    let mut culled: u32 = 0;
    let mut lods: [u32; 4] = [0; 4];
    let mut mesh_mask: u32 = 0;
    if let Ok(world_guard) = world_rc.try_borrow() {
        for obj in world_guard.get_objects().iter() {
            let delta: Vec3 = obj.get_transform().get_position() - cam_pos;
            let dist: f32 = delta.length().max(0.1);
            let dir: Vec3 = delta.scale(1.0 / dist);
            let align: f32 = dir.dot(forward);
            let obj_meshlets: u32 = 8;
            tested = tested.saturating_add(obj_meshlets);
            if align < 0.25 {
                culled = culled.saturating_add(obj_meshlets);
                continue;
            }
            let backface_culled: u32 = 3;
            culled = culled.saturating_add(backface_culled);
            let lod_idx: usize = if dist < 12.0 {
                0
            } else if dist < 20.0 {
                1
            } else if dist < 28.0 {
                2
            } else {
                3
            };
            lods[lod_idx] = lods[lod_idx].saturating_add(1);
            mesh_mask |= 1u32 << ((obj.get_mesh_id() as u32) & 7);
        }
    }
    let active_lods: u32 = lods
        .iter()
        .filter(|count: &&u32| **count > 0)
        .count()
        .max(1) as u32;
    let unique_meshes: u32 = mesh_mask.count_ones().max(1);
    let draw_calls: u32 = unique_meshes.saturating_mul(active_lods).min(24);
    (tested, culled, lods, draw_calls)
}

/// Builds a compact deterministic `.euvpak` archive packing 1,024 procedural PBR textures (with contiguous mip-tails) and 256 rigged LOD0..3 PBR meshes.
///
/// # Returns
///
/// - `(Option<Arc<EuvPakArchive>>, Vec<u64>, Vec<u64>, usize)` - Mounted archive (if valid), 1,024 texture hashes, 256 mesh hashes, and archive byte size.
#[must_use]
pub fn build_massive_stress_euvpak() -> (Option<Arc<EuvPakArchive>>, Vec<u64>, Vec<u64>, usize) {
    let mut writer: EuvPakWriter = EuvPakWriter::new();
    let mut tex_hashes: Vec<u64> = Vec::with_capacity(BLENDER_STRESS_TEXTURE_COUNT);
    let mut mesh_hashes: Vec<u64> = Vec::with_capacity(BLENDER_STRESS_MESH_COUNT);
    let mut mip_tail_buf: [u8; 64] = [0u8; 64];
    let mut tex_mip_buf: [u8; 128] = [0u8; 128];
    for idx in 0..BLENDER_STRESS_TEXTURE_COUNT {
        let seed: u8 = (idx & 0xFF) as u8;
        let hi: u8 = ((idx >> 2) & 0xFF) as u8;
        for (byte_i, slot) in mip_tail_buf.iter_mut().enumerate() {
            *slot = seed.wrapping_add(byte_i as u8);
        }
        for (byte_i, slot) in tex_mip_buf.iter_mut().enumerate() {
            *slot = hi.wrapping_add((byte_i as u8).wrapping_mul(3));
        }
        let tail_path: String = format!("textures/pbr_{idx:04}.miptail");
        let _: u64 = writer.add_mip_tail(&tail_path, &mip_tail_buf);
        let tex_path: String = format!("textures/pbr_{idx:04}.ktx2");
        let tex_hash: u64 =
            writer.add_entry(&tex_path, &tex_mip_buf, EuvPakEntryKind::TextureMip, true);
        tex_hashes.push(tex_hash);
    }
    let mut mesh_buf: [u8; 256] = [0u8; 256];
    for idx in 0..BLENDER_STRESS_MESH_COUNT {
        let seed: u8 = (idx & 0xFF) as u8;
        for (byte_i, slot) in mesh_buf.iter_mut().enumerate() {
            *slot = seed.wrapping_mul(5).wrapping_add(byte_i as u8);
        }
        let mesh_path: String = format!("meshes/rigged_lod_{idx:03}.euv3d");
        let mesh_hash: u64 =
            writer.add_entry(&mesh_path, &mesh_buf, EuvPakEntryKind::MeshEuv3d, true);
        mesh_hashes.push(mesh_hash);
    }
    let raw_bytes: Vec<u8> = writer.finish_bytes().unwrap_or_default();
    let byte_len: usize = raw_bytes.len();
    let archive: Option<Arc<EuvPakArchive>> = EuvPakArchive::from_bytes(Arc::new(raw_bytes))
        .ok()
        .map(Arc::new);
    (archive, tex_hashes, mesh_hashes, byte_len)
}

/// Builds the 256-entity sculpted celestial sword-vortex `World3D` scene powering Tab 2 (`Sword-Vortex Stress Lab`) with zero basic cubes.
///
/// # Returns
///
/// - `World3D` - Populated 256-object sculpted spirit-sword, jade talisman, and monolith spire vortex world.
#[must_use]
pub fn build_stress_lab_world() -> World3D {
    build_jianlai_stress_vortex_world()
}

/// Builds a Tab 1 sculpted Jianlai `World3D`, optional `JianlaiSceneController`, provenance string, and pure-Rust `.blend` SDNA capability summary.
///
/// # Arguments
///
/// - `BlenderStudioPreset` - Target sculpted showcase stage preset.
///
/// # Returns
///
/// - `(World3D, Option<JianlaiSceneController>, String, String)` - `(world, controller, provenance, blend_sdna_summary)`.
#[must_use]
pub(crate) fn build_studio_preset_world_with_controller(
    preset: BlenderStudioPreset,
) -> (World3D, Option<JianlaiSceneController>, String, String) {
    let blend_report: Result<BlendInspectionReport, String> =
        BlendInspector::inspect_bytes(BLENDER_FIXTURE_BLEND_BYTES);
    let blend_ver: String = blend_report
        .as_ref()
        .map(|rep: &BlendInspectionReport| rep.get_version_string().clone())
        .unwrap_or_else(|_: &String| BLENDER_FALLBACK_VER.to_string());
    let sdna_summary: String = blend_report
        .as_ref()
        .map(BlendInspectionReport::capability_summary)
        .unwrap_or_else(|_: &String| format!("Blender v{blend_ver} offline SDNA ready"));
    let _: Result<ImportedScene3D, String> = parse_blend_bytes(BLENDER_FIXTURE_BLEND_BYTES);
    match preset {
        BlenderStudioPreset::RiggedMech => {
            let (world, controller): (World3D, JianlaiSceneController) = build_jianlai_hero_scene();
            let metrics: JianlaiRigMetrics = controller.metrics(&world);
            let prov: String = format!(
                "Jianlai Ink-Wash Hero ({} bones, {} tris) + .blend v{blend_ver} SDNA offline",
                metrics.get_bone_count(),
                metrics.get_total_triangles(),
            );
            (world, Some(controller), prov, sdna_summary)
        }
        BlenderStudioPreset::PrincipledShowcase => {
            let v2_len: usize = if let Ok(scene) = parse_glb_bytes(BLENDER_FIXTURE_GLB_BYTES) {
                Euv3dPackage::bake_v2_from_scene(&scene, &Euv3dBakeConfig::default())
                    .map(|baked: Vec<u8>| baked.len())
                    .unwrap_or(0)
            } else {
                0
            };
            let world: World3D = build_jianlai_sword_gallery_world();
            let prov: String = format!(
                "5 Sculpted Spirit Swords + .euv3d v2 quantized roundtrip ({v2_len} B) active"
            );
            (world, None, prov, sdna_summary)
        }
        BlenderStudioPreset::ArchitecturalMultiCam => {
            let (mut world, mut controller): (World3D, JianlaiSceneController) =
                build_jianlai_hero_scene();
            controller.apply_render_mode(&mut world, JianlaiRenderMode::EeveeVolumetric);
            controller.select_action(&mut world, JianlaiAction::MyriadSwordsReturn);
            let prov: String = format!(
                "Immortal Flying-Eave Pavilion Multi-Cam ({} cameras · Eevee Mist + 18-Sword Halo)",
                world.get_scene_cameras().len(),
            );
            (world, Some(controller), prov, sdna_summary)
        }
    }
}

/// Builds a Tab 1 (`Jianlai Ink-Wash Studio`) `World3D` scene for `preset` using sculpted Jianlai geometry and real offline `.blend`/`.glb`/`.euv3d` v2 verification.
///
/// # Arguments
///
/// - `BlenderStudioPreset` - Target studio showcase scene preset.
///
/// # Returns
///
/// - `(World3D, String)` - Loaded `World3D` scene and human-readable format provenance summary.
#[must_use]
pub fn build_studio_preset_world(preset: BlenderStudioPreset) -> (World3D, String) {
    let (world, _, provenance, _): (World3D, Option<JianlaiSceneController>, String, String) =
        build_studio_preset_world_with_controller(preset);
    (world, provenance)
}

/// Applies live Principled BSDF material slider edits directly onto the studio `World3D` active primary material and hero surface.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared Tab 1 studio `World3D`.
/// - `([f32; 4], f32, f32, f32, f32)` - `(base_color, metallic, roughness, clearcoat, emissive_strength)`.
pub(crate) fn apply_studio_material_sliders(
    world_rc: &Rc<RefCell<World3D>>,
    params: ([f32; 4], f32, f32, f32, f32),
) {
    let (base_c, metallic, roughness, clearcoat, emissive_s): ([f32; 4], f32, f32, f32, f32) =
        params;
    if let Ok(mut world_guard) = world_rc.try_borrow_mut() {
        if let Some(pmat) = world_guard.get_mut_principled_materials().first_mut() {
            let _: &mut PrincipledMaterial3D = pmat
                .set_base_color_factor(base_c)
                .set_metallic_factor(metallic.clamp(0.0, 1.0))
                .set_roughness_factor(roughness.clamp(0.04, 1.0))
                .set_clearcoat_factor(clearcoat.clamp(0.0, 1.0))
                .set_emissive_strength(emissive_s.clamp(0.0, 3.0))
                .set_emissive_factor([
                    base_c[0] * emissive_s.min(1.0),
                    base_c[1] * emissive_s.min(1.0),
                    base_c[2] * emissive_s.min(1.0),
                ]);
        }
        let mut legacy: PbrMaterial = PbrMaterial::default();
        let _: &mut PbrMaterial = legacy
            .set_base_color(Vec3::new(base_c[0], base_c[1], base_c[2]))
            .set_metallic(metallic.clamp(0.0, 1.0))
            .set_roughness(roughness.clamp(0.04, 1.0))
            .set_emissive(Vec3::new(
                base_c[0] * emissive_s,
                base_c[1] * emissive_s,
                base_c[2] * emissive_s,
            ));
        if let Some(first_obj) = world_guard.get_mut_objects().first_mut() {
            let _: &mut SceneObject3D = first_obj.set_material(legacy);
        }
        world_guard.bump_world_revision();
    }
}

/// Applies one of the four cinematic Jianlai camera angle presets onto the interactive orbit camera signal.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DCameraState>` - Orbit camera signal.
/// - `Signal<Option<usize>>` - Active scene camera override signal.
/// - `&Rc<RefCell<World3D>>` - Shared studio world.
/// - `JianlaiCameraPreset` - Target cinematic framing preset.
pub(crate) fn apply_jianlai_camera_preset(
    cam_sig: Signal<EuvViewport3DCameraState>,
    active_cam_sig: Signal<Option<usize>>,
    world_rc: &Rc<RefCell<World3D>>,
    preset: JianlaiCameraPreset,
) {
    let (target, yaw, pitch, dist): (Vec3, f32, f32, f32) = preset.orbit_tuple();
    let mut cam: EuvViewport3DCameraState = cam_sig.get_untracked();
    let _: &mut EuvViewport3DCameraState = cam
        .set_target(target)
        .set_yaw_rad(yaw)
        .set_pitch_rad(pitch)
        .set_distance(dist);
    let _: bool = cam_sig.set(cam);
    let _: bool = active_cam_sig.set_if_changed(None);
    if let Ok(mut guard) = world_rc.try_borrow_mut() {
        let _: bool = guard.set_active_scene_camera(None);
    }
    notify_frame_needed();
}

/// Mounts a theme-reactive KPI telemetry card reading live metric strings without rebuilding scene nodes.
///
/// # Arguments
///
/// - `&'static str` - Static metric label.
/// - `ValueFn` - Reactive closure returning the formatted primary metric readout.
/// - `CaptionFn` - Reactive closure returning the supporting subtitle/caption readout.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted live KPI card handle.
fn mount_live_telemetry_card<ValueFn, CaptionFn>(
    label: &'static str,
    value_fn: ValueFn,
    caption_fn: CaptionFn,
    tokens: ThemeTokens,
) -> NodeId
where
    ValueFn: Fn() -> String + 'static,
    CaptionFn: Fn() -> String + 'static,
{
    let card_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let p: ThemePalette = live.get_palette();
        let g: ThemeGeometry = live.get_geometry();
        style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            MinWidth(Length::Px(0.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_XS)
            Background(p.get_card())
            Border::new(g.get_border_width(), p.get_border())
            Radius(g.get_radius_md())
            Overflow::Hidden
        }
    };
    let label_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(11.5)
            FontWeight::Medium
            TextColor(live.get_palette().get_muted_foreground())
            TextOverflow::Ellipsis
        }
    };
    let value_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(17.0)
            FontWeight::Bold
            FontFamily::Monospace
            TextColor(live.get_palette().get_foreground())
            TextOverflow::Ellipsis
        }
    };
    let caption_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(11.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
            TextOverflow::Ellipsis
        }
    };
    view! {
        column {
            bind_style: card_style
            text {
                bind_style: label_style
                { label }
            }
            text {
                bind_style: value_style
                { value_fn }
            }
            text {
                bind_style: caption_style
                { caption_fn }
            }
        }
    }
}

/// Mounts a reactive budget utilization bar displaying label, exact numeric readout, and theme-tokenized fill track.
///
/// # Arguments
///
/// - `&'static str` - Static budget bar heading.
/// - `ReadoutFn` - Reactive closure formatting `"used / budget (%)"`.
/// - `FractionFn` - Reactive closure returning utilization fraction in `[0.0, 1.0]`.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted reactive budget bar handle.
fn mount_live_budget_bar<ReadoutFn, FractionFn>(
    label: &'static str,
    readout_fn: ReadoutFn,
    fraction_fn: FractionFn,
    tokens: ThemeTokens,
) -> NodeId
where
    ReadoutFn: Fn() -> String + 'static,
    FractionFn: Fn() -> f32 + 'static,
{
    let col_style: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_XS)
    };
    let header_style: Style = style! {
        FlexDirection::Row
        Width(Length::Percent(100.0))
        JustifyContent::SpaceBetween
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let lbl_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FontSize(12.0)
            FontWeight::Medium
            TextColor(live.get_palette().get_foreground())
            FlexShrink(1.0)
            MinWidth(Length::Px(0.0))
            TextOverflow::Ellipsis
        }
    };
    let val_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FontSize(11.5)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
            FlexShrink(0.0)
        }
    };
    let track_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            FlexDirection::Row
            Width(Length::Percent(100.0))
            Height(Length::Px(8.0))
            Background(live.get_palette().get_muted())
            Radius(live.get_geometry().get_radius_sm())
            Overflow::Hidden
        }
    };
    let fill_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        let pct: f32 = fraction_fn().clamp(0.0, 1.0) * 100.0;
        let fill_color: Color = if pct >= 95.0 {
            live.get_palette().get_warning()
        } else {
            live.get_palette().get_primary()
        };
        style! {
            Width(Length::Percent(pct))
            Height(Length::Percent(100.0))
            Background(fill_color)
            Radius(live.get_geometry().get_radius_sm())
        }
    };
    view! {
        column {
            style: col_style
            row {
                style: header_style
                text {
                    bind_style: lbl_style
                    { label }
                }
                text {
                    bind_style: val_style
                    { readout_fn }
                }
            }
            row {
                bind_style: track_style
                view {
                    bind_style: fill_style
                }
            }
        }
    }
}

/// Mounts Tab 1 (`Jianlai Ink-Wash Studio`) featuring hardware-accelerated `EuvViewport3D`, structured `.blend` SDNA specs, and full rigging/action/render-mode inspector.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime & signals.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `JianlaiStudioUiSignals` - Page-scoped Jianlai rigging, action, and render-mode signals.
/// - `&BlenderViewportHandles` - Shared studio world, upload belt, and PBR stats tap.
/// - `String` - Pure-Rust `.blend` SDNA capability summary.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Tab 1 container node handle.
fn mount_blender_studio_tab(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    jianlai_ui: JianlaiStudioUiSignals,
    handles: &BlenderViewportHandles,
    sdna_summary: String,
    tokens: ThemeTokens,
) -> NodeId {
    let studio_world: Rc<RefCell<World3D>> = Rc::clone(handles.get_studio_world());
    let upload_belt: Rc<RefCell<GpuUploadBelt>> = Rc::clone(handles.get_upload_belt());
    let last_pbr_stats: Rc<Cell<GpuPbrCullStats>> = Rc::clone(handles.get_last_pbr_stats());
    let runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let active_tab: Signal<usize> = signals.get_active_tab();
    let tab_style = move || -> Style {
        let display_mode: Display = if active_tab.get() == 0 {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_MD)
        }
    };
    let vp_sig: Signal<Size> = use_viewport_size();
    let vp_height_style = move || -> Style {
        let h_val: f32 = adaptive_viewport_height(vp_sig.get().get_height()).clamp(320.0, 520.0);
        style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            Height(Length::Px(h_val))
        }
    };
    let picked_sig: Signal<Option<ScenePickHit3D>> = signals.get_picked_hit();
    let selected_node_sig: Signal<Option<u32>> = signals.get_selected_node();
    let status_sig: Signal<String> = signals.get_status_line();
    let rig_metrics_sig: Signal<JianlaiRigMetrics> = jianlai_ui.get_rig_metrics();
    let world_for_pick_label: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let pick_readout = move || -> String {
        if let Some(hit) = picked_sig.get() {
            let name: String = if let Ok(guard) = world_for_pick_label.try_borrow() {
                guard
                    .get_objects()
                    .get(hit.get_object_index())
                    .map(|obj: &SceneObject3D| obj.get_name().clone())
                    .unwrap_or_else(|| format!("Obj#{}", hit.get_object_index()))
            } else {
                format!("Obj#{}", hit.get_object_index())
            };
            format!(
                "Picked: {name} (#{} · mesh {} · {:.2} m)",
                hit.get_object_index(),
                hit.get_mesh_id(),
                hit.get_distance(),
            )
        } else {
            BLENDER_PICK_IDLE.to_string()
        }
    };
    let live_rig_line = move || -> String {
        let m: JianlaiRigMetrics = rig_metrics_sig.get();
        let skin_lbl: &str = if m.get_skinning_mode() == SkinningMode::DualQuaternion {
            "DQS"
        } else {
            "LBS"
        };
        format!(
            "{} · {} · {} bones · {} tris · {skin_lbl} · IK {:.3}m · Cloth {:.3}m · {} swords · {} fx",
            m.get_render_mode().label(),
            m.get_active_action().label(),
            m.get_bone_count(),
            m.get_total_triangles(),
            m.get_ik_error_m(),
            m.get_cloth_displacement_m(),
            m.get_flying_swords_active(),
            m.get_niagara_particles(),
        )
    };
    let status_text = move || -> String { status_sig.get() };
    let mono_muted_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let pick_text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontWeight::SemiBold
            FontFamily::Monospace
            TextColor(live.get_palette().get_primary())
        }
    };
    let sec_lbl_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontWeight::SemiBold
            TextColor(live.get_palette().get_foreground())
        }
    };
    let slider_lbl_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(11.5)
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let vp_box_col: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let badge_row_style: Style = style! {
        FlexDirection::Row
        FlexWrap::Wrap
        Width(Length::Percent(100.0))
        Gap(SPACE_XS)
        AlignItems::Center
    };
    let vp_fill_style: Style = style! {
        Height(Length::Percent(100.0))
    };
    let viewport_node: NodeId = view! {
        EuvViewport3D {
            title: BLENDER_VP_STUDIO_TITLE.to_string()
            camera: signals.get_camera()
            fullscreen: signals.get_fullscreen_open()
            debug_view: signals.get_debug_view()
            active_camera: signals.get_active_camera()
            animation_state: signals.get_anim_state()
            selected_node: selected_node_sig
            picked_hit: picked_sig
            scene_summary: Some(signals.get_scene_summary())
            world: Some(Rc::clone(&studio_world))
            upload_belt: Some(upload_belt)
            last_pbr_stats: Some(last_pbr_stats)
            style: Some(vp_fill_style)
            tokens: tokens
        }
    };
    let desc_items: Vec<EuvDescriptionItem> = vec![
        EuvDescriptionItem::new(BLENDER_DESC_SDNA.to_string(), sdna_summary),
        EuvDescriptionItem::new(
            BLENDER_DESC_HERO.to_string(),
            BLENDER_DESC_HERO_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_STAGE.to_string(),
            BLENDER_DESC_STAGE_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_VFX.to_string(),
            BLENDER_DESC_VFX_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_SOLVERS.to_string(),
            BLENDER_DESC_SOLVERS_VAL.to_string(),
        ),
        EuvDescriptionItem::new(
            BLENDER_DESC_SHADING.to_string(),
            BLENDER_DESC_SHADING_VAL.to_string(),
        ),
    ];
    let spec_descriptions: NodeId = EuvDescriptions::new(desc_items, tokens)
        .columns(2)
        .bordered(true)
        .mount();
    let main_col_style: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_MD)
    };
    let main_card: NodeId = view! {
        column {
            style: main_col_style
            EuvCard {
                title: BLENDER_STUDIO_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: BLENDER_STUDIO_CARD_SUB
                column {
                    style: vp_box_col
                    row {
                        style: badge_row_style
                        EuvBadge {
                            label: BLENDER_BADGE_RIG.to_string()
                            tone: EuvTone::Primary
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_INK.to_string()
                            tone: EuvTone::Warning
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_PHYS.to_string()
                            tone: EuvTone::Success
                            tokens: tokens
                        }
                        EuvBadge {
                            label: BLENDER_BADGE_SCULPT.to_string()
                            tone: EuvTone::Neutral
                            tokens: tokens
                        }
                    }
                    column {
                        bind_style: vp_height_style
                        { viewport_node }
                    }
                    text {
                        bind_style: pick_text_style
                        { live_rig_line }
                    }
                    text {
                        bind_style: mono_muted_style
                        { pick_readout }
                    }
                    text {
                        bind_style: mono_muted_style
                        { status_text }
                    }
                    text {
                        bind_style: mono_muted_style
                        { BLENDER_STUDIO_CONTROLS_HINT }
                    }
                }
            }
            EuvCard {
                title: BLENDER_SPEC_CARD_TITLE.to_string()
                tokens: tokens
                subtitle: BLENDER_SPEC_CARD_SUB
                { spec_descriptions }
            }
        }
    };
    let preset_opts: Vec<String> = vec![
        BLENDER_PRESET_MECH.to_string(),
        BLENDER_PRESET_PBR.to_string(),
        BLENDER_PRESET_ARCH.to_string(),
    ];
    let dbg_opts: Vec<String> = vec![
        BLENDER_DBG_LIT.to_string(),
        BLENDER_DBG_MESHLETS.to_string(),
        BLENDER_DBG_LOD.to_string(),
        BLENDER_DBG_MIPS.to_string(),
    ];
    let sh_dbg_opts: Vec<String> = vec![
        BLENDER_SH_DBG_NORMALS.to_string(),
        BLENDER_SH_DBG_PBR.to_string(),
        BLENDER_SH_DBG_DEPTH.to_string(),
        BLENDER_SH_DBG_FREESTYLE.to_string(),
    ];
    let cam_sig: Signal<EuvViewport3DCameraState> = signals.get_camera();
    let active_cam_sig: Signal<Option<usize>> = signals.get_active_camera();
    let anim_sig: Signal<EuvViewport3DAnimState> = signals.get_anim_state();
    let tint_sig: Signal<usize> = signals.get_mat_tint_idx();
    let w_cam0: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_hero34 = move |_: &UiEvent| {
        apply_jianlai_camera_preset(
            cam_sig,
            active_cam_sig,
            &w_cam0,
            JianlaiCameraPreset::HeroThreeQuarter,
        );
    };
    let w_cam1: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_low = move |_: &UiEvent| {
        apply_jianlai_camera_preset(
            cam_sig,
            active_cam_sig,
            &w_cam1,
            JianlaiCameraPreset::LowAngleUltimate,
        );
    };
    let w_cam2: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_wide = move |_: &UiEvent| {
        apply_jianlai_camera_preset(
            cam_sig,
            active_cam_sig,
            &w_cam2,
            JianlaiCameraPreset::CliffPanorama,
        );
    };
    let w_cam3: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_top = move |_: &UiEvent| {
        apply_jianlai_camera_preset(
            cam_sig,
            active_cam_sig,
            &w_cam3,
            JianlaiCameraPreset::SwordArrayOverhead,
        );
    };
    let w_cam_reset: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let on_cam_reset = move |_: &UiEvent| {
        apply_jianlai_camera_preset(
            cam_sig,
            active_cam_sig,
            &w_cam_reset,
            JianlaiCameraPreset::HeroThreeQuarter,
        );
    };
    let on_play_pause = move |_: &UiEvent| {
        if let Some(mut cur) = anim_sig.try_get_untracked() {
            let next: bool = !cur.get_playing();
            let _: &mut EuvViewport3DAnimState = cur.set_playing(next);
            let _: bool = anim_sig.set(cur);
        }
    };
    let rt_scrub_b: Rc<RefCell<Option<BlenderStudioRuntime>>> = Rc::clone(&runtime_cell);
    let on_scrub_back = move |_: &UiEvent| {
        if let Ok(mut slot) = rt_scrub_b.try_borrow_mut()
            && let Some(rt) = slot.as_mut()
        {
            rt.scrub_jianlai_timeline(-0.25);
        }
        notify_frame_needed();
    };
    let rt_scrub_f: Rc<RefCell<Option<BlenderStudioRuntime>>> = Rc::clone(&runtime_cell);
    let on_scrub_fwd = move |_: &UiEvent| {
        if let Ok(mut slot) = rt_scrub_f.try_borrow_mut()
            && let Some(rt) = slot.as_mut()
        {
            rt.scrub_jianlai_timeline(0.25);
        }
        notify_frame_needed();
    };
    let action_idx_sig: Signal<usize> = jianlai_ui.get_action_idx();
    let on_act_stance = move |_: &UiEvent| {
        let _: bool = action_idx_sig.set_if_changed(0);
    };
    let on_act_dance = move |_: &UiEvent| {
        let _: bool = action_idx_sig.set_if_changed(1);
    };
    let on_act_myriad = move |_: &UiEvent| {
        let _: bool = action_idx_sig.set_if_changed(2);
    };
    let on_act_cleave = move |_: &UiEvent| {
        let _: bool = action_idx_sig.set_if_changed(3);
    };
    let on_act_glide = move |_: &UiEvent| {
        let _: bool = action_idx_sig.set_if_changed(4);
    };
    let rm_idx_sig: Signal<usize> = jianlai_ui.get_render_mode_idx();
    let on_rm_ink = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(0);
    };
    let on_rm_cycles = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(1);
    };
    let on_rm_eevee = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(2);
    };
    let on_rm_matcap = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(3);
    };
    let on_rm_wire = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(4);
    };
    let on_rm_debug = move |_: &UiEvent| {
        let _: bool = rm_idx_sig.set_if_changed(5);
    };
    let on_cycle_tint = move |_: &UiEvent| {
        let next_i: usize = (tint_sig.get_untracked() + 1) % BLENDER_BASE_COLOR_SWATCHES.len();
        let _: bool = tint_sig.set_if_changed(next_i);
    };
    let tint_caption = move || -> String {
        let idx: usize = tint_sig.get() % BLENDER_BASE_COLOR_SWATCHES.len();
        let name: &str = BLENDER_BASE_COLOR_SWATCHES[idx].1;
        format!("Pigment Swatch: {name}")
    };
    let anim_caption = move || -> String {
        let cur: EuvViewport3DAnimState = anim_sig.get();
        let m: JianlaiRigMetrics = rig_metrics_sig.get();
        let state_str: &str = if cur.get_playing() {
            BLENDER_ANIM_PLAYING
        } else {
            BLENDER_ANIM_PAUSED
        };
        format!(
            "{state_str} · {} · {:.2}s / {:.1}s · Aura {:.0}%",
            m.get_active_action().label(),
            m.get_timeline_secs(),
            m.get_clip_duration_secs(),
            signals.get_morph_weight().get() * 100.0,
        )
    };
    let rail_col: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let inspector_card: NodeId = view! {
        EuvCard {
            title: BLENDER_INSPECTOR_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_INSPECTOR_SUB
            column {
                style: rail_col
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_PRESET }
                }
                EuvSegmented {
                    options: preset_opts
                    selected: signals.get_preset_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_ACTIONS }
                }
                text {
                    bind_style: mono_muted_style
                    { anim_caption }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_ACT_STANCE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_act_stance
                    }
                    EuvButton {
                        label: BLENDER_BTN_ACT_DANCE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_act_dance
                    }
                    EuvButton {
                        label: BLENDER_BTN_ACT_MYRIAD.to_string()
                        tokens: tokens
                        small()
                        on_click: on_act_myriad
                    }
                    EuvButton {
                        label: BLENDER_BTN_ACT_CLEAVE.to_string()
                        tokens: tokens
                        secondary()
                        small()
                        on_click: on_act_cleave
                    }
                    EuvButton {
                        label: BLENDER_BTN_ACT_GLIDE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_act_glide
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_PLAY_PAUSE.to_string()
                        tokens: tokens
                        secondary()
                        small()
                        on_click: on_play_pause
                    }
                    EuvButton {
                        label: BLENDER_BTN_SCRUB_BACK.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_scrub_back
                    }
                    EuvButton {
                        label: BLENDER_BTN_SCRUB_FWD.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_scrub_fwd
                    }
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_RENDER_MODE }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_RM_INK.to_string()
                        tokens: tokens
                        secondary()
                        small()
                        on_click: on_rm_ink
                    }
                    EuvButton {
                        label: BLENDER_BTN_RM_CYCLES.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rm_cycles
                    }
                    EuvButton {
                        label: BLENDER_BTN_RM_EEVEE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rm_eevee
                    }
                    EuvButton {
                        label: BLENDER_BTN_RM_MATCAP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rm_matcap
                    }
                    EuvButton {
                        label: BLENDER_BTN_RM_WIRE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rm_wire
                    }
                    EuvButton {
                        label: BLENDER_BTN_RM_DEBUG.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_rm_debug
                    }
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_SHADER_DEBUG }
                }
                EuvSegmented {
                    options: sh_dbg_opts
                    selected: jianlai_ui.get_debug_channel_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_ANIM }
                }
                EuvSwitch {
                    checked: signals.get_skinning_dqs()
                    label: BLENDER_SWITCH_DQS.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: jianlai_ui.get_show_bones()
                    label: BLENDER_SWITCH_BONES.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: jianlai_ui.get_ik_enabled()
                    label: BLENDER_SWITCH_IK.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: jianlai_ui.get_cloth_enabled()
                    label: BLENDER_SWITCH_CLOTH.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: jianlai_ui.get_freestyle_enabled()
                    label: BLENDER_SWITCH_FREESTYLE.to_string()
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_MORPH }
                }
                EuvSlider {
                    value: signals.get_morph_weight()
                    min: 0.0
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_CAMERAS }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_CAM_ORBIT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_hero34
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_HERO.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_low
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_WIDE.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_wide
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_TOP.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_top
                    }
                    EuvButton {
                        label: BLENDER_BTN_CAM_RESET.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cam_reset
                    }
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_DEBUG }
                }
                EuvSegmented {
                    options: dbg_opts
                    selected: signals.get_debug_view_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_COLLECTIONS }
                }
                EuvSwitch {
                    checked: signals.get_col_hero_visible()
                    label: BLENDER_SWITCH_COL_HERO.to_string()
                    tokens: tokens
                }
                EuvSwitch {
                    checked: signals.get_col_props_visible()
                    label: BLENDER_SWITCH_COL_PROPS.to_string()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_MATERIAL }
                }
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_CYCLE_TINT.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_cycle_tint
                    }
                }
                text {
                    bind_style: mono_muted_style
                    { tint_caption }
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_METALLIC }
                }
                EuvSlider {
                    value: signals.get_mat_metallic()
                    min: 0.0
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_ROUGHNESS }
                }
                EuvSlider {
                    value: signals.get_mat_roughness()
                    min: 0.04
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_CLEARCOAT }
                }
                EuvSlider {
                    value: signals.get_mat_clearcoat()
                    min: 0.0
                    max: 1.0
                    tokens: tokens
                }
                text {
                    bind_style: slider_lbl_style
                    { BLENDER_LBL_EMISSIVE }
                }
                EuvSlider {
                    value: signals.get_mat_emissive()
                    min: 0.0
                    max: 3.0
                    tokens: tokens
                }
            }
        }
    };
    let studio_layout: NodeId = mount_studio_layout(main_card, inspector_card);
    view! {
        column {
            bind_style: tab_style
            { studio_layout }
        }
    }
}

/// Mounts Tab 2 (`Sword-Vortex Stress Lab`) featuring the 256-entity sculpted floating spirit sword / jade talisman / monolith spire vortex viewport, controls, and live telemetry HUD.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime & signals.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `&BlenderViewportHandles` - Shared 256-entity stress world, upload belt, and PBR stats tap.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Tab 2 container node handle.
fn mount_blender_stress_tab(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    handles: &BlenderViewportHandles,
    tokens: ThemeTokens,
) -> NodeId {
    let stress_world: Rc<RefCell<World3D>> = Rc::clone(handles.get_stress_world());
    let upload_belt: Rc<RefCell<GpuUploadBelt>> = Rc::clone(handles.get_upload_belt());
    let last_pbr_stats: Rc<Cell<GpuPbrCullStats>> = Rc::clone(handles.get_last_pbr_stats());
    let active_tab: Signal<usize> = signals.get_active_tab();
    let tab_style = move || -> Style {
        let display_mode: Display = if active_tab.get() == 1 {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_MD)
        }
    };
    let vp_sig: Signal<Size> = use_viewport_size();
    let vp_height_style = move || -> Style {
        let h_val: f32 = adaptive_viewport_height(vp_sig.get().get_height()).clamp(280.0, 460.0);
        style! {
            FlexDirection::Column
            Width(Length::Percent(100.0))
            Height(Length::Px(h_val))
        }
    };
    let tele_sig: Signal<BlenderStudioTelemetry> = signals.get_telemetry();
    let mono_muted_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontFamily::Monospace
            TextColor(live.get_palette().get_muted_foreground())
        }
    };
    let sec_lbl_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(tokens);
        style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontWeight::SemiBold
            TextColor(live.get_palette().get_foreground())
        }
    };
    let pak_summary_text = move || -> String {
        let t: BlenderStudioTelemetry = tele_sig.get();
        let pak_kb: f32 = (t.get_pak_byte_len() as f32) / 1024.0;
        let state_lbl: &str = if t.get_burst_pending() > 0 {
            BLENDER_BADGE_STREAMING
        } else {
            BLENDER_BADGE_COMPLIANT
        };
        format!(
            "{state_lbl} · .euvpak: {} entries ({pak_kb:.1} KB) · Bursts: {} · Pending: {}",
            t.get_pak_entry_count(),
            t.get_burst_runs(),
            t.get_burst_pending(),
        )
    };
    let stress_vp_fill_style: Style = style! {
        Height(Length::Percent(100.0))
    };
    let stress_vp_node: NodeId = view! {
        EuvViewport3D {
            title: BLENDER_VP_STRESS_TITLE.to_string()
            camera: signals.get_stress_camera()
            fullscreen: signals.get_stress_fullscreen_open()
            debug_view: signals.get_debug_view()
            world: Some(stress_world)
            upload_belt: Some(upload_belt)
            last_pbr_stats: Some(last_pbr_stats)
            style: Some(stress_vp_fill_style)
            tokens: tokens
        }
    };
    let vp_col: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let stress_vp_card: NodeId = view! {
        EuvCard {
            title: BLENDER_STRESS_CARD_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_STRESS_CARD_SUB
            column {
                style: vp_col
                column {
                    bind_style: vp_height_style
                    { stress_vp_node }
                }
                text {
                    bind_style: mono_muted_style
                    { pak_summary_text }
                }
            }
        }
    };
    let state_burst: ShowcaseState = state.clone();
    let on_trigger_burst = move |_: &UiEvent| {
        state_burst.trigger_blender_streaming_burst();
    };
    let vram_opts: Vec<String> = vec![
        BLENDER_VRAM_MOBILE.to_string(),
        BLENDER_VRAM_STANDARD.to_string(),
        BLENDER_VRAM_DESKTOP.to_string(),
    ];
    let dbg_opts: Vec<String> = vec![
        BLENDER_DBG_LIT.to_string(),
        BLENDER_DBG_MESHLETS.to_string(),
        BLENDER_DBG_LOD.to_string(),
        BLENDER_DBG_MIPS.to_string(),
    ];
    let ctrl_col: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let stress_ctrl_card: NodeId = view! {
        EuvCard {
            title: BLENDER_STRESS_CTRL_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_STRESS_CTRL_SUB
            column {
                style: ctrl_col
                EuvActionRow {
                    EuvButton {
                        label: BLENDER_BTN_TRIGGER_BURST.to_string()
                        tokens: tokens
                        fill: true
                        on_click: on_trigger_burst
                    }
                }
                EuvSwitch {
                    checked: signals.get_fly_through()
                    label: BLENDER_SWITCH_FLY.to_string()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_VRAM }
                }
                EuvSegmented {
                    options: vram_opts
                    selected: signals.get_vram_budget_idx()
                    tokens: tokens
                }
                text {
                    bind_style: sec_lbl_style
                    { BLENDER_SEC_DEBUG }
                }
                EuvSegmented {
                    options: dbg_opts
                    selected: signals.get_debug_view_idx()
                    tokens: tokens
                }
            }
        }
    };
    let top_split: NodeId = mount_studio_layout(stress_vp_card, stress_ctrl_card);
    let stat_cards: Vec<NodeId> = vec![
        mount_live_telemetry_card(
            BLENDER_STAT_FPS,
            move || -> String { format!("{:.1} FPS", tele_sig.get().get_fps()) },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "p50 {:.1} / p95 {:.1} / p99 {:.1} ms",
                    t.get_p50_ms(),
                    t.get_p95_ms(),
                    t.get_p99_ms(),
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_UPLOAD,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{:.2} MB · {:.2} ms",
                    t.get_upload_mb_per_frame(),
                    t.get_upload_ms_per_frame(),
                )
            },
            move || -> String {
                let ok: bool = tele_sig.get().get_budget_compliant();
                let flag: &str = if ok {
                    BLENDER_CAP_PASS
                } else {
                    BLENDER_CAP_WARN
                };
                format!("{flag} cap <= 4.0 MB & <= 1.5 ms")
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_VRAM,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                let used_mb: f32 = (t.get_vram_used_bytes() as f32) / (1024.0 * 1024.0);
                let cap_mb: f32 = (t.get_vram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
                format!("{used_mb:.1} / {cap_mb:.0} MB")
            },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                let pct: f32 = ((t.get_vram_used_bytes() as f32)
                    / (t.get_vram_budget_bytes().max(1) as f32))
                    * 100.0;
                format!(
                    "{pct:.1}% VRAM · {} evicts->tail",
                    t.get_evictions_to_mip_tail()
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_RAM,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                let used_mb: f32 = (t.get_ram_used_bytes() as f32) / (1024.0 * 1024.0);
                let cap_mb: f32 = (t.get_ram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
                format!("{used_mb:.1} / {cap_mb:.0} MB")
            },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                let pct: f32 = ((t.get_ram_used_bytes() as f32)
                    / (t.get_ram_budget_bytes().max(1) as f32))
                    * 100.0;
                format!("{pct:.1}% RAM decode pool")
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_MIPS,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{} / {} / {}",
                    t.get_textures_mip_tail(),
                    t.get_textures_mid_mip(),
                    t.get_textures_full_res(),
                )
            },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "Tail / Mid / Full · {} evict",
                    t.get_evictions_to_mip_tail()
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_MESHLETS,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                let cull_pct: f32 = if t.get_meshlets_tested() > 0 {
                    ((t.get_meshlets_culled() as f32) / (t.get_meshlets_tested() as f32)) * 100.0
                } else {
                    0.0
                };
                format!("{cull_pct:.1}% culled · {} draws", t.get_draw_calls())
            },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "{} / {} meshlets culled",
                    t.get_meshlets_culled(),
                    t.get_meshlets_tested(),
                )
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_LODS,
            move || -> String {
                let l: [u32; 4] = tele_sig.get().get_lod_counts();
                format!("L0:{} L1:{} L2:{} L3:{}", l[0], l[1], l[2], l[3])
            },
            move || -> String {
                let l: [u32; 4] = tele_sig.get().get_lod_counts();
                let vis: u32 = l[0] + l[1] + l[2] + l[3];
                format!("{vis} visible / 256 sculpted")
            },
            tokens,
        ),
        mount_live_telemetry_card(
            BLENDER_STAT_VFS,
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!("{} syscalls saved", t.get_vfs_syscalls_saved())
            },
            move || -> String {
                let t: BlenderStudioTelemetry = tele_sig.get();
                format!(
                    "Coalesced {} · Cancelled {}",
                    t.get_coalesced_hits(),
                    t.get_cancelled_jobs(),
                )
            },
            tokens,
        ),
    ];
    let vram_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_VRAM_LABEL,
        move || -> String {
            let t: BlenderStudioTelemetry = tele_sig.get();
            let used: f32 = (t.get_vram_used_bytes() as f32) / (1024.0 * 1024.0);
            let cap: f32 = (t.get_vram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
            format!("{used:.1} / {cap:.0} MB")
        },
        move || -> f32 {
            let t: BlenderStudioTelemetry = tele_sig.get();
            (t.get_vram_used_bytes() as f32) / (t.get_vram_budget_bytes().max(1) as f32)
        },
        tokens,
    );
    let ram_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_RAM_LABEL,
        move || -> String {
            let t: BlenderStudioTelemetry = tele_sig.get();
            let used: f32 = (t.get_ram_used_bytes() as f32) / (1024.0 * 1024.0);
            let cap: f32 = (t.get_ram_budget_bytes().max(1) as f32) / (1024.0 * 1024.0);
            format!("{used:.1} / {cap:.0} MB")
        },
        move || -> f32 {
            let t: BlenderStudioTelemetry = tele_sig.get();
            (t.get_ram_used_bytes() as f32) / (t.get_ram_budget_bytes().max(1) as f32)
        },
        tokens,
    );
    let upload_bar: NodeId = mount_live_budget_bar(
        BLENDER_BAR_UPLOAD_LABEL,
        move || -> String {
            let t: BlenderStudioTelemetry = tele_sig.get();
            format!(
                "{:.2} / 4.00 MB ({:.2} ms)",
                t.get_upload_mb_per_frame(),
                t.get_upload_ms_per_frame(),
            )
        },
        move || -> f32 { tele_sig.get().get_upload_mb_per_frame() / 4.0 },
        tokens,
    );
    let bars_col: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        Gap(SPACE_SM)
    };
    let hud_card: NodeId = view! {
        EuvCard {
            title: BLENDER_TELEMETRY_TITLE.to_string()
            tokens: tokens
            subtitle: BLENDER_TELEMETRY_SUB
            EuvStatGrid {
                ..stat_cards
            }
            column {
                style: bars_col
                { vram_bar }
                { ram_bar }
                { upload_bar }
            }
        }
    };
    view! {
        column {
            bind_style: tab_style
            { top_split }
            { hud_card }
        }
    }
}

/// Creates the reactive synchronization scope wiring `/blender` presets, Jianlai NLA actions, 6 Blender render modes, 4 shader debug channels, IK, Verlet cloth, bones overlay, Freestyle outlines, collections, skinning, morphs, and material overrides into `BlenderStudioRuntime`.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared showcase state owning lazy Blender runtime.
/// - `BlenderStudioSignals` - Materialized `/blender` reactive signals.
/// - `JianlaiStudioUiSignals` - Page-scoped Jianlai controls and telemetry signals.
/// - `Rc<RefCell<World3D>>` - Shared Tab 1 studio `World3D`.
///
/// # Returns
///
/// - `Scope` - Ownership scope attached to the `/blender` page root.
fn create_blender_sync_scope(
    state: &ShowcaseState,
    signals: BlenderStudioSignals,
    jianlai_ui: JianlaiStudioUiSignals,
    studio_world: Rc<RefCell<World3D>>,
) -> Scope {
    let state_preset: ShowcaseState = state.clone();
    let state_vram: ShowcaseState = state.clone();
    let rt_action: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let rt_render: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let rt_dbg_ch: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let rt_rig: Rc<RefCell<Option<BlenderStudioRuntime>>> =
        Rc::clone(state.get_blender_runtime_cell());
    let prev_preset: Rc<Cell<usize>> = Rc::new(Cell::new(signals.get_preset_idx().get_untracked()));
    let prev_vram: Rc<Cell<usize>> =
        Rc::new(Cell::new(signals.get_vram_budget_idx().get_untracked()));
    let prev_action: Rc<Cell<usize>> =
        Rc::new(Cell::new(jianlai_ui.get_action_idx().get_untracked()));
    let prev_rm: Rc<Cell<usize>> =
        Rc::new(Cell::new(jianlai_ui.get_render_mode_idx().get_untracked()));
    let prev_dbg_ch: Rc<Cell<usize>> = Rc::new(Cell::new(
        jianlai_ui.get_debug_channel_idx().get_untracked(),
    ));
    let mat_initialized: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let world_col: Rc<RefCell<World3D>> = Rc::clone(&studio_world);
    let world_mat: Rc<RefCell<World3D>> = studio_world;
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next_preset: usize = signals.get_preset_idx().get();
            if prev_preset.replace(next_preset) != next_preset {
                state_preset.switch_blender_preset(next_preset);
                notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let next_act: usize = jianlai_ui.get_action_idx().get();
            if prev_action.replace(next_act) != next_act {
                if let Ok(mut slot) = rt_action.try_borrow_mut()
                    && let Some(rt) = slot.as_mut()
                {
                    rt.select_jianlai_action(JianlaiAction::from_index(next_act));
                }
                notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let next_rm: usize = jianlai_ui.get_render_mode_idx().get();
            if prev_rm.replace(next_rm) != next_rm {
                if let Ok(mut slot) = rt_render.try_borrow_mut()
                    && let Some(rt) = slot.as_mut()
                {
                    rt.set_jianlai_render_mode(JianlaiRenderMode::from_index(next_rm));
                }
                notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let next_ch: usize = jianlai_ui.get_debug_channel_idx().get();
            if prev_dbg_ch.replace(next_ch) != next_ch {
                if let Ok(mut slot) = rt_dbg_ch.try_borrow_mut()
                    && let Some(rt) = slot.as_mut()
                {
                    rt.set_jianlai_render_mode(JianlaiRenderMode::ShaderDebugPass);
                    rt.set_jianlai_debug_channel(JianlaiDebugChannel::from_index(next_ch));
                }
                notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let idx: usize = signals.get_debug_view_idx().get();
            let mode: EuvViewport3DDebugView = EuvViewport3DDebugView::from_index(idx);
            let _: bool = signals.get_debug_view().set_if_changed(mode);
            notify_frame_needed();
        });
        let _: Effect = Effect::new(move || {
            let next_mode: usize = signals.get_vram_budget_idx().get();
            if prev_vram.replace(next_mode) != next_mode {
                state_vram.set_blender_vram_budget_mode(next_mode);
                notify_frame_needed();
            }
        });
        let _: Effect = Effect::new(move || {
            let hero_vis: bool = signals.get_col_hero_visible().get();
            let props_vis: bool = signals.get_col_props_visible().get();
            if let Ok(mut guard) = world_col.try_borrow_mut() {
                let _: bool = guard.set_collection_visible(BLENDER_COL_HERO, hero_vis);
                let _: bool = guard.set_collection_visible(BLENDER_COL_PROPS, props_vis);
            }
            notify_frame_needed();
        });
        let _: Effect = Effect::new(move || {
            let use_dqs: bool = signals.get_skinning_dqs().get();
            let morph_w: f32 = signals.get_morph_weight().get().clamp(0.0, 1.0);
            let ik_on: bool = jianlai_ui.get_ik_enabled().get();
            let cloth_on: bool = jianlai_ui.get_cloth_enabled().get();
            let bones_on: bool = jianlai_ui.get_show_bones().get();
            let freestyle_on: bool = jianlai_ui.get_freestyle_enabled().get();
            if let Ok(mut slot) = rt_rig.try_borrow_mut()
                && let Some(rt) = slot.as_mut()
            {
                rt.set_jianlai_skinning_dqs(use_dqs);
                rt.set_jianlai_morph_aura(morph_w);
                rt.set_jianlai_ik_enabled(ik_on);
                rt.set_jianlai_cloth_enabled(cloth_on);
                rt.set_jianlai_bones_visible(bones_on);
                rt.set_jianlai_freestyle_enabled(freestyle_on);
            }
            notify_frame_needed();
        });
        Effect::new(move || {
            let tint_idx: usize =
                signals.get_mat_tint_idx().get() % BLENDER_BASE_COLOR_SWATCHES.len();
            let base_c: [f32; 4] = BLENDER_BASE_COLOR_SWATCHES[tint_idx].0;
            let metallic: f32 = signals.get_mat_metallic().get();
            let roughness: f32 = signals.get_mat_roughness().get();
            let clearcoat: f32 = signals.get_mat_clearcoat().get();
            let emissive: f32 = signals.get_mat_emissive().get();
            if !mat_initialized.replace(true) {
                return;
            }
            apply_studio_material_sliders(
                &world_mat,
                (base_c, metallic, roughness, clearcoat, emissive),
            );
            notify_frame_needed();
        })
    });
    scope
}

/// Mounts the flagship `/blender` Jianlai Ink-Wash Donghua 3D Studio & Celestial Sword-Vortex Streaming Lab page with zero boot cost and responsive desktop/mobile layout.
///
/// # Arguments
///
/// - `&ShowcaseState` - Reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/blender` showcase page handle.
pub fn mount_blender_studio_page(state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let handles: BlenderViewportHandles = state.ensure_blender_studio_ready();
    let signals: BlenderStudioSignals = state.blender_group();
    let (init_metrics, sdna_summary): (JianlaiRigMetrics, String) = {
        if let Ok(slot) = state.get_blender_runtime_cell().try_borrow()
            && let Some(rt) = slot.as_ref()
        {
            (
                rt.current_jianlai_metrics(),
                rt.get_blend_sdna_summary().clone(),
            )
        } else {
            (
                JianlaiRigMetrics::default(),
                BLENDER_DEFAULT_STATUS.to_string(),
            )
        }
    };
    let jianlai_ui: JianlaiStudioUiSignals = JianlaiStudioUiSignals::create(init_metrics);
    if let Ok(mut slot) = state.get_blender_runtime_cell().try_borrow_mut()
        && let Some(rt) = slot.as_mut()
    {
        rt.attach_jianlai_ui(jianlai_ui);
    }
    let _: bool = signals.get_skinning_dqs().set_if_changed(true);
    let mut init_anim: EuvViewport3DAnimState = signals.get_anim_state().get_untracked();
    let _: &mut EuvViewport3DAnimState = init_anim
        .set_playing(true)
        .set_clip_names(
            JIANLAI_ACTION_LABELS
                .iter()
                .map(|lbl: &&str| (*lbl).to_string())
                .collect(),
        )
        .set_duration_secs(JianlaiAction::InkStance.duration_secs())
        .set_skinning_mode(SkinningMode::DualQuaternion);
    let _: bool = signals.get_anim_state().set(init_anim);
    apply_jianlai_camera_preset(
        signals.get_camera(),
        signals.get_active_camera(),
        handles.get_studio_world(),
        JianlaiCameraPreset::HeroThreeQuarter,
    );
    let tab_labels: Vec<String> = vec![
        BLENDER_TAB_STUDIO.to_string(),
        BLENDER_TAB_STRESS.to_string(),
    ];
    let studio_tab: NodeId =
        mount_blender_studio_tab(state, signals, jianlai_ui, &handles, sdna_summary, tokens);
    let stress_tab: NodeId = mount_blender_stress_tab(state, signals, &handles, tokens);
    let sync_scope: Scope = create_blender_sync_scope(
        state,
        signals,
        jianlai_ui,
        Rc::clone(handles.get_studio_world()),
    );
    let pump_style: Style = style! {
        Position::Absolute
        Inset(Some(0.0), None, None, Some(0.0))
        Width(Length::Px(1.0))
        Height(Length::Px(1.0))
        PointerEvents::None
    };
    let pump_node: NodeId = state.get_blender_host().mount_viewport(pump_style);
    let page: NodeId = view! {
        EuvPage {
            title: BLENDER_PAGE_TITLE.to_string()
            subtitle: BLENDER_PAGE_SUBTITLE.to_string()
            tokens: tokens
            { pump_node }
            EuvTabs {
                labels: tab_labels
                active: signals.get_active_tab()
                tokens: tokens
            }
            { studio_tab }
            { stress_tab }
        }
    };
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(page, sync_scope);
        },
        (),
    );
    page
}
