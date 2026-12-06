use super::*;

/// Computes real live outputs from `euv-core`'s `modeling` kit (SDF CSG Marching Cubes, Terrain, L-System Tree, Catmull-Clark Subdiv, and QEM LOD decimation).
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Structured live geometry metrics from `modeling`.
#[must_use]
fn evaluate_modeling_kit_live() -> Vec<EuvDescriptionItem> {
    let csg_sdf: SdfNode = SdfNode::Subtract(
        Box::new(SdfNode::SmoothUnion {
            left: Box::new(SdfNode::Sphere { radius: 0.72 }),
            right: Box::new(SdfNode::RoundedBox {
                half_extents: Vec3::splat(0.55),
                radius: 0.12,
            }),
            k: 0.18,
        }),
        Box::new(SdfNode::Cylinder {
            radius: 0.34,
            half_height: 1.0,
        }),
    );
    let csg_bounds: AxisAlignedBox3D = AxisAlignedBox3D::new(Vec3::splat(-1.1), Vec3::splat(1.1));
    let csg_mesh: Mesh3D = marching_cubes_to_mesh(&csg_sdf, csg_bounds, [14, 14, 14]);
    let mut terrain_cfg: TerrainConfig = TerrainConfig::alpine(42);
    let _: &mut TerrainConfig = terrain_cfg.set_grid_x(24).set_grid_z(24);
    let mut terrain: HeightfieldTerrain = HeightfieldTerrain::generate(&terrain_cfg);
    terrain.apply_thermal_erosion(2, 0.75);
    let peak_h: f32 = terrain.sample_height(0.0, 0.0);
    let tree_cfg: ProceduralTreeConfig = ProceduralTreeConfig::default();
    let tree_res: ProceduralTreeResult = generate_procedural_tree(&tree_cfg, 7);
    let base_sphere: Mesh3D = icosphere(1.0, 1);
    let subdiv_mesh: Mesh3D = subdivide_catmull_clark(&base_sphere, 1);
    let lod_mesh: Mesh3D = decimate_mesh(&subdiv_mesh, 0.45);
    vec![
        EuvDescriptionItem::new(
            "SDF CSG Marching Cubes".to_string(),
            format!(
                "{} verts / {} tris",
                csg_mesh.get_vertices().len(),
                csg_mesh.get_indices().len()
            ),
        ),
        EuvDescriptionItem::new(
            "Heightfield Terrain (Alpine)".to_string(),
            format!("24x24 grid · center Y = {peak_h:.2}m"),
        ),
        EuvDescriptionItem::new(
            "L-System Procedural Tree".to_string(),
            format!(
                "{} trunk tris · {} foliage clusters",
                tree_res.get_branch_mesh().get_indices().len(),
                tree_res.get_foliage_mesh().get_indices().len()
            ),
        ),
        EuvDescriptionItem::new(
            "Catmull-Clark + QEM LOD".to_string(),
            format!(
                "{} -> {} -> {} tris",
                base_sphere.get_indices().len(),
                subdiv_mesh.get_indices().len(),
                lod_mesh.get_indices().len()
            ),
        ),
    ]
}

