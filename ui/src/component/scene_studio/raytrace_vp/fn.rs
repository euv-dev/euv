use super::*;

/// Returns the human-readable display label for a built-in `EuvRaytracePreset`.
///
/// # Arguments
///
/// - `EuvRaytracePreset` - Active built-in ray-tracing scene preset.
///
/// # Returns
///
/// - `&'static str` - Concise scene preset title.
#[must_use]
pub(crate) fn raytrace_preset_label(preset: EuvRaytracePreset) -> &'static str {
    match preset {
        EuvRaytracePreset::CornellBox => RT_VP_PRESET_CORNELL,
        EuvRaytracePreset::GlassGallery => RT_VP_PRESET_GALLERY,
        EuvRaytracePreset::LitOutdoor => RT_VP_PRESET_OUTDOOR,
        EuvRaytracePreset::Custom(_) => RT_VP_PRESET_CUSTOM,
    }
}

/// Returns the short HUD label for an `RtIntegratorMode`.
///
/// # Arguments
///
/// - `RtIntegratorMode` - Active ray-tracing integrator mode.
///
/// # Returns
///
/// - `&'static str` - Concise integrator label.
#[must_use]
pub(crate) fn raytrace_integrator_label(mode: RtIntegratorMode) -> &'static str {
    match mode {
        RtIntegratorMode::PathTrace => RT_VP_MODE_PATH_TRACE,
        RtIntegratorMode::Whitted => RT_VP_MODE_WHITTED,
        RtIntegratorMode::Rtao => RT_VP_MODE_RTAO,
        RtIntegratorMode::HybridPreview => RT_VP_MODE_HYBRID,
    }
}

/// Cycles `RtIntegratorMode` in deterministic interactive order (`PathTrace -> Whitted -> RTAO -> HybridPreview -> PathTrace`).
///
/// # Arguments
///
/// - `RtIntegratorMode` - Current integrator mode.
///
/// # Returns
///
/// - `RtIntegratorMode` - Next integrator mode in the cycle.
#[must_use]
pub(crate) fn next_raytrace_integrator(mode: RtIntegratorMode) -> RtIntegratorMode {
    match mode {
        RtIntegratorMode::PathTrace => RtIntegratorMode::Whitted,
        RtIntegratorMode::Whitted => RtIntegratorMode::Rtao,
        RtIntegratorMode::Rtao => RtIntegratorMode::HybridPreview,
        RtIntegratorMode::HybridPreview => RtIntegratorMode::PathTrace,
    }
}

/// Computes crisp viewport-aspect-preserving HiDPI framebuffer dimensions `(width, height)` for `EuvRaytraceViewport`.
///
/// # Arguments
///
/// - `Rect` - Live logical canvas bounds.
/// - `f32` - Active display physical `scale_factor`.
/// - `bool` - Whether the viewport is currently presented in fullscreen mode.
///
/// # Returns
///
/// - `(u32, u32)` - Multiple-of-8 `(width, height)` pixel dimensions (`>= 512x288` native, `>= 480x270` wasm).
#[must_use]
pub(crate) fn compute_raytrace_target_dims(
    bounds: Rect,
    scale_factor: f32,
    fullscreen: bool,
) -> (u32, u32) {
    let bw: f32 = bounds.get_width();
    let bh: f32 = bounds.get_height();
    let aspect: f32 = if bw.is_finite() && bh.is_finite() && bw >= 32.0 && bh >= 32.0 {
        (bw / bh).clamp(0.75, 2.5)
    } else {
        RT_VP_DEFAULT_ASPECT
    };
    let dpr: f32 = if scale_factor.is_finite() {
        scale_factor.clamp(0.5, 4.0)
    } else {
        1.0
    };
    let max_w: u32 = if fullscreen {
        RT_VP_AUTO_MAX_FS_W
    } else {
        RT_VP_AUTO_MAX_INLINE_W
    };
    let max_h: u32 = if fullscreen {
        RT_VP_AUTO_MAX_FS_H
    } else {
        RT_VP_AUTO_MAX_INLINE_H
    };
    let phys_w: f32 = if bw.is_finite() && bw >= 32.0 {
        bw * dpr
    } else {
        RT_VP_DEFAULT_RENDER_W as f32
    };
    let mut target_w: f32 = phys_w.clamp(RT_VP_AUTO_MIN_W as f32, max_w as f32);
    let mut target_h: f32 = target_w / aspect;
    if target_h > (max_h as f32) {
        target_h = max_h as f32;
        target_w = (target_h * aspect).clamp(RT_VP_AUTO_MIN_W as f32, max_w as f32);
    }
    if target_h < (RT_VP_AUTO_MIN_H as f32) {
        target_h = RT_VP_AUTO_MIN_H as f32;
        target_w = (target_h * aspect).clamp(RT_VP_AUTO_MIN_W as f32, max_w as f32);
    }
    let snapped_w: u32 = (((target_w / 8.0).round() as u32) * 8).clamp(RT_VP_AUTO_MIN_W, max_w);
    let snapped_h: u32 = (((target_h / 8.0).round() as u32) * 8).clamp(RT_VP_AUTO_MIN_H, max_h);
    (snapped_w, snapped_h)
}

