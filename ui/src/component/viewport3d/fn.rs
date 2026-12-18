use super::*;

/// Returns `candidate` if it refers to an allocated live reactive slot, otherwise allocates a new `Signal` initialized with `fallback`.
///
/// # Arguments
///
/// - `Signal<ValueType>` - Prop-provided signal handle (possibly a dangling `Default` placeholder).
/// - `ValueType` - Fallback initial value when `candidate` is unallocated.
///
/// # Returns
///
/// - `Signal<ValueType>` - Live allocated reactive signal handle.
#[must_use]
pub(crate) fn resolve_or_alloc_signal<ValueType>(
    candidate: Signal<ValueType>,
    fallback: ValueType,
) -> Signal<ValueType>
where
    ValueType: Clone + 'static,
{
    if candidate.try_get_untracked().is_some() {
        candidate
    } else {
        Signal::new(fallback)
    }
}

/// Projects a 3D world-space position through `view_proj` into logical viewport screen coordinates.
///
/// # Arguments
///
/// - `Vec3` - World-space point `(x, y, z)`.
/// - `&Mat4` - Column-major view-projection matrix (`Camera3D::view_projection`).
/// - `Rect` - Target viewport bounds in logical pixels.
///
/// # Returns
///
/// - `Option<Point>` - Projected 2D viewport point when in front of the near clip plane.
#[must_use]
pub(crate) fn project_world_point_to_viewport(
    world_pos: Vec3,
    view_proj: &Mat4,
    bounds: Rect,
) -> Option<Point> {
    let elem: [f32; 16] = view_proj.get_elements();
    let px: f32 = world_pos.get_x();
    let py: f32 = world_pos.get_y();
    let pz: f32 = world_pos.get_z();
    let clip_x: f32 = elem[0] * px + elem[4] * py + elem[8] * pz + elem[12];
    let clip_y: f32 = elem[1] * px + elem[5] * py + elem[9] * pz + elem[13];
    let clip_w: f32 = elem[3] * px + elem[7] * py + elem[11] * pz + elem[15];
    if clip_w <= 0.02 || !clip_w.is_finite() {
        return None;
    }
    let inv_w: f32 = 1.0 / clip_w;
    let ndc_x: f32 = clip_x * inv_w;
    let ndc_y: f32 = clip_y * inv_w;
    if ndc_x.abs() > 4.0 || ndc_y.abs() > 4.0 {
        return None;
    }
    let screen_x: f32 = bounds.get_x() + (ndc_x * 0.5 + 0.5) * bounds.get_width();
    let screen_y: f32 = bounds.get_y() + (0.5 - ndc_y * 0.5) * bounds.get_height();
    Some(Point::new(screen_x, screen_y))
}

/// Paints a live perspective 3D studio reference grid, RGB world axes, and orbit target marker using `ThemeTokens`.
///
/// # Arguments
///
/// - `EuvViewport3DCameraState` - Active interactive 3D viewport camera state.
/// - `Rect` - Logical canvas bounds.
/// - `&mut DisplayList` - Destination vector draw list.
/// - `ThemeTokens` - Active design tokens providing theme-consistent surfaces and accents.
pub(crate) fn draw_viewport3d_studio_grid(
    camera_state: EuvViewport3DCameraState,
    bounds: Rect,
    display_list: &mut DisplayList,
    tokens: ThemeTokens,
) {
    let palette: ThemePalette = tokens.get_palette();
    display_list.push(DrawCommand::FillRoundedRect {
        rect: bounds,
        color: palette.get_media_surface(),
        radius: CornerRadius::all(0.0),
        border: Border::new(0.0, COLOR_TRANSPARENT),
    });
    let width: f32 = bounds.get_width().max(1.0);
    let height: f32 = bounds.get_height().max(1.0);
    let aspect: f32 = width / height;
    let cam3d: Camera3D = camera_state.to_camera3d();
    let view_proj: Mat4 = cam3d.view_projection(aspect);
    let grid_minor: Color = palette.get_border().with_alpha(90);
    let grid_major: Color = palette.get_muted_foreground().with_alpha(130);
    let extent: f32 = (VIEWPORT3D_GRID_HALF_LINES as f32) * VIEWPORT3D_GRID_STEP;
    for line_idx in -VIEWPORT3D_GRID_HALF_LINES..=VIEWPORT3D_GRID_HALF_LINES {
        let coord: f32 = (line_idx as f32) * VIEWPORT3D_GRID_STEP;
        let color: Color = if line_idx == 0 {
            grid_major
        } else {
            grid_minor
        };
        if let (Some(a_pt), Some(b_pt)) = (
            project_world_point_to_viewport(Vec3::new(coord, 0.0, -extent), &view_proj, bounds),
            project_world_point_to_viewport(Vec3::new(coord, 0.0, extent), &view_proj, bounds),
        ) {
            display_list.push(DrawCommand::Line {
                from: a_pt,
                to: b_pt,
                color,
                width: 1.0,
            });
        }
        if let (Some(a_pt), Some(b_pt)) = (
            project_world_point_to_viewport(Vec3::new(-extent, 0.0, coord), &view_proj, bounds),
            project_world_point_to_viewport(Vec3::new(extent, 0.0, coord), &view_proj, bounds),
        ) {
            display_list.push(DrawCommand::Line {
                from: a_pt,
                to: b_pt,
                color,
                width: 1.0,
            });
        }
    }
    let origin_opt: Option<Point> =
        project_world_point_to_viewport(Vec3::new(0.0, 0.0, 0.0), &view_proj, bounds);
    if let Some(origin_pt) = origin_opt {
        let axis_specs: [(Vec3, Color); 3] = [
            (Vec3::new(1.8, 0.0, 0.0), palette.get_destructive()),
            (Vec3::new(0.0, 1.8, 0.0), palette.get_success()),
            (Vec3::new(0.0, 0.0, 1.8), palette.get_primary()),
        ];
        for (tip, axis_color) in axis_specs {
            if let Some(tip_pt) = project_world_point_to_viewport(tip, &view_proj, bounds) {
                display_list.push(DrawCommand::Line {
                    from: origin_pt,
                    to: tip_pt,
                    color: axis_color,
                    width: 2.0,
                });
            }
        }
    }
    if let Some(target_pt) =
        project_world_point_to_viewport(camera_state.get_target(), &view_proj, bounds)
    {
        display_list.push(DrawCommand::Circle {
            center: target_pt,
            radius: 3.5,
            color: palette.get_primary(),
        });
    }
}

/// Paints a crisp vector selection highlight frame around the projected 2D screen bounds of a picked 3D object.
///
/// # Arguments
///
/// - `AxisAlignedBox3D` - World-space axis-aligned bounds of the selected object.
/// - `&Mat4` - Active camera view-projection matrix.
/// - `Rect` - Logical viewport bounds.
/// - `&mut DisplayList` - Destination draw list receiving selection highlight commands.
/// - `ThemeTokens` - Active design tokens supplying the primary accent color.
pub(crate) fn draw_viewport3d_selection_overlay(
    world_bounds: AxisAlignedBox3D,
    view_proj: &Mat4,
    bounds: Rect,
    display_list: &mut DisplayList,
    tokens: ThemeTokens,
) {
    let min_v: Vec3 = world_bounds.get_min();
    let max_v: Vec3 = world_bounds.get_max();
    let corners: [Vec3; 8] = [
        Vec3::new(min_v.get_x(), min_v.get_y(), min_v.get_z()),
        Vec3::new(max_v.get_x(), min_v.get_y(), min_v.get_z()),
        Vec3::new(min_v.get_x(), max_v.get_y(), min_v.get_z()),
        Vec3::new(max_v.get_x(), max_v.get_y(), min_v.get_z()),
        Vec3::new(min_v.get_x(), min_v.get_y(), max_v.get_z()),
        Vec3::new(max_v.get_x(), min_v.get_y(), max_v.get_z()),
        Vec3::new(min_v.get_x(), max_v.get_y(), max_v.get_z()),
        Vec3::new(max_v.get_x(), max_v.get_y(), max_v.get_z()),
    ];
    let mut min_x: f32 = f32::INFINITY;
    let mut min_y: f32 = f32::INFINITY;
    let mut max_x: f32 = f32::NEG_INFINITY;
    let mut max_y: f32 = f32::NEG_INFINITY;
    let mut projected_any: bool = false;
    for corner in corners {
        if let Some(pt) = project_world_point_to_viewport(corner, view_proj, bounds) {
            min_x = min_x.min(pt.get_x());
            min_y = min_y.min(pt.get_y());
            max_x = max_x.max(pt.get_x());
            max_y = max_y.max(pt.get_y());
            projected_any = true;
        }
    }
    if !projected_any {
        return;
    }
    let left: f32 = SafeSync::clamp_f32(min_x, bounds.get_x(), bounds.get_x() + bounds.get_width());
    let top: f32 = SafeSync::clamp_f32(min_y, bounds.get_y(), bounds.get_y() + bounds.get_height());
    let right: f32 =
        SafeSync::clamp_f32(max_x, bounds.get_x(), bounds.get_x() + bounds.get_width());
    let bottom: f32 =
        SafeSync::clamp_f32(max_y, bounds.get_y(), bounds.get_y() + bounds.get_height());
    let sel_w: f32 = (right - left).max(12.0);
    let sel_h: f32 = (bottom - top).max(12.0);
    let accent: Color = tokens.get_palette().get_primary();
    let sel_rect: Rect = Rect::new(left, top, sel_w, sel_h);
    display_list.push(DrawCommand::FillRoundedRect {
        rect: sel_rect,
        color: accent.with_alpha(26),
        radius: CornerRadius::all(4.0),
        border: Border::new(1.5, accent),
    });
}

