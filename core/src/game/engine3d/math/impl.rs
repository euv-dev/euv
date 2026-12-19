use super::*;

/// Vector arithmetic, normalization, dot/cross products, and reflection helpers for `Vec3`.
impl Vec3 {
    /// Zero vector `(0, 0, 0)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero vector.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    /// Uniform vector `(v, v, v)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Scalar value replicated across all axes.
    ///
    /// # Returns
    ///
    /// - `Self` - Splat vector.
    #[must_use]
    pub const fn splat(item_val: f32) -> Self {
        Self {
            x: item_val,
            y: item_val,
            z: item_val,
        }
    }

    /// Scales `self` by scalar `s`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source vector.
    /// - `f32` - Scalar multiplier.
    ///
    /// # Returns
    ///
    /// - `Self` - Scaled vector.
    #[inline(always)]
    #[must_use]
    pub fn scale(self, source_val: f32) -> Self {
        Self {
            x: self.get_x() * source_val,
            y: self.get_y() * source_val,
            z: self.get_z() * source_val,
        }
    }

    /// Computes the dot product `self · rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Scalar dot product.
    #[inline(always)]
    #[must_use]
    pub fn dot(self, rhs: Self) -> f32 {
        self.get_x() * rhs.get_x() + (self.get_y() * rhs.get_y() + (self.get_z() * rhs.get_z()))
    }

