use super::*;

/// Default pre-allocated atmospheric height-fog and god-ray volume for `VolumetricFogVolume3D`.
impl Default for VolumetricFogVolume3D {
    /// Creates a default `VolumetricFogVolume3D` with forward-scattering Mie anisotropy (`g = 0.72`) and pre-allocated `16 x 9 x 32` froxels.
    ///
    /// # Returns
    ///
    /// - `Self` - Default volumetric fog volume.
    fn default() -> Self {
        Self::new(
            VOLUMETRIC_DEFAULT_FROXEL_NX,
            VOLUMETRIC_DEFAULT_FROXEL_NY,
            VOLUMETRIC_DEFAULT_FROXEL_NZ,
        )
    }
}

/// Height-fog evaluation, shadow-occluded god-ray raymarching, and zero-allocation froxel integration for `VolumetricFogVolume3D`.
impl VolumetricFogVolume3D {
    /// Creates a `VolumetricFogVolume3D` with pre-allocated `nx x ny x nz` volumetric froxel slices.
    ///
    /// # Arguments
    ///
    /// - `usize` - Horizontal froxel grid dimension (`>= 1`).
    /// - `usize` - Vertical froxel grid dimension (`>= 1`).
    /// - `usize` - Exponential depth slice count (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-allocated volumetric fog volume.
    #[must_use]
    pub fn new(froxel_nx: usize, froxel_ny: usize, froxel_nz: usize) -> Self {
        let nx: usize = froxel_nx.max(1);
        let ny: usize = froxel_ny.max(1);
        let nz: usize = froxel_nz.max(1);
        Self {
            base_density: 0.018,
            height_falloff: 0.08,
            base_height: 0.0,
            scattering_albedo: Vec3::new(0.86, 0.90, 0.96),
            extinction_scale: 1.0,
            anisotropy_g: 0.72,
            powder_strength: 0.35,
            ambient_inscatter: Vec3::new(0.06, 0.08, 0.12),
            max_distance: 160.0,
            raymarch_steps: 24,
            froxel_nx: nx,
            froxel_ny: ny,
            froxel_nz: nz,
            froxel_near: 0.5,
            froxel_far: 160.0,
            froxel_buffer: vec![[0.0, 0.0, 0.0, 1.0]; nx * ny * nz],
        }
    }

    /// Evaluates the exponential height-fog extinction density at `world_pos`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space sample position.
    ///
    /// # Returns
    ///
    /// - `f32` - Non-negative volumetric extinction coefficient in inverse meters.
    #[must_use]
    pub fn evaluate_height_fog_density(&self, world_pos: Vec3) -> f32 {
        let base_d: f32 = self.get_base_density().max(0.0);
        let scale: f32 = self.get_extinction_scale().max(0.0);
        let rel_h: f32 = (world_pos.get_y() - self.get_base_height()).max(0.0);
        let falloff: f32 = self.get_height_falloff().max(0.0);
        let density: f32 = base_d * scale * (-falloff * rel_h).exp();
        if density.is_finite() {
            density.max(0.0)
        } else {
            0.0
        }
    }

