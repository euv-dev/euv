use super::*;

/// Default energy-conserving GGX LTC area-light evaluator.
impl Default for LtcAreaLightEvaluator {
    /// Creates an energy-conserving `LtcAreaLightEvaluator` with `min_roughness = 0.04`.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured GGX LTC area-light evaluator.
    fn default() -> Self {
        Self {
            energy_conserving: true,
            min_roughness: LTC_MIN_ROUGHNESS,
        }
    }
}

/// Analytical GGX specular and Lambertian diffuse Linearly Transformed Cosines evaluation for `LtcAreaLightEvaluator`.
impl LtcAreaLightEvaluator {
    /// Bilinearly samples the precomputed GGX LTC inverse matrix and Split-Sum Fresnel amplitudes at `(roughness, n_dot_v)`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Surface perceptual roughness in `[0.04, 1.0]`.
    /// - `f32` - Clamped cosine between surface normal and view direction `N·V`.
    ///
    /// # Returns
    ///
    /// - `LtcLutSample` - Smoothly interpolated inverse LTC matrix and Fresnel amplitudes.
    #[must_use]
    pub fn sample_lut(&self, roughness: f32, n_dot_v: f32) -> LtcLutSample {
        let min_r: f32 = self.get_min_roughness().clamp(LTC_MIN_ROUGHNESS, 0.99);
        let safe_r: f32 = if roughness.is_finite() {
            roughness.clamp(min_r, 1.0)
        } else {
            0.5
        };
        let safe_ndotv: f32 = if n_dot_v.is_finite() {
            n_dot_v.clamp(0.015, 1.0)
        } else {
            1.0
        };
        let u_norm: f32 =
            ((safe_r - LTC_MIN_ROUGHNESS) / (1.0 - LTC_MIN_ROUGHNESS)).clamp(0.0, 1.0);
        let v_norm: f32 =
            ((1.0 - safe_ndotv).max(0.0).sqrt() / LTC_MAX_SQRT_OM_NDOTV).clamp(0.0, 1.0);
        let max_idx: usize = LTC_LUT_DIM - 1;
        let fy: f32 = u_norm * (max_idx as f32);
        let fx: f32 = v_norm * (max_idx as f32);
        let y0: usize = (fy.floor() as usize).min(max_idx);
        let x0: usize = (fx.floor() as usize).min(max_idx);
        let y1: usize = (y0 + 1).min(max_idx);
        let x1: usize = (x0 + 1).min(max_idx);
        let ty: f32 = fy - (y0 as f32);
        let tx: f32 = fx - (x0 as f32);
        let i00: usize = y0 * LTC_LUT_DIM + x0;
        let i10: usize = y0 * LTC_LUT_DIM + x1;
        let i01: usize = y1 * LTC_LUT_DIM + x0;
        let i11: usize = y1 * LTC_LUT_DIM + x1;
        let w00: f32 = (1.0 - tx) * (1.0 - ty);
        let w10: f32 = tx * (1.0 - ty);
        let w01: f32 = (1.0 - tx) * ty;
        let w11: f32 = tx * ty;
        let m00: f32 = LTC_INV_M_LUT[i00][0] * w00
            + LTC_INV_M_LUT[i10][0] * w10
            + LTC_INV_M_LUT[i01][0] * w01
            + LTC_INV_M_LUT[i11][0] * w11;
        let m02: f32 = LTC_INV_M_LUT[i00][1] * w00
            + LTC_INV_M_LUT[i10][1] * w10
            + LTC_INV_M_LUT[i01][1] * w01
            + LTC_INV_M_LUT[i11][1] * w11;
        let m11: f32 = LTC_INV_M_LUT[i00][2] * w00
            + LTC_INV_M_LUT[i10][2] * w10
            + LTC_INV_M_LUT[i01][2] * w01
            + LTC_INV_M_LUT[i11][2] * w11;
        let m20: f32 = LTC_INV_M_LUT[i00][3] * w00
            + LTC_INV_M_LUT[i10][3] * w10
            + LTC_INV_M_LUT[i01][3] * w01
            + LTC_INV_M_LUT[i11][3] * w11;
        let m22: f32 = LTC_INV_M_LUT[i00][4] * w00
            + LTC_INV_M_LUT[i10][4] * w10
            + LTC_INV_M_LUT[i01][4] * w01
            + LTC_INV_M_LUT[i11][4] * w11;
        let mut t1: f32 = LTC_AMP_LUT[i00][0] * w00
            + LTC_AMP_LUT[i10][0] * w10
            + LTC_AMP_LUT[i01][0] * w01
            + LTC_AMP_LUT[i11][0] * w11;
        let mut t2: f32 = LTC_AMP_LUT[i00][1] * w00
            + LTC_AMP_LUT[i10][1] * w10
            + LTC_AMP_LUT[i01][1] * w01
            + LTC_AMP_LUT[i11][1] * w11;
        t1 = t1.clamp(0.0, 1.0);
        t2 = t2.clamp(0.0, 1.0);
        if self.get_energy_conserving() && (t1 + t2) > 1.0 {
            let inv_sum: f32 = 1.0 / (t1 + t2);
            t1 *= inv_sum;
            t2 *= inv_sum;
        }
        LtcLutSample::new([[m00, 0.0, m02], [0.0, m11, 0.0], [m20, 0.0, m22]], t1, t2)
    }