    /// Computes the 3D cross product `self × rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Orthogonal cross product vector.
    #[inline(always)]
    #[must_use]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.get_y() * rhs.get_z() - self.get_z() * rhs.get_y(),
            y: self.get_z() * rhs.get_x() - self.get_x() * rhs.get_z(),
            z: self.get_x() * rhs.get_y() - self.get_y() * rhs.get_x(),
        }
    }

    /// Computes squared Euclidean length.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Squared magnitude.
    #[inline(always)]
    #[must_use]
    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    /// Computes Euclidean length.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Magnitude.
    #[inline(always)]
    #[must_use]
    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    /// Returns a unit-length vector pointing along `self`, or `(0, 1, 0)` if degenerate.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized unit vector.
    #[inline(always)]
    #[must_use]
    pub fn normalize(self) -> Self {
        let len: f32 = self.length();
        if len.is_finite() && len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }

    /// Linearly interpolates between `self` and `other` by `t`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start vector.
    /// - `Self` - End vector.
    /// - `f32` - Interpolation factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated vector.
    #[inline(always)]
    #[must_use]
    pub fn lerp(self, other: Self, blend_factor: f32) -> Self {
        Self {
            x: (other.get_x() - self.get_x()) * blend_factor + self.get_x(),
            y: (other.get_y() - self.get_y()) * blend_factor + self.get_y(),
            z: (other.get_z() - self.get_z()) * blend_factor + self.get_z(),
        }
    }

    /// Reflects incident vector `self` across unit surface normal `normal`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Incident vector.
    /// - `Self` - Unit surface normal.
    ///
    /// # Returns
    ///
    /// - `Self` - Reflected direction vector.
    #[inline(always)]
    #[must_use]
    pub fn reflect(self, normal: Self) -> Self {
        self.sub(normal.scale(2.0 * self.dot(normal)))
    }

    /// Returns component-wise minimum of `self` and `rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-wise minimum.
    #[must_use]
    pub fn min(self, rhs: Self) -> Self {
        Self {
            x: self.get_x().min(rhs.get_x()),
            y: self.get_y().min(rhs.get_y()),
            z: self.get_z().min(rhs.get_z()),
        }
    }

    /// Returns component-wise maximum of `self` and `rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-wise maximum.
    #[must_use]
    pub fn max(self, rhs: Self) -> Self {
        Self {
            x: self.get_x().max(rhs.get_x()),
            y: self.get_y().max(rhs.get_y()),
            z: self.get_z().max(rhs.get_z()),
        }
    }

    /// Converts an sRGB `Color` into linear RGB `Vec3` radiance in `[0.0, 1.0]`.
    ///
    /// # Arguments
    ///
    /// - `Color` - Source RGBA color.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized linear RGB vector.
    #[must_use]
    pub fn from_color(color_value: Color) -> Self {
        Self {
            x: SRGB_TO_LINEAR_LUT[color_value.get_red() as usize],
            y: SRGB_TO_LINEAR_LUT[color_value.get_green() as usize],
            z: SRGB_TO_LINEAR_LUT[color_value.get_blue() as usize],
        }
    }

    /// Maps a single HDR channel through the ACES filmic tone curve into sRGB byte space.
    ///
    /// # Arguments
    ///
    /// - `f32` - Linear HDR scalar.
    ///
    /// # Returns
    ///
    /// - `u8` - Gamma-encoded sRGB byte.
    #[inline(always)]
    #[must_use]
    fn aces_channel(item_val: f32) -> u8 {
        let pos_x: f32 = item_val.max(0.0);
        let num: f32 = pos_x * (pos_x * 2.51 + 0.03);
        let den: f32 = pos_x * (pos_x * 2.43 + 0.59) + 0.14;
        let mapped: f32 = num / den;
        let idx: usize = (mapped.clamp(0.0, 1.0) * 4096.0 + 0.5) as usize;
        LINEAR_TO_SRGB_LUT[idx.min(4096)]
    }

    /// Applies ACES filmic tone mapping and converts linear radiance to RGBA8 `[r, g, b, 255]`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Linear HDR RGB radiance.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Tone-mapped RGBA8 pixel bytes.
    #[inline(always)]
    #[must_use]
    pub fn to_aces_rgba8(self) -> [u8; 4] {
        [
            Self::aces_channel(self.get_x()),
            Self::aces_channel(self.get_y()),
            Self::aces_channel(self.get_z()),
            255,
        ]
    }

    /// Maps four HDR scalar values through the ACES filmic tone curve into 12-bit LUT indices `[0..=4096]`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Four linear HDR channel scalars.
    ///
    /// # Returns
    ///
    /// - `[u32; 4]` - Clamped LUT indices into `LINEAR_TO_SRGB_LUT`.
    #[inline(always)]
    #[must_use]
    fn aces_indices_4x(vals: [f32; 4]) -> [u32; 4] {
        #[cfg(target_arch = "aarch64")]
        {
            let mut out: [u32; 4] = [0; 4];
            // SAFETY: `vals` and `out` are valid 16-byte stack arrays; NEON is mandatory on `aarch64`.
            unsafe {
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
                let pos_x: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vld1q_f32(vals.as_ptr()),
                    zero,
                );
                let num: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                    pos_x,
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vdupq_n_f32(0.03),
                        core::arch::aarch64::vmulq_f32(
                            pos_x,
                            core::arch::aarch64::vdupq_n_f32(2.51),
                        ),
                    ),
                );
                let den_inner: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vdupq_n_f32(0.59),
                    core::arch::aarch64::vmulq_f32(pos_x, core::arch::aarch64::vdupq_n_f32(2.43)),
                );
                let den: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vdupq_n_f32(0.14),
                    core::arch::aarch64::vmulq_f32(pos_x, den_inner),
                );
                let mapped: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                    core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vdivq_f32(num, den), zero),
                    one,
                );
                let scaled: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        mapped,
                        core::arch::aarch64::vdupq_n_f32(4096.0),
                    ),
                    core::arch::aarch64::vdupq_n_f32(0.5),
                );
                let idx_u32: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vminq_u32(
                    core::arch::aarch64::vcvtq_u32_f32(scaled),
                    core::arch::aarch64::vdupq_n_u32(4096),
                );
                core::arch::aarch64::vst1q_u32(out.as_mut_ptr(), idx_u32);
            }
            out
        }
        #[cfg(target_arch = "x86_64")]
        {
            let mut out: [i32; 4] = [0; 4];
            // SAFETY: `vals` and `out` are valid 16-byte stack arrays; SSE2 is mandatory on `x86_64`.
            unsafe {
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(0.0);
                let one: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(1.0);
                let coord_x: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_loadu_ps(vals.as_ptr()),
                    zero,
                );
                let num: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_mul_ps(
                    coord_x,
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(
                            coord_x,
                            core::arch::x86_64::_mm_set1_ps(2.51),
                        ),
                        core::arch::x86_64::_mm_set1_ps(0.03),
                    ),
                );
                let den: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        coord_x,
                        core::arch::x86_64::_mm_add_ps(
                            core::arch::x86_64::_mm_mul_ps(
                                coord_x,
                                core::arch::x86_64::_mm_set1_ps(2.43),
                            ),
                            core::arch::x86_64::_mm_set1_ps(0.59),
                        ),
                    ),
                    core::arch::x86_64::_mm_set1_ps(0.14),
                );
                let mapped: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                    core::arch::x86_64::_mm_max_ps(core::arch::x86_64::_mm_div_ps(num, den), zero),
                    one,
                );
                let scaled: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(mapped, core::arch::x86_64::_mm_set1_ps(4096.0)),
                    core::arch::x86_64::_mm_set1_ps(0.5),
                );
                core::arch::x86_64::_mm_storeu_si128(
                    out.as_mut_ptr().cast::<core::arch::x86_64::__m128i>(),
                    core::arch::x86_64::_mm_cvttps_epi32(scaled),
                );
            }
            [
                (out[0].clamp(0, 4096)) as u32,
                (out[1].clamp(0, 4096)) as u32,
                (out[2].clamp(0, 4096)) as u32,
                (out[3].clamp(0, 4096)) as u32,
            ]
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let mut out: [u32; 4] = [0; 4];
            // SAFETY: `vals` and `out` are valid 16-byte stack arrays; `simd128` is enabled on `wasm32`.
            unsafe {
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let one: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(1.0);
                let sample_x: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::v128_load(vals.as_ptr().cast()),
                    zero,
                );
                let num: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_mul(
                    sample_x,
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(
                            sample_x,
                            core::arch::wasm32::f32x4_splat(2.51),
                        ),
                        core::arch::wasm32::f32x4_splat(0.03),
                    ),
                );
                let den: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        sample_x,
                        core::arch::wasm32::f32x4_add(
                            core::arch::wasm32::f32x4_mul(
                                sample_x,
                                core::arch::wasm32::f32x4_splat(2.43),
                            ),
                            core::arch::wasm32::f32x4_splat(0.59),
                        ),
                    ),
                    core::arch::wasm32::f32x4_splat(0.14),
                );
                let mapped: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                    core::arch::wasm32::f32x4_pmax(core::arch::wasm32::f32x4_div(num, den), zero),
                    one,
                );
                let scaled: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(mapped, core::arch::wasm32::f32x4_splat(4096.0)),
                    core::arch::wasm32::f32x4_splat(0.5),
                );
                core::arch::wasm32::v128_store(
                    out.as_mut_ptr().cast(),
                    core::arch::wasm32::u32x4_trunc_sat_f32x4(scaled),
                );
            }
            [
                out[0].min(4096),
                out[1].min(4096),
                out[2].min(4096),
                out[3].min(4096),
            ]
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut out: [u32; 4] = [0; 4];
            for item_index in 0..4 {
                let value_x: f32 = vals[item_index].max(0.0);
                let num: f32 = value_x * (value_x * 2.51 + 0.03);
                let den: f32 = value_x * (value_x * 2.43 + 0.59) + 0.14;
                let idx: u32 = ((num / den).clamp(0.0, 1.0) * 4096.0 + 0.5) as u32;
                out[item_index] = idx.min(4096);
            }
            out
        }
    }

    /// Zero-spill ARM64 NEON 4-pixel ACES filmic tone mapper operating directly on `float32x4_t` HDR RGB registers.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::float32x4_t` - Four linear HDR red channel values.
    /// - `core::arch::aarch64::float32x4_t` - Four linear HDR green channel values.
    /// - `core::arch::aarch64::float32x4_t` - Four linear HDR blue channel values.
    ///
    /// # Returns
    ///
    /// - `([[u8; 4]; 4], [u8; 4])` - Tone-mapped RGBA8 pixels and corresponding Rec.601 luma values.
    ///
    /// # Safety
    ///
    /// - Caller must execute on an `aarch64` target where NEON is architecturally mandatory.
    #[cfg(target_arch = "aarch64")]
    #[inline(always)]
    #[must_use]
    pub unsafe fn aces_rgba8_luma_4x_neon(
        red_v: core::arch::aarch64::float32x4_t,
        green_v: core::arch::aarch64::float32x4_t,
        blue_v: core::arch::aarch64::float32x4_t,
    ) -> ([[u8; 4]; 4], [u8; 4]) {
        // SAFETY: NEON is mandatory on `aarch64`, and clamped indices `0..=4096` stay strictly within `LINEAR_TO_SRGB_LUT` (`4097` entries).
        unsafe {
            let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
            let one: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(1.0);
            let c251: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(2.51);
            let c003: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.03);
            let c243: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(2.43);
            let c059: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.59);
            let c014: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.14);
            let c4096: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(4096.0);
            let chalf: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.5);
            let u4096: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vdupq_n_u32(4096);
            let pr: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(red_v, zero);
            let pg: core::arch::aarch64::float32x4_t =
                core::arch::aarch64::vmaxq_f32(green_v, zero);
            let pb: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(blue_v, zero);
            let nr: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                pr,
                core::arch::aarch64::vaddq_f32(c003, core::arch::aarch64::vmulq_f32(pr, c251)),
            );
            let ng: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                pg,
                core::arch::aarch64::vaddq_f32(c003, core::arch::aarch64::vmulq_f32(pg, c251)),
            );
            let nb: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmulq_f32(
                pb,
                core::arch::aarch64::vaddq_f32(c003, core::arch::aarch64::vmulq_f32(pb, c251)),
            );
            let dr: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                c014,
                core::arch::aarch64::vmulq_f32(
                    pr,
                    core::arch::aarch64::vaddq_f32(c059, core::arch::aarch64::vmulq_f32(pr, c243)),
                ),
            );
            let dg: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                c014,
                core::arch::aarch64::vmulq_f32(
                    pg,
                    core::arch::aarch64::vaddq_f32(c059, core::arch::aarch64::vmulq_f32(pg, c243)),
                ),
            );
            let db: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                c014,
                core::arch::aarch64::vmulq_f32(
                    pb,
                    core::arch::aarch64::vaddq_f32(c059, core::arch::aarch64::vmulq_f32(pb, c243)),
                ),
            );
            let mr: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vdivq_f32(nr, dr), zero),
                one,
            );
            let mg: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vdivq_f32(ng, dg), zero),
                one,
            );
            let mb: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                core::arch::aarch64::vmaxq_f32(core::arch::aarch64::vdivq_f32(nb, db), zero),
                one,
            );
            let ir_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vminq_u32(
                core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vaddq_f32(
                    chalf,
                    core::arch::aarch64::vmulq_f32(mr, c4096),
                )),
                u4096,
            );
            let ig_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vminq_u32(
                core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vaddq_f32(
                    chalf,
                    core::arch::aarch64::vmulq_f32(mg, c4096),
                )),
                u4096,
            );
            let ib_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vminq_u32(
                core::arch::aarch64::vcvtq_u32_f32(core::arch::aarch64::vaddq_f32(
                    chalf,
                    core::arch::aarch64::vmulq_f32(mb, c4096),
                )),
                u4096,
            );
            let mut ir: [u32; 4] = [0; 4];
            let mut ig: [u32; 4] = [0; 4];
            let mut ib: [u32; 4] = [0; 4];
            core::arch::aarch64::vst1q_u32(ir.as_mut_ptr(), ir_v);
            core::arch::aarch64::vst1q_u32(ig.as_mut_ptr(), ig_v);
            core::arch::aarch64::vst1q_u32(ib.as_mut_ptr(), ib_v);
            let mut rgba: [[u8; 4]; 4] = [[0, 0, 0, 255]; 4];
            let mut luma: [u8; 4] = [0; 4];
            let lut_ptr: *const u8 = LINEAR_TO_SRGB_LUT.as_ptr();
            for item_index in 0..4 {
                let rv: u8 = *lut_ptr.add(ir[item_index] as usize);
                let gv: u8 = *lut_ptr.add(ig[item_index] as usize);
                let bv: u8 = *lut_ptr.add(ib[item_index] as usize);
                rgba[item_index] = [rv, gv, bv, 255];
                luma[item_index] =
                    (((rv as u32) * 77 + (gv as u32) * 150 + (bv as u32) * 29) >> 8) as u8;
            }
            (rgba, luma)
        }
    }

    /// Vectorized 4-pixel ACES filmic tone mapper returning RGBA8 pixels and Rec.601 luma bytes.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Four linear HDR red channel values.
    /// - `[f32; 4]` - Four linear HDR green channel values.
    /// - `[f32; 4]` - Four linear HDR blue channel values.
    ///
    /// # Returns
    ///
    /// - `([[u8; 4]; 4], [u8; 4])` - Tone-mapped RGBA8 pixels and corresponding Rec.601 luma values.
    #[inline(always)]
    #[must_use]
    pub fn aces_rgba8_luma_4x(
        red_val: [f32; 4],
        green_val: [f32; 4],
        blue_val: [f32; 4],
    ) -> ([[u8; 4]; 4], [u8; 4]) {
        let ir: [u32; 4] = Self::aces_indices_4x(red_val);
        let ig: [u32; 4] = Self::aces_indices_4x(green_val);
        let ib: [u32; 4] = Self::aces_indices_4x(blue_val);
        let mut rgba: [[u8; 4]; 4] = [[0, 0, 0, 255]; 4];
        let mut luma: [u8; 4] = [0; 4];
        let lut_ptr: *const u8 = LINEAR_TO_SRGB_LUT.as_ptr();
        // SAFETY: `aces_indices_4x` clamps every lane to `0..=4096`, strictly within the 4097-entry `LINEAR_TO_SRGB_LUT`.
        unsafe {
            for item_index in 0..4 {
                let rv: u8 = *lut_ptr.add(ir[item_index] as usize);
                let gv: u8 = *lut_ptr.add(ig[item_index] as usize);
                let bv: u8 = *lut_ptr.add(ib[item_index] as usize);
                rgba[item_index] = [rv, gv, bv, 255];
                luma[item_index] =
                    (((rv as u32) * 77 + (gv as u32) * 150 + (bv as u32) * 29) >> 8) as u8;
            }
        }
        (rgba, luma)
    }

    /// Maps eight HDR scalar values through the ACES filmic tone curve into 12-bit LUT indices `[0..=4096]` using bit-exact unfused AVX2 IEEE-754 arithmetic.
    ///
    /// # Arguments
    ///
    /// - `[f32; 8]` - Eight linear HDR channel scalars.
    ///
    /// # Returns
    ///
    /// - `[u32; 8]` - Clamped LUT indices into `LINEAR_TO_SRGB_LUT` bit-identical to two `aces_indices_4x` calls.
    ///
    /// # Safety
    ///
    /// - Caller must verify x86_64 AVX2 hardware and OS support before invoking this function.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[must_use]
    pub unsafe fn aces_indices_8x_avx2(vals: [f32; 8]) -> [u32; 8] {
        let mut out: [i32; 8] = [0; 8];
        // SAFETY: `vals` and `out` are valid 32-byte stack arrays and caller guarantees AVX2 support.
        unsafe {
            let zero: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.0);
            let one: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(1.0);
            let coord_x: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_max_ps(
                core::arch::x86_64::_mm256_loadu_ps(vals.as_ptr()),
                zero,
            );
            let num: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_mul_ps(
                coord_x,
                core::arch::x86_64::_mm256_add_ps(
                    core::arch::x86_64::_mm256_mul_ps(
                        coord_x,
                        core::arch::x86_64::_mm256_set1_ps(2.51),
                    ),
                    core::arch::x86_64::_mm256_set1_ps(0.03),
                ),
            );
            let den: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    coord_x,
                    core::arch::x86_64::_mm256_add_ps(
                        core::arch::x86_64::_mm256_mul_ps(
                            coord_x,
                            core::arch::x86_64::_mm256_set1_ps(2.43),
                        ),
                        core::arch::x86_64::_mm256_set1_ps(0.59),
                    ),
                ),
                core::arch::x86_64::_mm256_set1_ps(0.14),
            );
            let mapped: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_min_ps(
                core::arch::x86_64::_mm256_max_ps(
                    core::arch::x86_64::_mm256_div_ps(num, den),
                    zero,
                ),
                one,
            );
            let scaled: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    mapped,
                    core::arch::x86_64::_mm256_set1_ps(4096.0),
                ),
                core::arch::x86_64::_mm256_set1_ps(0.5),
            );
            core::arch::x86_64::_mm256_storeu_si256(
                out.as_mut_ptr().cast::<core::arch::x86_64::__m256i>(),
                core::arch::x86_64::_mm256_cvttps_epi32(scaled),
            );
        }
        [
            out[0].clamp(0, 4096) as u32,
            out[1].clamp(0, 4096) as u32,
            out[2].clamp(0, 4096) as u32,
            out[3].clamp(0, 4096) as u32,
            out[4].clamp(0, 4096) as u32,
            out[5].clamp(0, 4096) as u32,
            out[6].clamp(0, 4096) as u32,
            out[7].clamp(0, 4096) as u32,
        ]
    }

    /// Zero-spill x86_64 AVX2 8-pixel ACES filmic tone mapper operating directly on `__m256` HDR RGB registers with bit-exact unfused IEEE-754 arithmetic.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m256` - Eight linear HDR red channel values.
    /// - `core::arch::x86_64::__m256` - Eight linear HDR green channel values.
    /// - `core::arch::x86_64::__m256` - Eight linear HDR blue channel values.
    ///
    /// # Returns
    ///
    /// - `([[u8; 4]; 8], [u8; 8])` - Tone-mapped RGBA8 pixels and corresponding Rec.601 luma values bit-identical to two `aces_rgba8_luma_4x` calls.
    ///
    /// # Safety
    ///
    /// - Caller must verify x86_64 AVX2 hardware and OS support before invoking this function.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[must_use]
    pub unsafe fn aces_rgba8_luma_8x_avx2(
        red_v: core::arch::x86_64::__m256,
        green_v: core::arch::x86_64::__m256,
        blue_v: core::arch::x86_64::__m256,
    ) -> ([[u8; 4]; 8], [u8; 8]) {
        // SAFETY: Caller guarantees AVX2 support and clamped indices `0..=4096` stay strictly within `LINEAR_TO_SRGB_LUT` (`4097` entries).
        unsafe {
            let zero: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.0);
            let one: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(1.0);
            let c251: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(2.51);
            let c003: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.03);
            let c243: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(2.43);
            let c059: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.59);
            let c014: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.14);
            let c4096: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(4096.0);
            let chalf: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(0.5);
            let pr: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_max_ps(red_v, zero);
            let pg: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_max_ps(green_v, zero);
            let pb: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_max_ps(blue_v, zero);
            let nr: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_mul_ps(
                pr,
                core::arch::x86_64::_mm256_add_ps(
                    core::arch::x86_64::_mm256_mul_ps(pr, c251),
                    c003,
                ),
            );
            let ng: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_mul_ps(
                pg,
                core::arch::x86_64::_mm256_add_ps(
                    core::arch::x86_64::_mm256_mul_ps(pg, c251),
                    c003,
                ),
            );
            let nb: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_mul_ps(
                pb,
                core::arch::x86_64::_mm256_add_ps(
                    core::arch::x86_64::_mm256_mul_ps(pb, c251),
                    c003,
                ),
            );
            let dr: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    pr,
                    core::arch::x86_64::_mm256_add_ps(
                        core::arch::x86_64::_mm256_mul_ps(pr, c243),
                        c059,
                    ),
                ),
                c014,
            );
            let dg: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    pg,
                    core::arch::x86_64::_mm256_add_ps(
                        core::arch::x86_64::_mm256_mul_ps(pg, c243),
                        c059,
                    ),
                ),
                c014,
            );
            let db: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    pb,
                    core::arch::x86_64::_mm256_add_ps(
                        core::arch::x86_64::_mm256_mul_ps(pb, c243),
                        c059,
                    ),
                ),
                c014,
            );
            let mr: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_min_ps(
                core::arch::x86_64::_mm256_max_ps(core::arch::x86_64::_mm256_div_ps(nr, dr), zero),
                one,
            );
            let mg: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_min_ps(
                core::arch::x86_64::_mm256_max_ps(core::arch::x86_64::_mm256_div_ps(ng, dg), zero),
                one,
            );
            let mb: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_min_ps(
                core::arch::x86_64::_mm256_max_ps(core::arch::x86_64::_mm256_div_ps(nb, db), zero),
                one,
            );
            let sr: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(mr, c4096),
                chalf,
            );
            let sg: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(mg, c4096),
                chalf,
            );
            let sb: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(mb, c4096),
                chalf,
            );
            let mut ir: [i32; 8] = [0; 8];
            let mut ig: [i32; 8] = [0; 8];
            let mut ib: [i32; 8] = [0; 8];
            core::arch::x86_64::_mm256_storeu_si256(
                ir.as_mut_ptr().cast::<core::arch::x86_64::__m256i>(),
                core::arch::x86_64::_mm256_cvttps_epi32(sr),
            );
            core::arch::x86_64::_mm256_storeu_si256(
                ig.as_mut_ptr().cast::<core::arch::x86_64::__m256i>(),
                core::arch::x86_64::_mm256_cvttps_epi32(sg),
            );
            core::arch::x86_64::_mm256_storeu_si256(
                ib.as_mut_ptr().cast::<core::arch::x86_64::__m256i>(),
                core::arch::x86_64::_mm256_cvttps_epi32(sb),
            );
            let mut rgba: [[u8; 4]; 8] = [[0, 0, 0, 255]; 8];
            let mut luma: [u8; 8] = [0; 8];
            let lut_ptr: *const u8 = LINEAR_TO_SRGB_LUT.as_ptr();
            for item_index in 0..8 {
                let rv: u8 = *lut_ptr.add(ir[item_index].clamp(0, 4096) as usize);
                let gv: u8 = *lut_ptr.add(ig[item_index].clamp(0, 4096) as usize);
                let bv: u8 = *lut_ptr.add(ib[item_index].clamp(0, 4096) as usize);
                rgba[item_index] = [rv, gv, bv, 255];
                luma[item_index] =
                    (((rv as u32) * 77 + (gv as u32) * 150 + (bv as u32) * 29) >> 8) as u8;
            }
            (rgba, luma)
        }
    }

    /// Vectorized 8-pixel ACES filmic tone mapper with runtime AVX2 dispatch on `x86_64`, bit-identical to two `aces_rgba8_luma_4x` calls on every ISA.
    ///
    /// # Arguments
    ///
    /// - `[f32; 8]` - Eight linear HDR red channel values.
    /// - `[f32; 8]` - Eight linear HDR green channel values.
    /// - `[f32; 8]` - Eight linear HDR blue channel values.
    ///
    /// # Returns
    ///
    /// - `([[u8; 4]; 8], [u8; 8])` - Tone-mapped RGBA8 pixels and corresponding Rec.601 luma values.
    #[must_use]
    pub fn aces_rgba8_luma_8x(
        red_val: [f32; 8],
        green_val: [f32; 8],
        blue_val: [f32; 8],
    ) -> ([[u8; 4]; 8], [u8; 8]) {
        #[cfg(target_arch = "x86_64")]
        if Bvh8Node::has_avx2_fma() {
            // SAFETY: `Bvh8Node::has_avx2_fma()` verified CPUID + OS XCR0 AVX2 support and all arrays are 32 bytes.
            return unsafe {
                let rv: core::arch::x86_64::__m256 =
                    core::arch::x86_64::_mm256_loadu_ps(red_val.as_ptr());
                let gv: core::arch::x86_64::__m256 =
                    core::arch::x86_64::_mm256_loadu_ps(green_val.as_ptr());
                let bv: core::arch::x86_64::__m256 =
                    core::arch::x86_64::_mm256_loadu_ps(blue_val.as_ptr());
                Self::aces_rgba8_luma_8x_avx2(rv, gv, bv)
            };
        }
        let (rgba_lo, luma_lo): ([[u8; 4]; 4], [u8; 4]) = Self::aces_rgba8_luma_4x(
            [red_val[0], red_val[1], red_val[2], red_val[3]],
            [green_val[0], green_val[1], green_val[2], green_val[3]],
            [blue_val[0], blue_val[1], blue_val[2], blue_val[3]],
        );
        let (rgba_hi, luma_hi): ([[u8; 4]; 4], [u8; 4]) = Self::aces_rgba8_luma_4x(
            [red_val[4], red_val[5], red_val[6], red_val[7]],
            [green_val[4], green_val[5], green_val[6], green_val[7]],
            [blue_val[4], blue_val[5], blue_val[6], blue_val[7]],
        );
        (
            [
                rgba_lo[0], rgba_lo[1], rgba_lo[2], rgba_lo[3], rgba_hi[0], rgba_hi[1], rgba_hi[2],
                rgba_hi[3],
            ],
            [
                luma_lo[0], luma_lo[1], luma_lo[2], luma_lo[3], luma_hi[0], luma_hi[1], luma_hi[2],
                luma_hi[3],
            ],
        )
    }
}