    /// Raymarches exponential height fog and crepuscular god-rays using Henyey-Greenstein Mie phase, Beer-Powder scattering, and a shadow-visibility callback.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - World-space ray origin.
    /// - `Vec3` - Ray direction vector (normalized internally).
    /// - `f32` - Maximum raymarch distance to surface hit in meters.
    /// - `Vec3` - Unit direction vector pointing toward the sun or primary light.
    /// - `Vec3` - Linear HDR RGB solar radiance entering the volume.
    /// - `F` - Shadow visibility callback returning `0.0` (fully occluded) to `1.0` (fully sunlit) at any world point.
    ///
    /// # Returns
    ///
    /// - `VolumetricScatterResult3D` - Finite non-negative in-scattered radiance and transmittance strictly in `[0.0, 1.0]`.
    #[must_use]
    pub fn raymarch_with_shadow<F>(
        &self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_dist: f32,
        sun_dir: Vec3,
        sun_radiance: Vec3,
        shadow_visibility: F,
    ) -> VolumetricScatterResult3D
    where
        F: Fn(Vec3) -> f32,
    {
        let dist: f32 = if max_dist.is_finite() {
            max_dist.clamp(0.0, self.get_max_distance().max(0.0))
        } else {
            self.get_max_distance().max(0.0)
        };
        if dist <= 1.0e-4 {
            return VolumetricScatterResult3D::new(Vec3::zero(), 1.0);
        }
        let dir: Vec3 = ray_dir.normalize();
        let s_dir: Vec3 = sun_dir.normalize();
        let steps: usize = self.get_raymarch_steps().clamp(1, 128);
        let ds: f32 = dist / (steps as f32);
        let phase: f32 = henyey_greenstein_phase(dir.dot(s_dir), self.get_anisotropy_g());
        let albedo: Vec3 = Vec3::new(
            self.get_scattering_albedo().get_x().clamp(0.0, 1.0),
            self.get_scattering_albedo().get_y().clamp(0.0, 1.0),
            self.get_scattering_albedo().get_z().clamp(0.0, 1.0),
        );
        let safe_sun_rad: Vec3 = Vec3::new(
            sun_radiance.get_x().max(0.0),
            sun_radiance.get_y().max(0.0),
            sun_radiance.get_z().max(0.0),
        );
        let ambient: Vec3 = Vec3::new(
            self.get_ambient_inscatter().get_x().max(0.0),
            self.get_ambient_inscatter().get_y().max(0.0),
            self.get_ambient_inscatter().get_z().max(0.0),
        );
        let powder_k: f32 = self.get_powder_strength().clamp(0.0, 1.0);
        let mut transmittance: f32 = 1.0;
        let mut accum_tau: f32 = 0.0;
        let mut inscatter: Vec3 = Vec3::zero();
        for idx in 0..steps {
            let t: f32 = ((idx as f32) + 0.5) * ds;
            let sample_pos: Vec3 = ray_origin.add(dir.scale(t));
            let sigma_t: f32 = self.evaluate_height_fog_density(sample_pos);
            if sigma_t <= VOLUMETRIC_MIN_EXTINCTION {
                continue;
            }
            let step_tau: f32 = sigma_t * ds;
            accum_tau += step_tau;
            let vis: f32 = shadow_visibility(sample_pos).clamp(0.0, 1.0);
            let light_od: f32 = (sigma_t * 12.0).max(0.0);
            let powder_atten: f32 = beer_powder_transmittance(light_od, powder_k);
            let step_trans: f32 = beer_lambert_transmittance(step_tau);
            let direct_s: Vec3 = safe_sun_rad.scale(vis * phase * powder_atten);
            let scatter_coeff: Vec3 = albedo.scale(sigma_t);
            let s_total: Vec3 = direct_s.add(ambient).mul(scatter_coeff);
            let s_int: Vec3 = s_total.scale((1.0 - step_trans) / sigma_t);
            inscatter = inscatter.add(s_int.scale(transmittance));
            transmittance = (transmittance * step_trans).clamp(0.0, 1.0);
        }
        let final_t: f32 = beer_lambert_transmittance(accum_tau).min(transmittance);
        VolumetricScatterResult3D::new(
            Vec3::new(
                if inscatter.get_x().is_finite() {
                    inscatter.get_x().max(0.0)
                } else {
                    0.0
                },
                if inscatter.get_y().is_finite() {
                    inscatter.get_y().max(0.0)
                } else {
                    0.0
                },
                if inscatter.get_z().is_finite() {
                    inscatter.get_z().max(0.0)
                } else {
                    0.0
                },
            ),
            final_t.clamp(0.0, 1.0),
        )
    }

    /// Composes a shaded surface radiance with volumetric fog extinction and in-scattering.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Unattenuated linear HDR surface radiance.
    /// - `VolumetricScatterResult3D` - Integrated volumetric scatter result.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Composited linear HDR radiance.
    #[must_use]
    pub fn compose_radiance(
        &self,
        scene_radiance: Vec3,
        scatter: VolumetricScatterResult3D,
    ) -> Vec3 {
        let t: f32 = scatter.get_transmittance().clamp(0.0, 1.0);
        let safe_scene: Vec3 = Vec3::new(
            scene_radiance.get_x().max(0.0),
            scene_radiance.get_y().max(0.0),
            scene_radiance.get_z().max(0.0),
        );
        safe_scene.scale(t).add(scatter.get_in_scattered_radiance())
    }

