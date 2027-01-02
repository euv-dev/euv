use super::*;

/// Compact hot-geometry ray intersection kernel for `BvhGeomTri`.
impl BvhGeomTri {
    /// Extracts compact 36-byte hot geometry from a `BvhTriangle`.
    ///
    /// # Arguments
    ///
    /// - `&BvhTriangle` - Source world-space triangle.
    ///
    /// # Returns
    ///
    /// - `Self` - L1-cache-compact triangle geometry.
    #[must_use]
    pub(crate) fn from_triangle(tri: &BvhTriangle) -> Self {
        let v0: Vec3 = tri.get_v0();
        let e1: Vec3 = tri.get_edge1();
        let e2: Vec3 = tri.get_edge2();
        Self {
            v0: [v0.get_x(), v0.get_y(), v0.get_z()],
            e1: [e1.get_x(), e1.get_y(), e1.get_z()],
            e2: [e2.get_x(), e2.get_y(), e2.get_z()],
        }
    }

    /// Deferred-division Möller–Trumbore ray-triangle test avoiding division on rejected triangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compact triangle geometry reference.
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Unit ray direction.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Parametric hit distance if intersected.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_raw(
        &self,
        origin: Vec3,
        dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<f32> {
        let Self { v0, e1, e2 } = self;
        let dx: f32 = dir.get_x();
        let dy: f32 = dir.get_y();
        let dz: f32 = dir.get_z();
        let hx: f32 = dy * e2[2] - dz * e2[1];
        let hy: f32 = dz * e2[0] - dx * e2[2];
        let hz: f32 = dx * e2[1] - dy * e2[0];
        let det: f32 = e1[0] * hx + e1[1] * hy + e1[2] * hz;
        let sx: f32 = origin.get_x() - v0[0];
        let sy: f32 = origin.get_y() - v0[1];
        let sz: f32 = origin.get_z() - v0[2];
        if det > 1e-6 {
            let u_raw: f32 = sx * hx + sy * hy + sz * hz;
            if u_raw < 0.0 || u_raw > det {
                return None;
            }
            let qx: f32 = sy * e1[2] - sz * e1[1];
            let qy: f32 = sz * e1[0] - sx * e1[2];
            let qz: f32 = sx * e1[1] - sy * e1[0];
            let v_raw: f32 = dx * qx + dy * qy + dz * qz;
            if v_raw < 0.0 || u_raw + v_raw > det {
                return None;
            }
            let t_raw: f32 = e2[0] * qx + e2[1] * qy + e2[2] * qz;
            if t_raw <= t_min * det || t_raw >= t_max * det {
                return None;
            }
            Some(t_raw / det)
        } else if det < -1e-6 {
            let u_raw: f32 = sx * hx + sy * hy + sz * hz;
            if u_raw > 0.0 || u_raw < det {
                return None;
            }
            let qx: f32 = sy * e1[2] - sz * e1[1];
            let qy: f32 = sz * e1[0] - sx * e1[2];
            let qz: f32 = sx * e1[1] - sy * e1[0];
            let v_raw: f32 = dx * qx + dy * qy + dz * qz;
            if v_raw > 0.0 || u_raw + v_raw < det {
                return None;
            }
            let t_raw: f32 = e2[0] * qx + e2[1] * qy + e2[2] * qz;
            if t_raw >= t_min * det || t_raw <= t_max * det {
                return None;
            }
            Some(t_raw / det)
        } else {
            None
        }
    }

    /// Zero-division occlusion-only Möller–Trumbore test for shadow rays within `(t_min, t_max)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Compact triangle geometry reference.
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Unit ray direction.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the ray intersects this triangle within `(t_min, t_max)`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_any_raw(
        &self,
        origin: Vec3,
        dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> bool {
        let Self { v0, e1, e2 } = self;
        let dx: f32 = dir.get_x();
        let dy: f32 = dir.get_y();
        let dz: f32 = dir.get_z();
        let hx: f32 = dy * e2[2] - dz * e2[1];
        let hy: f32 = dz * e2[0] - dx * e2[2];
        let hz: f32 = dx * e2[1] - dy * e2[0];
        let det: f32 = e1[0] * hx + e1[1] * hy + e1[2] * hz;
        let sx: f32 = origin.get_x() - v0[0];
        let sy: f32 = origin.get_y() - v0[1];
        let sz: f32 = origin.get_z() - v0[2];
        if det > 1e-6 {
            let u_raw: f32 = sx * hx + sy * hy + sz * hz;
            if u_raw < 0.0 || u_raw > det {
                return false;
            }
            let qx: f32 = sy * e1[2] - sz * e1[1];
            let qy: f32 = sz * e1[0] - sx * e1[2];
            let qz: f32 = sx * e1[1] - sy * e1[0];
            let v_raw: f32 = dx * qx + dy * qy + dz * qz;
            if v_raw < 0.0 || u_raw + v_raw > det {
                return false;
            }
            let t_raw: f32 = e2[0] * qx + e2[1] * qy + e2[2] * qz;
            t_raw > t_min * det && t_raw < t_max * det
        } else if det < -1e-6 {
            let u_raw: f32 = sx * hx + sy * hy + sz * hz;
            if u_raw > 0.0 || u_raw < det {
                return false;
            }
            let qx: f32 = sy * e1[2] - sz * e1[1];
            let qy: f32 = sz * e1[0] - sx * e1[2];
            let qz: f32 = sx * e1[1] - sy * e1[0];
            let v_raw: f32 = dx * qx + dy * qy + dz * qz;
            if v_raw > 0.0 || u_raw + v_raw < det {
                return false;
            }
            let t_raw: f32 = e2[0] * qx + e2[1] * qy + e2[2] * qz;
            t_raw < t_min * det && t_raw > t_max * det
        } else {
            false
        }
    }

    /// Tests a 4-ray coherent packet simultaneously against this single occluder triangle, returning a 4-bit hit mask.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Single triangle geometry reference.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `u8` - Bitmask of lanes `0..4` occluded by this triangle.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_any_packet4(&self, pkt: &RayPacket4, t_min: f32, t_max: f32) -> u8 {
        #[cfg(target_arch = "aarch64")]
        {
            let Self { v0, e1, e2 } = self;
            // SAFETY: NEON is mandatory on `aarch64`, and all inputs are valid 16-byte stack arrays.
            unsafe {
                let ox: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.ox.as_ptr());
                let oy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.oy.as_ptr());
                let oz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.oz.as_ptr());
                let dx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.dx.as_ptr());
                let dy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.dy.as_ptr());
                let dz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.dz.as_ptr());
                let e1x: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e1[0]);
                let e1y: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e1[1]);
                let e1z: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e1[2]);
                let e2x: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e2[0]);
                let e2y: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e2[1]);
                let e2z: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(e2[2]);
                let hx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dy, e2z),
                    core::arch::aarch64::vmulq_f32(dz, e2y),
                );
                let hy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dz, e2x),
                    core::arch::aarch64::vmulq_f32(dx, e2z),
                );
                let hz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dx, e2y),
                    core::arch::aarch64::vmulq_f32(dy, e2x),
                );
                let det: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(e1x, hx),
                        core::arch::aarch64::vmulq_f32(e1y, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(e1z, hz),
                );
                let sign_bits: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vreinterpretq_u32_f32(det),
                    core::arch::aarch64::vdupq_n_u32(0x8000_0000),
                );
                let ad: core::arch::aarch64::float32x4_t = core::arch::aarch64::vabsq_f32(det);
                let sx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vsubq_f32(ox, core::arch::aarch64::vdupq_n_f32(v0[0]));
                let sy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vsubq_f32(oy, core::arch::aarch64::vdupq_n_f32(v0[1]));
                let sz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vsubq_f32(oz, core::arch::aarch64::vdupq_n_f32(v0[2]));
                let u_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(sx, hx),
                        core::arch::aarch64::vmulq_f32(sy, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(sz, hz),
                );
                let su: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(u_raw),
                        sign_bits,
                    ));
                let qx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sy, e1z),
                    core::arch::aarch64::vmulq_f32(sz, e1y),
                );
                let qy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sz, e1x),
                    core::arch::aarch64::vmulq_f32(sx, e1z),
                );
                let qz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sx, e1y),
                    core::arch::aarch64::vmulq_f32(sy, e1x),
                );
                let v_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(dx, qx),
                        core::arch::aarch64::vmulq_f32(dy, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(dz, qz),
                );
                let sv: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(v_raw),
                        sign_bits,
                    ));
                let t_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(e2x, qx),
                        core::arch::aarch64::vmulq_f32(e2y, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(e2z, qz),
                );
                let node_style: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(t_raw),
                        sign_bits,
                    ));
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let m0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcgtq_f32(ad, core::arch::aarch64::vdupq_n_f32(1e-6));
                let m1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(su, zero);
                let m2: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(sv, zero);
                let m3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcleq_f32(core::arch::aarch64::vaddq_f32(su, sv), ad);
                let m4: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgtq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(t_min), ad),
                );
                let m5: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcltq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(t_max), ad),
                );
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vandq_u32(
                        core::arch::aarch64::vandq_u32(m0, m1),
                        core::arch::aarch64::vandq_u32(m2, m3),
                    ),
                    core::arch::aarch64::vandq_u32(m4, m5),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                let mask: u32 = core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                ));
                mask as u8
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            let Self { v0, e1, e2 } = self;
            // SAFETY: SSE2 is mandatory on `x86_64`, and all inputs are valid 16-byte stack arrays.
            unsafe {
                let ox: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.ox.as_ptr());
                let oy: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.oy.as_ptr());
                let oz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.oz.as_ptr());
                let dx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.dx.as_ptr());
                let dy: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.dy.as_ptr());
                let dz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.dz.as_ptr());
                let e1x: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e1[0]);
                let e1y: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e1[1]);
                let e1z: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e1[2]);
                let e2x: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e2[0]);
                let e2y: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e2[1]);
                let e2z: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(e2[2]);
                let hx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dy, e2z),
                    core::arch::x86_64::_mm_mul_ps(dz, e2y),
                );
                let hy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dz, e2x),
                    core::arch::x86_64::_mm_mul_ps(dx, e2z),
                );
                let hz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dx, e2y),
                    core::arch::x86_64::_mm_mul_ps(dy, e2x),
                );
                let det: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(e1x, hx),
                        core::arch::x86_64::_mm_mul_ps(e1y, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(e1z, hz),
                );
                let sign_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let sign_bits: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_and_ps(det, sign_mask);
                let ad: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_andnot_ps(sign_mask, det);
                let sx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_sub_ps(ox, core::arch::x86_64::_mm_set1_ps(v0[0]));
                let sy: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_sub_ps(oy, core::arch::x86_64::_mm_set1_ps(v0[1]));
                let sz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_sub_ps(oz, core::arch::x86_64::_mm_set1_ps(v0[2]));
                let u_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(sx, hx),
                        core::arch::x86_64::_mm_mul_ps(sy, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(sz, hz),
                );
                let su: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(u_raw, sign_bits);
                let qx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sy, e1z),
                    core::arch::x86_64::_mm_mul_ps(sz, e1y),
                );
                let qy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sz, e1x),
                    core::arch::x86_64::_mm_mul_ps(sx, e1z),
                );
                let qz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sx, e1y),
                    core::arch::x86_64::_mm_mul_ps(sy, e1x),
                );
                let v_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(dx, qx),
                        core::arch::x86_64::_mm_mul_ps(dy, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(dz, qz),
                );
                let sv: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(v_raw, sign_bits);
                let t_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(e2x, qx),
                        core::arch::x86_64::_mm_mul_ps(e2y, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(e2z, qz),
                );
                let active_style: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(t_raw, sign_bits);
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_setzero_ps();
                let m0: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmpgt_ps(ad, core::arch::x86_64::_mm_set1_ps(1e-6));
                let m1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(su, zero);
                let m2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(sv, zero);
                let m3: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmple_ps(core::arch::x86_64::_mm_add_ps(su, sv), ad);
                let m4: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpgt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(t_min), ad),
                );
                let m5: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(t_max), ad),
                );
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_and_ps(
                        core::arch::x86_64::_mm_and_ps(m0, m1),
                        core::arch::x86_64::_mm_and_ps(m2, m3),
                    ),
                    core::arch::x86_64::_mm_and_ps(m4, m5),
                );
                core::arch::x86_64::_mm_movemask_ps(hit_v) as u8
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let Self { v0, e1, e2 } = self;
            // SAFETY: `wasm32` `simd128` is enabled at compile time, and all inputs are valid 16-byte stack arrays.
            unsafe {
                let ox: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.ox.as_ptr().cast());
                let oy: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.oy.as_ptr().cast());
                let oz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.oz.as_ptr().cast());
                let dx: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.dx.as_ptr().cast());
                let dy: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.dy.as_ptr().cast());
                let dz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.dz.as_ptr().cast());
                let e1x: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e1[0]);
                let e1y: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e1[1]);
                let e1z: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e1[2]);
                let e2x: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e2[0]);
                let e2y: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e2[1]);
                let e2z: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(e2[2]);
                let hx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dy, e2z),
                    core::arch::wasm32::f32x4_mul(dz, e2y),
                );
                let hy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dz, e2x),
                    core::arch::wasm32::f32x4_mul(dx, e2z),
                );
                let hz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dx, e2y),
                    core::arch::wasm32::f32x4_mul(dy, e2x),
                );
                let det: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(e1x, hx),
                        core::arch::wasm32::f32x4_mul(e1y, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(e1z, hz),
                );
                let sign_bits: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_and(det, core::arch::wasm32::u32x4_splat(0x8000_0000));
                let ad: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_abs(det);
                let sx: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_sub(ox, core::arch::wasm32::f32x4_splat(v0[0]));
                let sy: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_sub(oy, core::arch::wasm32::f32x4_splat(v0[1]));
                let sz: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_sub(oz, core::arch::wasm32::f32x4_splat(v0[2]));
                let u_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(sx, hx),
                        core::arch::wasm32::f32x4_mul(sy, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(sz, hz),
                );
                let su: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(u_raw, sign_bits);
                let qx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sy, e1z),
                    core::arch::wasm32::f32x4_mul(sz, e1y),
                );
                let qy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sz, e1x),
                    core::arch::wasm32::f32x4_mul(sx, e1z),
                );
                let qz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sx, e1y),
                    core::arch::wasm32::f32x4_mul(sy, e1x),
                );
                let v_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(dx, qx),
                        core::arch::wasm32::f32x4_mul(dy, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(dz, qz),
                );
                let sv: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(v_raw, sign_bits);
                let t_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(e2x, qx),
                        core::arch::wasm32::f32x4_mul(e2y, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(e2z, qz),
                );
                let state_val: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_xor(t_raw, sign_bits);
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let m0: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_gt(ad, core::arch::wasm32::f32x4_splat(1e-6));
                let m1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(su, zero);
                let m2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(sv, zero);
                let m3: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_le(core::arch::wasm32::f32x4_add(su, sv), ad);
                let m4: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_gt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(t_min), ad),
                );
                let m5: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_lt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(t_max), ad),
                );
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::v128_and(
                        core::arch::wasm32::v128_and(m0, m1),
                        core::arch::wasm32::v128_and(m2, m3),
                    ),
                    core::arch::wasm32::v128_and(m4, m5),
                );
                core::arch::wasm32::i32x4_bitmask(hit_v) as u8
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut mask: u8 = 0;
            for lane in 0..4 {
                if self.intersect_any_raw(
                    Vec3::new(pkt.ox[lane], pkt.oy[lane], pkt.oz[lane]),
                    Vec3::new(pkt.dx[lane], pkt.dy[lane], pkt.dz[lane]),
                    t_min,
                    t_max,
                ) {
                    mask |= 1_u8 << lane;
                }
            }
            mask
        }
    }
}

/// 4-wide Structure-of-Arrays SIMD Möller–Trumbore kernels for `BvhTri4`.
impl BvhTri4 {
    /// Packs up to 4 contiguous `BvhGeomTri` entries starting at `base_tri_idx` into one `BvhTri4` packet.
    ///
    /// # Arguments
    ///
    /// - `&[BvhGeomTri]` - Slice of 1..=4 source triangles.
    /// - `u32` - Global triangle index of `slice[0]` inside `Bvh3D::triangles`.
    ///
    /// # Returns
    ///
    /// - `Self` - Packed 4-wide SoA packet with zero-edge sentinel padding for trailing lanes.
    #[must_use]
    pub(crate) fn from_geom_chunk(slice: &[BvhGeomTri], base_tri_idx: u32) -> Self {
        let mut v0x: [f32; 4] = [0.0; 4];
        let mut v0y: [f32; 4] = [0.0; 4];
        let mut v0z: [f32; 4] = [0.0; 4];
        let mut e1x: [f32; 4] = [0.0; 4];
        let mut e1y: [f32; 4] = [0.0; 4];
        let mut e1z: [f32; 4] = [0.0; 4];
        let mut e2x: [f32; 4] = [0.0; 4];
        let mut e2y: [f32; 4] = [0.0; 4];
        let mut e2z: [f32; 4] = [0.0; 4];
        let mut tri_indices: [u32; 4] = [u32::MAX; 4];
        for (lane, tri) in slice.iter().take(4).enumerate() {
            v0x[lane] = tri.v0[0];
            v0y[lane] = tri.v0[1];
            v0z[lane] = tri.v0[2];
            e1x[lane] = tri.e1[0];
            e1y[lane] = tri.e1[1];
            e1z[lane] = tri.e1[2];
            e2x[lane] = tri.e2[0];
            e2y[lane] = tri.e2[1];
            e2z[lane] = tri.e2[2];
            tri_indices[lane] = base_tri_idx.wrapping_add(lane as u32);
        }
        Self {
            v0x,
            v0y,
            v0z,
            e1x,
            e1y,
            e1z,
            e2x,
            e2y,
            e2z,
            tri_indices,
        }
    }