/// Renders an attached `World3D` via native hardware GPU `DirectGpuScenePass::PbrScene` when `display_list.get_direct_gpu_scene_enabled()` is `true`, seamlessly falling back to CPU `Renderer3D::render_world` only on headless/software backends.
///
/// # Arguments
///
/// Clamps raw `(width, height)` uniformly to fit within `(max_w, max_h)` while strictly preserving aspect ratio.
///
/// # Arguments
///
/// - `f32` - Desired raw width in pixels.
/// - `f32` - Desired raw height in pixels.
/// - `u32` - Maximum allowed width in pixels.
/// - `u32` - Maximum allowed height in pixels.
///
/// # Returns
///
/// - `(u32, u32)` - Aspect-preserving clamped `(width, height)` with each dimension `>= 64`.
#[inline]
#[must_use]
fn clamp_viewport3d_aspect_preserving(
    raw_w: f32,
    raw_h: f32,
    max_w: u32,
    max_h: u32,
) -> (u32, u32) {
    let w: f32 = raw_w.max(64.0);
    let h: f32 = raw_h.max(64.0);
    let scale_down: f32 = ((max_w as f32) / w).min((max_h as f32) / h).min(1.0);
    let out_w: u32 = ((w * scale_down).round().max(64.0) as u32).min(max_w);
    let out_h: u32 = ((h * scale_down).round().max(64.0) as u32).min(max_h);
    (out_w, out_h)
}

/// Renders one `World3D` frame into `display_list`, preferring hardware GPU `DirectGpuScenePass::PbrScene` with automatic CPU `Renderer3D` fallback.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared mutable 3D scene graph.
/// - `&Rc<RefCell<Option<Box<Renderer3D>>>>` - Shared lazily allocated CPU fallback renderer.
/// - `&Rc<RefCell<GpuUploadBelt>>` - Shared frame-budgeted GPU staging upload belt.
/// - `EuvViewport3DCameraState` - Active interactive orbit/pan/zoom camera state.
/// - `EuvViewport3DFrameOptions` - Active scene camera index, debug shading mode, selected object index, and render quality config.
/// - `(Rect, ThemeTokens, Option<&Rc<Cell<GpuPbrCullStats>>>)` - Logical target bounds, live theme tokens, and optional stats output cell.
/// - `&mut DisplayList` - Destination display list receiving either `DirectGpuScenePass::PbrScene` + `ExternalSurface` or CPU fallback `Image`.
pub(crate) fn render_viewport3d_world_frame(
    world_rc: &Rc<RefCell<World3D>>,
    renderer_rc: &Rc<RefCell<Option<Box<Renderer3D>>>>,
    belt_rc: &Rc<RefCell<GpuUploadBelt>>,
    camera_state: EuvViewport3DCameraState,
    options: EuvViewport3DFrameOptions,
    target: (Rect, ThemeTokens, Option<&Rc<Cell<GpuPbrCullStats>>>),
    display_list: &mut DisplayList,
) {
    let active_camera_idx: Option<usize> = options.get_active_camera_idx();
    let debug_view: EuvViewport3DDebugView = options.get_debug_view();
    let selected_obj_idx: Option<usize> = options.get_selected_obj_idx();
    let quality: RenderQualityConfig = options.get_quality();
    let (bounds, tokens, stats_cell_opt): (Rect, ThemeTokens, Option<&Rc<Cell<GpuPbrCullStats>>>) =
        target;
    let aspect: f32 = bounds.get_width().max(1.0) / bounds.get_height().max(1.0);
    let direct_gpu: bool = display_list.get_direct_gpu_scene_enabled();
    let mut selection_overlay: Option<(AxisAlignedBox3D, Mat4)> = None;
    if direct_gpu {
        let scale: f32 = display_list.get_scale_factor().clamp(0.5, 4.0);
        let (phys_w, phys_h): (u32, u32) = clamp_viewport3d_aspect_preserving(
            bounds.get_width() * scale,
            bounds.get_height() * scale,
            VIEWPORT3D_GPU_MAX_WIDTH,
            VIEWPORT3D_GPU_MAX_HEIGHT,
        );
        let pass_opt: Option<(Box<GpuPbrScenePass>, GpuPbrCullStats)> = {
            let world_borrow: Result<RefMut<'_, World3D>, _> = world_rc.try_borrow_mut();
            let belt_borrow: Result<RefMut<'_, GpuUploadBelt>, _> = belt_rc.try_borrow_mut();
            if let (Ok(mut world_guard), Ok(mut belt_guard)) = (world_borrow, belt_borrow) {
                let _: bool = world_guard.set_active_scene_camera(active_camera_idx);
                if active_camera_idx.is_none() {
                    world_guard.set_camera(camera_state.to_camera3d());
                }
                let mut pbr_pass: Box<GpuPbrScenePass> =
                    GameRenderContext::take_recycled_pbr_scene_pass();
                world_guard.build_gpu_pbr_scene_pass_into(
                    (phys_w, phys_h),
                    &quality,
                    &mut belt_guard,
                    &mut pbr_pass,
                );
                pbr_pass.set_debug_view_mode(debug_view.as_u8());
                let pass_stats: GpuPbrCullStats = pbr_pass.get_stats();
                if let Some(sel_idx) = selected_obj_idx
                    && let Some(obj) = world_guard.get_objects().get(sel_idx)
                    && world_guard.is_object_visible(sel_idx)
                {
                    let vp: Mat4 = world_guard.active_view_projection(aspect);
                    selection_overlay = Some((obj.get_world_bounds(), vp));
                }
                Some((pbr_pass, pass_stats))
            } else {
                None
            }
        };
        if let Some((pbr_pass, pass_stats)) = pass_opt {
            if let Some(cell) = stats_cell_opt {
                cell.set(pass_stats);
            }
            display_list.set_gpu_scene_pass(Some(DirectGpuScenePass::PbrScene(pbr_pass)));
            display_list.push(DrawCommand::ExternalSurface {
                rect: bounds,
                radius: CornerRadius::all(0.0),
            });
            if let Some((sel_bounds, vp)) = selection_overlay {
                draw_viewport3d_selection_overlay(sel_bounds, &vp, bounds, display_list, tokens);
            }
            return;
        }
    }
    let (width_u32, height_u32): (u32, u32) = clamp_viewport3d_aspect_preserving(
        bounds.get_width(),
        bounds.get_height(),
        VIEWPORT3D_CPU_MAX_WIDTH,
        VIEWPORT3D_CPU_MAX_HEIGHT,
    );
    let rendered_opt: Option<ImageBuffer> = {
        let world_borrow: Result<RefMut<'_, World3D>, _> = world_rc.try_borrow_mut();
        let renderer_borrow: Result<RefMut<'_, Option<Box<Renderer3D>>>, _> =
            renderer_rc.try_borrow_mut();
        if let (Ok(mut world_guard), Ok(mut renderer_slot)) = (world_borrow, renderer_borrow) {
            let renderer_guard: &mut Renderer3D =
                renderer_slot.get_or_insert_with(|| Box::new(Renderer3D::default()));
            let _: bool = world_guard.set_active_scene_camera(active_camera_idx);
            if active_camera_idx.is_none() {
                world_guard.set_camera(camera_state.to_camera3d());
            }
            if let Some(sel_idx) = selected_obj_idx
                && let Some(obj) = world_guard.get_objects().get(sel_idx)
                && world_guard.is_object_visible(sel_idx)
            {
                let vp: Mat4 = world_guard.active_view_projection(aspect);
                selection_overlay = Some((obj.get_world_bounds(), vp));
            }
            Some(renderer_guard.render_world(&mut world_guard, width_u32, height_u32, &quality))
        } else {
            None
        }
    };
    if let Some(buffer) = rendered_opt {
        display_list.push(DrawCommand::Image {
            rect: bounds,
            buffer,
            radius: CornerRadius::all(0.0),
            opacity: 1.0,
        });
        if let Some((sel_bounds, vp)) = selection_overlay {
            draw_viewport3d_selection_overlay(sel_bounds, &vp, bounds, display_list, tokens);
        }
    }
}

/// Returns the human-readable status label for a Live-Link connection state.
///
/// # Arguments
///
/// - `EuvViewport3DLiveLinkStatus` - Live-Link status enum value.
///
/// # Returns
///
/// - `&'static str` - Display label.
#[must_use]
pub(crate) const fn viewport3d_status_label(status: EuvViewport3DLiveLinkStatus) -> &'static str {
    match status {
        EuvViewport3DLiveLinkStatus::Disconnected => VIEWPORT3D_STATUS_DISCONNECTED,
        EuvViewport3DLiveLinkStatus::Connecting => VIEWPORT3D_STATUS_CONNECTING,
        EuvViewport3DLiveLinkStatus::Connected => VIEWPORT3D_STATUS_CONNECTED,
        EuvViewport3DLiveLinkStatus::Syncing => VIEWPORT3D_STATUS_SYNCING,
        EuvViewport3DLiveLinkStatus::Error => VIEWPORT3D_STATUS_ERROR,
    }
}

/// Maps a Live-Link connection status to a semantic `EuvTone` badge color.
///
/// # Arguments
///
/// - `EuvViewport3DLiveLinkStatus` - Live-Link status enum value.
///
/// # Returns
///
/// - `EuvTone` - Corresponding semantic UI tone.
#[must_use]
pub(crate) const fn viewport3d_status_tone(status: EuvViewport3DLiveLinkStatus) -> EuvTone {
    match status {
        EuvViewport3DLiveLinkStatus::Disconnected => EuvTone::Neutral,
        EuvViewport3DLiveLinkStatus::Connecting => EuvTone::Warning,
        EuvViewport3DLiveLinkStatus::Connected | EuvViewport3DLiveLinkStatus::Syncing => {
            EuvTone::Success
        }
        EuvViewport3DLiveLinkStatus::Error => EuvTone::Destructive,
    }
}