/// Component-wise vector addition for `Vec3`.
impl Add for Vec3 {
    type Output = Self;

    /// Adds two vectors component-wise.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-wise sum.
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.get_x() + rhs.get_x(),
            y: self.get_y() + rhs.get_y(),
            z: self.get_z() + rhs.get_z(),
        }
    }
}

/// Component-wise vector subtraction for `Vec3`.
impl Sub for Vec3 {
    type Output = Self;

    /// Subtracts `rhs` from `self`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-wise difference.
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.get_x() - rhs.get_x(),
            y: self.get_y() - rhs.get_y(),
            z: self.get_z() - rhs.get_z(),
        }
    }
}

/// Component-wise Hadamard vector multiplication for `Vec3`.
impl Mul for Vec3 {
    type Output = Self;

    /// Multiplies two vectors component-wise.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-wise product.
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        Self {
            x: self.get_x() * rhs.get_x(),
            y: self.get_y() * rhs.get_y(),
            z: self.get_z() * rhs.get_z(),
        }
    }
}

/// Matrix multiplication `self * rhs` for `Mat4`.
impl Mul for Mat4 {
    type Output = Self;

    /// Multiplies `self * rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left matrix.
    /// - `Self` - Right matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Product matrix.
    fn mul(self, rhs: Self) -> Self {
        let alpha_val: [f32; 16] = self.get_elements();
        let blue_val: [f32; 16] = rhs.get_elements();
        let mut out: [f32; 16] = [0.0; 16];
        for col in 0..4 {
            for row in 0..4 {
                out[col * 4 + row] = alpha_val[row] * blue_val[col * 4]
                    + alpha_val[4 + row] * blue_val[col * 4 + 1]
                    + alpha_val[8 + row] * blue_val[col * 4 + 2]
                    + alpha_val[12 + row] * blue_val[col * 4 + 3];
            }
        }
        Self { elements: out }
    }
}

/// Matrix constructors, projection, and point projection for `Mat4`.
impl Mat4 {
    /// Identity 4x4 matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity matrix.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            elements: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Remaps column-major OpenGL `[-1, 1]` clip-space depth onto the `[0, 1]` depth range used by Metal, Direct3D, Vulkan, and WebGPU (`z' = 0.5 * z + 0.5 * w`).
    ///
    /// # Arguments
    ///
    /// - `[f32; 16]` - Column-major view-projection elements built with `Mat4::perspective` or `Mat4::orthographic`.
    ///
    /// # Returns
    ///
    /// - `[f32; 16]` - Column-major view-projection elements emitting `[0, 1]` clip-space depth with identical X, Y, and W rows.
    #[must_use]
    pub const fn gl_clip_to_zero_one_depth(elements: [f32; 16]) -> [f32; 16] {
        let mut out: [f32; 16] = elements;
        let mut col: usize = 0;
        while col < 4 {
            let base: usize = col * 4;
            out[base + 2] = 0.5 * elements[base + 2] + 0.5 * elements[base + 3];
            col += 1;
        }
        out
    }

    /// Builds a right-handed perspective projection matrix.
    ///
    /// # Arguments
    ///
    /// - `f32` - Vertical FOV in radians.
    /// - `f32` - Viewport aspect ratio `width / height`.
    /// - `f32` - Near plane distance.
    /// - `f32` - Far plane distance.
    ///
    /// # Returns
    ///
    /// - `Self` - Perspective projection matrix.
    #[must_use]
    pub fn perspective(fov_rad: f32, aspect: f32, near: f32, far: f32) -> Self {
        let safe_fov: f32 = if fov_rad.is_finite() {
            fov_rad.clamp(0.05, 3.05)
        } else {
            60.0_f32.to_radians()
        };
        let safe_aspect: f32 = if aspect.is_finite() {
            aspect.max(0.01)
        } else {
            1.0
        };
        let safe_near: f32 = if near.is_finite() {
            near.max(1e-4)
        } else {
            0.1
        };
        let safe_far: f32 = if far.is_finite() {
            far.max(safe_near + 1e-3)
        } else {
            safe_near + 500.0
        };
        let factor_val: f32 = 1.0 / (safe_fov * 0.5).tan().max(1e-4);
        let nf: f32 = 1.0 / (safe_near - safe_far);
        Self {
            elements: [
                factor_val / safe_aspect,
                0.0,
                0.0,
                0.0,
                0.0,
                factor_val,
                0.0,
                0.0,
                0.0,
                0.0,
                (safe_far + safe_near) * nf,
                -1.0,
                0.0,
                0.0,
                2.0 * safe_far * safe_near * nf,
                0.0,
            ],
        }
    }

    /// Builds a right-handed look-at view matrix.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Camera eye position.
    /// - `Vec3` - Target look-at position.
    /// - `Vec3` - World up direction.
    ///
    /// # Returns
    ///
    /// - `Self` - View transformation matrix.
    #[must_use]
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Self {
        let vec_value: Vec3 = target.sub(eye).normalize();
        let direction_vec: Vec3 = vec_value.cross(up).normalize();
        let position_vec: Vec3 = direction_vec.cross(vec_value);
        Self {
            elements: [
                direction_vec.get_x(),
                position_vec.get_x(),
                -vec_value.get_x(),
                0.0,
                direction_vec.get_y(),
                position_vec.get_y(),
                -vec_value.get_y(),
                0.0,
                direction_vec.get_z(),
                position_vec.get_z(),
                -vec_value.get_z(),
                0.0,
                -direction_vec.dot(eye),
                -position_vec.dot(eye),
                vec_value.dot(eye),
                1.0,
            ],
        }
    }

    /// Builds a TRS model matrix (`translate * rotate_y * scale`).
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World translation.
    /// - `f32` - Y-axis yaw rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Composed model transform matrix.
    #[must_use]
    pub fn from_trs(position: Vec3, yaw_rad: f32, scale: Vec3) -> Self {
        let char_item: f32 = yaw_rad.cos();
        let source_val: f32 = yaw_rad.sin();
        Self {
            elements: [
                char_item * scale.get_x(),
                0.0,
                -source_val * scale.get_x(),
                0.0,
                0.0,
                scale.get_y(),
                0.0,
                0.0,
                source_val * scale.get_z(),
                0.0,
                char_item * scale.get_z(),
                0.0,
                position.get_x(),
                position.get_y(),
                position.get_z(),
                1.0,
            ],
        }
    }

    /// Builds a full 3D Euler TRS model matrix (`translate * rotate_y(yaw) * rotate_x(pitch) * rotate_z(roll) * scale`).
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World translation.
    /// - `f32` - Y-axis yaw rotation in radians.
    /// - `f32` - X-axis pitch rotation in radians.
    /// - `f32` - Z-axis roll rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Composed 3D model transform matrix.
    #[must_use]
    pub fn from_trs_euler(
        position: Vec3,
        yaw_rad: f32,
        pitch_rad: f32,
        roll_rad: f32,
        scale: Vec3,
    ) -> Self {
        if pitch_rad.abs() < 1e-6 && roll_rad.abs() < 1e-6 {
            return Self::from_trs(position, yaw_rad, scale);
        }
        let (cy, sy): (f32, f32) = (yaw_rad.cos(), yaw_rad.sin());
        let (cp, sp): (f32, f32) = (pitch_rad.cos(), pitch_rad.sin());
        let (cr, sr): (f32, f32) = (roll_rad.cos(), roll_rad.sin());
        let r00: f32 = cy * cr + sy * sp * sr;
        let r10: f32 = cp * sr;
        let r20: f32 = -sy * cr + cy * sp * sr;
        let r01: f32 = -cy * sr + sy * sp * cr;
        let r11: f32 = cp * cr;
        let r21: f32 = sy * sr + cy * sp * cr;
        let r02: f32 = sy * cp;
        let r12: f32 = -sp;
        let r22: f32 = cy * cp;
        let sx: f32 = scale.get_x();
        let sy_sc: f32 = scale.get_y();
        let sz: f32 = scale.get_z();
        Self {
            elements: [
                r00 * sx,
                r10 * sx,
                r20 * sx,
                0.0,
                r01 * sy_sc,
                r11 * sy_sc,
                r21 * sy_sc,
                0.0,
                r02 * sz,
                r12 * sz,
                r22 * sz,
                0.0,
                position.get_x(),
                position.get_y(),
                position.get_z(),
                1.0,
            ],
        }
    }

    /// Transforms a 3D point returning homogeneous clip coordinates `(x, y, z, w)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transformation matrix.
    /// - `Vec3` - Input 3D position.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Homogeneous clip-space coordinates.
    #[inline(always)]
    #[must_use]
    pub fn mul_point4(&self, vec_value: Vec3) -> [f32; 4] {
        let matrix_elems: [f32; 16] = self.get_elements();
        let px: f32 = vec_value.get_x();
        let py: f32 = vec_value.get_y();
        let pz: f32 = vec_value.get_z();
        [
            px * matrix_elems[0]
                + (py * matrix_elems[4] + (pz * matrix_elems[8] + matrix_elems[12])),
            px * matrix_elems[1]
                + (py * matrix_elems[5] + (pz * matrix_elems[9] + matrix_elems[13])),
            px * matrix_elems[2]
                + (py * matrix_elems[6] + (pz * matrix_elems[10] + matrix_elems[14])),
            px * matrix_elems[3]
                + (py * matrix_elems[7] + (pz * matrix_elems[11] + matrix_elems[15])),
        ]
    }

    /// Transforms a 3D point by the upper 3x4 affine portion of `self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Affine transformation matrix.
    /// - `Vec3` - Input 3D position.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Transformed 3D position.
    #[inline(always)]
    #[must_use]
    pub fn mul_point3(&self, vec_value: Vec3) -> Vec3 {
        let matrix_elems: [f32; 16] = self.get_elements();
        let px: f32 = vec_value.get_x();
        let py: f32 = vec_value.get_y();
        let pz: f32 = vec_value.get_z();
        Vec3::new(
            px * matrix_elems[0]
                + (py * matrix_elems[4] + (pz * matrix_elems[8] + matrix_elems[12])),
            px * matrix_elems[1]
                + (py * matrix_elems[5] + (pz * matrix_elems[9] + matrix_elems[13])),
            px * matrix_elems[2]
                + (py * matrix_elems[6] + (pz * matrix_elems[10] + matrix_elems[14])),
        )
    }