    /// Tests all 4 triangles in parallel via explicit NEON/SSE2 SIMD (with scalar fallback) for any shadow/occlusion hit within `(t_min, t_max)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 4-wide SoA triangle packet.
    /// - `[f32; 3]` - Ray origin `(ox, oy, oz)`.
    /// - `[f32; 3]` - Unit ray direction `(dx, dy, dz)`.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `u32` - Global triangle index of the first occluding lane, or `u32::MAX` on miss.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_any_4(
        &self,
        orig: [f32; 3],
        dir: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> u32 {
        let Self {
            v0x,
            v0y,
            v0z,
            e1x,
            e1y,
            e1z,
            e2x,
            e2y,
            e2z,
            tri_indices,
        } = self;
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: `BvhTri4` is `#[repr(C, align(16))]` and NEON is mandatory on `aarch64`.
            let mask: u32 = unsafe {
                let ox: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[0]);
                let oy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[1]);
                let oz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[2]);
                let dx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[0]);
                let dy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[1]);
                let dz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[2]);
                let ve2x: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2x.as_ptr());
                let ve2y: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2y.as_ptr());
                let ve2z: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2z.as_ptr());
                let hx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dy, ve2z),
                    core::arch::aarch64::vmulq_f32(dz, ve2y),
                );
                let hy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dz, ve2x),
                    core::arch::aarch64::vmulq_f32(dx, ve2z),
                );
                let hz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dx, ve2y),
                    core::arch::aarch64::vmulq_f32(dy, ve2x),
                );
                let ve1x: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1x.as_ptr());
                let ve1y: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1y.as_ptr());
                let ve1z: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1z.as_ptr());
                let det: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(ve1x, hx),
                        core::arch::aarch64::vmulq_f32(ve1y, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(ve1z, hz),
                );
                let sign_bits: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vreinterpretq_u32_f32(det),
                    core::arch::aarch64::vdupq_n_u32(0x8000_0000),
                );
                let ad: core::arch::aarch64::float32x4_t = core::arch::aarch64::vabsq_f32(det);
                let sx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    ox,
                    core::arch::aarch64::vld1q_f32(v0x.as_ptr()),
                );
                let sy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    oy,
                    core::arch::aarch64::vld1q_f32(v0y.as_ptr()),
                );
                let sz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    oz,
                    core::arch::aarch64::vld1q_f32(v0z.as_ptr()),
                );
                let u_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(sx, hx),
                        core::arch::aarch64::vmulq_f32(sy, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(sz, hz),
                );
                let su: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(u_raw),
                        sign_bits,
                    ));
                let qx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sy, ve1z),
                    core::arch::aarch64::vmulq_f32(sz, ve1y),
                );
                let qy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sz, ve1x),
                    core::arch::aarch64::vmulq_f32(sx, ve1z),
                );
                let qz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sx, ve1y),
                    core::arch::aarch64::vmulq_f32(sy, ve1x),
                );
                let v_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(dx, qx),
                        core::arch::aarch64::vmulq_f32(dy, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(dz, qz),
                );
                let sv: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(v_raw),
                        sign_bits,
                    ));
                let t_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(ve2x, qx),
                        core::arch::aarch64::vmulq_f32(ve2y, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(ve2z, qz),
                );
                let node_style: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(t_raw),
                        sign_bits,
                    ));
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let m0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcgtq_f32(ad, core::arch::aarch64::vdupq_n_f32(1e-6));
                let m1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(su, zero);
                let m2: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(sv, zero);
                let m3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcleq_f32(core::arch::aarch64::vaddq_f32(su, sv), ad);
                let m4: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgtq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(t_min), ad),
                );
                let m5: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcltq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(t_max), ad),
                );
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vandq_u32(
                        core::arch::aarch64::vandq_u32(m0, m1),
                        core::arch::aarch64::vandq_u32(m2, m3),
                    ),
                    core::arch::aarch64::vandq_u32(m4, m5),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                ))
            };
            if mask != 0 {
                tri_indices[mask.trailing_zeros() as usize]
            } else {
                u32::MAX
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: SSE2 is mandatory on `x86_64` and `BvhTri4` is 16-byte aligned.
            let mask: i32 = unsafe {
                let ox: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[0]);
                let oy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[1]);
                let oz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[2]);
                let dx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[0]);
                let dy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[1]);
                let dz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[2]);
                let ve2x: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2x.as_ptr());
                let ve2y: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2y.as_ptr());
                let ve2z: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2z.as_ptr());
                let hx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dy, ve2z),
                    core::arch::x86_64::_mm_mul_ps(dz, ve2y),
                );
                let hy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dz, ve2x),
                    core::arch::x86_64::_mm_mul_ps(dx, ve2z),
                );
                let hz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dx, ve2y),
                    core::arch::x86_64::_mm_mul_ps(dy, ve2x),
                );
                let ve1x: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1x.as_ptr());
                let ve1y: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1y.as_ptr());
                let ve1z: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1z.as_ptr());
                let det: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(ve1x, hx),
                        core::arch::x86_64::_mm_mul_ps(ve1y, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(ve1z, hz),
                );
                let sign_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let sign_bits: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_and_ps(det, sign_mask);
                let ad: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_andnot_ps(sign_mask, det);
                let sx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    ox,
                    core::arch::x86_64::_mm_load_ps(v0x.as_ptr()),
                );
                let sy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    oy,
                    core::arch::x86_64::_mm_load_ps(v0y.as_ptr()),
                );
                let sz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    oz,
                    core::arch::x86_64::_mm_load_ps(v0z.as_ptr()),
                );
                let u_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(sx, hx),
                        core::arch::x86_64::_mm_mul_ps(sy, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(sz, hz),
                );
                let su: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(u_raw, sign_bits);
                let qx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sy, ve1z),
                    core::arch::x86_64::_mm_mul_ps(sz, ve1y),
                );
                let qy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sz, ve1x),
                    core::arch::x86_64::_mm_mul_ps(sx, ve1z),
                );
                let qz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sx, ve1y),
                    core::arch::x86_64::_mm_mul_ps(sy, ve1x),
                );
                let v_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(dx, qx),
                        core::arch::x86_64::_mm_mul_ps(dy, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(dz, qz),
                );
                let sv: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(v_raw, sign_bits);
                let t_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(ve2x, qx),
                        core::arch::x86_64::_mm_mul_ps(ve2y, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(ve2z, qz),
                );
                let active_style: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(t_raw, sign_bits);
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_setzero_ps();
                let m0: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmpgt_ps(ad, core::arch::x86_64::_mm_set1_ps(1e-6));
                let m1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(su, zero);
                let m2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(sv, zero);
                let m3: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmple_ps(core::arch::x86_64::_mm_add_ps(su, sv), ad);
                let m4: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpgt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(t_min), ad),
                );
                let m5: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(t_max), ad),
                );
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_and_ps(
                        core::arch::x86_64::_mm_and_ps(m0, m1),
                        core::arch::x86_64::_mm_and_ps(m2, m3),
                    ),
                    core::arch::x86_64::_mm_and_ps(m4, m5),
                );
                core::arch::x86_64::_mm_movemask_ps(hit_v)
            };
            if mask != 0 {
                tri_indices[(mask as u32).trailing_zeros() as usize]
            } else {
                u32::MAX
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: `wasm32` `simd128` is enabled at compile time and `BvhTri4` is 16-byte aligned.
            let mask: u32 = unsafe {
                let ox: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[0]);
                let oy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[1]);
                let oz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[2]);
                let dx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[0]);
                let dy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[1]);
                let dz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[2]);
                let ve2x: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2x.as_ptr().cast());
                let ve2y: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2y.as_ptr().cast());
                let ve2z: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2z.as_ptr().cast());
                let hx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dy, ve2z),
                    core::arch::wasm32::f32x4_mul(dz, ve2y),
                );
                let hy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dz, ve2x),
                    core::arch::wasm32::f32x4_mul(dx, ve2z),
                );
                let hz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dx, ve2y),
                    core::arch::wasm32::f32x4_mul(dy, ve2x),
                );
                let ve1x: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1x.as_ptr().cast());
                let ve1y: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1y.as_ptr().cast());
                let ve1z: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1z.as_ptr().cast());
                let det: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(ve1x, hx),
                        core::arch::wasm32::f32x4_mul(ve1y, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(ve1z, hz),
                );
                let sign_bits: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_and(det, core::arch::wasm32::u32x4_splat(0x8000_0000));
                let ad: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_abs(det);
                let sx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    ox,
                    core::arch::wasm32::v128_load(v0x.as_ptr().cast()),
                );
                let sy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    oy,
                    core::arch::wasm32::v128_load(v0y.as_ptr().cast()),
                );
                let sz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    oz,
                    core::arch::wasm32::v128_load(v0z.as_ptr().cast()),
                );
                let u_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(sx, hx),
                        core::arch::wasm32::f32x4_mul(sy, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(sz, hz),
                );
                let su: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(u_raw, sign_bits);
                let qx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sy, ve1z),
                    core::arch::wasm32::f32x4_mul(sz, ve1y),
                );
                let qy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sz, ve1x),
                    core::arch::wasm32::f32x4_mul(sx, ve1z),
                );
                let qz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sx, ve1y),
                    core::arch::wasm32::f32x4_mul(sy, ve1x),
                );
                let v_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(dx, qx),
                        core::arch::wasm32::f32x4_mul(dy, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(dz, qz),
                );
                let sv: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(v_raw, sign_bits);
                let t_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(ve2x, qx),
                        core::arch::wasm32::f32x4_mul(ve2y, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(ve2z, qz),
                );
                let state_val: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_xor(t_raw, sign_bits);
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let m0: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_gt(ad, core::arch::wasm32::f32x4_splat(1e-6));
                let m1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(su, zero);
                let m2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(sv, zero);
                let m3: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_le(core::arch::wasm32::f32x4_add(su, sv), ad);
                let m4: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_gt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(t_min), ad),
                );
                let m5: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_lt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(t_max), ad),
                );
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::v128_and(
                        core::arch::wasm32::v128_and(m0, m1),
                        core::arch::wasm32::v128_and(m2, m3),
                    ),
                    core::arch::wasm32::v128_and(m4, m5),
                );
                core::arch::wasm32::i32x4_bitmask(hit_v) as u32
            };
            if mask != 0 {
                tri_indices[mask.trailing_zeros() as usize]
            } else {
                u32::MAX
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let ox: f32 = orig[0];
            let oy: f32 = orig[1];
            let oz: f32 = orig[2];
            let dx: f32 = dir[0];
            let dy: f32 = dir[1];
            let dz: f32 = dir[2];
            for item_index in 0..4 {
                let hx: f32 = dy * e2z[item_index] - dz * e2y[item_index];
                let hy: f32 = dz * e2x[item_index] - dx * e2z[item_index];
                let hz: f32 = dx * e2y[item_index] - dy * e2x[item_index];
                let det: f32 = (e1x[item_index] * hx + e1y[item_index] * hy) + e1z[item_index] * hz;
                let sign: f32 = 1.0_f32.copysign(det);
                let ad: f32 = det.abs();
                let sx: f32 = ox - v0x[item_index];
                let sy: f32 = oy - v0y[item_index];
                let sz: f32 = oz - v0z[item_index];
                let su: f32 = ((sx * hx + sy * hy) + sz * hz) * sign;
                let qx: f32 = sy * e1z[item_index] - sz * e1y[item_index];
                let qy: f32 = sz * e1x[item_index] - sx * e1z[item_index];
                let qz: f32 = sx * e1y[item_index] - sy * e1x[item_index];
                let sv: f32 = ((dx * qx + dy * qy) + dz * qz) * sign;
                let node_style_primary: f32 =
                    ((e2x[item_index] * qx + e2y[item_index] * qy) + e2z[item_index] * qz) * sign;
                let uv_ok: bool = su >= 0.0 && sv >= 0.0 && (su + sv) <= ad;
                let t_ok: bool = node_style_primary > t_min * ad && node_style_primary < t_max * ad;
                if ad > 1e-6 && uv_ok && t_ok {
                    return tri_indices[item_index];
                }
            }
            u32::MAX
        }
    }

    /// Tests all 4 triangles in parallel via explicit NEON/SSE2 SIMD (with scalar fallback) and updates `(best_t, best_idx)` on any closer hit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 4-wide SoA triangle packet.
    /// - `[f32; 3]` - Ray origin `(ox, oy, oz)`.
    /// - `[f32; 3]` - Unit ray direction `(dx, dy, dz)`.
    /// - `f32` - Minimum valid distance.
    /// - `&mut f32` - Closest hit distance tightened on hit.
    /// - `&mut usize` - Closest hit triangle index updated on hit.
    #[inline(always)]
    pub(crate) fn intersect_closest_4(
        &self,
        orig: [f32; 3],
        dir: [f32; 3],
        t_min: f32,
        best_t: &mut f32,
        best_idx: &mut usize,
    ) {
        let Self {
            v0x,
            v0y,
            v0z,
            e1x,
            e1y,
            e1z,
            e2x,
            e2y,
            e2z,
            tri_indices,
        } = self;
        let cur_max: f32 = *best_t;
        #[cfg(target_arch = "aarch64")]
        {
            let mut ad_arr: [f32; 4] = [0.0; 4];
            let mut st_arr: [f32; 4] = [0.0; 4];
            // SAFETY: `BvhTri4` is 16-byte aligned and NEON is mandatory on `aarch64`.
            let mask: u32 = unsafe {
                let ox: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[0]);
                let oy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[1]);
                let oz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(orig[2]);
                let dx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[0]);
                let dy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[1]);
                let dz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(dir[2]);
                let ve2x: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2x.as_ptr());
                let ve2y: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2y.as_ptr());
                let ve2z: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e2z.as_ptr());
                let hx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dy, ve2z),
                    core::arch::aarch64::vmulq_f32(dz, ve2y),
                );
                let hy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dz, ve2x),
                    core::arch::aarch64::vmulq_f32(dx, ve2z),
                );
                let hz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(dx, ve2y),
                    core::arch::aarch64::vmulq_f32(dy, ve2x),
                );
                let ve1x: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1x.as_ptr());
                let ve1y: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1y.as_ptr());
                let ve1z: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(e1z.as_ptr());
                let det: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(ve1x, hx),
                        core::arch::aarch64::vmulq_f32(ve1y, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(ve1z, hz),
                );
                let sign_bits: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vreinterpretq_u32_f32(det),
                    core::arch::aarch64::vdupq_n_u32(0x8000_0000),
                );
                let ad: core::arch::aarch64::float32x4_t = core::arch::aarch64::vabsq_f32(det);
                let sx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    ox,
                    core::arch::aarch64::vld1q_f32(v0x.as_ptr()),
                );
                let sy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    oy,
                    core::arch::aarch64::vld1q_f32(v0y.as_ptr()),
                );
                let sz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    oz,
                    core::arch::aarch64::vld1q_f32(v0z.as_ptr()),
                );
                let u_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(sx, hx),
                        core::arch::aarch64::vmulq_f32(sy, hy),
                    ),
                    core::arch::aarch64::vmulq_f32(sz, hz),
                );
                let su: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(u_raw),
                        sign_bits,
                    ));
                let qx: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sy, ve1z),
                    core::arch::aarch64::vmulq_f32(sz, ve1y),
                );
                let qy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sz, ve1x),
                    core::arch::aarch64::vmulq_f32(sx, ve1z),
                );
                let qz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vsubq_f32(
                    core::arch::aarch64::vmulq_f32(sx, ve1y),
                    core::arch::aarch64::vmulq_f32(sy, ve1x),
                );
                let v_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(dx, qx),
                        core::arch::aarch64::vmulq_f32(dy, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(dz, qz),
                );
                let sv: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(v_raw),
                        sign_bits,
                    ));
                let t_raw: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vaddq_f32(
                        core::arch::aarch64::vmulq_f32(ve2x, qx),
                        core::arch::aarch64::vmulq_f32(ve2y, qy),
                    ),
                    core::arch::aarch64::vmulq_f32(ve2z, qz),
                );
                let node_style: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vreinterpretq_f32_u32(core::arch::aarch64::veorq_u32(
                        core::arch::aarch64::vreinterpretq_u32_f32(t_raw),
                        sign_bits,
                    ));
                let zero: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(0.0);
                let m0: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcgtq_f32(ad, core::arch::aarch64::vdupq_n_f32(1e-6));
                let m1: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(su, zero);
                let m2: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgeq_f32(sv, zero);
                let m3: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vcleq_f32(core::arch::aarch64::vaddq_f32(su, sv), ad);
                let m4: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcgtq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(t_min), ad),
                );
                let m5: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vcltq_f32(
                    node_style,
                    core::arch::aarch64::vmulq_f32(core::arch::aarch64::vdupq_n_f32(cur_max), ad),
                );
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vandq_u32(
                        core::arch::aarch64::vandq_u32(m0, m1),
                        core::arch::aarch64::vandq_u32(m2, m3),
                    ),
                    core::arch::aarch64::vandq_u32(m4, m5),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                let hmask: u32 = core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                ));
                if hmask != 0 {
                    core::arch::aarch64::vst1q_f32(ad_arr.as_mut_ptr(), ad);
                    core::arch::aarch64::vst1q_f32(st_arr.as_mut_ptr(), node_style);
                }
                hmask
            };
            let mut rem: u32 = mask;
            while rem != 0 {
                let item_index: usize = rem.trailing_zeros() as usize;
                rem &= rem - 1;
                let blend_factor: f32 = st_arr[item_index] / ad_arr[item_index];
                if blend_factor < *best_t {
                    *best_t = blend_factor;
                    *best_idx = tri_indices[item_index] as usize;
                }
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            let mut ad_arr: [f32; 4] = [0.0; 4];
            let mut st_arr: [f32; 4] = [0.0; 4];
            // SAFETY: SSE2 is mandatory on `x86_64` and `BvhTri4` is 16-byte aligned.
            let mask: i32 = unsafe {
                let ox: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[0]);
                let oy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[1]);
                let oz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(orig[2]);
                let dx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[0]);
                let dy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[1]);
                let dz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(dir[2]);
                let ve2x: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2x.as_ptr());
                let ve2y: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2y.as_ptr());
                let ve2z: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e2z.as_ptr());
                let hx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dy, ve2z),
                    core::arch::x86_64::_mm_mul_ps(dz, ve2y),
                );
                let hy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dz, ve2x),
                    core::arch::x86_64::_mm_mul_ps(dx, ve2z),
                );
                let hz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(dx, ve2y),
                    core::arch::x86_64::_mm_mul_ps(dy, ve2x),
                );
                let ve1x: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1x.as_ptr());
                let ve1y: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1y.as_ptr());
                let ve1z: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_load_ps(e1z.as_ptr());
                let det: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(ve1x, hx),
                        core::arch::x86_64::_mm_mul_ps(ve1y, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(ve1z, hz),
                );
                let sign_mask: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(-0.0);
                let sign_bits: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_and_ps(det, sign_mask);
                let ad: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_andnot_ps(sign_mask, det);
                let sx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    ox,
                    core::arch::x86_64::_mm_load_ps(v0x.as_ptr()),
                );
                let sy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    oy,
                    core::arch::x86_64::_mm_load_ps(v0y.as_ptr()),
                );
                let sz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    oz,
                    core::arch::x86_64::_mm_load_ps(v0z.as_ptr()),
                );
                let u_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(sx, hx),
                        core::arch::x86_64::_mm_mul_ps(sy, hy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(sz, hz),
                );
                let su: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(u_raw, sign_bits);
                let qx: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sy, ve1z),
                    core::arch::x86_64::_mm_mul_ps(sz, ve1y),
                );
                let qy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sz, ve1x),
                    core::arch::x86_64::_mm_mul_ps(sx, ve1z),
                );
                let qz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_sub_ps(
                    core::arch::x86_64::_mm_mul_ps(sx, ve1y),
                    core::arch::x86_64::_mm_mul_ps(sy, ve1x),
                );
                let v_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(dx, qx),
                        core::arch::x86_64::_mm_mul_ps(dy, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(dz, qz),
                );
                let sv: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(v_raw, sign_bits);
                let t_raw: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_add_ps(
                        core::arch::x86_64::_mm_mul_ps(ve2x, qx),
                        core::arch::x86_64::_mm_mul_ps(ve2y, qy),
                    ),
                    core::arch::x86_64::_mm_mul_ps(ve2z, qz),
                );
                let active_style: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_xor_ps(t_raw, sign_bits);
                let zero: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_setzero_ps();
                let m0: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmpgt_ps(ad, core::arch::x86_64::_mm_set1_ps(1e-6));
                let m1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(su, zero);
                let m2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpge_ps(sv, zero);
                let m3: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_cmple_ps(core::arch::x86_64::_mm_add_ps(su, sv), ad);
                let m4: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmpgt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(t_min), ad),
                );
                let m5: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_cmplt_ps(
                    active_style,
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(cur_max), ad),
                );
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_and_ps(
                        core::arch::x86_64::_mm_and_ps(m0, m1),
                        core::arch::x86_64::_mm_and_ps(m2, m3),
                    ),
                    core::arch::x86_64::_mm_and_ps(m4, m5),
                );
                let hmask: i32 = core::arch::x86_64::_mm_movemask_ps(hit_v);
                if hmask != 0 {
                    core::arch::x86_64::_mm_storeu_ps(ad_arr.as_mut_ptr(), ad);
                    core::arch::x86_64::_mm_storeu_ps(st_arr.as_mut_ptr(), active_style);
                }
                hmask
            };
            let mut rem: u32 = mask as u32;
            while rem != 0 {
                let outer_index: usize = rem.trailing_zeros() as usize;
                rem &= rem - 1;
                let time_step: f32 = st_arr[outer_index] / ad_arr[outer_index];
                if time_step < *best_t {
                    *best_t = time_step;
                    *best_idx = tri_indices[outer_index] as usize;
                }
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let mut ad_arr: [f32; 4] = [0.0; 4];
            let mut st_arr: [f32; 4] = [0.0; 4];
            // SAFETY: `wasm32` `simd128` is enabled at compile time and `BvhTri4` is 16-byte aligned.
            let mask: u32 = unsafe {
                let ox: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[0]);
                let oy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[1]);
                let oz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(orig[2]);
                let dx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[0]);
                let dy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[1]);
                let dz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(dir[2]);
                let ve2x: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2x.as_ptr().cast());
                let ve2y: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2y.as_ptr().cast());
                let ve2z: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e2z.as_ptr().cast());
                let hx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dy, ve2z),
                    core::arch::wasm32::f32x4_mul(dz, ve2y),
                );
                let hy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dz, ve2x),
                    core::arch::wasm32::f32x4_mul(dx, ve2z),
                );
                let hz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(dx, ve2y),
                    core::arch::wasm32::f32x4_mul(dy, ve2x),
                );
                let ve1x: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1x.as_ptr().cast());
                let ve1y: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1y.as_ptr().cast());
                let ve1z: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(e1z.as_ptr().cast());
                let det: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(ve1x, hx),
                        core::arch::wasm32::f32x4_mul(ve1y, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(ve1z, hz),
                );
                let sign_bits: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_and(det, core::arch::wasm32::u32x4_splat(0x8000_0000));
                let ad: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_abs(det);
                let sx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    ox,
                    core::arch::wasm32::v128_load(v0x.as_ptr().cast()),
                );
                let sy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    oy,
                    core::arch::wasm32::v128_load(v0y.as_ptr().cast()),
                );
                let sz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    oz,
                    core::arch::wasm32::v128_load(v0z.as_ptr().cast()),
                );
                let u_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(sx, hx),
                        core::arch::wasm32::f32x4_mul(sy, hy),
                    ),
                    core::arch::wasm32::f32x4_mul(sz, hz),
                );
                let su: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(u_raw, sign_bits);
                let qx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sy, ve1z),
                    core::arch::wasm32::f32x4_mul(sz, ve1y),
                );
                let qy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sz, ve1x),
                    core::arch::wasm32::f32x4_mul(sx, ve1z),
                );
                let qz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_sub(
                    core::arch::wasm32::f32x4_mul(sx, ve1y),
                    core::arch::wasm32::f32x4_mul(sy, ve1x),
                );
                let v_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(dx, qx),
                        core::arch::wasm32::f32x4_mul(dy, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(dz, qz),
                );
                let sv: core::arch::wasm32::v128 = core::arch::wasm32::v128_xor(v_raw, sign_bits);
                let t_raw: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_add(
                        core::arch::wasm32::f32x4_mul(ve2x, qx),
                        core::arch::wasm32::f32x4_mul(ve2y, qy),
                    ),
                    core::arch::wasm32::f32x4_mul(ve2z, qz),
                );
                let state_val: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_xor(t_raw, sign_bits);
                let zero: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(0.0);
                let m0: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_gt(ad, core::arch::wasm32::f32x4_splat(1e-6));
                let m1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(su, zero);
                let m2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_ge(sv, zero);
                let m3: core::arch::wasm32::v128 =
                    core::arch::wasm32::f32x4_le(core::arch::wasm32::f32x4_add(su, sv), ad);
                let m4: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_gt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(t_min), ad),
                );
                let m5: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_lt(
                    state_val,
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(cur_max), ad),
                );
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::v128_and(
                        core::arch::wasm32::v128_and(m0, m1),
                        core::arch::wasm32::v128_and(m2, m3),
                    ),
                    core::arch::wasm32::v128_and(m4, m5),
                );
                let hmask: u32 = core::arch::wasm32::i32x4_bitmask(hit_v) as u32;
                if hmask != 0 {
                    core::arch::wasm32::v128_store(ad_arr.as_mut_ptr().cast(), ad);
                    core::arch::wasm32::v128_store(st_arr.as_mut_ptr().cast(), state_val);
                }
                hmask
            };
            let mut rem: u32 = mask;
            while rem != 0 {
                let step_index: usize = rem.trailing_zeros() as usize;
                rem &= rem - 1;
                let token_val: f32 = st_arr[step_index] / ad_arr[step_index];
                if token_val < *best_t {
                    *best_t = token_val;
                    *best_idx = tri_indices[step_index] as usize;
                }
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let ox: f32 = orig[0];
            let oy: f32 = orig[1];
            let oz: f32 = orig[2];
            let dx: f32 = dir[0];
            let dy: f32 = dir[1];
            let dz: f32 = dir[2];
            let mut ad_arr: [f32; 4] = [0.0; 4];
            let mut st_arr: [f32; 4] = [0.0; 4];
            let mut hits: [bool; 4] = [false; 4];
            for cursor_index in 0..4 {
                let hx: f32 = dy * e2z[cursor_index] - dz * e2y[cursor_index];
                let hy: f32 = dz * e2x[cursor_index] - dx * e2z[cursor_index];
                let hz: f32 = dx * e2y[cursor_index] - dy * e2x[cursor_index];
                let det: f32 =
                    (e1x[cursor_index] * hx + e1y[cursor_index] * hy) + e1z[cursor_index] * hz;
                let sign: f32 = 1.0_f32.copysign(det);
                let ad: f32 = det.abs();
                let sx: f32 = ox - v0x[cursor_index];
                let sy: f32 = oy - v0y[cursor_index];
                let sz: f32 = oz - v0z[cursor_index];
                let su: f32 = ((sx * hx + sy * hy) + sz * hz) * sign;
                let qx: f32 = sy * e1z[cursor_index] - sz * e1y[cursor_index];
                let qy: f32 = sz * e1x[cursor_index] - sx * e1z[cursor_index];
                let qz: f32 = sx * e1y[cursor_index] - sy * e1x[cursor_index];
                let sv: f32 = ((dx * qx + dy * qy) + dz * qz) * sign;
                let node_style_primary: f32 = ((e2x[cursor_index] * qx + e2y[cursor_index] * qy)
                    + e2z[cursor_index] * qz)
                    * sign;
                ad_arr[cursor_index] = ad;
                st_arr[cursor_index] = node_style_primary;
                let uv_ok: bool = su >= 0.0 && sv >= 0.0 && (su + sv) <= ad;
                let t_ok: bool =
                    node_style_primary > t_min * ad && node_style_primary < cur_max * ad;
                hits[cursor_index] = ad > 1e-6 && uv_ok && t_ok;
            }
            for item_index_primary in 0..4 {
                if hits[item_index_primary] {
                    let target_val: f32 = st_arr[item_index_primary] / ad_arr[item_index_primary];
                    if target_val < *best_t {
                        *best_t = target_val;
                        *best_idx = tri_indices[item_index_primary] as usize;
                    }
                }
            }
        }
    }
}

/// Scalar-register FMA ray-box slab kernel for 32-byte `BvhFlatNode`.
impl BvhFlatNode {
    /// Constructs a zeroed placeholder 32-byte flat node for sibling-pair slot reservation.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty placeholder flat node.
    #[inline(always)]
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            min: [0.0; 3],
            child_or_first: 0,
            max: [0.0; 3],
            tri_count: 0,
        }
    }

    /// Computes branchless FMA near-entry slab intersection distance, or `f32::INFINITY` on miss.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Minimum axis-aligned bounding box corner.
    /// - `[f32; 3]` - Maximum axis-aligned bounding box corner.
    /// - `[f32; 3]` - Precomputed safe reciprocal direction `(ix, iy, iz)`.
    /// - `[f32; 3]` - Precomputed negated origin-times-inverse `(-ox * ix, -oy * iy, -oz * iz)`.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `f32` - Near intersection distance if hit, or `f32::INFINITY` on miss.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_box_fma(
        min: [f32; 3],
        max: [f32; 3],
        inv: [f32; 3],
        neg_orig_inv: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> f32 {
        let tx1: f32 = min[0] * inv[0] + neg_orig_inv[0];
        let tx2: f32 = max[0] * inv[0] + neg_orig_inv[0];
        let mut tmin: f32 = t_min.max(tx1.min(tx2));
        let mut tmax: f32 = t_max.min(tx1.max(tx2));
        let ty1: f32 = min[1] * inv[1] + neg_orig_inv[1];
        let ty2: f32 = max[1] * inv[1] + neg_orig_inv[1];
        tmin = tmin.max(ty1.min(ty2));
        tmax = tmax.min(ty1.max(ty2));
        let tz1: f32 = min[2] * inv[2] + neg_orig_inv[2];
        let tz2: f32 = max[2] * inv[2] + neg_orig_inv[2];
        tmin = tmin.max(tz1.min(tz2));
        tmax = tmax.min(tz1.max(tz2));
        if tmax >= tmin && tmax >= 0.0 {
            tmin
        } else {
            f32::INFINITY
        }
    }
}