/// Returns the default orbit camera parameters `(target, yaw, pitch, distance, fov_deg)` for `preset`.
///
/// # Arguments
///
/// - `EuvRaytracePreset` - Target scene preset.
///
/// # Returns
///
/// - `(Vec3, f32, f32, f32, f32)` - Tuple `(target, yaw_rad, pitch_rad, distance_m, vertical_fov_deg)`.
#[must_use]
pub(crate) fn default_raytrace_orbit(preset: EuvRaytracePreset) -> (Vec3, f32, f32, f32, f32) {
    match preset {
        EuvRaytracePreset::CornellBox => (Vec3::new(0.0, 1.85, 0.0), 0.0, 0.03, 5.4, 42.0),
        EuvRaytracePreset::GlassGallery => (Vec3::new(0.0, 0.85, 0.0), 0.18, 0.19, 4.4, 40.0),
        EuvRaytracePreset::LitOutdoor => (Vec3::new(0.0, 0.95, -0.3), 0.32, 0.22, 5.4, 44.0),
        EuvRaytracePreset::Custom(_) => (Vec3::new(0.0, 1.0, 0.0), 0.25, 0.18, 5.0, 42.0),
    }
}

/// Updates the orbit camera of an existing `RaytraceScene` in place without rebuilding meshes, BLAS, or TLAS.
///
/// # Arguments
///
/// - `&mut RaytraceScene` - Existing scene whose camera will be updated.
/// - `EuvRaytracePreset` - Active scene preset defining the orbit target and vertical FOV.
/// - `f32` - Viewport aspect ratio (`width / height`).
/// - `f32` - Horizontal orbit yaw angle in radians.
/// - `f32` - Vertical orbit elevation pitch angle in radians.
/// - `f32` - Distance from the orbit target in meters.
pub(crate) fn update_raytrace_preset_camera(
    scene: &mut RaytraceScene,
    preset: EuvRaytracePreset,
    aspect: f32,
    yaw: f32,
    pitch: f32,
    distance: f32,
) {
    let safe_aspect: f32 = if aspect.is_finite() && aspect > 0.1 {
        aspect
    } else {
        RT_VP_DEFAULT_ASPECT
    };
    let (target, _, _, default_dist, fov_deg): (Vec3, f32, f32, f32, f32) =
        default_raytrace_orbit(preset);
    let safe_dist: f32 = if distance.is_finite() && distance > 0.5 {
        distance
    } else {
        default_dist
    };
    let clamped_pitch: f32 = pitch.clamp(RT_VP_ORBIT_MIN_PITCH, RT_VP_ORBIT_MAX_PITCH);
    let cos_p: f32 = clamped_pitch.cos();
    let eye: Vec3 = Vec3::new(
        target.get_x() + yaw.sin() * cos_p * safe_dist,
        target.get_y() + clamped_pitch.sin() * safe_dist,
        target.get_z() + yaw.cos() * cos_p * safe_dist,
    );
    let cam: RtCamera =
        RtCamera::look_at(eye, target, Vec3::new(0.0, 1.0, 0.0), fov_deg, safe_aspect);
    scene.set_camera(cam);
    scene.bump_revision();
}

/// Constructs a `RaytraceScene` for `preset` with an orbit camera positioned at `(yaw, pitch, distance)`.
///
/// # Arguments
///
/// - `EuvRaytracePreset` - Scene preset to construct.
/// - `f32` - Viewport aspect ratio (`width / height`).
/// - `f32` - Horizontal orbit yaw angle in radians.
/// - `f32` - Vertical orbit elevation pitch angle in radians.
/// - `f32` - Distance from the orbit target in meters.
///
/// # Returns
///
/// - `RaytraceScene` - Ready-to-trace scene with rebuilt TLAS and positioned orbit camera.
#[must_use]
pub(crate) fn build_raytrace_preset_scene(
    preset: EuvRaytracePreset,
    aspect: f32,
    yaw: f32,
    pitch: f32,
    distance: f32,
) -> RaytraceScene {
    let safe_aspect: f32 = if aspect.is_finite() && aspect > 0.1 {
        aspect
    } else {
        RT_VP_DEFAULT_ASPECT
    };
    let mut scene: RaytraceScene = match preset {
        EuvRaytracePreset::CornellBox => RaytraceSceneBuilder::cornell_box(safe_aspect),
        EuvRaytracePreset::GlassGallery => RaytraceSceneBuilder::glass_gallery(safe_aspect),
        EuvRaytracePreset::LitOutdoor => RaytraceSceneBuilder::lit_outdoor(safe_aspect),
        EuvRaytracePreset::Custom(seed) => match seed % 3 {
            0 => RaytraceSceneBuilder::cornell_box(safe_aspect),
            1 => RaytraceSceneBuilder::glass_gallery(safe_aspect),
            _ => RaytraceSceneBuilder::lit_outdoor(safe_aspect),
        },
    };
    update_raytrace_preset_camera(&mut scene, preset, safe_aspect, yaw, pitch, distance);
    scene
}