    /// Transforms a 3D direction vector by the upper-left 3x3 linear portion of `self` (no translation).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Transformation matrix.
    /// - `Vec3` - Input 3D vector.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linearly transformed 3D vector.
    #[inline(always)]
    #[must_use]
    pub fn mul_vec3(&self, vec_value: Vec3) -> Vec3 {
        let matrix_elems: [f32; 16] = self.get_elements();
        let vx: f32 = vec_value.get_x();
        let vy: f32 = vec_value.get_y();
        let vz: f32 = vec_value.get_z();
        Vec3::new(
            vx * matrix_elems[0] + (vy * matrix_elems[4] + (vz * matrix_elems[8])),
            vx * matrix_elems[1] + (vy * matrix_elems[5] + (vz * matrix_elems[9])),
            vx * matrix_elems[2] + (vy * matrix_elems[6] + (vz * matrix_elems[10])),
        )
    }

    /// Transforms a local `AxisAlignedBox3D` into an enclosing world-space `AxisAlignedBox3D` via Arvo's 18-multiply method (zero corner loop, zero trigonometry).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Affine model transformation matrix.
    /// - `AxisAlignedBox3D` - Local-space bounding box.
    ///
    /// # Returns
    ///
    /// - `AxisAlignedBox3D` - Tight world-space enclosing axis-aligned bounding box.
    #[inline(always)]
    #[must_use]
    pub fn transform_bounds(&self, local: AxisAlignedBox3D) -> AxisAlignedBox3D {
        let matrix_elems: [f32; 16] = self.get_elements();
        let lmin: Vec3 = local.get_min();
        let lmax: Vec3 = local.get_max();
        let lx0: f32 = lmin.get_x();
        let ly0: f32 = lmin.get_y();
        let lz0: f32 = lmin.get_z();
        let lx1: f32 = lmax.get_x();
        let ly1: f32 = lmax.get_y();
        let lz1: f32 = lmax.get_z();
        let ax0: f32 = matrix_elems[0] * lx0;
        let ax1: f32 = matrix_elems[0] * lx1;
        let ay0: f32 = matrix_elems[4] * ly0;
        let ay1: f32 = matrix_elems[4] * ly1;
        let az0: f32 = matrix_elems[8] * lz0;
        let az1: f32 = matrix_elems[8] * lz1;
        let out_min_x: f32 = matrix_elems[12] + ax0.min(ax1) + ay0.min(ay1) + az0.min(az1);
        let out_max_x: f32 = matrix_elems[12] + ax0.max(ax1) + ay0.max(ay1) + az0.max(az1);
        let bx0: f32 = matrix_elems[1] * lx0;
        let bx1: f32 = matrix_elems[1] * lx1;
        let by0: f32 = matrix_elems[5] * ly0;
        let by1: f32 = matrix_elems[5] * ly1;
        let bz0: f32 = matrix_elems[9] * lz0;
        let bz1: f32 = matrix_elems[9] * lz1;
        let out_min_y: f32 = matrix_elems[13] + bx0.min(bx1) + by0.min(by1) + bz0.min(bz1);
        let out_max_y: f32 = matrix_elems[13] + bx0.max(bx1) + by0.max(by1) + bz0.max(bz1);
        let cx0: f32 = matrix_elems[2] * lx0;
        let cx1: f32 = matrix_elems[2] * lx1;
        let cy0: f32 = matrix_elems[6] * ly0;
        let cy1: f32 = matrix_elems[6] * ly1;
        let cz0: f32 = matrix_elems[10] * lz0;
        let cz1: f32 = matrix_elems[10] * lz1;
        let out_min_z: f32 = matrix_elems[14] + cx0.min(cx1) + cy0.min(cy1) + cz0.min(cz1);
        let out_max_z: f32 = matrix_elems[14] + cx0.max(cx1) + cy0.max(cy1) + cz0.max(cz1);
        AxisAlignedBox3D::new(
            Vec3::new(out_min_x, out_min_y, out_min_z),
            Vec3::new(out_max_x, out_max_y, out_max_z),
        )
    }

    /// Computes the exact analytical inverse of a TRS Euler matrix (`S^-1 * R^T * T^-1`) for object-space raytracing.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World translation.
    /// - `f32` - Y-axis yaw rotation in radians.
    /// - `f32` - X-axis pitch rotation in radians.
    /// - `f32` - Z-axis roll rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Exact inverse model matrix mapping world space back to local object space.
    #[must_use]
    pub fn inverse_trs_euler(
        position: Vec3,
        yaw_rad: f32,
        pitch_rad: f32,
        roll_rad: f32,
        scale: Vec3,
    ) -> Self {
        let isx: f32 = if scale.get_x().abs() > 1e-6 {
            1.0 / scale.get_x()
        } else {
            1.0
        };
        let isy: f32 = if scale.get_y().abs() > 1e-6 {
            1.0 / scale.get_y()
        } else {
            1.0
        };
        let isz: f32 = if scale.get_z().abs() > 1e-6 {
            1.0 / scale.get_z()
        } else {
            1.0
        };
        let (r00, r10, r20, r01, r11, r21, r02, r12, r22): (
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
            f32,
        ) = if pitch_rad.abs() < 1e-6 && roll_rad.abs() < 1e-6 {
            let (cy, sy): (f32, f32) = (yaw_rad.cos(), yaw_rad.sin());
            (cy, 0.0, -sy, 0.0, 1.0, 0.0, sy, 0.0, cy)
        } else {
            let (cy, sy): (f32, f32) = (yaw_rad.cos(), yaw_rad.sin());
            let (cp, sp): (f32, f32) = (pitch_rad.cos(), pitch_rad.sin());
            let (cr, sr): (f32, f32) = (roll_rad.cos(), roll_rad.sin());
            (
                cy * cr + sy * sp * sr,
                cp * sr,
                -sy * cr + cy * sp * sr,
                -cy * sr + sy * sp * cr,
                cp * cr,
                sy * sr + cy * sp * cr,
                sy * cp,
                -sp,
                cy * cp,
            )
        };
        let m00: f32 = r00 * isx;
        let m01: f32 = r10 * isx;
        let m02: f32 = r20 * isx;
        let m10: f32 = r01 * isy;
        let m11: f32 = r11 * isy;
        let m12: f32 = r21 * isy;
        let m20: f32 = r02 * isz;
        let m21: f32 = r12 * isz;
        let m22: f32 = r22 * isz;
        let px: f32 = position.get_x();
        let py: f32 = position.get_y();
        let pz: f32 = position.get_z();
        let tx: f32 = -(m00 * px + m01 * py + m02 * pz);
        let ty: f32 = -(m10 * px + m11 * py + m12 * pz);
        let tz: f32 = -(m20 * px + m21 * py + m22 * pz);
        Self {
            elements: [
                m00, m10, m20, 0.0, m01, m11, m21, 0.0, m02, m12, m22, 0.0, tx, ty, tz, 1.0,
            ],
        }
    }

    /// Computes the inverse-transpose 3x3 normal transformation basis `[col_x, col_y, col_z]` (`R * S^-1`) once per object.
    ///
    /// # Arguments
    ///
    /// - `f32` - Y-axis yaw rotation in radians.
    /// - `f32` - X-axis pitch rotation in radians.
    /// - `f32` - Z-axis roll rotation in radians.
    /// - `Vec3` - Non-uniform scale.
    ///
    /// # Returns
    ///
    /// - `[Vec3; 3]` - Three column vectors transforming local normals into world space.
    #[must_use]
    pub fn normal_basis_from_euler_scale(
        yaw_rad: f32,
        pitch_rad: f32,
        roll_rad: f32,
        scale: Vec3,
    ) -> [Vec3; 3] {
        let isx: f32 = if scale.get_x().abs() > 1e-6 {
            1.0 / scale.get_x()
        } else {
            1.0
        };
        let isy: f32 = if scale.get_y().abs() > 1e-6 {
            1.0 / scale.get_y()
        } else {
            1.0
        };
        let isz: f32 = if scale.get_z().abs() > 1e-6 {
            1.0 / scale.get_z()
        } else {
            1.0
        };
        if pitch_rad.abs() < 1e-6 && roll_rad.abs() < 1e-6 {
            let (cy, sy): (f32, f32) = (yaw_rad.cos(), yaw_rad.sin());
            return [
                Vec3::new(cy * isx, 0.0, -sy * isx),
                Vec3::new(0.0, isy, 0.0),
                Vec3::new(sy * isz, 0.0, cy * isz),
            ];
        }
        let (cy, sy): (f32, f32) = (yaw_rad.cos(), yaw_rad.sin());
        let (cp, sp): (f32, f32) = (pitch_rad.cos(), pitch_rad.sin());
        let (cr, sr): (f32, f32) = (roll_rad.cos(), roll_rad.sin());
        [
            Vec3::new(
                (cy * cr + sy * sp * sr) * isx,
                (cp * sr) * isx,
                (-sy * cr + cy * sp * sr) * isx,
            ),
            Vec3::new(
                (-cy * sr + sy * sp * cr) * isy,
                (cp * cr) * isy,
                (sy * sr + cy * sp * cr) * isy,
            ),
            Vec3::new((sy * cp) * isz, (-sp) * isz, (cy * cp) * isz),
        ]
    }

    /// Transforms a local surface normal using a precomputed 3x3 `normal_basis` without trigonometry.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Local-space normal vector.
    /// - `[Vec3; 3]` - Precomputed inverse-transpose 3x3 normal basis `[col_x, col_y, col_z]`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Normalized world-space surface normal.
    #[inline(always)]
    #[must_use]
    pub fn transform_normal_with_basis(vec_value: Vec3, basis: [Vec3; 3]) -> Vec3 {
        let nx: f32 = vec_value.get_x();
        let ny: f32 = vec_value.get_y();
        let nz: f32 = vec_value.get_z();
        Vec3::new(
            nx * basis[0].get_x() + (ny * basis[1].get_x() + (nz * basis[2].get_x())),
            nx * basis[0].get_y() + (ny * basis[1].get_y() + (nz * basis[2].get_y())),
            nx * basis[0].get_z() + (ny * basis[1].get_z() + (nz * basis[2].get_z())),
        )
        .normalize()
    }
}

/// Bounding-box union, centroid, surface area, and ray-slab intersection for `AxisAlignedBox3D`.
impl AxisAlignedBox3D {
    /// Creates an inverted empty axis-aligned bounding box ready to accumulate points via `expand_point`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty axis-aligned bounding box.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            min: Vec3::splat(f32::INFINITY),
            max: Vec3::splat(f32::NEG_INFINITY),
        }
    }

    /// Expands this bounding box to include `point`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable axis-aligned bounding box.
    /// - `Vec3` - Point to enclose.
    pub fn expand_point(&mut self, point: Vec3) {
        let mn: Vec3 = self.get_min().min(point);
        let mx: Vec3 = self.get_max().max(point);
        self.set_min(mn);
        self.set_max(mx);
    }

    /// Expands this bounding box to include `other`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable axis-aligned bounding box.
    /// - `Self` - Other bounding box.
    pub fn expand_box(&mut self, other: Self) {
        let mn: Vec3 = self.get_min().min(other.get_min());
        let mx: Vec3 = self.get_max().max(other.get_max());
        self.set_min(mn);
        self.set_max(mx);
    }

    /// Returns the geometric center of the axis-aligned bounding box.
    ///
    /// # Arguments
    ///
    /// - `&Self` - axis-aligned bounding box reference.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Box centroid.
    #[must_use]
    pub fn center(&self) -> Vec3 {
        self.get_min().add(self.get_max()).scale(0.5)
    }

    /// Computes bounding-sphere radius enclosing this box.
    ///
    /// # Arguments
    ///
    /// - `&Self` - axis-aligned bounding box reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Enclosing radius.
    #[must_use]
    pub fn radius(&self) -> f32 {
        self.get_max().sub(self.get_min()).length() * 0.5
    }

    /// Computes half surface area (`dx*dy + dy*dz + dz*dx`) for Surface Area Heuristic (SAH) BVH splits.
    ///
    /// # Arguments
    ///
    /// - `&Self` - axis-aligned bounding box reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative half surface area.
    #[must_use]
    pub fn surface_area(&self) -> f32 {
        let vec_value: Vec3 = self.get_max().sub(self.get_min());
        let dx: f32 = vec_value.get_x().max(0.0);
        let dy: f32 = vec_value.get_y().max(0.0);
        let dz: f32 = vec_value.get_z().max(0.0);
        dx * dy + dy * dz + dz * dx
    }

    /// Branchless slab Ray-axis-aligned bounding box intersection returning entry distance `tmin` or `f32::INFINITY` on miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - axis-aligned bounding box reference.
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Precomputed safe reciprocal ray direction.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `f32` - Near intersection distance if hit, or `f32::INFINITY` if missed.
    #[must_use]
    pub fn intersect_ray_near(&self, origin: Vec3, inv_dir: Vec3, t_min: f32, t_max: f32) -> f32 {
        let mn: Vec3 = self.get_min();
        let mx: Vec3 = self.get_max();
        let tx1: f32 = (mn.get_x() - origin.get_x()) * inv_dir.get_x();
        let tx2: f32 = (mx.get_x() - origin.get_x()) * inv_dir.get_x();
        let mut tmin: f32 = t_min.max(tx1.min(tx2));
        let mut tmax: f32 = t_max.min(tx1.max(tx2));
        let ty1: f32 = (mn.get_y() - origin.get_y()) * inv_dir.get_y();
        let ty2: f32 = (mx.get_y() - origin.get_y()) * inv_dir.get_y();
        tmin = tmin.max(ty1.min(ty2));
        tmax = tmax.min(ty1.max(ty2));
        let tz1: f32 = (mn.get_z() - origin.get_z()) * inv_dir.get_z();
        let tz2: f32 = (mx.get_z() - origin.get_z()) * inv_dir.get_z();
        tmin = tmin.max(tz1.min(tz2));
        tmax = tmax.min(tz1.max(tz2));
        if tmax >= tmin && tmax >= 0.0 {
            tmin
        } else {
            f32::INFINITY
        }
    }

    /// Branchless slab Ray-axis-aligned bounding box intersection returning `true` when `ray` hits within `[t_min, t_max]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - axis-aligned bounding box reference.
    /// - `&Ray3D` - Ray with precomputed inverse direction.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the ray intersects this box.
    #[must_use]
    pub fn intersects_ray(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        self.intersect_ray_near(ray.get_origin(), ray.get_inv_direction(), t_min, t_max)
            .is_finite()
    }
}

