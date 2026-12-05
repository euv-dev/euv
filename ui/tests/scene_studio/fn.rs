use super::*;

#[test]
fn raytrace_viewport_presets_modes_orbit_and_single_fullscreen_button_work() {
    reset_reactive_runtime();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let preset_sig: Signal<EuvRaytracePreset> = Signal::new(EuvRaytracePreset::CornellBox);
    let mode_sig: Signal<RtIntegratorMode> = Signal::new(RtIntegratorMode::PathTrace);
    let denoiser_sig: Signal<bool> = Signal::new(true);
    let fs_sig: Signal<bool> = Signal::new(false);
    let stats_sig: Signal<RaytraceStats> = Signal::new(RaytraceStats::default());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).expect("app init");
    let root: NodeId = app.mount(move || {
        EuvRaytraceViewport::new(tokens)
            .preset_sig(preset_sig)
            .integrator_sig(mode_sig)
            .denoiser_sig(denoiser_sig)
            .fullscreen_sig(fs_sig)
            .stats_sig(stats_sig)
            .render_width(96)
            .render_height(54)
            .mount()
    });
    assert_ne!(root, NodeId::default());
    let _: FrameStats = app.step_frame().expect("frame 1");
    let first_stats: RaytraceStats = stats_sig.get_untracked();
    assert!(first_stats.get_total_rays() > 0);
    assert!(first_stats.get_completed_passes() >= 1);
    let button_labels: Vec<String> = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut labels: Vec<String> = Vec::new();
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if tree.is_node_visible(nid)
                        && let Some(a11y) = node.a11y_props_ref()
                        && a11y.get_role() == A11yRole::Button
                    {
                        labels.push(a11y.get_label().clone());
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            labels
        },
        Vec::new(),
    );
    assert_eq!(button_labels.len(), 1);
    let _: bool = preset_sig.set(EuvRaytracePreset::GlassGallery);
    let _: bool = mode_sig.set(RtIntegratorMode::Whitted);
    let _: bool = denoiser_sig.set(false);
    let _: FrameStats = app.step_frame().expect("frame 2");
    assert!(stats_sig.get_untracked().get_total_rays() > 0);
    assert_eq!(
        next_raytrace_integrator(RtIntegratorMode::PathTrace),
        RtIntegratorMode::Whitted
    );
    assert_eq!(
        next_raytrace_integrator(RtIntegratorMode::HybridPreview),
        RtIntegratorMode::PathTrace
    );
    assert_eq!(
        raytrace_preset_label(EuvRaytracePreset::LitOutdoor),
        "Lit Outdoor"
    );
    for _ in 0..3usize {
        let _: FrameStats = app.step_frame().expect("settle frame");
    }
    assert!(app.is_idle());
}

#[test]
fn fluid_viewport_switches_solvers_pulses_and_stays_idle_at_rest() {
    reset_reactive_runtime();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Material, ThemeMode::Light);
    let solver_sig: Signal<EuvFluidSolverKind> = Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let ocean_sig: Signal<OceanPreset> = Signal::new(OceanPreset::CoastalSwell);
    let fs_sig: Signal<bool> = Signal::new(false);
    let status_sig: Signal<String> = Signal::new(String::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).expect("app init");
    let root: NodeId = app.mount(move || {
        EuvFluidViewport::new(tokens)
            .solver_sig(solver_sig)
            .ocean_preset_sig(ocean_sig)
            .fullscreen_sig(fs_sig)
            .status_sig(status_sig)
            .mount()
    });
    assert_ne!(root, NodeId::default());
    let _: FrameStats = app.step_frame().expect("ocean frame");
    assert!(status_sig.get_untracked().contains("Ocean"));
    let _: bool = solver_sig.set(EuvFluidSolverKind::SphLiquid);
    let _: FrameStats = app.step_frame().expect("sph frame");
    assert!(status_sig.get_untracked().contains("PBF/SPH"));
    let _: bool = solver_sig.set(EuvFluidSolverKind::MacDye);
    let _: FrameStats = app.step_frame().expect("mac frame");
    assert!(status_sig.get_untracked().contains("MAC"));
    let _: bool = ocean_sig.set(OceanPreset::StormyGale);
    let _: bool = solver_sig.set(EuvFluidSolverKind::OceanBuoyancy);
    let _: FrameStats = app.step_frame().expect("storm frame");
    assert!(status_sig.get_untracked().contains("StormyGale"));
    for _ in 0..3usize {
        let _: FrameStats = app.step_frame().expect("settle frame");
    }
    assert!(app.is_idle());
}

#[test]
fn scene_studio_composes_scaffold_toolbar_inspector_and_descriptions() {
    reset_reactive_runtime();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let toggle_sig: Signal<bool> = Signal::new(true);
    let exposure_sig: Signal<f32> = Signal::new(1.25);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let mut app: App = App::headless(cfg).expect("app init");
    let root: NodeId = app.mount(move || {
        let rt_vp: NodeId = EuvRaytraceViewport::new(tokens)
            .render_width(80)
            .render_height(45)
            .mount();
        let chip: NodeId = view! {
            EuvBadge {
                label: "Path Tracing".to_string()
                tone: EuvTone::Primary
                tokens: tokens
            }
        };
        let group: EuvPropertyGroup = EuvPropertyGroup::new("Integrator".to_string())
            .field(EuvPropertyField::bool_field("SVGF Denoiser", toggle_sig))
            .field(EuvPropertyField::slider_field(
                "Exposure",
                exposure_sig,
                0.25,
                3.0,
                "EV",
            ));
        let telemetry: Vec<EuvDescriptionItem> = vec![
            EuvDescriptionItem::new("Engine".to_string(), "euv-core RaytraceSession".to_string()),
            EuvDescriptionItem::new("Tonemap".to_string(), "AgX Filmic".to_string()),
        ];
        EuvSceneStudio::new("3D Studio".to_string(), rt_vp, tokens)
            .subtitle("Declarative zero-boilerplate scene workspace")
            .eyebrow("ENGINE STUDIO")
            .badge("v0.56")
            .toolbar_left_item(chip)
            .inspector_groups(vec![group])
            .telemetry_items(telemetry)
            .mount()
    });
    assert_ne!(root, NodeId::default());
    let _: FrameStats = app.step_frame().expect("studio frame");
    let has_heading: bool = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if let NodeKind::Text(txt) = node.get_kind()
                        && txt == "3D Studio"
                    {
                        return true;
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            false
        },
        false,
    );
    assert!(has_heading);
    for _ in 0..3usize {
        let _: FrameStats = app.step_frame().expect("settle frame");
    }
    assert!(app.is_idle());
}
