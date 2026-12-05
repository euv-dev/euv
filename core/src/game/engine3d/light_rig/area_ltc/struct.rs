use super::*;

/// Bilinearly interpolated GGX LTC inverse transformation matrix and Split-Sum Fresnel amplitudes.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct LtcLutSample {
    /// Row-major 3x3 inverse LTC matrix `M^-1` mapping shading tangent space into clamped-cosine space.
    #[get(type(copy))]
    pub(crate) inv_matrix: [[f32; 3]; 3],
    /// Split-Sum Fresnel scale amplitude `t1` multiplying surface base reflectance `F0`.
    #[get(type(copy))]
    pub(crate) fresnel_scale: f32,
    /// Split-Sum grazing Fresnel bias amplitude `t2` representing `(1 - V·H)^5` reflectance.
    #[get(type(copy))]
    pub(crate) fresnel_bias: f32,
}

/// Analytical Linearly Transformed Cosines (Heitz et al.) area-light integrator for Rect, Disk, and Tube emitters.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct LtcAreaLightEvaluator {
    /// Whether diffuse and specular form factors clamp strictly to `[0.0, 1.0]` for energy conservation.
    #[get(type(copy))]
    pub(crate) energy_conserving: bool,
    /// Minimum perceptual roughness floor avoiding singular inverse LTC matrices.
    #[get(type(copy))]
    pub(crate) min_roughness: f32,
}
