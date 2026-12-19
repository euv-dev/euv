use super::*;

/// Applies the exact IEC 61966-2-1 sRGB opto-electronic transfer function to a normalized linear-light value.
///
/// # Arguments
///
/// - `f64` - Linear-light channel value (clamped to `[0.0, 1.0]`, `NaN` maps to `0.0`).
///
/// # Returns
///
/// - `f64` - Gamma-encoded sRGB channel value in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn srgb_oetf_unit(linear: f64) -> f64 {
    let clamped: f64 = if linear.is_nan() {
        0.0
    } else {
        linear.clamp(0.0, 1.0)
    };
    if clamped <= SRGB_OETF_LINEAR_CUTOFF {
        clamped * SRGB_OETF_LINEAR_SLOPE
    } else {
        SRGB_OETF_SCALE * clamped.powf(SRGB_OETF_INV_GAMMA) - SRGB_OETF_OFFSET
    }
}

/// Encodes a normalized linear-light channel value into an 8-bit IEC 61966-2-1 sRGB byte with round-half-up quantization.
///
/// # Arguments
///
/// - `f32` - Linear-light channel value (clamped to `[0.0, 1.0]`, `NaN` maps to `0`).
///
/// # Returns
///
/// - `u8` - Gamma-encoded sRGB byte shared by every CPU tone-mapping LUT and matching the GPU `pbr_srgb_encode` shaders.
#[must_use]
pub(crate) fn srgb_oetf_u8(linear: f32) -> u8 {
    let encoded: f64 = srgb_oetf_unit(f64::from(linear));
    (encoded * 255.0 + 0.5).floor().clamp(0.0, 255.0) as u8
}

/// Evaluates the canonical ACES filmic curve shared by every CPU and GPU 3D tone mapper (`pbr_aces_tonemap`, `euv_aces`, `euv_scene_aces`).
///
/// # Arguments
///
/// - `f32` - Exposed linear HDR channel radiance (clamped to `[0.0, 64.0]`, `NaN` maps to `0.0`).
///
/// # Returns
///
/// - `f32` - Tone-mapped linear display value in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn aces_filmic_unit(hdr: f32) -> f32 {
    let pos: f32 = if hdr.is_nan() {
        0.0
    } else {
        hdr.clamp(0.0, 64.0)
    };
    let num: f32 = pos * (2.51 * pos + 0.03);
    let den: f32 = pos * (2.43 * pos + 0.59) + 0.14;
    (num / den).clamp(0.0, 1.0)
}

/// Evaluates the canonical per-channel AgX display curve shared by the CPU deferred shader and the GPU `pbr_agx_tonemap` shaders.
///
/// # Arguments
///
/// - `f32` - Exposed linear HDR channel radiance (negative and `NaN` map to `0.0`).
///
/// # Returns
///
/// - `f32` - Tone-mapped linear display value in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn agx_display_unit(hdr: f32) -> f32 {
    let pos: f32 = if hdr.is_nan() { 0.0 } else { hdr.max(0.0) };
    let num: f32 = pos * (pos + 0.024_578_6) - 0.000_090_537;
    let den: f32 = pos * (0.983_729 * pos + 0.432_951) + 0.238_081;
    let mapped: f32 = (num / den.max(1.0e-5)).clamp(0.0, 1.0);
    mapped + (mapped.powf(0.95) - mapped) * 0.18
}

/// Applies `agx_display_unit` to each channel of a linear HDR RGB triple.
///
/// # Arguments
///
/// - `Vec3` - Exposed linear HDR RGB radiance.
///
/// # Returns
///
/// - `Vec3` - Tone-mapped linear display RGB in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn agx_display_vec3(hdr: Vec3) -> Vec3 {
    Vec3::new(
        agx_display_unit(hdr.get_x()),
        agx_display_unit(hdr.get_y()),
        agx_display_unit(hdr.get_z()),
    )
}

/// Computes exact IEEE-754 4-lane floating-point division `lhs / rhs` across NEON, SSE2, WASM SIMD128, and scalar backends with zero reciprocal-estimate drift.
///
/// # Arguments
///
/// - `[f32; 4]` - Four dividend lanes.
/// - `[f32; 4]` - Four divisor lanes.
///
/// # Returns
///
/// - `[f32; 4]` - Bit-exact quotient lanes matching scalar `lhs[i] / rhs[i]`.
#[cfg(test)]
#[must_use]
pub(crate) fn simd4_div(lhs: [f32; 4], rhs: [f32; 4]) -> [f32; 4] {
    #[cfg(target_arch = "aarch64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, and `out` are valid 16-byte stack arrays; NEON is mandatory on `aarch64`.
        unsafe {
            let va: core::arch::aarch64::float32x4_t = core::arch::aarch64::vld1q_f32(lhs.as_ptr());
            let vb: core::arch::aarch64::float32x4_t = core::arch::aarch64::vld1q_f32(rhs.as_ptr());
            core::arch::aarch64::vst1q_f32(
                out.as_mut_ptr(),
                core::arch::aarch64::vdivq_f32(va, vb),
            );
        }
        out
    }
    #[cfg(target_arch = "x86_64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, and `out` are valid 16-byte stack arrays; SSE2 is mandatory on `x86_64`.
        unsafe {
            let va: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(lhs.as_ptr());
            let vb: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(rhs.as_ptr());
            core::arch::x86_64::_mm_storeu_ps(
                out.as_mut_ptr(),
                core::arch::x86_64::_mm_div_ps(va, vb),
            );
        }
        out
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, and `out` are valid 16-byte stack arrays; `simd128` is enabled at compile time.
        unsafe {
            let va: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(lhs.as_ptr().cast());
            let vb: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(rhs.as_ptr().cast());
            core::arch::wasm32::v128_store(
                out.as_mut_ptr().cast(),
                core::arch::wasm32::f32x4_div(va, vb),
            );
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        [
            lhs[0] / rhs[0],
            lhs[1] / rhs[1],
            lhs[2] / rhs[2],
            lhs[3] / rhs[3],
        ]
    }
}

