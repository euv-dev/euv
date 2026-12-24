use super::*;

#[test]
fn raytrace_viewport_presets_modes_orbit_and_single_fullscreen_button_work() {
    ReactiveRuntime::reset();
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
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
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
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Material, ThemeMode::Light);
    let solver_sig: Signal<EuvFluidSolverKind> = Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let ocean_sig: Signal<OceanPreset> = Signal::new(OceanPreset::CoastalSwell);
    let fs_sig: Signal<bool> = Signal::new(false);
    let status_sig: Signal<String> = Signal::new(String::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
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
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Linear, ThemeMode::Dark);
    let toggle_sig: Signal<bool> = Signal::new(true);
    let exposure_sig: Signal<f32> = Signal::new(1.25);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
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

fn capture_first_canvas_image(app: &App, scale_factor: f32) -> ImageBuffer {
    let mut dl: DisplayList = DisplayList::default();
    let captured: Option<ImageBuffer> = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut stack: Vec<NodeId> = vec![tree.get_root()];
            while let Some(nid) = stack.pop() {
                if let Some(node) = tree.get_node(nid) {
                    if !tree.is_node_visible(nid) {
                        continue;
                    }
                    let is_canvas: bool = matches!(node.get_kind(), NodeKind::Canvas(_));
                    let bounds: Rect = node.get_layout_box().get_bounds();
                    if is_canvas {
                        let safe_bounds: Rect =
                            if bounds.get_width() >= 64.0 && bounds.get_height() >= 64.0 {
                                bounds
                            } else {
                                Rect::new(0.0, 0.0, 960.0, 540.0)
                            };
                        dl.reset(
                            Size::new(safe_bounds.get_width(), safe_bounds.get_height()),
                            scale_factor,
                        );
                        if let Some(node_mut) = tree.get_node_mut(nid)
                            && let Some(painter) = node_mut.get_mut_canvas_painter()
                        {
                            (painter.borrow_mut())(safe_bounds, &mut dl);
                        }
                        for cmd in dl.get_commands().iter() {
                            if let DrawCommand::Image { buffer, .. } = cmd {
                                return Some(buffer.clone());
                            }
                        }
                    }
                    stack.extend(tree.children_iter(nid));
                }
            }
            None
        },
        None,
    );
    captured.expect("expected DrawCommand::Image from viewport canvas")
}

fn assert_crisp_non_mosaic_image(img: &ImageBuffer, label: &str) {
    let w: usize = img.get_width() as usize;
    let h: usize = img.get_height() as usize;
    let px: &[u8] = img.get_pixels();
    assert!(
        w >= 480 && h >= 270,
        "{label}: expected crisp HiDPI resolution >= 480x270, got {w}x{h}"
    );
    assert_eq!(px.len(), w * h * 4);
    let mut sum_luma: f64 = 0.0;
    let mut sum_luma2: f64 = 0.0;
    let mut max_chroma: i32 = 0;
    let mut quad_lit: [usize; 4] = [0; 4];
    for y in 0..h {
        let qy: usize = usize::from(y >= h / 2);
        for x in 0..w {
            let base: usize = (y * w + x) * 4;
            let r: i32 = px[base] as i32;
            let g: i32 = px[base + 1] as i32;
            let b: i32 = px[base + 2] as i32;
            let a: u8 = px[base + 3];
            assert_eq!(a, 255, "{label}: expected opaque pixel alpha");
            let luma: f64 = 0.2126 * (r as f64) + 0.7152 * (g as f64) + 0.0722 * (b as f64);
            sum_luma += luma;
            sum_luma2 += luma * luma;
            let ch: i32 = r.max(g).max(b) - r.min(g).min(b);
            if ch > max_chroma {
                max_chroma = ch;
            }
            if r + g + b > 12 {
                let qx: usize = usize::from(x >= w / 2);
                quad_lit[qy * 2 + qx] += 1;
            }
        }
    }
    let total: f64 = (w * h) as f64;
    let mean: f64 = sum_luma / total;
    let std_dev: f64 = (sum_luma2 / total - mean * mean).max(0.0).sqrt();
    assert!(
        std_dev > 4.0,
        "{label}: expected rich luminance contrast std_dev > 4.0, got {std_dev:.2}"
    );
    assert!(
        max_chroma >= 20,
        "{label}: expected chromatic color variation >= 20, got {max_chroma}"
    );
    for (qi, &lit) in quad_lit.iter().enumerate() {
        assert!(
            lit > (w * h) / 16,
            "{label}: quadrant {qi} appears blank/unrendered ({lit} lit pixels)"
        );
    }
    let blocks_x: usize = w / 4;
    let blocks_y: usize = h / 4;
    let mut active_blocks: usize = 0;
    let mut flat_mosaic_blocks: usize = 0;
    let mut step1_sum: u64 = 0;
    let mut step4_sum: u64 = 0;
    let mut grad_samples: u64 = 0;
    for by in 0..blocks_y.saturating_sub(1) {
        for bx in 0..blocks_x.saturating_sub(1) {
            let x0: usize = bx * 4;
            let y0: usize = by * 4;
            let base0: usize = (y0 * w + x0) * 4;
            let r0: i32 = px[base0] as i32;
            let g0: i32 = px[base0 + 1] as i32;
            let b0: i32 = px[base0 + 2] as i32;
            let right_base: usize = (y0 * w + (x0 + 4)) * 4;
            let down_base: usize = ((y0 + 4) * w + x0) * 4;
            let diff_r: i32 = (r0 - px[right_base] as i32).abs()
                + (g0 - px[right_base + 1] as i32).abs()
                + (b0 - px[right_base + 2] as i32).abs();
            let diff_d: i32 = (r0 - px[down_base] as i32).abs()
                + (g0 - px[down_base + 1] as i32).abs()
                + (b0 - px[down_base + 2] as i32).abs();
            let px1_base: usize = (y0 * w + (x0 + 1)) * 4;
            let diff_1: i32 = (r0 - px[px1_base] as i32).abs()
                + (g0 - px[px1_base + 1] as i32).abs()
                + (b0 - px[px1_base + 2] as i32).abs();
            step1_sum += diff_1 as u64;
            step4_sum += diff_r as u64;
            grad_samples += 1;
            if diff_r.max(diff_d) < 6 {
                continue;
            }
            active_blocks += 1;
            let mut all_identical: bool = true;
            for dy in 0..4usize {
                for dx in 0..4usize {
                    let b_idx: usize = ((y0 + dy) * w + (x0 + dx)) * 4;
                    if px[b_idx] as i32 != r0
                        || px[b_idx + 1] as i32 != g0
                        || px[b_idx + 2] as i32 != b0
                    {
                        all_identical = false;
                        break;
                    }
                }
                if !all_identical {
                    break;
                }
            }
            if all_identical {
                flat_mosaic_blocks += 1;
            }
        }
    }
    assert!(
        active_blocks > 100,
        "{label}: expected > 100 active gradient blocks, got {active_blocks}"
    );
    let mosaic_ratio: f64 = (flat_mosaic_blocks as f64) / (active_blocks as f64);
    assert!(
        mosaic_ratio < 0.12,
        "{label}: detected blocky 4x4 mosaic duplication ({flat_mosaic_blocks}/{active_blocks} = {:.1}%)",
        mosaic_ratio * 100.0
    );
    assert!(
        grad_samples > 0 && step1_sum > 0 && step4_sum > 0,
        "{label}: expected smooth pixel-level gradients"
    );
}