/// 4-wide SoA SIMD slab kernels for `Bvh4Node`.
impl Bvh4Node {
    /// Creates an empty placeholder `Bvh4Node` with degenerate bounds that never hit.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty 4-wide node.
    #[inline(always)]
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            min_x: [f32::INFINITY; 4],
            min_y: [f32::INFINITY; 4],
            min_z: [f32::INFINITY; 4],
            max_x: [f32::INFINITY; 4],
            max_y: [f32::INFINITY; 4],
            max_z: [f32::INFINITY; 4],
            child: [u32::MAX; 4],
            leaf_count: [0; 4],
            valid_count: 0,
            _pad: [0; 11],
        }
    }

    /// Tests a single ray simultaneously against all 4 child axis-aligned bounding boxes via NEON/SSE2 SIMD (with scalar fallback), returning `(t_near_4, 4_bit_hit_mask)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 4-wide BVH node.
    /// - `[f32; 3]` - Precomputed safe reciprocal direction.
    /// - `[f32; 3]` - Precomputed `-origin * inv_dir`.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `([f32; 4], u32)` - Entry distances for all 4 children and a 4-bit hit mask masked by `valid_count`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_4(
        &self,
        inv: [f32; 3],
        neg_orig_inv: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> ([f32; 4], u32) {
        let Self {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
            valid_count,
            ..
        } = self;
        let valid_mask: u32 = (1_u32 << (*valid_count as u32)) - 1;
        #[cfg(target_arch = "aarch64")]
        {
            let mut t_out: [f32; 4] = [f32::INFINITY; 4];
            // SAFETY: `Bvh4Node` is 64-byte aligned and NEON is mandatory on `aarch64`.
            let mask: u32 = unsafe {
                let ix: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(inv[0]);
                let iy: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(inv[1]);
                let iz: core::arch::aarch64::float32x4_t = core::arch::aarch64::vdupq_n_f32(inv[2]);
                let nx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(neg_orig_inv[0]);
                let ny: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(neg_orig_inv[1]);
                let nz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(neg_orig_inv[2]);
                let tx1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(min_x.as_ptr()),
                        ix,
                    ),
                    nx,
                );
                let tx2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(max_x.as_ptr()),
                        ix,
                    ),
                    nx,
                );
                let mut vmin: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vdupq_n_f32(t_min),
                    core::arch::aarch64::vminq_f32(tx1, tx2),
                );
                let mut vmax: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                    core::arch::aarch64::vdupq_n_f32(t_max),
                    core::arch::aarch64::vmaxq_f32(tx1, tx2),
                );
                let ty1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(min_y.as_ptr()),
                        iy,
                    ),
                    ny,
                );
                let ty2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(max_y.as_ptr()),
                        iy,
                    ),
                    ny,
                );
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(ty1, ty2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(ty1, ty2));
                let tz1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(min_z.as_ptr()),
                        iz,
                    ),
                    nz,
                );
                let tz2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vaddq_f32(
                    core::arch::aarch64::vmulq_f32(
                        core::arch::aarch64::vld1q_f32(max_z.as_ptr()),
                        iz,
                    ),
                    nz,
                );
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(tz1, tz2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(tz1, tz2));
                core::arch::aarch64::vst1q_f32(t_out.as_mut_ptr(), vmin);
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vcgeq_f32(vmax, vmin),
                    core::arch::aarch64::vcgeq_f32(vmax, core::arch::aarch64::vdupq_n_f32(0.0)),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                ))
            };
            (t_out, mask & valid_mask)
        }
        #[cfg(target_arch = "x86_64")]
        {
            let mut t_out: [f32; 4] = [f32::INFINITY; 4];
            // SAFETY: SSE2 is mandatory on `x86_64` and `Bvh4Node` is 64-byte aligned.
            let mask: i32 = unsafe {
                let ix: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(inv[0]);
                let iy: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(inv[1]);
                let iz: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_set1_ps(inv[2]);
                let nx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(neg_orig_inv[0]);
                let ny: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(neg_orig_inv[1]);
                let nz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_set1_ps(neg_orig_inv[2]);
                let tx1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(min_x.as_ptr()),
                        ix,
                    ),
                    nx,
                );
                let tx2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(max_x.as_ptr()),
                        ix,
                    ),
                    nx,
                );
                let mut vmin: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_set1_ps(t_min),
                    core::arch::x86_64::_mm_min_ps(tx1, tx2),
                );
                let mut vmax: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                    core::arch::x86_64::_mm_set1_ps(t_max),
                    core::arch::x86_64::_mm_max_ps(tx1, tx2),
                );
                let ty1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(min_y.as_ptr()),
                        iy,
                    ),
                    ny,
                );
                let ty2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(max_y.as_ptr()),
                        iy,
                    ),
                    ny,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(ty1, ty2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(ty1, ty2));
                let tz1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(min_z.as_ptr()),
                        iz,
                    ),
                    nz,
                );
                let tz2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(
                        core::arch::x86_64::_mm_load_ps(max_z.as_ptr()),
                        iz,
                    ),
                    nz,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(tz1, tz2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(tz1, tz2));
                core::arch::x86_64::_mm_storeu_ps(t_out.as_mut_ptr(), vmin);
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_cmpge_ps(vmax, vmin),
                    core::arch::x86_64::_mm_cmpge_ps(vmax, core::arch::x86_64::_mm_setzero_ps()),
                );
                core::arch::x86_64::_mm_movemask_ps(hit_v)
            };
            (t_out, (mask as u32) & valid_mask)
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            let mut t_out: [f32; 4] = [f32::INFINITY; 4];
            // SAFETY: `wasm32` `simd128` is enabled at compile time and `Bvh4Node` is 64-byte aligned.
            let mask: u32 = unsafe {
                let ix: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(inv[0]);
                let iy: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(inv[1]);
                let iz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(inv[2]);
                let nx: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(neg_orig_inv[0]);
                let ny: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(neg_orig_inv[1]);
                let nz: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_splat(neg_orig_inv[2]);
                let tx1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(min_x.as_ptr().cast()),
                        ix,
                    ),
                    nx,
                );
                let tx2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(max_x.as_ptr().cast()),
                        ix,
                    ),
                    nx,
                );
                let mut vmin: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::f32x4_splat(t_min),
                    core::arch::wasm32::f32x4_pmin(tx1, tx2),
                );
                let mut vmax: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                    core::arch::wasm32::f32x4_splat(t_max),
                    core::arch::wasm32::f32x4_pmax(tx1, tx2),
                );
                let ty1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(min_y.as_ptr().cast()),
                        iy,
                    ),
                    ny,
                );
                let ty2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(max_y.as_ptr().cast()),
                        iy,
                    ),
                    ny,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(ty1, ty2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(ty1, ty2));
                let tz1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(min_z.as_ptr().cast()),
                        iz,
                    ),
                    nz,
                );
                let tz2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(
                        core::arch::wasm32::v128_load(max_z.as_ptr().cast()),
                        iz,
                    ),
                    nz,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(tz1, tz2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(tz1, tz2));
                core::arch::wasm32::v128_store(t_out.as_mut_ptr().cast(), vmin);
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::f32x4_ge(vmax, vmin),
                    core::arch::wasm32::f32x4_ge(vmax, core::arch::wasm32::f32x4_splat(0.0)),
                );
                core::arch::wasm32::i32x4_bitmask(hit_v) as u32
            };
            (t_out, mask & valid_mask)
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut t_out: [f32; 4] = [f32::INFINITY; 4];
            let mut mask: u32 = 0;
            let count: usize = *valid_count as usize;
            for char_item in 0..count {
                let blend_factor: f32 = BvhFlatNode::intersect_box_fma(
                    [min_x[char_item], min_y[char_item], min_z[char_item]],
                    [max_x[char_item], max_y[char_item], max_z[char_item]],
                    inv,
                    neg_orig_inv,
                    t_min,
                    t_max,
                );
                t_out[char_item] = blend_factor;
                if blend_factor.is_finite() {
                    mask |= 1_u32 << char_item;
                }
            }
            (t_out, mask & valid_mask)
        }
    }

    /// Tests a coherent 4-ray packet against child slot `lane` simultaneously, returning a 4-bit hit mask across the 4 rays.
    ///
    /// # Arguments
    /// Tests all 4 packet rays against a single world/local axis-aligned bounding box in one SIMD pass, returning a 4-bit hit mask.
    ///
    /// # Arguments
    ///
    /// - `[f32; 3]` - Minimum corner `[min_x, min_y, min_z]`.
    /// - `[f32; 3]` - Maximum corner `[max_x, max_y, max_z]`.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `&[[f32; 4]; 3]` - Precomputed `-origin * inv_dir` across `[x, y, z]` for all 4 rays.
    /// - `f32` - Minimum valid distance.
    /// - `[f32; 4]` - Per-ray maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `u8` - 4-bit mask of rays intersecting the axis-aligned bounding box within `[t_min, t_max_4[r]]`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_bounds_packet4(
        bmin: [f32; 3],
        bmax: [f32; 3],
        pkt: &RayPacket4,
        neg_oi: &[[f32; 4]; 3],
        t_min: f32,
        t_max_4: [f32; 4],
    ) -> u8 {
        let bx0: f32 = bmin[0];
        let by0: f32 = bmin[1];
        let bz0: f32 = bmin[2];
        let bx1: f32 = bmax[0];
        let by1: f32 = bmax[1];
        let bz1: f32 = bmax[2];
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: NEON is mandatory on `aarch64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.ix.as_ptr());
                let iy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iy.as_ptr());
                let iz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iz.as_ptr());
                let nx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[0].as_ptr());
                let ny: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[1].as_ptr());
                let nz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[2].as_ptr());
                let tx1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nx, core::arch::aarch64::vdupq_n_f32(bx0), ix);
                let tx2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nx, core::arch::aarch64::vdupq_n_f32(bx1), ix);
                let mut vmin: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vdupq_n_f32(t_min),
                    core::arch::aarch64::vminq_f32(tx1, tx2),
                );
                let mut vmax: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                    core::arch::aarch64::vld1q_f32(t_max_4.as_ptr()),
                    core::arch::aarch64::vmaxq_f32(tx1, tx2),
                );
                let ty1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(ny, core::arch::aarch64::vdupq_n_f32(by0), iy);
                let ty2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(ny, core::arch::aarch64::vdupq_n_f32(by1), iy);
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(ty1, ty2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(ty1, ty2));
                let tz1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nz, core::arch::aarch64::vdupq_n_f32(bz0), iz);
                let tz2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nz, core::arch::aarch64::vdupq_n_f32(bz1), iz);
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(tz1, tz2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(tz1, tz2));
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vcgeq_f32(vmax, vmin),
                    core::arch::aarch64::vcgeq_f32(vmax, core::arch::aarch64::vdupq_n_f32(0.0)),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                )) as u8
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: SSE2 is mandatory on `x86_64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.ix.as_ptr());
                let iy: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.iy.as_ptr());
                let iz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.iz.as_ptr());
                let nx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[0].as_ptr());
                let ny: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[1].as_ptr());
                let nz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[2].as_ptr());
                let tx1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bx0), ix),
                    nx,
                );
                let tx2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bx1), ix),
                    nx,
                );
                let mut vmin: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_set1_ps(t_min),
                    core::arch::x86_64::_mm_min_ps(tx1, tx2),
                );
                let mut vmax: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                    core::arch::x86_64::_mm_loadu_ps(t_max_4.as_ptr()),
                    core::arch::x86_64::_mm_max_ps(tx1, tx2),
                );
                let ty1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(by0), iy),
                    ny,
                );
                let ty2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(by1), iy),
                    ny,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(ty1, ty2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(ty1, ty2));
                let tz1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bz0), iz),
                    nz,
                );
                let tz2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bz1), iz),
                    nz,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(tz1, tz2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(tz1, tz2));
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_cmpge_ps(vmax, vmin),
                    core::arch::x86_64::_mm_cmpge_ps(vmax, core::arch::x86_64::_mm_setzero_ps()),
                );
                core::arch::x86_64::_mm_movemask_ps(hit_v) as u8
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: `wasm32` `simd128` is enabled at compile time and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.ix.as_ptr().cast());
                let iy: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.iy.as_ptr().cast());
                let iz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.iz.as_ptr().cast());
                let nx: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[0].as_ptr().cast());
                let ny: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[1].as_ptr().cast());
                let nz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[2].as_ptr().cast());
                let tx1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bx0), ix),
                    nx,
                );
                let tx2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bx1), ix),
                    nx,
                );
                let mut vmin: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::f32x4_splat(t_min),
                    core::arch::wasm32::f32x4_pmin(tx1, tx2),
                );
                let mut vmax: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                    core::arch::wasm32::v128_load(t_max_4.as_ptr().cast()),
                    core::arch::wasm32::f32x4_pmax(tx1, tx2),
                );
                let ty1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(by0), iy),
                    ny,
                );
                let ty2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(by1), iy),
                    ny,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(ty1, ty2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(ty1, ty2));
                let tz1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bz0), iz),
                    nz,
                );
                let tz2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bz1), iz),
                    nz,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(tz1, tz2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(tz1, tz2));
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::f32x4_ge(vmax, vmin),
                    core::arch::wasm32::f32x4_ge(vmax, core::arch::wasm32::f32x4_splat(0.0)),
                );
                core::arch::wasm32::i32x4_bitmask(hit_v) as u8
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut mask: u8 = 0;
            for red_val in 0..4 {
                let blend_factor: f32 = BvhFlatNode::intersect_box_fma(
                    [bx0, by0, bz0],
                    [bx1, by1, bz1],
                    [pkt.ix[red_val], pkt.iy[red_val], pkt.iz[red_val]],
                    [neg_oi[0][red_val], neg_oi[1][red_val], neg_oi[2][red_val]],
                    t_min,
                    t_max_4[red_val],
                );
                if blend_factor.is_finite() {
                    mask |= 1_u8 << red_val;
                }
            }
            mask
        }
    }

    /// Tests all 4 packet rays against child `lane` in a single SIMD pass, returning a 4-bit hit mask.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 4-wide BVH node.
    /// - `usize` - Child lane index `0..4`.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `&[[f32; 4]; 3]` - Precomputed `-origin * inv_dir` across `[x, y, z]` for all 4 rays.
    /// - `f32` - Minimum valid distance.
    /// - `[f32; 4]` - Per-ray maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `u8` - 4-bit mask of rays intersecting child `lane`.
    #[cfg(not(target_arch = "aarch64"))]
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_child_packet4(
        &self,
        lane: usize,
        pkt: &RayPacket4,
        neg_oi: &[[f32; 4]; 3],
        t_min: f32,
        t_max_4: [f32; 4],
    ) -> u8 {
        let Self {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
            ..
        } = self;
        Self::intersect_bounds_packet4(
            [min_x[lane], min_y[lane], min_z[lane]],
            [max_x[lane], max_y[lane], max_z[lane]],
            pkt,
            neg_oi,
            t_min,
            t_max_4,
        )
    }

    /// Tests all 4 packet rays against child `lane` in a single SIMD pass, returning `(hit_mask, min_t_near)` for near-to-far BVH ordering and stack pruning.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 4-wide BVH node.
    /// - `usize` - Child lane index `0..4`.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `&[[f32; 4]; 3]` - Precomputed `-origin * inv_dir` across `[x, y, z]` for all 4 rays.
    /// - `f32` - Minimum valid distance.
    /// - `[f32; 4]` - Per-ray maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `(u8, f32)` - 4-bit mask of intersecting rays and minimum entry `t_near` among hitting lanes.
    #[cfg(not(target_arch = "aarch64"))]
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_child_packet4_near(
        &self,
        lane: usize,
        pkt: &RayPacket4,
        neg_oi: &[[f32; 4]; 3],
        t_min: f32,
        t_max_4: [f32; 4],
    ) -> (u8, f32) {
        let Self {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
            ..
        } = self;
        let bx0: f32 = min_x[lane];
        let by0: f32 = min_y[lane];
        let bz0: f32 = min_z[lane];
        let bx1: f32 = max_x[lane];
        let by1: f32 = max_y[lane];
        let bz1: f32 = max_z[lane];
        #[cfg(target_arch = "aarch64")]
        {
            // SAFETY: NEON is mandatory on `aarch64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.ix.as_ptr());
                let iy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iy.as_ptr());
                let iz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iz.as_ptr());
                let nx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[0].as_ptr());
                let ny: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[1].as_ptr());
                let nz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[2].as_ptr());
                let tx1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nx, core::arch::aarch64::vdupq_n_f32(bx0), ix);
                let tx2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nx, core::arch::aarch64::vdupq_n_f32(bx1), ix);
                let mut vmin: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                    core::arch::aarch64::vdupq_n_f32(t_min),
                    core::arch::aarch64::vminq_f32(tx1, tx2),
                );
                let mut vmax: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                    core::arch::aarch64::vld1q_f32(t_max_4.as_ptr()),
                    core::arch::aarch64::vmaxq_f32(tx1, tx2),
                );
                let ty1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(ny, core::arch::aarch64::vdupq_n_f32(by0), iy);
                let ty2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(ny, core::arch::aarch64::vdupq_n_f32(by1), iy);
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(ty1, ty2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(ty1, ty2));
                let tz1: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nz, core::arch::aarch64::vdupq_n_f32(bz0), iz);
                let tz2: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vfmaq_f32(nz, core::arch::aarch64::vdupq_n_f32(bz1), iz);
                vmin =
                    core::arch::aarch64::vmaxq_f32(vmin, core::arch::aarch64::vminq_f32(tz1, tz2));
                vmax =
                    core::arch::aarch64::vminq_f32(vmax, core::arch::aarch64::vmaxq_f32(tz1, tz2));
                let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                    core::arch::aarch64::vcgeq_f32(vmax, vmin),
                    core::arch::aarch64::vcgeq_f32(vmax, core::arch::aarch64::vdupq_n_f32(0.0)),
                );
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                let mask: u8 = core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                    hit_v,
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr()),
                )) as u8;
                if mask == 0 {
                    return (0, f32::INFINITY);
                }
                let masked_t: core::arch::aarch64::float32x4_t = core::arch::aarch64::vbslq_f32(
                    hit_v,
                    vmin,
                    core::arch::aarch64::vdupq_n_f32(f32::INFINITY),
                );
                let min_t: f32 = core::arch::aarch64::vminvq_f32(masked_t);
                (mask, min_t)
            }
        }
        #[cfg(target_arch = "x86_64")]
        {
            // SAFETY: SSE2 is mandatory on `x86_64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.ix.as_ptr());
                let iy: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.iy.as_ptr());
                let iz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(pkt.iz.as_ptr());
                let nx: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[0].as_ptr());
                let ny: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[1].as_ptr());
                let nz: core::arch::x86_64::__m128 =
                    core::arch::x86_64::_mm_loadu_ps(neg_oi[2].as_ptr());
                let tx1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bx0), ix),
                    nx,
                );
                let tx2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bx1), ix),
                    nx,
                );
                let mut vmin: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_max_ps(
                    core::arch::x86_64::_mm_set1_ps(t_min),
                    core::arch::x86_64::_mm_min_ps(tx1, tx2),
                );
                let mut vmax: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_min_ps(
                    core::arch::x86_64::_mm_loadu_ps(t_max_4.as_ptr()),
                    core::arch::x86_64::_mm_max_ps(tx1, tx2),
                );
                let ty1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(by0), iy),
                    ny,
                );
                let ty2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(by1), iy),
                    ny,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(ty1, ty2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(ty1, ty2));
                let tz1: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bz0), iz),
                    nz,
                );
                let tz2: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_add_ps(
                    core::arch::x86_64::_mm_mul_ps(core::arch::x86_64::_mm_set1_ps(bz1), iz),
                    nz,
                );
                vmin =
                    core::arch::x86_64::_mm_max_ps(vmin, core::arch::x86_64::_mm_min_ps(tz1, tz2));
                vmax =
                    core::arch::x86_64::_mm_min_ps(vmax, core::arch::x86_64::_mm_max_ps(tz1, tz2));
                let hit_v: core::arch::x86_64::__m128 = core::arch::x86_64::_mm_and_ps(
                    core::arch::x86_64::_mm_cmpge_ps(vmax, vmin),
                    core::arch::x86_64::_mm_cmpge_ps(vmax, core::arch::x86_64::_mm_setzero_ps()),
                );
                let mask: u8 = core::arch::x86_64::_mm_movemask_ps(hit_v) as u8;
                if mask == 0 {
                    return (0, f32::INFINITY);
                }
                let mut t_arr: [f32; 4] = [0.0; 4];
                core::arch::x86_64::_mm_storeu_ps(t_arr.as_mut_ptr(), vmin);
                let mut min_t: f32 = f32::INFINITY;
                let mut matrix_elems: u8 = mask;
                while matrix_elems != 0 {
                    let red_val: usize = matrix_elems.trailing_zeros() as usize;
                    matrix_elems &= matrix_elems - 1;
                    min_t = min_t.min(t_arr[red_val]);
                }
                (mask, min_t)
            }
        }
        #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
        {
            // SAFETY: `wasm32` `simd128` is enabled at compile time and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.ix.as_ptr().cast());
                let iy: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.iy.as_ptr().cast());
                let iz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(pkt.iz.as_ptr().cast());
                let nx: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[0].as_ptr().cast());
                let ny: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[1].as_ptr().cast());
                let nz: core::arch::wasm32::v128 =
                    core::arch::wasm32::v128_load(neg_oi[2].as_ptr().cast());
                let tx1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bx0), ix),
                    nx,
                );
                let tx2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bx1), ix),
                    nx,
                );
                let mut vmin: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmax(
                    core::arch::wasm32::f32x4_splat(t_min),
                    core::arch::wasm32::f32x4_pmin(tx1, tx2),
                );
                let mut vmax: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_pmin(
                    core::arch::wasm32::v128_load(t_max_4.as_ptr().cast()),
                    core::arch::wasm32::f32x4_pmax(tx1, tx2),
                );
                let ty1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(by0), iy),
                    ny,
                );
                let ty2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(by1), iy),
                    ny,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(ty1, ty2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(ty1, ty2));
                let tz1: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bz0), iz),
                    nz,
                );
                let tz2: core::arch::wasm32::v128 = core::arch::wasm32::f32x4_add(
                    core::arch::wasm32::f32x4_mul(core::arch::wasm32::f32x4_splat(bz1), iz),
                    nz,
                );
                vmin =
                    core::arch::wasm32::f32x4_pmax(vmin, core::arch::wasm32::f32x4_pmin(tz1, tz2));
                vmax =
                    core::arch::wasm32::f32x4_pmin(vmax, core::arch::wasm32::f32x4_pmax(tz1, tz2));
                let hit_v: core::arch::wasm32::v128 = core::arch::wasm32::v128_and(
                    core::arch::wasm32::f32x4_ge(vmax, vmin),
                    core::arch::wasm32::f32x4_ge(vmax, core::arch::wasm32::f32x4_splat(0.0)),
                );
                let mask: u8 = core::arch::wasm32::i32x4_bitmask(hit_v) as u8;
                if mask == 0 {
                    return (0, f32::INFINITY);
                }
                let masked_t: core::arch::wasm32::v128 = core::arch::wasm32::v128_bitselect(
                    vmin,
                    core::arch::wasm32::f32x4_splat(f32::INFINITY),
                    hit_v,
                );
                let t0: f32 = core::arch::wasm32::f32x4_extract_lane::<0>(masked_t);
                let t1: f32 = core::arch::wasm32::f32x4_extract_lane::<1>(masked_t);
                let t2: f32 = core::arch::wasm32::f32x4_extract_lane::<2>(masked_t);
                let t3: f32 = core::arch::wasm32::f32x4_extract_lane::<3>(masked_t);
                (mask, t0.min(t1).min(t2.min(t3)))
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        #[cfg(not(target_arch = "x86_64"))]
        #[cfg(not(all(target_arch = "wasm32", target_feature = "simd128")))]
        {
            let mut mask: u8 = 0;
            let mut min_t: f32 = f32::INFINITY;
            for radius_val in 0..4 {
                let blend_factor: f32 = BvhFlatNode::intersect_box_fma(
                    [bx0, by0, bz0],
                    [bx1, by1, bz1],
                    [pkt.ix[radius_val], pkt.iy[radius_val], pkt.iz[radius_val]],
                    [
                        neg_oi[0][radius_val],
                        neg_oi[1][radius_val],
                        neg_oi[2][radius_val],
                    ],
                    t_min,
                    t_max_4[radius_val],
                );
                if blend_factor.is_finite() {
                    mask |= 1_u8 << radius_val;
                    min_t = min_t.min(blend_factor);
                }
            }
            (mask, min_t)
        }
    }

    /// Intersects all `valid_count` children against a 4-ray packet in one hoisted SIMD pass, masking inactive lanes before returning per-child hit masks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wide BVH4 node reference.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `&[[f32; 4]; 3]` - Precomputed `-origin * inv_dir` across `[x, y, z]`.
    /// - `u8` - 4-bit active ray mask.
    /// - `f32` - Minimum valid ray distance.
    /// - `[f32; 4]` - Per-ray maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Per-child 4-bit hit masks intersected with `active_mask`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_children_packet4(
        &self,
        pkt: &RayPacket4,
        neg_oi: &[[f32; 4]; 3],
        active_mask: u8,
        t_min: f32,
        t_max_4: [f32; 4],
    ) -> [u8; 4] {
        let Self { valid_count, .. } = self;
        let vcnt: usize = *valid_count as usize;
        let mut masks: [u8; 4] = [0; 4];
        #[cfg(target_arch = "aarch64")]
        {
            let Self {
                min_x,
                min_y,
                min_z,
                max_x,
                max_y,
                max_z,
                ..
            } = self;
            // SAFETY: NEON is mandatory on `aarch64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.ix.as_ptr());
                let iy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iy.as_ptr());
                let iz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iz.as_ptr());
                let nx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[0].as_ptr());
                let ny: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[1].as_ptr());
                let nz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[2].as_ptr());
                let tmin_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(t_min);
                let tmax_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(t_max_4.as_ptr());
                let zero_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.0);
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                let lane_bits_v: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr());
                for c in 0..vcnt {
                    let tx1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nx,
                        core::arch::aarch64::vdupq_n_f32(min_x[c]),
                        ix,
                    );
                    let tx2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nx,
                        core::arch::aarch64::vdupq_n_f32(max_x[c]),
                        ix,
                    );
                    let mut vmin: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        tmin_v,
                        core::arch::aarch64::vminq_f32(tx1, tx2),
                    );
                    let mut vmax: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        tmax_v,
                        core::arch::aarch64::vmaxq_f32(tx1, tx2),
                    );
                    let ty1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        ny,
                        core::arch::aarch64::vdupq_n_f32(min_y[c]),
                        iy,
                    );
                    let ty2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        ny,
                        core::arch::aarch64::vdupq_n_f32(max_y[c]),
                        iy,
                    );
                    vmin = core::arch::aarch64::vmaxq_f32(
                        vmin,
                        core::arch::aarch64::vminq_f32(ty1, ty2),
                    );
                    vmax = core::arch::aarch64::vminq_f32(
                        vmax,
                        core::arch::aarch64::vmaxq_f32(ty1, ty2),
                    );
                    let tz1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nz,
                        core::arch::aarch64::vdupq_n_f32(min_z[c]),
                        iz,
                    );
                    let tz2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nz,
                        core::arch::aarch64::vdupq_n_f32(max_z[c]),
                        iz,
                    );
                    vmin = core::arch::aarch64::vmaxq_f32(
                        vmin,
                        core::arch::aarch64::vminq_f32(tz1, tz2),
                    );
                    vmax = core::arch::aarch64::vminq_f32(
                        vmax,
                        core::arch::aarch64::vmaxq_f32(tz1, tz2),
                    );
                    let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                        core::arch::aarch64::vcgeq_f32(vmax, vmin),
                        core::arch::aarch64::vcgeq_f32(vmax, zero_v),
                    );
                    masks[c] = (core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                        hit_v,
                        lane_bits_v,
                    )) as u8)
                        & active_mask;
                }
            }
            masks
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            for (c, slot) in masks.iter_mut().take(vcnt).enumerate() {
                *slot = self.intersect_child_packet4(c, pkt, neg_oi, t_min, t_max_4) & active_mask;
            }
            masks
        }
    }

    /// Intersects all `valid_count` children against a 4-ray packet with hoisted ray loads and active-lane masking before computing each child's closest `min_t`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Wide BVH4 node reference.
    /// - `&RayPacket4` - Coherent 4-ray packet.
    /// - `&[[f32; 4]; 3]` - Precomputed `-origin * inv_dir` across `[x, y, z]`.
    /// - `u8` - 4-bit active ray mask.
    /// - `f32` - Minimum valid ray distance.
    /// - `[f32; 4]` - Per-ray maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `([u8; 4], [f32; 4])` - Per-child active hit masks and minimum active entry distances `t_near`.
    #[inline(always)]
    #[must_use]
    pub(crate) fn intersect_children_packet4_near(
        &self,
        pkt: &RayPacket4,
        neg_oi: &[[f32; 4]; 3],
        active_mask: u8,
        t_min: f32,
        t_max_4: [f32; 4],
    ) -> ([u8; 4], [f32; 4]) {
        let Self { valid_count, .. } = self;
        let vcnt: usize = *valid_count as usize;
        let mut masks: [u8; 4] = [0; 4];
        let mut mins: [f32; 4] = [f32::INFINITY; 4];
        #[cfg(target_arch = "aarch64")]
        {
            let Self {
                min_x,
                min_y,
                min_z,
                max_x,
                max_y,
                max_z,
                ..
            } = self;
            // SAFETY: NEON is mandatory on `aarch64` and all slices are valid 16-byte stack arrays.
            unsafe {
                let ix: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.ix.as_ptr());
                let iy: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iy.as_ptr());
                let iz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(pkt.iz.as_ptr());
                let nx: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[0].as_ptr());
                let ny: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[1].as_ptr());
                let nz: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(neg_oi[2].as_ptr());
                let tmin_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(t_min);
                let tmax_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vld1q_f32(t_max_4.as_ptr());
                let zero_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(0.0);
                let inf_v: core::arch::aarch64::float32x4_t =
                    core::arch::aarch64::vdupq_n_f32(f32::INFINITY);
                let lane_bits: [u32; 4] = [1, 2, 4, 8];
                let lane_bits_v: core::arch::aarch64::uint32x4_t =
                    core::arch::aarch64::vld1q_u32(lane_bits.as_ptr());
                let active_u: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vtstq_u32(
                    lane_bits_v,
                    core::arch::aarch64::vdupq_n_u32(active_mask as u32),
                );
                for c in 0..vcnt {
                    let tx1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nx,
                        core::arch::aarch64::vdupq_n_f32(min_x[c]),
                        ix,
                    );
                    let tx2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nx,
                        core::arch::aarch64::vdupq_n_f32(max_x[c]),
                        ix,
                    );
                    let mut vmin: core::arch::aarch64::float32x4_t = core::arch::aarch64::vmaxq_f32(
                        tmin_v,
                        core::arch::aarch64::vminq_f32(tx1, tx2),
                    );
                    let mut vmax: core::arch::aarch64::float32x4_t = core::arch::aarch64::vminq_f32(
                        tmax_v,
                        core::arch::aarch64::vmaxq_f32(tx1, tx2),
                    );
                    let ty1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        ny,
                        core::arch::aarch64::vdupq_n_f32(min_y[c]),
                        iy,
                    );
                    let ty2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        ny,
                        core::arch::aarch64::vdupq_n_f32(max_y[c]),
                        iy,
                    );
                    vmin = core::arch::aarch64::vmaxq_f32(
                        vmin,
                        core::arch::aarch64::vminq_f32(ty1, ty2),
                    );
                    vmax = core::arch::aarch64::vminq_f32(
                        vmax,
                        core::arch::aarch64::vmaxq_f32(ty1, ty2),
                    );
                    let tz1: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nz,
                        core::arch::aarch64::vdupq_n_f32(min_z[c]),
                        iz,
                    );
                    let tz2: core::arch::aarch64::float32x4_t = core::arch::aarch64::vfmaq_f32(
                        nz,
                        core::arch::aarch64::vdupq_n_f32(max_z[c]),
                        iz,
                    );
                    vmin = core::arch::aarch64::vmaxq_f32(
                        vmin,
                        core::arch::aarch64::vminq_f32(tz1, tz2),
                    );
                    vmax = core::arch::aarch64::vminq_f32(
                        vmax,
                        core::arch::aarch64::vmaxq_f32(tz1, tz2),
                    );
                    let hit_v: core::arch::aarch64::uint32x4_t = core::arch::aarch64::vandq_u32(
                        active_u,
                        core::arch::aarch64::vandq_u32(
                            core::arch::aarch64::vcgeq_f32(vmax, vmin),
                            core::arch::aarch64::vcgeq_f32(vmax, zero_v),
                        ),
                    );
                    let mask: u8 = core::arch::aarch64::vaddvq_u32(core::arch::aarch64::vandq_u32(
                        hit_v,
                        lane_bits_v,
                    )) as u8;
                    masks[c] = mask;
                    if mask != 0 {
                        let masked_t: core::arch::aarch64::float32x4_t =
                            core::arch::aarch64::vbslq_f32(hit_v, vmin, inf_v);
                        mins[c] = core::arch::aarch64::vminvq_f32(masked_t);
                    }
                }
            }
            (masks, mins)
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            for c in 0..vcnt {
                let (raw_m, raw_t): (u8, f32) =
                    self.intersect_child_packet4_near(c, pkt, neg_oi, t_min, t_max_4);
                let masked: u8 = raw_m & active_mask;
                masks[c] = masked;
                if masked != 0 {
                    mins[c] = raw_t;
                }
            }
            (masks, mins)
        }
    }
}