/// Ray construction with safe reciprocal components for `Ray3D`.
impl Ray3D {
    /// Safe reciprocal scalar preventing division by zero in slab ray-box tests.
    ///
    /// # Arguments
    ///
    /// - `f32` - Component scalar.
    ///
    /// # Returns
    ///
    /// - `f32` - Clamped reciprocal value.
    #[must_use]
    fn safe_inv(item_val: f32) -> f32 {
        if item_val.abs() < 1e-7 {
            if item_val < 0.0 { -1e7 } else { 1e7 }
        } else {
            1.0 / item_val
        }
    }

    /// Computes safe reciprocal vector for an already-normalized ray direction.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Unit ray direction.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Reciprocal direction safe for slab ray-axis-aligned bounding box intersection.
    #[must_use]
    pub fn safe_inv_vec(dir: Vec3) -> Vec3 {
        Vec3::new(
            Self::safe_inv(dir.get_x()),
            Self::safe_inv(dir.get_y()),
            Self::safe_inv(dir.get_z()),
        )
    }

    /// Constructs a normalized `Ray3D` with safe reciprocal direction components.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Ray direction (normalized internally).
    ///
    /// # Returns
    ///
    /// - `Self` - Ready BVH ray.
    #[must_use]
    pub fn new(origin: Vec3, direction: Vec3) -> Self {
        let dir: Vec3 = direction.normalize();
        Self {
            origin,
            direction: dir,
            inv_direction: Vec3::new(
                Self::safe_inv(dir.get_x()),
                Self::safe_inv(dir.get_y()),
                Self::safe_inv(dir.get_z()),
            ),
        }
    }
}

/// Gribb-Hartmann 6-plane frustum extraction and axis-aligned bounding box visibility testing for `Frustum3D`.
impl Frustum3D {
    /// Normalizes a 4-component plane equation `(a, b, c, d)`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Raw plane coefficients.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Unit-normal plane coefficients.
    #[must_use]
    fn normalize_plane(point_val: [f32; 4]) -> [f32; 4] {
        let len: f32 = (point_val[0] * point_val[0]
            + point_val[1] * point_val[1]
            + point_val[2] * point_val[2])
            .sqrt()
            .max(1e-6);
        [
            point_val[0] / len,
            point_val[1] / len,
            point_val[2] / len,
            point_val[3] / len,
        ]
    }

    /// Extracts the 6 normalized view-frustum planes from a column-major view-projection matrix.
    ///
    /// # Arguments
    ///
    /// - `&Mat4` - Combined `projection * view` matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized 6-plane frustum.
    #[must_use]
    pub fn from_view_proj(matrix_value: &Mat4) -> Self {
        let matrix_elems: [f32; 16] = matrix_value.get_elements();
        let r0: [f32; 4] = [
            matrix_elems[0],
            matrix_elems[4],
            matrix_elems[8],
            matrix_elems[12],
        ];
        let r1: [f32; 4] = [
            matrix_elems[1],
            matrix_elems[5],
            matrix_elems[9],
            matrix_elems[13],
        ];
        let r2: [f32; 4] = [
            matrix_elems[2],
            matrix_elems[6],
            matrix_elems[10],
            matrix_elems[14],
        ];
        let r3: [f32; 4] = [
            matrix_elems[3],
            matrix_elems[7],
            matrix_elems[11],
            matrix_elems[15],
        ];
        Self {
            planes: [
                Self::normalize_plane([r3[0] + r0[0], r3[1] + r0[1], r3[2] + r0[2], r3[3] + r0[3]]),
                Self::normalize_plane([r3[0] - r0[0], r3[1] - r0[1], r3[2] - r0[2], r3[3] - r0[3]]),
                Self::normalize_plane([r3[0] + r1[0], r3[1] + r1[1], r3[2] + r1[2], r3[3] + r1[3]]),
                Self::normalize_plane([r3[0] - r1[0], r3[1] - r1[1], r3[2] - r1[2], r3[3] - r1[3]]),
                Self::normalize_plane([r3[0] + r2[0], r3[1] + r2[1], r3[2] + r2[2], r3[3] + r2[3]]),
                Self::normalize_plane([r3[0] - r2[0], r3[1] - r2[1], r3[2] - r2[2], r3[3] - r2[3]]),
            ],
        }
    }

    /// Returns `true` when `bounds_rect` is at least partially inside the view frustum.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frustum reference.
    /// - `&AxisAlignedBox3D` - World-space axis-aligned bounding box to test.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if potentially visible, `false` if completely culled.
    #[must_use]
    pub fn intersects_bounds(&self, bounds_rect: &AxisAlignedBox3D) -> bool {
        let mn: Vec3 = bounds_rect.get_min();
        let mx: Vec3 = bounds_rect.get_max();
        for point_val in self.get_planes().iter() {
            let px: f32 = if point_val[0] >= 0.0 {
                mx.get_x()
            } else {
                mn.get_x()
            };
            let py: f32 = if point_val[1] >= 0.0 {
                mx.get_y()
            } else {
                mn.get_y()
            };
            let pz: f32 = if point_val[2] >= 0.0 {
                mx.get_z()
            } else {
                mn.get_z()
            };
            if (point_val[0] * px + point_val[1] * py) + (point_val[2] * pz + point_val[3]) < 0.0 {
                return false;
            }
        }
        true
    }
}

/// Default 3D camera framing an open-world street boulevard.
impl Default for Camera3D {
    /// Creates a default street-level perspective camera.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `Camera3D`.
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 9.5, 28.0),
            yaw: -FRAC_PI_2,
            pitch: -0.22,
            fov_deg: 60.0,
            near: 0.3,
            far: 450.0,
        }
    }
}

/// Orientation, movement, and view-projection helpers for `Camera3D`.
impl Camera3D {
    /// Returns the unit forward look vector derived from `(yaw, pitch)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Camera reference.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Forward unit vector.
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        let yaw: f32 = self.get_yaw();
        let pitch: f32 = self.get_pitch();
        let cp: f32 = pitch.cos();
        Vec3::new(yaw.cos() * cp, pitch.sin(), yaw.sin() * cp).normalize()
    }

    /// Returns the unit right vector orthogonal to `forward()` and world up.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Camera reference.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Right unit vector.
    #[must_use]
    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::new(0.0, 1.0, 0.0)).normalize()
    }

    /// Converts a physical camera focal length and full-frame sensor height in millimeters to vertical FOV degrees.
    ///
    /// # Arguments
    ///
    /// - `f32` - Lens focal length in millimeters (e.g., `24.0`, `35.0`, `50.0`, `85.0`).
    /// - `f32` - Camera sensor height in millimeters (`24.0` for 35mm full-frame).
    ///
    /// # Returns
    ///
    /// - `f32` - Vertical field of view in degrees clamped to `[12.0, 120.0]`.
    #[must_use]
    pub fn focal_length_to_fov_deg(focal_length_mm: f32, sensor_height_mm: f32) -> f32 {
        let f_mm: f32 = focal_length_mm.max(8.0);
        let s_mm: f32 = sensor_height_mm.max(4.0);
        (2.0 * (s_mm / (2.0 * f_mm)).atan().to_degrees()).clamp(12.0, 120.0)
    }

    /// Constructs a physically based 35mm full-frame `Camera3D` using lens focal length in millimeters.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space eye position.
    /// - `f32` - Horizontal yaw angle in radians.
    /// - `f32` - Vertical pitch angle in radians.
    /// - `f32` - Lens focal length in millimeters.
    ///
    /// # Returns
    ///
    /// - `Self` - Physically configured perspective camera.
    #[must_use]
    pub fn from_lens(position: Vec3, yaw: f32, pitch: f32, focal_length_mm: f32) -> Self {
        Self {
            position,
            yaw,
            pitch: pitch.clamp(-1.4, 1.4),
            fov_deg: Self::focal_length_to_fov_deg(focal_length_mm, 24.0),
            near: 0.25,
            far: 480.0,
        }
    }

    /// Computes physical exposure value `EV100` from lens aperture (f-stop), shutter speed (seconds), and ISO.
    ///
    /// # Arguments
    ///
    /// - `f32` - Aperture f-number (e.g., `2.8`, `4.0`, `8.0`).
    /// - `f32` - Shutter exposure time in seconds (e.g., `1.0 / 125.0`).
    /// - `f32` - Sensor ISO sensitivity (e.g., `100.0`).
    ///
    /// # Returns
    ///
    /// - `f32` - Physical exposure value `EV100`.
    #[must_use]
    pub fn ev100(aperture_fstop: f32, shutter_seconds: f32, iso: f32) -> f32 {
        let item_count: f32 = aperture_fstop.max(0.7);
        let blend_factor: f32 = shutter_seconds.max(1e-5);
        let source_val: f32 = iso.max(25.0);
        ((item_count * item_count) / blend_factor * (100.0 / source_val)).log2()
    }

    /// Converts an `EV100` exposure value into a linear HDR scene exposure multiplier.
    ///
    /// # Arguments
    ///
    /// - `f32` - Physical exposure value `EV100`.
    ///
    /// # Returns
    ///
    /// - `f32` - Linear exposure multiplier clamped to `[0.05, 8.0]`.
    #[must_use]
    pub fn exposure_scale_from_ev100(ev100: f32) -> f32 {
        let max_lum: f32 = 1.2 * 2.0_f32.powf(ev100);
        (1.0 / max_lum.max(1e-4)).clamp(0.05, 8.0)
    }

    /// Orients this camera's yaw and pitch to aim directly at `target`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable camera reference.
    /// - `Vec3` - World-space look target.
    pub fn look_at(&mut self, target: Vec3) {
        let dir: Vec3 = target.sub(self.get_position()).normalize();
        self.set_yaw(dir.get_z().atan2(dir.get_x()));
        self.set_pitch(dir.get_y().clamp(-0.98, 0.98).asin());
    }

    /// Linearly interpolates camera position, shortest-arc yaw, pitch, and lens parameters between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Previous fixed-step 3D camera state.
    /// - `Self` - Current fixed-step 3D camera state.
    /// - `f32` - Normalized interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated 3D camera.
    #[must_use]
    pub fn lerp(self, other: Self, alpha: f32) -> Self {
        let entry_index: f32 = alpha.clamp(0.0, 1.0);
        let diff: f32 = other.get_yaw() - self.get_yaw();
        let raw_yaw_delta: f32 = diff - (diff / TAU).floor() * TAU;
        let shortest_yaw: f32 = if raw_yaw_delta > PI {
            raw_yaw_delta - TAU
        } else {
            raw_yaw_delta
        };
        Self {
            position: self.get_position().lerp(other.get_position(), entry_index),
            yaw: self.get_yaw() + shortest_yaw * entry_index,
            pitch: (self.get_pitch() + (other.get_pitch() - self.get_pitch()) * entry_index)
                .clamp(-1.4, 1.4),
            fov_deg: self.get_fov_deg() + (other.get_fov_deg() - self.get_fov_deg()) * entry_index,
            near: self.get_near() + (other.get_near() - self.get_near()) * entry_index,
            far: self.get_far() + (other.get_far() - self.get_far()) * entry_index,
        }
    }

    /// Computes the aspect-aware vertical field of view in radians, clamping horizontal half-tangent on ultrawide viewports to prevent edge fisheye stretching.
    ///
    /// # Arguments
    ///
    /// - `f32` - Base vertical field of view in degrees.
    /// - `f32` - Viewport aspect ratio `width / height`.
    ///
    /// # Returns
    ///
    /// - `f32` - Effective vertical field of view in radians.
    #[must_use]
    pub fn effective_vertical_fov_rad(base_fov_deg: f32, aspect: f32) -> f32 {
        let base_rad: f32 = base_fov_deg.clamp(15.0, 115.0).to_radians();
        let safe_aspect: f32 = aspect.max(0.1);
        let base_tan_half_v: f32 = (base_rad * 0.5).tan();
        let min_tan_half_v: f32 = (42.0_f32.to_radians() * 0.5).tan().min(base_tan_half_v);
        let max_tan_half_h: f32 = 1.65;
        let effective_tan_half_v: f32 = if base_tan_half_v * safe_aspect > max_tan_half_h {
            (max_tan_half_h / safe_aspect).max(min_tan_half_v)
        } else {
            base_tan_half_v
        };
        2.0 * effective_tan_half_v.atan()
    }

    /// Computes the combined `projection * view` matrix for viewport `aspect`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Camera reference.
    /// - `f32` - Viewport aspect ratio `width / height`.
    ///
    /// # Returns
    ///
    /// - `Mat4` - View-projection matrix.
    #[must_use]
    pub fn view_projection(&self, aspect: f32) -> Mat4 {
        let raw_pos: Vec3 = self.get_position();
        let pos: Vec3 = Vec3::new(
            if raw_pos.get_x().is_finite() {
                raw_pos.get_x()
            } else {
                0.0
            },
            if raw_pos.get_y().is_finite() {
                raw_pos.get_y()
            } else {
                0.0
            },
            if raw_pos.get_z().is_finite() {
                raw_pos.get_z()
            } else {
                0.0
            },
        );
        let safe_aspect: f32 = if aspect.is_finite() {
            aspect.max(0.1)
        } else {
            16.0 / 9.0
        };
        let safe_fov_deg: f32 = if self.get_fov_deg().is_finite() {
            self.get_fov_deg()
        } else {
            60.0
        };
        let safe_near: f32 = if self.get_near().is_finite() {
            self.get_near().max(0.05)
        } else {
            0.3
        };
        let safe_far: f32 = if self.get_far().is_finite() {
            self.get_far().max(safe_near + 1.0).max(10.0)
        } else {
            560.0
        };
        let view: Mat4 = Mat4::look_at(pos, pos.add(self.forward()), Vec3::new(0.0, 1.0, 0.0));
        let eff_fov_rad: f32 = Self::effective_vertical_fov_rad(safe_fov_deg, safe_aspect);
        let proj: Mat4 = Mat4::perspective(eff_fov_rad, safe_aspect, safe_near, safe_far);
        proj.mul(view)
    }
}

