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
pub fn project_world_point_to_viewport(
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
pub fn draw_viewport3d_studio_grid(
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

/// Renders an attached `World3D` through a lazily allocated `Renderer3D` into `display_list`, syncing the active camera state safely without re-entrant borrows.
///
/// # Arguments
///
/// - `&Rc<RefCell<World3D>>` - Shared mutable 3D scene graph.
/// - `&Rc<RefCell<Option<Box<Renderer3D>>>>` - Shared lazily allocated 3D renderer.
/// - `EuvViewport3DCameraState` - Active interactive viewport camera.
/// - `RenderQualityConfig` - Active quality preset / resolution scale.
/// - `Rect` - Target logical viewport bounds.
/// - `&mut DisplayList` - Destination draw list receiving the rendered RGBA8 image frame.
pub(crate) fn draw_viewport3d_world_frame(
    world_rc: &Rc<RefCell<World3D>>,
    renderer_rc: &Rc<RefCell<Option<Box<Renderer3D>>>>,
    camera_state: EuvViewport3DCameraState,
    quality: RenderQualityConfig,
    bounds: Rect,
    display_list: &mut DisplayList,
) {
    let width_u32: u32 = (bounds.get_width().round().max(64.0) as u32).min(1920);
    let height_u32: u32 = (bounds.get_height().round().max(64.0) as u32).min(1080);
    let rendered_opt: Option<ImageBuffer> = {
        let world_borrow: Result<RefMut<'_, World3D>, _> = world_rc.try_borrow_mut();
        let renderer_borrow: Result<RefMut<'_, Option<Box<Renderer3D>>>, _> =
            renderer_rc.try_borrow_mut();
        if let (Ok(mut world_guard), Ok(mut renderer_slot)) = (world_borrow, renderer_borrow) {
            let renderer_guard: &mut Renderer3D =
                renderer_slot.get_or_insert_with(|| Box::new(Renderer3D::default()));
            world_guard.set_camera(camera_state.to_camera3d());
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
        });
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
pub const fn viewport3d_status_label(status: EuvViewport3DLiveLinkStatus) -> &'static str {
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
pub const fn viewport3d_status_tone(status: EuvViewport3DLiveLinkStatus) -> EuvTone {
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
pub fn format_viewport3d_camera_readout(camera_state: EuvViewport3DCameraState) -> String {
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
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_down = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_up = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_toggle = move |_: &UiEvent| {
        let next: bool = !fs_sig.get_untracked();
        let _: bool = fs_sig.set_if_changed(next);
    };
    let btn_style = move || -> Style {
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let palette: ThemePalette = live.get_palette();
        let geometry: ThemeGeometry = live.get_geometry();
        let surface: SurfaceColors = palette.interaction_colors(
            InteractionRole::SecondarySurface,
            is_fullscreen_view,
            hovered_sig.get(),
            pressed_sig.get(),
        );
        style! {
            FlexDirection::Row
            Width(Length::Px(VIEWPORT3D_FS_BTN_SIZE))
            Height(Length::Px(VIEWPORT3D_FS_BTN_SIZE))
            JustifyContent::Center
            AlignItems::Center
            Radius(geometry.get_radius_md())
            Background(surface.get_bg())
            Border::new(geometry.get_border_width(), surface.get_border())
            CursorIcon::Pointer
            StopEventPropagation(true)
        }
    };
    let paint_icon = move |bounds: Rect, display_list: &mut DisplayList| {
        let live: ThemeTokens = live_tokens_untracked(base_tokens);
        let surface: SurfaceColors = live.get_palette().interaction_colors(
            InteractionRole::SecondarySurface,
            is_fullscreen_view,
            hovered_sig.get_untracked(),
            pressed_sig.get_untracked(),
        );
        let icon: EuvIconName = if is_fullscreen_view {
            EuvIconName::Minimize
        } else {
            EuvIconName::Maximize
        };
        draw_euv_icon(icon, bounds, display_list, surface.get_fg());
    };
    let icon_canvas_style: Style = style! {
        Width(Length::Px(VIEWPORT3D_ICON_SIZE))
        Height(Length::Px(VIEWPORT3D_ICON_SIZE))
    };
    let label: String = if is_fullscreen_view {
        VIEWPORT3D_A11Y_EXIT_FS.to_string()
    } else {
        VIEWPORT3D_A11Y_ENTER_FS.to_string()
    };
    view! {
        row {
            bind_style: btn_style
            role: A11yRole::Button
            a11y_label: label
            a11y_hint: VIEWPORT3D_TEST_ID_FS_BTN.to_string()
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_pointer_down: on_down
            on_pointer_up: on_up
            on_click: on_toggle
            canvas {
                style: icon_canvas_style
                painter: paint_icon
            }
        }
    }
}

/// Mounts the interactive 3D viewport canvas surface handling pointer orbit/pan, wheel zoom, and keyboard navigation.
///
/// # Arguments
///
/// - `Viewport3DCanvasSpec` - Bundled camera, fullscreen, world/painter, key callback, title, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive 3D canvas handle.
pub(crate) fn mount_viewport3d_canvas_surface(spec: Viewport3DCanvasSpec) -> NodeId {
    let Viewport3DCanvasSpec {
        camera: camera_sig,
        fullscreen: fs_sig,
        world: world_opt,
        renderer: renderer_cell,
        quality: quality_opt,
        painter: painter_opt,
        on_key_input: on_key_opt,
        title: title_label,
        tokens: base_tokens,
    } = spec;
    let drag_cell: Rc<RefCell<EuvViewport3DDragState>> =
        Rc::new(RefCell::new(EuvViewport3DDragState::default()));
    let drag_down: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_down = move |event: &UiEvent| {
        if let UiEventKind::PointerDown(pos) = event.get_kind()
            && let Ok(mut guard) = drag_down.try_borrow_mut()
        {
            let _: &mut EuvViewport3DDragState = guard.set_dragging(true).set_last_pos(*pos);
        }
    };
    let drag_move: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_move = move |event: &UiEvent| {
        let UiEventKind::PointerMove(pos) = event.get_kind() else {
            return;
        };
        let delta_opt: Option<(f32, f32)> = {
            if let Ok(mut guard) = drag_move.try_borrow_mut() {
                if guard.get_dragging() {
                    let prev: Point = guard.get_last_pos();
                    let dx: f32 = pos.get_x() - prev.get_x();
                    let dy: f32 = pos.get_y() - prev.get_y();
                    let _: &mut EuvViewport3DDragState = guard.set_last_pos(*pos);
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
            notify_frame_needed();
        }
    };
    let drag_up: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_up = move |_: &UiEvent| {
        if let Ok(mut guard) = drag_up.try_borrow_mut() {
            let _: &mut EuvViewport3DDragState = guard.set_dragging(false);
        }
    };
    let drag_leave: Rc<RefCell<EuvViewport3DDragState>> = Rc::clone(&drag_cell);
    let on_pointer_leave = move |_: &UiEvent| {
        if let Ok(mut guard) = drag_leave.try_borrow_mut() {
            let _: &mut EuvViewport3DDragState = guard.set_dragging(false);
        }
    };
    let on_scroll = move |event: &UiEvent| {
        if let UiEventKind::Scroll(delta) = event.get_kind()
            && let Some(mut cam) = camera_sig.try_get_untracked()
        {
            cam.apply_zoom_delta(delta.get_y());
            let _: bool = camera_sig.set(cam);
            notify_frame_needed();
        }
    };
    let on_key_down = move |event: &UiEvent| {
        let UiEventKind::KeyDown(code, mods) = event.get_kind() else {
            return;
        };
        if *code == KeyCode::Character('f') || *code == KeyCode::Character('F') {
            let next_fs: bool = !fs_sig.get_untracked();
            let _: bool = fs_sig.set_if_changed(next_fs);
        } else if let Some(mut cam) = camera_sig.try_get_untracked()
            && cam.apply_key_navigation(*code, *mods)
        {
            let _: bool = camera_sig.set(cam);
            notify_frame_needed();
        }
        if let Some(callback) = on_key_opt.as_ref() {
            callback(*code, *mods);
        }
    };
    let paint_canvas = move |bounds: Rect, display_list: &mut DisplayList| {
        let cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        if let Some(custom_painter) = painter_opt.as_ref() {
            custom_painter(bounds, cam, display_list);
            return;
        }
        if let Some(world_rc) = world_opt.as_ref() {
            let quality: RenderQualityConfig = quality_opt
                .and_then(|q_sig: Signal<RenderQualityConfig>| q_sig.try_get_untracked())
                .unwrap_or_else(|| RenderQualityConfig::from_preset(QualityPreset::Medium));
            draw_viewport3d_world_frame(
                world_rc,
                &renderer_cell,
                cam,
                quality,
                bounds,
                display_list,
            );
            return;
        }
        let live_tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        draw_viewport3d_studio_grid(cam, bounds, display_list, live_tokens);
    };
    let canvas_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Percent(100.0))
        FlexGrow(1.0)
        CursorIcon::Grab
        StopScrollPropagation(true)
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
    let ctx: Context = current_context();
    let scene_watch: SceneHandle = ctx.get_scene().clone();
    let (cam_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let _: EuvViewport3DCameraState = camera_sig.get();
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

/// Mounts the optional collapsible Blender Studio inspector rail (`Scene`, `Materials`, `Camera`, `Live-Link`).
///
/// # Arguments
///
/// - `Viewport3DInspectorSpec` - Bundled inspector signals, scene/Live-Link summaries, callbacks, and theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted collapsible Studio inspector rail handle.
pub(crate) fn mount_viewport3d_inspector_rail(spec: Viewport3DInspectorSpec) -> NodeId {
    let Viewport3DInspectorSpec {
        inspector_open,
        active_tab,
        camera: camera_sig,
        selected_node,
        selected_material,
        scene_summary,
        live_link,
        on_select_node,
        on_material_change,
        on_live_link_toggle,
        tokens: base_tokens,
    } = spec;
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
            FlexDirection::Column
            display_mode
            Width(Length::Px(VIEWPORT3D_INSPECTOR_WIDTH))
            FlexShrink(0.0)
            Height(Length::Percent(100.0))
            Padding(Edges::all(SPACE_MD))
            Gap(SPACE_SM)
            Background(live_p.get_card())
            Border::new(live_g.get_border_width(), live_p.get_border())
            Radius(live_g.get_radius_md())
            Overflow::Hidden
        }
    };
    let header_row_style: Style = style! {
        Width(Length::Percent(100.0))
        JustifyContent::SpaceBetween
        AlignItems::Center
        Gap(SPACE_SM)
    };
    let heading_style: Style = style! {
        FontSize(13.0)
        FontWeight::SemiBold
        TextColor(palette.get_card_foreground())
        FlexShrink(1.0)
        MinWidth(Length::Px(0.0))
        TextOverflow::Ellipsis
    };
    let on_hide = move |_: &UiEvent| {
        let _: bool = inspector_open.set_if_changed(false);
    };
    let tab_bar_style: Style = style! {
        Width(Length::Percent(100.0))
        Gap(SPACE_XS)
    };
    let tab_scene_btn: NodeId = mount_viewport3d_tab_button(
        VIEWPORT3D_TAB_SCENE,
        EuvViewport3DInspectorTab::Scene,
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
    let scene_pane: NodeId = mount_viewport3d_scene_pane(
        active_tab,
        selected_node,
        scene_summary,
        on_select_node,
        base_tokens,
    );
    let materials_pane: NodeId = mount_viewport3d_materials_pane(
        active_tab,
        selected_material,
        scene_summary,
        on_material_change,
        base_tokens,
    );
    let camera_pane: NodeId = mount_viewport3d_camera_pane(active_tab, camera_sig, base_tokens);
    let live_link_pane: NodeId =
        mount_viewport3d_live_link_pane(active_tab, live_link, on_live_link_toggle, base_tokens);
    let divider_style: Style = style! {
        Width(Length::Percent(100.0))
        Height(Length::Px(geometry.get_border_width()))
        Background(palette.get_border())
    };
    let body_scroll_style: Style = style! {
        FlexDirection::Column
        Width(Length::Percent(100.0))
        FlexGrow(1.0)
        MinHeight(Length::Px(0.0))
        Gap(SPACE_SM)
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
    let on_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_down = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_up = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_click = move |_: &UiEvent| {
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
            FlexGrow(1.0)
            FlexShrink(1.0)
            FlexBasis(Length::Px(0.0))
            MinWidth(Length::Px(0.0))
            Height(Length::Px(28.0))
            Padding(Edges::symmetric(0.0, SPACE_XS))
            JustifyContent::Center
            AlignItems::Center
            Radius(geometry.get_radius_sm())
            Background(surface.get_bg())
            Border::new(geometry.get_border_width(), surface.get_border())
            CursorIcon::Pointer
            Overflow::Hidden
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
            FontSize(11.0)
            FontWeight::SemiBold
            TextColor(surface.get_fg())
            TextOverflow::Ellipsis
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

/// Mounts the Scene hierarchy inspector pane displaying collections, triangle totals, and selectable nodes.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Signal<Option<u32>>` - Reactive selected node signal.
/// - `Option<Signal<EuvViewport3DSceneSummary>>` - Optional scene summary signal.
/// - `Option<Viewport3DNodeCallback>` - Optional selection hook.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Scene pane node handle.
fn mount_viewport3d_scene_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    selected_node: Signal<Option<u32>>,
    scene_summary: Option<Signal<EuvViewport3DSceneSummary>>,
    on_select_node: Option<Viewport3DNodeCallback>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Scene;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_XS)
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let geometry: ThemeGeometry = live.get_geometry();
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
    let meta_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(11.5)
        TextColor(palette.get_muted_foreground())
    };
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
        let on_pick = move |_: &UiEvent| {
            let _: bool = selected_node.set_if_changed(Some(node_index));
            if let Some(cb) = cb_clone.as_ref() {
                cb(node_index);
            }
        };
        let row_style = move || -> Style {
            let cur_tok: ThemeTokens = use_live_tokens(base_tokens);
            let is_selected: bool = selected_node.get() == Some(node_index);
            let surface: SurfaceColors = cur_tok.get_palette().interaction_colors(
                InteractionRole::SecondarySurface,
                is_selected,
                false,
                false,
            );
            style! {
                Width(Length::Percent(100.0))
                Padding(Edges::new(SPACE_XS, SPACE_SM, SPACE_XS, indent_px))
                Radius(geometry.get_radius_sm())
                Background(surface.get_bg())
                Border::new(geometry.get_border_width(), surface.get_border())
                CursorIcon::Pointer
                Overflow::Hidden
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
                Width(Length::Percent(100.0))
                FontSize(12.0)
                TextColor(surface.get_fg())
                TextOverflow::Ellipsis
            }
        };
        let row_id: NodeId = view! {
            row {
                bind_style: row_style
                role: A11yRole::Button
                a11y_label: label_text.clone()
                on_click: on_pick
                text {
                    bind_style: label_style
                    { label_text }
                }
            }
        };
        node_rows.push(row_id);
    }
    view! {
        column {
            bind_style: pane_style
            text {
                style: meta_style
                { meta_text }
            }
            for row_node in node_rows {
                { row_node }
            }
        }
    }
}

/// Mounts the Principled BSDF Materials inspector pane with quick metallic/roughness adjustment controls.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Signal<Option<usize>>` - Reactive selected material index signal.
/// - `Option<Signal<EuvViewport3DSceneSummary>>` - Optional scene summary holding Principled BSDF materials.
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
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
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
        Width(Length::Percent(100.0))
        FontSize(12.0)
        TextColor(palette.get_muted_foreground())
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
        let summary_text = move || -> String {
            let cur: EuvViewport3DMaterialItem = mat_state.get();
            format!(
                "metal {:.2} | rough {:.2} | ior {:.2} | coat {:.2}",
                cur.get_metallic(),
                cur.get_roughness(),
                cur.get_ior(),
                cur.get_clearcoat(),
            )
        };
        let cb_r_dec: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let on_rough_dec = move |_: &UiEvent| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_roughness() - 0.1).clamp(0.04, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_roughness(next);
                let _: bool = mat_state.set(cur.clone());
                if let Some(cb) = cb_r_dec.as_ref() {
                    cb(mat_idx, cur);
                }
            }
        };
        let cb_r_inc: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let on_rough_inc = move |_: &UiEvent| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_roughness() + 0.1).clamp(0.04, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_roughness(next);
                let _: bool = mat_state.set(cur.clone());
                if let Some(cb) = cb_r_inc.as_ref() {
                    cb(mat_idx, cur);
                }
            }
        };
        let cb_m_dec: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let on_metal_dec = move |_: &UiEvent| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_metallic() - 0.1).clamp(0.0, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_metallic(next);
                let _: bool = mat_state.set(cur.clone());
                if let Some(cb) = cb_m_dec.as_ref() {
                    cb(mat_idx, cur);
                }
            }
        };
        let cb_m_inc: Option<Viewport3DMaterialCallback> = on_material_change.clone();
        let on_metal_inc = move |_: &UiEvent| {
            let _: bool = selected_material.set_if_changed(Some(mat_idx));
            if let Some(mut cur) = mat_state.try_get_untracked() {
                let next: f32 = (cur.get_metallic() + 0.1).clamp(0.0, 1.0);
                let _: &mut EuvViewport3DMaterialItem = cur.set_metallic(next);
                let _: bool = mat_state.set(cur.clone());
                if let Some(cb) = cb_m_inc.as_ref() {
                    cb(mat_idx, cur);
                }
            }
        };
        let card_style: Style = style! {
            Width(Length::Percent(100.0))
            Padding(Edges::all(SPACE_SM))
            Gap(SPACE_XS)
            Radius(geometry.get_radius_sm())
            Background(palette.get_muted())
            Border::new(geometry.get_border_width(), palette.get_border())
            Overflow::Hidden
        };
        let name_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(12.0)
            FontWeight::SemiBold
            TextColor(palette.get_foreground())
            TextOverflow::Ellipsis
        };
        let metric_style: Style = style! {
            Width(Length::Percent(100.0))
            FontSize(11.0)
            FontFamily::Monospace
            TextColor(palette.get_muted_foreground())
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

/// Mounts the Camera inspector pane displaying live orbit/FOV coordinates and one-click Blender preset views.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Signal<EuvViewport3DCameraState>` - Shared reactive camera state signal.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Camera pane node handle.
fn mount_viewport3d_camera_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    camera_sig: Signal<EuvViewport3DCameraState>,
    base_tokens: ThemeTokens,
) -> NodeId {
    let pane_style = move || -> Style {
        let visible: bool = active_tab.get() == EuvViewport3DInspectorTab::Camera;
        let display_mode: Display = if visible {
            Display::Flex
        } else {
            Display::None
        };
        style! {
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
        }
    };
    let live: ThemeTokens = live_tokens_untracked(base_tokens);
    let palette: ThemePalette = live.get_palette();
    let readout_text = move || -> String { format_viewport3d_camera_readout(camera_sig.get()) };
    let readout_style: Style = style! {
        Width(Length::Percent(100.0))
        FontSize(11.5)
        FontFamily::Monospace
        TextColor(palette.get_muted_foreground())
    };
    let on_reset = move |_: &UiEvent| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_reset();
        let _: bool = camera_sig.set(cam);
    };
    let on_top = move |_: &UiEvent| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_top();
        let _: bool = camera_sig.set(cam);
    };
    let on_front = move |_: &UiEvent| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_front();
        let _: bool = camera_sig.set(cam);
    };
    let on_side = move |_: &UiEvent| {
        let mut cam: EuvViewport3DCameraState = camera_sig.get_untracked();
        cam.apply_preset_side();
        let _: bool = camera_sig.set(cam);
    };
    view! {
        column {
            bind_style: pane_style
            text {
                style: readout_style
                { readout_text }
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
        }
    }
}