    /// Rebuilds the pre-allocated 3D volumetric froxel grid front-to-back with zero steady-state heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&Camera3D` - Active 3D perspective camera.
    /// - `f32` - Viewport aspect ratio.
    /// - `Vec3` - Unit sun/light direction vector.
    /// - `Vec3` - Linear HDR solar radiance.
    /// - `F` - Shadow visibility callback returning `[0.0, 1.0]` at any world point.
    pub fn rebuild_froxels<F>(
        &mut self,
        camera: &Camera3D,
        aspect: f32,
        sun_dir: Vec3,
        sun_radiance: Vec3,
        shadow_visibility: F,
    ) where
        F: Fn(Vec3) -> f32,
    {
        let nx: usize = self.get_froxel_nx();
        let ny: usize = self.get_froxel_ny();
        let nz: usize = self.get_froxel_nz();
        let near_p: f32 = camera.get_near().max(0.25);
        let far_p: f32 = camera
            .get_far()
            .min(self.get_max_distance().max(near_p + 1.0));
        self.set_froxel_near(near_p);
        self.set_froxel_far(far_p);
        let safe_aspect: f32 = aspect.max(0.1);
        let eff_fov: f32 = Camera3D::effective_vertical_fov_rad(camera.get_fov_deg(), safe_aspect);
        let tan_half_y: f32 = (eff_fov * 0.5).tan().max(0.05);
        let tan_half_x: f32 = tan_half_y * safe_aspect;
        let cam_pos: Vec3 = camera.get_position();
        let cam_fwd: Vec3 = camera.forward();
        let cam_right: Vec3 = camera.right();
        let cam_up: Vec3 = cam_right.cross(cam_fwd).normalize();
        let s_dir: Vec3 = sun_dir.normalize();
        let base_d: f32 = self.get_base_density().max(0.0);
        let ext_scale: f32 = self.get_extinction_scale().max(0.0);
        let falloff: f32 = self.get_height_falloff().max(0.0);
        let base_h: f32 = self.get_base_height();
        let anisotropy: f32 = self.get_anisotropy_g();
        let powder_k: f32 = self.get_powder_strength().clamp(0.0, 1.0);
        let albedo: Vec3 = Vec3::new(
            self.get_scattering_albedo().get_x().clamp(0.0, 1.0),
            self.get_scattering_albedo().get_y().clamp(0.0, 1.0),
            self.get_scattering_albedo().get_z().clamp(0.0, 1.0),
        );
        let safe_sun: Vec3 = Vec3::new(
            sun_radiance.get_x().max(0.0),
            sun_radiance.get_y().max(0.0),
            sun_radiance.get_z().max(0.0),
        );
        let ambient: Vec3 = Vec3::new(
            self.get_ambient_inscatter().get_x().max(0.0),
            self.get_ambient_inscatter().get_y().max(0.0),
            self.get_ambient_inscatter().get_z().max(0.0),
        );
        let depth_ratio: f32 = (far_p / near_p).max(1.01);
        let buf: &mut Vec<[f32; 4]> = self.get_mut_froxel_buffer();
        for iy in 0..ny {
            let ndc_y: f32 = (((iy as f32) + 0.5) / (ny as f32)) * 2.0 - 1.0;
            for ix in 0..nx {
                let ndc_x: f32 = (((ix as f32) + 0.5) / (nx as f32)) * 2.0 - 1.0;
                let ray_dir: Vec3 = cam_fwd
                    .add(cam_right.scale(ndc_x * tan_half_x))
                    .add(cam_up.scale(ndc_y * tan_half_y))
                    .normalize();
                let phase: f32 = henyey_greenstein_phase(ray_dir.dot(s_dir), anisotropy);
                let mut accum_rad: Vec3 = Vec3::zero();
                let mut accum_t: f32 = 1.0;
                let mut prev_z: f32 = near_p;
                for iz in 0..nz {
                    let frac: f32 = ((iz + 1) as f32) / (nz as f32);
                    let next_z: f32 = near_p * depth_ratio.powf(frac);
                    let mid_z: f32 = 0.5 * (prev_z + next_z);
                    let ds: f32 = (next_z - prev_z).max(1.0e-4);
                    let sample_pos: Vec3 = cam_pos.add(ray_dir.scale(mid_z));
                    let rel_h: f32 = (sample_pos.get_y() - base_h).max(0.0);
                    let sigma_t: f32 = base_d * ext_scale * (-falloff * rel_h).exp();
                    if sigma_t > VOLUMETRIC_MIN_EXTINCTION {
                        let step_t: f32 = beer_lambert_transmittance(sigma_t * ds);
                        let vis: f32 = shadow_visibility(sample_pos).clamp(0.0, 1.0);
                        let powder: f32 = beer_powder_transmittance(sigma_t * 12.0, powder_k);
                        let s_tot: Vec3 = safe_sun
                            .scale(vis * phase * powder)
                            .add(ambient)
                            .mul(albedo.scale(sigma_t));
                        let s_int: Vec3 = s_tot.scale((1.0 - step_t) / sigma_t);
                        accum_rad = accum_rad.add(s_int.scale(accum_t));
                        accum_t = (accum_t * step_t).clamp(0.0, 1.0);
                    }
                    let slot: usize = (iz * ny + iy) * nx + ix;
                    buf[slot] = [
                        accum_rad.get_x(),
                        accum_rad.get_y(),
                        accum_rad.get_z(),
                        accum_t,
                    ];
                    prev_z = next_z;
                }
            }
        }
    }