    /// Evaluates analytical GGX specular + Lambertian diffuse LTC shading for any `RigAreaLight3D` (`Rect`, `Disk`, or `Tube`).
    ///
    /// # Arguments
    ///
    /// - `&RigAreaLight3D` - Physical area light emitter.
    /// - `Vec3` - World-space shading position.
    /// - `Vec3` - Surface normal vector.
    /// - `Vec3` - Outgoing view direction pointing toward camera.
    /// - `&PbrMaterial` - Metallic-roughness PBR material.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR reflected RGB radiance (strictly finite and non-negative).
    #[must_use]
    pub fn evaluate_area_light(
        &self,
        light: &RigAreaLight3D,
        world_pos: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        material: &PbrMaterial,
    ) -> Vec3 {
        match light.get_shape() {
            RigAreaLightShape3D::Rect => {
                self.evaluate_rect(light, world_pos, normal, view_dir, material)
            }
            RigAreaLightShape3D::Disk => {
                self.evaluate_disk(light, world_pos, normal, view_dir, material)
            }
            RigAreaLightShape3D::Tube => {
                self.evaluate_tube(light, world_pos, normal, view_dir, material)
            }
        }
    }

    /// Evaluates exact Heitz et al. LTC shading for a rectangular quad area light.
    ///
    /// # Arguments
    ///
    /// - `&RigAreaLight3D` - Rectangular area light.
    /// - `Vec3` - World-space shading position.
    /// - `Vec3` - Surface normal vector.
    /// - `Vec3` - Outgoing view direction pointing toward camera.
    /// - `&PbrMaterial` - Metallic-roughness PBR material.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR reflected RGB radiance.
    #[must_use]
    pub fn evaluate_rect(
        &self,
        light: &RigAreaLight3D,
        world_pos: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        material: &PbrMaterial,
    ) -> Vec3 {
        let intensity: f32 = light.get_intensity();
        if !intensity.is_finite() || intensity <= 1.0e-6 {
            return Vec3::zero();
        }
        let from_light: Vec3 = world_pos.sub(light.get_position());
        if !light.get_two_sided() && from_light.dot(light.get_direction()) <= 0.0 {
            return Vec3::zero();
        }
        let range_window: f32 =
            Self::smooth_range_window(from_light.length_sq(), light.get_range());
        if range_window <= 0.0 {
            return Vec3::zero();
        }
        let (t1, t2, unit_n): (Vec3, Vec3, Vec3) = ltc_tangent_frame(normal, view_dir);
        let corners_world: [Vec3; 4] = light.quad_corners();
        let mut corners_local: [Vec3; 4] = [Vec3::zero(); 4];
        for idx in 0..4usize {
            let rel: Vec3 = corners_world[idx].sub(world_pos);
            corners_local[idx] = Vec3::new(rel.dot(t1), rel.dot(t2), rel.dot(unit_n));
        }
        let n_dot_v: f32 = unit_n.dot(view_dir.normalize()).clamp(0.015, 1.0);
        let lut: LtcLutSample = self.sample_lut(material.get_roughness(), n_dot_v);
        let identity: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let diff_form: f32 = integrate_ltc_polygon(&corners_local, identity, light.get_two_sided());
        let spec_form: f32 =
            integrate_ltc_polygon(&corners_local, lut.get_inv_matrix(), light.get_two_sided());
        self.combine_ltc_terms(light, material, lut, diff_form, spec_form, range_window)
    }