/// Formats live camera orbit, target, and FOV metrics for the Studio Camera inspector pane.
///
/// # Arguments
///
/// - `EuvViewport3DCameraState` - Active camera state snapshot.
///
/// # Returns
///
/// - `String` - Formatted multi-line telemetry summary.
#[must_use]
pub(crate) fn format_viewport3d_camera_readout(camera_state: EuvViewport3DCameraState) -> String {
    let eye: Vec3 = camera_state.eye_position();
    let target: Vec3 = camera_state.get_target();
    let yaw_deg: f32 = camera_state.get_yaw_rad().to_degrees();
    let pitch_deg: f32 = camera_state.get_pitch_rad().to_degrees();
    format!(
        "Eye: ({:.2}, {:.2}, {:.2})\nTarget: ({:.2}, {:.2}, {:.2})\nYaw: {:.1} deg | Pitch: {:.1} deg\nDist: {:.2} m | FOV: {:.0} deg",
        eye.get_x(),
        eye.get_y(),
        eye.get_z(),
        target.get_x(),
        target.get_y(),
        target.get_z(),
        yaw_deg,
        pitch_deg,
        camera_state.get_distance(),
        camera_state.get_fov_deg(),
    )
}

/// Applies live Principled BSDF material edits directly onto an attached `World3D` so the viewport reflects changes immediately.
///
/// # Arguments
///
/// - `&Option<Rc<RefCell<World3D>>>` - Optional shared live `World3D`.
/// - `usize` - Material slot index.
/// - `&EuvViewport3DMaterialItem` - Updated Principled BSDF material parameters.
pub(crate) fn apply_material_item_to_world(
    world_opt: &Option<Rc<RefCell<World3D>>>,
    mat_idx: usize,
    item: &EuvViewport3DMaterialItem,
) {
    let Some(world_rc) = world_opt.as_ref() else {
        return;
    };
    if let Ok(mut world_guard) = world_rc.try_borrow_mut() {
        let base_c: [f32; 4] = item.get_base_color();
        let emissive_s: f32 = item.get_emissive_strength();
        if let Some(pmat) = world_guard.get_mut_principled_materials().get_mut(mat_idx) {
            let _: &mut PrincipledMaterial3D = pmat
                .set_base_color_factor(base_c)
                .set_metallic_factor(item.get_metallic())
                .set_roughness_factor(item.get_roughness())
                .set_clearcoat_factor(item.get_clearcoat())
                .set_emissive_strength(emissive_s)
                .set_emissive_factor([
                    base_c[0] * emissive_s.min(1.0),
                    base_c[1] * emissive_s.min(1.0),
                    base_c[2] * emissive_s.min(1.0),
                ]);
        }
        let legacy: PbrMaterial = {
            let mut pbr: PbrMaterial = PbrMaterial::default();
            let _: &mut PbrMaterial = pbr
                .set_base_color(Vec3::new(base_c[0], base_c[1], base_c[2]))
                .set_metallic(item.get_metallic())
                .set_roughness(item.get_roughness())
                .set_emissive(Vec3::new(
                    base_c[0] * emissive_s,
                    base_c[1] * emissive_s,
                    base_c[2] * emissive_s,
                ));
            pbr
        };
        let mut touched_any: bool = false;
        for (obj_idx, obj) in world_guard.get_mut_objects().iter_mut().enumerate() {
            let matches_principled: bool = obj.get_principled_material_id() == Some(mat_idx as u32);
            if matches_principled || obj_idx == mat_idx {
                let _: &mut SceneObject3D = obj.set_material(legacy);
                touched_any = true;
            }
        }
        if touched_any {
            world_guard.bump_world_revision();
        }
    }
}

/// Applies NLA skinning mode and primary Shape Key morph weight onto an attached `World3D` safely.
///
/// # Arguments
///
/// - `&Option<Rc<RefCell<World3D>>>` - Optional shared live `World3D`.
/// - `&EuvViewport3DAnimState` - Updated animation, skinning, and morph parameters.
pub(crate) fn apply_anim_state_to_world(
    world_opt: &Option<Rc<RefCell<World3D>>>,
    anim: &EuvViewport3DAnimState,
) {
    let Some(world_rc) = world_opt.as_ref() else {
        return;
    };
    if let Ok(mut world_guard) = world_rc.try_borrow_mut() {
        let skin_count: usize = world_guard.get_skins().len();
        for skin_idx in 0..skin_count {
            let _: bool = world_guard.set_skinning_mode(skin_idx, anim.get_skinning_mode());
        }
        let node_count: usize = world_guard.get_scene_graph().get_nodes().len();
        let weight_val: f32 = anim.get_morph_weight().clamp(0.0, 1.0);
        for node_idx in 0..node_count {
            let nid: u32 = node_idx as u32;
            if !world_guard
                .get_scene_graph()
                .morph_weights_for_node(nid)
                .is_empty()
            {
                world_guard
                    .get_mut_scene_graph()
                    .update_morph_weights(nid, &[weight_val]);
            }
        }
        let _: usize = world_guard.update_deformed_meshes();
        world_guard.bump_world_revision();
    }
}

/// Mounts the single floating icon-only fullscreen toggle button styled strictly via `ThemePalette::interaction_colors`.
///
/// # Arguments
///
/// - `Signal<bool>` - Reactive fullscreen state toggled on click.
/// - `bool` - `true` when rendered inside the fullscreen portal (`Minimize` glyph), `false` when inline (`Maximize` glyph).
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted floating fullscreen button node handle.
pub(crate) fn mount_viewport3d_fullscreen_button(
    fs_sig: Signal<bool>,
    is_fullscreen_view: bool,
    base_tokens: ThemeTokens,
) -> NodeId {
    if is_fullscreen_view {
        EuvFullscreenButton::exit(base_tokens)
            .fullscreen_sig(fs_sig)
            .a11y_hint(VIEWPORT3D_TEST_ID_FS_BTN)
            .mount()
    } else {
        EuvFullscreenButton::enter(base_tokens)
            .fullscreen_sig(fs_sig)
            .hide_when_fullscreen(fs_sig)
            .a11y_hint(VIEWPORT3D_TEST_ID_FS_BTN)
            .mount()
    }
}

