use super::*;

/// Evaluates the normalized Henyey-Greenstein Mie scattering phase function `P_HG(cos_theta, g)`.
///
/// # Arguments
///
/// - `f32` - Cosine of angle between view direction and light direction (`dot(ray_dir, light_dir)`).
/// - `f32` - Scattering anisotropy factor `g` clamped to `[-0.95, 0.95]` (`> 0` forward scattering).
///
/// # Returns
///
/// - `f32` - Strictly positive normalized phase density in inverse steradians.
#[must_use]
pub(crate) fn henyey_greenstein_phase(cos_theta: f32, g: f32) -> f32 {
    let mu: f32 = if cos_theta.is_finite() {
        cos_theta.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let cg: f32 = if g.is_finite() {
        g.clamp(-VOLUMETRIC_MAX_ANISOTROPY, VOLUMETRIC_MAX_ANISOTROPY)
    } else {
        0.0
    };
    let g2: f32 = cg * cg;
    let denom_base: f32 = (1.0 + g2 - 2.0 * cg * mu).max(1.0e-5);
    (1.0 - g2) / (4.0 * PI * denom_base * denom_base.sqrt())
}

/// Evaluates pure Beer-Lambert exponential transmittance `exp(-optical_depth)` strictly in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Non-negative accumulated optical depth `tau`.
///
/// # Returns
///
/// - `f32` - Transmittance scalar in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn beer_lambert_transmittance(optical_depth: f32) -> f32 {
    if !optical_depth.is_finite() || optical_depth <= 0.0 {
        return 1.0;
    }
    (-optical_depth).exp().clamp(0.0, 1.0)
}

/// Evaluates Beer-Powder transmittance modulating Beer-Lambert attenuation with multiple-scattering powder darkening, strictly bounded in `[0.0, 1.0]`.
///
/// # Arguments
///
/// - `f32` - Non-negative optical depth `tau`.
/// - `f32` - Powder effect blend weight in `[0.0, 1.0]` (`0.0` = pure Beer-Lambert).
///
/// # Returns
///
/// - `f32` - Energy-bounded Beer-Powder transmittance factor in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn beer_powder_transmittance(optical_depth: f32, powder_strength: f32) -> f32 {
    let tau: f32 = if optical_depth.is_finite() {
        optical_depth.max(0.0)
    } else {
        0.0
    };
    let k: f32 = if powder_strength.is_finite() {
        powder_strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let beer: f32 = (-tau).exp();
    let powder: f32 = 1.0 - (-2.0 * tau).exp();
    (beer * ((1.0 - k) + k * 2.0 * powder)).clamp(0.0, 1.0)
}