/// 8-wide SoA AVX2 slab kernels for `Bvh8Node` on `x86_64`.
#[cfg(target_arch = "x86_64")]
/// Inherent implementation of [`Bvh8Node`].
impl Bvh8Node {
    /// Reads extended control register XCR0 via `XGETBV` after CPUID confirms `OSXSAVE`.
    ///
    /// # Returns
    ///
    /// - `u64` - XCR0 OS-enabled vector state mask.
    #[target_feature(enable = "xsave")]
    #[must_use]
    unsafe fn read_xcr0() -> u64 {
        // SAFETY: Caller verified CPUID leaf 1 ECX bit 27 (`OSXSAVE`) before invoking `XGETBV`.
        unsafe { core::arch::x86_64::_xgetbv(0) }
    }

    /// Returns `true` when the active x86_64 CPU and OS kernel both support AVX2 and FMA.
    ///
    /// # Returns
    ///
    /// - `bool` - Cached runtime AVX2 + FMA availability flag.
    #[must_use]
    pub(crate) fn has_avx2_fma() -> bool {
        *X86_AVX2_FMA_AVAILABLE.get_or_init(|| -> bool {
            let max_leaf: u32 = core::arch::x86_64::__cpuid(0).eax;
            if max_leaf < 7 {
                return false;
            }
            let leaf1: core::arch::x86_64::CpuidResult = core::arch::x86_64::__cpuid(1);
            let req_ecx: u32 = (1_u32 << 27) | (1_u32 << 28);
            if (leaf1.ecx & req_ecx) != req_ecx {
                return false;
            }
            // SAFETY: CPUID confirmed `OSXSAVE` bit 27, so `XGETBV` is enabled by the OS.
            let xcr0: u64 = unsafe { Self::read_xcr0() };
            if (xcr0 & 0x6) != 0x6 {
                return false;
            }
            let leaf7: core::arch::x86_64::CpuidResult = core::arch::x86_64::__cpuid_count(7, 0);
            (leaf7.ebx & (1_u32 << 5)) != 0
        })
    }

    /// Creates an empty placeholder `Bvh8Node` with degenerate bounds that never hit.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty 8-wide node.
    #[inline(always)]
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            min_x: [f32::INFINITY; 8],
            min_y: [f32::INFINITY; 8],
            min_z: [f32::INFINITY; 8],
            max_x: [f32::INFINITY; 8],
            max_y: [f32::INFINITY; 8],
            max_z: [f32::INFINITY; 8],
            child: [u32::MAX; 8],
            leaf_count: [0; 8],
            valid_count: 0,
            _pad: [0; 23],
        }
    }

    /// Tests a single ray simultaneously against all 8 child axis-aligned bounding boxes via x86_64 AVX2+FMA, returning `(t_near_8, 8_bit_hit_mask)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - 8-wide BVH node.
    /// - `[f32; 3]` - Precomputed safe reciprocal direction.
    /// - `[f32; 3]` - Precomputed `-origin * inv_dir`.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `([f32; 8], u32)` - Entry distances for all 8 children and an 8-bit hit mask masked by `valid_count`.
    #[target_feature(enable = "avx2")]
    #[must_use]
    pub(crate) unsafe fn intersect_8_avx2(
        &self,
        inv: [f32; 3],
        neg_orig_inv: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> ([f32; 8], u32) {
        let Self {
            min_x,
            min_y,
            min_z,
            max_x,
            max_y,
            max_z,
            valid_count,
            ..
        } = self;
        let valid_mask: u32 = (1_u32 << (*valid_count as u32)) - 1;
        let mut t_out: [f32; 8] = [f32::INFINITY; 8];
        // SAFETY: `Bvh8Node` is `#[repr(C, align(64))]` so every 8-lane array is 32-byte aligned,
        // and caller guarantees AVX2 support via `#[target_feature]`.
        let mask: u32 = unsafe {
            let ix: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(inv[0]);
            let iy: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(inv[1]);
            let iz: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_set1_ps(inv[2]);
            let nx: core::arch::x86_64::__m256 =
                core::arch::x86_64::_mm256_set1_ps(neg_orig_inv[0]);
            let ny: core::arch::x86_64::__m256 =
                core::arch::x86_64::_mm256_set1_ps(neg_orig_inv[1]);
            let nz: core::arch::x86_64::__m256 =
                core::arch::x86_64::_mm256_set1_ps(neg_orig_inv[2]);
            let tx1: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(min_x.as_ptr()),
                    ix,
                ),
                nx,
            );
            let tx2: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(max_x.as_ptr()),
                    ix,
                ),
                nx,
            );
            let mut vmin: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_max_ps(
                core::arch::x86_64::_mm256_set1_ps(t_min),
                core::arch::x86_64::_mm256_min_ps(tx1, tx2),
            );
            let mut vmax: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_min_ps(
                core::arch::x86_64::_mm256_set1_ps(t_max),
                core::arch::x86_64::_mm256_max_ps(tx1, tx2),
            );
            let ty1: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(min_y.as_ptr()),
                    iy,
                ),
                ny,
            );
            let ty2: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(max_y.as_ptr()),
                    iy,
                ),
                ny,
            );
            vmin = core::arch::x86_64::_mm256_max_ps(
                vmin,
                core::arch::x86_64::_mm256_min_ps(ty1, ty2),
            );
            vmax = core::arch::x86_64::_mm256_min_ps(
                vmax,
                core::arch::x86_64::_mm256_max_ps(ty1, ty2),
            );
            let tz1: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(min_z.as_ptr()),
                    iz,
                ),
                nz,
            );
            let tz2: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_add_ps(
                core::arch::x86_64::_mm256_mul_ps(
                    core::arch::x86_64::_mm256_load_ps(max_z.as_ptr()),
                    iz,
                ),
                nz,
            );
            vmin = core::arch::x86_64::_mm256_max_ps(
                vmin,
                core::arch::x86_64::_mm256_min_ps(tz1, tz2),
            );
            vmax = core::arch::x86_64::_mm256_min_ps(
                vmax,
                core::arch::x86_64::_mm256_max_ps(tz1, tz2),
            );
            core::arch::x86_64::_mm256_storeu_ps(t_out.as_mut_ptr(), vmin);
            let hit_v: core::arch::x86_64::__m256 = core::arch::x86_64::_mm256_and_ps(
                core::arch::x86_64::_mm256_cmp_ps::<{ core::arch::x86_64::_CMP_GE_OQ }>(vmax, vmin),
                core::arch::x86_64::_mm256_cmp_ps::<{ core::arch::x86_64::_CMP_GE_OQ }>(
                    vmax,
                    core::arch::x86_64::_mm256_setzero_ps(),
                ),
            );
            core::arch::x86_64::_mm256_movemask_ps(hit_v) as u32
        };
        (t_out, mask & valid_mask)
    }
}

/// Triangle construction and Möller–Trumbore ray intersection for `BvhTriangle`.
impl BvhTriangle {
    /// Creates a world-space `BvhTriangle` from three vertices and its surface `PbrMaterial`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - First vertex.
    /// - `Vec3` - Second vertex.
    /// - `Vec3` - Third vertex.
    /// - `PbrMaterial` - Surface PBR material.
    ///
    /// # Returns
    ///
    /// - `Self` - Precomputed BVH triangle record.
    #[must_use]
    pub fn from_points(v0: Vec3, v1: Vec3, v2: Vec3, material: PbrMaterial) -> Self {
        Self::from_points_with_slot(v0, v1, v2, material, 0)
    }

    /// Constructs a precomputed BVH triangle tagged with an explicit sub-material slot index.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - First vertex position.
    /// - `Vec3` - Second vertex position.
    /// - `Vec3` - Third vertex position.
    /// - `PbrMaterial` - Surface PBR material.
    /// - `u16` - Sub-material slot (`0` for instance primary material, `> 0` for fixed sub-material).
    ///
    /// # Returns
    ///
    /// - `Self` - Precomputed BVH triangle record.
    #[must_use]
    pub fn from_points_with_slot(
        v0: Vec3,
        v1: Vec3,
        v2: Vec3,
        material: PbrMaterial,
        material_slot: u16,
    ) -> Self {
        let edge1: Vec3 = v1.sub(v0);
        let edge2: Vec3 = v2.sub(v0);
        let normal: Vec3 = edge1.cross(edge2).normalize();
        let centroid: Vec3 = v0.add(v1).add(v2).scale(1.0 / 3.0);
        let mut bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        bounds.expand_point(v0);
        bounds.expand_point(v1);
        bounds.expand_point(v2);
        Self {
            v0,
            edge1,
            edge2,
            normal,
            centroid,
            bounds,
            material,
            material_slot,
        }
    }

    /// Tests `ray` against this triangle using Möller–Trumbore returning hit distance in `(t_min, t_max)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Triangle reference.
    /// - `&Ray3D` - Query ray.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Parametric hit distance if intersected.
    #[must_use]
    pub fn intersect(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> Option<f32> {
        let green_val: BvhGeomTri = BvhGeomTri::from_triangle(self);
        green_val.intersect_raw(ray.get_origin(), ray.get_direction(), t_min, t_max)
    }
}

/// Coherent 4-ray packet constructors for `RayPacket4`.
impl RayPacket4 {
    /// Packs four `Ray3D` instances into a Structure-of-Arrays `RayPacket4`.
    ///
    /// # Arguments
    ///
    /// - `&[Ray3D; 4]` - Four world-space or object-space rays.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated 4-lane ray packet.
    #[must_use]
    pub fn from_rays(rays: &[Ray3D; 4]) -> Self {
        let o0: Vec3 = rays[0].get_origin();
        let o1: Vec3 = rays[1].get_origin();
        let o2: Vec3 = rays[2].get_origin();
        let o3: Vec3 = rays[3].get_origin();
        let d0: Vec3 = rays[0].get_direction();
        let d1: Vec3 = rays[1].get_direction();
        let d2: Vec3 = rays[2].get_direction();
        let d3: Vec3 = rays[3].get_direction();
        let i0: Vec3 = rays[0].get_inv_direction();
        let i1: Vec3 = rays[1].get_inv_direction();
        let i2: Vec3 = rays[2].get_inv_direction();
        let i3: Vec3 = rays[3].get_inv_direction();
        Self {
            ox: [o0.get_x(), o1.get_x(), o2.get_x(), o3.get_x()],
            oy: [o0.get_y(), o1.get_y(), o2.get_y(), o3.get_y()],
            oz: [o0.get_z(), o1.get_z(), o2.get_z(), o3.get_z()],
            dx: [d0.get_x(), d1.get_x(), d2.get_x(), d3.get_x()],
            dy: [d0.get_y(), d1.get_y(), d2.get_y(), d3.get_y()],
            dz: [d0.get_z(), d1.get_z(), d2.get_z(), d3.get_z()],
            ix: [i0.get_x(), i1.get_x(), i2.get_x(), i3.get_x()],
            iy: [i0.get_y(), i1.get_y(), i2.get_y(), i3.get_y()],
            iz: [i0.get_z(), i1.get_z(), i2.get_z(), i3.get_z()],
        }
    }
}

/// Binned Surface Area Heuristic (SAH) BVH4/BVH8 construction and SIMD single-ray + 4-ray packet traversal for `Bvh3D`.
impl Bvh3D {
    /// Recursively flattens `nodes[src_idx]` into `flat_nodes[dst_idx]` and packs leaf `BvhTri4` packets.
    ///
    /// # Arguments
    ///
    /// - `&[BvhNode3D]` - Source hierarchical BVH nodes.
    /// - `&[BvhGeomTri]` - Partitioned 36-byte triangle geometry array.
    /// - `&mut Vec<BvhTri4>` - Destination 4-wide SoA leaf packet buffer.
    /// - `&mut Vec<BvhFlatNode>` - Destination 32-byte sibling-paired flat node buffer.
    /// - `&mut [u32]` - Mapping from source BVH node index to flat node index for incremental refit.
    /// - `usize` - Source index in `nodes`.
    /// - `usize` - Pre-reserved destination index in `flat_nodes`.
    fn flatten_sibling_pair(
        nodes: &[BvhNode3D],
        geom: &[BvhGeomTri],
        leaf_packets: &mut Vec<BvhTri4>,
        flat_nodes: &mut Vec<BvhFlatNode>,
        node_to_flat: &mut [u32],
        src_idx: usize,
        dst_idx: usize,
    ) {
        if src_idx < node_to_flat.len() {
            node_to_flat[src_idx] = dst_idx as u32;
        }
        let item_count: &BvhNode3D = &nodes[src_idx];
        let mn: Vec3 = item_count.get_bounds().get_min();
        let mx: Vec3 = item_count.get_bounds().get_max();
        let tc: u32 = item_count.get_tri_count();
        if tc > 0 {
            let first_tri: usize = item_count.get_first_tri() as usize;
            let end_tri: usize = first_tri + (tc as usize);
            let pkt_first: u32 = leaf_packets.len() as u32;
            let mut cursor: usize = first_tri;
            while cursor < end_tri {
                let next_end: usize = (cursor + 4).min(end_tri);
                leaf_packets.push(BvhTri4::from_geom_chunk(
                    &geom[cursor..next_end],
                    cursor as u32,
                ));
                cursor = next_end;
            }
            let pkt_count: u32 = (leaf_packets.len() as u32) - pkt_first;
            flat_nodes[dst_idx] = BvhFlatNode {
                min: [mn.get_x(), mn.get_y(), mn.get_z()],
                child_or_first: pkt_first,
                max: [mx.get_x(), mx.get_y(), mx.get_z()],
                tri_count: pkt_count,
            };
        } else {
            let first_child: usize = flat_nodes.len();
            flat_nodes.push(BvhFlatNode::empty());
            flat_nodes.push(BvhFlatNode::empty());
            flat_nodes[dst_idx] = BvhFlatNode {
                min: [mn.get_x(), mn.get_y(), mn.get_z()],
                child_or_first: first_child as u32,
                max: [mx.get_x(), mx.get_y(), mx.get_z()],
                tri_count: 0,
            };
            Self::flatten_sibling_pair(
                nodes,
                geom,
                leaf_packets,
                flat_nodes,
                node_to_flat,
                item_count.get_left() as usize,
                first_child,
            );
            Self::flatten_sibling_pair(
                nodes,
                geom,
                leaf_packets,
                flat_nodes,
                node_to_flat,
                item_count.get_right() as usize,
                first_child + 1,
            );
        }
    }