    /// Trilinearly samples the precomputed frosted volumetric froxel grid at screen UV `(u, v)` and positive `view_depth`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Normalized horizontal screen coordinate in `[0.0, 1.0]`.
    /// - `f32` - Normalized vertical screen coordinate in `[0.0, 1.0]`.
    /// - `f32` - Positive camera-space depth in meters.
    ///
    /// # Returns
    ///
    /// - `VolumetricScatterResult3D` - Trilinearly interpolated volumetric radiance and transmittance.
    #[must_use]
    pub fn sample_froxel(&self, u: f32, v: f32, view_depth: f32) -> VolumetricScatterResult3D {
        let nx: usize = self.get_froxel_nx();
        let ny: usize = self.get_froxel_ny();
        let nz: usize = self.get_froxel_nz();
        let buf: &[[f32; 4]] = self.get_froxel_buffer().as_slice();
        if buf.len() < nx * ny * nz {
            return VolumetricScatterResult3D::new(Vec3::zero(), 1.0);
        }
        let near_p: f32 = self.get_froxel_near().max(0.05);
        let far_p: f32 = self.get_froxel_far().max(near_p + 0.1);
        let z_norm: f32 = if view_depth <= near_p {
            0.0
        } else {
            ((view_depth.min(far_p) / near_p).ln() / (far_p / near_p).ln()).clamp(0.0, 1.0)
        };
        let fx: f32 = (u.clamp(0.0, 1.0) * ((nx - 1) as f32)).clamp(0.0, (nx - 1) as f32);
        let fy: f32 = (v.clamp(0.0, 1.0) * ((ny - 1) as f32)).clamp(0.0, (ny - 1) as f32);
        let fz: f32 = (z_norm * ((nz - 1) as f32)).clamp(0.0, (nz - 1) as f32);
        let x0: usize = fx.floor() as usize;
        let y0: usize = fy.floor() as usize;
        let z0: usize = fz.floor() as usize;
        let x1: usize = (x0 + 1).min(nx - 1);
        let y1: usize = (y0 + 1).min(ny - 1);
        let z1: usize = (z0 + 1).min(nz - 1);
        let tx: f32 = fx - (x0 as f32);
        let ty: f32 = fy - (y0 as f32);
        let tz: f32 = fz - (z0 as f32);
        let mut out: [f32; 4] = [0.0; 4];
        for dz in 0..2usize {
            let wz: f32 = if dz == 0 { 1.0 - tz } else { tz };
            let iz: usize = if dz == 0 { z0 } else { z1 };
            for dy in 0..2usize {
                let wy: f32 = if dy == 0 { 1.0 - ty } else { ty };
                let iy: usize = if dy == 0 { y0 } else { y1 };
                for dx in 0..2usize {
                    let wx: f32 = if dx == 0 { 1.0 - tx } else { tx };
                    let ix: usize = if dx == 0 { x0 } else { x1 };
                    let w: f32 = wx * wy * wz;
                    let sample: [f32; 4] = buf[(iz * ny + iy) * nx + ix];
                    out[0] += sample[0] * w;
                    out[1] += sample[1] * w;
                    out[2] += sample[2] * w;
                    out[3] += sample[3] * w;
                }
            }
        }
        VolumetricScatterResult3D::new(
            Vec3::new(out[0].max(0.0), out[1].max(0.0), out[2].max(0.0)),
            out[3].clamp(0.0, 1.0),
        )
    }

    /// Returns backing froxel buffer capacity and pointer address verifying zero steady-state allocations.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - `(capacity, ptr_address)` of the volumetric froxel buffer.
    #[must_use]
    pub fn froxel_buffer_metrics(&self) -> (usize, usize) {
        (
            self.get_froxel_buffer().capacity(),
            RawAddr::from_ptr(self.get_froxel_buffer().as_ptr()).as_usize(),
        )
    }
}