/// Mounts the interactive 3D viewport canvas surface handling hardware PBR submission, CPU fallback, raycast click-to-pick, orbit/pan/zoom/pinch, and keyboard navigation.
///
/// # Arguments
///
/// - `Viewport3DCanvasSpec` - Bundled camera, fullscreen, debug view, world/belt, callbacks, title, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive 3D canvas handle.
pub(crate) fn mount_viewport3d_canvas_surface(spec: Viewport3DCanvasSpec) -> NodeId {
    let Viewport3DCanvasSpec {
        camera: camera_sig,
        fullscreen: fs_sig,
        debug_view: debug_view_sig,
        active_camera: active_camera_sig,
        selected_node: selected_node_sig,
        picked_hit: picked_hit_sig,
        world: world_opt,
        renderer: renderer_cell,
        last_cpu_frame,
        defer_host: defer_host_opt,
        upload_belt: belt_cell,
        last_pbr_stats: stats_cell_opt,
        quality: quality_opt,
        painter: painter_opt,
        on_key_input: on_key_opt,
        on_pick: on_pick_opt,
        title: title_label,
        tokens: base_tokens,
    } = spec;
    let mut ctx: Context = Context::current();
    let active_touches_sig: Signal<Vec<(u64, Point)>> = ctx.get_active_touches();
    let last_bounds_cell: Rc<Cell<Rect>> = Rc::new(Cell::new(Rect::new(0.0, 0.0, 640.0, 380.0)));
    let drag_cell: Rc<RefCell<EuvViewport3DDragState>> =
        Rc::new(RefCell::new(EuvViewport3DDragState::default()));
    let drag_down: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let scene_down: WeakSceneHandle = ctx.get_scene().downgrade();
    let canvas_id_down: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let canvas_id_for_down: Rc<Cell<NodeId>> = Rc::clone(&canvas_id_down);
    let on_pointer_down = move |event: &Event| {
        let focused_canvas: NodeId = canvas_id_for_down.get();
        let _: Vec<(EventHandler, Event)> = scene_down.with_write(
            |tree: &mut SceneTree| tree.update_focus(Some(focused_canvas)),
            Vec::new(),
        );
        if let EventKind::PointerDown(pos) = event.get_kind()
            && let Ok(mut guard) = drag_down.try_borrow_mut()
        {
            let _: &mut EuvViewport3DDragState = guard
                .set_dragging(true)
                .set_down_pos(*pos)
                .set_last_pos(*pos)
                .set_total_drag_px(0.0)
                .set_pinch_distance(0.0);
        }
    };
    let drag_move: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_move = move |event: &Event| {
        let EventKind::PointerMove(pos) = event.get_kind() else {
            return;
        };
        let touches: Vec<(u64, Point)> = active_touches_sig.get_untracked();
        if touches.len() >= 2 {
            let p0: Point = touches[0].1;
            let p1: Point = touches[1].1;
            let dist: f32 = (p1.get_x() - p0.get_x()).hypot(p1.get_y() - p0.get_y());
            let pinch_delta_opt: Option<f32> = {
                if let Ok(mut guard) = drag_move.try_borrow_mut() {
                    let prev_dist: f32 = guard.get_pinch_distance();
                    let _: &mut EuvViewport3DDragState = guard.set_pinch_distance(dist);
                    if prev_dist > 1.0 && dist > 1.0 {
                        Some((prev_dist - dist) * 2.4)
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some(zoom_delta) = pinch_delta_opt
                && let Some(mut cam) = camera_sig.try_get_untracked()
            {
                cam.apply_zoom_delta(zoom_delta);
                let _: bool = camera_sig.set(cam);
                Context::notify_frame_needed();
            }
            return;
        }
        let delta_opt: Option<(f32, f32)> = {
            if let Ok(mut guard) = drag_move.try_borrow_mut() {
                if guard.get_dragging() {
                    let prev: Point = guard.get_last_pos();
                    let dx: f32 = pos.get_x() - prev.get_x();
                    let dy: f32 = pos.get_y() - prev.get_y();
                    let next_total: f32 = guard.get_total_drag_px() + dx.hypot(dy);
                    let _: &mut EuvViewport3DDragState =
                        guard.set_last_pos(*pos).set_total_drag_px(next_total);
                    Some((dx, dy))
                } else {
                    None
                }
            } else {
                None
            }
        };
        if let Some((dx, dy)) = delta_opt
            && let Some(mut cam) = camera_sig.try_get_untracked()
        {
            match cam.get_navigation_mode() {
                EuvViewport3DNavigationMode::Pan => cam.apply_pan_delta(dx, dy),
                EuvViewport3DNavigationMode::Orbit | EuvViewport3DNavigationMode::Fly => {
                    cam.apply_orbit_delta(dx, dy);
                }
            }
            let _: bool = camera_sig.set(cam);
            Context::notify_frame_needed();
        }
    };
    let drag_up: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let bounds_up: Rc<Cell<Rect>> = Rc::clone(&last_bounds_cell);
    let world_pick: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let on_pointer_up = move |event: &Event| {
        let up_pos: Point = match event.get_kind() {
            EventKind::PointerUp(pos) => *pos,
            _ => Point::default(),
        };
        let should_pick: bool = {
            if let Ok(mut guard) = drag_up.try_borrow_mut() {
                let was_dragging: bool = guard.get_dragging();
                let travel: f32 = guard.get_total_drag_px();
                let _: &mut EuvViewport3DDragState = guard
                    .set_dragging(false)
                    .set_total_drag_px(0.0)
                    .set_pinch_distance(0.0);
                was_dragging && travel <= VIEWPORT3D_PICK_TAP_MAX_PX
            } else {
                false
            }
        };
        if !should_pick {
            return;
        }
        let Some(world_rc) = world_pick.as_ref() else {
            return;
        };
        let rect: Rect = bounds_up.get();
        let w: f32 = rect.get_width().max(1.0);
        let h: f32 = rect.get_height().max(1.0);
        let u: f32 = ((up_pos.get_x() - rect.get_x()) / w).clamp(0.0, 1.0);
        let v: f32 = ((up_pos.get_y() - rect.get_y()) / h).clamp(0.0, 1.0);
        let aspect: f32 = w / h;
        let cam_now: EuvViewport3DCameraState = camera_sig.get_untracked();
        let active_cam_idx: Option<usize> = active_camera_sig.get_untracked();
        let hit_opt: Option<ScenePickHit3D> = {
            if let Ok(mut world_guard) = world_rc.try_borrow_mut() {
                let _: bool = world_guard.set_active_scene_camera(active_cam_idx);
                if active_cam_idx.is_none() {
                    world_guard.set_camera(cam_now.to_camera3d());
                }
                world_guard.pick_object_ray(u, v, aspect)
            } else {
                None
            }
        };
        let _: bool = picked_hit_sig.set_if_changed(hit_opt);
        let _: bool = selected_node_sig
            .set_if_changed(hit_opt.map(|hit: ScenePickHit3D| hit.get_object_index() as u32));
        if let Some(pick_cb) = on_pick_opt.as_ref() {
            pick_cb(hit_opt);
        }
        Context::notify_frame_needed();
    };
    let drag_leave: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_leave = move |_: &Event| {
        if let Ok(mut guard) = drag_leave.try_borrow_mut() {
            let _: &mut EuvViewport3DDragState = guard
                .set_dragging(false)
                .set_total_drag_px(0.0)
                .set_pinch_distance(0.0);
        }
    };
    let drag_cancel: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_cancel = move |_: &Event| {
        if let Ok(mut guard) = drag_cancel.try_borrow_mut() {
            let _: &mut EuvViewport3DDragState = guard
                .set_dragging(false)
                .set_total_drag_px(0.0)
                .set_pinch_distance(0.0);
        }
    };
    let on_scroll = move |event: &Event| {
        if let EventKind::Scroll(delta) = event.get_kind()
            && let Some(mut cam) = camera_sig.try_get_untracked()
        {
            cam.apply_zoom_delta(delta.get_y());
            let _: bool = camera_sig.set(cam);
            Context::notify_frame_needed();
        }
    };
    let on_key_down = move |event: &Event| {
        let EventKind::KeyDown(code, mods) = event.get_kind() else {
            return;
        };
        if *code == KeyCode::Escape && fs_sig.get_untracked() {
            let _: bool = fs_sig.set_if_changed(false);
        } else if *code == KeyCode::Character('f') || *code == KeyCode::Character('F') {
            let next_fs: bool = !fs_sig.get_untracked();
            let _: bool = fs_sig.set_if_changed(next_fs);
        } else if let Some(mut cam) = camera_sig.try_get_untracked()
            && cam.apply_key_navigation(*code, *mods)
        {
            let _: bool = camera_sig.set(cam);
            Context::notify_frame_needed();
        }
        if let Some(callback) = on_key_opt.as_ref() {
            callback(*code, *mods);
        }
    };
    let bounds_paint: Rc<Cell<Rect>> = Rc::clone(&last_bounds_cell);
    let paint_canvas = move |bounds: Rect, display_list: &mut DisplayList| {
        bounds_paint.set(bounds);
        let cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        let live_tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        if let Some(custom_painter) = painter_opt.as_ref() {
            custom_painter(bounds, cam, display_list);
            return;
        }
        if let Some(world_rc) = world_opt.as_ref() {
            if !display_list.get_direct_gpu_scene_enabled()
                && defer_host_opt
                    .as_ref()
                    .is_some_and(GameEngineHost::is_resume_defer_active)
            {
                let cached_opt: Option<ImageBuffer> = last_cpu_frame
                    .try_borrow()
                    .ok()
                    .and_then(|slot: Ref<'_, Option<ImageBuffer>>| slot.clone());
                let cached_matches_aspect: bool =
                    cached_opt.as_ref().is_some_and(|buf: &ImageBuffer| {
                        let bw: f32 = buf.get_width().max(1) as f32;
                        let bh: f32 = buf.get_height().max(1) as f32;
                        let target_aspect: f32 =
                            bounds.get_width().max(1.0) / bounds.get_height().max(1.0);
                        ((bw / bh) - target_aspect).abs() <= target_aspect * 0.03
                    });
                if cached_matches_aspect && let Some(buffer) = cached_opt {
                    display_list.push(DrawCommand::Image {
                        rect: bounds,
                        buffer,
                        radius: CornerRadius::all(0.0),
                        opacity: 1.0,
                    });
                } else {
                    EuvViewport3DCameraState::draw_studio_grid(
                        cam,
                        bounds,
                        display_list,
                        live_tokens,
                    );
                }
                Context::notify_frame_needed();
                return;
            }
            let quality: RenderQualityConfig = quality_opt
                .and_then(|q_sig: Signal<RenderQualityConfig>| q_sig.try_get_untracked())
                .unwrap_or_else(|| RenderQualityConfig::from_preset(QualityPreset::Medium));
            let active_cam_idx: Option<usize> = active_camera_sig.get_untracked();
            let debug_view: EuvViewport3DDebugView = debug_view_sig.get_untracked();
            let selected_obj: Option<usize> = picked_hit_sig
                .get_untracked()
                .map(|hit: ScenePickHit3D| hit.get_object_index())
                .or_else(|| selected_node_sig.get_untracked().map(|id: u32| id as usize));
            let cmd_before: usize = display_list.get_commands().len();
            render_viewport3d_world_frame(
                world_rc,
                &renderer_cell,
                &belt_cell,
                cam,
                EuvViewport3DFrameOptions::new(active_cam_idx, debug_view, selected_obj, quality),
                (bounds, live_tokens, stats_cell_opt.as_ref()),
                display_list,
            );
            if let Some(DrawCommand::Image { buffer, .. }) = display_list
                .get_commands()
                .get(cmd_before..)
                .and_then(|slice: &[DrawCommand]| {
                    slice
                        .iter()
                        .find(|cmd: &&DrawCommand| matches!(cmd, DrawCommand::Image { .. }))
                })
                && let Ok(mut slot) = last_cpu_frame.try_borrow_mut()
            {
                *slot = Some(buffer.clone());
            }
            return;
        }
        EuvViewport3DCameraState::draw_studio_grid(cam, bounds, display_list, live_tokens);
    };
    let canvas_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Interact::Cursor(CursorIcon::Grab)
        Interact::StopScroll(Toggle::On)
    };
    let mut canvas_id: NodeId = NodeId::default();
    let mounted: NodeId = view! {
        canvas {
            node_ref: canvas_id
            style: canvas_style
            focusable: true
            role: A11yRole::Image
            a11y_label: title_label
            a11y_hint: VIEWPORT3D_TEST_ID_CANVAS.to_string()
            on_pointer_down: on_pointer_down
            on_pointer_move: on_pointer_move
            on_pointer_up: on_pointer_up
            on_pointer_leave: on_pointer_leave
            on_scroll: on_scroll
            on_key: on_key_down
            painter: paint_canvas
        }
    };
    canvas_id_down.set(canvas_id);
    ctx.on_pointer_cancel(canvas_id, on_pointer_cancel);
    let scene_watch: SceneHandle = ctx.get_scene().clone();
    let (cam_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: EuvViewport3DCameraState = camera_sig.get();
            let _: EuvViewport3DDebugView = debug_view_sig.get();
            let _: Option<usize> = active_camera_sig.get();
            let _: Option<ScenePickHit3D> = picked_hit_sig.get();
            let _: Option<u32> = selected_node_sig.get();
            scene_watch.with_write(
                |tree: &mut SceneTree| {
                    tree.mark_dirty(canvas_id, DIRTY_PAINT);
                },
                (),
            );
        })
    });
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(mounted, cam_scope);
        },
        (),
    );
    mounted
}

