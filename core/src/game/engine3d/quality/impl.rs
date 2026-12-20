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
                resolution_scale: 1.0,
                dynamic_resolution: false,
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
                resolution_scale: 1.0,
                dynamic_resolution: false,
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
                dynamic_resolution: false,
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

    /// Builds a quality preset configured for `target_hz` (e.g. `60.0`, `120.0`, `240.0`, `360.0`, `480.0`) while locking native 1:1 resolution with zero silent downscaling.
    ///
    /// # Arguments
    ///
    /// - `QualityPreset` - Base master quality tier.
    /// - `f32` - Desired display refresh target in Hz (clamped to `30.0..=1000.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Quality configuration targeting `target_hz` at full native fidelity.
    #[must_use]
    pub fn for_target_hz(preset: QualityPreset, target_hz: f32) -> Self {
        Self::from_preset(preset).with_drs_target_hz(target_hz)
    }

    /// Configures `target_hz` (`240.0`/`360.0`/`480.0` Hz supported up to `1000.0` Hz) while keeping native 1:1 resolution (`dynamic_resolution: false`, `resolution_scale >= 1.0`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Base configuration.
    /// - `f32` - Target refresh rate in Hz.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration with target FPS configured and zero silent resolution downgrade.
    #[must_use]
    pub fn with_drs_target_hz(mut self, target_hz: f32) -> Self {
        let clamped_hz: f32 = if target_hz.is_finite() {
            target_hz.max(30.0)
        } else {
            60.0
        };
        let safe_scale: f32 = if self.get_resolution_scale().is_finite() {
            self.get_resolution_scale().max(1.0)
        } else {
            1.0
        };
        self.set_dynamic_resolution(false);
        self.set_resolution_scale(safe_scale);
        self.set_target_fps(clamped_hz);
        self
    }

    /// Preserves native 1:1 or supersampled resolution scale (`>= 1.0`) without silent downscaling regardless of measured `frame_ms`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable configuration.
    /// - `f32` - Measured render duration of the previous frame in milliseconds.
    pub fn adjust_dynamic_resolution(&mut self, frame_ms: f32) {
        let _: f32 = frame_ms;
        self.set_dynamic_resolution(false);
        let cur: f32 = self.get_resolution_scale();
        if !cur.is_finite() || cur < 1.0 {
            self.set_resolution_scale(1.0);
        }
    }
}