    /// Evaluates exact horizon-clipped LTC shading for an elliptical/circular disk area light.
    ///
    /// # Arguments
    ///
    /// - `&RigAreaLight3D` - Disk area light.
    /// - `Vec3` - World-space shading position.
    /// - `Vec3` - Surface normal vector.
    /// - `Vec3` - Outgoing view direction pointing toward camera.
    /// - `&PbrMaterial` - Metallic-roughness PBR material.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR reflected RGB radiance.
    #[must_use]
    pub fn evaluate_disk(
        &self,
        light: &RigAreaLight3D,
        world_pos: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        material: &PbrMaterial,
    ) -> Vec3 {
        let intensity: f32 = light.get_intensity();
        if !intensity.is_finite() || intensity <= 1.0e-6 {
            return Vec3::zero();
        }
        let from_light: Vec3 = world_pos.sub(light.get_position());
        if !light.get_two_sided() && from_light.dot(light.get_direction()) <= 0.0 {
            return Vec3::zero();
        }
        let range_window: f32 =
            Self::smooth_range_window(from_light.length_sq(), light.get_range());
        if range_window <= 0.0 {
            return Vec3::zero();
        }
        let (t1, t2, unit_n): (Vec3, Vec3, Vec3) = ltc_tangent_frame(normal, view_dir);
        let n_seg: f32 = LTC_DISK_SEGMENTS as f32;
        let area_match: f32 = (TAU / (n_seg * (TAU / n_seg).sin())).sqrt();
        let rx: f32 = light.get_width() * 0.5 * area_match;
        let ry: f32 = light.get_height() * 0.5 * area_match;
        let light_pos: Vec3 = light.get_position();
        let right: Vec3 = light.get_right();
        let up: Vec3 = light.get_up();
        let mut poly_local: [Vec3; LTC_DISK_SEGMENTS] = [Vec3::zero(); LTC_DISK_SEGMENTS];
        for (idx, slot) in poly_local.iter_mut().enumerate() {
            let angle: f32 = -TAU * ((idx as f32) / n_seg);
            let world_v: Vec3 = light_pos
                .add(right.scale(angle.cos() * rx))
                .add(up.scale(angle.sin() * ry));
            let rel: Vec3 = world_v.sub(world_pos);
            *slot = Vec3::new(rel.dot(t1), rel.dot(t2), rel.dot(unit_n));
        }
        let n_dot_v: f32 = unit_n.dot(view_dir.normalize()).clamp(0.015, 1.0);
        let lut: LtcLutSample = self.sample_lut(material.get_roughness(), n_dot_v);
        let identity: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let diff_form: f32 = integrate_ltc_polygon(&poly_local, identity, light.get_two_sided());
        let spec_form: f32 =
            integrate_ltc_polygon(&poly_local, lut.get_inv_matrix(), light.get_two_sided());
        self.combine_ltc_terms(light, material, lut, diff_form, spec_form, range_window)
    }