/// Mounts the optional collapsible Blender Studio inspector rail (`Scene`, `Anim`, `Mat`, `Cam`, `Link`).
///
/// # Arguments
///
/// - `Viewport3DInspectorSpec` - Bundled inspector signals, live world, scene/Live-Link summaries, callbacks, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible Studio inspector rail handle.
pub(crate) fn mount_viewport3d_inspector_rail(spec: Viewport3DInspectorSpec) -> NodeId {
    let Viewport3DInspectorSpec {
        inspector_open,
        active_tab,
        animation_state: anim_sig,
        selected_material,
        world: world_opt,
        scene_summary,
        live_link,
        on_animation_change,
        on_material_change,
        on_live_link_toggle,
        on_live_link_reload,
        tokens: base_tokens,
        ..
    } = spec.clone();
    let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let rail_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let live_p: ThemePalette = live.get_palette();
        let live_g: ThemeGeometry = live.get_geometry();
        let open: bool = inspector_open.get();
        let display_mode: Display = if open { Display::Flex } else { Display::None };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Number(VIEWPORT3D_INSPECTOR_WIDTH))
            Flex::Shrink(FlexFactor::None)
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_MD))
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(live_p.get_card())
            Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
            Paint::Radius(Length::Number(live_g.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let header_row_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let heading_style: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_card_foreground())
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Overflow(TextOverflow::Ellipsis)
    };
    let on_hide = move |_: &Event| {
        let _: bool = inspector_open.set_if_changed(false);
    };
    let tab_bar_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Gap(Length::Number(SPACE_XS))
    };
    let tab_scene_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_SCENE,
        EuvViewport3DInspectorTab::Scene,
        active_tab,
        base_tokens,
    );
    let tab_anim_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_ANIM,
        EuvViewport3DInspectorTab::Animation,
        active_tab,
        base_tokens,
    );
    let tab_mat_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_MATERIALS,
        EuvViewport3DInspectorTab::Materials,
        active_tab,
        base_tokens,
    );
    let tab_cam_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_CAMERA,
        EuvViewport3DInspectorTab::Camera,
        active_tab,
        base_tokens,
    );
    let tab_link_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_LIVE_LINK,
        EuvViewport3DInspectorTab::LiveLink,
        active_tab,
        base_tokens,
    );
    let scene_pane: NodeId = mount_viewport3d_scene_pane(&spec);
    let anim_pane: NodeId = mount_viewport3d_animation_pane(
        active_tab,
        anim_sig,
        world_opt.clone(),
        on_animation_change,
        base_tokens,
    );
    let materials_pane: NodeId = mount_viewport3d_materials_pane(
        active_tab,
        selected_material,
        scene_summary,
        world_opt,
        on_material_change,
        base_tokens,
    );
    let camera_pane: NodeId = mount_viewport3d_camera_pane(&spec);
    let live_link_pane: NodeId = mount_viewport3d_live_link_pane(
        active_tab,
        live_link,
        on_live_link_toggle,
        on_live_link_reload,
        base_tokens,
    );
    let divider_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(geometry.get_border_width()))
        Paint::Background(palette.get_border())
    };
    let body_scroll_style: Style = style! {
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Flex::Grow(FlexFactor::One)
        Height::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_SM))
    };
    view! {
        column {
            bind_style: rail_style
            role: A11yRole::Group
            a11y_label: VIEWPORT3D_INSPECTOR_HEADING.to_string()
            a11y_hint: VIEWPORT3D_TEST_ID_INSPECTOR.to_string()
            row {
                style: header_row_style
                text {
                    style: heading_style
                    { VIEWPORT3D_INSPECTOR_HEADING }
                }
                EuvButton {
                    label: VIEWPORT3D_BTN_HIDE.to_string()
                    tokens: tokens
                    ghost()
                    small()
                    on_click: on_hide
                }
            }
            row {
                style: tab_bar_style
                { tab_scene_btn }
                { tab_anim_btn }
                { tab_mat_btn }
                { tab_cam_btn }
                { tab_link_btn }
            }
            view {
                style: divider_style
            }
            scroll {
                style: body_scroll_style
                { scene_pane }
                { anim_pane }
                { materials_pane }
                { camera_pane }
                { live_link_pane }
            }
        }
    }
}

/// Mounts one equal-width Studio inspector tab button using `ThemePalette::interaction_colors`.
///
/// # Arguments
///
/// - `&'static str` - Visible tab title.
/// - `EuvViewport3DInspectorTab` - Tab target selected on click.
/// - `Signal<EuvViewport3DInspectorTab>` - Shared active tab signal.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted tab button node handle.
fn mount_viewport3d_tab_button(
    label: &'static str,
    target_tab: EuvViewport3DInspectorTab,
    active_tab: Signal<EuvViewport3DInspectorTab>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_down = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_up = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_click = move |_: &Event| {
        let _: bool = active_tab.set_if_changed(target_tab);
    };
    let tab_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let palette: ThemePalette = live.get_palette();
        let geometry: ThemeGeometry = live.get_geometry();
        let is_active: bool = active_tab.get() == target_tab;
        let surface: SurfaceColors = palette.interaction_colors(
            InteractionRole::SecondarySurface,
            is_active,
            hovered_sig.get(),
            pressed_sig.get(),
        );
        style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(28.0))
            Space::Padding(Edges::symmetric(0.0, SPACE_XS))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Paint::Background(surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
            Interact::Cursor(CursorIcon::Pointer)
            Layout::Overflow(Overflow::Hidden)
        }
    };
    let text_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let is_active: bool = active_tab.get() == target_tab;
        let surface: SurfaceColors = live.get_palette().interaction_colors(
            InteractionRole::SecondarySurface,
            is_active,
            hovered_sig.get(),
            pressed_sig.get(),
        );
        style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
    };
    view! {
        row {
            bind_style: tab_style
            role: A11yRole::Tab
            a11y_label: label.to_string()
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_pointer_down: on_down
            on_pointer_up: on_up
            on_click: on_click
            text {
                bind_style: text_style
                { label }
            }
        }
    }
}