/// Computes real live outputs from `euv-core`'s `light_rig` kit (LTC Area Lights, Physical Sky Day/Night, Volumetric God-Rays, and PostFX).
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Structured live lighting & atmosphere readouts.
#[must_use]
fn evaluate_lighting_kit_live() -> Vec<EuvDescriptionItem> {
    let ltc: LtcAreaLightEvaluator = LtcAreaLightEvaluator::default();
    let rect_light: RigAreaLight3D = RigAreaLight3D::new_rect(
        Vec3::new(0.0, 3.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        Vec3::new(1.0, 0.96, 0.88),
        14.0,
        (2.4, 1.4),
        18.0,
    );
    let mat: PbrMaterial = PbrMaterial::default();
    let ltc_rad: Vec3 = ltc.evaluate_rect(
        &rect_light,
        Vec3::zero(),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.7, 0.7).normalize(),
        &mat,
    );
    let ltc_lum: f32 = postfx_rgb_luminance(ltc_rad.to_array());
    let mut cycle: DayNightCycle3D = DayNightCycle3D::new(12.5, 37.7, 172.0);
    let (noon_zenith, _): (Vec3, Vec3) = cycle.zenith_and_horizon_colors();
    cycle.set_time_hours(18.5);
    let (sunset_zenith, _): (Vec3, Vec3) = cycle.zenith_and_horizon_colors();
    let fog: VolumetricFogVolume3D = VolumetricFogVolume3D::new(8, 6, 8);
    let scatter: VolumetricScatterResult3D = fog.raymarch_with_shadow(
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(0.2, 0.15, 0.96).normalize(),
        40.0,
        Vec3::new(0.3, 0.45, 0.84).normalize(),
        Vec3::new(4.5, 3.8, 3.0),
        |_: Vec3| 1.0,
    );
    let mut postfx: PostFxPipeline3D = PostFxPipeline3D::new(16, 16, PostFxConfig3D::default());
    let hdr: Vec<[f32; 3]> = vec![[1.6, 1.1, 0.7]; 256];
    let out_rgba: &[u8] = postfx.process(hdr.as_slice(), 1.0 / 60.0);
    vec![
        EuvDescriptionItem::new(
            "LTC Rect Area Light".to_string(),
            format!("Irradiance lum = {ltc_lum:.3} (Heitz GGX LUT)"),
        ),
        EuvDescriptionItem::new(
            "Physical Sky Day/Night".to_string(),
            format!(
                "Noon {:.2} vs Sunset {:.2} zenith lum",
                postfx_rgb_luminance(noon_zenith.to_array()),
                postfx_rgb_luminance(sunset_zenith.to_array())
            ),
        ),
        EuvDescriptionItem::new(
            "Volumetric Mie God-Rays".to_string(),
            format!(
                "Transmittance {:.3} · In-scatter {:.3}",
                scatter.get_transmittance(),
                postfx_rgb_luminance(scatter.get_in_scattered_radiance().to_array())
            ),
        ),
        EuvDescriptionItem::new(
            "PostFX AgX + Karis Bloom".to_string(),
            format!(
                "Zero-alloc {} bytes · RGB({},{},{})",
                out_rgba.len(),
                out_rgba[0],
                out_rgba[1],
                out_rgba[2]
            ),
        ),
    ]
}