    /// Recursively collapses the binary SAH tree `nodes` into compact 128-byte `Bvh4Node` entries reusing `leaf_packets`.
    ///
    /// # Arguments
    ///
    /// - `&[BvhNode3D]` - Source binary SAH nodes.
    /// - `&[BvhFlatNode]` - Flattened sibling nodes carrying packed leaf packet indices.
    /// - `&[u32]` - Mapping from `nodes[src_idx]` to `flat_nodes[flat_idx]`.
    /// - `&mut Vec<Bvh4Node>` - Destination compact 4-wide node array.
    /// - `&mut Vec<[u32; 4]>` - Destination source-node index map for zero-alloc O(N) refits.
    /// - `usize` - Binary source node index.
    /// - `usize` - Reserved destination index in `bvh4_nodes`.
    fn collapse_to_bvh4(
        nodes: &[BvhNode3D],
        flat_nodes: &[BvhFlatNode],
        node_to_flat: &[u32],
        bvh4_nodes: &mut Vec<Bvh4Node>,
        bvh4_src: &mut Vec<[u32; 4]>,
        src_idx: usize,
        dst_idx: usize,
    ) {
        let root_n: &BvhNode3D = &nodes[src_idx];
        let mut children: [usize; 4] = [0; 4];
        let mut len: usize;
        if root_n.get_tri_count() > 0 {
            children[0] = src_idx;
            len = 1;
        } else {
            children[0] = root_n.get_left() as usize;
            children[1] = root_n.get_right() as usize;
            len = 2;
            while len < 4 {
                let mut best_slot: Option<usize> = None;
                let mut best_area: f32 = -1.0;
                for (slot, &c_idx) in children.iter().take(len).enumerate() {
                    if nodes[c_idx].get_tri_count() == 0 {
                        let area: f32 = nodes[c_idx].get_bounds().surface_area();
                        if area > best_area {
                            best_area = area;
                            best_slot = Some(slot);
                        }
                    }
                }
                let Some(expand_slot) = best_slot else {
                    break;
                };
                let expand_node: &BvhNode3D = &nodes[children[expand_slot]];
                children[expand_slot] = expand_node.get_left() as usize;
                children[len] = expand_node.get_right() as usize;
                len += 1;
            }
        }
        let mut node4: Bvh4Node = Bvh4Node::empty();
        let mut src_ids: [u32; 4] = [u32::MAX; 4];
        node4.valid_count = len as u8;
        let mut interior_recur: [(usize, usize); 4] = [(0, 0); 4];
        let mut interior_len: usize = 0;
        for (lane, &c_idx) in children.iter().take(len).enumerate() {
            let cn: &BvhNode3D = &nodes[c_idx];
            let mn: Vec3 = cn.get_bounds().get_min();
            let mx: Vec3 = cn.get_bounds().get_max();
            node4.min_x[lane] = mn.get_x();
            node4.min_y[lane] = mn.get_y();
            node4.min_z[lane] = mn.get_z();
            node4.max_x[lane] = mx.get_x();
            node4.max_y[lane] = mx.get_y();
            node4.max_z[lane] = mx.get_z();
            src_ids[lane] = c_idx as u32;
            if cn.get_tri_count() > 0 {
                let flat: &BvhFlatNode = &flat_nodes[node_to_flat[c_idx] as usize];
                node4.child[lane] = flat.child_or_first;
                node4.leaf_count[lane] = flat.tri_count.min(255) as u8;
            } else {
                let next_dst: usize = bvh4_nodes.len();
                bvh4_nodes.push(Bvh4Node::empty());
                bvh4_src.push([u32::MAX; 4]);
                node4.child[lane] = next_dst as u32;
                node4.leaf_count[lane] = 0;
                interior_recur[interior_len] = (c_idx, next_dst);
                interior_len += 1;
            }
        }
        bvh4_nodes[dst_idx] = node4;
        bvh4_src[dst_idx] = src_ids;
        for &(c_src, c_dst) in interior_recur.iter().take(interior_len) {
            Self::collapse_to_bvh4(
                nodes,
                flat_nodes,
                node_to_flat,
                bvh4_nodes,
                bvh4_src,
                c_src,
                c_dst,
            );
        }
    }

    /// Recursively collapses the binary SAH tree `nodes` into compact 256-byte `Bvh8Node` entries on `x86_64`.
    ///
    /// # Arguments
    ///
    /// - `&[BvhNode3D]` - Source binary SAH nodes.
    /// - `&[BvhFlatNode]` - Flattened sibling nodes carrying packed leaf packet indices.
    /// - `&[u32]` - Mapping from `nodes[src_idx]` to `flat_nodes[flat_idx]`.
    /// - `&mut Vec<Bvh8Node>` - Destination compact 8-wide node array.
    /// - `&mut Vec<[u32; 8]>` - Destination source-node index map for zero-alloc O(N) refits.
    /// - `usize` - Binary source node index.
    /// - `usize` - Reserved destination index in `bvh8_nodes`.
    #[cfg(target_arch = "x86_64")]
    fn collapse_to_bvh8(
        nodes: &[BvhNode3D],
        flat_nodes: &[BvhFlatNode],
        node_to_flat: &[u32],
        bvh8_nodes: &mut Vec<Bvh8Node>,
        bvh8_src: &mut Vec<[u32; 8]>,
        src_idx: usize,
        dst_idx: usize,
    ) {
        let root_n: &BvhNode3D = &nodes[src_idx];
        let mut children: [usize; 8] = [0; 8];
        let mut len: usize;
        if root_n.get_tri_count() > 0 {
            children[0] = src_idx;
            len = 1;
        } else {
            children[0] = root_n.get_left() as usize;
            children[1] = root_n.get_right() as usize;
            len = 2;
            while len < 8 {
                let mut best_slot: Option<usize> = None;
                let mut best_area: f32 = -1.0;
                for (slot, &c_idx) in children.iter().take(len).enumerate() {
                    if nodes[c_idx].get_tri_count() == 0 {
                        let area: f32 = nodes[c_idx].get_bounds().surface_area();
                        if area > best_area {
                            best_area = area;
                            best_slot = Some(slot);
                        }
                    }
                }
                let Some(expand_slot) = best_slot else {
                    break;
                };
                let expand_node: &BvhNode3D = &nodes[children[expand_slot]];
                children[expand_slot] = expand_node.get_left() as usize;
                children[len] = expand_node.get_right() as usize;
                len += 1;
            }
        }
        let mut node8: Bvh8Node = Bvh8Node::empty();
        let mut src_ids: [u32; 8] = [u32::MAX; 8];
        node8.valid_count = len as u8;
        let mut interior_recur: [(usize, usize); 8] = [(0, 0); 8];
        let mut interior_len: usize = 0;
        for (lane, &c_idx) in children.iter().take(len).enumerate() {
            let cn: &BvhNode3D = &nodes[c_idx];
            let mn: Vec3 = cn.get_bounds().get_min();
            let mx: Vec3 = cn.get_bounds().get_max();
            node8.min_x[lane] = mn.get_x();
            node8.min_y[lane] = mn.get_y();
            node8.min_z[lane] = mn.get_z();
            node8.max_x[lane] = mx.get_x();
            node8.max_y[lane] = mx.get_y();
            node8.max_z[lane] = mx.get_z();
            src_ids[lane] = c_idx as u32;
            if cn.get_tri_count() > 0 {
                let flat: &BvhFlatNode = &flat_nodes[node_to_flat[c_idx] as usize];
                node8.child[lane] = flat.child_or_first;
                node8.leaf_count[lane] = flat.tri_count.min(255) as u8;
            } else {
                let next_dst: usize = bvh8_nodes.len();
                bvh8_nodes.push(Bvh8Node::empty());
                bvh8_src.push([u32::MAX; 8]);
                node8.child[lane] = next_dst as u32;
                node8.leaf_count[lane] = 0;
                interior_recur[interior_len] = (c_idx, next_dst);
                interior_len += 1;
            }
        }
        bvh8_nodes[dst_idx] = node8;
        bvh8_src[dst_idx] = src_ids;
        for &(c_src, c_dst) in interior_recur.iter().take(interior_len) {
            Self::collapse_to_bvh8(
                nodes,
                flat_nodes,
                node_to_flat,
                bvh8_nodes,
                bvh8_src,
                c_src,
                c_dst,
            );
        }
    }

    /// Builds a tight SAH flat BVH over `triangles` and populates compact BVH4/BVH8 SIMD trees and 4-wide SoA `BvhTri4` leaf packets.
    ///
    /// # Arguments
    ///
    /// - `Vec<BvhTriangle>` - World-space or local-space triangles to index.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed SAH BVH acceleration structure.
    #[must_use]
    pub fn build(triangles: Vec<BvhTriangle>) -> Self {
        let tri_len: usize = triangles.len();
        if tri_len == 0 {
            return Self::default();
        }
        let mut orig_indices: Vec<u32> = Vec::with_capacity(tri_len);
        for idx in 0..tri_len {
            orig_indices.push(idx as u32);
        }
        let mut bvh: Self = Self {
            nodes: Vec::with_capacity(tri_len * 2 + 1),
            triangles,
            geom: Vec::with_capacity(tri_len),
            leaf_packets: Vec::with_capacity(tri_len.div_ceil(4) + 16),
            flat_nodes: Vec::with_capacity(tri_len * 2 + 2),
            bvh4_nodes: Vec::with_capacity(tri_len.div_ceil(2) + 4),
            bvh4_src_children: Vec::with_capacity(tri_len.div_ceil(2) + 4),
            root_min: [0.0; 3],
            root_max: [0.0; 3],
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes: Vec::with_capacity(tri_len.div_ceil(4) + 4),
            #[cfg(target_arch = "x86_64")]
            bvh8_src_children: Vec::with_capacity(tri_len.div_ceil(4) + 4),
            orig_indices,
            node_to_flat: Vec::new(),
            build_sah_cost: 0.0,
        };
        if !bvh.get_triangles().is_empty() {
            bvh.rebuild_current();
        }
        bvh
    }

    /// Rebuilds the SAH BVH, flat nodes, BVH4/BVH8 SIMD nodes, and leaf packets in place from `source`, reusing existing capacities with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable BVH structure to rebuild in place.
    /// - `&[BvhTriangle]` - Replacement triangle slice.
    pub fn rebuild_in_place(&mut self, source: &[BvhTriangle]) {
        let tri_len: usize = source.len();
        let Self {
            nodes,
            triangles,
            geom,
            leaf_packets,
            flat_nodes,
            bvh4_nodes,
            bvh4_src_children,
            root_min,
            root_max,
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes,
            #[cfg(target_arch = "x86_64")]
            bvh8_src_children,
            orig_indices,
            node_to_flat,
            build_sah_cost,
        } = self;
        nodes.clear();
        triangles.clear();
        geom.clear();
        leaf_packets.clear();
        flat_nodes.clear();
        bvh4_nodes.clear();
        bvh4_src_children.clear();
        #[cfg(target_arch = "x86_64")]
        {
            bvh8_nodes.clear();
            bvh8_src_children.clear();
        }
        orig_indices.clear();
        node_to_flat.clear();
        *root_min = [0.0; 3];
        *root_max = [0.0; 3];
        *build_sah_cost = 0.0;
        if tri_len == 0 {
            return;
        }
        triangles.extend_from_slice(source);
        let max_nodes: usize = tri_len.saturating_mul(2).saturating_add(8);
        if nodes.capacity() < max_nodes {
            nodes.reserve(max_nodes - nodes.capacity());
        }
        if geom.capacity() < tri_len {
            geom.reserve(tri_len - geom.capacity());
        }
        let max_leaves: usize = tri_len.div_ceil(4).saturating_add(16);
        if leaf_packets.capacity() < max_leaves {
            leaf_packets.reserve(max_leaves - leaf_packets.capacity());
        }
        if flat_nodes.capacity() < max_nodes {
            flat_nodes.reserve(max_nodes - flat_nodes.capacity());
        }
        let max_bvh4: usize = tri_len.div_ceil(2).saturating_add(8);
        if bvh4_nodes.capacity() < max_bvh4 {
            bvh4_nodes.reserve(max_bvh4 - bvh4_nodes.capacity());
        }
        if bvh4_src_children.capacity() < max_bvh4 {
            bvh4_src_children.reserve(max_bvh4 - bvh4_src_children.capacity());
        }
        if node_to_flat.capacity() < max_nodes {
            node_to_flat.reserve(max_nodes - node_to_flat.capacity());
        }
        if orig_indices.capacity() < tri_len {
            orig_indices.reserve(tri_len - orig_indices.capacity());
        }
        for idx in 0..tri_len {
            orig_indices.push(idx as u32);
        }
        self.rebuild_current();
    }

    /// Reconstructs BVH hierarchy, flat nodes, SIMD BVH4/BVH8 nodes, and leaf packets in place from `self.triangles`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable BVH with populated `triangles` and `orig_indices`.
    fn rebuild_current(&mut self) {
        let total: usize = self.get_triangles().len();
        if total == 0 {
            return;
        }
        let _: u32 = self.build_node(0, total);
        let Self {
            nodes,
            triangles,
            geom,
            leaf_packets,
            flat_nodes,
            bvh4_nodes,
            bvh4_src_children,
            root_min,
            root_max,
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes,
            #[cfg(target_arch = "x86_64")]
            bvh8_src_children,
            node_to_flat,
            build_sah_cost,
            ..
        } = self;
        geom.clear();
        for tri in triangles.iter() {
            geom.push(BvhGeomTri::from_triangle(tri));
        }
        leaf_packets.clear();
        flat_nodes.clear();
        bvh4_nodes.clear();
        bvh4_src_children.clear();
        node_to_flat.clear();
        node_to_flat.resize(nodes.len(), 0);
        if !nodes.is_empty() {
            let rmin: Vec3 = nodes[0].get_bounds().get_min();
            let rmax: Vec3 = nodes[0].get_bounds().get_max();
            *root_min = [rmin.get_x(), rmin.get_y(), rmin.get_z()];
            *root_max = [rmax.get_x(), rmax.get_y(), rmax.get_z()];
            flat_nodes.push(BvhFlatNode::empty());
            flat_nodes.push(BvhFlatNode::empty());
            Self::flatten_sibling_pair(nodes, geom, leaf_packets, flat_nodes, node_to_flat, 0, 0);
            bvh4_nodes.push(Bvh4Node::empty());
            bvh4_src_children.push([u32::MAX; 4]);
            Self::collapse_to_bvh4(
                nodes,
                flat_nodes,
                node_to_flat,
                bvh4_nodes,
                bvh4_src_children,
                0,
                0,
            );
            #[cfg(target_arch = "x86_64")]
            {
                bvh8_nodes.clear();
                bvh8_src_children.clear();
                if Bvh8Node::has_avx2_fma() {
                    bvh8_nodes.push(Bvh8Node::empty());
                    bvh8_src_children.push([u32::MAX; 8]);
                    Self::collapse_to_bvh8(
                        nodes,
                        flat_nodes,
                        node_to_flat,
                        bvh8_nodes,
                        bvh8_src_children,
                        0,
                        0,
                    );
                }
            }
            let mut sah_sum: f32 = 0.0;
            for item_count in nodes.iter() {
                let area: f32 = item_count.get_bounds().surface_area();
                if item_count.get_tri_count() > 0 {
                    sah_sum += area * (item_count.get_tri_count() as f32);
                } else {
                    sah_sum += area * 0.5;
                }
            }
            *build_sah_cost = sah_sum.max(1e-5);
        }
    }

    /// Returns `true` when this BVH contains zero indexed triangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_triangles().is_empty()
    }

    /// Computes the current SAH surface-area traversal cost across all BVH nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Current weighted surface-area cost.
    #[must_use]
    pub fn surface_area_cost(&self) -> f32 {
        let mut cost: f32 = 0.0;
        for item_count in self.get_nodes().iter() {
            let area: f32 = item_count.get_bounds().surface_area();
            if item_count.get_tri_count() > 0 {
                cost += area * (item_count.get_tri_count() as f32);
            } else {
                cost += area * 0.5;
            }
        }
        cost
    }

    /// Returns `true` when incremental refits have inflated node bounds past `max_cost_ratio * build_sah_cost` and warrant a fresh SAH rebuild.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `f32` - Maximum acceptable SAH cost ratio (e.g. `1.65`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a full rebuild should replace incremental refitting.
    #[must_use]
    pub fn needs_rebuild_after_refit(&self, max_cost_ratio: f32) -> bool {
        if self.is_empty() {
            return false;
        }
        let base: f32 = self.get_build_sah_cost().max(1e-5);
        self.surface_area_cost() > base * max_cost_ratio.max(1.05)
    }

    /// Performs an O(N) zero-allocation bottom-up BVH refit from `source_triangles` updating binary, flat, BVH4, and BVH8 bounds in place.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable BVH instance.
    /// - `&[BvhTriangle]` - Updated world-space triangles in original submission order.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when refit succeeded in place; `false` when triangle count or structure requires a full rebuild.
    pub fn refit_from_source(&mut self, source_triangles: &[BvhTriangle]) -> bool {
        let Self {
            nodes,
            triangles,
            geom,
            leaf_packets,
            flat_nodes,
            bvh4_nodes,
            bvh4_src_children,
            root_min,
            root_max,
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes,
            #[cfg(target_arch = "x86_64")]
            bvh8_src_children,
            orig_indices,
            node_to_flat,
            ..
        } = self;
        let count: usize = source_triangles.len();
        if count == 0
            || triangles.len() != count
            || orig_indices.len() != count
            || nodes.is_empty()
            || node_to_flat.len() != nodes.len()
        {
            return false;
        }
        for slot in 0..count {
            let src_idx: usize = orig_indices[slot] as usize;
            if src_idx >= count {
                return false;
            }
            let updated: BvhTriangle = source_triangles[src_idx];
            triangles[slot] = updated;
            geom[slot] = BvhGeomTri::from_triangle(&updated);
        }
        for node_idx in (0..nodes.len()).rev() {
            let tc: u32 = nodes[node_idx].get_tri_count();
            let flat_idx: usize = node_to_flat[node_idx] as usize;
            if tc > 0 {
                let first: usize = nodes[node_idx].get_first_tri() as usize;
                let end: usize = (first + (tc as usize)).min(count);
                let mut bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                for tri in triangles[first..end].iter() {
                    bounds.expand_box(tri.get_bounds());
                }
                nodes[node_idx].set_bounds(bounds);
                if let Some(flat_node) = flat_nodes.get_mut(flat_idx) {
                    let mn: Vec3 = bounds.get_min();
                    let mx: Vec3 = bounds.get_max();
                    flat_node.min = [mn.get_x(), mn.get_y(), mn.get_z()];
                    flat_node.max = [mx.get_x(), mx.get_y(), mx.get_z()];
                    let mut pkt_idx: usize = flat_node.child_or_first as usize;
                    let mut cursor: usize = first;
                    while cursor < end && pkt_idx < leaf_packets.len() {
                        let next_end: usize = (cursor + 4).min(end);
                        leaf_packets[pkt_idx] =
                            BvhTri4::from_geom_chunk(&geom[cursor..next_end], cursor as u32);
                        cursor = next_end;
                        pkt_idx += 1;
                    }
                }
            } else {
                let left_idx: usize = nodes[node_idx].get_left() as usize;
                let right_idx: usize = nodes[node_idx].get_right() as usize;
                let mut bounds: AxisAlignedBox3D = nodes[left_idx].get_bounds();
                bounds.expand_box(nodes[right_idx].get_bounds());
                nodes[node_idx].set_bounds(bounds);
                if let Some(flat_node) = flat_nodes.get_mut(flat_idx) {
                    let mn: Vec3 = bounds.get_min();
                    let mx: Vec3 = bounds.get_max();
                    flat_node.min = [mn.get_x(), mn.get_y(), mn.get_z()];
                    flat_node.max = [mx.get_x(), mx.get_y(), mx.get_z()];
                }
            }
        }
        let rmin: Vec3 = nodes[0].get_bounds().get_min();
        let rmax: Vec3 = nodes[0].get_bounds().get_max();
        *root_min = [rmin.get_x(), rmin.get_y(), rmin.get_z()];
        *root_max = [rmax.get_x(), rmax.get_y(), rmax.get_z()];
        for (n4, srcs) in bvh4_nodes.iter_mut().zip(bvh4_src_children.iter()) {
            let vcnt: usize = n4.valid_count as usize;
            for lane in 0..vcnt {
                let sidx: usize = srcs[lane] as usize;
                if let Some(cn) = nodes.get(sidx) {
                    let mn: Vec3 = cn.get_bounds().get_min();
                    let mx: Vec3 = cn.get_bounds().get_max();
                    n4.min_x[lane] = mn.get_x();
                    n4.min_y[lane] = mn.get_y();
                    n4.min_z[lane] = mn.get_z();
                    n4.max_x[lane] = mx.get_x();
                    n4.max_y[lane] = mx.get_y();
                    n4.max_z[lane] = mx.get_z();
                }
            }
        }
        #[cfg(target_arch = "x86_64")]
        for (n8, srcs) in bvh8_nodes.iter_mut().zip(bvh8_src_children.iter()) {
            let vcnt: usize = n8.valid_count as usize;
            for lane in 0..vcnt {
                let sidx: usize = srcs[lane] as usize;
                if let Some(cn) = nodes.get(sidx) {
                    let mn: Vec3 = cn.get_bounds().get_min();
                    let mx: Vec3 = cn.get_bounds().get_max();
                    n8.min_x[lane] = mn.get_x();
                    n8.min_y[lane] = mn.get_y();
                    n8.min_z[lane] = mn.get_z();
                    n8.max_x[lane] = mx.get_x();
                    n8.max_y[lane] = mx.get_y();
                    n8.max_z[lane] = mx.get_z();
                }
            }
        }
        true
    }

    /// Extracts the `axis` coordinate (`0 = x`, `1 = y`, `2 = z`) from vector `v`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Source 3D vector.
    /// - `usize` - Axis index.
    ///
    /// # Returns
    ///
    /// - `f32` - Selected scalar component.
    #[must_use]
    fn vec_axis(vec_value: Vec3, axis: usize) -> f32 {
        match axis {
            0 => vec_value.get_x(),
            1 => vec_value.get_y(),
            _ => vec_value.get_z(),
        }
    }

    /// Evaluates 12-bin Surface Area Heuristic splits across all three axes and returns `(best_axis, best_split_pos)`.
    ///
    /// # Arguments
    ///
    /// - `&[BvhTriangle]` - Active triangle range.
    /// - `AxisAlignedBox3D` - Centroid bounding box of the range.
    /// - `f32` - Parent bounding-box surface area.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, f32)>` - Optimal split axis and threshold if cheaper than forming a leaf.
    #[must_use]
    fn find_sah_split(
        tris: &[BvhTriangle],
        cent_bounds: AxisAlignedBox3D,
        parent_area: f32,
    ) -> Option<(usize, f32)> {
        let bins: usize = 12;
        let extent: Vec3 = cent_bounds.get_max().sub(cent_bounds.get_min());
        let exts: [f32; 3] = [extent.get_x(), extent.get_y(), extent.get_z()];
        let cmins: [f32; 3] = [
            cent_bounds.get_min().get_x(),
            cent_bounds.get_min().get_y(),
            cent_bounds.get_min().get_z(),
        ];
        let active: [bool; 3] = [exts[0] >= 1e-5, exts[1] >= 1e-5, exts[2] >= 1e-5];
        let scales: [f32; 3] = [
            if active[0] {
                (bins as f32) / exts[0]
            } else {
                0.0
            },
            if active[1] {
                (bins as f32) / exts[1]
            } else {
                0.0
            },
            if active[2] {
                (bins as f32) / exts[2]
            } else {
                0.0
            },
        ];
        let mut bin_bounds: [[AxisAlignedBox3D; 12]; 3] = [[AxisAlignedBox3D::empty(); 12]; 3];
        let mut bin_counts: [[u32; 12]; 3] = [[0; 12]; 3];
        for tri in tris.iter() {
            let vec_value: Vec3 = tri.get_centroid();
            let tb: AxisAlignedBox3D = tri.get_bounds();
            if active[0] {
                let b0: usize =
                    (((vec_value.get_x() - cmins[0]) * scales[0]) as usize).min(bins - 1);
                bin_counts[0][b0] += 1;
                bin_bounds[0][b0].expand_box(tb);
            }
            if active[1] {
                let b1: usize =
                    (((vec_value.get_y() - cmins[1]) * scales[1]) as usize).min(bins - 1);
                bin_counts[1][b1] += 1;
                bin_bounds[1][b1].expand_box(tb);
            }
            if active[2] {
                let b2: usize =
                    (((vec_value.get_z() - cmins[2]) * scales[2]) as usize).min(bins - 1);
                bin_counts[2][b2] += 1;
                bin_bounds[2][b2].expand_box(tb);
            }
        }
        let mut best_cost: f32 = (tris.len() as f32) * parent_area;
        let mut best_split: Option<(usize, f32)> = None;
        for axis in 0..3 {
            if !active[axis] {
                continue;
            }
            let counts: &[u32; 12] = &bin_counts[axis];
            let bounds_arr: &[AxisAlignedBox3D; 12] = &bin_bounds[axis];
            let mut left_area: [f32; 11] = [0.0; 11];
            let mut left_count: [u32; 11] = [0; 11];
            let mut acc_box: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut acc_cnt: u32 = 0;
            for item_index in 0..(bins - 1) {
                acc_cnt += counts[item_index];
                if counts[item_index] > 0 {
                    acc_box.expand_box(bounds_arr[item_index]);
                }
                left_count[item_index] = acc_cnt;
                left_area[item_index] = if acc_cnt > 0 {
                    acc_box.surface_area()
                } else {
                    0.0
                };
            }
            let mut r_box: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut r_cnt: u32 = 0;
            let step: f32 = exts[axis] / (bins as f32);
            for outer_index in (1..bins).rev() {
                r_cnt += counts[outer_index];
                if counts[outer_index] > 0 {
                    r_box.expand_box(bounds_arr[outer_index]);
                }
                let l_cnt: u32 = left_count[outer_index - 1];
                if l_cnt == 0 || r_cnt == 0 {
                    continue;
                }
                let r_area: f32 = r_box.surface_area();
                let cost: f32 = 0.5 * parent_area
                    + (l_cnt as f32) * left_area[outer_index - 1]
                    + (r_cnt as f32) * r_area;
                if cost < best_cost {
                    best_cost = cost;
                    let split_pos: f32 = cmins[axis] + (outer_index as f32) * step;
                    best_split = Some((axis, split_pos));
                }
            }
        }
        best_split
    }

