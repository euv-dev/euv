use super::*;

/// Default empty `TsrUpscaler` with identity previous view-projection matrix.
impl Default for TsrUpscaler {
    /// Creates an empty `TsrUpscaler` ready to accumulate temporal history on the first frame.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized TSR upscaler.
    fn default() -> Self {
        Self {
            history_width: 0,
            history_height: 0,
            has_history: false,
            prev_view_projection: Mat4::identity(),
            accumulated_frames: 0,
            history_rgba: Vec::new(),
            next_history_rgba: Vec::new(),
            history_inv_w: Vec::new(),
            next_inv_w: Vec::new(),
        }
    }
}

/// Color-space helpers and analytical motion-vector temporal reconstruction for `TsrUpscaler`.
impl TsrUpscaler {
    /// Invalidates accumulated temporal history cleanly on camera cuts, teleports, or resolution changes.
    pub fn invalidate_history(&mut self) {
        self.set_has_history(false);
        self.set_accumulated_frames(0);
    }

    /// Multiplies a 3D direction vector (`w = 0`) by a column-major 4x4 projection matrix.
    ///
    /// # Arguments
    ///
    /// - `&Mat4` - Column-major view-projection matrix.
    /// - `Vec3` - 3D direction vector.
    ///
    /// # Returns
    ///
    /// - `[f32; 4]` - Homogeneous directional clip coordinates `(x, y, z, w)`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn mul_dir4(mat: &Mat4, dir: Vec3) -> [f32; 4] {
        let elems: [f32; 16] = mat.get_elements();
        let dx: f32 = dir.get_x();
        let dy: f32 = dir.get_y();
        let dz: f32 = dir.get_z();
        [
            dx * elems[0] + (dy * elems[4] + (dz * elems[8])),
            dx * elems[1] + (dy * elems[5] + (dz * elems[9])),
            dx * elems[2] + (dy * elems[6] + (dz * elems[10])),
            dx * elems[3] + (dy * elems[7] + (dz * elems[11])),
        ]
    }

    /// Folds output viewport pixel scaling directly into a homogeneous clip vector `(cx, cy, _, cw) -> [sx_num, sy_num, cw]`.
    ///
    /// # Arguments
    ///
    /// - `[f32; 4]` - Homogeneous clip vector.
    /// - `f32` - Half output width `dst_w * 0.5`.
    /// - `f32` - Half output height `dst_h * 0.5`.
    ///
    /// # Returns
    ///
    /// - `[f32; 3]` - Screen-folded `[sx_numerator, sy_numerator, cw]` basis vector.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn fold_screen_basis(clip: [f32; 4], half_dw: f32, half_dh: f32) -> [f32; 3] {
        let cx: f32 = clip[0];
        let cy: f32 = clip[1];
        let cw: f32 = clip[3];
        [
            cx * half_dw + (cw * (half_dw - 0.5)),
            (-cy) * half_dh + (cw * (half_dh - 0.5)),
            cw,
        ]
    }

    /// Packs RGB channels of an RGBA8 pixel into 16-bit SWAR lanes `0x0000_00BB_00GG_00RR`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 buffer.
    /// - `usize` - Byte offset of the pixel (`idx * 4`).
    ///
    /// # Returns
    ///
    /// - `u64` - Lane-packed 16-bit RGB word.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn load_swar_rgb(rgba: &[u8], byte_off: usize) -> u64 {
        let px: u32 =
            u32::from_le_bytes([rgba[byte_off], rgba[byte_off + 1], rgba[byte_off + 2], 0]);
        ((px & 0xFF) as u64)
            | ((((px >> 8) & 0xFF) as u64) << 16)
            | ((((px >> 16) & 0xFF) as u64) << 32)
    }

    /// Loads one RGBA8 pixel via an unchecked raw pointer and packs RGB into 16-bit SWAR lanes.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Base pointer of the RGBA8 buffer.
    /// - `usize` - Byte offset of the pixel (`idx * 4`, must satisfy `byte_off + 4 <= buf_len`).
    ///
    /// # Returns
    ///
    /// - `u64` - Lane-packed 16-bit RGB word.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn load_swar_rgb_ptr(base: *const u8, byte_off: usize) -> u64 {
        // SAFETY: Caller guarantees `byte_off + 4 <= buf_len`.
        let px: u32 = unsafe { base.add(byte_off).cast::<u32>().read_unaligned() }.to_le();
        ((px & 0xFF) as u64)
            | ((((px >> 8) & 0xFF) as u64) << 16)
            | ((((px >> 16) & 0xFF) as u64) << 32)
    }

    /// Samples an RGBA8 image bilinearly via 64-bit SWAR fixed-point arithmetic using unchecked pointers.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Base pointer of the RGBA8 buffer.
    /// - `(usize, usize, u64)` - Precomputed `(row_y0_bytes, row_y1_bytes, wy_256)` row offsets and vertical weight.
    /// - `(usize, usize, u64)` - `(x0_bytes, x1_bytes, wx_256)` horizontal byte offsets and weight.
    ///
    /// # Returns
    ///
    /// - `(u32, u32, u32)` - Bilinearly filtered `(r, g, b)` channels in `0..=255`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn sample_swar_rows_ptr(
        base: *const u8,
        row_info: (usize, usize, u64),
        col_info: (usize, usize, u64),
    ) -> (u32, u32, u32) {
        let (row0, row1, wy): (usize, usize, u64) = row_info;
        let (x0_b, x1_b, wx): (usize, usize, u64) = col_info;
        let inv_wx: u64 = 256 - wx;
        let inv_wy: u64 = 256 - wy;
        // SAFETY: Caller guarantees both rows and column offsets + 4 bytes lie within the buffer.
        let (c00, c10, c01, c11): (u64, u64, u64, u64) = unsafe {
            (
                Self::load_swar_rgb_ptr(base, row0 + x0_b),
                Self::load_swar_rgb_ptr(base, row0 + x1_b),
                Self::load_swar_rgb_ptr(base, row1 + x0_b),
                Self::load_swar_rgb_ptr(base, row1 + x1_b),
            )
        };
        let top: u64 = ((c00 * inv_wx + c10 * wx + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        let bot: u64 = ((c01 * inv_wx + c11 * wx + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        let blended: u64 = ((top * inv_wy + bot * wy + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        (
            (blended & 0xFF) as u32,
            ((blended >> 16) & 0xFF) as u32,
            ((blended >> 32) & 0xFF) as u32,
        )
    }

    /// Samples an RGBA8 image bilinearly via 64-bit SWAR fixed-point arithmetic using precomputed row offsets.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 buffer.
    /// - `(usize, usize, u64)` - Precomputed `(row_y0_bytes, row_y1_bytes, wy_256)` row offsets and vertical weight.
    /// - `(usize, usize, u64)` - `(x0_bytes, x1_bytes, wx_256)` horizontal byte offsets and weight.
    ///
    /// # Returns
    ///
    /// - `(u32, u32, u32)` - Bilinearly filtered `(r, g, b)` channels in `0..=255`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn sample_swar_rows(
        rgba: &[u8],
        row_info: (usize, usize, u64),
        col_info: (usize, usize, u64),
    ) -> (u32, u32, u32) {
        let (row0, row1, wy): (usize, usize, u64) = row_info;
        let (x0_b, x1_b, wx): (usize, usize, u64) = col_info;
        let max_off: usize = row0.max(row1) + x0_b.max(x1_b);
        if max_off + 4 <= rgba.len() {
            // SAFETY: Bounds check above verifies all 4 pixel loads stay within `rgba`.
            return unsafe { Self::sample_swar_rows_ptr(rgba.as_ptr(), row_info, col_info) };
        }
        let inv_wx: u64 = 256 - wx;
        let inv_wy: u64 = 256 - wy;
        let c00: u64 = Self::load_swar_rgb(rgba, row0 + x0_b);
        let c10: u64 = Self::load_swar_rgb(rgba, row0 + x1_b);
        let c01: u64 = Self::load_swar_rgb(rgba, row1 + x0_b);
        let c11: u64 = Self::load_swar_rgb(rgba, row1 + x1_b);
        let top: u64 = ((c00 * inv_wx + c10 * wx + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        let bot: u64 = ((c01 * inv_wx + c11 * wx + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        let blended: u64 = ((top * inv_wy + bot * wy + 0x0000_0080_0080_0080_u64) >> 8)
            & 0x0000_00FF_00FF_00FF_u64;
        (
            (blended & 0xFF) as u32,
            ((blended >> 16) & 0xFF) as u32,
            ((blended >> 32) & 0xFF) as u32,
        )
    }

    /// Blends two 16-byte RGBA quads with fixed-point `w` in `1..=255` using rounded `(a*(256-w)+b*w+128)>>8`.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::uint8x16_t` - First 4-pixel RGBA quad.
    /// - `core::arch::aarch64::uint8x16_t` - Second 4-pixel RGBA quad.
    /// - `u8` - Blend weight in `1..=255`.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::uint8x16_t` - Fixed-point linearly interpolated 4-pixel RGBA quad.
    #[cfg(target_arch = "aarch64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn neon_lerp_u8x16(
        quad_a: core::arch::aarch64::uint8x16_t,
        quad_b: core::arch::aarch64::uint8x16_t,
        weight: u8,
    ) -> core::arch::aarch64::uint8x16_t {
        // SAFETY: NEON is mandatory on `aarch64` and operates purely on value registers.
        unsafe {
            let w_v: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vdup_n_u8(weight);
            let inv_v: core::arch::aarch64::uint8x8_t =
                core::arch::aarch64::vdup_n_u8(255_u8.wrapping_sub(weight).wrapping_add(1));
            let lo_a: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vget_low_u8(quad_a);
            let hi_a: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vget_high_u8(quad_a);
            let lo_b: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vget_low_u8(quad_b);
            let hi_b: core::arch::aarch64::uint8x8_t = core::arch::aarch64::vget_high_u8(quad_b);
            let sum_lo: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vmlal_u8(
                core::arch::aarch64::vmull_u8(lo_a, inv_v),
                lo_b,
                w_v,
            );
            let sum_hi: core::arch::aarch64::uint16x8_t = core::arch::aarch64::vmlal_u8(
                core::arch::aarch64::vmull_u8(hi_a, inv_v),
                hi_b,
                w_v,
            );
            let res_lo: core::arch::aarch64::uint8x8_t =
                core::arch::aarch64::vrshrn_n_u16::<8>(sum_lo);
            let res_hi: core::arch::aarch64::uint8x8_t =
                core::arch::aarch64::vrshrn_n_u16::<8>(sum_hi);
            core::arch::aarch64::vcombine_u8(res_lo, res_hi)
        }
    }

    /// Computes exact `(sum + 2) / 5` for 8 `u16` lanes in `0..=1275` via `(sum + 2) * 52429 >> 18`.
    ///
    /// # Arguments
    ///
    /// - `core::arch::aarch64::uint16x8_t` - Sum of 5 `u8` pixels per lane (`0..=1275`).
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::int16x8_t` - Rounded integer average per lane in `0..=255`.
    #[cfg(target_arch = "aarch64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn neon_div5_round_u16x8(
        sum_v: core::arch::aarch64::uint16x8_t,
    ) -> core::arch::aarch64::int16x8_t {
        // SAFETY: NEON is mandatory on `aarch64` and `sum + 2 <= 1277` never overflows `u32`.
        unsafe {
            let plus2: core::arch::aarch64::uint16x8_t =
                core::arch::aarch64::vaddq_u16(sum_v, core::arch::aarch64::vdupq_n_u16(2));
            let mul_c: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vdupq_n_u32(52_429);
            let lo32: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_low_u16(plus2));
            let hi32: core::arch::aarch64::uint32x4_t =
                core::arch::aarch64::vmovl_u16(core::arch::aarch64::vget_high_u16(plus2));
            let q_lo: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vshrn_n_u32::<16>(
                core::arch::aarch64::vshrq_n_u32::<2>(core::arch::aarch64::vmulq_u32(lo32, mul_c)),
            );
            let q_hi: core::arch::aarch64::uint16x4_t = core::arch::aarch64::vshrn_n_u32::<16>(
                core::arch::aarch64::vshrq_n_u32::<2>(core::arch::aarch64::vmulq_u32(hi32, mul_c)),
            );
            core::arch::aarch64::vreinterpretq_s16_u16(core::arch::aarch64::vcombine_u16(
                q_lo, q_hi,
            ))
        }
    }

    /// Samples 4 consecutive interior RGBA pixels on a 1:1 row with constant fixed-point bilinear weights.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Base pointer to source RGBA8 image.
    /// - `(usize, usize, u64)` - `(src_row0_bytes, src_row1_bytes, wy_256)`.
    /// - `(usize, u64)` - `(x0_bytes, wx_256)` where `x0_bytes + 20 <= row_bytes`.
    ///
    /// # Returns
    ///
    /// - `core::arch::aarch64::uint8x16_t` - Four bilinearly sampled RGBA8 pixels.
    #[cfg(target_arch = "aarch64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn neon_sample_quad_1to1(
        src_ptr: *const u8,
        row_info: (usize, usize, u64),
        col_info: (usize, u64),
    ) -> core::arch::aarch64::uint8x16_t {
        let (row0, row1, wy): (usize, usize, u64) = row_info;
        let (x0_b, wx): (usize, u64) = col_info;
        // SAFETY: Caller guarantees `row0/row1 + x0_b + 20 <= src_rgba.len()`.
        unsafe {
            let p00: core::arch::aarch64::uint8x16_t =
                core::arch::aarch64::vld1q_u8(src_ptr.add(row0 + x0_b));
            if wx == 0 && wy == 0 {
                return p00;
            }
            let top: core::arch::aarch64::uint8x16_t = if wx == 0 {
                p00
            } else {
                let p10: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(src_ptr.add(row0 + x0_b + 4));
                Self::neon_lerp_u8x16(p00, p10, wx as u8)
            };
            if wy == 0 {
                return top;
            }
            let p01: core::arch::aarch64::uint8x16_t =
                core::arch::aarch64::vld1q_u8(src_ptr.add(row1 + x0_b));
            let bot: core::arch::aarch64::uint8x16_t = if wx == 0 {
                p01
            } else {
                let p11: core::arch::aarch64::uint8x16_t =
                    core::arch::aarch64::vld1q_u8(src_ptr.add(row1 + x0_b + 4));
                Self::neon_lerp_u8x16(p01, p11, wx as u8)
            };
            Self::neon_lerp_u8x16(top, bot, wy as u8)
        }
    }

    /// Blends two 4-pixel RGBA quads with fixed-point weight `weight / 256` using baseline `x86_64` SSE2.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128i` - First 4-pixel RGBA quad.
    /// - `core::arch::x86_64::__m128i` - Second 4-pixel RGBA quad.
    /// - `u8` - Blend weight in `0..=255`.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128i` - Fixed-point linearly interpolated 4-pixel RGBA quad.
    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn sse2_lerp_u8x16(
        quad_a: core::arch::x86_64::__m128i,
        quad_b: core::arch::x86_64::__m128i,
        weight: u8,
    ) -> core::arch::x86_64::__m128i {
        // SAFETY: SSE2 is mandatory on `x86_64` and operates purely on value registers.
        unsafe {
            let zero: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_setzero_si128();
            let w_v: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_set1_epi16(weight as i16);
            let inv_v: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_set1_epi16(256 - (weight as i16));
            let rnd: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_set1_epi16(128);
            let lo_a: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_unpacklo_epi8(quad_a, zero);
            let hi_a: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_unpackhi_epi8(quad_a, zero);
            let lo_b: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_unpacklo_epi8(quad_b, zero);
            let hi_b: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_unpackhi_epi8(quad_b, zero);
            let sum_lo: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
                core::arch::x86_64::_mm_add_epi16(
                    core::arch::x86_64::_mm_mullo_epi16(lo_a, inv_v),
                    core::arch::x86_64::_mm_mullo_epi16(lo_b, w_v),
                ),
                rnd,
            );
            let sum_hi: core::arch::x86_64::__m128i = core::arch::x86_64::_mm_add_epi16(
                core::arch::x86_64::_mm_add_epi16(
                    core::arch::x86_64::_mm_mullo_epi16(hi_a, inv_v),
                    core::arch::x86_64::_mm_mullo_epi16(hi_b, w_v),
                ),
                rnd,
            );
            core::arch::x86_64::_mm_packus_epi16(
                core::arch::x86_64::_mm_srli_epi16::<8>(sum_lo),
                core::arch::x86_64::_mm_srli_epi16::<8>(sum_hi),
            )
        }
    }

    /// Computes exact `(sum + 2) / 5` for 8 `u16` lanes in `0..=1275` via SSE2 unsigned high multiply `((sum + 2) * 13108) >> 16`.
    ///
    /// # Arguments
    ///
    /// - `core::arch::x86_64::__m128i` - Sum of 5 `u8` pixels per lane (`0..=1275`).
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128i` - Rounded integer average per lane in `0..=255`.
    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn sse2_div5_round_u16x8(
        sum_v: core::arch::x86_64::__m128i,
    ) -> core::arch::x86_64::__m128i {
        // SAFETY: SSE2 is mandatory on `x86_64` and `((x) * 13108) >> 16 == x / 5` for all `0 <= x <= 1277`.
        unsafe {
            let plus2: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_add_epi16(sum_v, core::arch::x86_64::_mm_set1_epi16(2));
            core::arch::x86_64::_mm_mulhi_epu16(plus2, core::arch::x86_64::_mm_set1_epi16(13_108))
        }
    }

    /// Samples 4 consecutive interior RGBA pixels on a 1:1 row with constant fixed-point bilinear weights using baseline `x86_64` SSE2.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Base pointer to source RGBA8 image.
    /// - `(usize, usize, u64)` - `(src_row0_bytes, src_row1_bytes, wy_256)`.
    /// - `(usize, u64)` - `(x0_bytes, wx_256)` where `x0_bytes + 20 <= row_bytes`.
    ///
    /// # Returns
    ///
    /// - `core::arch::x86_64::__m128i` - Four bilinearly sampled RGBA8 pixels.
    #[cfg(target_arch = "x86_64")]
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    unsafe fn sse2_sample_quad_1to1(
        src_ptr: *const u8,
        row_info: (usize, usize, u64),
        col_info: (usize, u64),
    ) -> core::arch::x86_64::__m128i {
        let (row0, row1, wy): (usize, usize, u64) = row_info;
        let (x0_b, wx): (usize, u64) = col_info;
        // SAFETY: Caller guarantees `row0/row1 + x0_b + 20 <= src_rgba.len()`.
        unsafe {
            let p00: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_loadu_si128(src_ptr.add(row0 + x0_b).cast());
            if wx == 0 && wy == 0 {
                return p00;
            }
            let p10: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_loadu_si128(src_ptr.add(row0 + x0_b + 4).cast());
            let top: core::arch::x86_64::__m128i = Self::sse2_lerp_u8x16(p00, p10, wx as u8);
            let p01: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_loadu_si128(src_ptr.add(row1 + x0_b).cast());
            let p11: core::arch::x86_64::__m128i =
                core::arch::x86_64::_mm_loadu_si128(src_ptr.add(row1 + x0_b + 4).cast());
            let bot: core::arch::x86_64::__m128i = Self::sse2_lerp_u8x16(p01, p11, wx as u8);
            Self::sse2_lerp_u8x16(top, bot, wy as u8)
        }
    }

    /// Samples an RGBA8 image bilinearly at fractional pixel coordinates `(fx, fy)` via 64-bit SWAR fixed-point arithmetic.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 pixel buffer.
    /// - `(usize, usize)` - Image `(width, height)` in pixels.
    /// - `(f32, f32)` - Fractional `(fx, fy)` coordinates.
    ///
    /// # Returns
    ///
    /// - `(u32, u32, u32)` - Bilinearly filtered `(r, g, b)` channels in `0..=255`.
    #[cfg_attr(not(target_arch = "wasm32"), inline)]
    #[must_use]
    fn sample_rgba_bilinear_swar(
        rgba: &[u8],
        dims: (usize, usize),
        coords: (f32, f32),
    ) -> (u32, u32, u32) {
        let (width, height): (usize, usize) = dims;
        let (fx, fy): (f32, f32) = coords;
        let max_x: usize = width.saturating_sub(1);
        let max_y: usize = height.saturating_sub(1);
        let cx: f32 = fx.clamp(0.0, max_x as f32);
        let cy: f32 = fy.clamp(0.0, max_y as f32);
        let x0: usize = cx as usize;
        let y0: usize = cy as usize;
        let x1: usize = (x0 + 1).min(max_x);
        let y1: usize = (y0 + 1).min(max_y);
        let wx: u64 = ((cx - (x0 as f32)) * 256.0) as u64;
        let wy: u64 = ((cy - (y0 as f32)) * 256.0) as u64;
        let row_bytes: usize = width * 4;
        Self::sample_swar_rows(
            rgba,
            (y0 * row_bytes, y1 * row_bytes, wy),
            (x0 * 4, x1 * 4, wx),
        )
    }

    /// Reconstructs a full-resolution temporally super-resolved RGBA8 frame from a sub-native render and reverse-Z depth buffer.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Sub-native rendered RGBA8 frame (`src_width * src_height * 4`).
    /// - `&[f32]` - Sub-native reverse-Z `1/w` depth buffer (`src_width * src_height`).
    /// - `&TsrFrameParams` - Per-frame camera basis, projection, jitter, and sharpening configuration.
    /// - `&mut Vec<u8>` - Destination full-resolution RGBA8 output buffer populated in-place without redundant allocations.
    pub fn upscale_rgba(
        &mut self,
        src_rgba: &[u8],
        src_depth: &[f32],
        params: &TsrFrameParams,
        out_rgba: &mut Vec<u8>,
    ) {
        let src_w: usize = params.get_src_width().clamp(1, 16_384);
        let src_h: usize = params.get_src_height().clamp(1, 16_384);
        let dst_w: usize = params.get_dst_width().clamp(1, 16_384);
        let dst_h: usize = params.get_dst_height().clamp(1, 16_384);
        let Some(src_pixels) = src_w.checked_mul(src_h) else {
            out_rgba.clear();
            return;
        };
        let Some(dst_pixels) = dst_w.checked_mul(dst_h) else {
            out_rgba.clear();
            return;
        };
        let Some(src_bytes) = src_pixels.checked_mul(4) else {
            out_rgba.clear();
            return;
        };
        let Some(dst_bytes) = dst_pixels.checked_mul(4) else {
            out_rgba.clear();
            return;
        };
        if dst_pixels > 67_108_864 || src_rgba.len() < src_bytes || src_depth.len() < src_pixels {
            out_rgba.clear();
            return;
        }
        if self.get_history_width() != dst_w || self.get_history_height() != dst_h {
            self.set_history_width(dst_w);
            self.set_history_height(dst_h);
            self.set_has_history(false);
            self.set_accumulated_frames(0);
            let Self {
                history_rgba,
                next_history_rgba,
                history_inv_w,
                next_inv_w,
                ..
            } = self;
            history_rgba.resize(dst_bytes, 0);
            next_history_rgba.resize(dst_bytes, 0);
            history_inv_w.resize(dst_pixels, 0.0);
            next_inv_w.resize(dst_pixels, 0.0);
        }
        out_rgba.clear();
        if out_rgba.capacity() < dst_bytes {
            out_rgba.reserve_exact(dst_bytes);
        }
        let has_hist: bool = self.get_has_history();
        let prev_vp: Mat4 = self.get_prev_view_projection();
        let inv_dst_w: f32 = 1.0 / (dst_w as f32);
        let inv_dst_h: f32 = 1.0 / (dst_h as f32);
        let scale_x: f32 = (src_w as f32) * inv_dst_w;
        let scale_y: f32 = (src_h as f32) * inv_dst_h;
        let (raw_jit_x, raw_jit_y): (f32, f32) = params.get_jitter_offset();
        let jit_x: f32 = if raw_jit_x.is_finite() {
            raw_jit_x.clamp(-2.0, 2.0)
        } else {
            0.0
        };
        let jit_y: f32 = if raw_jit_y.is_finite() {
            raw_jit_y.clamp(-2.0, 2.0)
        } else {
            0.0
        };
        let raw_sharp: f32 = params.get_sharpness();
        let safe_sharp: f32 = if raw_sharp.is_finite() {
            raw_sharp.clamp(0.0, 0.5)
        } else {
            0.0
        };
        let sharp_i32: i32 = (safe_sharp * 256.0) as i32;
        let dst_w_f: f32 = dst_w as f32;
        let dst_h_f: f32 = dst_h as f32;
        let half_dw: f32 = dst_w_f * 0.5;
        let half_dh: f32 = dst_h_f * 0.5;
        let max_ox: f32 = dst_w_f - 0.5;
        let max_oy: f32 = dst_h_f - 0.5;
        let src_w_max: usize = src_w.saturating_sub(1);
        let src_h_max: usize = src_h.saturating_sub(1);
        let src_w_max_f: f32 = src_w_max as f32;
        let src_h_max_f: f32 = src_h_max as f32;
        let dst_w_max: usize = dst_w.saturating_sub(1);
        let dst_h_max: usize = dst_h.saturating_sub(1);
        let src_row_bytes: usize = src_w * 4;
        let cam_sc: [f32; 3] = Self::fold_screen_basis(
            prev_vp.mul_point4(params.get_camera_position()),
            half_dw,
            half_dh,
        );
        let fwd_sc: [f32; 3] = Self::fold_screen_basis(
            Self::mul_dir4(&prev_vp, params.get_camera_forward()),
            half_dw,
            half_dh,
        );
        let right_sc: [f32; 3] = Self::fold_screen_basis(
            Self::mul_dir4(&prev_vp, params.get_camera_right_scaled()),
            half_dw,
            half_dh,
        );
        let up_sc: [f32; 3] = Self::fold_screen_basis(
            Self::mul_dir4(&prev_vp, params.get_camera_up_scaled()),
            half_dw,
            half_dh,
        );
        let step_scale: f32 = 2.0 * inv_dst_w;
        let step_sc: [f32; 3] = [
            right_sc[0] * step_scale,
            right_sc[1] * step_scale,
            right_sc[2] * step_scale,
        ];
        let ndc_x0: f32 = inv_dst_w - 1.0;
        let base_hist_w: f32 = TSR_BASE_HISTORY_WEIGHT * 256.0;
        let delta_hist_w: f32 = (TSR_MOTION_HISTORY_WEIGHT - TSR_BASE_HISTORY_WEIGHT) * 256.0;
        {
            let Self {
                history_rgba,
                next_history_rgba,
                history_inv_w,
                next_inv_w,
                ..
            } = self;
            let hist_rgba_ref: &[u8] = history_rgba.as_slice();
            let hist_depth_ref: &[f32] = history_inv_w.as_slice();
            let out_base: RawAddr = RawAddr::from_mut_ptr(out_rgba.as_mut_ptr());
            let next_hist_base: RawAddr = RawAddr::from_mut_ptr(next_history_rgba.as_mut_ptr());
            let next_depth_base: RawAddr = RawAddr::from_mut_ptr(next_inv_w.as_mut_ptr());
            parallel_for_ranges(dst_h, TSR_PARALLEL_ROW_GRAIN, |y0: usize, y1: usize| {
                for dst_y in y0..y1 {
                    let row_out: usize = dst_y * dst_w;
                    let ndc_y: f32 = 1.0 - 2.0 * (((dst_y as f32) + 0.5) * inv_dst_h);
                    let mut ray_sx: f32 = fwd_sc[0] + up_sc[0] * ndc_y + right_sc[0] * ndc_x0;
                    let mut ray_sy: f32 = fwd_sc[1] + up_sc[1] * ndc_y + right_sc[1] * ndc_x0;
                    let mut ray_cw: f32 = fwd_sc[2] + up_sc[2] * ndc_y + right_sc[2] * ndc_x0;
                    let sy_f: f32 =
                        (((dst_y as f32) + 0.5) * scale_y - 0.5 - jit_y).clamp(0.0, src_h_max_f);
                    let sy0: usize = sy_f as usize;
                    let sy1: usize = (sy0 + 1).min(src_h_max);
                    let wy_src: u64 = ((sy_f - (sy0 as f32)) * 256.0) as u64;
                    let src_row0_b: usize = sy0 * src_row_bytes;
                    let src_row1_b: usize = sy1 * src_row_bytes;
                    let iy: usize = ((sy_f + 0.5) as usize).min(src_h_max);
                    let row_iy: usize = iy * src_w;
                    let row_up: usize = iy.saturating_sub(1) * src_w;
                    let row_dn: usize = (iy + 1).min(src_h_max) * src_w;
                    let mut sx_f: f32 = 0.5 * scale_x - 0.5 - jit_x;
                    let mut dst_x: usize = 0;
                    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
                    let is_1to1_row: bool = src_w == dst_w
                        && src_h == dst_h
                        && dst_w >= 8
                        && dst_h >= 3
                        && jit_x.abs() <= 0.501;
                    #[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
                    if is_1to1_row {
                        let src_ptr: *const u8 = src_rgba.as_ptr();
                        let depth_ptr: *const f32 = src_depth.as_ptr();
                        let hist_ptr: *const u8 = hist_rgba_ref.as_ptr();
                        let hist_depth_ptr: *const f32 = hist_depth_ref.as_ptr();
                        let dst_row_bytes: usize = dst_w * 4;
                        let out_row_ptr: *mut u8 =
                            out_base.as_mut_ptr::<u8>().wrapping_add(row_out * 4);
                        let next_hist_row_ptr: *mut u8 =
                            next_hist_base.as_mut_ptr::<u8>().wrapping_add(row_out * 4);
                        let next_depth_row_ptr: *mut f32 =
                            next_depth_base.as_mut_ptr::<f32>().wrapping_add(row_out);
                        let x_fast_start: usize = 2;
                        let x_fast_end: usize = dst_w.saturating_sub(6);
                        while dst_x < x_fast_start.min(dst_w) {
                            let clamped_sx: f32 = sx_f.clamp(0.0, src_w_max_f);
                            let sx0: usize = clamped_sx as usize;
                            let sx1: usize = (sx0 + 1).min(src_w_max);
                            let wx_src: u64 = ((clamped_sx - (sx0 as f32)) * 256.0) as u64;
                            let (mut out_r, mut out_g, mut out_b): (u32, u32, u32) =
                                Self::sample_swar_rows(
                                    src_rgba,
                                    (src_row0_b, src_row1_b, wy_src),
                                    (sx0 * 4, sx1 * 4, wx_src),
                                );
                            let ix: usize = ((clamped_sx + 0.5) as usize).min(src_w_max);
                            let c_idx: usize = row_iy + ix;
                            let up_idx: usize = row_up + ix;
                            let dn_idx: usize = row_dn + ix;
                            let lt_idx: usize = row_iy + ix.saturating_sub(1);
                            let rt_idx: usize = row_iy + (ix + 1).min(src_w_max);
                            let dilated_inv_w: f32 = src_depth[c_idx]
                                .max(src_depth[up_idx])
                                .max(src_depth[dn_idx])
                                .max(src_depth[lt_idx])
                                .max(src_depth[rt_idx]);
                            if dilated_inv_w > 1.0e-6 {
                                let oc: usize = c_idx * 4;
                                let ou: usize = up_idx * 4;
                                let od: usize = dn_idx * 4;
                                let ol: usize = lt_idx * 4;
                                let or: usize = rt_idx * 4;
                                let r0: u32 = src_rgba[oc] as u32;
                                let r1: u32 = src_rgba[ou] as u32;
                                let r2: u32 = src_rgba[od] as u32;
                                let r3: u32 = src_rgba[ol] as u32;
                                let r4: u32 = src_rgba[or] as u32;
                                let g0: u32 = src_rgba[oc + 1] as u32;
                                let g1: u32 = src_rgba[ou + 1] as u32;
                                let g2: u32 = src_rgba[od + 1] as u32;
                                let g3: u32 = src_rgba[ol + 1] as u32;
                                let g4: u32 = src_rgba[or + 1] as u32;
                                let b0: u32 = src_rgba[oc + 2] as u32;
                                let b1: u32 = src_rgba[ou + 2] as u32;
                                let b2: u32 = src_rgba[od + 2] as u32;
                                let b3: u32 = src_rgba[ol + 2] as u32;
                                let b4: u32 = src_rgba[or + 2] as u32;
                                let min_r: u32 = r0.min(r1).min(r2).min(r3).min(r4);
                                let max_r: u32 = r0.max(r1).max(r2).max(r3).max(r4);
                                let min_g: u32 = g0.min(g1).min(g2).min(g3).min(g4);
                                let max_g: u32 = g0.max(g1).max(g2).max(g3).max(g4);
                                let min_b: u32 = b0.min(b1).min(b2).min(b3).min(b4);
                                let max_b: u32 = b0.max(b1).max(b2).max(b3).max(b4);
                                if has_hist {
                                    let cw: f32 = cam_sc[2] * dilated_inv_w + ray_cw;
                                    if cw > 0.15 * dilated_inv_w {
                                        let inv_cw: f32 = 1.0 / cw;
                                        let prev_ox: f32 =
                                            (cam_sc[0] * dilated_inv_w + ray_sx) * inv_cw;
                                        let prev_oy: f32 =
                                            (cam_sc[1] * dilated_inv_w + ray_sy) * inv_cw;
                                        if (-0.5..=max_ox).contains(&prev_ox)
                                            && (-0.5..=max_oy).contains(&prev_oy)
                                        {
                                            let px_i: usize =
                                                ((prev_ox + 0.5).max(0.0) as usize).min(dst_w_max);
                                            let py_i: usize =
                                                ((prev_oy + 0.5).max(0.0) as usize).min(dst_h_max);
                                            let prev_stored_inv_w: f32 =
                                                hist_depth_ref[py_i * dst_w + px_i];
                                            if prev_stored_inv_w > 1.0e-6
                                                && (dilated_inv_w - prev_stored_inv_w).abs()
                                                    <= dilated_inv_w.max(prev_stored_inv_w)
                                                        * TSR_DISOCCLUSION_REL_DEPTH
                                            {
                                                let (hr, hg, hb): (u32, u32, u32) =
                                                    Self::sample_rgba_bilinear_swar(
                                                        hist_rgba_ref,
                                                        (dst_w, dst_h),
                                                        (prev_ox, prev_oy),
                                                    );
                                                let clamped_r: u32 = hr.clamp(min_r, max_r);
                                                let clamped_g: u32 = hg.clamp(min_g, max_g);
                                                let clamped_b: u32 = hb.clamp(min_b, max_b);
                                                let motion_px: f32 = (prev_ox - (dst_x as f32))
                                                    .abs()
                                                    .max((prev_oy - (dst_y as f32)).abs());
                                                let motion_t: f32 =
                                                    (motion_px * 0.12).clamp(0.0, 1.0);
                                                let hw: u32 =
                                                    (delta_hist_w * motion_t + base_hist_w) as u32;
                                                let cw_i: u32 = 256 - hw;
                                                out_r = (out_r * cw_i + clamped_r * hw + 128) >> 8;
                                                out_g = (out_g * cw_i + clamped_g * hw + 128) >> 8;
                                                out_b = (out_b * cw_i + clamped_b * hw + 128) >> 8;
                                            }
                                        }
                                    }
                                }
                                if sharp_i32 > 1 {
                                    let avg_r: i32 =
                                        (((r0 + r1 + r2 + r3 + r4 + 2) * 52_429) >> 18) as i32;
                                    let avg_g: i32 =
                                        (((g0 + g1 + g2 + g3 + g4 + 2) * 52_429) >> 18) as i32;
                                    let avg_b: i32 =
                                        (((b0 + b1 + b2 + b3 + b4 + 2) * 52_429) >> 18) as i32;
                                    let sr: i32 = (out_r as i32)
                                        + ((((out_r as i32) - avg_r) * sharp_i32) >> 8);
                                    let sg: i32 = (out_g as i32)
                                        + ((((out_g as i32) - avg_g) * sharp_i32) >> 8);
                                    let sb: i32 = (out_b as i32)
                                        + ((((out_b as i32) - avg_b) * sharp_i32) >> 8);
                                    out_r = sr.clamp(min_r as i32, max_r as i32) as u32;
                                    out_g = sg.clamp(min_g as i32, max_g as i32) as u32;
                                    out_b = sb.clamp(min_b as i32, max_b as i32) as u32;
                                }
                            }
                            let packed: [u8; 4] = [out_r as u8, out_g as u8, out_b as u8, 255];
                            // SAFETY: `dst_x < dst_w` and row buffers are disjoint across parallel bands.
                            unsafe {
                                out_row_ptr.add(dst_x * 4).cast::<[u8; 4]>().write(packed);
                                next_hist_row_ptr
                                    .add(dst_x * 4)
                                    .cast::<[u8; 4]>()
                                    .write(packed);
                                *next_depth_row_ptr.add(dst_x) = dilated_inv_w;
                            }
                            ray_sx += step_sc[0];
                            ray_sy += step_sc[1];
                            ray_cw += step_sc[2];
                            sx_f += 1.0;
                            dst_x += 1;
                        }
                        if dst_x <= x_fast_end {
                            let wx_row: u64 = ((sx_f - (sx_f as usize as f32)) * 256.0) as u64;
                            let sx0_offset: isize = (sx_f as isize) - (dst_x as isize);
                            let ix_offset: isize = ((sx_f + 0.5) as isize) - (dst_x as isize);
                            let lane_offsets: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                            let step_sx4: f32 = step_sc[0] * 4.0;
                            let step_sy4: f32 = step_sc[1] * 4.0;
                            let step_cw4: f32 = step_sc[2] * 4.0;
                            let alpha_mask_bytes: [u8; 16] =
                                [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255];
                            // SAFETY: For all `dst_x <= x_fast_end`, `sx0 >= 1`, `sx0 + 5 <= src_w`,
                            // `ix >= 1`, and `ix + 5 <= src_w`; row slices are disjoint across workers.
                            #[cfg(target_arch = "aarch64")]
                            unsafe {
                                let lane_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vld1q_f32(lane_offsets.as_ptr());
                                let alpha_ff: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(alpha_mask_bytes.as_ptr());
                                let step_sx_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        lane_v,
                                        core::arch::aarch64::vdupq_n_f32(step_sc[0]),
                                    );
                                let step_sy_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        lane_v,
                                        core::arch::aarch64::vdupq_n_f32(step_sc[1]),
                                    );
                                let step_cw_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vmulq_f32(
                                        lane_v,
                                        core::arch::aarch64::vdupq_n_f32(step_sc[2]),
                                    );
                                let cam_sx_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(cam_sc[0]);
                                let cam_sy_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(cam_sc[1]);
                                let cam_cw_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(cam_sc[2]);
                                let eps_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(1.0e-6);
                                let cw_min_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(0.15);
                                let ones_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(1.0);
                                let min_ox_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(-0.5);
                                let max_ox_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(max_ox);
                                let max_oy_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vdupq_n_f32(max_oy);
                                let sharp_v: core::arch::aarch64::int16x8_t =
                                    core::arch::aarch64::vdupq_n_s16(sharp_i32 as i16);
                                while dst_x <= x_fast_end {
                                    let sx0: usize = ((dst_x as isize) + sx0_offset) as usize;
                                    let ix: usize = ((dst_x as isize) + ix_offset) as usize;
                                    let dc: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vld1q_f32(depth_ptr.add(row_iy + ix));
                                    let du: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vld1q_f32(depth_ptr.add(row_up + ix));
                                    let dd: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vld1q_f32(depth_ptr.add(row_dn + ix));
                                    let dl: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vld1q_f32(
                                            depth_ptr.add(row_iy + ix - 1),
                                        );
                                    let dr: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vld1q_f32(
                                            depth_ptr.add(row_iy + ix + 1),
                                        );
                                    let dil_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vmaxq_f32(
                                            core::arch::aarch64::vmaxq_f32(
                                                core::arch::aarch64::vmaxq_f32(dc, du),
                                                core::arch::aarch64::vmaxq_f32(dd, dl),
                                            ),
                                            dr,
                                        );
                                    let mut out_v: core::arch::aarch64::uint8x16_t =
                                        Self::neon_sample_quad_1to1(
                                            src_ptr,
                                            (src_row0_b, src_row1_b, wy_src),
                                            (sx0 * 4, wx_row),
                                        );
                                    let out_off: usize = dst_x * 4;
                                    if core::arch::aarch64::vmaxvq_f32(dil_v) <= 1.0e-6 {
                                        let packed_v: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vorrq_u8(out_v, alpha_ff);
                                        core::arch::aarch64::vst1q_u8(
                                            out_row_ptr.add(out_off),
                                            packed_v,
                                        );
                                        core::arch::aarch64::vst1q_u8(
                                            next_hist_row_ptr.add(out_off),
                                            packed_v,
                                        );
                                        core::arch::aarch64::vst1q_f32(
                                            next_depth_row_ptr.add(dst_x),
                                            dil_v,
                                        );
                                        ray_sx += step_sx4;
                                        ray_sy += step_sy4;
                                        ray_cw += step_cw4;
                                        sx_f += 4.0;
                                        dst_x += 4;
                                        continue;
                                    }
                                    let c_b: usize = (row_iy + ix) * 4;
                                    let u_b: usize = (row_up + ix) * 4;
                                    let d_b: usize = (row_dn + ix) * 4;
                                    let c_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src_ptr.add(c_b));
                                    let u_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src_ptr.add(u_b));
                                    let d_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src_ptr.add(d_b));
                                    let l_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src_ptr.add(c_b - 4));
                                    let r_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(src_ptr.add(c_b + 4));
                                    let min_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(
                                                core::arch::aarch64::vminq_u8(c_v, u_v),
                                                core::arch::aarch64::vminq_u8(d_v, l_v),
                                            ),
                                            r_v,
                                        );
                                    let max_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(
                                                core::arch::aarch64::vmaxq_u8(c_v, u_v),
                                                core::arch::aarch64::vmaxq_u8(d_v, l_v),
                                            ),
                                            r_v,
                                        );
                                    let geom_mask_u32: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vcgtq_f32(dil_v, eps_v);
                                    if has_hist {
                                        let rsx_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vaddq_f32(
                                                core::arch::aarch64::vdupq_n_f32(ray_sx),
                                                step_sx_v,
                                            );
                                        let rsy_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vaddq_f32(
                                                core::arch::aarch64::vdupq_n_f32(ray_sy),
                                                step_sy_v,
                                            );
                                        let rcw_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vaddq_f32(
                                                core::arch::aarch64::vdupq_n_f32(ray_cw),
                                                step_cw_v,
                                            );
                                        let cw_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vfmaq_f32(rcw_v, cam_cw_v, dil_v);
                                        let cw_ok: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vandq_u32(
                                                geom_mask_u32,
                                                core::arch::aarch64::vcgtq_f32(
                                                    cw_v,
                                                    core::arch::aarch64::vmulq_f32(dil_v, cw_min_v),
                                                ),
                                            );
                                        if core::arch::aarch64::vmaxvq_u32(cw_ok) != 0 {
                                            let safe_cw: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vbslq_f32(cw_ok, cw_v, ones_v);
                                            let inv_cw_v: core::arch::aarch64::float32x4_t =
                                                Renderer3D::neon_rcp_4x(safe_cw);
                                            let pox_v: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        rsx_v, cam_sx_v, dil_v,
                                                    ),
                                                    inv_cw_v,
                                                );
                                            let poy_v: core::arch::aarch64::float32x4_t =
                                                core::arch::aarch64::vmulq_f32(
                                                    core::arch::aarch64::vfmaq_f32(
                                                        rsy_v, cam_sy_v, dil_v,
                                                    ),
                                                    inv_cw_v,
                                                );
                                            let in_x_v: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vandq_u32(
                                                    core::arch::aarch64::vcgeq_f32(pox_v, min_ox_v),
                                                    core::arch::aarch64::vcleq_f32(pox_v, max_ox_v),
                                                );
                                            let in_y_v: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vandq_u32(
                                                    core::arch::aarch64::vcgeq_f32(poy_v, min_ox_v),
                                                    core::arch::aarch64::vcleq_f32(poy_v, max_oy_v),
                                                );
                                            let valid_ok: core::arch::aarch64::uint32x4_t =
                                                core::arch::aarch64::vandq_u32(
                                                    cw_ok,
                                                    core::arch::aarch64::vandq_u32(in_x_v, in_y_v),
                                                );
                                            if core::arch::aarch64::vmaxvq_u32(valid_ok) != 0 {
                                                let mut ok_arr: [u32; 4] = [0; 4];
                                                let mut dil_arr: [f32; 4] = [0.0; 4];
                                                let mut pox_arr: [f32; 4] = [0.0; 4];
                                                let mut poy_arr: [f32; 4] = [0.0; 4];
                                                let mut out_arr: [u8; 16] = [0; 16];
                                                let mut min_arr: [u8; 16] = [0; 16];
                                                let mut max_arr: [u8; 16] = [0; 16];
                                                core::arch::aarch64::vst1q_u32(
                                                    ok_arr.as_mut_ptr(),
                                                    valid_ok,
                                                );
                                                core::arch::aarch64::vst1q_f32(
                                                    dil_arr.as_mut_ptr(),
                                                    dil_v,
                                                );
                                                core::arch::aarch64::vst1q_f32(
                                                    pox_arr.as_mut_ptr(),
                                                    pox_v,
                                                );
                                                core::arch::aarch64::vst1q_f32(
                                                    poy_arr.as_mut_ptr(),
                                                    poy_v,
                                                );
                                                core::arch::aarch64::vst1q_u8(
                                                    out_arr.as_mut_ptr(),
                                                    out_v,
                                                );
                                                core::arch::aarch64::vst1q_u8(
                                                    min_arr.as_mut_ptr(),
                                                    min_v,
                                                );
                                                core::arch::aarch64::vst1q_u8(
                                                    max_arr.as_mut_ptr(),
                                                    max_v,
                                                );
                                                for lane in 0..4 {
                                                    if ok_arr[lane] == 0 {
                                                        continue;
                                                    }
                                                    let prev_ox: f32 = pox_arr[lane];
                                                    let prev_oy: f32 = poy_arr[lane];
                                                    let px_i: usize = ((prev_ox + 0.5).max(0.0)
                                                        as usize)
                                                        .min(dst_w_max);
                                                    let py_i: usize = ((prev_oy + 0.5).max(0.0)
                                                        as usize)
                                                        .min(dst_h_max);
                                                    let prev_stored_inv_w: f32 =
                                                        *hist_depth_ptr.add(py_i * dst_w + px_i);
                                                    let d_cur: f32 = dil_arr[lane];
                                                    if prev_stored_inv_w > 1.0e-6
                                                        && (d_cur - prev_stored_inv_w).abs()
                                                            <= d_cur.max(prev_stored_inv_w)
                                                                * TSR_DISOCCLUSION_REL_DEPTH
                                                    {
                                                        let cx: f32 =
                                                            prev_ox.clamp(0.0, dst_w_max as f32);
                                                        let cy: f32 =
                                                            prev_oy.clamp(0.0, dst_h_max as f32);
                                                        let hx0: usize = cx as usize;
                                                        let hy0: usize = cy as usize;
                                                        let hx1: usize = (hx0 + 1).min(dst_w_max);
                                                        let hy1: usize = (hy0 + 1).min(dst_h_max);
                                                        let hwx: u64 =
                                                            ((cx - (hx0 as f32)) * 256.0) as u64;
                                                        let hwy: u64 =
                                                            ((cy - (hy0 as f32)) * 256.0) as u64;
                                                        let (hr, hg, hb): (u32, u32, u32) =
                                                            Self::sample_swar_rows_ptr(
                                                                hist_ptr,
                                                                (
                                                                    hy0 * dst_row_bytes,
                                                                    hy1 * dst_row_bytes,
                                                                    hwy,
                                                                ),
                                                                (hx0 * 4, hx1 * 4, hwx),
                                                            );
                                                        let lb: usize = lane * 4;
                                                        let clamped_r: u32 = hr.clamp(
                                                            min_arr[lb] as u32,
                                                            max_arr[lb] as u32,
                                                        );
                                                        let clamped_g: u32 = hg.clamp(
                                                            min_arr[lb + 1] as u32,
                                                            max_arr[lb + 1] as u32,
                                                        );
                                                        let clamped_b: u32 = hb.clamp(
                                                            min_arr[lb + 2] as u32,
                                                            max_arr[lb + 2] as u32,
                                                        );
                                                        let motion_px: f32 = (prev_ox
                                                            - ((dst_x + lane) as f32))
                                                            .abs()
                                                            .max((prev_oy - (dst_y as f32)).abs());
                                                        let motion_t: f32 =
                                                            (motion_px * 0.12).clamp(0.0, 1.0);
                                                        let hw: u32 = (delta_hist_w * motion_t
                                                            + base_hist_w)
                                                            as u32;
                                                        let cw_i: u32 = 256 - hw;
                                                        out_arr[lb] = (((out_arr[lb] as u32)
                                                            * cw_i
                                                            + clamped_r * hw
                                                            + 128)
                                                            >> 8)
                                                            as u8;
                                                        out_arr[lb + 1] =
                                                            (((out_arr[lb + 1] as u32) * cw_i
                                                                + clamped_g * hw
                                                                + 128)
                                                                >> 8)
                                                                as u8;
                                                        out_arr[lb + 2] =
                                                            (((out_arr[lb + 2] as u32) * cw_i
                                                                + clamped_b * hw
                                                                + 128)
                                                                >> 8)
                                                                as u8;
                                                    }
                                                }
                                                out_v =
                                                    core::arch::aarch64::vld1q_u8(out_arr.as_ptr());
                                            }
                                        }
                                    }
                                    if sharp_i32 > 1 {
                                        let sum_lo: core::arch::aarch64::uint16x8_t =
                                            core::arch::aarch64::vaddw_u8(
                                                core::arch::aarch64::vaddw_u8(
                                                    core::arch::aarch64::vaddw_u8(
                                                        core::arch::aarch64::vaddl_u8(
                                                            core::arch::aarch64::vget_low_u8(c_v),
                                                            core::arch::aarch64::vget_low_u8(u_v),
                                                        ),
                                                        core::arch::aarch64::vget_low_u8(d_v),
                                                    ),
                                                    core::arch::aarch64::vget_low_u8(l_v),
                                                ),
                                                core::arch::aarch64::vget_low_u8(r_v),
                                            );
                                        let sum_hi: core::arch::aarch64::uint16x8_t =
                                            core::arch::aarch64::vaddw_u8(
                                                core::arch::aarch64::vaddw_u8(
                                                    core::arch::aarch64::vaddw_u8(
                                                        core::arch::aarch64::vaddl_u8(
                                                            core::arch::aarch64::vget_high_u8(c_v),
                                                            core::arch::aarch64::vget_high_u8(u_v),
                                                        ),
                                                        core::arch::aarch64::vget_high_u8(d_v),
                                                    ),
                                                    core::arch::aarch64::vget_high_u8(l_v),
                                                ),
                                                core::arch::aarch64::vget_high_u8(r_v),
                                            );
                                        let avg_lo: core::arch::aarch64::int16x8_t =
                                            Self::neon_div5_round_u16x8(sum_lo);
                                        let avg_hi: core::arch::aarch64::int16x8_t =
                                            Self::neon_div5_round_u16x8(sum_hi);
                                        let out_lo: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_low_u8(out_v),
                                                ),
                                            );
                                        let out_hi: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_high_u8(out_v),
                                                ),
                                            );
                                        let diff_lo: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vshrq_n_s16::<8>(
                                                core::arch::aarch64::vmulq_s16(
                                                    core::arch::aarch64::vsubq_s16(out_lo, avg_lo),
                                                    sharp_v,
                                                ),
                                            );
                                        let diff_hi: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vshrq_n_s16::<8>(
                                                core::arch::aarch64::vmulq_s16(
                                                    core::arch::aarch64::vsubq_s16(out_hi, avg_hi),
                                                    sharp_v,
                                                ),
                                            );
                                        let min_lo: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_low_u8(min_v),
                                                ),
                                            );
                                        let min_hi: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_high_u8(min_v),
                                                ),
                                            );
                                        let max_lo: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_low_u8(max_v),
                                                ),
                                            );
                                        let max_hi: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vreinterpretq_s16_u16(
                                                core::arch::aarch64::vmovl_u8(
                                                    core::arch::aarch64::vget_high_u8(max_v),
                                                ),
                                            );
                                        let sh_lo: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vminq_s16(
                                                core::arch::aarch64::vmaxq_s16(
                                                    core::arch::aarch64::vaddq_s16(out_lo, diff_lo),
                                                    min_lo,
                                                ),
                                                max_lo,
                                            );
                                        let sh_hi: core::arch::aarch64::int16x8_t =
                                            core::arch::aarch64::vminq_s16(
                                                core::arch::aarch64::vmaxq_s16(
                                                    core::arch::aarch64::vaddq_s16(out_hi, diff_hi),
                                                    min_hi,
                                                ),
                                                max_hi,
                                            );
                                        let sharp_u8: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vcombine_u8(
                                                core::arch::aarch64::vqmovun_s16(sh_lo),
                                                core::arch::aarch64::vqmovun_s16(sh_hi),
                                            );
                                        let geom_u8: core::arch::aarch64::uint8x16_t =
                                            core::arch::aarch64::vreinterpretq_u8_u32(
                                                geom_mask_u32,
                                            );
                                        out_v =
                                            core::arch::aarch64::vbslq_u8(geom_u8, sharp_u8, out_v);
                                    }
                                    let packed_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vorrq_u8(out_v, alpha_ff);
                                    core::arch::aarch64::vst1q_u8(
                                        out_row_ptr.add(out_off),
                                        packed_v,
                                    );
                                    core::arch::aarch64::vst1q_u8(
                                        next_hist_row_ptr.add(out_off),
                                        packed_v,
                                    );
                                    core::arch::aarch64::vst1q_f32(
                                        next_depth_row_ptr.add(dst_x),
                                        dil_v,
                                    );
                                    ray_sx += step_sx4;
                                    ray_sy += step_sy4;
                                    ray_cw += step_cw4;
                                    sx_f += 4.0;
                                    dst_x += 4;
                                }
                            }
                            #[cfg(target_arch = "x86_64")]
                            // SAFETY: For all `dst_x <= x_fast_end`, `sx0 >= 1`, `sx0 + 5 <= src_w`,
                            // `ix >= 1`, and `ix + 5 <= src_w`; row slices are disjoint across workers.
                            unsafe {
                                let lane_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_loadu_ps(lane_offsets.as_ptr());
                                let alpha_ff: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(
                                        alpha_mask_bytes.as_ptr().cast(),
                                    );
                                let zero_i: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_setzero_si128();
                                let step_sx_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_mul_ps(
                                        lane_v,
                                        core::arch::x86_64::_mm_set1_ps(step_sc[0]),
                                    );
                                let step_sy_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_mul_ps(
                                        lane_v,
                                        core::arch::x86_64::_mm_set1_ps(step_sc[1]),
                                    );
                                let step_cw_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_mul_ps(
                                        lane_v,
                                        core::arch::x86_64::_mm_set1_ps(step_sc[2]),
                                    );
                                let cam_sx_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(cam_sc[0]);
                                let cam_sy_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(cam_sc[1]);
                                let cam_cw_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(cam_sc[2]);
                                let eps_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(1.0e-6);
                                let cw_min_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(0.15);
                                let ones_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_set1_ps(1.0);
                                let sharp_v: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_set1_epi16(sharp_i32 as i16);
                                while dst_x <= x_fast_end {
                                    let sx0: usize = ((dst_x as isize) + sx0_offset) as usize;
                                    let ix: usize = ((dst_x as isize) + ix_offset) as usize;
                                    let dc: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_loadu_ps(
                                            depth_ptr.add(row_iy + ix),
                                        );
                                    let du: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_loadu_ps(
                                            depth_ptr.add(row_up + ix),
                                        );
                                    let dd: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_loadu_ps(
                                            depth_ptr.add(row_dn + ix),
                                        );
                                    let dl: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_loadu_ps(
                                            depth_ptr.add(row_iy + ix - 1),
                                        );
                                    let dr: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_loadu_ps(
                                            depth_ptr.add(row_iy + ix + 1),
                                        );
                                    let dil_v: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_max_ps(
                                            core::arch::x86_64::_mm_max_ps(
                                                core::arch::x86_64::_mm_max_ps(dc, du),
                                                core::arch::x86_64::_mm_max_ps(dd, dl),
                                            ),
                                            dr,
                                        );
                                    let mut out_v: core::arch::x86_64::__m128i =
                                        Self::sse2_sample_quad_1to1(
                                            src_ptr,
                                            (src_row0_b, src_row1_b, wy_src),
                                            (sx0 * 4, wx_row),
                                        );
                                    let out_off: usize = dst_x * 4;
                                    let geom_mask_ps: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_cmpgt_ps(dil_v, eps_v);
                                    if core::arch::x86_64::_mm_movemask_ps(geom_mask_ps) == 0 {
                                        let packed_v: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_or_si128(out_v, alpha_ff);
                                        core::arch::x86_64::_mm_storeu_si128(
                                            out_row_ptr.add(out_off).cast(),
                                            packed_v,
                                        );
                                        core::arch::x86_64::_mm_storeu_si128(
                                            next_hist_row_ptr.add(out_off).cast(),
                                            packed_v,
                                        );
                                        core::arch::x86_64::_mm_storeu_ps(
                                            next_depth_row_ptr.add(dst_x),
                                            dil_v,
                                        );
                                        ray_sx += step_sx4;
                                        ray_sy += step_sy4;
                                        ray_cw += step_cw4;
                                        sx_f += 4.0;
                                        dst_x += 4;
                                        continue;
                                    }
                                    let c_b: usize = (row_iy + ix) * 4;
                                    let u_b: usize = (row_up + ix) * 4;
                                    let d_b: usize = (row_dn + ix) * 4;
                                    let c_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            src_ptr.add(c_b).cast(),
                                        );
                                    let u_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            src_ptr.add(u_b).cast(),
                                        );
                                    let d_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            src_ptr.add(d_b).cast(),
                                        );
                                    let l_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            src_ptr.add(c_b - 4).cast(),
                                        );
                                    let r_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            src_ptr.add(c_b + 4).cast(),
                                        );
                                    let min_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_min_epu8(
                                            core::arch::x86_64::_mm_min_epu8(
                                                core::arch::x86_64::_mm_min_epu8(c_v, u_v),
                                                core::arch::x86_64::_mm_min_epu8(d_v, l_v),
                                            ),
                                            r_v,
                                        );
                                    let max_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_max_epu8(
                                            core::arch::x86_64::_mm_max_epu8(
                                                core::arch::x86_64::_mm_max_epu8(c_v, u_v),
                                                core::arch::x86_64::_mm_max_epu8(d_v, l_v),
                                            ),
                                            r_v,
                                        );
                                    if has_hist {
                                        let rsx_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_add_ps(
                                                core::arch::x86_64::_mm_set1_ps(ray_sx),
                                                step_sx_v,
                                            );
                                        let rsy_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_add_ps(
                                                core::arch::x86_64::_mm_set1_ps(ray_sy),
                                                step_sy_v,
                                            );
                                        let rcw_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_add_ps(
                                                core::arch::x86_64::_mm_set1_ps(ray_cw),
                                                step_cw_v,
                                            );
                                        let cw_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_add_ps(
                                                rcw_v,
                                                core::arch::x86_64::_mm_mul_ps(cam_cw_v, dil_v),
                                            );
                                        let cw_ok: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_and_ps(
                                                geom_mask_ps,
                                                core::arch::x86_64::_mm_cmpgt_ps(
                                                    cw_v,
                                                    core::arch::x86_64::_mm_mul_ps(dil_v, cw_min_v),
                                                ),
                                            );
                                        let ok_bits: i32 =
                                            core::arch::x86_64::_mm_movemask_ps(cw_ok);
                                        if ok_bits != 0 {
                                            let safe_cw: core::arch::x86_64::__m128 =
                                                core::arch::x86_64::_mm_or_ps(
                                                    core::arch::x86_64::_mm_and_ps(cw_ok, cw_v),
                                                    core::arch::x86_64::_mm_andnot_ps(
                                                        cw_ok, ones_v,
                                                    ),
                                                );
                                            let inv_cw_v: core::arch::x86_64::__m128 =
                                                core::arch::x86_64::_mm_div_ps(ones_v, safe_cw);
                                            let pox_v: core::arch::x86_64::__m128 =
                                                core::arch::x86_64::_mm_mul_ps(
                                                    core::arch::x86_64::_mm_add_ps(
                                                        rsx_v,
                                                        core::arch::x86_64::_mm_mul_ps(
                                                            cam_sx_v, dil_v,
                                                        ),
                                                    ),
                                                    inv_cw_v,
                                                );
                                            let poy_v: core::arch::x86_64::__m128 =
                                                core::arch::x86_64::_mm_mul_ps(
                                                    core::arch::x86_64::_mm_add_ps(
                                                        rsy_v,
                                                        core::arch::x86_64::_mm_mul_ps(
                                                            cam_sy_v, dil_v,
                                                        ),
                                                    ),
                                                    inv_cw_v,
                                                );
                                            let mut dil_arr: [f32; 4] = [0.0; 4];
                                            let mut pox_arr: [f32; 4] = [0.0; 4];
                                            let mut poy_arr: [f32; 4] = [0.0; 4];
                                            let mut out_arr: [u8; 16] = [0; 16];
                                            let mut min_arr: [u8; 16] = [0; 16];
                                            let mut max_arr: [u8; 16] = [0; 16];
                                            core::arch::x86_64::_mm_storeu_ps(
                                                dil_arr.as_mut_ptr(),
                                                dil_v,
                                            );
                                            core::arch::x86_64::_mm_storeu_ps(
                                                pox_arr.as_mut_ptr(),
                                                pox_v,
                                            );
                                            core::arch::x86_64::_mm_storeu_ps(
                                                poy_arr.as_mut_ptr(),
                                                poy_v,
                                            );
                                            core::arch::x86_64::_mm_storeu_si128(
                                                out_arr.as_mut_ptr().cast(),
                                                out_v,
                                            );
                                            core::arch::x86_64::_mm_storeu_si128(
                                                min_arr.as_mut_ptr().cast(),
                                                min_v,
                                            );
                                            core::arch::x86_64::_mm_storeu_si128(
                                                max_arr.as_mut_ptr().cast(),
                                                max_v,
                                            );
                                            for lane in 0..4 {
                                                if (ok_bits & (1 << lane)) == 0 {
                                                    continue;
                                                }
                                                let prev_ox: f32 = pox_arr[lane];
                                                let prev_oy: f32 = poy_arr[lane];
                                                if !((-0.5..=max_ox).contains(&prev_ox)
                                                    && (-0.5..=max_oy).contains(&prev_oy))
                                                {
                                                    continue;
                                                }
                                                let px_i: usize = ((prev_ox + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_w_max);
                                                let py_i: usize = ((prev_oy + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_h_max);
                                                let prev_stored_inv_w: f32 =
                                                    *hist_depth_ptr.add(py_i * dst_w + px_i);
                                                let d_cur: f32 = dil_arr[lane];
                                                if prev_stored_inv_w > 1.0e-6
                                                    && (d_cur - prev_stored_inv_w).abs()
                                                        <= d_cur.max(prev_stored_inv_w)
                                                            * TSR_DISOCCLUSION_REL_DEPTH
                                                {
                                                    let cx: f32 =
                                                        prev_ox.clamp(0.0, dst_w_max as f32);
                                                    let cy: f32 =
                                                        prev_oy.clamp(0.0, dst_h_max as f32);
                                                    let hx0: usize = cx as usize;
                                                    let hy0: usize = cy as usize;
                                                    let hx1: usize = (hx0 + 1).min(dst_w_max);
                                                    let hy1: usize = (hy0 + 1).min(dst_h_max);
                                                    let hwx: u64 =
                                                        ((cx - (hx0 as f32)) * 256.0) as u64;
                                                    let hwy: u64 =
                                                        ((cy - (hy0 as f32)) * 256.0) as u64;
                                                    let (hr, hg, hb): (u32, u32, u32) =
                                                        Self::sample_swar_rows_ptr(
                                                            hist_ptr,
                                                            (
                                                                hy0 * dst_row_bytes,
                                                                hy1 * dst_row_bytes,
                                                                hwy,
                                                            ),
                                                            (hx0 * 4, hx1 * 4, hwx),
                                                        );
                                                    let lb: usize = lane * 4;
                                                    let clamped_r: u32 = hr.clamp(
                                                        min_arr[lb] as u32,
                                                        max_arr[lb] as u32,
                                                    );
                                                    let clamped_g: u32 = hg.clamp(
                                                        min_arr[lb + 1] as u32,
                                                        max_arr[lb + 1] as u32,
                                                    );
                                                    let clamped_b: u32 = hb.clamp(
                                                        min_arr[lb + 2] as u32,
                                                        max_arr[lb + 2] as u32,
                                                    );
                                                    let motion_px: f32 = (prev_ox
                                                        - ((dst_x + lane) as f32))
                                                        .abs()
                                                        .max((prev_oy - (dst_y as f32)).abs());
                                                    let motion_t: f32 =
                                                        (motion_px * 0.12).clamp(0.0, 1.0);
                                                    let hw: u32 = (delta_hist_w * motion_t
                                                        + base_hist_w)
                                                        as u32;
                                                    let cw_i: u32 = 256 - hw;
                                                    out_arr[lb] = (((out_arr[lb] as u32) * cw_i
                                                        + clamped_r * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                    out_arr[lb + 1] = (((out_arr[lb + 1] as u32)
                                                        * cw_i
                                                        + clamped_g * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                    out_arr[lb + 2] = (((out_arr[lb + 2] as u32)
                                                        * cw_i
                                                        + clamped_b * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                }
                                            }
                                            out_v = core::arch::x86_64::_mm_loadu_si128(
                                                out_arr.as_ptr().cast(),
                                            );
                                        }
                                    }
                                    if sharp_i32 > 1 {
                                        let sum_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_add_epi16(
                                                core::arch::x86_64::_mm_add_epi16(
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        core::arch::x86_64::_mm_unpacklo_epi8(
                                                            c_v, zero_i,
                                                        ),
                                                        core::arch::x86_64::_mm_unpacklo_epi8(
                                                            u_v, zero_i,
                                                        ),
                                                    ),
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        core::arch::x86_64::_mm_unpacklo_epi8(
                                                            d_v, zero_i,
                                                        ),
                                                        core::arch::x86_64::_mm_unpacklo_epi8(
                                                            l_v, zero_i,
                                                        ),
                                                    ),
                                                ),
                                                core::arch::x86_64::_mm_unpacklo_epi8(r_v, zero_i),
                                            );
                                        let sum_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_add_epi16(
                                                core::arch::x86_64::_mm_add_epi16(
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        core::arch::x86_64::_mm_unpackhi_epi8(
                                                            c_v, zero_i,
                                                        ),
                                                        core::arch::x86_64::_mm_unpackhi_epi8(
                                                            u_v, zero_i,
                                                        ),
                                                    ),
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        core::arch::x86_64::_mm_unpackhi_epi8(
                                                            d_v, zero_i,
                                                        ),
                                                        core::arch::x86_64::_mm_unpackhi_epi8(
                                                            l_v, zero_i,
                                                        ),
                                                    ),
                                                ),
                                                core::arch::x86_64::_mm_unpackhi_epi8(r_v, zero_i),
                                            );
                                        let avg_lo: core::arch::x86_64::__m128i =
                                            Self::sse2_div5_round_u16x8(sum_lo);
                                        let avg_hi: core::arch::x86_64::__m128i =
                                            Self::sse2_div5_round_u16x8(sum_hi);
                                        let out_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpacklo_epi8(out_v, zero_i);
                                        let out_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpackhi_epi8(out_v, zero_i);
                                        let diff_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_srai_epi16::<8>(
                                                core::arch::x86_64::_mm_mullo_epi16(
                                                    core::arch::x86_64::_mm_sub_epi16(
                                                        out_lo, avg_lo,
                                                    ),
                                                    sharp_v,
                                                ),
                                            );
                                        let diff_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_srai_epi16::<8>(
                                                core::arch::x86_64::_mm_mullo_epi16(
                                                    core::arch::x86_64::_mm_sub_epi16(
                                                        out_hi, avg_hi,
                                                    ),
                                                    sharp_v,
                                                ),
                                            );
                                        let min_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpacklo_epi8(min_v, zero_i);
                                        let min_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpackhi_epi8(min_v, zero_i);
                                        let max_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpacklo_epi8(max_v, zero_i);
                                        let max_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_unpackhi_epi8(max_v, zero_i);
                                        let sh_lo: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_min_epi16(
                                                core::arch::x86_64::_mm_max_epi16(
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        out_lo, diff_lo,
                                                    ),
                                                    min_lo,
                                                ),
                                                max_lo,
                                            );
                                        let sh_hi: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_min_epi16(
                                                core::arch::x86_64::_mm_max_epi16(
                                                    core::arch::x86_64::_mm_add_epi16(
                                                        out_hi, diff_hi,
                                                    ),
                                                    min_hi,
                                                ),
                                                max_hi,
                                            );
                                        let sharp_u8: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_packus_epi16(sh_lo, sh_hi);
                                        let geom_i: core::arch::x86_64::__m128i =
                                            core::arch::x86_64::_mm_castps_si128(geom_mask_ps);
                                        out_v = core::arch::x86_64::_mm_or_si128(
                                            core::arch::x86_64::_mm_and_si128(geom_i, sharp_u8),
                                            core::arch::x86_64::_mm_andnot_si128(geom_i, out_v),
                                        );
                                    }
                                    let packed_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_or_si128(out_v, alpha_ff);
                                    core::arch::x86_64::_mm_storeu_si128(
                                        out_row_ptr.add(out_off).cast(),
                                        packed_v,
                                    );
                                    core::arch::x86_64::_mm_storeu_si128(
                                        next_hist_row_ptr.add(out_off).cast(),
                                        packed_v,
                                    );
                                    core::arch::x86_64::_mm_storeu_ps(
                                        next_depth_row_ptr.add(dst_x),
                                        dil_v,
                                    );
                                    ray_sx += step_sx4;
                                    ray_sy += step_sy4;
                                    ray_cw += step_cw4;
                                    sx_f += 4.0;
                                    dst_x += 4;
                                }
                            }
                        }
                    } else if dst_w >= 8 && dst_h >= 3 {
                        let src_ptr: *const u8 = src_rgba.as_ptr();
                        let depth_ptr: *const f32 = src_depth.as_ptr();
                        let hist_ptr: *const u8 = hist_rgba_ref.as_ptr();
                        let hist_depth_ptr: *const f32 = hist_depth_ref.as_ptr();
                        let dst_row_bytes: usize = dst_w * 4;
                        let out_row_ptr: *mut u8 =
                            out_base.as_mut_ptr::<u8>().wrapping_add(row_out * 4);
                        let next_hist_row_ptr: *mut u8 =
                            next_hist_base.as_mut_ptr::<u8>().wrapping_add(row_out * 4);
                        let next_depth_row_ptr: *mut f32 =
                            next_depth_base.as_mut_ptr::<f32>().wrapping_add(row_out);
                        let lane_offsets: [f32; 4] = [0.0, 1.0, 2.0, 3.0];
                        let step_sx4: f32 = step_sc[0] * 4.0;
                        let step_sy4: f32 = step_sc[1] * 4.0;
                        let step_cw4: f32 = step_sc[2] * 4.0;
                        let scale_x4: f32 = scale_x * 4.0;
                        // SAFETY: All source indices are clamped to `0..=src_w_max`, history indices are
                        // clamped to `0..=dst_w_max`/`0..=dst_h_max`, and row output slices are disjoint.
                        #[cfg(target_arch = "aarch64")]
                        unsafe {
                            let alpha_mask_bytes: [u8; 16] =
                                [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255];
                            let lane_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vld1q_f32(lane_offsets.as_ptr());
                            let alpha_ff: core::arch::aarch64::uint8x16_t =
                                core::arch::aarch64::vld1q_u8(alpha_mask_bytes.as_ptr());
                            let step_sx_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(
                                    lane_v,
                                    core::arch::aarch64::vdupq_n_f32(step_sc[0]),
                                );
                            let step_sy_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(
                                    lane_v,
                                    core::arch::aarch64::vdupq_n_f32(step_sc[1]),
                                );
                            let step_cw_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vmulq_f32(
                                    lane_v,
                                    core::arch::aarch64::vdupq_n_f32(step_sc[2]),
                                );
                            let cam_sx_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(cam_sc[0]);
                            let cam_sy_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(cam_sc[1]);
                            let cam_cw_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(cam_sc[2]);
                            let eps_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(1.0e-6);
                            let cw_min_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(0.15);
                            let ones_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(1.0);
                            let min_ox_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(-0.5);
                            let max_ox_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(max_ox);
                            let max_oy_v: core::arch::aarch64::float32x4_t =
                                core::arch::aarch64::vdupq_n_f32(max_oy);
                            let sharp_v: core::arch::aarch64::int16x8_t =
                                core::arch::aarch64::vdupq_n_s16(sharp_i32 as i16);
                            while dst_x + 4 <= dst_w {
                                let mut dil_arr: [f32; 4] = [0.0; 4];
                                let mut ix_arr: [usize; 4] = [0; 4];
                                let mut out_arr: [u8; 16] = [255; 16];
                                let mut lane_sx: f32 = sx_f;
                                for lane in 0..4 {
                                    let csx: f32 = lane_sx.clamp(0.0, src_w_max_f);
                                    let sx0: usize = csx as usize;
                                    let sx1: usize = (sx0 + 1).min(src_w_max);
                                    let wx_s: u64 = ((csx - (sx0 as f32)) * 256.0) as u64;
                                    let (sr, sg, sb): (u32, u32, u32) = Self::sample_swar_rows_ptr(
                                        src_ptr,
                                        (src_row0_b, src_row1_b, wy_src),
                                        (sx0 * 4, sx1 * 4, wx_s),
                                    );
                                    let lb: usize = lane * 4;
                                    out_arr[lb] = sr as u8;
                                    out_arr[lb + 1] = sg as u8;
                                    out_arr[lb + 2] = sb as u8;
                                    let ix: usize = ((csx + 0.5) as usize).min(src_w_max);
                                    ix_arr[lane] = ix;
                                    let lt_ix: usize = ix.saturating_sub(1);
                                    let rt_ix: usize = (ix + 1).min(src_w_max);
                                    dil_arr[lane] = (*depth_ptr.add(row_iy + ix))
                                        .max(*depth_ptr.add(row_up + ix))
                                        .max(*depth_ptr.add(row_dn + ix))
                                        .max(*depth_ptr.add(row_iy + lt_ix))
                                        .max(*depth_ptr.add(row_iy + rt_ix));
                                    lane_sx += scale_x;
                                }
                                let dil_v: core::arch::aarch64::float32x4_t =
                                    core::arch::aarch64::vld1q_f32(dil_arr.as_ptr());
                                if core::arch::aarch64::vmaxvq_f32(dil_v) <= 1.0e-6 {
                                    let packed_v: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vld1q_u8(out_arr.as_ptr());
                                    core::arch::aarch64::vst1q_u8(
                                        out_row_ptr.add(dst_x * 4),
                                        packed_v,
                                    );
                                    core::arch::aarch64::vst1q_u8(
                                        next_hist_row_ptr.add(dst_x * 4),
                                        packed_v,
                                    );
                                    core::arch::aarch64::vst1q_f32(
                                        next_depth_row_ptr.add(dst_x),
                                        dil_v,
                                    );
                                    ray_sx += step_sx4;
                                    ray_sy += step_sy4;
                                    ray_cw += step_cw4;
                                    sx_f += scale_x4;
                                    dst_x += 4;
                                    continue;
                                }
                                let mut p0_4: [u32; 4] = [0; 4];
                                let mut p1_4: [u32; 4] = [0; 4];
                                let mut p2_4: [u32; 4] = [0; 4];
                                let mut p3_4: [u32; 4] = [0; 4];
                                let mut p4_4: [u32; 4] = [0; 4];
                                for lane in 0..4 {
                                    let ix: usize = ix_arr[lane];
                                    let lt_ix: usize = ix.saturating_sub(1);
                                    let rt_ix: usize = (ix + 1).min(src_w_max);
                                    p0_4[lane] = src_ptr
                                        .add((row_iy + ix) * 4)
                                        .cast::<u32>()
                                        .read_unaligned();
                                    p1_4[lane] = src_ptr
                                        .add((row_up + ix) * 4)
                                        .cast::<u32>()
                                        .read_unaligned();
                                    p2_4[lane] = src_ptr
                                        .add((row_dn + ix) * 4)
                                        .cast::<u32>()
                                        .read_unaligned();
                                    p3_4[lane] = src_ptr
                                        .add((row_iy + lt_ix) * 4)
                                        .cast::<u32>()
                                        .read_unaligned();
                                    p4_4[lane] = src_ptr
                                        .add((row_iy + rt_ix) * 4)
                                        .cast::<u32>()
                                        .read_unaligned();
                                }
                                let c_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vreinterpretq_u8_u32(
                                        core::arch::aarch64::vld1q_u32(p0_4.as_ptr()),
                                    );
                                let u_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vreinterpretq_u8_u32(
                                        core::arch::aarch64::vld1q_u32(p1_4.as_ptr()),
                                    );
                                let d_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vreinterpretq_u8_u32(
                                        core::arch::aarch64::vld1q_u32(p2_4.as_ptr()),
                                    );
                                let l_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vreinterpretq_u8_u32(
                                        core::arch::aarch64::vld1q_u32(p3_4.as_ptr()),
                                    );
                                let r_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vreinterpretq_u8_u32(
                                        core::arch::aarch64::vld1q_u32(p4_4.as_ptr()),
                                    );
                                let min_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vminq_u8(
                                        core::arch::aarch64::vminq_u8(
                                            core::arch::aarch64::vminq_u8(c_v, u_v),
                                            core::arch::aarch64::vminq_u8(d_v, l_v),
                                        ),
                                        r_v,
                                    );
                                let max_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vmaxq_u8(
                                        core::arch::aarch64::vmaxq_u8(
                                            core::arch::aarch64::vmaxq_u8(c_v, u_v),
                                            core::arch::aarch64::vmaxq_u8(d_v, l_v),
                                        ),
                                        r_v,
                                    );
                                let geom_mask_u32: core::arch::aarch64::uint32x4_t =
                                    core::arch::aarch64::vcgtq_f32(dil_v, eps_v);
                                if has_hist {
                                    let rsx_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vaddq_f32(
                                            core::arch::aarch64::vdupq_n_f32(ray_sx),
                                            step_sx_v,
                                        );
                                    let rsy_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vaddq_f32(
                                            core::arch::aarch64::vdupq_n_f32(ray_sy),
                                            step_sy_v,
                                        );
                                    let rcw_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vaddq_f32(
                                            core::arch::aarch64::vdupq_n_f32(ray_cw),
                                            step_cw_v,
                                        );
                                    let cw_v: core::arch::aarch64::float32x4_t =
                                        core::arch::aarch64::vfmaq_f32(rcw_v, cam_cw_v, dil_v);
                                    let cw_ok: core::arch::aarch64::uint32x4_t =
                                        core::arch::aarch64::vandq_u32(
                                            geom_mask_u32,
                                            core::arch::aarch64::vcgtq_f32(
                                                cw_v,
                                                core::arch::aarch64::vmulq_f32(dil_v, cw_min_v),
                                            ),
                                        );
                                    if core::arch::aarch64::vmaxvq_u32(cw_ok) != 0 {
                                        let safe_cw: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vbslq_f32(cw_ok, cw_v, ones_v);
                                        let inv_cw_v: core::arch::aarch64::float32x4_t =
                                            Renderer3D::neon_rcp_4x(safe_cw);
                                        let pox_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    rsx_v, cam_sx_v, dil_v,
                                                ),
                                                inv_cw_v,
                                            );
                                        let poy_v: core::arch::aarch64::float32x4_t =
                                            core::arch::aarch64::vmulq_f32(
                                                core::arch::aarch64::vfmaq_f32(
                                                    rsy_v, cam_sy_v, dil_v,
                                                ),
                                                inv_cw_v,
                                            );
                                        let in_x_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vandq_u32(
                                                core::arch::aarch64::vcgeq_f32(pox_v, min_ox_v),
                                                core::arch::aarch64::vcleq_f32(pox_v, max_ox_v),
                                            );
                                        let in_y_v: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vandq_u32(
                                                core::arch::aarch64::vcgeq_f32(poy_v, min_ox_v),
                                                core::arch::aarch64::vcleq_f32(poy_v, max_oy_v),
                                            );
                                        let valid_ok: core::arch::aarch64::uint32x4_t =
                                            core::arch::aarch64::vandq_u32(
                                                cw_ok,
                                                core::arch::aarch64::vandq_u32(in_x_v, in_y_v),
                                            );
                                        if core::arch::aarch64::vmaxvq_u32(valid_ok) != 0 {
                                            let mut ok_arr: [u32; 4] = [0; 4];
                                            let mut pox_arr: [f32; 4] = [0.0; 4];
                                            let mut poy_arr: [f32; 4] = [0.0; 4];
                                            let mut min_arr: [u8; 16] = [0; 16];
                                            let mut max_arr: [u8; 16] = [0; 16];
                                            core::arch::aarch64::vst1q_u32(
                                                ok_arr.as_mut_ptr(),
                                                valid_ok,
                                            );
                                            core::arch::aarch64::vst1q_f32(
                                                pox_arr.as_mut_ptr(),
                                                pox_v,
                                            );
                                            core::arch::aarch64::vst1q_f32(
                                                poy_arr.as_mut_ptr(),
                                                poy_v,
                                            );
                                            core::arch::aarch64::vst1q_u8(
                                                min_arr.as_mut_ptr(),
                                                min_v,
                                            );
                                            core::arch::aarch64::vst1q_u8(
                                                max_arr.as_mut_ptr(),
                                                max_v,
                                            );
                                            for lane in 0..4 {
                                                if ok_arr[lane] == 0 {
                                                    continue;
                                                }
                                                let prev_ox: f32 = pox_arr[lane];
                                                let prev_oy: f32 = poy_arr[lane];
                                                let px_i: usize = ((prev_ox + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_w_max);
                                                let py_i: usize = ((prev_oy + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_h_max);
                                                let prev_stored_inv_w: f32 =
                                                    *hist_depth_ptr.add(py_i * dst_w + px_i);
                                                let d_cur: f32 = dil_arr[lane];
                                                if prev_stored_inv_w > 1.0e-6
                                                    && (d_cur - prev_stored_inv_w).abs()
                                                        <= d_cur.max(prev_stored_inv_w)
                                                            * TSR_DISOCCLUSION_REL_DEPTH
                                                {
                                                    let cx: f32 =
                                                        prev_ox.clamp(0.0, dst_w_max as f32);
                                                    let cy: f32 =
                                                        prev_oy.clamp(0.0, dst_h_max as f32);
                                                    let hx0: usize = cx as usize;
                                                    let hy0: usize = cy as usize;
                                                    let hx1: usize = (hx0 + 1).min(dst_w_max);
                                                    let hy1: usize = (hy0 + 1).min(dst_h_max);
                                                    let hwx: u64 =
                                                        ((cx - (hx0 as f32)) * 256.0) as u64;
                                                    let hwy: u64 =
                                                        ((cy - (hy0 as f32)) * 256.0) as u64;
                                                    let (hr, hg, hb): (u32, u32, u32) =
                                                        Self::sample_swar_rows_ptr(
                                                            hist_ptr,
                                                            (
                                                                hy0 * dst_row_bytes,
                                                                hy1 * dst_row_bytes,
                                                                hwy,
                                                            ),
                                                            (hx0 * 4, hx1 * 4, hwx),
                                                        );
                                                    let lb: usize = lane * 4;
                                                    let clamped_r: u32 = hr.clamp(
                                                        min_arr[lb] as u32,
                                                        max_arr[lb] as u32,
                                                    );
                                                    let clamped_g: u32 = hg.clamp(
                                                        min_arr[lb + 1] as u32,
                                                        max_arr[lb + 1] as u32,
                                                    );
                                                    let clamped_b: u32 = hb.clamp(
                                                        min_arr[lb + 2] as u32,
                                                        max_arr[lb + 2] as u32,
                                                    );
                                                    let motion_px: f32 = (prev_ox
                                                        - ((dst_x + lane) as f32))
                                                        .abs()
                                                        .max((prev_oy - (dst_y as f32)).abs());
                                                    let motion_t: f32 =
                                                        (motion_px * 0.12).clamp(0.0, 1.0);
                                                    let hw: u32 = (delta_hist_w * motion_t
                                                        + base_hist_w)
                                                        as u32;
                                                    let cw_i: u32 = 256 - hw;
                                                    out_arr[lb] = (((out_arr[lb] as u32) * cw_i
                                                        + clamped_r * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                    out_arr[lb + 1] = (((out_arr[lb + 1] as u32)
                                                        * cw_i
                                                        + clamped_g * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                    out_arr[lb + 2] = (((out_arr[lb + 2] as u32)
                                                        * cw_i
                                                        + clamped_b * hw
                                                        + 128)
                                                        >> 8)
                                                        as u8;
                                                }
                                            }
                                        }
                                    }
                                }
                                let mut out_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vld1q_u8(out_arr.as_ptr());
                                if sharp_i32 > 1 {
                                    let sum_lo: core::arch::aarch64::uint16x8_t =
                                        core::arch::aarch64::vaddw_u8(
                                            core::arch::aarch64::vaddw_u8(
                                                core::arch::aarch64::vaddw_u8(
                                                    core::arch::aarch64::vaddl_u8(
                                                        core::arch::aarch64::vget_low_u8(c_v),
                                                        core::arch::aarch64::vget_low_u8(u_v),
                                                    ),
                                                    core::arch::aarch64::vget_low_u8(d_v),
                                                ),
                                                core::arch::aarch64::vget_low_u8(l_v),
                                            ),
                                            core::arch::aarch64::vget_low_u8(r_v),
                                        );
                                    let sum_hi: core::arch::aarch64::uint16x8_t =
                                        core::arch::aarch64::vaddw_u8(
                                            core::arch::aarch64::vaddw_u8(
                                                core::arch::aarch64::vaddw_u8(
                                                    core::arch::aarch64::vaddl_u8(
                                                        core::arch::aarch64::vget_high_u8(c_v),
                                                        core::arch::aarch64::vget_high_u8(u_v),
                                                    ),
                                                    core::arch::aarch64::vget_high_u8(d_v),
                                                ),
                                                core::arch::aarch64::vget_high_u8(l_v),
                                            ),
                                            core::arch::aarch64::vget_high_u8(r_v),
                                        );
                                    let avg_lo: core::arch::aarch64::int16x8_t =
                                        Self::neon_div5_round_u16x8(sum_lo);
                                    let avg_hi: core::arch::aarch64::int16x8_t =
                                        Self::neon_div5_round_u16x8(sum_hi);
                                    let out_lo: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_low_u8(out_v),
                                            ),
                                        );
                                    let out_hi: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_high_u8(out_v),
                                            ),
                                        );
                                    let diff_lo: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vshrq_n_s16::<8>(
                                            core::arch::aarch64::vmulq_s16(
                                                core::arch::aarch64::vsubq_s16(out_lo, avg_lo),
                                                sharp_v,
                                            ),
                                        );
                                    let diff_hi: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vshrq_n_s16::<8>(
                                            core::arch::aarch64::vmulq_s16(
                                                core::arch::aarch64::vsubq_s16(out_hi, avg_hi),
                                                sharp_v,
                                            ),
                                        );
                                    let min_lo: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_low_u8(min_v),
                                            ),
                                        );
                                    let min_hi: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_high_u8(min_v),
                                            ),
                                        );
                                    let max_lo: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_low_u8(max_v),
                                            ),
                                        );
                                    let max_hi: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vreinterpretq_s16_u16(
                                            core::arch::aarch64::vmovl_u8(
                                                core::arch::aarch64::vget_high_u8(max_v),
                                            ),
                                        );
                                    let sh_lo: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vminq_s16(
                                            core::arch::aarch64::vmaxq_s16(
                                                core::arch::aarch64::vaddq_s16(out_lo, diff_lo),
                                                min_lo,
                                            ),
                                            max_lo,
                                        );
                                    let sh_hi: core::arch::aarch64::int16x8_t =
                                        core::arch::aarch64::vminq_s16(
                                            core::arch::aarch64::vmaxq_s16(
                                                core::arch::aarch64::vaddq_s16(out_hi, diff_hi),
                                                min_hi,
                                            ),
                                            max_hi,
                                        );
                                    let sharp_u8: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vcombine_u8(
                                            core::arch::aarch64::vqmovun_s16(sh_lo),
                                            core::arch::aarch64::vqmovun_s16(sh_hi),
                                        );
                                    let geom_u8: core::arch::aarch64::uint8x16_t =
                                        core::arch::aarch64::vreinterpretq_u8_u32(geom_mask_u32);
                                    out_v = core::arch::aarch64::vbslq_u8(geom_u8, sharp_u8, out_v);
                                }
                                let packed_v: core::arch::aarch64::uint8x16_t =
                                    core::arch::aarch64::vorrq_u8(out_v, alpha_ff);
                                core::arch::aarch64::vst1q_u8(out_row_ptr.add(dst_x * 4), packed_v);
                                core::arch::aarch64::vst1q_u8(
                                    next_hist_row_ptr.add(dst_x * 4),
                                    packed_v,
                                );
                                core::arch::aarch64::vst1q_f32(
                                    next_depth_row_ptr.add(dst_x),
                                    dil_v,
                                );
                                ray_sx += step_sx4;
                                ray_sy += step_sy4;
                                ray_cw += step_cw4;
                                sx_f += scale_x4;
                                dst_x += 4;
                            }
                        }
                        #[cfg(target_arch = "x86_64")]
                        // SAFETY: All source indices are clamped to `0..=src_w_max`, history indices are
                        // clamped to `0..=dst_w_max`/`0..=dst_h_max`, and row output slices are disjoint.
                        unsafe {
                            let lane_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_loadu_ps(lane_offsets.as_ptr());
                            let step_sx_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_mul_ps(
                                    lane_v,
                                    core::arch::x86_64::_mm_set1_ps(step_sc[0]),
                                );
                            let step_sy_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_mul_ps(
                                    lane_v,
                                    core::arch::x86_64::_mm_set1_ps(step_sc[1]),
                                );
                            let step_cw_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_mul_ps(
                                    lane_v,
                                    core::arch::x86_64::_mm_set1_ps(step_sc[2]),
                                );
                            let cam_sx_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(cam_sc[0]);
                            let cam_sy_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(cam_sc[1]);
                            let cam_cw_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(cam_sc[2]);
                            let eps_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(1.0e-6);
                            let cw_min_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(0.15);
                            let ones_v: core::arch::x86_64::__m128 =
                                core::arch::x86_64::_mm_set1_ps(1.0);
                            while dst_x + 4 <= dst_w {
                                let mut dil_arr: [f32; 4] = [0.0; 4];
                                let mut ix_arr: [usize; 4] = [0; 4];
                                let mut out_r4: [u32; 4] = [0; 4];
                                let mut out_g4: [u32; 4] = [0; 4];
                                let mut out_b4: [u32; 4] = [0; 4];
                                let mut lane_sx: f32 = sx_f;
                                for lane in 0..4 {
                                    let csx: f32 = lane_sx.clamp(0.0, src_w_max_f);
                                    let sx0: usize = csx as usize;
                                    let sx1: usize = (sx0 + 1).min(src_w_max);
                                    let wx_s: u64 = ((csx - (sx0 as f32)) * 256.0) as u64;
                                    let (sr, sg, sb): (u32, u32, u32) = Self::sample_swar_rows_ptr(
                                        src_ptr,
                                        (src_row0_b, src_row1_b, wy_src),
                                        (sx0 * 4, sx1 * 4, wx_s),
                                    );
                                    out_r4[lane] = sr;
                                    out_g4[lane] = sg;
                                    out_b4[lane] = sb;
                                    let ix: usize = ((csx + 0.5) as usize).min(src_w_max);
                                    ix_arr[lane] = ix;
                                    let lt_ix: usize = ix.saturating_sub(1);
                                    let rt_ix: usize = (ix + 1).min(src_w_max);
                                    dil_arr[lane] = (*depth_ptr.add(row_iy + ix))
                                        .max(*depth_ptr.add(row_up + ix))
                                        .max(*depth_ptr.add(row_dn + ix))
                                        .max(*depth_ptr.add(row_iy + lt_ix))
                                        .max(*depth_ptr.add(row_iy + rt_ix));
                                    lane_sx += scale_x;
                                }
                                let dil_v: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_loadu_ps(dil_arr.as_ptr());
                                let geom_mask: core::arch::x86_64::__m128 =
                                    core::arch::x86_64::_mm_cmpgt_ps(dil_v, eps_v);
                                if core::arch::x86_64::_mm_movemask_ps(geom_mask) == 0 {
                                    let quad_bytes: [u8; 16] = [
                                        out_r4[0] as u8,
                                        out_g4[0] as u8,
                                        out_b4[0] as u8,
                                        255,
                                        out_r4[1] as u8,
                                        out_g4[1] as u8,
                                        out_b4[1] as u8,
                                        255,
                                        out_r4[2] as u8,
                                        out_g4[2] as u8,
                                        out_b4[2] as u8,
                                        255,
                                        out_r4[3] as u8,
                                        out_g4[3] as u8,
                                        out_b4[3] as u8,
                                        255,
                                    ];
                                    let packed_v: core::arch::x86_64::__m128i =
                                        core::arch::x86_64::_mm_loadu_si128(
                                            quad_bytes.as_ptr().cast(),
                                        );
                                    core::arch::x86_64::_mm_storeu_si128(
                                        out_row_ptr.add(dst_x * 4).cast(),
                                        packed_v,
                                    );
                                    core::arch::x86_64::_mm_storeu_si128(
                                        next_hist_row_ptr.add(dst_x * 4).cast(),
                                        packed_v,
                                    );
                                    core::arch::x86_64::_mm_storeu_ps(
                                        next_depth_row_ptr.add(dst_x),
                                        dil_v,
                                    );
                                    ray_sx += step_sx4;
                                    ray_sy += step_sy4;
                                    ray_cw += step_cw4;
                                    sx_f += scale_x4;
                                    dst_x += 4;
                                    continue;
                                }
                                let mut ok_bits: i32 = 0;
                                let mut pox_arr: [f32; 4] = [0.0; 4];
                                let mut poy_arr: [f32; 4] = [0.0; 4];
                                if has_hist {
                                    let rsx_v: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_add_ps(
                                            core::arch::x86_64::_mm_set1_ps(ray_sx),
                                            step_sx_v,
                                        );
                                    let rsy_v: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_add_ps(
                                            core::arch::x86_64::_mm_set1_ps(ray_sy),
                                            step_sy_v,
                                        );
                                    let rcw_v: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_add_ps(
                                            core::arch::x86_64::_mm_set1_ps(ray_cw),
                                            step_cw_v,
                                        );
                                    let cw_v: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_add_ps(
                                            rcw_v,
                                            core::arch::x86_64::_mm_mul_ps(cam_cw_v, dil_v),
                                        );
                                    let cw_ok: core::arch::x86_64::__m128 =
                                        core::arch::x86_64::_mm_and_ps(
                                            geom_mask,
                                            core::arch::x86_64::_mm_cmpgt_ps(
                                                cw_v,
                                                core::arch::x86_64::_mm_mul_ps(dil_v, cw_min_v),
                                            ),
                                        );
                                    ok_bits = core::arch::x86_64::_mm_movemask_ps(cw_ok);
                                    if ok_bits != 0 {
                                        let safe_cw: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_or_ps(
                                                core::arch::x86_64::_mm_and_ps(cw_ok, cw_v),
                                                core::arch::x86_64::_mm_andnot_ps(cw_ok, ones_v),
                                            );
                                        let inv_cw_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_div_ps(ones_v, safe_cw);
                                        let pox_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_mul_ps(
                                                core::arch::x86_64::_mm_add_ps(
                                                    rsx_v,
                                                    core::arch::x86_64::_mm_mul_ps(cam_sx_v, dil_v),
                                                ),
                                                inv_cw_v,
                                            );
                                        let poy_v: core::arch::x86_64::__m128 =
                                            core::arch::x86_64::_mm_mul_ps(
                                                core::arch::x86_64::_mm_add_ps(
                                                    rsy_v,
                                                    core::arch::x86_64::_mm_mul_ps(cam_sy_v, dil_v),
                                                ),
                                                inv_cw_v,
                                            );
                                        core::arch::x86_64::_mm_storeu_ps(
                                            pox_arr.as_mut_ptr(),
                                            pox_v,
                                        );
                                        core::arch::x86_64::_mm_storeu_ps(
                                            poy_arr.as_mut_ptr(),
                                            poy_v,
                                        );
                                    }
                                }
                                let mut quad_bytes: [u8; 16] = [255; 16];
                                for lane in 0..4 {
                                    let mut out_r: u32 = out_r4[lane];
                                    let mut out_g: u32 = out_g4[lane];
                                    let mut out_b: u32 = out_b4[lane];
                                    let d_cur: f32 = dil_arr[lane];
                                    if d_cur > 1.0e-6 {
                                        let ix: usize = ix_arr[lane];
                                        let lt_ix: usize = ix.saturating_sub(1);
                                        let rt_ix: usize = (ix + 1).min(src_w_max);
                                        let p0: u32 = src_ptr
                                            .add((row_iy + ix) * 4)
                                            .cast::<u32>()
                                            .read_unaligned()
                                            .to_le();
                                        let p1: u32 = src_ptr
                                            .add((row_up + ix) * 4)
                                            .cast::<u32>()
                                            .read_unaligned()
                                            .to_le();
                                        let p2: u32 = src_ptr
                                            .add((row_dn + ix) * 4)
                                            .cast::<u32>()
                                            .read_unaligned()
                                            .to_le();
                                        let p3: u32 = src_ptr
                                            .add((row_iy + lt_ix) * 4)
                                            .cast::<u32>()
                                            .read_unaligned()
                                            .to_le();
                                        let p4: u32 = src_ptr
                                            .add((row_iy + rt_ix) * 4)
                                            .cast::<u32>()
                                            .read_unaligned()
                                            .to_le();
                                        let r0: u32 = p0 & 0xFF;
                                        let r1: u32 = p1 & 0xFF;
                                        let r2: u32 = p2 & 0xFF;
                                        let r3: u32 = p3 & 0xFF;
                                        let r4: u32 = p4 & 0xFF;
                                        let g0: u32 = (p0 >> 8) & 0xFF;
                                        let g1: u32 = (p1 >> 8) & 0xFF;
                                        let g2: u32 = (p2 >> 8) & 0xFF;
                                        let g3: u32 = (p3 >> 8) & 0xFF;
                                        let g4: u32 = (p4 >> 8) & 0xFF;
                                        let b0: u32 = (p0 >> 16) & 0xFF;
                                        let b1: u32 = (p1 >> 16) & 0xFF;
                                        let b2: u32 = (p2 >> 16) & 0xFF;
                                        let b3: u32 = (p3 >> 16) & 0xFF;
                                        let b4: u32 = (p4 >> 16) & 0xFF;
                                        let min_r: u32 = r0.min(r1).min(r2).min(r3).min(r4);
                                        let max_r: u32 = r0.max(r1).max(r2).max(r3).max(r4);
                                        let min_g: u32 = g0.min(g1).min(g2).min(g3).min(g4);
                                        let max_g: u32 = g0.max(g1).max(g2).max(g3).max(g4);
                                        let min_b: u32 = b0.min(b1).min(b2).min(b3).min(b4);
                                        let max_b: u32 = b0.max(b1).max(b2).max(b3).max(b4);
                                        if (ok_bits & (1 << lane)) != 0 {
                                            let prev_ox: f32 = pox_arr[lane];
                                            let prev_oy: f32 = poy_arr[lane];
                                            if (-0.5..=max_ox).contains(&prev_ox)
                                                && (-0.5..=max_oy).contains(&prev_oy)
                                            {
                                                let px_i: usize = ((prev_ox + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_w_max);
                                                let py_i: usize = ((prev_oy + 0.5).max(0.0)
                                                    as usize)
                                                    .min(dst_h_max);
                                                let prev_stored_inv_w: f32 =
                                                    *hist_depth_ptr.add(py_i * dst_w + px_i);
                                                if prev_stored_inv_w > 1.0e-6
                                                    && (d_cur - prev_stored_inv_w).abs()
                                                        <= d_cur.max(prev_stored_inv_w)
                                                            * TSR_DISOCCLUSION_REL_DEPTH
                                                {
                                                    let cx: f32 =
                                                        prev_ox.clamp(0.0, dst_w_max as f32);
                                                    let cy: f32 =
                                                        prev_oy.clamp(0.0, dst_h_max as f32);
                                                    let hx0: usize = cx as usize;
                                                    let hy0: usize = cy as usize;
                                                    let hx1: usize = (hx0 + 1).min(dst_w_max);
                                                    let hy1: usize = (hy0 + 1).min(dst_h_max);
                                                    let hwx: u64 =
                                                        ((cx - (hx0 as f32)) * 256.0) as u64;
                                                    let hwy: u64 =
                                                        ((cy - (hy0 as f32)) * 256.0) as u64;
                                                    let (hr, hg, hb): (u32, u32, u32) =
                                                        Self::sample_swar_rows_ptr(
                                                            hist_ptr,
                                                            (
                                                                hy0 * dst_row_bytes,
                                                                hy1 * dst_row_bytes,
                                                                hwy,
                                                            ),
                                                            (hx0 * 4, hx1 * 4, hwx),
                                                        );
                                                    let clamped_r: u32 = hr.clamp(min_r, max_r);
                                                    let clamped_g: u32 = hg.clamp(min_g, max_g);
                                                    let clamped_b: u32 = hb.clamp(min_b, max_b);
                                                    let motion_px: f32 = (prev_ox
                                                        - ((dst_x + lane) as f32))
                                                        .abs()
                                                        .max((prev_oy - (dst_y as f32)).abs());
                                                    let motion_t: f32 =
                                                        (motion_px * 0.12).clamp(0.0, 1.0);
                                                    let hw: u32 = (delta_hist_w * motion_t
                                                        + base_hist_w)
                                                        as u32;
                                                    let cw_i: u32 = 256 - hw;
                                                    out_r =
                                                        (out_r * cw_i + clamped_r * hw + 128) >> 8;
                                                    out_g =
                                                        (out_g * cw_i + clamped_g * hw + 128) >> 8;
                                                    out_b =
                                                        (out_b * cw_i + clamped_b * hw + 128) >> 8;
                                                }
                                            }
                                        }
                                        if sharp_i32 > 1 {
                                            let avg_r: i32 =
                                                (((r0 + r1 + r2 + r3 + r4 + 2) * 52_429) >> 18)
                                                    as i32;
                                            let avg_g: i32 =
                                                (((g0 + g1 + g2 + g3 + g4 + 2) * 52_429) >> 18)
                                                    as i32;
                                            let avg_b: i32 =
                                                (((b0 + b1 + b2 + b3 + b4 + 2) * 52_429) >> 18)
                                                    as i32;
                                            let sr: i32 = (out_r as i32)
                                                + ((((out_r as i32) - avg_r) * sharp_i32) >> 8);
                                            let sg: i32 = (out_g as i32)
                                                + ((((out_g as i32) - avg_g) * sharp_i32) >> 8);
                                            let sb: i32 = (out_b as i32)
                                                + ((((out_b as i32) - avg_b) * sharp_i32) >> 8);
                                            out_r = sr.clamp(min_r as i32, max_r as i32) as u32;
                                            out_g = sg.clamp(min_g as i32, max_g as i32) as u32;
                                            out_b = sb.clamp(min_b as i32, max_b as i32) as u32;
                                        }
                                    }
                                    let lb: usize = lane * 4;
                                    quad_bytes[lb] = out_r as u8;
                                    quad_bytes[lb + 1] = out_g as u8;
                                    quad_bytes[lb + 2] = out_b as u8;
                                }
                                let packed_v: core::arch::x86_64::__m128i =
                                    core::arch::x86_64::_mm_loadu_si128(quad_bytes.as_ptr().cast());
                                core::arch::x86_64::_mm_storeu_si128(
                                    out_row_ptr.add(dst_x * 4).cast(),
                                    packed_v,
                                );
                                core::arch::x86_64::_mm_storeu_si128(
                                    next_hist_row_ptr.add(dst_x * 4).cast(),
                                    packed_v,
                                );
                                core::arch::x86_64::_mm_storeu_ps(
                                    next_depth_row_ptr.add(dst_x),
                                    dil_v,
                                );
                                ray_sx += step_sx4;
                                ray_sy += step_sy4;
                                ray_cw += step_cw4;
                                sx_f += scale_x4;
                                dst_x += 4;
                            }
                        }
                    }
                    while dst_x < dst_w {
                        let clamped_sx: f32 = sx_f.clamp(0.0, src_w_max_f);
                        let sx0: usize = clamped_sx as usize;
                        let sx1: usize = (sx0 + 1).min(src_w_max);
                        let wx_src: u64 = ((clamped_sx - (sx0 as f32)) * 256.0) as u64;
                        let (mut out_r, mut out_g, mut out_b): (u32, u32, u32) =
                            Self::sample_swar_rows(
                                src_rgba,
                                (src_row0_b, src_row1_b, wy_src),
                                (sx0 * 4, sx1 * 4, wx_src),
                            );
                        let ix: usize = ((clamped_sx + 0.5) as usize).min(src_w_max);
                        let c_idx: usize = row_iy + ix;
                        let up_idx: usize = row_up + ix;
                        let dn_idx: usize = row_dn + ix;
                        let lt_idx: usize = row_iy + ix.saturating_sub(1);
                        let rt_idx: usize = row_iy + (ix + 1).min(src_w_max);
                        let dilated_inv_w: f32 = src_depth[c_idx]
                            .max(src_depth[up_idx])
                            .max(src_depth[dn_idx])
                            .max(src_depth[lt_idx])
                            .max(src_depth[rt_idx]);
                        if dilated_inv_w > 1.0e-6 {
                            let oc: usize = c_idx * 4;
                            let ou: usize = up_idx * 4;
                            let od: usize = dn_idx * 4;
                            let ol: usize = lt_idx * 4;
                            let or: usize = rt_idx * 4;
                            let r0: u32 = src_rgba[oc] as u32;
                            let r1: u32 = src_rgba[ou] as u32;
                            let r2: u32 = src_rgba[od] as u32;
                            let r3: u32 = src_rgba[ol] as u32;
                            let r4: u32 = src_rgba[or] as u32;
                            let g0: u32 = src_rgba[oc + 1] as u32;
                            let g1: u32 = src_rgba[ou + 1] as u32;
                            let g2: u32 = src_rgba[od + 1] as u32;
                            let g3: u32 = src_rgba[ol + 1] as u32;
                            let g4: u32 = src_rgba[or + 1] as u32;
                            let b0: u32 = src_rgba[oc + 2] as u32;
                            let b1: u32 = src_rgba[ou + 2] as u32;
                            let b2: u32 = src_rgba[od + 2] as u32;
                            let b3: u32 = src_rgba[ol + 2] as u32;
                            let b4: u32 = src_rgba[or + 2] as u32;
                            let min_r: u32 = r0.min(r1).min(r2).min(r3).min(r4);
                            let max_r: u32 = r0.max(r1).max(r2).max(r3).max(r4);
                            let min_g: u32 = g0.min(g1).min(g2).min(g3).min(g4);
                            let max_g: u32 = g0.max(g1).max(g2).max(g3).max(g4);
                            let min_b: u32 = b0.min(b1).min(b2).min(b3).min(b4);
                            let max_b: u32 = b0.max(b1).max(b2).max(b3).max(b4);
                            if has_hist {
                                let cw: f32 = cam_sc[2] * dilated_inv_w + ray_cw;
                                if cw > 0.15 * dilated_inv_w {
                                    let inv_cw: f32 = 1.0 / cw;
                                    let prev_ox: f32 =
                                        (cam_sc[0] * dilated_inv_w + ray_sx) * inv_cw;
                                    let prev_oy: f32 =
                                        (cam_sc[1] * dilated_inv_w + ray_sy) * inv_cw;
                                    if (-0.5..=max_ox).contains(&prev_ox)
                                        && (-0.5..=max_oy).contains(&prev_oy)
                                    {
                                        let px_i: usize =
                                            ((prev_ox + 0.5).max(0.0) as usize).min(dst_w_max);
                                        let py_i: usize =
                                            ((prev_oy + 0.5).max(0.0) as usize).min(dst_h_max);
                                        let prev_stored_inv_w: f32 =
                                            hist_depth_ref[py_i * dst_w + px_i];
                                        if prev_stored_inv_w > 1.0e-6
                                            && (dilated_inv_w - prev_stored_inv_w).abs()
                                                <= dilated_inv_w.max(prev_stored_inv_w)
                                                    * TSR_DISOCCLUSION_REL_DEPTH
                                        {
                                            let (hr, hg, hb): (u32, u32, u32) =
                                                Self::sample_rgba_bilinear_swar(
                                                    hist_rgba_ref,
                                                    (dst_w, dst_h),
                                                    (prev_ox, prev_oy),
                                                );
                                            let clamped_r: u32 = hr.clamp(min_r, max_r);
                                            let clamped_g: u32 = hg.clamp(min_g, max_g);
                                            let clamped_b: u32 = hb.clamp(min_b, max_b);
                                            let motion_px: f32 = (prev_ox - (dst_x as f32))
                                                .abs()
                                                .max((prev_oy - (dst_y as f32)).abs());
                                            let motion_t: f32 = (motion_px * 0.12).clamp(0.0, 1.0);
                                            let hw: u32 =
                                                (delta_hist_w * motion_t + base_hist_w) as u32;
                                            let cw_i: u32 = 256 - hw;
                                            out_r = (out_r * cw_i + clamped_r * hw + 128) >> 8;
                                            out_g = (out_g * cw_i + clamped_g * hw + 128) >> 8;
                                            out_b = (out_b * cw_i + clamped_b * hw + 128) >> 8;
                                        }
                                    }
                                }
                            }
                            if sharp_i32 > 1 {
                                let avg_r: i32 =
                                    (((r0 + r1 + r2 + r3 + r4 + 2) * 52_429) >> 18) as i32;
                                let avg_g: i32 =
                                    (((g0 + g1 + g2 + g3 + g4 + 2) * 52_429) >> 18) as i32;
                                let avg_b: i32 =
                                    (((b0 + b1 + b2 + b3 + b4 + 2) * 52_429) >> 18) as i32;
                                let sr: i32 =
                                    (out_r as i32) + ((((out_r as i32) - avg_r) * sharp_i32) >> 8);
                                let sg: i32 =
                                    (out_g as i32) + ((((out_g as i32) - avg_g) * sharp_i32) >> 8);
                                let sb: i32 =
                                    (out_b as i32) + ((((out_b as i32) - avg_b) * sharp_i32) >> 8);
                                out_r = sr.clamp(min_r as i32, max_r as i32) as u32;
                                out_g = sg.clamp(min_g as i32, max_g as i32) as u32;
                                out_b = sb.clamp(min_b as i32, max_b as i32) as u32;
                            }
                        }
                        let dst_idx: usize = row_out + dst_x;
                        let out_off: usize = dst_idx * 4;
                        let packed: [u8; 4] = [out_r as u8, out_g as u8, out_b as u8, 255];
                        // SAFETY: `parallel_for_ranges` partitions `0..dst_h` into strictly disjoint rows;
                        // `out_rgba` and `next_history_rgba` have capacity `>= dst_bytes` and `next_inv_w` has length `dst_pixels`.
                        unsafe {
                            out_base
                                .as_mut_ptr::<u8>()
                                .add(out_off)
                                .cast::<[u8; 4]>()
                                .write(packed);
                            next_hist_base
                                .as_mut_ptr::<u8>()
                                .add(out_off)
                                .cast::<[u8; 4]>()
                                .write(packed);
                            *next_depth_base.as_mut_ptr::<f32>().add(dst_idx) = dilated_inv_w;
                        }
                        ray_sx += step_sc[0];
                        ray_sy += step_sc[1];
                        ray_cw += step_sc[2];
                        sx_f += scale_x;
                        dst_x += 1;
                    }
                }
            });
            // SAFETY: Every byte in `0..dst_bytes` was initialized by disjoint row bands above.
            unsafe {
                out_rgba.set_len(dst_bytes);
            }
            swap(history_rgba, next_history_rgba);
            swap(history_inv_w, next_inv_w);
        }
        self.set_prev_view_projection(params.get_view_projection());
        self.set_has_history(true);
        self.set_accumulated_frames(self.get_accumulated_frames().saturating_add(1));
    }
}

/// Default 60Hz `AdaptiveFrameGovernor`.
impl Default for AdaptiveFrameGovernor {
    /// Creates a 60Hz frame pacing telemetry governor locked to native `[1.00, 1.00]` resolution scale.
    ///
    /// # Returns
    ///
    /// - `Self` - Default frame pacing governor.
    fn default() -> Self {
        Self::for_target_hz(60.0)
    }
}

/// Damped PI + asymmetric hysteresis frame-time stabilization for `AdaptiveFrameGovernor`.
impl AdaptiveFrameGovernor {
    /// Creates a closed-loop `AdaptiveFrameGovernor` targeting `target_hz` (`30.0..=1000.0` Hz).
    ///
    /// # Arguments
    ///
    /// - `f32` - Desired display refresh rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized closed-loop frame governor.
    #[must_use]
    pub fn for_target_hz(target_hz: f32) -> Self {
        let clamped_hz: f32 = if target_hz.is_finite() {
            target_hz.max(30.0)
        } else {
            60.0
        };
        let budget_ms: f32 = 1000.0 / clamped_hz;
        Self {
            target_hz: clamped_hz,
            min_scale: TSR_MIN_SCALE,
            max_scale: TSR_MAX_SCALE,
            current_scale: 1.0,
            rt_stride_bias: 0,
            lod_bias: 1.0,
            ema_frame_ms: budget_ms * 0.75,
            ema_jitter_ms: 0.0,
            p99_est_ms: budget_ms * 0.85,
            last_frame_ms: budget_ms * 0.75,
            under_budget_streak: 0,
            over_budget_streak: 0,
            hysteresis_frames: GOVERNOR_DEFAULT_HYSTERESIS_FRAMES,
            total_frames: 0,
        }
    }

    /// Configures TSR resolution scale bounds `(min_scale, max_scale)` clamped to native `>= 1.0` so visual fidelity never silently downgrades.
    ///
    /// # Arguments
    ///
    /// - `f32` - Minimum resolution scale (floored at `1.0..=4.0`).
    /// - `f32` - Maximum resolution scale (`min_scale..=4.0`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated governor.
    #[must_use]
    pub fn with_scale_bounds(mut self, min_scale: f32, max_scale: f32) -> Self {
        let lo: f32 = if min_scale.is_finite() {
            min_scale.clamp(1.0, 4.0)
        } else {
            1.0
        };
        let hi: f32 = if max_scale.is_finite() {
            max_scale.clamp(lo, 4.0)
        } else {
            lo
        };
        self.set_min_scale(lo);
        self.set_max_scale(hi);
        self.set_current_scale(self.get_current_scale().clamp(lo, hi));
        self
    }

    /// Observes the completed `frame_ms` duration and updates smoothed pacing telemetry without silently lowering `config` resolution, LOD bias, or RT probe stride.
    ///
    /// # Arguments
    ///
    /// - `f32` - Measured frame duration in milliseconds.
    /// - `&mut RenderQualityConfig` - Active quality configuration preserved intact with zero silent degradation.
    ///
    /// # Returns
    ///
    /// - `FramePacingTelemetry3D` - Live pacing, utilization, and stability diagnostics.
    pub fn record_frame(
        &mut self,
        frame_ms: f32,
        config: &mut RenderQualityConfig,
    ) -> FramePacingTelemetry3D {
        let safe_ms: f32 = if frame_ms.is_finite() {
            frame_ms.clamp(0.05, 250.0)
        } else {
            16.67
        };
        let target_hz: f32 = self.get_target_hz().max(30.0);
        let budget_ms: f32 = 1000.0 / target_hz;
        let frames: u64 = self.get_total_frames();
        let next_ema: f32 = if frames == 0 {
            safe_ms
        } else {
            self.get_ema_frame_ms() * 0.82 + safe_ms * 0.18
        };
        let delta_jitter: f32 = if frames == 0 {
            0.0
        } else {
            (safe_ms - self.get_last_frame_ms()).abs()
        };
        let next_jitter: f32 = if frames == 0 {
            0.0
        } else {
            self.get_ema_jitter_ms() * 0.85 + delta_jitter * 0.15
        };
        let prev_p99: f32 = self.get_p99_est_ms();
        let next_p99: f32 = if safe_ms > prev_p99 {
            prev_p99 * 0.65 + safe_ms * 0.35
        } else {
            prev_p99 * 0.96 + safe_ms * 0.04
        };
        self.set_ema_frame_ms(next_ema);
        self.set_ema_jitter_ms(next_jitter);
        self.set_p99_est_ms(next_p99);
        self.set_last_frame_ms(safe_ms);
        self.set_total_frames(frames.saturating_add(1));
        let over_hard: bool = safe_ms > budget_ms * 1.06 || next_ema > budget_ms * 1.01;
        let under_safe: bool = safe_ms < budget_ms * 0.84 && next_ema < budget_ms * 0.78;
        if over_hard {
            self.set_under_budget_streak(0);
            self.set_over_budget_streak(self.get_over_budget_streak().saturating_add(1));
        } else if under_safe {
            self.set_over_budget_streak(0);
            self.set_under_budget_streak(self.get_under_budget_streak().saturating_add(1));
        } else {
            self.set_over_budget_streak(0);
            self.set_under_budget_streak(0);
        }
        let native_scale: f32 = self.get_min_scale().max(1.0);
        self.set_current_scale(native_scale);
        self.set_rt_stride_bias(0);
        self.set_lod_bias(config.get_lod_bias());
        let util: f32 = next_ema / budget_ms.max(0.01);
        let jitter_penalty: f32 = (next_jitter / budget_ms.max(0.01)).clamp(0.0, 1.0);
        let overrun_penalty: f32 = (util - 1.0).clamp(0.0, 1.0);
        let stability: f32 = (1.0 - jitter_penalty * 0.65 - overrun_penalty * 0.55).clamp(0.0, 1.0);
        FramePacingTelemetry3D {
            budget_ms,
            ema_frame_ms: next_ema,
            p99_est_ms: next_p99,
            budget_utilization: util,
            effective_resolution_scale: self.get_current_scale(),
            effective_rt_stride_bias: 0,
            effective_lod_bias: self.get_lod_bias(),
            stability_score: stability,
        }
    }
}