/// Mounts the Blender Live-Link inspector pane displaying endpoint URL, sync counters, and Connect/Disconnect toggle.
///
/// # Arguments
///
/// - `Signal<EuvViewport3DInspectorTab>` - Active inspector tab signal.
/// - `Option<Signal<EuvViewport3DLiveLinkState>>` - Optional Live-Link telemetry signal.
/// - `Option<Viewport3DLiveLinkCallback>` - Optional connect/disconnect toggle callback.
/// - `ThemeTokens` - Base theme tokens.
///
/// # Returns
///
/// - `NodeId` - Mounted Live-Link pane node handle.
fn mount_viewport3d_live_link_pane(
    active_tab: Signal<EuvViewport3DInspectorTab>,
    live_link: Option<Signal<EuvViewport3DLiveLinkState>>,
    on_live_link_toggle: Option<Viewport3DLiveLinkCallback>,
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
            FlexDirection::Column
            display_mode
            Width(Length::Percent(100.0))
            Gap(SPACE_SM)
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
        Width(Length::Percent(100.0))
        FontSize(11.5)
        FontFamily::Monospace
        TextColor(palette.get_muted_foreground())
    };
    let on_toggle = move |_: &UiEvent| {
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
            EuvButton {
                label: toggle_label
                tokens: live
                fill: true
                small()
                on_click: on_toggle
            }
        }
    }
}