/// Computes real live outputs from `euv-core`'s `algorithms` kit (A*/JPS, FlowField, ORCA, WFC, Boids, IK, GJK+EPA, and Verlet Cloth).
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Structured live algorithm verification readouts.
#[must_use]
fn evaluate_algorithms_kit_live() -> Vec<EuvDescriptionItem> {
    let mut grid: GridPathfinder = GridPathfinder::new(16, 16);
    for row in 3..13usize {
        grid.set_blocked(GridCoord::new(8, row), true);
    }
    let start: GridCoord = GridCoord::new(1, 8);
    let goal: GridCoord = GridCoord::new(14, 8);
    let astar_len: usize = grid
        .find_path_astar(start, goal, GridConnectivity::EightWay)
        .map(|res: GridPathResult| res.get_path().len())
        .unwrap_or(0);
    let jps_len: usize = grid
        .find_path_jps(start, goal, GridConnectivity::EightWay)
        .map(|res: GridPathResult| res.get_path().len())
        .unwrap_or(0);
    let mut flow: FlowFieldGrid = FlowFieldGrid::new(12, 12, 1.0, Vec2::new(0.0, 0.0));
    flow.build_for_goals(&[GridCoord::new(10, 10)]);
    let flow_dir: Vec2 = flow.direction_at_cell(GridCoord::new(1, 1));
    let mut orca: OrcaCrowdSolver = OrcaCrowdSolver::new(OrcaCrowdConfig::default());
    let a0: usize = orca.add_agent(OrcaAgent2D::new(Vec2::new(-2.0, 0.0), 0.4, 2.0));
    let a1: usize = orca.add_agent(OrcaAgent2D::new(Vec2::new(2.0, 0.0), 0.4, 2.0));
    orca.set_preferred_velocity(a0, Vec2::new(2.0, 0.0));
    orca.set_preferred_velocity(a1, Vec2::new(-2.0, 0.0));
    orca.step(1.0 / 60.0);
    let mut wfc_rules: WfcRuleSet = WfcRuleSet::new(3);
    for a in 0..3usize {
        for b in 0..3usize {
            if a.abs_diff(b) <= 1 {
                wfc_rules.allow_all_directions(a, b);
            }
        }
    }
    let wfc_ok: bool = WfcSolver2D::new(wfc_rules.clone())
        .solve(8, 8, 99)
        .map(|res: WfcResult2D| res.is_valid(&wfc_rules))
        .unwrap_or(false);
    let mut boids: BoidsFlockSolver = BoidsFlockSolver::new(BoidsConfig::default(), 17);
    for idx in 0..12usize {
        let angle: f32 = (idx as f32) * 0.5;
        let _: usize = boids.add_agent(BoidsAgent3D::new(
            Vec3::new(angle.cos() * 3.0, 1.0, angle.sin() * 3.0),
            Vec3::new(-angle.sin(), 0.0, angle.cos()),
            6.0,
            12.0,
        ));
    }
    boids.step(1.0 / 60.0);
    let ik_res: IkTwoBoneResult = IkSolver3D::solve_two_bone(
        Vec3::zero(),
        1.0,
        1.0,
        Vec3::new(1.2, 0.8, 0.0),
        Vec3::new(0.0, 1.0, 1.0),
    );
    let mut gjk: GjkEpaSolver3D = GjkEpaSolver3D::new();
    let contact_depth: f32 = gjk
        .solve_penetration(
            &ConvexShape3D::Sphere {
                center: Vec3::zero(),
                radius: 1.0,
            },
            &ConvexShape3D::Sphere {
                center: Vec3::new(1.3, 0.0, 0.0),
                radius: 1.0,
            },
        )
        .map(|c: GjkEpaContact3D| c.get_depth())
        .unwrap_or(0.0);
    let mut cloth: VerletClothSolver = VerletClothSolver::new(6, 6, 0.25, Vec3::new(0.0, 3.0, 0.0));
    cloth.step(1.0 / 60.0);
    vec![
        EuvDescriptionItem::new(
            "A* / JPS / FlowField".to_string(),
            format!(
                "A* {astar_len} · JPS {jps_len} steps · Flow ({:.2}, {:.2})",
                flow_dir.get_x(),
                flow_dir.get_y()
            ),
        ),
        EuvDescriptionItem::new(
            "ORCA Crowd & Boids Flock".to_string(),
            format!(
                "ORCA {} agents · Boids {} agents stepped",
                orca.get_agents().len(),
                boids.get_agents().len()
            ),
        ),
        EuvDescriptionItem::new(
            "WFC 8x8 Procedural Tilemap".to_string(),
            format!("Adjacency valid = {wfc_ok}"),
        ),
        EuvDescriptionItem::new(
            "2-Bone IK / GJK+EPA / Cloth".to_string(),
            format!(
                "IK err {:.4}m · EPA depth {:.2}m · {} cloth nodes",
                ik_res.get_error(),
                contact_depth,
                cloth.get_particles().len()
            ),
        ),
    ]
}

/// Returns lazily cached live outputs from `euv-core`'s `modeling` kit so revisiting `/engine-sandbox` incurs zero repeated geometry work.
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Cached live geometry metrics from `modeling`.
#[must_use]
fn cached_modeling_kit_items() -> Vec<EuvDescriptionItem> {
    static CACHE: OnceLock<Vec<EuvDescriptionItem>> = OnceLock::new();
    CACHE.get_or_init(evaluate_modeling_kit_live).clone()
}