/// Formats a single-line ray-tracing HUD telemetry string displaying preset, integrator, denoiser, SPP, and throughput.
///
/// # Arguments
///
/// - `EuvRaytracePreset` - Active scene preset.
/// - `RtIntegratorMode` - Active integrator mode.
/// - `bool` - Whether SVGF spatial denoising is active.
/// - `RaytraceStats` - Latest `RaytraceSession` telemetry snapshot.
///
/// # Returns
///
/// - `String` - Formatted single-line HUD telemetry text.
#[must_use]
pub(crate) fn format_raytrace_hud_line(
    preset: EuvRaytracePreset,
    integrator: RtIntegratorMode,
    denoiser: bool,
    stats: RaytraceStats,
) -> String {
    let denoise_lbl: &str = if denoiser {
        RT_VP_DENOISE_ON
    } else {
        RT_VP_DENOISE_OFF
    };
    let step_ms: f32 = stats.get_last_step_ms();
    let fps_est: f32 = if step_ms.is_finite() && step_ms > 0.05 {
        (1000.0 / step_ms).min(9999.0)
    } else {
        0.0
    };
    format!(
        "{} · {} · {} · {:.1} spp · {:.0} FPS · {:.2} MRays/s",
        raytrace_preset_label(preset),
        raytrace_integrator_label(integrator),
        denoise_lbl,
        stats.get_samples_per_pixel(),
        fps_est,
        stats.get_mrays_per_sec()
    )
}

/// Paints a high-contrast dark translucent HUD strip directly onto the raytrace canvas display list.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target canvas draw list.
/// - `Rect` - Full canvas bounds in logical pixels.
/// - `&str` - Primary telemetry line text.
/// - `&str` - Secondary keyboard shortcut hint line.
pub(crate) fn paint_raytrace_canvas_hud(
    display_list: &mut DisplayList,
    bounds: Rect,
    telemetry: &str,
    hint: &str,
) {
    if bounds.get_width() < 80.0 || bounds.get_height() < 60.0 {
        return;
    }
    let pill_h: f32 = 38.0;
    let margin: f32 = 10.0;
    let pill_w: f32 = (bounds.get_width() - margin * 2.0).clamp(60.0, 580.0);
    let pill_rect: Rect = Rect::new(
        bounds.get_x() + margin,
        bounds.bottom() - pill_h - margin,
        pill_w,
        pill_h,
    );
    display_list.push(DrawCommand::FillRoundedRect {
        rect: pill_rect,
        color: Color::rgba(9, 11, 18, 210),
        radius: CornerRadius::all(8.0),
        border: Border::new(1.0, Color::rgba(255, 255, 255, 42)),
    });
    let mut primary_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = primary_style
        .set_font_size(RT_VP_HUD_FONT_SIZE)
        .set_color(Color::hex(0xFFFFFF))
        .set_weight(FontWeight::SemiBold)
        .set_align(TextAlign::Left)
        .set_overflow(TextOverflow::Ellipsis);
    display_list.push(DrawCommand::TextRun {
        rect: Rect::new(
            pill_rect.get_x() + 10.0,
            pill_rect.get_y() + 5.0,
            (pill_rect.get_width() - 20.0).max(20.0),
            14.0,
        ),
        text: telemetry.to_string(),
        style: primary_style,
    });
    let mut hint_style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = hint_style
        .set_font_size(10.0)
        .set_color(Color::rgba(226, 232, 240, 230))
        .set_align(TextAlign::Left)
        .set_overflow(TextOverflow::Ellipsis);
    display_list.push(DrawCommand::TextRun {
        rect: Rect::new(
            pill_rect.get_x() + 10.0,
            pill_rect.get_y() + 20.0,
            (pill_rect.get_width() - 20.0).max(20.0),
            13.0,
        ),
        text: hint.to_string(),
        style: hint_style,
    });
}