#[test]
fn raytrace_viewport_hidpi_anti_mosaic_and_crisp_frame_zero_across_presets() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let preset_sig: Signal<EuvRaytracePreset> = Signal::new(EuvRaytracePreset::CornellBox);
    let stats_sig: Signal<RaytraceStats> = Signal::new(RaytraceStats::default());
    let fs_sig: Signal<bool> = Signal::new(false);
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let root: NodeId = app.mount(move || {
        EuvRaytraceViewport::new(tokens)
            .preset_sig(preset_sig)
            .fullscreen_sig(fs_sig)
            .stats_sig(stats_sig)
            .mount()
    });
    assert_ne!(root, NodeId::default());
    let presets: [(EuvRaytracePreset, &str); 3] = [
        (EuvRaytracePreset::CornellBox, "RT CornellBox"),
        (EuvRaytracePreset::GlassGallery, "RT GlassGallery"),
        (EuvRaytracePreset::LitOutdoor, "RT LitOutdoor"),
    ];
    for (preset, name) in presets {
        let _: bool = preset_sig.set(preset);
        let _: FrameStats = app.step_frame().expect("rt preset frame");
        let img_1x: ImageBuffer = capture_first_canvas_image(&app, 1.0);
        assert_crisp_non_mosaic_image(&img_1x, name);
        assert!(stats_sig.get_untracked().get_completed_passes() >= 2);
    }
    let img_2x: ImageBuffer = capture_first_canvas_image(&app, 2.0);
    assert!(img_2x.get_width() >= 512 && img_2x.get_height() >= 288);
    assert_crisp_non_mosaic_image(&img_2x, "RT Retina 2x");
    let _: bool = fs_sig.set(true);
    let _: FrameStats = app.step_frame().expect("rt fullscreen frame");
    let img_fs: ImageBuffer = capture_first_canvas_image(&app, 2.0);
    assert!(img_fs.get_width() >= 768 && img_fs.get_height() >= 432);
    assert_crisp_non_mosaic_image(&img_fs, "RT Fullscreen 2x");
    let _: bool = fs_sig.set(false);
    for _ in 0..16_usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).expect("settle");
    }
    assert!(app.is_idle());
}

#[test]
fn fluid_viewport_hidpi_anti_mosaic_across_ocean_sph_and_mac_solvers() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let solver_sig: Signal<EuvFluidSolverKind> = Signal::new(EuvFluidSolverKind::OceanBuoyancy);
    let fs_sig: Signal<bool> = Signal::new(false);
    let status_sig: Signal<String> = Signal::new(String::new());
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).expect("app init");
    let root: NodeId = app.mount(move || {
        EuvFluidViewport::new(tokens)
            .solver_sig(solver_sig)
            .fullscreen_sig(fs_sig)
            .status_sig(status_sig)
            .mount()
    });
    assert_ne!(root, NodeId::default());
    let solvers: [(EuvFluidSolverKind, &str); 3] = [
        (EuvFluidSolverKind::OceanBuoyancy, "Fluid OceanBuoyancy"),
        (EuvFluidSolverKind::SphLiquid, "Fluid SphLiquid"),
        (EuvFluidSolverKind::MacDye, "Fluid MacDye"),
    ];
    for (solver, name) in solvers {
        let _: bool = solver_sig.set(solver);
        let _: FrameStats = app.step_frame().expect("fluid solver frame");
        let img_1x: ImageBuffer = capture_first_canvas_image(&app, 1.0);
        assert_crisp_non_mosaic_image(&img_1x, name);
        let img_2x: ImageBuffer = capture_first_canvas_image(&app, 2.0);
        assert!(img_2x.get_width() >= 512 && img_2x.get_height() >= 288);
        assert_crisp_non_mosaic_image(&img_2x, name);
    }
    for _ in 0..3usize {
        let _: FrameStats = app.step_frame().expect("settle");
    }
    assert!(app.is_idle());
}