    /// Recursively partitions `triangles[start..end]` via binned SAH in DFS pre-order and appends a `BvhNode3D`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable BVH builder reference.
    /// - `usize` - Inclusive start index.
    /// - `usize` - Exclusive end index.
    ///
    /// # Returns
    ///
    /// - `u32` - Index of the created node in `self.nodes`.
    fn build_node(&mut self, start: usize, end: usize) -> u32 {
        let count: usize = end - start;
        let mut bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        let mut cent_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        for tri in self.get_triangles()[start..end].iter() {
            bounds.expand_box(tri.get_bounds());
            cent_bounds.expand_point(tri.get_centroid());
        }
        let node_idx: u32 = self.get_nodes().len() as u32;
        self.get_mut_nodes().push(BvhNode3D {
            bounds,
            left: 0,
            right: 0,
            first_tri: start as u32,
            tri_count: count as u32,
        });
        if count <= 4 {
            return node_idx;
        }
        let parent_area: f32 = bounds.surface_area().max(1e-6);
        let split_opt: Option<(usize, f32)> =
            Self::find_sah_split(&self.get_triangles()[start..end], cent_bounds, parent_area);
        let mid: usize = if let Some((axis, split_pos)) = split_opt {
            let Self {
                triangles,
                orig_indices,
                ..
            } = self;
            let slice: &mut [BvhTriangle] = &mut triangles[start..end];
            let idx_slice: &mut [u32] = &mut orig_indices[start..end];
            let mut item_index: usize = 0;
            let mut inner_index: usize = slice.len();
            while item_index < inner_index {
                if Self::vec_axis(slice[item_index].get_centroid(), axis) < split_pos {
                    item_index += 1;
                } else {
                    inner_index -= 1;
                    slice.swap(item_index, inner_index);
                    idx_slice.swap(item_index, inner_index);
                }
            }
            if item_index == 0 || item_index == count {
                start + count / 2
            } else {
                start + item_index
            }
        } else if count <= 6 {
            return node_idx;
        } else {
            let extent: Vec3 = cent_bounds.get_max().sub(cent_bounds.get_min());
            let axis: usize =
                if extent.get_x() >= extent.get_y() && extent.get_x() >= extent.get_z() {
                    0
                } else if extent.get_y() >= extent.get_z() {
                    1
                } else {
                    2
                };
            let mid_pos: f32 =
                Self::vec_axis(cent_bounds.get_min(), axis) + Self::vec_axis(extent, axis) * 0.5;
            let Self {
                triangles,
                orig_indices,
                ..
            } = self;
            let slice: &mut [BvhTriangle] = &mut triangles[start..end];
            let idx_slice: &mut [u32] = &mut orig_indices[start..end];
            let mut outer_index: usize = 0;
            let mut col_index: usize = slice.len();
            while outer_index < col_index {
                if Self::vec_axis(slice[outer_index].get_centroid(), axis) < mid_pos {
                    outer_index += 1;
                } else {
                    col_index -= 1;
                    slice.swap(outer_index, col_index);
                    idx_slice.swap(outer_index, col_index);
                }
            }
            if outer_index == 0 || outer_index == count {
                start + count / 2
            } else {
                start + outer_index
            }
        };
        let left_idx: u32 = self.build_node(start, mid);
        let right_idx: u32 = self.build_node(mid, end);
        let node: &mut BvhNode3D = &mut self.get_mut_nodes()[node_idx as usize];
        node.set_left(left_idx);
        node.set_right(right_idx);
        node.set_tri_count(0);
        node_idx
    }