/// Coordinate-space conversions and array helpers for `Vec3`.
impl Vec3 {
    /// Constructs a `Vec3` from a `[f32; 3]` array.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Array `[x, y, z]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed 3D vector.
    #[must_use]
    pub const fn from_array(values: [f32; 3]) -> Self {
        Self {
            x: values[0],
            y: values[1],
            z: values[2],
        }
    }

    /// Packs this vector into `[x, y, z]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source vector reference.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Component array `[x, y, z]`.
    #[must_use]
    pub fn to_array(&self) -> [f32; 3] {
        [self.get_x(), self.get_y(), self.get_z()]
    }

    /// Converts a Blender Z-up right-handed vector `(X right, Y forward, Z up)` into Engine/glTF Y-up `(X right, Y up, -Z forward)`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Vector in Blender Z-up space.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent vector in Engine Y-up space.
    #[must_use]
    pub fn blender_z_up_to_y_up(self) -> Self {
        Self::new(self.get_x(), self.get_z(), -self.get_y())
    }

    /// Converts an Engine/glTF Y-up right-handed vector `(X right, Y up, -Z forward)` into Blender Z-up `(X right, Y forward, Z up)`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Vector in Engine Y-up space.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent vector in Blender Z-up space.
    #[must_use]
    pub fn y_up_to_blender_z_up(self) -> Self {
        Self::new(self.get_x(), -self.get_z(), self.get_y())
    }
}

/// Arithmetic and interpolation helpers for `Vec2`.
impl Vec2 {
    /// Returns the zero 2D vector `(0.0, 0.0)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero `Vec2`.
    #[must_use]
    pub const fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    /// Creates a `Vec2` with both components set to `scalar`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Component value.
    ///
    /// # Returns
    ///
    /// - `Self` - Uniform 2D vector.
    #[must_use]
    pub const fn splat(scalar: f32) -> Self {
        Self {
            x: scalar,
            y: scalar,
        }
    }

    /// Constructs a `Vec2` from `[x, y]`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 2]` - Component array.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `Vec2`.
    #[must_use]
    pub const fn from_array(values: [f32; 2]) -> Self {
        Self {
            x: values[0],
            y: values[1],
        }
    }

    /// Converts this `Vec2` into `[x, y]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Vector reference.
    ///
    /// # Returns
    ///
    /// - `[f32; 2]` - Component array.
    #[must_use]
    pub fn to_array(&self) -> [f32; 2] {
        [self.get_x(), self.get_y()]
    }

    /// Computes component-wise dot product `self · rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left vector.
    /// - `Self` - Right vector.
    ///
    /// # Returns
    ///
    /// - `f32` - Scalar dot product.
    #[must_use]
    pub fn dot(self, rhs: Self) -> f32 {
        self.get_x() * rhs.get_x() + (self.get_y() * rhs.get_y())
    }

    /// Linearly interpolates between `self` and `other` by `alpha`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start vector.
    /// - `Self` - End vector.
    /// - `f32` - Interpolation factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated vector.
    #[must_use]
    pub fn lerp(self, other: Self, alpha: f32) -> Self {
        Self::new(
            (other.get_x() - self.get_x()) * alpha + self.get_x(),
            (other.get_y() - self.get_y()) * alpha + self.get_y(),
        )
    }
}

/// Arithmetic and conversion helpers for `Vec4`.
impl Vec4 {
    /// Returns the zero 4D vector `(0, 0, 0, 0)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Zero `Vec4`.
    #[must_use]
    pub const fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 0.0,
        }
    }

    /// Constructs a `Vec4` from `[x, y, z, w]`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Component array.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `Vec4`.
    #[must_use]
    pub const fn from_array(values: [f32; 4]) -> Self {
        Self {
            x: values[0],
            y: values[1],
            z: values[2],
            w: values[3],
        }
    }

    /// Converts this `Vec4` into `[x, y, z, w]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Vector reference.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Component array.
    #[must_use]
    pub fn to_array(&self) -> [f32; 4] {
        [self.get_x(), self.get_y(), self.get_z(), self.get_w()]
    }

    /// Extracts the leading three components `(x, y, z)` as a `Vec3`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Vector reference.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Three-component vector.
    #[must_use]
    pub fn xyz(&self) -> Vec3 {
        Vec3::new(self.get_x(), self.get_y(), self.get_z())
    }

    /// Linearly interpolates between `self` and `other` by `alpha`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start vector.
    /// - `Self` - End vector.
    /// - `f32` - Interpolation factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Interpolated vector.
    #[must_use]
    pub fn lerp(self, other: Self, alpha: f32) -> Self {
        Self::new(
            (other.get_x() - self.get_x()) * alpha + self.get_x(),
            (other.get_y() - self.get_y()) * alpha + self.get_y(),
            (other.get_z() - self.get_z()) * alpha + self.get_z(),
            (other.get_w() - self.get_w()) * alpha + self.get_w(),
        )
    }
}

/// Default identity quaternion for `Quat`.
impl Default for Quat {
    /// Returns the identity rotation quaternion `(0, 0, 0, 1)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity quaternion.
    fn default() -> Self {
        Self::identity()
    }
}

/// Hamilton quaternion algebra, Euler/matrix conversions, SLERP/NLERP, and Blender basis conversion for `Quat`.
impl Quat {
    /// Returns the identity quaternion `(0, 0, 0, 1)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity quaternion.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }

    /// Constructs a quaternion from raw `(x, y, z, w)` components.
    ///
    /// # Arguments
    ///
    /// - `f32` - Imaginary X component.
    /// - `f32` - Imaginary Y component.
    /// - `f32` - Imaginary Z component.
    /// - `f32` - Real W component.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed quaternion.
    #[must_use]
    pub const fn from_xyzw(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Constructs a quaternion from glTF `[x, y, z, w]` ordering.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Array `[x, y, z, w]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed quaternion.
    #[must_use]
    pub const fn from_array(values: [f32; 4]) -> Self {
        Self {
            x: values[0],
            y: values[1],
            z: values[2],
            w: values[3],
        }
    }

    /// Packs this quaternion into glTF `[x, y, z, w]` ordering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Quaternion reference.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Component array `[x, y, z, w]`.
    #[must_use]
    pub fn to_array(&self) -> [f32; 4] {
        [self.get_x(), self.get_y(), self.get_z(), self.get_w()]
    }

    /// Computes the 4D dot product between two quaternions.
    ///
    /// # Arguments
    ///
    /// - `Self` - Left quaternion.
    /// - `Self` - Right quaternion.
    ///
    /// # Returns
    ///
    /// - `f32` - Dot product scalar.
    #[must_use]
    pub fn dot(self, rhs: Self) -> f32 {
        self.get_x() * rhs.get_x()
            + self.get_y() * rhs.get_y()
            + self.get_z() * rhs.get_z()
            + self.get_w() * rhs.get_w()
    }

    /// Returns the unit-length normalized quaternion (or identity when degenerate).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized unit quaternion.
    #[must_use]
    pub fn normalize(self) -> Self {
        let len_sq: f32 = self.dot(self);
        if len_sq.is_finite() && len_sq > 1e-12 {
            let inv: f32 = 1.0 / len_sq.sqrt();
            Self::from_xyzw(
                self.get_x() * inv,
                self.get_y() * inv,
                self.get_z() * inv,
                self.get_w() * inv,
            )
        } else {
            Self::identity()
        }
    }

    /// Returns the quaternion conjugate `(-x, -y, -z, w)` (inverse for unit quaternions).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Conjugated quaternion.
    #[must_use]
    pub fn conjugate(self) -> Self {
        Self::from_xyzw(-self.get_x(), -self.get_y(), -self.get_z(), self.get_w())
    }

    /// Composes two rotations via Hamilton multiplication `self * rhs`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Outer rotation quaternion.
    /// - `Self` - Inner rotation quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Product quaternion.
    #[must_use]
    pub fn mul_quat(self, rhs: Self) -> Self {
        let ax: f32 = self.get_x();
        let ay: f32 = self.get_y();
        let az: f32 = self.get_z();
        let aw: f32 = self.get_w();
        let bx: f32 = rhs.get_x();
        let by: f32 = rhs.get_y();
        let bz: f32 = rhs.get_z();
        let bw: f32 = rhs.get_w();
        Self::from_xyzw(
            aw * bx + ax * bw + ay * bz - az * by,
            aw * by - ax * bz + ay * bw + az * bx,
            aw * bz + ax * by - ay * bx + az * bw,
            aw * bw - ax * bx - ay * by - az * bz,
        )
    }

    /// Rotates a 3D vector by this unit quaternion (`q * v * q^-1`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Unit rotation quaternion.
    /// - `Vec3` - Input 3D vector.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Rotated 3D vector.
    #[must_use]
    pub fn rotate_vec3(self, vec_val: Vec3) -> Vec3 {
        let qv: Vec3 = Vec3::new(self.get_x(), self.get_y(), self.get_z());
        let uv: Vec3 = qv.cross(vec_val);
        let uuv: Vec3 = qv.cross(uv);
        vec_val
            .add(uv.scale(2.0 * self.get_w()))
            .add(uuv.scale(2.0))
    }

    /// Builds a unit quaternion rotating by `angle_rad` around `axis`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Rotation axis (normalized internally).
    /// - `f32` - Right-handed rotation angle in radians.
    ///
    /// # Returns
    ///
    /// - `Self` - Unit axis-angle quaternion.
    #[must_use]
    pub fn from_axis_angle(axis: Vec3, angle_rad: f32) -> Self {
        if !angle_rad.is_finite() {
            return Self::identity();
        }
        let unit: Vec3 = axis.normalize();
        let half: f32 = angle_rad * 0.5;
        let sin_h: f32 = half.sin();
        let cos_h: f32 = half.cos();
        Self::from_xyzw(
            unit.get_x() * sin_h,
            unit.get_y() * sin_h,
            unit.get_z() * sin_h,
            cos_h,
        )
        .normalize()
    }

    /// Builds a unit quaternion from Euler angles `rotate_y(yaw) * rotate_x(pitch) * rotate_z(roll)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Y-axis yaw in radians.
    /// - `f32` - X-axis pitch in radians.
    /// - `f32` - Z-axis roll in radians.
    ///
    /// # Returns
    ///
    /// - `Self` - Unit rotation quaternion matching `Mat4::from_trs_euler`.
    #[must_use]
    pub fn from_euler_yxz(yaw_rad: f32, pitch_rad: f32, roll_rad: f32) -> Self {
        let qy: Self = Self::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), yaw_rad);
        let qx: Self = Self::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), pitch_rad);
        let qz: Self = Self::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), roll_rad);
        qy.mul_quat(qx).mul_quat(qz).normalize()
    }

    /// Extracts a unit quaternion from an orthonormal 3x3 rotation basis `[col0, col1, col2]` using Shepperd's method.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - First basis column (X axis).
    /// - `Vec3` - Second basis column (Y axis).
    /// - `Vec3` - Third basis column (Z axis).
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent unit quaternion.
    #[must_use]
    pub fn from_mat3(col0: Vec3, col1: Vec3, col2: Vec3) -> Self {
        let m00: f32 = col0.get_x();
        let m10: f32 = col0.get_y();
        let m20: f32 = col0.get_z();
        let m01: f32 = col1.get_x();
        let m11: f32 = col1.get_y();
        let m21: f32 = col1.get_z();
        let m02: f32 = col2.get_x();
        let m12: f32 = col2.get_y();
        let m22: f32 = col2.get_z();
        let trace: f32 = m00 + m11 + m22;
        if trace > 0.0 {
            let s: f32 = (trace + 1.0).sqrt() * 2.0;
            Self::from_xyzw((m21 - m12) / s, (m02 - m20) / s, (m10 - m01) / s, 0.25 * s).normalize()
        } else if m00 > m11 && m00 > m22 {
            let s: f32 = (1.0 + m00 - m11 - m22).max(1e-12).sqrt() * 2.0;
            Self::from_xyzw(0.25 * s, (m01 + m10) / s, (m02 + m20) / s, (m21 - m12) / s).normalize()
        } else if m11 > m22 {
            let s: f32 = (1.0 + m11 - m00 - m22).max(1e-12).sqrt() * 2.0;
            Self::from_xyzw((m01 + m10) / s, 0.25 * s, (m12 + m21) / s, (m02 - m20) / s).normalize()
        } else {
            let s: f32 = (1.0 + m22 - m00 - m11).max(1e-12).sqrt() * 2.0;
            Self::from_xyzw((m02 + m20) / s, (m12 + m21) / s, 0.25 * s, (m10 - m01) / s).normalize()
        }
    }

    /// Converts this unit quaternion to a column-major 4x4 rotation matrix.
    ///
    /// # Arguments
    ///
    /// - `Self` - Unit rotation quaternion.
    ///
    /// # Returns
    ///
    /// - `Mat4` - Equivalent 4x4 rotation matrix.
    #[must_use]
    pub fn to_mat4(self) -> Mat4 {
        let q: Self = self.normalize();
        let x: f32 = q.get_x();
        let y: f32 = q.get_y();
        let z: f32 = q.get_z();
        let w: f32 = q.get_w();
        let xx: f32 = x * x;
        let yy: f32 = y * y;
        let zz: f32 = z * z;
        let xy: f32 = x * y;
        let xz: f32 = x * z;
        let yz: f32 = y * z;
        let wx: f32 = w * x;
        let wy: f32 = w * y;
        let wz: f32 = w * z;
        Mat4 {
            elements: [
                1.0 - 2.0 * (yy + zz),
                2.0 * (xy + wz),
                2.0 * (xz - wy),
                0.0,
                2.0 * (xy - wz),
                1.0 - 2.0 * (xx + zz),
                2.0 * (yz + wx),
                0.0,
                2.0 * (xz + wy),
                2.0 * (yz - wx),
                1.0 - 2.0 * (xx + yy),
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
            ],
        }
    }

    /// Normalized shortest-arc linear interpolation (NLERP) between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start unit quaternion.
    /// - `Self` - End unit quaternion.
    /// - `f32` - Interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized interpolated quaternion.
    #[must_use]
    pub fn nlerp(self, other: Self, alpha: f32) -> Self {
        let t: f32 = alpha.clamp(0.0, 1.0);
        let sign: f32 = if self.dot(other) < 0.0 { -1.0 } else { 1.0 };
        let inv_t: f32 = 1.0 - t;
        Self::from_xyzw(
            self.get_x() * inv_t + other.get_x() * sign * t,
            self.get_y() * inv_t + other.get_y() * sign * t,
            self.get_z() * inv_t + other.get_z() * sign * t,
            self.get_w() * inv_t + other.get_w() * sign * t,
        )
        .normalize()
    }

    /// Shortest-arc spherical linear interpolation (SLERP) between `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Start unit quaternion.
    /// - `Self` - End unit quaternion.
    /// - `f32` - Interpolation factor in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constant-angular-velocity interpolated unit quaternion.
    #[must_use]
    pub fn slerp(self, other: Self, alpha: f32) -> Self {
        let t: f32 = alpha.clamp(0.0, 1.0);
        let mut dot_val: f32 = self.dot(other);
        let mut target: Self = other;
        if dot_val < 0.0 {
            dot_val = -dot_val;
            target = Self::from_xyzw(
                -other.get_x(),
                -other.get_y(),
                -other.get_z(),
                -other.get_w(),
            );
        }
        if dot_val > 0.9995 {
            return self.nlerp(target, t);
        }
        let theta: f32 = dot_val.clamp(-1.0, 1.0).acos();
        let sin_theta: f32 = theta.sin().max(1e-6);
        let w0: f32 = ((1.0 - t) * theta).sin() / sin_theta;
        let w1: f32 = (t * theta).sin() / sin_theta;
        Self::from_xyzw(
            self.get_x() * w0 + target.get_x() * w1,
            self.get_y() * w0 + target.get_y() * w1,
            self.get_z() * w0 + target.get_z() * w1,
            self.get_w() * w0 + target.get_w() * w1,
        )
        .normalize()
    }

    /// Converts a Blender Z-up quaternion `(x, y, z, w)` into Engine/glTF Y-up space via basis conjugation.
    ///
    /// # Arguments
    ///
    /// - `Self` - Quaternion in Blender Z-up space.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent unit quaternion in Engine Y-up space.
    #[must_use]
    pub fn blender_z_up_to_y_up(self) -> Self {
        Self::from_xyzw(self.get_x(), self.get_z(), -self.get_y(), self.get_w()).normalize()
    }

    /// Converts an Engine/glTF Y-up quaternion into Blender Z-up space via basis conjugation.
    ///
    /// # Arguments
    ///
    /// - `Self` - Quaternion in Engine Y-up space.
    ///
    /// # Returns
    ///
    /// - `Self` - Equivalent unit quaternion in Blender Z-up space.
    #[must_use]
    pub fn y_up_to_blender_z_up(self) -> Self {
        Self::from_xyzw(self.get_x(), -self.get_z(), self.get_y(), self.get_w()).normalize()
    }
}

/// Default identity dual quaternion for `DualQuat`.
impl Default for DualQuat {
    /// Returns the identity rigid dual quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Identity `DualQuat`.
    fn default() -> Self {
        Self::identity()
    }
}

/// Rigid-body dual-quaternion algebra and hemisphere-aligned blending for `DualQuat`.
impl DualQuat {
    /// Returns the identity dual quaternion (no rotation, zero translation).
    ///
    /// # Returns
    ///
    /// - `Self` - Identity `DualQuat`.
    #[must_use]
    pub const fn identity() -> Self {
        Self {
            real: Quat::identity(),
            dual: Quat::from_xyzw(0.0, 0.0, 0.0, 0.0),
        }
    }

    /// Builds a unit dual quaternion from rotation `rotation` and translation `translation`.
    ///
    /// # Arguments
    ///
    /// - `Quat` - Unit rotation quaternion.
    /// - `Vec3` - Translation vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Unit rigid dual quaternion.
    #[must_use]
    pub fn from_rotation_translation(rotation: Quat, translation: Vec3) -> Self {
        let real: Quat = rotation.normalize();
        let t_quat: Quat = Quat::from_xyzw(
            translation.get_x(),
            translation.get_y(),
            translation.get_z(),
            0.0,
        );
        let prod: Quat = t_quat.mul_quat(real);
        let dual: Quat = Quat::from_xyzw(
            prod.get_x() * 0.5,
            prod.get_y() * 0.5,
            prod.get_z() * 0.5,
            prod.get_w() * 0.5,
        );
        Self { real, dual }
    }

    /// Normalizes this dual quaternion so `|real| == 1` and `real · dual == 0`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Input dual quaternion.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized unit dual quaternion.
    #[must_use]
    pub fn normalize(self) -> Self {
        let r: Quat = self.get_real();
        let d: Quat = self.get_dual();
        let norm_sq: f32 = r.dot(r);
        if norm_sq <= 1e-12 {
            return Self::identity();
        }
        let inv_norm: f32 = 1.0 / norm_sq.sqrt();
        let real_unit: Quat = Quat::from_xyzw(
            r.get_x() * inv_norm,
            r.get_y() * inv_norm,
            r.get_z() * inv_norm,
            r.get_w() * inv_norm,
        );
        let dual_scaled: Quat = Quat::from_xyzw(
            d.get_x() * inv_norm,
            d.get_y() * inv_norm,
            d.get_z() * inv_norm,
            d.get_w() * inv_norm,
        );
        let proj: f32 = real_unit.dot(dual_scaled);
        let dual_ortho: Quat = Quat::from_xyzw(
            dual_scaled.get_x() - real_unit.get_x() * proj,
            dual_scaled.get_y() - real_unit.get_y() * proj,
            dual_scaled.get_z() - real_unit.get_z() * proj,
            dual_scaled.get_w() - real_unit.get_w() * proj,
        );
        Self {
            real: real_unit,
            dual: dual_ortho,
        }
    }

    /// Extracts the rigid translation vector `2 * dual * conjugate(real)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Unit dual quaternion reference.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Extracted translation vector.
    #[must_use]
    pub fn translation(&self) -> Vec3 {
        let prod: Quat = self.get_dual().mul_quat(self.get_real().conjugate());
        Vec3::new(prod.get_x() * 2.0, prod.get_y() * 2.0, prod.get_z() * 2.0)
    }

    /// Blends up to arbitrary weighted dual quaternions with shortest-hemisphere sign alignment (DLB).
    ///
    /// # Arguments
    ///
    /// - `&[Self]` - Influencing bone dual quaternions.
    /// - `&[f32]` - Corresponding skinning weights.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized blended dual quaternion.
    #[must_use]
    pub fn blend_weighted(duals: &[Self], weights: &[f32]) -> Self {
        let count: usize = duals.len().min(weights.len());
        if count == 0 {
            return Self::identity();
        }
        let mut pivot: Option<Quat> = None;
        let mut sum_rx: f32 = 0.0;
        let mut sum_ry: f32 = 0.0;
        let mut sum_rz: f32 = 0.0;
        let mut sum_rw: f32 = 0.0;
        let mut sum_dx: f32 = 0.0;
        let mut sum_dy: f32 = 0.0;
        let mut sum_dz: f32 = 0.0;
        let mut sum_dw: f32 = 0.0;
        for idx in 0..count {
            let weight: f32 = weights[idx];
            if weight.abs() <= 1e-6 {
                continue;
            }
            let r: Quat = duals[idx].get_real();
            let d: Quat = duals[idx].get_dual();
            let sign: f32 = match pivot {
                Some(ref_q) => {
                    if ref_q.dot(r) < 0.0 {
                        -1.0
                    } else {
                        1.0
                    }
                }
                None => {
                    pivot = Some(r);
                    1.0
                }
            };
            let sw: f32 = weight * sign;
            sum_rx += r.get_x() * sw;
            sum_ry += r.get_y() * sw;
            sum_rz += r.get_z() * sw;
            sum_rw += r.get_w() * sw;
            sum_dx += d.get_x() * sw;
            sum_dy += d.get_y() * sw;
            sum_dz += d.get_z() * sw;
            sum_dw += d.get_w() * sw;
        }
        Self {
            real: Quat::from_xyzw(sum_rx, sum_ry, sum_rz, sum_rw),
            dual: Quat::from_xyzw(sum_dx, sum_dy, sum_dz, sum_dw),
        }
        .normalize()
    }

    /// Transforms a 3D point by this unit dual quaternion.
    ///
    /// # Arguments
    ///
    /// - `Self` - Unit dual quaternion.
    /// - `Vec3` - Input 3D position.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Transformed 3D position.
    #[must_use]
    pub fn transform_point(self, point: Vec3) -> Vec3 {
        self.get_real().rotate_vec3(point).add(self.translation())
    }

    /// Transforms a 3D direction/normal vector by the rotational component of this dual quaternion.
    ///
    /// # Arguments
    ///
    /// - `Self` - Unit dual quaternion.
    /// - `Vec3` - Input 3D direction or normal.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Rotated 3D vector.
    #[must_use]
    pub fn transform_vector(self, vector: Vec3) -> Vec3 {
        self.get_real().rotate_vec3(vector)
    }
}

/// Extended quaternion TRS, orthographic projection, full 4x4 inversion, decomposition, and Blender basis conversions for `Mat4`.
impl Mat4 {
    /// Constructs a column-major `Mat4` directly from 16 elements.
    ///
    /// # Arguments
    ///
    /// - `[f32; 16]` - Column-major elements.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed 4x4 matrix.
    #[must_use]
    pub const fn from_cols_array(elements: [f32; 16]) -> Self {
        Self { elements }
    }