/// Computes exact IEEE-754 4-lane floating-point square root `sqrt(vals)` across NEON, SSE2, WASM SIMD128, and scalar backends with zero rsqrt-estimate drift.
///
/// # Arguments
///
/// - `[f32; 4]` - Four non-negative radicand lanes.
///
/// # Returns
///
/// - `[f32; 4]` - Bit-exact square-root lanes matching scalar `vals[i].sqrt()`.
#[cfg(test)]
#[must_use]
pub(crate) fn simd4_sqrt(vals: [f32; 4]) -> [f32; 4] {
    #[cfg(target_arch = "aarch64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `vals` and `out` are valid 16-byte stack arrays; NEON is mandatory on `aarch64`.
        unsafe {
            let va: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vld1q_f32(vals.as_ptr());
            core::arch::aarch64::vst1q_f32(out.as_mut_ptr(), core::arch::aarch64::vsqrtq_f32(va));
        }
        out
    }
    #[cfg(target_arch = "x86_64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `vals` and `out` are valid 16-byte stack arrays; SSE2 is mandatory on `x86_64`.
        unsafe {
            let va: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(vals.as_ptr());
            core::arch::x86_64::_mm_storeu_ps(
                out.as_mut_ptr(),
                core::arch::x86_64::_mm_sqrt_ps(va),
            );
        }
        out
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `vals` and `out` are valid 16-byte stack arrays; `simd128` is enabled at compile time.
        unsafe {
            let va: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(vals.as_ptr().cast());
            core::arch::wasm32::v128_store(
                out.as_mut_ptr().cast(),
                core::arch::wasm32::f32x4_sqrt(va),
            );
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        [
            vals[0].sqrt(),
            vals[1].sqrt(),
            vals[2].sqrt(),
            vals[3].sqrt(),
        ]
    }
}

/// Computes unfused IEEE-754 4-lane multiply-then-add `(lhs * rhs) + addend` across NEON, SSE2, WASM SIMD128, and scalar backends for cross-ISA bit identity.
///
/// # Arguments
///
/// - `[f32; 4]` - Four multiplicand lanes.
/// - `[f32; 4]` - Four multiplier lanes.
/// - `[f32; 4]` - Four addend lanes.
///
/// # Returns
///
/// - `[f32; 4]` - Bit-exact unfused `(lhs[i] * rhs[i]) + addend[i]` lanes.
#[cfg(test)]
#[must_use]
pub(crate) fn simd4_mul_add(lhs: [f32; 4], rhs: [f32; 4], addend: [f32; 4]) -> [f32; 4] {
    #[cfg(target_arch = "aarch64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, `addend`, and `out` are valid 16-byte stack arrays; NEON is mandatory on `aarch64`.
        unsafe {
            let va: core::arch::aarch64::float32x4_t = core::arch::aarch64::vld1q_f32(lhs.as_ptr());
            let vb: core::arch::aarch64::float32x4_t = core::arch::aarch64::vld1q_f32(rhs.as_ptr());
            let vc: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vld1q_f32(addend.as_ptr());
            let prod: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(va, vb);
            core::arch::aarch64::vst1q_f32(
                out.as_mut_ptr(),
                core::arch::aarch64::vaddq_f32(prod, vc),
            );
        }
        out
    }
    #[cfg(target_arch = "x86_64")]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, `addend`, and `out` are valid 16-byte stack arrays; SSE2 is mandatory on `x86_64`.
        unsafe {
            let va: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(lhs.as_ptr());
            let vb: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(rhs.as_ptr());
            let vc: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_loadu_ps(addend.as_ptr());
            let prod: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(va, vb);
            core::arch::x86_64::_mm_storeu_ps(
                out.as_mut_ptr(),
                core::arch::x86_64::_mm_add_ps(prod, vc),
            );
        }
        out
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    {
        let mut out: [f32; 4] = [0.0; 4];
        // SAFETY: `lhs`, `rhs`, `addend`, and `out` are valid 16-byte stack arrays; `simd128` is enabled at compile time.
        unsafe {
            let va: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(lhs.as_ptr().cast());
            let vb: core::arch::wasm32::v128 = core::arch::wasm32::v128_load(rhs.as_ptr().cast());
            let vc: core::arch::wasm32::v128 =
                core::arch::wasm32::v128_load(addend.as_ptr().cast());
            let prod: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(va, vb);
            core::arch::wasm32::v128_store(
                out.as_mut_ptr().cast(),
                core::arch::wasm32::f32x4_add(prod, vc),
            );
        }
        out
    }
    #[cfg(not(target_arch = "aarch64"))]
    #[cfg(not(target_arch = "x86_64"))]
    #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
    {
        [
            lhs[0] * rhs[0] + addend[0],
            lhs[1] * rhs[1] + addend[1],
            lhs[2] * rhs[2] + addend[2],
            lhs[3] * rhs[3] + addend[3],
        ]
    }
}