    /// Traces a shadow/occlusion ray using SIMD BVH4/BVH8 nodes, 4-wide SoA `BvhTri4` packets, and a 1-triangle occluder cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Unit ray direction.
    /// - `Vec3` - Precomputed safe reciprocal ray direction.
    /// - `f32` - Minimum offset (shadow bias).
    /// - `f32` - Maximum trace distance.
    /// - `&mut u32` - Per-thread last-occluding triangle index cache (`u32::MAX` if empty).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if occluded by scene geometry.
    #[inline(always)]
    #[must_use]
    pub fn trace_any_shadow_cached(
        &self,
        origin: Vec3,
        dir: Vec3,
        inv_dir: Vec3,
        t_min: f32,
        t_max: f32,
        cached_tri: &mut u32,
    ) -> bool {
        let Self {
            bvh4_nodes,
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes,
            root_min,
            root_max,
            geom,
            leaf_packets,
            ..
        } = self;
        if bvh4_nodes.is_empty() || leaf_packets.is_empty() {
            return false;
        }
        let hint: usize = *cached_tri as usize;
        if hint < geom.len() && geom[hint].intersect_any_raw(origin, dir, t_min, t_max) {
            return true;
        }
        let orig_arr: [f32; 3] = [origin.get_x(), origin.get_y(), origin.get_z()];
        let dir_arr: [f32; 3] = [dir.get_x(), dir.get_y(), dir.get_z()];
        let inv_arr: [f32; 3] = [inv_dir.get_x(), inv_dir.get_y(), inv_dir.get_z()];
        let neg_orig_inv: [f32; 3] = [
            -orig_arr[0] * inv_arr[0],
            -orig_arr[1] * inv_arr[1],
            -orig_arr[2] * inv_arr[2],
        ];
        if !BvhFlatNode::intersect_box_fma(
            *root_min,
            *root_max,
            inv_arr,
            neg_orig_inv,
            t_min,
            t_max,
        )
        .is_finite()
        {
            return false;
        }
        #[cfg(target_arch = "x86_64")]
        if !bvh8_nodes.is_empty() && Bvh8Node::has_avx2_fma() {
            // SAFETY: Runtime CPU feature detection verified AVX2+FMA support.
            return unsafe {
                self.trace_any_shadow_bvh8_avx2(
                    orig_arr,
                    dir_arr,
                    inv_arr,
                    neg_orig_inv,
                    (t_min, t_max),
                    cached_tri,
                )
            };
        }
        let mut stack: [u32; 64] = [0; 64];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        loop {
            // SAFETY: Every pushed or root index is a valid index inside `bvh4_nodes`.
            let item_count: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(cur_idx) };
            let (t_near, mut mask): ([f32; 4], u32) =
                item_count.intersect_4(inv_arr, neg_orig_inv, t_min, t_max);
            let mut int_hits: [(u32, f32); 4] = [(0, 0.0); 4];
            let mut int_len: usize = 0;
            while mask != 0 {
                let char_item: usize = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let lc: usize = item_count.leaf_count[char_item] as usize;
                if lc > 0 {
                    let first_pkt: usize = item_count.child[char_item] as usize;
                    for pkt_i in first_pkt..(first_pkt + lc) {
                        // SAFETY: Leaf packet ranges are validated during BVH build.
                        let pkt: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                        let hit_tri: u32 = pkt.intersect_any_4(orig_arr, dir_arr, t_min, t_max);
                        if hit_tri != u32::MAX {
                            *cached_tri = hit_tri;
                            return true;
                        }
                    }
                } else {
                    int_hits[int_len] = (item_count.child[char_item], t_near[char_item]);
                    int_len += 1;
                }
            }
            if int_len > 0 {
                if int_len > 1 {
                    for outer_i in 1..int_len {
                        let key: (u32, f32) = int_hits[outer_i];
                        let mut inner_i: usize = outer_i;
                        while inner_i > 0 && int_hits[inner_i - 1].1 < key.1 {
                            int_hits[inner_i] = int_hits[inner_i - 1];
                            inner_i -= 1;
                        }
                        int_hits[inner_i] = key;
                    }
                }
                for hit in int_hits.iter().take(int_len - 1) {
                    if sp < 64 {
                        stack[sp] = hit.0;
                        sp += 1;
                    }
                }
                cur_idx = int_hits[int_len - 1].0 as usize;
                continue;
            }
            if sp == 0 {
                break;
            }
            sp -= 1;
            cur_idx = stack[sp] as usize;
        }
        false
    }

    /// AVX2 8-wide BVH8 shadow traversal helper on `x86_64`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `[f32; 3]` - Ray origin.
    /// - `[f32; 3]` - Unit ray direction.
    /// - `[f32; 3]` - Safe reciprocal direction.
    /// - `[f32; 3]` - Negated origin times reciprocal direction.
    /// - `(f32, f32)` - Minimum and maximum valid ray distance `(t_min, t_max)`.
    /// - `&mut u32` - Cached occluder triangle hint updated on hit.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when occluded.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[must_use]
    unsafe fn trace_any_shadow_bvh8_avx2(
        &self,
        orig_arr: [f32; 3],
        dir_arr: [f32; 3],
        inv_arr: [f32; 3],
        neg_orig_inv: [f32; 3],
        t_range: (f32, f32),
        cached_tri: &mut u32,
    ) -> bool {
        let (t_min, t_max): (f32, f32) = t_range;
        let Self {
            bvh8_nodes,
            leaf_packets,
            ..
        } = self;
        if bvh8_nodes.is_empty() {
            return false;
        }
        let mut stack: [u32; 96] = [0; 96];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        loop {
            // SAFETY: Every pushed or root index is a valid index inside `bvh8_nodes`.
            let item_count: &Bvh8Node = unsafe { bvh8_nodes.get_unchecked(cur_idx) };
            // SAFETY: Caller guarantees AVX2 + FMA target features.
            let (_, mut mask): ([f32; 8], u32) =
                unsafe { item_count.intersect_8_avx2(inv_arr, neg_orig_inv, t_min, t_max) };
            let mut next_interior: u32 = u32::MAX;
            while mask != 0 {
                let char_item: usize = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let lc: usize = item_count.leaf_count[char_item] as usize;
                if lc > 0 {
                    let first_pkt: usize = item_count.child[char_item] as usize;
                    for pkt_i in first_pkt..(first_pkt + lc) {
                        // SAFETY: Leaf packet ranges are validated during BVH build.
                        let pkt: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                        let hit_tri: u32 = pkt.intersect_any_4(orig_arr, dir_arr, t_min, t_max);
                        if hit_tri != u32::MAX {
                            *cached_tri = hit_tri;
                            return true;
                        }
                    }
                } else if next_interior == u32::MAX {
                    next_interior = item_count.child[char_item];
                } else if sp < 96 {
                    stack[sp] = item_count.child[char_item];
                    sp += 1;
                }
            }
            if next_interior != u32::MAX {
                cur_idx = next_interior as usize;
                continue;
            }
            if sp == 0 {
                break;
            }
            sp -= 1;
            cur_idx = stack[sp] as usize;
        }
        false
    }

    /// Traces a coherent 4-ray shadow packet simultaneously across BVH4 using shared node fetches and a 4-ray cached-triangle fast path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `&RayPacket4` - Coherent 4-ray shadow packet.
    /// - `u8` - 4-bit mask of active rays to trace (`0..=15`).
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    /// - `&mut u32` - Shared 1-triangle occluder cache updated on hits.
    ///
    /// # Returns
    ///
    /// - `u8` - 4-bit mask of occluded rays (subset of `active_mask`).
    #[inline(always)]
    #[must_use]
    pub fn trace_any_shadow_packet4(
        &self,
        pkt: &RayPacket4,
        mut active_mask: u8,
        t_min: f32,
        t_max: f32,
        cached_tri: &mut u32,
    ) -> u8 {
        let Self {
            bvh4_nodes,
            geom,
            leaf_packets,
            ..
        } = self;
        if active_mask == 0 || bvh4_nodes.is_empty() || leaf_packets.is_empty() {
            return 0;
        }
        let mut occluded: u8 = 0;
        let hint: usize = *cached_tri as usize;
        if hint < geom.len() {
            let hit_mask: u8 = geom[hint].intersect_any_packet4(pkt, t_min, t_max) & active_mask;
            occluded |= hit_mask;
            active_mask &= !hit_mask;
            if active_mask == 0 {
                return occluded;
            }
        }
        if active_mask.count_ones() == 1 {
            let lane: usize = active_mask.trailing_zeros() as usize;
            if self.trace_any_shadow_cached(
                Vec3::new(pkt.ox[lane], pkt.oy[lane], pkt.oz[lane]),
                Vec3::new(pkt.dx[lane], pkt.dy[lane], pkt.dz[lane]),
                Vec3::new(pkt.ix[lane], pkt.iy[lane], pkt.iz[lane]),
                t_min,
                t_max,
                cached_tri,
            ) {
                occluded |= 1_u8 << lane;
            }
            return occluded;
        }
        let neg_oi: [[f32; 4]; 3] = [
            [
                -pkt.ox[0] * pkt.ix[0],
                -pkt.ox[1] * pkt.ix[1],
                -pkt.ox[2] * pkt.ix[2],
                -pkt.ox[3] * pkt.ix[3],
            ],
            [
                -pkt.oy[0] * pkt.iy[0],
                -pkt.oy[1] * pkt.iy[1],
                -pkt.oy[2] * pkt.iy[2],
                -pkt.oy[3] * pkt.iy[3],
            ],
            [
                -pkt.oz[0] * pkt.iz[0],
                -pkt.oz[1] * pkt.iz[1],
                -pkt.oz[2] * pkt.iz[2],
                -pkt.oz[3] * pkt.iz[3],
            ],
        ];
        let t_max_4: [f32; 4] = [t_max; 4];
        let mut stack: [(u32, u8); 64] = [(0, 0); 64];
        let mut s_stack: [u32; 64] = [0; 64];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        let mut cur_mask: u8 = active_mask;
        loop {
            cur_mask &= active_mask;
            if cur_mask.count_ones() == 1 {
                let ray_idx: usize = cur_mask.trailing_zeros() as usize;
                let orig_r: [f32; 3] = [pkt.ox[ray_idx], pkt.oy[ray_idx], pkt.oz[ray_idx]];
                let dir_r: [f32; 3] = [pkt.dx[ray_idx], pkt.dy[ray_idx], pkt.dz[ray_idx]];
                let inv_r: [f32; 3] = [pkt.ix[ray_idx], pkt.iy[ray_idx], pkt.iz[ray_idx]];
                let neg_r: [f32; 3] = [neg_oi[0][ray_idx], neg_oi[1][ray_idx], neg_oi[2][ray_idx]];
                let mut s_sp: usize = 0;
                let mut s_cur: usize = cur_idx;
                let mut hit_single: bool = false;
                loop {
                    // SAFETY: Every root or pushed index lies within `bvh4_nodes`.
                    let sn: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(s_cur) };
                    let (_, mut smask): ([f32; 4], u32) =
                        sn.intersect_4(inv_r, neg_r, t_min, t_max);
                    let mut next_s: u32 = u32::MAX;
                    while smask != 0 {
                        let char_item: usize = smask.trailing_zeros() as usize;
                        smask &= smask - 1;
                        let lc: usize = sn.leaf_count[char_item] as usize;
                        if lc > 0 {
                            let first_pkt: usize = sn.child[char_item] as usize;
                            for pkt_i in first_pkt..(first_pkt + lc) {
                                // SAFETY: Leaf packet ranges are validated during BVH build.
                                let tp: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                                let hit_tri: u32 = tp.intersect_any_4(orig_r, dir_r, t_min, t_max);
                                if hit_tri != u32::MAX {
                                    *cached_tri = hit_tri;
                                    hit_single = true;
                                    break;
                                }
                            }
                            if hit_single {
                                break;
                            }
                        } else if next_s == u32::MAX {
                            next_s = sn.child[char_item];
                        } else if s_sp < 64 {
                            s_stack[s_sp] = sn.child[char_item];
                            s_sp += 1;
                        }
                    }
                    if hit_single {
                        break;
                    }
                    if next_s != u32::MAX {
                        s_cur = next_s as usize;
                    } else if s_sp > 0 {
                        s_sp -= 1;
                        s_cur = s_stack[s_sp] as usize;
                    } else {
                        break;
                    }
                }
                if hit_single {
                    let bit: u8 = 1_u8 << ray_idx;
                    occluded |= bit;
                    active_mask &= !bit;
                    if active_mask == 0 {
                        return occluded;
                    }
                }
            } else if cur_mask != 0 {
                // SAFETY: Every root or pushed index lies within `bvh4_nodes`.
                let item_count: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(cur_idx) };
                let vcnt: usize = item_count.valid_count as usize;
                let child_masks: [u8; 4] =
                    item_count.intersect_children_packet4(pkt, &neg_oi, cur_mask, t_min, t_max_4);
                let mut next_interior: (u32, u8) = (u32::MAX, 0);
                for char_item in 0..vcnt {
                    let hit_rays: u8 = child_masks[char_item] & cur_mask;
                    if hit_rays == 0 {
                        continue;
                    }
                    let lc: usize = item_count.leaf_count[char_item] as usize;
                    if lc > 0 {
                        let first_pkt: usize = item_count.child[char_item] as usize;
                        let mut rem_rays: u8 = hit_rays & active_mask;
                        while rem_rays != 0 {
                            let red_val: usize = rem_rays.trailing_zeros() as usize;
                            rem_rays &= rem_rays - 1;
                            let orig_r: [f32; 3] =
                                [pkt.ox[red_val], pkt.oy[red_val], pkt.oz[red_val]];
                            let dir_r: [f32; 3] =
                                [pkt.dx[red_val], pkt.dy[red_val], pkt.dz[red_val]];
                            for pkt_i in first_pkt..(first_pkt + lc) {
                                // SAFETY: Leaf packet ranges are validated during BVH build.
                                let tp: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                                let hit_tri: u32 = tp.intersect_any_4(orig_r, dir_r, t_min, t_max);
                                if hit_tri != u32::MAX {
                                    *cached_tri = hit_tri;
                                    let bit: u8 = 1_u8 << red_val;
                                    occluded |= bit;
                                    active_mask &= !bit;
                                    cur_mask &= !bit;
                                    break;
                                }
                            }
                        }
                        if active_mask == 0 {
                            return occluded;
                        }
                    } else if next_interior.0 == u32::MAX {
                        next_interior = (item_count.child[char_item], hit_rays);
                    } else if sp < 64 {
                        stack[sp] = (item_count.child[char_item], hit_rays);
                        sp += 1;
                    }
                }
                if next_interior.0 != u32::MAX && (next_interior.1 & active_mask) != 0 {
                    cur_idx = next_interior.0 as usize;
                    cur_mask = next_interior.1 & active_mask;
                    continue;
                }
            }
            let mut popped: bool = false;
            while sp > 0 {
                sp -= 1;
                let (nid, nmask): (u32, u8) = stack[sp];
                let live: u8 = nmask & active_mask;
                if live != 0 {
                    cur_idx = nid as usize;
                    cur_mask = live;
                    popped = true;
                    break;
                }
            }
            if !popped {
                break;
            }
        }
        occluded
    }

    /// Traces a coherent 4-ray closest-hit packet simultaneously across BVH4, tightening per-ray `(best_t, best_idx)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `&RayPacket4` - Coherent 4-ray reflection or GI packet.
    /// - `u8` - 4-bit mask of active rays to trace.
    /// - `f32` - Minimum valid distance.
    /// - `&mut [f32; 4]` - Per-ray maximum/best distance updated in place on closer hits.
    /// - `&mut [usize; 4]` - Per-ray winning triangle index updated in place (`usize::MAX` on miss).
    #[inline(always)]
    pub fn trace_closest_packet4(
        &self,
        pkt: &RayPacket4,
        active_mask: u8,
        t_min: f32,
        best_t: &mut [f32; 4],
        best_idx: &mut [usize; 4],
    ) {
        let Self {
            bvh4_nodes,
            leaf_packets,
            ..
        } = self;
        if active_mask == 0 || bvh4_nodes.is_empty() || leaf_packets.is_empty() {
            return;
        }
        if active_mask.count_ones() == 1 {
            let red_val: usize = active_mask.trailing_zeros() as usize;
            if let Some((blend_factor, idx)) = self.trace_closest_raw(
                Vec3::new(pkt.ox[red_val], pkt.oy[red_val], pkt.oz[red_val]),
                Vec3::new(pkt.dx[red_val], pkt.dy[red_val], pkt.dz[red_val]),
                Vec3::new(pkt.ix[red_val], pkt.iy[red_val], pkt.iz[red_val]),
                t_min,
                best_t[red_val],
            ) {
                best_t[red_val] = blend_factor;
                best_idx[red_val] = idx;
            }
            return;
        }
        let neg_oi: [[f32; 4]; 3] = [
            [
                -pkt.ox[0] * pkt.ix[0],
                -pkt.ox[1] * pkt.ix[1],
                -pkt.ox[2] * pkt.ix[2],
                -pkt.ox[3] * pkt.ix[3],
            ],
            [
                -pkt.oy[0] * pkt.iy[0],
                -pkt.oy[1] * pkt.iy[1],
                -pkt.oy[2] * pkt.iy[2],
                -pkt.oy[3] * pkt.iy[3],
            ],
            [
                -pkt.oz[0] * pkt.iz[0],
                -pkt.oz[1] * pkt.iz[1],
                -pkt.oz[2] * pkt.iz[2],
                -pkt.oz[3] * pkt.iz[3],
            ],
        ];
        let mut stack: [(u32, u8, f32); 64] = [(0, 0, 0.0); 64];
        let mut s_stack: [(u32, f32); 64] = [(0, 0.0); 64];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        let mut cur_mask: u8 = active_mask;
        loop {
            if cur_mask.count_ones() == 1 {
                let radius_val: usize = cur_mask.trailing_zeros() as usize;
                let orig_r: [f32; 3] = [pkt.ox[radius_val], pkt.oy[radius_val], pkt.oz[radius_val]];
                let dir_r: [f32; 3] = [pkt.dx[radius_val], pkt.dy[radius_val], pkt.dz[radius_val]];
                let inv_r: [f32; 3] = [pkt.ix[radius_val], pkt.iy[radius_val], pkt.iz[radius_val]];
                let neg_r: [f32; 3] = [
                    neg_oi[0][radius_val],
                    neg_oi[1][radius_val],
                    neg_oi[2][radius_val],
                ];
                let mut r_best_t: f32 = best_t[radius_val];
                let mut r_best_idx: usize = best_idx[radius_val];
                let mut s_sp: usize = 0;
                let mut s_cur: usize = cur_idx;
                loop {
                    // SAFETY: Every root or pushed index lies within `bvh4_nodes`.
                    let sn: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(s_cur) };
                    let (t_near, mut smask): ([f32; 4], u32) =
                        sn.intersect_4(inv_r, neg_r, t_min, r_best_t);
                    let mut sh_hits: [(u32, f32); 4] = [(0, 0.0); 4];
                    let mut sh_len: usize = 0;
                    while smask != 0 {
                        let char_item: usize = smask.trailing_zeros() as usize;
                        smask &= smask - 1;
                        let tc: f32 = t_near[char_item];
                        if tc >= r_best_t {
                            continue;
                        }
                        let lc: usize = sn.leaf_count[char_item] as usize;
                        if lc > 0 {
                            let first_pkt: usize = sn.child[char_item] as usize;
                            for pkt_i in first_pkt..(first_pkt + lc) {
                                // SAFETY: Leaf packet ranges are validated during BVH build.
                                let tp: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                                tp.intersect_closest_4(
                                    orig_r,
                                    dir_r,
                                    t_min,
                                    &mut r_best_t,
                                    &mut r_best_idx,
                                );
                            }
                        } else {
                            sh_hits[sh_len] = (sn.child[char_item], tc);
                            sh_len += 1;
                        }
                    }
                    if sh_len > 0 {
                        if sh_len > 1 {
                            for item_index in 1..sh_len {
                                let key: (u32, f32) = sh_hits[item_index];
                                let mut inner_index: usize = item_index;
                                while inner_index > 0 && sh_hits[inner_index - 1].1 < key.1 {
                                    sh_hits[inner_index] = sh_hits[inner_index - 1];
                                    inner_index -= 1;
                                }
                                sh_hits[inner_index] = key;
                            }
                        }
                        for hit in sh_hits.iter().take(sh_len - 1) {
                            if s_sp < 64 {
                                s_stack[s_sp] = *hit;
                                s_sp += 1;
                            }
                        }
                        s_cur = sh_hits[sh_len - 1].0 as usize;
                        continue;
                    }
                    let mut popped_single: bool = false;
                    while s_sp > 0 {
                        s_sp -= 1;
                        let (nid, nt): (u32, f32) = s_stack[s_sp];
                        if nt < r_best_t {
                            s_cur = nid as usize;
                            popped_single = true;
                            break;
                        }
                    }
                    if !popped_single {
                        break;
                    }
                }
                best_t[radius_val] = r_best_t;
                best_idx[radius_val] = r_best_idx;
            } else {
                // SAFETY: Every root or pushed index lies within `bvh4_nodes`.
                let item_count: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(cur_idx) };
                let vcnt: usize = item_count.valid_count as usize;
                let (child_masks, child_mins): ([u8; 4], [f32; 4]) = item_count
                    .intersect_children_packet4_near(pkt, &neg_oi, cur_mask, t_min, *best_t);
                let mut hits: [(u32, u8, f32); 4] = [(0, 0, 0.0); 4];
                let mut hit_len: usize = 0;
                for color_item in 0..vcnt {
                    let hit_rays: u8 = child_masks[color_item];
                    if hit_rays == 0 {
                        continue;
                    }
                    let min_t: f32 = child_mins[color_item];
                    let lc: usize = item_count.leaf_count[color_item] as usize;
                    if lc > 0 {
                        let first_pkt: usize = item_count.child[color_item] as usize;
                        let mut rem_rays: u8 = hit_rays;
                        while rem_rays != 0 {
                            let rect_val: usize = rem_rays.trailing_zeros() as usize;
                            rem_rays &= rem_rays - 1;
                            let orig_r: [f32; 3] =
                                [pkt.ox[rect_val], pkt.oy[rect_val], pkt.oz[rect_val]];
                            let dir_r: [f32; 3] =
                                [pkt.dx[rect_val], pkt.dy[rect_val], pkt.dz[rect_val]];
                            for pkt_i in first_pkt..(first_pkt + lc) {
                                // SAFETY: Leaf packet ranges are validated during BVH build.
                                let tp: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                                tp.intersect_closest_4(
                                    orig_r,
                                    dir_r,
                                    t_min,
                                    &mut best_t[rect_val],
                                    &mut best_idx[rect_val],
                                );
                            }
                        }
                    } else {
                        hits[hit_len] = (item_count.child[color_item], hit_rays, min_t);
                        hit_len += 1;
                    }
                }
                if hit_len > 0 {
                    if hit_len > 1 {
                        for outer_index in 1..hit_len {
                            let key: (u32, u8, f32) = hits[outer_index];
                            let mut col_index: usize = outer_index;
                            while col_index > 0 && hits[col_index - 1].2 < key.2 {
                                hits[col_index] = hits[col_index - 1];
                                col_index -= 1;
                            }
                            hits[col_index] = key;
                        }
                    }
                    for hit in hits.iter().take(hit_len - 1) {
                        if sp < 64 {
                            stack[sp] = *hit;
                            sp += 1;
                        }
                    }
                    let nearest: (u32, u8, f32) = hits[hit_len - 1];
                    cur_idx = nearest.0 as usize;
                    cur_mask = nearest.1;
                    continue;
                }
            }
            let mut found_next: bool = false;
            while sp > 0 {
                sp -= 1;
                let (nid, nmask, nt): (u32, u8, f32) = stack[sp];
                let mut max_bt: f32 = 0.0;
                let mut matrix_elems: u8 = nmask;
                while matrix_elems != 0 {
                    let row_val: usize = matrix_elems.trailing_zeros() as usize;
                    matrix_elems &= matrix_elems - 1;
                    max_bt = max_bt.max(best_t[row_val]);
                }
                if nt < max_bt {
                    cur_idx = nid as usize;
                    cur_mask = nmask;
                    found_next = true;
                    break;
                }
            }
            if !found_next {
                break;
            }
        }
    }

    /// Traces a shadow/occlusion ray returning `true` immediately upon any hit within `(t_min, t_max)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `&Ray3D` - Shadow ray.
    /// - `f32` - Minimum offset (shadow bias).
    /// - `f32` - Maximum trace distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if occluded by scene geometry.
    #[must_use]
    pub fn trace_any_shadow(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        let mut cache: u32 = u32::MAX;
        self.trace_any_shadow_cached(
            ray.get_origin(),
            ray.get_direction(),
            ray.get_inv_direction(),
            t_min,
            t_max,
            &mut cache,
        )
    }

    /// Traces a ray near-child-first against SIMD BVH4/BVH8 nodes and returns `(distance, tri_index)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `Vec3` - Ray origin.
    /// - `Vec3` - Unit ray direction.
    /// - `Vec3` - Precomputed safe reciprocal ray direction.
    /// - `f32` - Minimum offset bias.
    /// - `f32` - Maximum trace distance.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, usize)>` - Closest hit distance and triangle index into `self.triangles`.
    #[inline(always)]
    #[must_use]
    pub fn trace_closest_raw(
        &self,
        origin: Vec3,
        dir: Vec3,
        inv_dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<(f32, usize)> {
        let Self {
            bvh4_nodes,
            #[cfg(target_arch = "x86_64")]
            bvh8_nodes,
            root_min,
            root_max,
            leaf_packets,
            ..
        } = self;
        if bvh4_nodes.is_empty() || leaf_packets.is_empty() {
            return None;
        }
        let orig_arr: [f32; 3] = [origin.get_x(), origin.get_y(), origin.get_z()];
        let dir_arr: [f32; 3] = [dir.get_x(), dir.get_y(), dir.get_z()];
        let inv_arr: [f32; 3] = [inv_dir.get_x(), inv_dir.get_y(), inv_dir.get_z()];
        let neg_orig_inv: [f32; 3] = [
            -orig_arr[0] * inv_arr[0],
            -orig_arr[1] * inv_arr[1],
            -orig_arr[2] * inv_arr[2],
        ];
        if !BvhFlatNode::intersect_box_fma(
            *root_min,
            *root_max,
            inv_arr,
            neg_orig_inv,
            t_min,
            t_max,
        )
        .is_finite()
        {
            return None;
        }
        #[cfg(target_arch = "x86_64")]
        if !bvh8_nodes.is_empty() && Bvh8Node::has_avx2_fma() {
            // SAFETY: Runtime CPU feature detection verified AVX2+FMA support.
            return unsafe {
                self.trace_closest_bvh8_avx2(orig_arr, dir_arr, inv_arr, neg_orig_inv, t_min, t_max)
            };
        }
        let mut stack: [(u32, f32); 64] = [(0, 0.0); 64];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        let mut best_t: f32 = t_max;
        let mut best_idx: usize = usize::MAX;
        loop {
            // SAFETY: Every root or pushed index lies within `bvh4_nodes`.
            let item_count: &Bvh4Node = unsafe { bvh4_nodes.get_unchecked(cur_idx) };
            let (t_near, mut mask): ([f32; 4], u32) =
                item_count.intersect_4(inv_arr, neg_orig_inv, t_min, best_t);
            let mut hits: [(u32, f32); 4] = [(0, 0.0); 4];
            let mut hit_len: usize = 0;
            while mask != 0 {
                let char_item: usize = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let tc: f32 = t_near[char_item];
                if tc >= best_t {
                    continue;
                }
                let lc: usize = item_count.leaf_count[char_item] as usize;
                if lc > 0 {
                    let first_pkt: usize = item_count.child[char_item] as usize;
                    for pkt_i in first_pkt..(first_pkt + lc) {
                        // SAFETY: Leaf packet ranges are validated during BVH build.
                        let pkt: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                        pkt.intersect_closest_4(
                            orig_arr,
                            dir_arr,
                            t_min,
                            &mut best_t,
                            &mut best_idx,
                        );
                    }
                } else {
                    hits[hit_len] = (item_count.child[char_item], tc);
                    hit_len += 1;
                }
            }
            if hit_len > 0 {
                if hit_len > 1 {
                    for item_index in 1..hit_len {
                        let key: (u32, f32) = hits[item_index];
                        let mut inner_index: usize = item_index;
                        while inner_index > 0 && hits[inner_index - 1].1 < key.1 {
                            hits[inner_index] = hits[inner_index - 1];
                            inner_index -= 1;
                        }
                        hits[inner_index] = key;
                    }
                }
                let near_last: usize = hit_len - 1;
                for item in hits.iter().take(near_last) {
                    if item.1 < best_t && sp < 64 {
                        stack[sp] = *item;
                        sp += 1;
                    }
                }
                if hits[near_last].1 < best_t {
                    cur_idx = hits[near_last].0 as usize;
                    continue;
                }
            }
            let mut found_next: bool = false;
            while sp > 0 {
                sp -= 1;
                let (next_id, next_tmin): (u32, f32) = stack[sp];
                if next_tmin < best_t {
                    cur_idx = next_id as usize;
                    found_next = true;
                    break;
                }
            }
            if !found_next {
                break;
            }
        }
        if best_idx == usize::MAX {
            None
        } else {
            Some((best_t, best_idx))
        }
    }

    /// AVX2 8-wide BVH8 closest-hit traversal helper on `x86_64`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `[f32; 3]` - Ray origin.
    /// - `[f32; 3]` - Unit ray direction.
    /// - `[f32; 3]` - Safe reciprocal direction.
    /// - `[f32; 3]` - Negated origin times reciprocal direction.
    /// - `f32` - Minimum valid distance.
    /// - `f32` - Maximum valid distance.
    ///
    /// # Returns
    ///
    /// - `Option<(f32, usize)>` - Closest hit distance and triangle index.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[must_use]
    unsafe fn trace_closest_bvh8_avx2(
        &self,
        orig_arr: [f32; 3],
        dir_arr: [f32; 3],
        inv_arr: [f32; 3],
        neg_orig_inv: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> Option<(f32, usize)> {
        let Self {
            bvh8_nodes,
            leaf_packets,
            ..
        } = self;
        if bvh8_nodes.is_empty() {
            return None;
        }
        let mut stack: [(u32, f32); 96] = [(0, 0.0); 96];
        let mut sp: usize = 0;
        let mut cur_idx: usize = 0;
        let mut best_t: f32 = t_max;
        let mut best_idx: usize = usize::MAX;
        loop {
            // SAFETY: Every root or pushed index lies within `bvh8_nodes`.
            let item_count: &Bvh8Node = unsafe { bvh8_nodes.get_unchecked(cur_idx) };
            // SAFETY: Caller guarantees AVX2 + FMA target features.
            let (t_near, mut mask): ([f32; 8], u32) =
                unsafe { item_count.intersect_8_avx2(inv_arr, neg_orig_inv, t_min, best_t) };
            let mut hits: [(u32, f32); 8] = [(0, 0.0); 8];
            let mut hit_len: usize = 0;
            while mask != 0 {
                let char_item: usize = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                let tc: f32 = t_near[char_item];
                if tc >= best_t {
                    continue;
                }
                let lc: usize = item_count.leaf_count[char_item] as usize;
                if lc > 0 {
                    let first_pkt: usize = item_count.child[char_item] as usize;
                    for pkt_i in first_pkt..(first_pkt + lc) {
                        // SAFETY: Leaf packet ranges are validated during BVH build.
                        let pkt: &BvhTri4 = unsafe { leaf_packets.get_unchecked(pkt_i) };
                        pkt.intersect_closest_4(
                            orig_arr,
                            dir_arr,
                            t_min,
                            &mut best_t,
                            &mut best_idx,
                        );
                    }
                } else {
                    hits[hit_len] = (item_count.child[char_item], tc);
                    hit_len += 1;
                }
            }
            if hit_len > 0 {
                if hit_len > 1 {
                    for item_index in 1..hit_len {
                        let key: (u32, f32) = hits[item_index];
                        let mut inner_index: usize = item_index;
                        while inner_index > 0 && hits[inner_index - 1].1 < key.1 {
                            hits[inner_index] = hits[inner_index - 1];
                            inner_index -= 1;
                        }
                        hits[inner_index] = key;
                    }
                }
                let near_last: usize = hit_len - 1;
                for item in hits.iter().take(near_last) {
                    if item.1 < best_t && sp < 96 {
                        stack[sp] = *item;
                        sp += 1;
                    }
                }
                if hits[near_last].1 < best_t {
                    cur_idx = hits[near_last].0 as usize;
                    continue;
                }
            }
            let mut found_next: bool = false;
            while sp > 0 {
                sp -= 1;
                let (next_id, next_tmin): (u32, f32) = stack[sp];
                if next_tmin < best_t {
                    cur_idx = next_id as usize;
                    found_next = true;
                    break;
                }
            }
            if !found_next {
                break;
            }
        }
        if best_idx == usize::MAX {
            None
        } else {
            Some((best_t, best_idx))
        }
    }

    /// Traces a reflection/GI ray and returns the closest hit surface within `(t_min, t_max)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BVH reference.
    /// - `&Ray3D` - Reflection or GI ray.
    /// - `f32` - Minimum offset bias.
    /// - `f32` - Maximum trace distance.
    ///
    /// # Returns
    ///
    /// - `Option<RayHit3D>` - Closest hit metadata if any geometry was struck.
    #[must_use]
    pub fn trace_closest(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> Option<RayHit3D> {
        let (blend_factor, idx): (f32, usize) = self.trace_closest_raw(
            ray.get_origin(),
            ray.get_direction(),
            ray.get_inv_direction(),
            t_min,
            t_max,
        )?;
        let tri: &BvhTriangle = &self.get_triangles()[idx];
        let vec_value: Vec3 = ray
            .get_origin()
            .add(ray.get_direction().scale(blend_factor));
        Some(RayHit3D {
            distance: blend_factor,
            point: vec_value,
            normal: tri.get_normal(),
            material: tri.get_material(),
        })
    }
}

/// Construction helpers for `ObjectBvh4Node`.
impl ObjectBvh4Node {
    /// Creates an empty placeholder `ObjectBvh4Node` with no visible lanes.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty 4-wide object BVH node.
    #[must_use]
    pub(crate) const fn empty() -> Self {
        Self {
            min_x: [f32::INFINITY; 4],
            min_y: [f32::INFINITY; 4],
            min_z: [f32::INFINITY; 4],
            max_x: [f32::NEG_INFINITY; 4],
            max_y: [f32::NEG_INFINITY; 4],
            max_z: [f32::NEG_INFINITY; 4],
            child_or_start: [0; 4],
            culled_meshlets: [0; 4],
            leaf_count: [0; 4],
            valid_count: 0,
            visible_lane_mask: 0,
            finite_lane_mask: 0,
        }
    }
}

/// Build, O(N) live refit, and bit-exact hierarchical frustum culling kernels for `ObjectBvh4`.
impl ObjectBvh4 {
    /// Creates an empty `ObjectBvh4` suitable for `const` thread-local scratch initialization.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty `ObjectBvh4` with zero allocated capacity.
    #[must_use]
    pub(crate) const fn new_const() -> Self {
        Self {
            nodes: Vec::new(),
            leaf_objects: Vec::new(),
            object_count: 0,
            build_centroids: Vec::new(),
            build_queue: Vec::new(),
        }
    }

    /// Partitions `leaf_objects[start..end]` into two halves along the longest centroid axis using median selection.
    ///
    /// # Arguments
    ///
    /// - `&mut [u32]` - Mutable object-index permutation slice.
    /// - `&[[f32; 3]]` - Precomputed per-object centroids indexed by object id.
    /// - `usize` - Inclusive range start.
    /// - `usize` - Exclusive range end.
    ///
    /// # Returns
    ///
    /// - `usize` - Split midpoint index strictly inside `(start, end)`.
    #[must_use]
    fn split_range_median(
        leaf_objects: &mut [u32],
        centroids: &[[f32; 3]],
        start: usize,
        end: usize,
    ) -> usize {
        let mut cmin: [f32; 3] = [f32::INFINITY; 3];
        let mut cmax: [f32; 3] = [f32::NEG_INFINITY; 3];
        for &obj_id in leaf_objects[start..end].iter() {
            let c: [f32; 3] = centroids[obj_id as usize];
            cmin[0] = cmin[0].min(c[0]);
            cmin[1] = cmin[1].min(c[1]);
            cmin[2] = cmin[2].min(c[2]);
            cmax[0] = cmax[0].max(c[0]);
            cmax[1] = cmax[1].max(c[1]);
            cmax[2] = cmax[2].max(c[2]);
        }
        let ex: f32 = cmax[0] - cmin[0];
        let ey: f32 = cmax[1] - cmin[1];
        let ez: f32 = cmax[2] - cmin[2];
        let axis: usize = if ex >= ey && ex >= ez {
            0
        } else if ey >= ez {
            1
        } else {
            2
        };
        let count: usize = end - start;
        let half: usize = count / 2;
        let slice: &mut [u32] = &mut leaf_objects[start..end];
        let _: (&mut [u32], &mut u32, &mut [u32]) =
            slice.select_nth_unstable_by(half, |lhs: &u32, rhs: &u32| {
                let lv: f32 = centroids[*lhs as usize][axis];
                let rv: f32 = centroids[*rhs as usize][axis];
                lv.total_cmp(&rv).then_with(|| lhs.cmp(rhs))
            });
        start + half
    }

    /// Rebuilds topology when `object_count` changes and performs a zero-allocation O(N) bottom-up live refit from `bounds_and_weight`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Object BVH4 to synchronize.
    /// - `usize` - Total number of scene objects in `World3D::objects`.
    /// - `F` - Callback returning `(world_bounds, is_visible, rejected_meshlets)` for each `obj_idx`.
    pub(crate) fn sync_from_bounds<F>(&mut self, object_count: usize, bounds_and_weight: F)
    where
        F: Fn(usize) -> (AxisAlignedBox3D, bool, u32),
    {
        if object_count < OBJECT_BVH4_MIN_OBJECTS {
            return;
        }
        let Self {
            nodes,
            leaf_objects,
            object_count: cached_count,
            build_centroids,
            build_queue,
        } = self;
        if *cached_count != object_count || nodes.is_empty() {
            leaf_objects.clear();
            if leaf_objects.capacity() < object_count {
                leaf_objects.reserve(object_count - leaf_objects.len());
            }
            build_centroids.clear();
            if build_centroids.capacity() < object_count {
                build_centroids.reserve(object_count - build_centroids.len());
            }
            for obj_idx in 0..object_count {
                leaf_objects.push(obj_idx as u32);
                let (wb, _, _): (AxisAlignedBox3D, bool, u32) = bounds_and_weight(obj_idx);
                let ctr: Vec3 = wb.center();
                let cx: f32 = if ctr.get_x().is_finite() {
                    ctr.get_x()
                } else {
                    0.0
                };
                let cy: f32 = if ctr.get_y().is_finite() {
                    ctr.get_y()
                } else {
                    0.0
                };
                let cz: f32 = if ctr.get_z().is_finite() {
                    ctr.get_z()
                } else {
                    0.0
                };
                build_centroids.push([cx, cy, cz]);
            }
            nodes.clear();
            build_queue.clear();
            nodes.push(ObjectBvh4Node::empty());
            build_queue.push((0, 0, object_count));
            let mut q_head: usize = 0;
            while q_head < build_queue.len() {
                let (node_idx, start, end): (usize, usize, usize) = build_queue[q_head];
                q_head += 1;
                let total: usize = end - start;
                let mut child_ranges: [(usize, usize); 4] = [(0, 0); 4];
                let mut lane_count: usize = 0;
                if total <= 16 {
                    let mut cursor: usize = start;
                    while cursor < end && lane_count < 4 {
                        let next: usize = (cursor + 4).min(end);
                        child_ranges[lane_count] = (cursor, next);
                        lane_count += 1;
                        cursor = next;
                    }
                } else {
                    let mid: usize =
                        Self::split_range_median(leaf_objects, build_centroids, start, end);
                    if mid - start > 4 {
                        let left_mid: usize =
                            Self::split_range_median(leaf_objects, build_centroids, start, mid);
                        child_ranges[lane_count] = (start, left_mid);
                        lane_count += 1;
                        child_ranges[lane_count] = (left_mid, mid);
                        lane_count += 1;
                    } else {
                        child_ranges[lane_count] = (start, mid);
                        lane_count += 1;
                    }
                    if end - mid > 4 {
                        let right_mid: usize =
                            Self::split_range_median(leaf_objects, build_centroids, mid, end);
                        child_ranges[lane_count] = (mid, right_mid);
                        lane_count += 1;
                        child_ranges[lane_count] = (right_mid, end);
                        lane_count += 1;
                    } else {
                        child_ranges[lane_count] = (mid, end);
                        lane_count += 1;
                    }
                }
                let mut child_or_start: [u32; 4] = [0; 4];
                let mut leaf_count: [u16; 4] = [0; 4];
                for (lane, &(c_start, c_end)) in child_ranges.iter().take(lane_count).enumerate() {
                    let c_len: usize = c_end - c_start;
                    if c_len <= 4 {
                        child_or_start[lane] = c_start as u32;
                        leaf_count[lane] = c_len as u16;
                    } else {
                        let child_idx: usize = nodes.len();
                        nodes.push(ObjectBvh4Node::empty());
                        build_queue.push((child_idx, c_start, c_end));
                        child_or_start[lane] = child_idx as u32;
                        leaf_count[lane] = 0;
                    }
                }
                let node_mut: &mut ObjectBvh4Node = &mut nodes[node_idx];
                node_mut.child_or_start = child_or_start;
                node_mut.leaf_count = leaf_count;
                node_mut.valid_count = lane_count as u8;
            }
            *cached_count = object_count;
        }
        let node_len: usize = nodes.len();
        for node_idx in (0..node_len).rev() {
            let valid_count: usize = nodes[node_idx].valid_count as usize;
            let child_or_start: [u32; 4] = nodes[node_idx].child_or_start;
            let leaf_count: [u16; 4] = nodes[node_idx].leaf_count;
            let mut min_x: [f32; 4] = [f32::INFINITY; 4];
            let mut min_y: [f32; 4] = [f32::INFINITY; 4];
            let mut min_z: [f32; 4] = [f32::INFINITY; 4];
            let mut max_x: [f32; 4] = [f32::NEG_INFINITY; 4];
            let mut max_y: [f32; 4] = [f32::NEG_INFINITY; 4];
            let mut max_z: [f32; 4] = [f32::NEG_INFINITY; 4];
            let mut culled_meshlets: [u32; 4] = [0; 4];
            let mut visible_lane_mask: u8 = 0;
            let mut finite_lane_mask: u8 = 0;
            for lane in 0..valid_count {
                let lcount: usize = leaf_count[lane] as usize;
                let mut mnx: f32 = f32::INFINITY;
                let mut mny: f32 = f32::INFINITY;
                let mut mnz: f32 = f32::INFINITY;
                let mut mxx: f32 = f32::NEG_INFINITY;
                let mut mxy: f32 = f32::NEG_INFINITY;
                let mut mxz: f32 = f32::NEG_INFINITY;
                let mut has_vis: bool = false;
                let mut all_finite: bool = true;
                let mut m_sum: u32 = 0;
                if lcount > 0 {
                    let start: usize = child_or_start[lane] as usize;
                    let end: usize = start + lcount;
                    for &obj_id in leaf_objects[start..end].iter() {
                        let (wb, is_vis, m_weight): (AxisAlignedBox3D, bool, u32) =
                            bounds_and_weight(obj_id as usize);
                        if !is_vis {
                            continue;
                        }
                        has_vis = true;
                        m_sum = m_sum.saturating_add(m_weight);
                        let bmin: Vec3 = wb.get_min();
                        let bmax: Vec3 = wb.get_max();
                        let x0: f32 = bmin.get_x();
                        let y0: f32 = bmin.get_y();
                        let z0: f32 = bmin.get_z();
                        let x1: f32 = bmax.get_x();
                        let y1: f32 = bmax.get_y();
                        let z1: f32 = bmax.get_z();
                        if x0.is_finite()
                            && y0.is_finite()
                            && z0.is_finite()
                            && x1.is_finite()
                            && y1.is_finite()
                            && z1.is_finite()
                        {
                            mnx = mnx.min(x0);
                            mny = mny.min(y0);
                            mnz = mnz.min(z0);
                            mxx = mxx.max(x1);
                            mxy = mxy.max(y1);
                            mxz = mxz.max(z1);
                        } else {
                            all_finite = false;
                        }
                    }
                } else {
                    let child: ObjectBvh4Node = nodes[child_or_start[lane] as usize];
                    let c_vis_mask: u8 = child.visible_lane_mask;
                    if c_vis_mask != 0 {
                        has_vis = true;
                        if (c_vis_mask & !child.finite_lane_mask) != 0 {
                            all_finite = false;
                        }
                        for c_lane in 0..(child.valid_count as usize) {
                            if ((c_vis_mask >> c_lane) & 1) == 0 {
                                continue;
                            }
                            m_sum = m_sum.saturating_add(child.culled_meshlets[c_lane]);
                            if all_finite {
                                mnx = mnx.min(child.min_x[c_lane]);
                                mny = mny.min(child.min_y[c_lane]);
                                mnz = mnz.min(child.min_z[c_lane]);
                                mxx = mxx.max(child.max_x[c_lane]);
                                mxy = mxy.max(child.max_y[c_lane]);
                                mxz = mxz.max(child.max_z[c_lane]);
                            }
                        }
                    }
                }
                if has_vis {
                    visible_lane_mask |= 1u8 << lane;
                    culled_meshlets[lane] = m_sum;
                    if all_finite {
                        finite_lane_mask |= 1u8 << lane;
                        min_x[lane] = mnx;
                        min_y[lane] = mny;
                        min_z[lane] = mnz;
                        max_x[lane] = mxx;
                        max_y[lane] = mxy;
                        max_z[lane] = mxz;
                    } else {
                        min_x[lane] = -f32::MAX;
                        min_y[lane] = -f32::MAX;
                        min_z[lane] = -f32::MAX;
                        max_x[lane] = f32::MAX;
                        max_y[lane] = f32::MAX;
                        max_z[lane] = f32::MAX;
                    }
                }
            }
            let node_mut: &mut ObjectBvh4Node = &mut nodes[node_idx];
            node_mut.min_x = min_x;
            node_mut.min_y = min_y;
            node_mut.min_z = min_z;
            node_mut.max_x = max_x;
            node_mut.max_y = max_y;
            node_mut.max_z = max_z;
            node_mut.culled_meshlets = culled_meshlets;
            node_mut.visible_lane_mask = visible_lane_mask;
            node_mut.finite_lane_mask = finite_lane_mask;
        }
    }

    /// Computes squared distance from `cam_pos` to the closest and farthest points on an axis-aligned box.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Camera world position.
    /// - `[f32; 3]` - Box minimum corner `(min_x, min_y, min_z)`.
    /// - `[f32; 3]` - Box maximum corner `(max_x, max_y, max_z)`.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - `(min_dist_sq, max_dist_sq)` squared distances from `cam_pos` to the box.
    #[must_use]
    fn box_distance_sq_range(cam_pos: Vec3, bmin: [f32; 3], bmax: [f32; 3]) -> (f32, f32) {
        let cx: f32 = cam_pos.get_x();
        let cy: f32 = cam_pos.get_y();
        let cz: f32 = cam_pos.get_z();
        let dx_min: f32 = if cx < bmin[0] {
            bmin[0] - cx
        } else if cx > bmax[0] {
            cx - bmax[0]
        } else {
            0.0
        };
        let dy_min: f32 = if cy < bmin[1] {
            bmin[1] - cy
        } else if cy > bmax[1] {
            cy - bmax[1]
        } else {
            0.0
        };
        let dz_min: f32 = if cz < bmin[2] {
            bmin[2] - cz
        } else if cz > bmax[2] {
            cz - bmax[2]
        } else {
            0.0
        };
        let dx_max: f32 = (cx - bmin[0]).abs().max((cx - bmax[0]).abs());
        let dy_max: f32 = (cy - bmin[1]).abs().max((cy - bmax[1]).abs());
        let dz_max: f32 = (cz - bmin[2]).abs().max((cz - bmax[2]).abs());
        let min_sq: f32 = dx_min * dx_min + (dy_min * dy_min + dz_min * dz_min);
        let max_sq: f32 = dx_max * dx_max + (dy_max * dy_max + dz_max * dz_max);
        (min_sq, max_sq)
    }

    /// Traverses `ObjectBvh4` for `PbrScene`, writing ascending visible object indices into `visible_out` and returning exact rejected meshlet totals.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Synchronized object BVH4.
    /// - `(&[[f32; 4]; 6], Vec3, f32, (bool, bool))` - `(frustum_planes, cam_pos, draw_dist_sq, (frustum_on, chunk_on))` culling parameters.
    /// - `&[SceneObject3D]` - Live world object slice.
    /// - `F` - Callback returning `(is_visible, rejected_meshlets)` for each `obj_idx`.
    /// - `&mut Vec<u32>` - Reusable sorted output buffer for surviving visible object indices.
    ///
    /// # Returns
    ///
    /// - `u32` - Exact total base meshlet count contributed by visible objects rejected by frustum or distance culling.
    #[must_use]
    pub(crate) fn cull_pbr_frustum_distance<F>(
        &self,
        view: (&[[f32; 4]; 6], Vec3, f32, (bool, bool)),
        objects: &[SceneObject3D],
        vis_and_weight: F,
        visible_out: &mut Vec<u32>,
    ) -> u32
    where
        F: Fn(usize) -> (bool, u32),
    {
        let (frustum_planes, cam_pos, draw_dist_sq, cull_flags): (
            &[[f32; 4]; 6],
            Vec3,
            f32,
            (bool, bool),
        ) = view;
        visible_out.clear();
        let Self {
            nodes,
            leaf_objects,
            ..
        } = self;
        if nodes.is_empty() {
            return 0;
        }
        let (frustum_on, chunk_on): (bool, bool) = cull_flags;
        let reject_dist_sq: f32 = draw_dist_sq * 1.000_1 + 1.0e-3;
        let accept_dist_sq: f32 = draw_dist_sq * 0.999_9 - 1.0e-3;
        let mut rejected_meshlets: u32 = 0;
        let mut stack: [(u32, bool); 128] = [(0, false); 128];
        let mut sp: usize = 1;
        while sp > 0 {
            sp -= 1;
            let (node_idx, parent_inside): (u32, bool) = stack[sp];
            let node: &ObjectBvh4Node = &nodes[node_idx as usize];
            let vis_mask: u8 = node.visible_lane_mask;
            if vis_mask == 0 {
                continue;
            }
            if parent_inside {
                for lane in 0..(node.valid_count as usize) {
                    if ((vis_mask >> lane) & 1) == 0 {
                        continue;
                    }
                    let lcount: usize = node.leaf_count[lane] as usize;
                    if lcount > 0 {
                        let start: usize = node.child_or_start[lane] as usize;
                        let end: usize = start + lcount;
                        for &obj_id in leaf_objects[start..end].iter() {
                            let (is_vis, _): (bool, u32) = vis_and_weight(obj_id as usize);
                            if is_vis {
                                visible_out.push(obj_id);
                            }
                        }
                    } else if sp < stack.len() {
                        stack[sp] = (node.child_or_start[lane], true);
                        sp += 1;
                    }
                }
                continue;
            }
            let frustum_pass: u8 = if frustum_on {
                let batch_p: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.min_x, node.min_y, node.min_z, node.max_x, node.max_y, node.max_z,
                );
                cull_aabb_batch4_simd(frustum_planes, &batch_p) | !node.finite_lane_mask
            } else {
                0x0F
            };
            let surviving_frustum: u8 = vis_mask & frustum_pass;
            let frustum_full: u8 = if !frustum_on {
                node.finite_lane_mask
            } else if (surviving_frustum & node.finite_lane_mask) != 0 {
                let batch_n: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.max_x, node.max_y, node.max_z, node.min_x, node.min_y, node.min_z,
                );
                cull_aabb_batch4_simd(frustum_planes, &batch_n) & node.finite_lane_mask
            } else {
                0
            };
            for lane in 0..(node.valid_count as usize) {
                if ((vis_mask >> lane) & 1) == 0 {
                    continue;
                }
                let lane_bit: u8 = 1u8 << lane;
                if (surviving_frustum & lane_bit) == 0 {
                    rejected_meshlets =
                        rejected_meshlets.saturating_add(node.culled_meshlets[lane]);
                    continue;
                }
                let lane_finite: bool = (node.finite_lane_mask & lane_bit) != 0;
                let mut dist_full: bool = !chunk_on;
                if chunk_on && lane_finite {
                    let (min_sq, max_sq): (f32, f32) = Self::box_distance_sq_range(
                        cam_pos,
                        [node.min_x[lane], node.min_y[lane], node.min_z[lane]],
                        [node.max_x[lane], node.max_y[lane], node.max_z[lane]],
                    );
                    if min_sq > reject_dist_sq {
                        rejected_meshlets =
                            rejected_meshlets.saturating_add(node.culled_meshlets[lane]);
                        continue;
                    }
                    dist_full = max_sq < accept_dist_sq;
                }
                let fully_inside: bool = dist_full && ((frustum_full & lane_bit) != 0);
                let lcount: usize = node.leaf_count[lane] as usize;
                if lcount > 0 {
                    let start: usize = node.child_or_start[lane] as usize;
                    let end: usize = start + lcount;
                    if fully_inside {
                        for &obj_id in leaf_objects[start..end].iter() {
                            let (is_vis, _): (bool, u32) = vis_and_weight(obj_id as usize);
                            if is_vis {
                                visible_out.push(obj_id);
                            }
                        }
                    } else {
                        let mut min_x: [f32; 4] = [0.0; 4];
                        let mut min_y: [f32; 4] = [0.0; 4];
                        let mut min_z: [f32; 4] = [0.0; 4];
                        let mut max_x: [f32; 4] = [0.0; 4];
                        let mut max_y: [f32; 4] = [0.0; 4];
                        let mut max_z: [f32; 4] = [0.0; 4];
                        let mut obj_ids: [u32; 4] = [0; 4];
                        let mut weights: [u32; 4] = [0; 4];
                        let mut vis_flags: u8 = 0;
                        let mut dist_pass: u8 = 0;
                        for sub in 0..lcount {
                            let obj_id: u32 = leaf_objects[start + sub];
                            obj_ids[sub] = obj_id;
                            let (is_vis, m_weight): (bool, u32) = vis_and_weight(obj_id as usize);
                            if !is_vis {
                                continue;
                            }
                            weights[sub] = m_weight;
                            vis_flags |= 1u8 << sub;
                            let wb: AxisAlignedBox3D = objects[obj_id as usize].get_world_bounds();
                            let dist_sq: f32 = wb.center().sub(cam_pos).length_sq();
                            if chunk_on && dist_sq > draw_dist_sq {
                                continue;
                            }
                            let bmin: Vec3 = wb.get_min();
                            let bmax: Vec3 = wb.get_max();
                            min_x[sub] = bmin.get_x();
                            min_y[sub] = bmin.get_y();
                            min_z[sub] = bmin.get_z();
                            max_x[sub] = bmax.get_x();
                            max_y[sub] = bmax.get_y();
                            max_z[sub] = bmax.get_z();
                            dist_pass |= 1u8 << sub;
                        }
                        let leaf_frustum: u8 = if frustum_on && dist_pass != 0 {
                            let aabb4: SimdAabbBatch4 =
                                SimdAabbBatch4::new(min_x, min_y, min_z, max_x, max_y, max_z);
                            cull_aabb_batch4_simd(frustum_planes, &aabb4)
                        } else {
                            0x0F
                        };
                        let active_mask: u8 = dist_pass & leaf_frustum;
                        for sub in 0..lcount {
                            if ((active_mask >> sub) & 1) != 0 {
                                visible_out.push(obj_ids[sub]);
                            } else if ((vis_flags >> sub) & 1) != 0 {
                                rejected_meshlets = rejected_meshlets.saturating_add(weights[sub]);
                            }
                        }
                    }
                } else if sp < stack.len() {
                    stack[sp] = (node.child_or_start[lane], fully_inside);
                    sp += 1;
                }
            }
        }
        visible_out.sort_unstable();
        rejected_meshlets
    }

    /// Traverses `ObjectBvh4` for `World3d` instanced passes, writing ascending visible object indices into `visible_out`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Synchronized object BVH4 built over live or interpolated `World3d` bounds.
    /// - `&Frustum3D` - Active view frustum.
    /// - `Vec3` - Interpolated camera world position.
    /// - `f32` - Squared draw-distance threshold.
    /// - `bool` - Whether frustum culling is enabled.
    /// - `F` - Callback returning `(world_bounds, is_visible)` for each `obj_idx`.
    /// - `&mut Vec<u32>` - Reusable sorted output buffer for surviving visible object indices.
    pub(crate) fn cull_world3d_frustum_distance<F>(
        &self,
        frustum: &Frustum3D,
        cam_pos: Vec3,
        draw_dist_sq: f32,
        frustum_on: bool,
        bounds_and_vis: F,
        visible_out: &mut Vec<u32>,
    ) where
        F: Fn(usize) -> (AxisAlignedBox3D, bool),
    {
        visible_out.clear();
        let Self {
            nodes,
            leaf_objects,
            ..
        } = self;
        if nodes.is_empty() {
            return;
        }
        let frustum_planes: [[f32; 4]; 6] = frustum.get_planes();
        let mut stack: [(u32, bool); 128] = [(0, false); 128];
        let mut sp: usize = 1;
        while sp > 0 {
            sp -= 1;
            let (node_idx, parent_inside): (u32, bool) = stack[sp];
            let node: &ObjectBvh4Node = &nodes[node_idx as usize];
            let vis_mask: u8 = node.visible_lane_mask;
            if vis_mask == 0 {
                continue;
            }
            if parent_inside {
                for lane in 0..(node.valid_count as usize) {
                    if ((vis_mask >> lane) & 1) == 0 {
                        continue;
                    }
                    let lcount: usize = node.leaf_count[lane] as usize;
                    if lcount > 0 {
                        let start: usize = node.child_or_start[lane] as usize;
                        let end: usize = start + lcount;
                        for &obj_id in leaf_objects[start..end].iter() {
                            let (_, is_vis): (AxisAlignedBox3D, bool) =
                                bounds_and_vis(obj_id as usize);
                            if is_vis {
                                visible_out.push(obj_id);
                            }
                        }
                    } else if sp < stack.len() {
                        stack[sp] = (node.child_or_start[lane], true);
                        sp += 1;
                    }
                }
                continue;
            }
            let frustum_pass: u8 = if frustum_on {
                let batch_p: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.min_x, node.min_y, node.min_z, node.max_x, node.max_y, node.max_z,
                );
                cull_aabb_batch4_simd(&frustum_planes, &batch_p) | !node.finite_lane_mask
            } else {
                0x0F
            };
            let surviving_frustum: u8 = vis_mask & frustum_pass;
            let frustum_full: u8 = if !frustum_on {
                node.finite_lane_mask
            } else if (surviving_frustum & node.finite_lane_mask) != 0 {
                let batch_n: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.max_x, node.max_y, node.max_z, node.min_x, node.min_y, node.min_z,
                );
                cull_aabb_batch4_simd(&frustum_planes, &batch_n) & node.finite_lane_mask
            } else {
                0
            };
            for lane in 0..(node.valid_count as usize) {
                if ((vis_mask >> lane) & 1) == 0 {
                    continue;
                }
                let lane_bit: u8 = 1u8 << lane;
                if (surviving_frustum & lane_bit) == 0 {
                    continue;
                }
                let lane_finite: bool = (node.finite_lane_mask & lane_bit) != 0;
                let mut dist_full: bool = false;
                if lane_finite {
                    let bmin: [f32; 3] = [node.min_x[lane], node.min_y[lane], node.min_z[lane]];
                    let bmax: [f32; 3] = [node.max_x[lane], node.max_y[lane], node.max_z[lane]];
                    let (min_sq, max_sq): (f32, f32) =
                        Self::box_distance_sq_range(cam_pos, bmin, bmax);
                    let ex: f32 = bmax[0] - bmin[0];
                    let ey: f32 = bmax[1] - bmin[1];
                    let ez: f32 = bmax[2] - bmin[2];
                    let node_rad_sq: f32 = (ex * ex + (ey * ey + ez * ez)) * 0.25;
                    if min_sq > (draw_dist_sq + node_rad_sq * 4.0) * 1.000_1 + 1.0e-3 {
                        continue;
                    }
                    dist_full = max_sq < draw_dist_sq * 0.999_9 - 1.0e-3;
                }
                let fully_inside: bool = dist_full && ((frustum_full & lane_bit) != 0);
                let lcount: usize = node.leaf_count[lane] as usize;
                if lcount > 0 {
                    let start: usize = node.child_or_start[lane] as usize;
                    let end: usize = start + lcount;
                    if fully_inside {
                        for &obj_id in leaf_objects[start..end].iter() {
                            let (_, is_vis): (AxisAlignedBox3D, bool) =
                                bounds_and_vis(obj_id as usize);
                            if is_vis {
                                visible_out.push(obj_id);
                            }
                        }
                    } else {
                        for &obj_id in leaf_objects[start..end].iter() {
                            let (world_bounds, is_vis): (AxisAlignedBox3D, bool) =
                                bounds_and_vis(obj_id as usize);
                            if !is_vis {
                                continue;
                            }
                            let dist_sq: f32 = world_bounds.center().sub(cam_pos).length_sq();
                            let radius: f32 =
                                world_bounds.get_max().sub(world_bounds.get_min()).length() * 0.5;
                            if dist_sq > draw_dist_sq + radius * radius * 4.0 {
                                continue;
                            }
                            if frustum_on && !frustum.intersects_bounds(&world_bounds) {
                                continue;
                            }
                            visible_out.push(obj_id);
                        }
                    }
                } else if sp < stack.len() {
                    stack[sp] = (node.child_or_start[lane], fully_inside);
                    sp += 1;
                }
            }
        }
        visible_out.sort_unstable();
    }

    /// Traverses `ObjectBvh4` for `Renderer3D::render_world_internal`, emitting `(dist_sq, obj_idx)` with exact closest-point draw-distance and frustum parity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Synchronized object BVH4 built over `World3D::objects`.
    /// - `&[SceneObject3D]` - World scene objects slice.
    /// - `&Frustum3D` - Active camera frustum.
    /// - `(Vec3, f32)` - Camera world-space position and squared draw-distance limit when `chunk_on` is true.
    /// - `(bool, bool)` - `(chunk_on, frustum_on)` culling toggles.
    /// - `F` - Visibility predicate returning `world.is_object_visible(obj_idx)`.
    /// - `&mut Vec<(f32, usize)>` - Destination buffer receiving `(dist_sq, obj_idx)` for surviving visible objects.
    pub(crate) fn cull_renderer_visible<F>(
        &self,
        objects: &[SceneObject3D],
        frustum: &Frustum3D,
        cam_spec: (Vec3, f32),
        flags: (bool, bool),
        is_visible: F,
        visible_out: &mut Vec<(f32, usize)>,
    ) where
        F: Fn(usize) -> bool,
    {
        let (cam_pos, draw_dist_sq): (Vec3, f32) = cam_spec;
        let (chunk_on, frustum_on): (bool, bool) = flags;
        visible_out.clear();
        let Self {
            nodes,
            leaf_objects,
            ..
        } = self;
        if nodes.is_empty() {
            return;
        }
        let frustum_planes: [[f32; 4]; 6] = frustum.get_planes();
        let mut stack: [(u32, bool); 128] = [(0, false); 128];
        let mut sp: usize = 1;
        while sp > 0 {
            sp -= 1;
            let (node_idx, parent_inside): (u32, bool) = stack[sp];
            let node: &ObjectBvh4Node = &nodes[node_idx as usize];
            let vis_mask: u8 = node.visible_lane_mask;
            if vis_mask == 0 {
                continue;
            }
            if parent_inside {
                for lane in 0..(node.valid_count as usize) {
                    if ((vis_mask >> lane) & 1) == 0 {
                        continue;
                    }
                    let lcount: usize = node.leaf_count[lane] as usize;
                    if lcount > 0 {
                        let start: usize = node.child_or_start[lane] as usize;
                        let end: usize = start + lcount;
                        for &obj_id in leaf_objects[start..end].iter() {
                            let obj_idx: usize = obj_id as usize;
                            if is_visible(obj_idx) {
                                let bounds: AxisAlignedBox3D = objects[obj_idx].get_world_bounds();
                                let dist_sq: f32 = bounds.center().sub(cam_pos).length_sq();
                                visible_out.push((dist_sq, obj_idx));
                            }
                        }
                    } else if sp < stack.len() {
                        stack[sp] = (node.child_or_start[lane], true);
                        sp += 1;
                    }
                }
                continue;
            }
            let frustum_pass: u8 = if frustum_on {
                let batch_p: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.min_x, node.min_y, node.min_z, node.max_x, node.max_y, node.max_z,
                );
                cull_aabb_batch4_simd(&frustum_planes, &batch_p) | !node.finite_lane_mask
            } else {
                0x0F
            };
            let surviving_frustum: u8 = vis_mask & frustum_pass;
            let frustum_full: u8 = if !frustum_on {
                node.finite_lane_mask
            } else if (surviving_frustum & node.finite_lane_mask) != 0 {
                let batch_n: SimdAabbBatch4 = SimdAabbBatch4::new(
                    node.max_x, node.max_y, node.max_z, node.min_x, node.min_y, node.min_z,
                );
                cull_aabb_batch4_simd(&frustum_planes, &batch_n) & node.finite_lane_mask
            } else {
                0
            };
            for lane in 0..(node.valid_count as usize) {
                if ((vis_mask >> lane) & 1) == 0 {
                    continue;
                }
                let lane_bit: u8 = 1u8 << lane;
                if (surviving_frustum & lane_bit) == 0 {
                    continue;
                }
                let lane_finite: bool = (node.finite_lane_mask & lane_bit) != 0;
                let mut dist_full: bool = !chunk_on;
                if chunk_on && lane_finite {
                    let bmin: [f32; 3] = [node.min_x[lane], node.min_y[lane], node.min_z[lane]];
                    let bmax: [f32; 3] = [node.max_x[lane], node.max_y[lane], node.max_z[lane]];
                    let (min_sq, max_sq): (f32, f32) =
                        Self::box_distance_sq_range(cam_pos, bmin, bmax);
                    if min_sq > draw_dist_sq * 1.000_1 + 1.0e-3 {
                        continue;
                    }
                    dist_full = max_sq < draw_dist_sq * 0.999_9 - 1.0e-3;
                }
                let fully_inside: bool = dist_full && ((frustum_full & lane_bit) != 0);
                let lcount: usize = node.leaf_count[lane] as usize;
                if lcount > 0 {
                    let start: usize = node.child_or_start[lane] as usize;
                    let end: usize = start + lcount;
                    if fully_inside {
                        for &obj_id in leaf_objects[start..end].iter() {
                            let obj_idx: usize = obj_id as usize;
                            if is_visible(obj_idx) {
                                let bounds: AxisAlignedBox3D = objects[obj_idx].get_world_bounds();
                                let dist_sq: f32 = bounds.center().sub(cam_pos).length_sq();
                                visible_out.push((dist_sq, obj_idx));
                            }
                        }
                    } else {
                        for &obj_id in leaf_objects[start..end].iter() {
                            let obj_idx: usize = obj_id as usize;
                            if !is_visible(obj_idx) {
                                continue;
                            }
                            let bounds: AxisAlignedBox3D = objects[obj_idx].get_world_bounds();
                            let dist_sq: f32 = bounds.center().sub(cam_pos).length_sq();
                            if chunk_on {
                                let bmin: Vec3 = bounds.get_min();
                                let bmax: Vec3 = bounds.get_max();
                                if bmin.get_x() <= bmax.get_x()
                                    && bmin.get_y() <= bmax.get_y()
                                    && bmin.get_z() <= bmax.get_z()
                                {
                                    let cx: f32 = cam_pos.get_x().clamp(bmin.get_x(), bmax.get_x());
                                    let cy: f32 = cam_pos.get_y().clamp(bmin.get_y(), bmax.get_y());
                                    let cz: f32 = cam_pos.get_z().clamp(bmin.get_z(), bmax.get_z());
                                    let closest_dist_sq: f32 =
                                        Vec3::new(cx, cy, cz).sub(cam_pos).length_sq();
                                    if closest_dist_sq > draw_dist_sq {
                                        continue;
                                    }
                                }
                            }
                            if frustum_on && !frustum.intersects_bounds(&bounds) {
                                continue;
                            }
                            visible_out.push((dist_sq, obj_idx));
                        }
                    }
                } else if sp < stack.len() {
                    stack[sp] = (node.child_or_start[lane], fully_inside);
                    sp += 1;
                }
            }
        }
    }
}