/// Mounts the Scene hierarchy inspector pane displaying raycast pick readout, Blender Collection visibility toggles, and selectable nodes.
///
/// # Arguments
///
/// - `&Viewport3DInspectorSpec` - Bundled inspector signals, live world, scene summary, callbacks, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Scene pane node handle.
fn mount_viewport3d_scene_pane(spec: &Viewport3DInspectorSpec) -> NodeId {
    let Viewport3DInspectorSpec {
        active_tab,
        selected_node,
        picked_hit: picked_hit_sig,
        scene_summary,
        world: world_opt,
        on_select_node,
        on_collection_toggle,
        tokens: base_tokens,
        ..
    } = spec.clone();
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Scene;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let meta_text = move || -> String {
        let Some(sig) = scene_summary else {
            return VIEWPORT3D_EMPTY_SCENE.to_string();
        };
        let summary: EuvViewport3DSceneSummary = sig.get();
        format!(
            "{} | {} nodes | {} tris | {} anims",
            summary.get_scene_name(),
            summary.get_nodes().len(),
            summary.get_total_triangles(),
            summary.get_animation_count(),
        )
    };
    let pick_readout = move || -> String {
        if let Some(hit) = picked_hit_sig.get() {
            format!(
                "Picked: Obj #{} (mesh {}, {:.2} m)",
                hit.get_object_index(),
                hit.get_mesh_id(),
                hit.get_distance(),
            )
        } else {
            VIEWPORT3D_PICK_NONE.to_string()
        }
    };
    let meta_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Color(palette.get_muted_foreground())
    };
    let pick_color: Color =
        palette.readable_foreground_with(palette.get_primary(), palette.get_card());
    let pick_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(pick_color)
    };
    let section_heading_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.0))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let initial_collections: Vec<EuvViewport3DCollectionItem> = scene_summary
        .and_then(|sig: Signal<EuvViewport3DSceneSummary>| sig.try_get_untracked())
        .map(|summary: EuvViewport3DSceneSummary| {
            if !summary.get_collection_states().is_empty() {
                summary.get_collection_states().clone()
            } else {
                summary
                    .get_collections()
                    .iter()
                    .map(|name: &String| EuvViewport3DCollectionItem::new(name.clone(), true))
                    .collect()
            }
        })
        .unwrap_or_default();
    let mut collection_rows: Vec<NodeId> = Vec::with_capacity(initial_collections.len());
    for col_item in initial_collections.into_iter() {
        let col_name: String = col_item.get_name().clone();
        let vis_sig: Signal<bool> = Signal::new(col_item.get_visible());
        let world_col: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let cb_col: Option<Viewport3DCollectionCallback> = on_collection_toggle.clone();
        let name_click: String = col_name.clone();
        let on_toggle_col = move |_: &Event| {
            let next_vis: bool = !vis_sig.get_untracked();
            let _: bool = vis_sig.set_if_changed(next_vis);
            if let Some(world_rc) = world_col.as_ref()
                && let Ok(mut world_guard) = world_rc.try_borrow_mut()
            {
                let _: bool = world_guard.set_collection_visible(&name_click, next_vis);
            }
            if let Some(cb) = cb_col.as_ref() {
                cb(name_click.clone(), next_vis);
            }
            Context::notify_frame_needed();
        };
        let col_hovered: Signal<bool> = Signal::new(false);
        let on_col_enter = move |_: &Event| {
            let _: bool = col_hovered.set_if_changed(true);
        };
        let on_col_leave = move |_: &Event| {
            let _: bool = col_hovered.set_if_changed(false);
        };
        let col_row_style = move || -> Style {
            let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
            let is_vis: bool = vis_sig.get();
            let surface: SurfaceColors = cur_tok.get_palette().interaction_colors(
                InteractionRole::SecondarySurface,
                is_vis,
                col_hovered.get(),
                false,
            );
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Paint::Radius(Length::Number(cur_tok.get_geometry().get_radius_sm()))
                Paint::Background(surface.get_bg())
                Paint::Border(Border::new(cur_tok.get_geometry().get_border_width(), surface.get_border()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let col_label_style = move || -> Style {
            let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
            let is_vis: bool = vis_sig.get();
            let surface: SurfaceColors = cur_tok.get_palette().interaction_colors(
                InteractionRole::SecondarySurface,
                is_vis,
                false,
                false,
            );
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(11.5))
                Text::Color(surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let name_label: String = col_name.clone();
        let col_text = move || -> String {
            let marker: &str = if vis_sig.get() { "[ON]" } else { "[OFF]" };
            format!("{marker} {name_label}")
        };
        let row_node: NodeId = view! {
            row {
                bind_style: col_row_style
                role: A11yRole::Button
                a11y_label: col_name
                on_pointer_enter: on_col_enter
                on_pointer_leave: on_col_leave
                on_click: on_toggle_col
                text {
                    bind_style: col_label_style
                    { col_text }
                }
            }
        };
        collection_rows.push(row_node);
    }
    let initial_nodes: Vec<EuvViewport3DNodeItem> = scene_summary
        .and_then(|sig: Signal<EuvViewport3DSceneSummary>| sig.try_get_untracked())
        .map(|summary: EuvViewport3DSceneSummary| summary.get_nodes().clone())
        .unwrap_or_default();
    let mut node_rows: Vec<NodeId> = Vec::with_capacity(initial_nodes.len());
    for item in initial_nodes.into_iter() {
        let node_index: u32 = item.get_index();
        let indent_px: f32 = SPACE_SM + f32::from(item.get_depth().min(6)) * SPACE_MD;
        let kind_tag: &str = if item.get_has_mesh() {
            "[M]"
        } else if item.get_has_camera() {
            "[C]"
        } else if item.get_has_light() {
            "[L]"
        } else {
            "[N]"
        };
        let label_text: String = format!("{kind_tag} {}", item.get_name());
        let cb_clone: Option<Viewport3DNodeCallback> = on_select_node.clone();
        let on_pick = move |_: &Event| {
            let _: bool = selected_node.set_if_changed(Some(node_index));
            if let Some(cb) = cb_clone.as_ref() {
                cb(node_index);
            }
        };
        let row_hovered: Signal<bool> = Signal::new(false);
        let on_row_enter = move |_: &Event| {
            let _: bool = row_hovered.set_if_changed(true);
        };
        let on_row_leave = move |_: &Event| {
            let _: bool = row_hovered.set_if_changed(false);
        };
        let row_style = move || -> Style {
            let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
            let cur_geo: ThemeGeometry = cur_tok.get_geometry();
            let is_selected: bool = selected_node.get() == Some(node_index);
            let surface: SurfaceColors = cur_tok.get_palette().interaction_colors(
                InteractionRole::SecondarySurface,
                is_selected,
                row_hovered.get(),
                false,
            );
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Percent(100.0))
                Space::Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, indent_px))
                Paint::Radius(Length::Number(cur_geo.get_radius_sm()))
                Paint::Background(surface.get_bg())
                Paint::Border(Border::new(cur_geo.get_border_width(), surface.get_border()))
                Interact::Cursor(CursorIcon::Pointer)
                Layout::Overflow(Overflow::Hidden)
            }
        };
        let label_style = move || -> Style {
            let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
            let is_selected: bool = selected_node.get() == Some(node_index);
            let surface: SurfaceColors = cur_tok.get_palette().interaction_colors(
                InteractionRole::SecondarySurface,
                is_selected,
                false,
                false,
            );
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.0))
                Text::Color(surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            }
        };
        let row_id: NodeId = view! {
            row {
                bind_style: row_style
                role: A11yRole::Button
                a11y_label: label_text.clone()
                on_pointer_enter: on_row_enter
                on_pointer_leave: on_row_leave
                on_click: on_pick
                text {
                    bind_style: label_style
                    { label_text }
                }
            }
        };
        node_rows.push(row_id);
    }
    let has_collections: bool = !collection_rows.is_empty();
    view! {
        column {
            bind_style: pane_style
            text {
                style: meta_style
                { meta_text }
            }
            text {
                style: pick_style
                { pick_readout }
            }
            if has_collections {
                text {
                    style: section_heading_style
                    { VIEWPORT3D_COLLECTIONS_HEADING }
                }
            }
            for col_node in collection_rows {
                { col_node }
            }
            for row_node in node_rows {
                { row_node }
            }
        }
    }
}

/// Mounts the Animation, Skinning & Morph inspector pane with NLA clip switcher, Play/Pause, timeline scrub, LBS/DQS toggle, and Shape Key weight slider.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Signal<EuvViewport3DAnimState>` - Reactive animation, skinning, and morph state signal.
/// - `Option<Rc<RefCell<World3D>>>` - Optional live world mutated when changing skinning mode or morph weights.
/// - `Option<Viewport3DAnimCallback>` - Optional animation state change hook.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Animation pane node handle.
fn mount_viewport3d_animation_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    anim_sig: Signal<EuvViewport3DAnimState>,
    world_opt: Option<Rc<RefCell<World3D>>>,
    on_animation_change: Option<Viewport3DAnimCallback>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Animation;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let status_text = move || -> String {
        let state: EuvViewport3DAnimState = anim_sig.get();
        let clip_label: &str = state
            .get_clip_names()
            .get(state.get_clip_index())
            .map(String::as_str)
            .unwrap_or(VIEWPORT3D_DEFAULT_CLIP_NAME);
        let play_str: &str = if state.get_playing() {
            VIEWPORT3D_ANIM_PLAY
        } else {
            VIEWPORT3D_ANIM_PAUSE
        };
        let skin_str: &str = match state.get_skinning_mode() {
            SkinningMode::LinearBlend => VIEWPORT3D_SKIN_LBS,
            SkinningMode::DualQuaternion => VIEWPORT3D_SKIN_DQS,
        };
        format!(
            "Clip: {clip_label} ({play_str})\nTime: {:.2}s / {:.2}s | Skin: {skin_str}\nMorph: {:.0}%",
            state.get_timeline_secs(),
            state.get_duration_secs().max(0.1),
            state.get_morph_weight() * 100.0,
        )
    };
    let info_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    let heading_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let cb_play: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let on_toggle_play = move |_: &Event| {
        if let Some(mut state) = anim_sig.try_get_untracked() {
            let next_playing: bool = !state.get_playing();
            let _: &mut EuvViewport3DAnimState = state.set_playing(next_playing);
            let _: bool = anim_sig.set(state.clone());
            if let Some(cb) = cb_play.as_ref() {
                cb(state);
            }
        }
    };
    let cb_back: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let world_back: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let on_scrub_back = move |_: &Event| {
        if let Some(mut state) = anim_sig.try_get_untracked() {
            let dur: f32 = state.get_duration_secs().max(0.1);
            let next_t: f32 = (state.get_timeline_secs() - 0.25).rem_euclid(dur);
            let _: &mut EuvViewport3DAnimState = state.set_timeline_secs(next_t);
            let _: bool = anim_sig.set(state.clone());
            apply_anim_state_to_world(&world_back, &state);
            if let Some(cb) = cb_back.as_ref() {
                cb(state);
            }
            Context::notify_frame_needed();
        }
    };
    let cb_fwd: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let world_fwd: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let on_scrub_fwd = move |_: &Event| {
        if let Some(mut state) = anim_sig.try_get_untracked() {
            let dur: f32 = state.get_duration_secs().max(0.1);
            let next_t: f32 = (state.get_timeline_secs() + 0.25).rem_euclid(dur);
            let _: &mut EuvViewport3DAnimState = state.set_timeline_secs(next_t);
            let _: bool = anim_sig.set(state.clone());
            apply_anim_state_to_world(&world_fwd, &state);
            if let Some(cb) = cb_fwd.as_ref() {
                cb(state);
            }
            Context::notify_frame_needed();
        }
    };
    let cb_lbs: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let world_lbs: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let on_set_lbs = move |_: &Event| {
        if let Some(mut state) = anim_sig.try_get_untracked() {
            let _: &mut EuvViewport3DAnimState = state.set_skinning_mode(SkinningMode::LinearBlend);
            let _: bool = anim_sig.set(state.clone());
            apply_anim_state_to_world(&world_lbs, &state);
            if let Some(cb) = cb_lbs.as_ref() {
                cb(state);
            }
            Context::notify_frame_needed();
        }
    };
    let cb_dqs: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let world_dqs: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let on_set_dqs = move |_: &Event| {
        if let Some(mut state) = anim_sig.try_get_untracked() {
            let _: &mut EuvViewport3DAnimState =
                state.set_skinning_mode(SkinningMode::DualQuaternion);
            let _: bool = anim_sig.set(state.clone());
            apply_anim_state_to_world(&world_dqs, &state);
            if let Some(cb) = cb_dqs.as_ref() {
                cb(state);
            }
            Context::notify_frame_needed();
        }
    };
    let initial_morph: f32 = anim_sig.get_untracked().get_morph_weight();
    let morph_slider_sig: Signal<f32> = Signal::new(initial_morph);
    let cb_morph: Option<Viewport3DAnimCallback> = on_animation_change.clone();
    let world_morph: Option<Rc<RefCell<World3D>>> = world_opt;
    let initial_clips: Vec<String> = anim_sig.get_untracked().get_clip_names().clone();
    let mut clip_buttons: Vec<NodeId> = Vec::with_capacity(initial_clips.len());
    for (clip_idx, clip_name) in initial_clips.into_iter().enumerate() {
        let cb_clip: Option<Viewport3DAnimCallback> = on_animation_change.clone();
        let on_pick_clip = move |_: &Event| {
            if let Some(mut state) = anim_sig.try_get_untracked() {
                let _: &mut EuvViewport3DAnimState =
                    state.set_clip_index(clip_idx).set_timeline_secs(0.0);
                let _: bool = anim_sig.set(state.clone());
                if let Some(cb) = cb_clip.as_ref() {
                    cb(state);
                }
                Context::notify_frame_needed();
            }
        };
        let btn: NodeId = view! {
            EuvButton {
                label: clip_name
                tokens: live
                outline()
                small()
                on_click: on_pick_clip
            }
        };
        clip_buttons.push(btn);
    }
    let ctx: Context = Context::current();
    let (morph_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let next_w: f32 = morph_slider_sig.get().clamp(0.0, 1.0);
            if let Some(mut state) = anim_sig.try_get_untracked()
                && (state.get_morph_weight() - next_w).abs() > 0.002
            {
                let _: &mut EuvViewport3DAnimState = state.set_morph_weight(next_w);
                let _: bool = anim_sig.set(state.clone());
                apply_anim_state_to_world(&world_morph, &state);
                if let Some(cb) = cb_morph.as_ref() {
                    cb(state);
                }
                Context::notify_frame_needed();
            }
        })
    });
    let pane_node: NodeId = view! {
        column {
            bind_style: pane_style
            text {
                style: info_style
                { status_text }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_ANIM_PLAY.to_string()
                    tokens: live
                    secondary()
                    small()
                    on_click: on_toggle_play
                }
                EuvButton {
                    label: VIEWPORT3D_ANIM_STEP_BACK.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_scrub_back
                }
                EuvButton {
                    label: VIEWPORT3D_ANIM_STEP_FWD.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_scrub_fwd
                }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_SKIN_LBS.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_set_lbs
                }
                EuvButton {
                    label: VIEWPORT3D_SKIN_DQS.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_set_dqs
                }
            }
            text {
                style: heading_style
                { VIEWPORT3D_MORPH_HEADING }
            }
            EuvSlider {
                value: morph_slider_sig
                min: 0.0
                max: 1.0
                tokens: live
            }
            if !clip_buttons.is_empty() {
                text {
                    style: heading_style
                    { VIEWPORT3D_CLIPS_HEADING }
                }
            }
            EuvActionRow {
                for clip_btn in clip_buttons {
                    { clip_btn }
                }
            }
        }
    };
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.attach_scope(pane_node, morph_scope);
        },
        (),
    );
    pane_node
}