/// Returns lazily cached live outputs from `euv-core`'s `light_rig` kit so revisiting `/engine-sandbox` incurs zero repeated lighting work.
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Cached live lighting & atmosphere readouts.
#[must_use]
fn cached_lighting_kit_items() -> Vec<EuvDescriptionItem> {
    static CACHE: OnceLock<Vec<EuvDescriptionItem>> = OnceLock::new();
    CACHE.get_or_init(evaluate_lighting_kit_live).clone()
}

/// Returns lazily cached live outputs from `euv-core`'s `algorithms` kit so revisiting `/engine-sandbox` incurs zero repeated solver work.
///
/// # Returns
///
/// - `Vec<EuvDescriptionItem>` - Cached live algorithm verification readouts.
#[must_use]
fn cached_algorithms_kit_items() -> Vec<EuvDescriptionItem> {
    static CACHE: OnceLock<Vec<EuvDescriptionItem>> = OnceLock::new();
    CACHE.get_or_init(evaluate_algorithms_kit_live).clone()
}

/// Mounts the `/engine-sandbox` live 3D Modeling, Raytracing, Fluid, Lighting & Game Algorithms Studio composed purely from `euv-ui` components.
///
/// # Arguments
///
/// - `&ShowcaseState` - Shared reactive showcase state.
/// - `ThemeTokens` - Active design tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted `/engine-sandbox` showcase page handle.
pub fn mount_engine_sandbox_page(_state: &ShowcaseState, tokens: ThemeTokens) -> NodeId {
    let rt_preset_idx: Signal<usize> = Signal::new(0);
    let rt_mode_idx: Signal<usize> = Signal::new(0);
    let rt_denoiser: Signal<bool> = Signal::new(true);
    let rt_preset_sig: Signal<EuvRaytracePreset> = Signal::new(EuvRaytracePreset::CornellBox);
    let rt_mode_sig: Signal<RtIntegratorMode> = Signal::new(RtIntegratorMode::PathTrace);
    let rt_stats_sig: Signal<RaytraceStats> = Signal::new(RaytraceStats::default());
    let fluid_solver_idx: Signal<usize> = Signal::new(0);
    let ocean_preset_idx: Signal<usize> = Signal::new(1);
    let fluid_solver_sig: Signal<EuvFluidSolverKind> =
        Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let ocean_preset_sig: Signal<OceanPreset> = Signal::new(OceanPreset::CoastalSwell);
    let fluid_status_sig: Signal<String> = Signal::new(String::new());
    let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        let _: Effect = Effect::new(move || {
            let next: EuvRaytracePreset = match rt_preset_idx.get() {
                1 => EuvRaytracePreset::GlassGallery,
                2 => EuvRaytracePreset::LitOutdoor,
                _ => EuvRaytracePreset::CornellBox,
            };
            let _: bool = rt_preset_sig.set_if_changed(next);
        });
        let _: Effect = Effect::new(move || {
            let next: RtIntegratorMode = match rt_mode_idx.get() {
                1 => RtIntegratorMode::Whitted,
                2 => RtIntegratorMode::Rtao,
                3 => RtIntegratorMode::HybridPreview,
                _ => RtIntegratorMode::PathTrace,
            };
            let _: bool = rt_mode_sig.set_if_changed(next);
        });
        let _: Effect = Effect::new(move || {
            let next: EuvFluidSolverKind = match fluid_solver_idx.get() {
                1 => EuvFluidSolverKind::SphLiquid,
                2 => EuvFluidSolverKind::MacDye,
                _ => EuvFluidSolverKind::OceanBuoyancy,
            };
            let _: bool = fluid_solver_sig.set_if_changed(next);
        });
        Effect::new(move || {
            let next: OceanPreset = match ocean_preset_idx.get() {
                0 => OceanPreset::CalmLagoon,
                2 => OceanPreset::OpenOcean,
                3 => OceanPreset::StormyGale,
                _ => OceanPreset::CoastalSwell,
            };
            let _: bool = ocean_preset_sig.set_if_changed(next);
        })
    });
    let rt_viewport: NodeId = EuvRaytraceViewport::new(tokens)
        .preset_sig(rt_preset_sig)
        .integrator_sig(rt_mode_sig)
        .denoiser_sig(rt_denoiser)
        .stats_sig(rt_stats_sig)
        .title(SANDBOX_RT_STAGE_TITLE)
        .mount();
    let fluid_viewport: NodeId = EuvFluidViewport::new(tokens)
        .solver_sig(fluid_solver_sig)
        .ocean_preset_sig(ocean_preset_sig)
        .status_sig(fluid_status_sig)
        .title(SANDBOX_FLUID_STAGE_TITLE)
        .mount();
    let fluid_section: NodeId = EuvSection::new(SANDBOX_SEC_FLUID_TITLE.to_string(), tokens)
        .subtitle(SANDBOX_SEC_FLUID_SUB)
        .child(fluid_viewport)
        .mount();
    let init_rt: RaytraceStats = rt_stats_sig.get_untracked();
    let init_fluid_raw: String = fluid_status_sig.get_untracked();
    let init_rt_label: String = if init_rt.get_total_rays() > 0 {
        format!(
            "{:.1} spp · {} rays",
            init_rt.get_samples_per_pixel(),
            init_rt.get_total_rays()
        )
    } else {
        "HiDPI PathTrace · SVGF Ready".to_string()
    };
    let init_fluid_label: String = if init_fluid_raw.is_empty() {
        SANDBOX_DEFAULT_FLUID_STATUS.to_string()
    } else {
        init_fluid_raw
    };
    let active_tab_sig: Signal<usize> = Signal::new(0);
    let tab_labels: Vec<String> = vec![
        SANDBOX_TAB_MODELING.to_string(),
        SANDBOX_TAB_RAYTRACE.to_string(),
        SANDBOX_TAB_FLUID.to_string(),
        SANDBOX_TAB_LIGHTING.to_string(),
        SANDBOX_TAB_ALGO.to_string(),
    ];
    let tabs_node: NodeId = view! {
        EuvTabs {
            labels: tab_labels
            active: active_tab_sig
            tokens: tokens
        }
    };
    let build_tab_body = move || -> Vec<NodeId> {
        let items: Vec<EuvDescriptionItem> = match active_tab_sig.get() {
            1 => {
                let live_rt: RaytraceStats = rt_stats_sig.get();
                vec![
                    EuvDescriptionItem::new(
                        "Progressive Rays Traced".to_string(),
                        format!(
                            "{} rays ({} passes)",
                            live_rt.get_total_rays(),
                            live_rt.get_completed_passes()
                        ),
                    ),
                    EuvDescriptionItem::new(
                        "SVGF Spatial Denoiser".to_string(),
                        format!("{:.2} ms A-Trous pass", live_rt.get_denoise_ms()),
                    ),
                    EuvDescriptionItem::new(
                        "BVH + MIS Path Tracing".to_string(),
                        "TLAS/BLAS SAH + GGX VNDF + AgX Filmic".to_string(),
                    ),
                ]
            }
            2 => {
                let live_fluid: String = fluid_status_sig.get();
                let fluid_kernel_desc: String = if live_fluid.is_empty() {
                    SANDBOX_DEFAULT_FLUID_STATUS.to_string()
                } else {
                    live_fluid
                };
                vec![
                    EuvDescriptionItem::new("Active Fluid Kernel".to_string(), fluid_kernel_desc),
                    EuvDescriptionItem::new(
                        "Ocean Optical Profile".to_string(),
                        "JONSWAP/Gerstner + Beer-Lambert + Fresnel + SSS".to_string(),
                    ),
                    EuvDescriptionItem::new(
                        "Solvers Included".to_string(),
                        "OceanSurface3D · BuoyantHull3D · SphLiquidSolver3D · MacFluidGrid2D"
                            .to_string(),
                    ),
                ]
            }
            3 => cached_lighting_kit_items(),
            4 => cached_algorithms_kit_items(),
            _ => cached_modeling_kit_items(),
        };
        vec![
            EuvDescriptions::new(items, tokens)
                .columns(2)
                .bordered(true)
                .mount(),
        ]
    };
    let tab_host_style: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
    };
    let tab_body_host: NodeId = view! {
        column {
            style: tab_host_style
            bind_children: build_tab_body
        }
    };
    let kits_section: NodeId = EuvSection::new(SANDBOX_SEC_KITS_TITLE.to_string(), tokens)
        .subtitle(SANDBOX_SEC_KITS_SUB)
        .child(tabs_node)
        .child(tab_body_host)
        .mount();
    let rt_badge: NodeId = view! {
        EuvBadge {
            label: SANDBOX_TB_BADGE_RT.to_string()
            tone: EuvTone::Primary
            tokens: tokens
        }
    };
    let fluid_badge: NodeId = view! {
        EuvBadge {
            label: SANDBOX_TB_BADGE_FLUID.to_string()
            tone: EuvTone::Neutral
            tokens: tokens
        }
    };
    let rt_group: EuvPropertyGroup = EuvPropertyGroup::new(SANDBOX_GROUP_RT.to_string())
        .field(EuvPropertyField::enum_field(
            SANDBOX_PROP_SCENE,
            SANDBOX_RT_PRESET_OPTS
                .iter()
                .map(|s: &&str| (*s).to_string())
                .collect(),
            rt_preset_idx,
        ))
        .field(EuvPropertyField::enum_field(
            SANDBOX_PROP_INTEGRATOR,
            SANDBOX_RT_MODE_OPTS
                .iter()
                .map(|s: &&str| (*s).to_string())
                .collect(),
            rt_mode_idx,
        ))
        .field(EuvPropertyField::bool_field(SANDBOX_PROP_SVGF, rt_denoiser));
    let fluid_group: EuvPropertyGroup = EuvPropertyGroup::new(SANDBOX_GROUP_FLUID.to_string())
        .field(EuvPropertyField::enum_field(
            SANDBOX_PROP_FLUID_SOLVER,
            SANDBOX_FLUID_SOLVER_OPTS
                .iter()
                .map(|s: &&str| (*s).to_string())
                .collect(),
            fluid_solver_idx,
        ))
        .field(EuvPropertyField::enum_field(
            SANDBOX_PROP_OCEAN_STATE,
            SANDBOX_OCEAN_PRESET_OPTS
                .iter()
                .map(|s: &&str| (*s).to_string())
                .collect(),
            ocean_preset_idx,
        ));
    let studio_telemetry: Vec<EuvDescriptionItem> = vec![
        EuvDescriptionItem::new(SANDBOX_TEL_RT_KEY.to_string(), init_rt_label),
        EuvDescriptionItem::new(SANDBOX_TEL_FLUID_KEY.to_string(), init_fluid_label),
        EuvDescriptionItem::new(
            SANDBOX_TEL_CONTROLS_KEY.to_string(),
            SANDBOX_TEL_CONTROLS_VAL.to_string(),
        ),
    ];
    let studio_root: NodeId = EuvSceneStudio::new(SANDBOX_TITLE.to_string(), rt_viewport, tokens)
        .subtitle(SANDBOX_SUBTITLE)
        .eyebrow(SANDBOX_EYEBROW)
        .badge(SANDBOX_BADGE)
        .toolbar_left_item(rt_badge)
        .toolbar_right_item(fluid_badge)
        .inspector_title(SANDBOX_INSPECTOR_TITLE)
        .inspector_groups(vec![rt_group, fluid_group])
        .telemetry_title(SANDBOX_TELEMETRY_TITLE)
        .telemetry_items(studio_telemetry)
        .section(fluid_section)
        .section(kits_section)
        .mount();
    current_context().get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(studio_root, sync_scope);
        },
        (),
    );
    studio_root
}
