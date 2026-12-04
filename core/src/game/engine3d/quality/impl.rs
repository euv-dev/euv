use super::*;

/// Default `Ultra` max-quality lossless 1:1 native-resolution configuration.
impl Default for RenderQualityConfig {
    /// Builds the default `Ultra` runtime graphics profile at native 1:1 resolution without silent downscaling.
    ///
    /// # Returns
    ///
    /// - `Self` - Ultra max-quality lossless graphics configuration.
    fn default() -> Self {
        Self::from_preset(QualityPreset::Ultra)
    }
}

/// Resolution dimension helpers for `ResolutionPreset`.
impl ResolutionPreset {
    /// Returns nominal `(width, height)` pixel dimensions for this target tier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resolution tier.
    ///
    /// # Returns
    ///
    /// - `(u32, u32)` - Target output dimensions.
    #[must_use]
    pub const fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Hd720 => (1280, 720),
            Self::Fhd1080 => (1920, 1080),
            Self::Qhd1440 => (2560, 1440),
            Self::Uhd4k => (3840, 2160),
        }
    }
}

/// Preset builders and live dynamic resolution scaling for `RenderQualityConfig`.
impl RenderQualityConfig {
    /// Builds a complete runtime graphics configuration tuned for `preset`.
    ///
    /// # Arguments
    ///
    /// - `QualityPreset` - Desired master quality tier.
    ///
    /// # Returns
    ///
    /// - `Self` - Tuned runtime configuration.
    #[must_use]
    pub fn from_preset(preset: QualityPreset) -> Self {
        match preset {
            QualityPreset::Low => Self {
                preset,
                resolution_preset: ResolutionPreset::Hd720,
                resolution_scale: 0.55,
                dynamic_resolution: true,
                target_fps: 120.0,
                ray_tracing: RayTracingMode::Off,
                reflection_bounces: 0,
                upscaler: UpscalerMode::SpatialFsr,
                anti_aliasing: AntiAliasingMode::Off,
                draw_distance: 140.0,
                lod_bias: 1.5,
                frustum_culling: true,
                chunk_streaming: true,
                volumetric_fog: false,
                gpu_instancing: true,
                occlusion_culling: true,
                virtual_shadow_maps: false,
                clustered_lighting: true,
                lumen_radiance_cache: false,
            },
            QualityPreset::Medium => Self {
                preset,
                resolution_preset: ResolutionPreset::Fhd1080,
                resolution_scale: 0.72,
                dynamic_resolution: true,
                target_fps: 60.0,
                ray_tracing: RayTracingMode::ShadowsOnly,
                reflection_bounces: 0,
                upscaler: UpscalerMode::Tsr,
                anti_aliasing: AntiAliasingMode::Fxaa,
                draw_distance: 220.0,
                lod_bias: 1.15,
                frustum_culling: true,
                chunk_streaming: true,
                volumetric_fog: true,
                gpu_instancing: true,
                occlusion_culling: true,
                virtual_shadow_maps: true,
                clustered_lighting: true,
                lumen_radiance_cache: false,
            },
            QualityPreset::High => Self {
                preset,
                resolution_preset: ResolutionPreset::Fhd1080,
                resolution_scale: 1.0,
                dynamic_resolution: true,
                target_fps: 60.0,
                ray_tracing: RayTracingMode::ShadowsAndReflections,
                reflection_bounces: 1,
                upscaler: UpscalerMode::Tsr,
                anti_aliasing: AntiAliasingMode::Fxaa,
                draw_distance: 320.0,
                lod_bias: 1.0,
                frustum_culling: true,
                chunk_streaming: true,
                volumetric_fog: true,
                gpu_instancing: true,
                occlusion_culling: true,
                virtual_shadow_maps: true,
                clustered_lighting: true,
                lumen_radiance_cache: false,
            },
            QualityPreset::Ultra => Self {
                preset,
                resolution_preset: ResolutionPreset::Uhd4k,
                resolution_scale: 1.0,
                dynamic_resolution: false,
                target_fps: 480.0,
                ray_tracing: RayTracingMode::ShadowsAndReflections,
                reflection_bounces: 3,
                upscaler: UpscalerMode::Native,
                anti_aliasing: AntiAliasingMode::Tsr,
                draw_distance: 640.0,
                lod_bias: 0.6,
                frustum_culling: true,
                chunk_streaming: true,
                volumetric_fog: true,
                gpu_instancing: true,
                occlusion_culling: true,
                virtual_shadow_maps: true,
                clustered_lighting: true,
                lumen_radiance_cache: true,
            },
            QualityPreset::Cinematic => Self {
                preset,
                resolution_preset: ResolutionPreset::Uhd4k,
                resolution_scale: 1.0,
                dynamic_resolution: false,
                target_fps: 480.0,
                ray_tracing: RayTracingMode::FullPathTracedGi,
                reflection_bounces: 3,
                upscaler: UpscalerMode::Native,
                anti_aliasing: AntiAliasingMode::Taa,
                draw_distance: 640.0,
                lod_bias: 0.5,
                frustum_culling: true,
                chunk_streaming: true,
                volumetric_fog: true,
                gpu_instancing: true,
                occlusion_culling: true,
                virtual_shadow_maps: true,
                clustered_lighting: true,
                lumen_radiance_cache: true,
            },
        }
    }

    /// Builds a quality preset tuned with Dynamic Resolution Scaling targeting `target_hz` (e.g. `60.0`, `120.0`, `240.0`, `360.0`, `480.0`).
    ///
    /// # Arguments
    ///
    /// - `QualityPreset` - Base master quality tier.
    /// - `f32` - Desired display refresh target in Hz (clamped to `30.0..=1000.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Quality configuration with DRS enabled for `target_hz`.
    #[must_use]
    pub fn for_target_hz(preset: QualityPreset, target_hz: f32) -> Self {
        Self::from_preset(preset).with_drs_target_hz(target_hz)
    }

    /// Enables Dynamic Resolution Scaling targeting `target_hz` (`240.0`/`360.0`/`480.0` Hz supported up to `1000.0` Hz).
    ///
    /// # Arguments
    ///
    /// - `Self` - Base configuration.
    /// - `f32` - Target refresh rate in Hz.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration with DRS enabled and target FPS configured.
    #[must_use]
    pub fn with_drs_target_hz(mut self, target_hz: f32) -> Self {
        let clamped_hz: f32 = if target_hz.is_finite() {
            target_hz.max(30.0)
        } else {
            60.0
        };
        self.set_dynamic_resolution(true);
        self.set_target_fps(clamped_hz);
        self
    }

    /// Dynamically adapts `resolution_scale` based on measured `frame_ms` when DRS is enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable configuration.
    /// - `f32` - Measured render duration of the previous frame in milliseconds.
    pub fn adjust_dynamic_resolution(&mut self, frame_ms: f32) {
        if !self.get_dynamic_resolution() {
            return;
        }
        let target: f32 = self.get_target_fps().max(30.0);
        let budget_ms: f32 = 1000.0 / target;
        let cur: f32 = self.get_resolution_scale();
        let (down_step, up_step): (f32, f32) = if target >= 240.0 {
            (0.05, 0.015)
        } else {
            (0.04, 0.02)
        };
        if frame_ms > budget_ms * 1.08 {
            self.set_resolution_scale((cur - down_step).clamp(0.40, 1.25));
        } else if frame_ms < budget_ms * 0.72 {
            self.set_resolution_scale((cur + up_step).clamp(0.40, 1.25));
        }
    }
}