/// Mounts the Principled BSDF Materials inspector pane with live Base Color, Metallic, Roughness, Clearcoat, and Emissive controls.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Signal<Option<usize>>` - Reactive selected material index signal.
/// - `Option<Signal<EuvViewport3DSceneSummary>>` - Optional scene summary holding Principled BSDF materials.
/// - `Option<Rc<RefCell<World3D>>>` - Optional live world updated immediately on material edits.
/// - `Option<Viewport3DMaterialCallback>` - Optional material mutation callback.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Materials pane node handle.
fn mount_viewport3d_materials_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    selected_material: Signal<Option<usize>>,
    scene_summary: Option<Signal<EuvViewport3DSceneSummary>>,
    world_opt: Option<Rc<RefCell<World3D>>>,
    on_material_change: Option<Viewport3DMaterialCallback>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Materials;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let geometry: ThemeGeometry = live.get_geometry();
    let materials_list: Vec<EuvViewport3DMaterialItem> = scene_summary
        .and_then(|sig: Signal<EuvViewport3DSceneSummary>| sig.try_get_untracked())
        .map(|summary: EuvViewport3DSceneSummary| summary.get_materials().clone())
        .unwrap_or_default();
    let empty_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.0))
        Text::Color(palette.get_muted_foreground())
    };
    if materials_list.is_empty() {
        return view! {
            column {
                bind_style: pane_style
                text {
                    style: empty_style
                    { VIEWPORT3D_EMPTY_MATERIALS }
                }
            }
        };
    }
    let mut cards: Vec<NodeId> = Vec::with_capacity(materials_list.len());
    for mat_item in materials_list.into_iter() {
        let mat_idx: usize = mat_item.get_index();
        let mat_name: String = mat_item.get_name().clone();
        let mat_state: Signal<EuvViewport3DMaterialItem> = Signal::new(mat_item);
        let tint_cursor: Rc<Cell<usize>> = Rc::new(Cell::new(0));
        let summary_text = move || -> String {
            let cur: EuvViewport3DMaterialItem = mat_state.get();
            format!(
                "metal {:.2} | rough {:.2} | coat {:.2} | glow {:.1}",
                cur.get_metallic(),
                cur.get_roughness(),
                cur.get_clearcoat(),
                cur.get_emissive_strength(),
            )
        };
        let cb_r_dec: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_r_dec: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_rough_dec = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_roughness() - 0.1).clamp(0.04, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_roughness(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_r_dec, mat_idx, &cur);
                if let Some(cb) = cb_r_dec.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_r_inc: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_r_inc: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_rough_inc = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_roughness() + 0.1).clamp(0.04, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_roughness(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_r_inc, mat_idx, &cur);
                if let Some(cb) = cb_r_inc.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_m_dec: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_m_dec: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_metal_dec = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_metallic() - 0.1).clamp(0.0, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_metallic(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_m_dec, mat_idx, &cur);
                if let Some(cb) = cb_m_dec.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_m_inc: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_m_inc: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_metal_inc = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_metallic() + 0.1).clamp(0.0, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_metallic(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_m_inc, mat_idx, &cur);
                if let Some(cb) = cb_m_inc.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_tint: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_tint: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_cycle_tint = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next_i: usize = (tint_cursor.get() + 1) % VIEWPORT3D_BASE_COLOR_PRESETS.len();
                tint_cursor.set(next_i);
                let _: &mut EuvViewport3DMaterialItem =
                    cur.set_base_color(VIEWPORT3D_BASE_COLOR_PRESETS[next_i]);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_tint, mat_idx, &cur);
                if let Some(cb) = cb_tint.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_coat: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_coat: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_coat_inc = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = if cur.get_clearcoat() >= 0.95 {
                    0.0
                } else {
                    (cur.get_clearcoat() + 0.25).min(1.0)
                };
                let _: &mut EuvViewport3DMaterialItem = cur.set_clearcoat(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_coat, mat_idx, &cur);
                if let Some(cb) = cb_coat.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let cb_glow: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let world_glow: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let on_glow_inc = move |_: &Event| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = if cur.get_emissive_strength() >= 2.5 {
                    0.0
                } else {
                    cur.get_emissive_strength() + 0.5
                };
                let _: &mut EuvViewport3DMaterialItem = cur.set_emissive_strength(next);
                let _: bool = mat_state.set(cur.clone());
                apply_material_item_to_world(&world_glow, mat_idx, &cur);
                if let Some(cb) = cb_glow.as_ref() {
                    cb(mat_idx, cur);
                }
                Context::notify_frame_needed();
            }
        };
        let card_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Paint::Background(palette.get_muted())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Layout::Overflow(Overflow::Hidden)
        };
        let name_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(palette.get_foreground())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let metric_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(palette.get_muted_foreground())
        };
        let card_node: NodeId = view! {
            column {
                style: card_style
                text {
                    style: name_style
                    { mat_name }
                }
                text {
                    style: metric_style
                    { summary_text }
                }
                EuvActionRow {
                    EuvButton {
                        label: VIEWPORT3D_MAT_ROUGH_DEC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_rough_dec
                    }
                    EuvButton {
                        label: VIEWPORT3D_MAT_ROUGH_INC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_rough_inc
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: VIEWPORT3D_MAT_METAL_DEC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_metal_dec
                    }
                    EuvButton {
                        label: VIEWPORT3D_MAT_METAL_INC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_metal_inc
                    }
                }
                EuvActionRow {
                    EuvButton {
                        label: VIEWPORT3D_MAT_BASE_CYCLE.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_cycle_tint
                    }
                    EuvButton {
                        label: VIEWPORT3D_MAT_COAT_INC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_coat_inc
                    }
                    EuvButton {
                        label: VIEWPORT3D_MAT_EMISSIVE_INC.to_string()
                        tokens: live
                        outline()
                        small()
                        on_click: on_glow_inc
                    }
                }
            }
        };
        cards.push(card_node);
    }
    view! {
        column {
            bind_style: pane_style
            for card in cards {
                { card }
            }
        }
    }
}