    /// Returns the matrix transpose `M^T`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source matrix.
    ///
    /// # Returns
    ///
    /// - `Self` - Transposed matrix.
    #[must_use]
    pub fn transpose(&self) -> Self {
        let e: [f32; 16] = self.get_elements();
        Self {
            elements: [
                e[0], e[4], e[8], e[12], e[1], e[5], e[9], e[13], e[2], e[6], e[10], e[14], e[3],
                e[7], e[11], e[15],
            ],
        }
    }

    /// Builds a right-handed orthographic projection matrix matching OpenGL/glTF clip depth `[-1, 1]`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Left frustum bound.
    /// - `f32` - Right frustum bound.
    /// - `f32` - Bottom frustum bound.
    /// - `f32` - Top frustum bound.
    /// - `f32` - Near clipping plane distance.
    /// - `f32` - Far clipping plane distance.
    ///
    /// # Returns
    ///
    /// - `Self` - Orthographic projection matrix.
    #[must_use]
    pub fn orthographic(left: f32, right: f32, bottom: f32, top: f32, near: f32, far: f32) -> Self {
        let rl: f32 = (right - left).max(1e-5);
        let tb: f32 = (top - bottom).max(1e-5);
        let fn_span: f32 = (far - near).max(1e-5);
        Self {
            elements: [
                2.0 / rl,
                0.0,
                0.0,
                0.0,
                0.0,
                2.0 / tb,
                0.0,
                0.0,
                0.0,
                0.0,
                -2.0 / fn_span,
                0.0,
                -(right + left) / rl,
                -(top + bottom) / tb,
                -(far + near) / fn_span,
                1.0,
            ],
        }
    }

    /// Builds a symmetric glTF 2.0 orthographic projection matrix from half-extents `(xmag, ymag)` and `(near, far)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Horizontal magnification half-width.
    /// - `f32` - Vertical magnification half-height.
    /// - `f32` - Near clipping distance.
    /// - `f32` - Far clipping distance.
    ///
    /// # Returns
    ///
    /// - `Self` - Symmetric orthographic projection matrix.
    #[must_use]
    pub fn orthographic_mag(xmag: f32, ymag: f32, near: f32, far: f32) -> Self {
        let xm: f32 = xmag.abs().max(1e-4);
        let ym: f32 = ymag.abs().max(1e-4);
        Self::orthographic(-xm, xm, -ym, ym, near, far)
    }

    /// Composes a column-major TRS model matrix `T * R(quat) * S`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Translation vector.
    /// - `Quat` - Unit rotation quaternion.
    /// - `Vec3` - Non-uniform scale vector.
    ///
    /// # Returns
    ///
    /// - `Self` - Composed 4x4 transformation matrix.
    #[must_use]
    pub fn from_trs_quat(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        let rot_elems: [f32; 16] = rotation.to_mat4().get_elements();
        let sx: f32 = scale.get_x();
        let sy: f32 = scale.get_y();
        let sz: f32 = scale.get_z();
        Self {
            elements: [
                rot_elems[0] * sx,
                rot_elems[1] * sx,
                rot_elems[2] * sx,
                0.0,
                rot_elems[4] * sy,
                rot_elems[5] * sy,
                rot_elems[6] * sy,
                0.0,
                rot_elems[8] * sz,
                rot_elems[9] * sz,
                rot_elems[10] * sz,
                0.0,
                translation.get_x(),
                translation.get_y(),
                translation.get_z(),
                1.0,
            ],
        }
    }

    /// Decomposes an affine 4x4 transformation matrix into `(translation, rotation, scale)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Affine 4x4 matrix reference.
    ///
    /// # Returns
    ///
    /// - `(Vec3, Quat, Vec3)` - Extracted translation, unit rotation quaternion, and signed scale.
    #[must_use]
    pub fn decompose_trs(&self) -> (Vec3, Quat, Vec3) {
        let e: [f32; 16] = self.get_elements();
        let translation: Vec3 = Vec3::new(e[12], e[13], e[14]);
        let col0: Vec3 = Vec3::new(e[0], e[1], e[2]);
        let col1: Vec3 = Vec3::new(e[4], e[5], e[6]);
        let col2: Vec3 = Vec3::new(e[8], e[9], e[10]);
        let mut sx: f32 = col0.length();
        let sy: f32 = col1.length();
        let sz: f32 = col2.length();
        let det3: f32 = col0.dot(col1.cross(col2));
        if det3 < 0.0 {
            sx = -sx;
        }
        let r0: Vec3 = if sx.abs() > 1e-6 {
            col0.scale(1.0 / sx)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let r1: Vec3 = if sy.abs() > 1e-6 {
            col1.scale(1.0 / sy)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let r2: Vec3 = if sz.abs() > 1e-6 {
            col2.scale(1.0 / sz)
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        let rotation: Quat = Quat::from_mat3(r0, r1, r2);
        (translation, rotation, Vec3::new(sx, sy, sz))
    }

    /// Computes the exact general 4x4 matrix inverse via cofactor expansion, returning `None` if singular.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Matrix to invert.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Exact inverse matrix, or `None` when determinant is near zero.
    #[must_use]
    pub fn inverse(&self) -> Option<Self> {
        let m: [f32; 16] = self.get_elements();
        let s0: f32 = m[0] * m[5] - m[4] * m[1];
        let s1: f32 = m[0] * m[6] - m[4] * m[2];
        let s2: f32 = m[0] * m[7] - m[4] * m[3];
        let s3: f32 = m[1] * m[6] - m[5] * m[2];
        let s4: f32 = m[1] * m[7] - m[5] * m[3];
        let s5: f32 = m[2] * m[7] - m[6] * m[3];
        let c5: f32 = m[10] * m[15] - m[14] * m[11];
        let c4: f32 = m[9] * m[15] - m[13] * m[11];
        let c3: f32 = m[9] * m[14] - m[13] * m[10];
        let c2: f32 = m[8] * m[15] - m[12] * m[11];
        let c1: f32 = m[8] * m[14] - m[12] * m[10];
        let c0: f32 = m[8] * m[13] - m[12] * m[9];
        let det: f32 = s0 * c5 - s1 * c4 + s2 * c3 + s3 * c2 - s4 * c1 + s5 * c0;
        if det.abs() < 1e-12 {
            return None;
        }
        let inv_det: f32 = 1.0 / det;
        Some(Self {
            elements: [
                (m[5] * c5 - m[6] * c4 + m[7] * c3) * inv_det,
                (-m[1] * c5 + m[2] * c4 - m[3] * c3) * inv_det,
                (m[13] * s5 - m[14] * s4 + m[15] * s3) * inv_det,
                (-m[9] * s5 + m[10] * s4 - m[11] * s3) * inv_det,
                (-m[4] * c5 + m[6] * c2 - m[7] * c1) * inv_det,
                (m[0] * c5 - m[2] * c2 + m[3] * c1) * inv_det,
                (-m[12] * s5 + m[14] * s2 - m[15] * s1) * inv_det,
                (m[8] * s5 - m[10] * s2 + m[11] * s1) * inv_det,
                (m[4] * c4 - m[5] * c2 + m[7] * c0) * inv_det,
                (-m[0] * c4 + m[1] * c2 - m[3] * c0) * inv_det,
                (m[12] * s4 - m[13] * s2 + m[15] * s0) * inv_det,
                (-m[8] * s4 + m[9] * s2 - m[11] * s0) * inv_det,
                (-m[4] * c3 + m[5] * c1 - m[6] * c0) * inv_det,
                (m[0] * c3 - m[1] * c1 + m[2] * c0) * inv_det,
                (-m[12] * s3 + m[13] * s1 - m[14] * s0) * inv_det,
                (m[8] * s3 - m[9] * s1 + m[10] * s0) * inv_det,
            ],
        })
    }

    /// Computes the exact cofactor-transpose 3x3 normal matrix `[col0, col1, col2]` valid under non-uniform scale, shear, and reflections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source model matrix.
    ///
    /// # Returns
    ///
    /// - `[Vec3; 3]` - Column vectors transforming local normals into world space.
    #[must_use]
    pub fn normal_matrix_3x3(&self) -> [Vec3; 3] {
        let e: [f32; 16] = self.get_elements();
        let c0: Vec3 = Vec3::new(e[0], e[1], e[2]);
        let c1: Vec3 = Vec3::new(e[4], e[5], e[6]);
        let c2: Vec3 = Vec3::new(e[8], e[9], e[10]);
        let n0: Vec3 = c1.cross(c2);
        let n1: Vec3 = c2.cross(c0);
        let n2: Vec3 = c0.cross(c1);
        let det: f32 = c0.dot(n0);
        if det.abs() > 1e-10 {
            let inv_det: f32 = 1.0 / det;
            [n0.scale(inv_det), n1.scale(inv_det), n2.scale(inv_det)]
        } else {
            [
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ]
        }
    }

    /// Returns the orthogonal change-of-basis matrix mapping Blender Z-up coordinates to Engine/glTF Y-up coordinates.
    ///
    /// # Returns
    ///
    /// - `Self` - Basis conversion matrix `(x, y, z) -> (x, z, -y)`.
    #[must_use]
    pub const fn blender_z_up_to_y_up() -> Self {
        Self {
            elements: [
                1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Returns the inverse basis matrix mapping Engine/glTF Y-up coordinates back to Blender Z-up coordinates.
    ///
    /// # Returns
    ///
    /// - `Self` - Basis conversion matrix `(x, y, z) -> (x, -z, y)`.
    #[must_use]
    pub const fn y_up_to_blender_z_up() -> Self {
        Self {
            elements: [
                1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    /// Reconstructs the exact world-space unit sky ray corresponding to top-left screen UV `(uv_x, uv_y)` from a combined perspective `view_proj` matrix using the cofactor inverse of rows `(0, 1, 3)`.
    ///
    /// Matches all hardware GPU 3D sky shaders (`Metal MSL`, `WebGL2 GLSL`, `Android/Linux GLES3`, `Windows D3D11 HLSL`) bit-for-bit so the sky dome, clouds, and sun stay locked in world space across arbitrary camera yaw, pitch, roll, FOV, and aspect ratio.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Combined perspective `projection * view` matrix.
    /// - `f32` - Normalized horizontal screen UV in `[0.0, 1.0]` (`0.0` = left, `1.0` = right).
    /// - `f32` - Normalized vertical screen UV in `[0.0, 1.0]` (`0.0` = top, `1.0` = bottom).
    ///
    /// # Returns
    ///
    /// - `Vec3` - Unit world-space view ray whose clip projection equals `(uv_x * 2 - 1, 1 - uv_y * 2)`.
    #[must_use]
    pub fn unproject_sky_ray(&self, uv_x: f32, uv_y: f32) -> Vec3 {
        let e: [f32; 16] = self.get_elements();
        let ndc_x: f32 = uv_x * 2.0 - 1.0;
        let ndc_y: f32 = 1.0 - uv_y * 2.0;
        let r0: Vec3 = Vec3::new(e[0], e[4], e[8]);
        let r1: Vec3 = Vec3::new(e[1], e[5], e[9]);
        let r3: Vec3 = Vec3::new(e[3], e[7], e[11]);
        let c0: Vec3 = r1.cross(r3);
        let c1: Vec3 = r3.cross(r0);
        let c2: Vec3 = r0.cross(r1);
        let det: f32 = r0.dot(c0);
        let sgn: f32 = if det < 0.0 { -1.0 } else { 1.0 };
        c0.scale(ndc_x)
            .add(c1.scale(ndc_y))
            .add(c2)
            .scale(sgn)
            .normalize()
    }

    /// Projects an infinite world-space direction (such as a fixed directional sun vector) into top-left screen UV `(uv_x, uv_y)` when it lies in front of the camera (`clip_w > 0`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Combined perspective `projection * view` matrix.
    /// - `Vec3` - World-space direction vector at infinity (`w = 0`).
    ///
    /// # Returns
    ///
    /// - `Option<(f32, f32)>` - Projected screen UV `(uv_x, uv_y)` when in front of the camera, or `None` when behind or on the camera plane.
    #[must_use]
    pub fn project_direction_uv(&self, world_dir: Vec3) -> Option<(f32, f32)> {
        let e: [f32; 16] = self.get_elements();
        let dx: f32 = world_dir.get_x();
        let dy: f32 = world_dir.get_y();
        let dz: f32 = world_dir.get_z();
        let clip_x: f32 = e[0] * dx + e[4] * dy + e[8] * dz;
        let clip_y: f32 = e[1] * dx + e[5] * dy + e[9] * dz;
        let clip_w: f32 = e[3] * dx + e[7] * dy + e[11] * dz;
        if clip_w <= 1.0e-5 {
            return None;
        }
        let ndc_x: f32 = clip_x / clip_w;
        let ndc_y: f32 = clip_y / clip_w;
        Some((ndc_x * 0.5 + 0.5, 0.5 - ndc_y * 0.5))
    }
}