    /// Evaluates analytical LTC shading for a linear capsule/tube area light.
    ///
    /// # Arguments
    ///
    /// - `&RigAreaLight3D` - Tube/capsule area light.
    /// - `Vec3` - World-space shading position.
    /// - `Vec3` - Surface normal vector.
    /// - `Vec3` - Outgoing view direction pointing toward camera.
    /// - `&PbrMaterial` - Metallic-roughness PBR material.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Linear HDR reflected RGB radiance.
    #[must_use]
    pub fn evaluate_tube(
        &self,
        light: &RigAreaLight3D,
        world_pos: Vec3,
        normal: Vec3,
        view_dir: Vec3,
        material: &PbrMaterial,
    ) -> Vec3 {
        let intensity: f32 = light.get_intensity();
        if !intensity.is_finite() || intensity <= 1.0e-6 {
            return Vec3::zero();
        }
        let (end_a, end_b): (Vec3, Vec3) = light.tube_endpoints();
        let seg: Vec3 = end_b.sub(end_a);
        let seg_len_sq: f32 = seg.length_sq();
        let closest: Vec3 = if seg_len_sq > 1.0e-8 {
            let proj_t: f32 = (world_pos.sub(end_a).dot(seg) / seg_len_sq).clamp(0.0, 1.0);
            end_a.add(seg.scale(proj_t))
        } else {
            light.get_position()
        };
        let range_window: f32 =
            Self::smooth_range_window(world_pos.sub(closest).length_sq(), light.get_range());
        if range_window <= 0.0 {
            return Vec3::zero();
        }
        let (t1, t2, unit_n): (Vec3, Vec3, Vec3) = ltc_tangent_frame(normal, view_dir);
        let rel_a: Vec3 = end_a.sub(world_pos);
        let rel_b: Vec3 = end_b.sub(world_pos);
        let local_a: Vec3 = Vec3::new(rel_a.dot(t1), rel_a.dot(t2), rel_a.dot(unit_n));
        let local_b: Vec3 = Vec3::new(rel_b.dot(t1), rel_b.dot(t2), rel_b.dot(unit_n));
        let tube_rad: f32 = light.tube_radius();
        let n_dot_v: f32 = unit_n.dot(view_dir.normalize()).clamp(0.015, 1.0);
        let lut: LtcLutSample = self.sample_lut(material.get_roughness(), n_dot_v);
        let identity: [[f32; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let diff_form: f32 =
            evaluate_ltc_segment_line_integral(local_a, local_b, tube_rad, identity);
        let spec_form: f32 =
            evaluate_ltc_segment_line_integral(local_a, local_b, tube_rad, lut.get_inv_matrix());
        self.combine_ltc_terms(light, material, lut, diff_form, spec_form, range_window)
    }

    /// Computes Lagarde smooth distance window `saturate(1 - (d/range)^4)^2` without dividing by distance.
    ///
    /// # Arguments
    ///
    /// - `f32` - Squared distance in square meters.
    /// - `f32` - Maximum cutoff range (`<= 0.0` disables cutoff).
    ///
    /// # Returns
    ///
    /// - `f32` - Smooth range window scalar in `[0.0, 1.0]`.
    #[must_use]
    fn smooth_range_window(distance_sq: f32, range: f32) -> f32 {
        if !range.is_finite() || range <= 0.0 {
            return 1.0;
        }
        let ratio_sq: f32 = distance_sq / (range * range).max(1.0e-4);
        let win: f32 = (1.0 - ratio_sq * ratio_sq).clamp(0.0, 1.0);
        win * win
    }

    /// Combines diffuse and specular LTC solid-angle integrals with energy-conserving metallic-roughness Fresnel weighting.
    ///
    /// # Arguments
    ///
    /// - `&RigAreaLight3D` - Source area light.
    /// - `&PbrMaterial` - Metallic-roughness PBR surface material.
    /// - `LtcLutSample` - Precomputed GGX Fresnel amplitudes.
    /// - `f32` - Clamped diffuse solid-angle form factor in `[0.0, 1.0]`.
    /// - `f32` - Clamped GGX specular solid-angle form factor in `[0.0, 1.0]`.
    /// - `f32` - Smooth range attenuation window in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Energy-conserving linear HDR reflected RGB radiance.
    #[must_use]
    fn combine_ltc_terms(
        &self,
        light: &RigAreaLight3D,
        material: &PbrMaterial,
        lut: LtcLutSample,
        diff_form: f32,
        spec_form: f32,
        range_window: f32,
    ) -> Vec3 {
        let base_col: Vec3 = Vec3::new(
            material.get_base_color().get_x().clamp(0.0, 1.0),
            material.get_base_color().get_y().clamp(0.0, 1.0),
            material.get_base_color().get_z().clamp(0.0, 1.0),
        );
        let metallic: f32 = material.get_metallic().clamp(0.0, 1.0);
        let dielectric_f0: Vec3 = Vec3::splat(0.04);
        let f0: Vec3 = dielectric_f0.lerp(base_col, metallic);
        let t1: f32 = lut.get_fresnel_scale();
        let t2: f32 = lut.get_fresnel_bias();
        let spec_albedo: Vec3 = Vec3::new(
            (f0.get_x() * t1 + t2).clamp(0.0, 1.0),
            (f0.get_y() * t1 + t2).clamp(0.0, 1.0),
            (f0.get_z() * t1 + t2).clamp(0.0, 1.0),
        );
        let kd: Vec3 = if self.get_energy_conserving() {
            Vec3::new(
                ((1.0 - spec_albedo.get_x()) * (1.0 - metallic)).clamp(0.0, 1.0),
                ((1.0 - spec_albedo.get_y()) * (1.0 - metallic)).clamp(0.0, 1.0),
                ((1.0 - spec_albedo.get_z()) * (1.0 - metallic)).clamp(0.0, 1.0),
            )
        } else {
            Vec3::splat(1.0 - metallic)
        };
        let diffuse_rgb: Vec3 = base_col.mul(kd).scale(diff_form.clamp(0.0, 1.0));
        let specular_rgb: Vec3 = spec_albedo.scale(spec_form.clamp(0.0, 1.0));
        let light_col: Vec3 = light.get_color();
        let light_rad: Vec3 = Vec3::new(
            light_col.get_x().max(0.0),
            light_col.get_y().max(0.0),
            light_col.get_z().max(0.0),
        )
        .scale(light.get_intensity().max(0.0) * range_window);
        let out: Vec3 = diffuse_rgb.add(specular_rgb).mul(light_rad);
        Vec3::new(
            if out.get_x().is_finite() {
                out.get_x().max(0.0)
            } else {
                0.0
            },
            if out.get_y().is_finite() {
                out.get_y().max(0.0)
            } else {
                0.0
            },
            if out.get_z().is_finite() {
                out.get_z().max(0.0)
            } else {
                0.0
            },
        )
    }
}

/// Extended static associated API wrappers on `LtcAreaLightEvaluator`.
impl LtcAreaLightEvaluator {
    /// Clips a 4-vertex quadrilateral against the upper-hemisphere horizon plane `z >= 0` with zero heap allocations.
    ///
    /// # Arguments
    ///
    /// - `[Vec3; 4]` - Quad vertices in local shading or cosine space.
    ///
    /// # Returns
    ///
    /// - `([Vec3; 5], usize)` - Clipped vertex array and active vertex count (`0`, `3`, `4`, or `5`).
    #[must_use]
    pub fn clip_quad_to_horizon(vertices: [Vec3; 4]) -> ([Vec3; 5], usize) {
        clip_quad_to_horizon(vertices)
    }
}