/// Mounts the Camera & Debug Shading inspector pane displaying live orbit/FOV coordinates, multi-camera switcher, navigation mode, debug shading modes, and one-click Blender preset views.
///
/// # Arguments
///
/// - `&Viewport3DInspectorSpec` - Bundled inspector signals, live world, scene summary, callbacks, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Camera pane node handle.
fn mount_viewport3d_camera_pane(spec: &Viewport3DInspectorSpec) -> NodeId {
    let Viewport3DInspectorSpec {
        active_tab,
        camera: camera_sig,
        active_camera: active_camera_sig,
        debug_view: debug_view_sig,
        scene_summary,
        world: world_opt,
        on_camera_switch,
        on_debug_view_change,
        tokens: base_tokens,
        ..
    } = spec.clone();
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Camera;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let readout_text = move || -> String { format_viewport3d_camera_readout(camera_sig.get()) };
    let readout_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    let heading_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::SemiBold)
        Text::Color(palette.get_foreground())
    };
    let on_reset = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_reset();
        let _: bool = camera_sig.set(cam);
        let _: bool = active_camera_sig.set_if_changed(None);
    };
    let on_top = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_top();
        let _: bool = camera_sig.set(cam);
        let _: bool = active_camera_sig.set_if_changed(None);
    };
    let on_front = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_front();
        let _: bool = camera_sig.set(cam);
        let _: bool = active_camera_sig.set_if_changed(None);
    };
    let on_side = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_side();
        let _: bool = camera_sig.set(cam);
        let _: bool = active_camera_sig.set_if_changed(None);
    };
    let on_nav_orbit = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        let _: &mut EuvViewport3DCameraState =
            cam.set_navigation_mode(EuvViewport3DNavigationMode::Orbit);
        let _: bool = camera_sig.set(cam);
    };
    let on_nav_pan = move |_: &Event| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        let _: &mut EuvViewport3DCameraState =
            cam.set_navigation_mode(EuvViewport3DNavigationMode::Pan);
        let _: bool = camera_sig.set(cam);
    };
    let world_orb: Option<Rc<RefCell<World3D>>> = world_opt.clone();
    let cb_orb: Option<Viewport3DCameraSwitchCallback> = on_camera_switch.clone();
    let on_cam_orbit = move |_: &Event| {
        let _: bool = active_camera_sig.set_if_changed(None);
        if let Some(world_rc) = world_orb.as_ref()
            && let Ok(mut world_guard) = world_rc.try_borrow_mut()
        {
            let _: bool = world_guard.set_active_scene_camera(None);
        }
        if let Some(cb) = cb_orb.as_ref() {
            cb(None);
        }
        Context::notify_frame_needed();
    };
    let cam_names: Vec<String> = scene_summary
        .and_then(|sig: Signal<EuvViewport3DSceneSummary>| sig.try_get_untracked())
        .map(|summary: EuvViewport3DSceneSummary| summary.get_cameras().clone())
        .unwrap_or_default();
    let mut cam_buttons: Vec<NodeId> = Vec::with_capacity(cam_names.len() + 1);
    cam_buttons.push(view! {
        EuvButton {
            label: VIEWPORT3D_CAM_ORBIT.to_string()
            tokens: live
            outline()
            small()
            on_click: on_cam_orbit
        }
    });
    for (cam_idx, cam_name) in cam_names.into_iter().enumerate() {
        let world_c: Option<Rc<RefCell<World3D>>> = world_opt.clone();
        let cb_c: Option<Viewport3DCameraSwitchCallback> = on_camera_switch.clone();
        let on_cam_pick = move |_: &Event| {
            let _: bool = active_camera_sig.set_if_changed(Some(cam_idx));
            if let Some(world_rc) = world_c.as_ref()
                && let Ok(mut world_guard) = world_rc.try_borrow_mut()
            {
                let _: bool = world_guard.set_active_scene_camera(Some(cam_idx));
            }
            if let Some(cb) = cb_c.as_ref() {
                cb(Some(cam_idx));
            }
            Context::notify_frame_needed();
        };
        cam_buttons.push(view! {
            EuvButton {
                label: cam_name
                tokens: live
                outline()
                small()
                on_click: on_cam_pick
            }
        });
    }
    let debug_modes: [EuvViewport3DDebugView; 4] = [
        EuvViewport3DDebugView::LitPbr,
        EuvViewport3DDebugView::Meshlets,
        EuvViewport3DDebugView::LodHeatmap,
        EuvViewport3DDebugView::MipResidency,
    ];
    let mut debug_buttons: Vec<NodeId> = Vec::with_capacity(debug_modes.len());
    for mode_item in debug_modes {
        let cb_dbg: Option<Viewport3DDebugViewCallback> = on_debug_view_change.clone();
        let on_dbg_click = move |_: &Event| {
            let _: bool = debug_view_sig.set_if_changed(mode_item);
            if let Some(cb) = cb_dbg.as_ref() {
                cb(mode_item);
            }
            Context::notify_frame_needed();
        };
        debug_buttons.push(view! {
            EuvButton {
                label: mode_item.label().to_string()
                tokens: live
                outline()
                small()
                on_click: on_dbg_click
            }
        });
    }
    view! {
        column {
            bind_style: pane_style
            text {
                style: readout_style
                { readout_text }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_NAV_ORBIT.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_nav_orbit
                }
                EuvButton {
                    label: VIEWPORT3D_NAV_PAN.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_nav_pan
                }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_CAM_RESET.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_reset
                }
                EuvButton {
                    label: VIEWPORT3D_CAM_TOP.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_top
                }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_CAM_FRONT.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_front
                }
                EuvButton {
                    label: VIEWPORT3D_CAM_SIDE.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_side
                }
            }
            text {
                style: heading_style
                { VIEWPORT3D_CAMERAS_HEADING }
            }
            EuvActionRow {
                for cam_btn in cam_buttons {
                    { cam_btn }
                }
            }
            text {
                style: heading_style
                { VIEWPORT3D_DEBUG_HEADING }
            }
            EuvActionRow {
                for dbg_btn in debug_buttons {
                    { dbg_btn }
                }
            }
        }
    }
}

/// Mounts the Blender Live-Link inspector pane displaying endpoint URL, sync counters, Connect/Disconnect toggle, and SSE Reload trigger.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Option<Signal<EuvViewport3DLiveLinkState>>` - Optional Live-Link telemetry signal.
/// - `Option<Viewport3DLiveLinkCallback>` - Optional connect/disconnect toggle callback.
/// - `Option<Viewport3DLiveLinkReloadCallback>` - Optional immediate SSE reload trigger callback.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Live-Link pane node handle.
fn mount_viewport3d_live_link_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    live_link: Option<Signal<EuvViewport3DLiveLinkState>>,
    on_live_link_toggle: Option<Viewport3DLiveLinkCallback>,
    on_live_link_reload: Option<Viewport3DLiveLinkReloadCallback>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::LiveLink;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(display_mode)
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_SM))
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let link_sig: Signal<EuvViewport3DLiveLinkState> =
        live_link.unwrap_or_else(|| Signal::new(EuvViewport3DLiveLinkState::default()));
    let info_text = move || -> String {
        let state: EuvViewport3DLiveLinkState = link_sig.get();
        format!(
            "Status: {}\nURL: {}\nSeq: {} | Deltas: {} | Assets: {}",
            viewport3d_status_label(state.get_status()),
            state.get_endpoint_url(),
            state.get_last_seq(),
            state.get_delta_count(),
            state.get_asset_count(),
        )
    };
    let info_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Color(palette.get_muted_foreground())
    };
    let on_toggle = move |_: &Event| {
        let mut cur: EuvViewport3DLiveLinkState = link_sig.get_untracked();
        let next_connect: bool = matches!(
            cur.get_status(),
            EuvViewport3DLiveLinkStatus::Disconnected | EuvViewport3DLiveLinkStatus::Error
        );
        let next_status: EuvViewport3DLiveLinkStatus = if next_connect {
            EuvViewport3DLiveLinkStatus::Connecting
        } else {
            EuvViewport3DLiveLinkStatus::Disconnected
        };
        let _: &mut EuvViewport3DLiveLinkState = cur.set_status(next_status);
        let _: bool = link_sig.set(cur);
        if let Some(cb) = on_live_link_toggle.as_ref() {
            cb(next_connect);
        }
    };
    let on_reload = move |_: &Event| {
        let mut cur: EuvViewport3DLiveLinkState = link_sig.get_untracked();
        let next_seq: u64 = cur.get_last_seq().saturating_add(1);
        let next_deltas: u64 = cur.get_delta_count().saturating_add(1);
        let _: &mut EuvViewport3DLiveLinkState = cur
            .set_status(EuvViewport3DLiveLinkStatus::Syncing)
            .set_last_seq(next_seq)
            .set_delta_count(next_deltas)
            .set_last_message(VIEWPORT3D_STATUS_RELOAD_MSG.to_string());
        let _: bool = link_sig.set(cur);
        if let Some(cb) = on_live_link_reload.as_ref() {
            cb();
        }
        Context::notify_frame_needed();
    };
    let initial_connected: bool = matches!(
        link_sig.get_untracked().get_status(),
        EuvViewport3DLiveLinkStatus::Connected
            | EuvViewport3DLiveLinkStatus::Connecting
            | EuvViewport3DLiveLinkStatus::Syncing
    );
    let toggle_label: String = if initial_connected {
        VIEWPORT3D_LINK_DISCONNECT.to_string()
    } else {
        VIEWPORT3D_LINK_CONNECT.to_string()
    };
    view! {
        column {
            bind_style: pane_style
            text {
                style: info_style
                { info_text }
            }
            EuvActionRow {
                EuvButton {
                    label: toggle_label
                    tokens: live
                    fill: true
                    small()
                    on_click: on_toggle
                }
            }
            EuvActionRow {
                EuvButton {
                    label: VIEWPORT3D_LINK_RELOAD.to_string()
                    tokens: live
                    outline()
                    fill: true
                    small()
                    on_click: on_reload
                }
            }
        }
    }
}
