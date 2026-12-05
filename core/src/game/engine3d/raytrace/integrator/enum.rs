/// Active rendering integrator algorithm selected by `RaytraceConfig`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum RtIntegratorMode {
    /// Recursive Whitted ray tracer with mirror reflections, Snell refractions, Beer-Lambert attenuation, and soft area shadows.
    Whitted,
    /// Unbiased Monte Carlo PBR path tracer with GGX VNDF, MIS NEE, and Russian roulette.
    #[default]
    PathTrace,
    /// Multi-ray cosine-weighted hemisphere Ray-Traced Ambient Occlusion.
    Rtao,
    /// Fast 1-spp interactive preview emitting primary G-buffers and direct lighting.
    HybridPreview,
}
