use super::*;

/// Spline interpolation helpers on `BodyStation` for continuous smooth longitudinal bodywork lofting.
impl BodyStation {
    /// Constructs a `BodyStation` from grouped vertical profile heights, horizontal half-widths, and surface sculpting offsets.
    ///
    /// # Arguments
    ///
    /// - `f32` - Longitudinal coordinate along local `Z`.
    /// - `[f32; 5]` - Elevations `[y_bottom, y_rocker, y_belt, y_deck_edge, y_crown]`.
    /// - `[f32; 4]` - Half-widths `[half_w_bottom, half_w_rocker, half_w_belt, half_w_deck]`.
    /// - `(f32, f32)` - Sculpting parameters `(crown_bulge, side_scoop_depth)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `BodyStation`.
    #[must_use]
    pub(crate) const fn from_profile(
        z: f32,
        heights: [f32; 5],
        widths: [f32; 4],
        sculpt: (f32, f32),
    ) -> Self {
        Self {
            z,
            y_bottom: heights[0],
            y_rocker: heights[1],
            y_belt: heights[2],
            y_deck_edge: heights[3],
            y_crown: heights[4],
            half_w_bottom: widths[0],
            half_w_rocker: widths[1],
            half_w_belt: widths[2],
            half_w_deck: widths[3],
            crown_bulge: sculpt.0,
            side_scoop_depth: sculpt.1,
        }
    }

    /// Evaluates a uniform Catmull-Rom cubic scalar spline through four samples at parameter `t`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Preceding control value `p0`.
    /// - `f32` - Segment start value `p1`.
    /// - `f32` - Segment end value `p2`.
    /// - `f32` - Following control value `p3`.
    /// - `f32` - Local interpolation parameter in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `f32` - Smoothly interpolated scalar value.
    #[must_use]
    pub(crate) fn catmull_rom_scalar(p0: f32, p1: f32, p2: f32, p3: f32, t: f32) -> f32 {
        let t2: f32 = t * t;
        let t3: f32 = t2 * t;
        0.5 * ((2.0 * p1)
            + (-p0 + p2) * t
            + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
            + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t3)
    }

    /// Evaluates a smooth Catmull-Rom interpolated `BodyStation` across four control stations while keeping `z` strictly monotonic.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Preceding control station.
    /// - `&Self` - Segment start station.
    /// - `&Self` - Segment end station.
    /// - `&Self` - Following control station.
    /// - `f32` - Local segment interpolation parameter in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smoothly interpolated `BodyStation` with clamped non-degenerate widths and elevations.
    #[must_use]
    pub(crate) fn sample_catmull_rom(s0: &Self, s1: &Self, s2: &Self, s3: &Self, t: f32) -> Self {
        let z: f32 = s1.get_z() + (s2.get_z() - s1.get_z()) * t;
        let y_bottom: f32 = Self::catmull_rom_scalar(
            s0.get_y_bottom(),
            s1.get_y_bottom(),
            s2.get_y_bottom(),
            s3.get_y_bottom(),
            t,
        )
        .max(0.06);
        let y_rocker: f32 = Self::catmull_rom_scalar(
            s0.get_y_rocker(),
            s1.get_y_rocker(),
            s2.get_y_rocker(),
            s3.get_y_rocker(),
            t,
        )
        .max(y_bottom + 0.02);
        let y_belt: f32 = Self::catmull_rom_scalar(
            s0.get_y_belt(),
            s1.get_y_belt(),
            s2.get_y_belt(),
            s3.get_y_belt(),
            t,
        )
        .max(y_rocker + 0.06);
        let y_deck_edge: f32 = Self::catmull_rom_scalar(
            s0.get_y_deck_edge(),
            s1.get_y_deck_edge(),
            s2.get_y_deck_edge(),
            s3.get_y_deck_edge(),
            t,
        )
        .max(y_belt + 0.02);
        let y_crown: f32 = Self::catmull_rom_scalar(
            s0.get_y_crown(),
            s1.get_y_crown(),
            s2.get_y_crown(),
            s3.get_y_crown(),
            t,
        )
        .max(y_deck_edge - 0.04);
        let half_w_bottom: f32 = Self::catmull_rom_scalar(
            s0.get_half_w_bottom(),
            s1.get_half_w_bottom(),
            s2.get_half_w_bottom(),
            s3.get_half_w_bottom(),
            t,
        )
        .max(0.10);
        let half_w_rocker: f32 = Self::catmull_rom_scalar(
            s0.get_half_w_rocker(),
            s1.get_half_w_rocker(),
            s2.get_half_w_rocker(),
            s3.get_half_w_rocker(),
            t,
        )
        .max(half_w_bottom + 0.04);
        let half_w_belt: f32 = Self::catmull_rom_scalar(
            s0.get_half_w_belt(),
            s1.get_half_w_belt(),
            s2.get_half_w_belt(),
            s3.get_half_w_belt(),
            t,
        )
        .max(half_w_rocker);
        let half_w_deck: f32 = Self::catmull_rom_scalar(
            s0.get_half_w_deck(),
            s1.get_half_w_deck(),
            s2.get_half_w_deck(),
            s3.get_half_w_deck(),
            t,
        )
        .clamp(0.08, half_w_belt - 0.01);
        let crown_bulge: f32 = Self::catmull_rom_scalar(
            s0.get_crown_bulge(),
            s1.get_crown_bulge(),
            s2.get_crown_bulge(),
            s3.get_crown_bulge(),
            t,
        );
        let side_scoop_depth: f32 = Self::catmull_rom_scalar(
            s0.get_side_scoop_depth(),
            s1.get_side_scoop_depth(),
            s2.get_side_scoop_depth(),
            s3.get_side_scoop_depth(),
            t,
        )
        .clamp(0.0, half_w_belt * 0.25);
        Self::from_profile(
            z,
            [y_bottom, y_rocker, y_belt, y_deck_edge, y_crown],
            [half_w_bottom, half_w_rocker, half_w_belt, half_w_deck],
            (crown_bulge, side_scoop_depth),
        )
    }
}

/// Spline interpolation helpers on `CanopyStation` for smooth teardrop and fastback greenhouses.
impl CanopyStation {
    /// Constructs a `CanopyStation` from grouped arch elevations, lateral half-widths, and panel material slots.
    ///
    /// # Arguments
    ///
    /// - `f32` - Longitudinal coordinate along local `Z`.
    /// - `[f32; 3]` - Elevations `[y_base, y_cantrail, y_crown]`.
    /// - `[f32; 2]` - Half-widths `[half_w_base, half_w_cantrail]`.
    /// - `(u16, u16)` - Material slots `(top_slot, side_slot)`.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed `CanopyStation`.
    #[must_use]
    pub(crate) const fn from_profile(
        z: f32,
        heights: [f32; 3],
        widths: [f32; 2],
        slots: (u16, u16),
    ) -> Self {
        Self {
            z,
            y_base: heights[0],
            y_cantrail: heights[1],
            y_crown: heights[2],
            half_w_base: widths[0],
            half_w_cantrail: widths[1],
            top_slot: slots.0,
            side_slot: slots.1,
        }
    }

    /// Evaluates a smooth Catmull-Rom interpolated `CanopyStation` across four control stations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Preceding control station.
    /// - `&Self` - Segment start station.
    /// - `&Self` - Segment end station.
    /// - `&Self` - Following control station.
    /// - `f32` - Local segment interpolation parameter in `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Self` - Smoothly interpolated `CanopyStation`.
    #[must_use]
    pub(crate) fn sample_catmull_rom(s0: &Self, s1: &Self, s2: &Self, s3: &Self, t: f32) -> Self {
        let z: f32 = s1.get_z() + (s2.get_z() - s1.get_z()) * t;
        let y_base: f32 = BodyStation::catmull_rom_scalar(
            s0.get_y_base(),
            s1.get_y_base(),
            s2.get_y_base(),
            s3.get_y_base(),
            t,
        );
        let y_cantrail: f32 = BodyStation::catmull_rom_scalar(
            s0.get_y_cantrail(),
            s1.get_y_cantrail(),
            s2.get_y_cantrail(),
            s3.get_y_cantrail(),
            t,
        )
        .max(y_base + 0.02);
        let y_crown: f32 = BodyStation::catmull_rom_scalar(
            s0.get_y_crown(),
            s1.get_y_crown(),
            s2.get_y_crown(),
            s3.get_y_crown(),
            t,
        )
        .max(y_cantrail);
        let half_w_base: f32 = BodyStation::catmull_rom_scalar(
            s0.get_half_w_base(),
            s1.get_half_w_base(),
            s2.get_half_w_base(),
            s3.get_half_w_base(),
            t,
        )
        .max(0.14);
        let half_w_cantrail: f32 = BodyStation::catmull_rom_scalar(
            s0.get_half_w_cantrail(),
            s1.get_half_w_cantrail(),
            s2.get_half_w_cantrail(),
            s3.get_half_w_cantrail(),
            t,
        )
        .clamp(0.08, half_w_base);
        Self::from_profile(
            z,
            [y_base, y_cantrail, y_crown],
            [half_w_base, half_w_cantrail],
            (s1.get_top_slot(), s1.get_side_slot()),
        )
    }
}

/// Sculpted automotive surfacing, wheel-arch carving, tubular aero parts, and multi-spoke wheel builders on `VehicleMeshBuilder`.
impl VehicleMeshBuilder {
    /// Creates a pre-allocated `VehicleMeshBuilder` sized for a sculpted vehicle mesh.
    ///
    /// # Arguments
    ///
    /// - `usize` - Initial vertex capacity.
    /// - `usize` - Initial triangle capacity.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty pre-allocated mesh builder.
    #[must_use]
    pub(crate) fn with_capacity(vert_cap: usize, tri_cap: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(vert_cap),
            indices: Vec::with_capacity(tri_cap),
            tri_materials: Vec::with_capacity(tri_cap),
        }
    }

    /// Creates a `Vertex3D` with finite clamped `[0.0, 1.0]` UV coordinates and UV flag bit set.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Vertex local-space position.
    /// - `Vec3` - Vertex local-space unit normal.
    /// - `[f32; 2]` - Primary UV coordinate clamped into `[0.0, 1.0]`.
    ///
    /// # Returns
    ///
    /// - `Vertex3D` - Populated 64-byte vertex.
    #[must_use]
    fn make_vertex(position: Vec3, normal: Vec3, uv0: [f32; 2]) -> Vertex3D {
        let clamped_uv: [f32; 2] = [uv0[0].clamp(0.0, 1.0), uv0[1].clamp(0.0, 1.0)];
        let unit_n: Vec3 = if normal.length_sq() > VEHICLE_DEGENERATE_EPS_SQ {
            normal.normalize()
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        Vertex3D::from_full(
            position,
            unit_n,
            [1.0, 0.0, 0.0, 1.0],
            clamped_uv,
            [0.0, 0.0],
            [255, 255, 255, 255],
            1,
        )
    }

    /// Appends a non-degenerate triangle if its cross-product area exceeds the epsilon floor.
    ///
    /// # Arguments
    ///
    /// - `[u32; 3]` - Vertex indices `[i0, i1, i2]` in CCW outward order.
    /// - `u16` - Sub-material slot index.
    fn push_checked_tri(&mut self, tri: [u32; 3], slot: u16) {
        if tri[0] == tri[1] || tri[1] == tri[2] {
            return;
        }
        if tri[2] == tri[0] {
            return;
        }
        let verts: &[Vertex3D] = self.get_vertices().as_slice();
        let p0: Vec3 = verts[tri[0] as usize].get_position();
        let p1: Vec3 = verts[tri[1] as usize].get_position();
        let p2: Vec3 = verts[tri[2] as usize].get_position();
        let cross: Vec3 = p1.sub(p0).cross(p2.sub(p0));
        if cross.length_sq() <= VEHICLE_DEGENERATE_EPS_SQ {
            return;
        }
        self.get_mut_indices().push(tri);
        self.get_mut_tri_materials().push(slot);
    }

    /// Recomputes area-weighted smooth per-vertex normals over a newly appended smooth-group vertex and triangle slice, optionally stitching periodic seam columns.
    ///
    /// # Arguments
    ///
    /// - `usize` - Starting vertex index of the smooth group.
    /// - `usize` - Starting triangle index of the smooth group.
    /// - `Option<(usize, usize)>` - Optional `(row_count, row_stride)` to stitch column `0` and column `row_stride - 1` seamlessly.
    fn recompute_smooth_group(
        &mut self,
        vert_start: usize,
        tri_start: usize,
        periodic_seam: Option<(usize, usize)>,
    ) {
        let vert_end: usize = self.get_vertices().len();
        if vert_end <= vert_start {
            return;
        }
        let local_count: usize = vert_end - vert_start;
        let mut accum: Vec<Vec3> = vec![Vec3::zero(); local_count];
        let verts: &[Vertex3D] = self.get_vertices().as_slice();
        let tris: &[[u32; 3]] = self.get_indices().as_slice();
        for tri in tris.iter().skip(tri_start) {
            let (i0, i1, i2): (usize, usize, usize) =
                (tri[0] as usize, tri[1] as usize, tri[2] as usize);
            if i0.min(i1).min(i2) < vert_start {
                continue;
            }
            if i0.max(i1).max(i2) >= vert_end {
                continue;
            }
            let p0: Vec3 = verts[i0].get_position();
            let p1: Vec3 = verts[i1].get_position();
            let p2: Vec3 = verts[i2].get_position();
            let area_n: Vec3 = p1.sub(p0).cross(p2.sub(p0));
            if area_n.length_sq() > VEHICLE_DEGENERATE_EPS_SQ {
                accum[i0 - vert_start] = accum[i0 - vert_start].add(area_n);
                accum[i1 - vert_start] = accum[i1 - vert_start].add(area_n);
                accum[i2 - vert_start] = accum[i2 - vert_start].add(area_n);
            }
        }
        if let Some((rows, stride)) = periodic_seam
            && stride >= 2
        {
            for row in 0..rows {
                let a_idx: usize = row * stride;
                let b_idx: usize = a_idx + stride - 1;
                if b_idx < local_count {
                    let merged: Vec3 = accum[a_idx].add(accum[b_idx]);
                    accum[a_idx] = merged;
                    accum[b_idx] = merged;
                }
            }
        }
        let mut_verts: &mut [Vertex3D] = self.get_mut_vertices().as_mut_slice();
        for (offset, sum_n) in accum.into_iter().enumerate() {
            if sum_n.length_sq() > VEHICLE_DEGENERATE_EPS_SQ {
                mut_verts[vert_start + offset].set_normal(sum_n.normalize());
            }
        }
    }

    /// Appends a smooth open surface patch over a rectangular 3D grid with outward CCW winding `[v00, v01, v11]` + `[v00, v11, v10]` and smooth averaged vertex normals.
    ///
    /// # Arguments
    ///
    /// - `&[Vec<Vec3>]` - Ordered grid rows (`rows >= 2`, uniform column count `cols >= 2`).
    /// - `u16` - Sub-material slot index for all triangles in this smooth surface.
    pub(crate) fn push_smooth_grid(&mut self, grid: &[Vec<Vec3>], slot: u16) {
        let rows: usize = grid.len();
        if rows < 2 {
            return;
        }
        let cols: usize = grid[0].len();
        if cols < 2 {
            return;
        }
        let vert_start: usize = self.get_vertices().len();
        let tri_start: usize = self.get_indices().len();
        let row_denom: f32 = (rows - 1) as f32;
        let col_denom: f32 = (cols - 1) as f32;
        for (r_idx, row) in grid.iter().enumerate() {
            let v_uv: f32 = (r_idx as f32) / row_denom;
            for (c_idx, &pt) in row.iter().enumerate() {
                let u_uv: f32 = (c_idx as f32) / col_denom;
                self.get_mut_vertices().push(Self::make_vertex(
                    pt,
                    Vec3::new(0.0, 1.0, 0.0),
                    [u_uv, v_uv],
                ));
            }
        }
        for r_idx in 0..(rows - 1) {
            let row0: u32 = (vert_start + r_idx * cols) as u32;
            let row1: u32 = (vert_start + (r_idx + 1) * cols) as u32;
            for c_idx in 0..(cols - 1) {
                let cu: u32 = c_idx as u32;
                let v00: u32 = row0 + cu;
                let v10: u32 = row0 + cu + 1;
                let v01: u32 = row1 + cu;
                let v11: u32 = row1 + cu + 1;
                self.push_checked_tri([v00, v01, v11], slot);
                self.push_checked_tri([v00, v11, v10], slot);
            }
        }
        self.recompute_smooth_group(vert_start, tri_start, None);
    }

    /// Appends a smooth row-major lofted surface from a flat contiguous `rows * cols` grid buffer without nested per-row allocations.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Flat row-major point buffer of length `>= rows * cols`.
    /// - `usize` - Number of longitudinal rows (`>= 2`).
    /// - `usize` - Number of cross-section columns (`>= 2`).
    /// - `u16` - Sub-material slot index.
    pub(crate) fn push_smooth_flat_grid(
        &mut self,
        points: &[Vec3],
        rows: usize,
        cols: usize,
        slot: u16,
    ) {
        let too_small: bool = rows < 2 || cols < 2;
        if too_small || points.len() < rows.saturating_mul(cols) {
            return;
        }
        let vert_start: usize = self.get_vertices().len();
        let tri_start: usize = self.get_indices().len();
        let row_denom: f32 = (rows - 1) as f32;
        let col_denom: f32 = (cols - 1) as f32;
        self.get_mut_vertices().reserve(rows * cols);
        self.get_mut_indices().reserve((rows - 1) * (cols - 1) * 2);
        for r_idx in 0..rows {
            let v_uv: f32 = (r_idx as f32) / row_denom;
            let row_slice: &[Vec3] = &points[(r_idx * cols)..((r_idx + 1) * cols)];
            for (c_idx, &pt) in row_slice.iter().enumerate() {
                let u_uv: f32 = (c_idx as f32) / col_denom;
                self.get_mut_vertices().push(Self::make_vertex(
                    pt,
                    Vec3::new(0.0, 1.0, 0.0),
                    [u_uv, v_uv],
                ));
            }
        }
        for r_idx in 0..(rows - 1) {
            let row0: u32 = (vert_start + r_idx * cols) as u32;
            let row1: u32 = (vert_start + (r_idx + 1) * cols) as u32;
            for c_idx in 0..(cols - 1) {
                let cu: u32 = c_idx as u32;
                let v00: u32 = row0 + cu;
                let v10: u32 = row0 + cu + 1;
                let v01: u32 = row1 + cu;
                let v11: u32 = row1 + cu + 1;
                self.push_checked_tri([v00, v01, v11], slot);
                self.push_checked_tri([v00, v11, v10], slot);
            }
        }
        self.recompute_smooth_group(vert_start, tri_start, None);
    }

    /// Appends a smooth closed cross-section cap fan centered at `center_pt` oriented along `outward_dir`.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Ordered closed perimeter ring points.
    /// - `Vec3` - Cap center point (can be offset along `outward_dir` for domed nose/tail curvature).
    /// - `Vec3` - Expected outward normal direction for winding verification.
    /// - `u16` - Sub-material slot index.
    pub(crate) fn push_domed_cap(
        &mut self,
        ring: &[Vec3],
        center_pt: Vec3,
        outward_dir: Vec3,
        slot: u16,
    ) {
        let count: usize = ring.len();
        if count < 3 {
            return;
        }
        let unit_out: Vec3 = if outward_dir.length_sq() > VEHICLE_DEGENERATE_EPS_SQ {
            outward_dir.normalize()
        } else {
            Vec3::new(0.0, 0.0, 1.0)
        };
        let vert_start: usize = self.get_vertices().len();
        let tri_start: usize = self.get_indices().len();
        self.get_mut_vertices()
            .push(Self::make_vertex(center_pt, unit_out, [0.5, 0.5]));
        for (idx, &pt) in ring.iter().enumerate() {
            let a: f32 = ((idx as f32) / (count as f32)) * TAU;
            let uv: [f32; 2] = [0.5 + 0.45 * a.cos(), 0.5 + 0.45 * a.sin()];
            self.get_mut_vertices()
                .push(Self::make_vertex(pt, unit_out, uv));
        }
        let center_idx: u32 = vert_start as u32;
        for idx in 0..count {
            let next_idx: usize = (idx + 1) % count;
            let pa: Vec3 = ring[idx];
            let pb: Vec3 = ring[next_idx];
            let raw_n: Vec3 = pa.sub(center_pt).cross(pb.sub(center_pt));
            let va: u32 = (vert_start + 1 + idx) as u32;
            let vb: u32 = (vert_start + 1 + next_idx) as u32;
            if raw_n.dot(unit_out) >= 0.0 {
                self.push_checked_tri([center_idx, va, vb], slot);
            } else {
                self.push_checked_tri([center_idx, vb, va], slot);
            }
        }
        self.recompute_smooth_group(vert_start, tri_start, None);
    }

    /// Evaluates the wheel-arch cutout lift, inward wheel-well pocket depth, and upper fender swell at longitudinal position `z`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Longitudinal station coordinate `z`.
    /// - `WheelArchSpec` - Front axle wheel arch specification.
    /// - `WheelArchSpec` - Rear axle wheel arch specification.
    ///
    /// # Returns
    ///
    /// - `(f32, f32, f32)` - Tuple `(arch_cutout_y, arch_well_inset, fender_flare_swell)`.
    #[must_use]
    fn evaluate_wheel_arch_influence(
        z: f32,
        front: WheelArchSpec,
        rear: WheelArchSpec,
    ) -> (f32, f32, f32) {
        let mut best_cutout_y: f32 = 0.0;
        let mut best_inset: f32 = 0.0;
        let mut best_swell: f32 = 0.0;
        for arch in [front, rear] {
            let r_arch: f32 = arch.get_tire_radius() + arch.get_arch_clearance() + 0.045;
            let dz: f32 = (z - arch.get_center_z()).abs();
            if dz < r_arch {
                let ratio: f32 = (dz / r_arch).clamp(0.0, 1.0);
                let circle_u: f32 = (1.0 - ratio * ratio).max(0.0).sqrt();
                let cutout_y: f32 = arch.get_tire_radius() + r_arch * circle_u;
                let inset: f32 = arch.get_tire_width() * 0.95 * circle_u.powf(0.35);
                if cutout_y > best_cutout_y {
                    best_cutout_y = cutout_y;
                }
                if inset > best_inset {
                    best_inset = inset;
                }
            }
            let r_flare: f32 = r_arch * 1.35;
            if dz < r_flare {
                let f_ratio: f32 = (dz / r_flare).clamp(0.0, 1.0);
                let flare_u: f32 = 0.5 * (1.0 + (f_ratio * PI).cos());
                let swell: f32 = arch.get_arch_flare_width() * flare_u;
                if swell > best_swell {
                    best_swell = swell;
                }
            }
        }
        (best_cutout_y, best_inset, best_swell)
    }

    /// Generates the smooth sculpted upper/side painted bodywork row and mating underbody row for a single longitudinal `BodyStation`.
    ///
    /// # Arguments
    ///
    /// - `&BodyStation` - Interpolated longitudinal body station.
    /// - `WheelArchSpec` - Front axle wheel arch specification.
    /// - `WheelArchSpec` - Rear axle wheel arch specification.
    /// - `bool` - When `true`, generates high-detail 15-point upper/side wrap; otherwise compact 11-point wrap for NPCs.
    ///
    /// # Returns
    ///
    /// - `(Vec<Vec3>, Vec<Vec3>)` - `(upper_side_row_left_to_right, underbody_row_right_to_left)`.
    #[must_use]
    fn sample_body_station_rings(
        station: &BodyStation,
        front: WheelArchSpec,
        rear: WheelArchSpec,
        high_detail: bool,
    ) -> (Vec<Vec3>, Vec<Vec3>) {
        let z: f32 = station.get_z();
        let (arch_y, arch_inset, arch_swell): (f32, f32, f32) =
            Self::evaluate_wheel_arch_influence(z, front, rear);
        let y_bot: f32 = station.get_y_bottom();
        let y_rocker_base: f32 = station.get_y_rocker();
        let y_belt: f32 = station.get_y_belt() + arch_swell * 0.24;
        let y_deck: f32 = station.get_y_deck_edge() + arch_swell * 0.16;
        let y_crown: f32 = station.get_y_crown();
        let bulge: f32 = station.get_crown_bulge();
        let scoop: f32 = station.get_side_scoop_depth();
        let hw_bot: f32 = (station.get_half_w_bottom() - arch_inset * 0.85).max(0.14);
        let hw_rocker: f32 = (station.get_half_w_rocker() - arch_inset * 1.05).max(hw_bot + 0.03);
        let hw_belt: f32 = station.get_half_w_belt() + arch_swell;
        let hw_deck: f32 = station.get_half_w_deck() + arch_swell * 0.65;
        let rocker_y: f32 = y_rocker_base.max(arch_y.min(y_belt - 0.025));
        let lower_flank_y: f32 =
            (rocker_y + (y_belt - rocker_y) * 0.48).max(arch_y.min(y_belt - 0.012));
        let lower_flank_x: f32 = if arch_inset > 0.01 {
            (hw_rocker + (hw_belt - hw_rocker) * 0.25).min(hw_belt - arch_inset * 0.85)
        } else {
            (hw_rocker + (hw_belt - hw_rocker) * 0.72) - scoop * 0.35
        };
        let mid_flank_y: f32 = rocker_y + (y_belt - rocker_y) * 0.74;
        let mid_flank_x: f32 = (hw_belt * 0.99 - scoop).max(hw_bot + 0.08);
        let shoulder_x: f32 = hw_deck + (hw_belt - hw_deck) * 0.62;
        let shoulder_y: f32 = y_belt + (y_deck - y_belt) * 0.56;
        let crest_x: f32 = hw_deck * 0.86;
        let crest_y: f32 = y_deck + 0.012;
        let mid_hood_x: f32 = hw_deck * 0.44;
        let mid_hood_y: f32 = y_crown + (y_deck - y_crown) * 0.24 + bulge * 0.38;
        let top_center_y: f32 = y_crown + bulge;
        let right_profile: Vec<(f32, f32)> = if high_detail {
            vec![
                (0.0, top_center_y),
                (mid_hood_x, mid_hood_y),
                (crest_x, crest_y),
                (shoulder_x, shoulder_y),
                (hw_belt, y_belt),
                (mid_flank_x, mid_flank_y),
                (lower_flank_x, lower_flank_y),
                (hw_rocker, rocker_y),
            ]
        } else {
            vec![
                (0.0, top_center_y),
                (crest_x, crest_y),
                (shoulder_x, shoulder_y),
                (hw_belt, y_belt),
                (lower_flank_x, lower_flank_y),
                (hw_rocker, rocker_y),
            ]
        };
        let half_len: usize = right_profile.len();
        let mut upper_row: Vec<Vec3> = Vec::with_capacity(half_len * 2 - 1);
        for rev_idx in (1..half_len).rev() {
            let (px, py): (f32, f32) = right_profile[rev_idx];
            upper_row.push(Vec3::new(-px, py, z));
        }
        for &(px, py) in right_profile.iter() {
            upper_row.push(Vec3::new(px, py, z));
        }
        let under_row: Vec<Vec3> = vec![
            Vec3::new(hw_rocker, rocker_y, z),
            Vec3::new(hw_bot, y_bot + 0.018, z),
            Vec3::new(hw_bot * 0.56, y_bot - 0.008, z),
            Vec3::new(hw_bot * 0.24, y_bot + 0.022, z),
            Vec3::new(0.0, y_bot + 0.032, z),
            Vec3::new(-hw_bot * 0.24, y_bot + 0.022, z),
            Vec3::new(-hw_bot * 0.56, y_bot - 0.008, z),
            Vec3::new(-hw_bot, y_bot + 0.018, z),
            Vec3::new(-hw_rocker, rocker_y, z),
        ];
        (upper_row, under_row)
    }

    /// Lofts a complete watertight curved automotive body shell through Catmull-Rom longitudinal stations with carved circular wheel arches and domed front/rear closures.
    ///
    /// # Arguments
    ///
    /// - `&[BodyStation]` - Ordered longitudinal control stations from front nose (`-Z`) to rear tail (`+Z`).
    /// - `usize` - Catmull-Rom subdivisions per station interval.
    /// - `(WheelArchSpec, WheelArchSpec)` - `(front_wheel, rear_wheel)` axle arch specs.
    /// - `(u16, u16, u16)` - `(body_slot, underbody_slot, rear_cap_slot)` sub-material slots.
    /// - `bool` - High-detail perimeter flag (`true` for hero supercars, `false` for NPC fleet).
    pub(crate) fn push_curved_body_shell(
        &mut self,
        controls: &[BodyStation],
        sub_steps: usize,
        wheels: (WheelArchSpec, WheelArchSpec),
        slots: (u16, u16, u16),
        high_detail: bool,
    ) {
        let (front_wheel, rear_wheel): (WheelArchSpec, WheelArchSpec) = wheels;
        let count: usize = controls.len();
        if count < 2 {
            return;
        }
        let steps: usize = sub_steps.max(1);
        let mut sampled: Vec<BodyStation> = Vec::with_capacity((count - 1) * steps + 1);
        for seg_idx in 0..(count - 1) {
            let s0: &BodyStation = &controls[seg_idx.saturating_sub(1)];
            let s1: &BodyStation = &controls[seg_idx];
            let s2: &BodyStation = &controls[seg_idx + 1];
            let s3: &BodyStation = &controls[(seg_idx + 2).min(count - 1)];
            for sub_i in 0..steps {
                let t: f32 = (sub_i as f32) / (steps as f32);
                sampled.push(BodyStation::sample_catmull_rom(s0, s1, s2, s3, t));
            }
        }
        sampled.push(controls[count - 1]);
        let station_count: usize = sampled.len();
        let upper_cols: usize = if high_detail { 15 } else { 11 };
        let under_cols: usize = 9;
        let mut upper_flat: Vec<Vec3> = Vec::with_capacity(station_count * upper_cols);
        let mut under_flat: Vec<Vec3> = Vec::with_capacity(station_count * under_cols);
        for station in sampled.iter() {
            let (u_row, b_row): (Vec<Vec3>, Vec<Vec3>) =
                Self::sample_body_station_rings(station, front_wheel, rear_wheel, high_detail);
            upper_flat.extend_from_slice(u_row.as_slice());
            under_flat.extend_from_slice(b_row.as_slice());
        }
        let (body_slot, under_slot, rear_cap_slot): (u16, u16, u16) = slots;
        self.push_smooth_flat_grid(upper_flat.as_slice(), station_count, upper_cols, body_slot);
        self.push_smooth_flat_grid(under_flat.as_slice(), station_count, under_cols, under_slot);
        let front_ring: Vec<Vec3> =
            Self::join_closed_perimeter(&upper_flat[..upper_cols], &under_flat[..under_cols]);
        let front_center: Vec3 =
            Self::ring_centroid(front_ring.as_slice()).add(Vec3::new(0.0, 0.0, -0.06));
        self.push_domed_cap(
            front_ring.as_slice(),
            front_center,
            Vec3::new(0.0, 0.0, -1.0),
            body_slot,
        );
        let last_u_off: usize = (station_count - 1) * upper_cols;
        let last_b_off: usize = (station_count - 1) * under_cols;
        let rear_ring: Vec<Vec3> = Self::join_closed_perimeter(
            &upper_flat[last_u_off..(last_u_off + upper_cols)],
            &under_flat[last_b_off..(last_b_off + under_cols)],
        );
        let rear_center: Vec3 =
            Self::ring_centroid(rear_ring.as_slice()).add(Vec3::new(0.0, 0.0, 0.03));
        self.push_domed_cap(
            rear_ring.as_slice(),
            rear_center,
            Vec3::new(0.0, 0.0, 1.0),
            rear_cap_slot,
        );
    }

    /// Joins an upper/side open row and an underbody open row into a single closed perimeter loop without duplicate seam corners.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Upper/side row ordered left-rocker -> top -> right-rocker.
    /// - `&[Vec3]` - Underbody row ordered right-rocker -> bottom -> left-rocker.
    ///
    /// # Returns
    ///
    /// - `Vec<Vec3>` - Closed perimeter ring with no duplicate seam vertices.
    #[must_use]
    fn join_closed_perimeter(upper: &[Vec3], under: &[Vec3]) -> Vec<Vec3> {
        let mut ring: Vec<Vec3> = Vec::with_capacity(upper.len() + under.len());
        ring.extend_from_slice(upper);
        if under.len() > 2 {
            ring.extend_from_slice(&under[1..(under.len() - 1)]);
        }
        ring
    }

    /// Computes the arithmetic centroid of a 3D ring.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Ring vertex positions.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Centroid position.
    #[must_use]
    fn ring_centroid(ring: &[Vec3]) -> Vec3 {
        if ring.is_empty() {
            return Vec3::zero();
        }
        let mut sum: Vec3 = Vec3::zero();
        for &pt in ring.iter() {
            sum = sum.add(pt);
        }
        sum.scale(1.0 / (ring.len() as f32))
    }

    /// Lofts a smooth curved wrap-around glass greenhouse and domed roof canopy with clean material crease splits between glass and painted roof/pillar panels.
    ///
    /// # Arguments
    ///
    /// - `&[CanopyStation]` - Ordered longitudinal canopy control stations from windshield cowl to rear deck.
    /// - `usize` - Catmull-Rom subdivisions per station interval.
    /// - `u16` - Under-canopy closure slot tucked cleanly inside the body shell.
    pub(crate) fn push_curved_canopy(
        &mut self,
        controls: &[CanopyStation],
        sub_steps: usize,
        closure_slot: u16,
    ) {
        let count: usize = controls.len();
        if count < 2 {
            return;
        }
        let steps: usize = sub_steps.max(1);
        let mut sampled: Vec<CanopyStation> = Vec::with_capacity((count - 1) * steps + 1);
        for seg_idx in 0..(count - 1) {
            let s0: &CanopyStation = &controls[seg_idx.saturating_sub(1)];
            let s1: &CanopyStation = &controls[seg_idx];
            let s2: &CanopyStation = &controls[seg_idx + 1];
            let s3: &CanopyStation = &controls[(seg_idx + 2).min(count - 1)];
            for sub_i in 0..steps {
                let t: f32 = (sub_i as f32) / (steps as f32);
                sampled.push(CanopyStation::sample_catmull_rom(s0, s1, s2, s3, t));
            }
        }
        sampled.push(controls[count - 1]);
        let mut seg_start: usize = 0;
        while seg_start + 1 < sampled.len() {
            let cur_top: u16 = sampled[seg_start].get_top_slot();
            let cur_side: u16 = sampled[seg_start].get_side_slot();
            let mut seg_end: usize = seg_start + 1;
            while seg_end + 1 < sampled.len()
                && sampled[seg_end].get_top_slot() == cur_top
                && sampled[seg_end].get_side_slot() == cur_side
            {
                seg_end += 1;
            }
            let slice: &[CanopyStation] = &sampled[seg_start..=seg_end];
            let slice_len: usize = slice.len();
            if cur_top == cur_side {
                let mut full_flat: Vec<Vec3> = Vec::with_capacity(slice_len * 9);
                for st in slice.iter() {
                    let arch: [Vec3; 9] = Self::sample_canopy_full_arch_arr(st);
                    full_flat.extend_from_slice(&arch);
                }
                self.push_smooth_flat_grid(full_flat.as_slice(), slice_len, 9, cur_top);
            } else {
                let mut left_flat: Vec<Vec3> = Vec::with_capacity(slice_len * 3);
                let mut roof_flat: Vec<Vec3> = Vec::with_capacity(slice_len * 5);
                let mut right_flat: Vec<Vec3> = Vec::with_capacity(slice_len * 3);
                for st in slice.iter() {
                    let arch: [Vec3; 9] = Self::sample_canopy_full_arch_arr(st);
                    left_flat.extend_from_slice(&arch[0..3]);
                    roof_flat.extend_from_slice(&arch[2..7]);
                    right_flat.extend_from_slice(&arch[6..9]);
                }
                self.push_smooth_flat_grid(left_flat.as_slice(), slice_len, 3, cur_side);
                self.push_smooth_flat_grid(roof_flat.as_slice(), slice_len, 5, cur_top);
                self.push_smooth_flat_grid(right_flat.as_slice(), slice_len, 3, cur_side);
            }
            seg_start = seg_end;
        }
        let canopy_rows: usize = sampled.len();
        let mut floor_flat: Vec<Vec3> = Vec::with_capacity(canopy_rows * 3);
        let mut left_collar: Vec<Vec3> = Vec::with_capacity(canopy_rows * 2);
        let mut right_collar: Vec<Vec3> = Vec::with_capacity(canopy_rows * 2);
        for st in sampled.iter() {
            let z: f32 = st.get_z();
            let yb: f32 = st.get_y_base();
            let hwb: f32 = st.get_half_w_base();
            let skirt_y: f32 = yb - 0.045;
            floor_flat.push(Vec3::new(hwb, skirt_y, z));
            floor_flat.push(Vec3::new(0.0, skirt_y - 0.02, z));
            floor_flat.push(Vec3::new(-hwb, skirt_y, z));
            left_collar.push(Vec3::new(-hwb, skirt_y, z));
            left_collar.push(Vec3::new(-hwb, yb, z));
            right_collar.push(Vec3::new(hwb, yb, z));
            right_collar.push(Vec3::new(hwb, skirt_y, z));
        }
        self.push_smooth_flat_grid(left_collar.as_slice(), canopy_rows, 2, closure_slot);
        self.push_smooth_flat_grid(right_collar.as_slice(), canopy_rows, 2, closure_slot);
        self.push_smooth_flat_grid(floor_flat.as_slice(), canopy_rows, 3, closure_slot);
        let front_arch: [Vec3; 9] = Self::sample_canopy_full_arch_arr(&sampled[0]);
        let front_closed: [Vec3; 11] = [
            front_arch[0],
            front_arch[1],
            front_arch[2],
            front_arch[3],
            front_arch[4],
            front_arch[5],
            front_arch[6],
            front_arch[7],
            front_arch[8],
            Vec3::new(
                sampled[0].get_half_w_base(),
                sampled[0].get_y_base() - 0.045,
                sampled[0].get_z(),
            ),
            Vec3::new(
                -sampled[0].get_half_w_base(),
                sampled[0].get_y_base() - 0.045,
                sampled[0].get_z(),
            ),
        ];
        let front_center: Vec3 = Self::ring_centroid(&front_closed);
        self.push_domed_cap(
            &front_closed,
            front_center,
            Vec3::new(0.0, 0.0, -1.0),
            sampled[0].get_top_slot(),
        );
        let last_st: &CanopyStation = &sampled[sampled.len() - 1];
        let rear_arch: [Vec3; 9] = Self::sample_canopy_full_arch_arr(last_st);
        let rear_closed: [Vec3; 11] = [
            rear_arch[0],
            rear_arch[1],
            rear_arch[2],
            rear_arch[3],
            rear_arch[4],
            rear_arch[5],
            rear_arch[6],
            rear_arch[7],
            rear_arch[8],
            Vec3::new(
                last_st.get_half_w_base(),
                last_st.get_y_base() - 0.045,
                last_st.get_z(),
            ),
            Vec3::new(
                -last_st.get_half_w_base(),
                last_st.get_y_base() - 0.045,
                last_st.get_z(),
            ),
        ];
        let rear_center: Vec3 = Self::ring_centroid(&rear_closed);
        self.push_domed_cap(
            &rear_closed,
            rear_center,
            Vec3::new(0.0, 0.0, 1.0),
            last_st.get_top_slot(),
        );
    }

    /// Samples a stack-allocated 9-point left-to-right arched canopy cross-section for a single `CanopyStation`.
    ///
    /// # Arguments
    ///
    /// - `&CanopyStation` - Interpolated canopy station.
    ///
    /// # Returns
    ///
    /// - `[Vec3; 9]` - Ordered 9-point cross-section from left base over roof crown to right base.
    #[must_use]
    fn sample_canopy_full_arch_arr(st: &CanopyStation) -> [Vec3; 9] {
        let z: f32 = st.get_z();
        let yb: f32 = st.get_y_base();
        let yc: f32 = st.get_y_cantrail();
        let yt: f32 = st.get_y_crown();
        let hwb: f32 = st.get_half_w_base();
        let hwc: f32 = st.get_half_w_cantrail();
        let mid_w: f32 = hwc + (hwb - hwc) * 0.54;
        let mid_y: f32 = yb + (yc - yb) * 0.56;
        let roof_mid_w: f32 = hwc * 0.52;
        let roof_mid_y: f32 = yc + (yt - yc) * 0.78;
        [
            Vec3::new(-hwb, yb, z),
            Vec3::new(-mid_w, mid_y, z),
            Vec3::new(-hwc, yc, z),
            Vec3::new(-roof_mid_w, roof_mid_y, z),
            Vec3::new(0.0, yt, z),
            Vec3::new(roof_mid_w, roof_mid_y, z),
            Vec3::new(hwc, yc, z),
            Vec3::new(mid_w, mid_y, z),
            Vec3::new(hwb, yb, z),
        ]
    }

    /// Sweeps a smooth elliptical or polygonal curved tube along a 3D spine with twist-free parallel-transport Bishop frames and smooth outward normals.
    ///
    /// # Arguments
    ///
    /// - `&[Vec3]` - Ordered 3D centerline spine points (`len >= 2`).
    /// - `&[(f32, f32)]` - Per-station cross-section semi-axes `(radius_u, radius_v)` matching `spine.len()`.
    /// - `Vec3` - Initial up hint vector defining the `V` cross-section axis.
    /// - `usize` - Number of radial cross-section sides (`>= 4`).
    /// - `u16` - Sub-material slot index.
    /// - `bool` - When `true`, closes both tube ends with outward-wound caps.
    pub(crate) fn push_curved_tube(
        &mut self,
        spine: &[Vec3],
        radii: &[(f32, f32)],
        up_hint: Vec3,
        sides: usize,
        slot: u16,
        cap_ends: bool,
    ) {
        let count: usize = spine.len();
        if count < 2 || radii.len() != count || sides < 4 {
            return;
        }
        let mut tangents: Vec<Vec3> = Vec::with_capacity(count);
        for idx in 0..count {
            let raw_t: Vec3 = if idx == 0 {
                spine[1].sub(spine[0])
            } else if idx + 1 == count {
                spine[count - 1].sub(spine[count - 2])
            } else {
                spine[idx + 1].sub(spine[idx - 1])
            };
            let unit_t: Vec3 = if raw_t.length_sq() > VEHICLE_DEGENERATE_EPS_SQ {
                raw_t.normalize()
            } else {
                Vec3::new(0.0, 0.0, 1.0)
            };
            tangents.push(unit_t);
        }
        let init_t: Vec3 = tangents[0];
        let hint_proj: Vec3 = up_hint.sub(init_t.scale(init_t.dot(up_hint)));
        let mut cur_v: Vec3 = if hint_proj.length_sq() > 1.0e-6 {
            hint_proj.normalize()
        } else {
            let alt: Vec3 = if init_t.get_y().abs() < 0.9 {
                Vec3::new(0.0, 1.0, 0.0)
            } else {
                Vec3::new(1.0, 0.0, 0.0)
            };
            alt.sub(init_t.scale(init_t.dot(alt))).normalize()
        };
        let mut cur_u: Vec3 = cur_v.cross(init_t).normalize();
        cur_v = init_t.cross(cur_u).normalize();
        let stride: usize = sides + 1;
        let vert_start: usize = self.get_vertices().len();
        let tri_start: usize = self.get_indices().len();
        let mut first_ring: Vec<Vec3> = Vec::with_capacity(sides);
        let mut last_ring: Vec<Vec3> = Vec::with_capacity(sides);
        let row_denom: f32 = (count - 1) as f32;
        for (idx, &center) in spine.iter().enumerate() {
            if idx > 0 {
                let next_t: Vec3 = tangents[idx];
                let proj_v: Vec3 = cur_v.sub(next_t.scale(next_t.dot(cur_v)));
                if proj_v.length_sq() > 1.0e-6 {
                    cur_v = proj_v.normalize();
                    cur_u = cur_v.cross(next_t).normalize();
                    cur_v = next_t.cross(cur_u).normalize();
                }
            }
            let (rx, ry): (f32, f32) = radii[idx];
            let v_uv: f32 = (idx as f32) / row_denom;
            for seg_i in 0..=sides {
                let a: f32 = ((seg_i % sides) as f32) / (sides as f32) * TAU;
                let (sa, ca): (f32, f32) = a.sin_cos();
                let radial: Vec3 = cur_u.scale(rx * ca).add(cur_v.scale(ry * sa));
                let pt: Vec3 = center.add(radial);
                let u_uv: f32 = (seg_i as f32) / (sides as f32);
                self.get_mut_vertices()
                    .push(Self::make_vertex(pt, radial, [u_uv, v_uv]));
                if seg_i < sides {
                    if idx == 0 {
                        first_ring.push(pt);
                    }
                    if idx + 1 == count {
                        last_ring.push(pt);
                    }
                }
            }
        }
        for r_idx in 0..(count - 1) {
            let row0: u32 = (vert_start + r_idx * stride) as u32;
            let row1: u32 = (vert_start + (r_idx + 1) * stride) as u32;
            for s_idx in 0..sides {
                let su: u32 = s_idx as u32;
                let v00: u32 = row0 + su;
                let v10: u32 = row0 + su + 1;
                let v01: u32 = row1 + su;
                let v11: u32 = row1 + su + 1;
                self.push_checked_tri([v00, v10, v11], slot);
                self.push_checked_tri([v00, v11, v01], slot);
            }
        }
        self.recompute_smooth_group(vert_start, tri_start, Some((count, stride)));
        if cap_ends {
            self.push_domed_cap(
                first_ring.as_slice(),
                spine[0],
                tangents[0].scale(-1.0),
                slot,
            );
            self.push_domed_cap(
                last_ring.as_slice(),
                spine[count - 1],
                tangents[count - 1],
                slot,
            );
        }
    }

    /// Appends a smooth curved hollow exhaust pipe shroud (hexagonal or circular) terminating at exact local `tip_pos` with a dark recessed inner bore.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Exact local-space exhaust pipe exit tip center `(x, y, z)`.
    /// - `f32` - Pipe depth extending forward (`-Z`) into the rear fascia.
    /// - `(f32, f32)` - Outer cross-section semi-axes `(rx, ry)`.
    /// - `usize` - Number of radial sides (`6` for Lamborghini hexagonal tips, `10` for Mustang S650 circular tips).
    /// - `(u16, u16)` - `(outer_metal_slot, inner_bore_slot)` sub-material slots.
    pub(crate) fn push_exhaust_pipe_tip(
        &mut self,
        tip_pos: Vec3,
        length: f32,
        outer_radii: (f32, f32),
        sides: usize,
        slots: (u16, u16),
    ) {
        let (rx, ry): (f32, f32) = outer_radii;
        let (metal_slot, bore_slot): (u16, u16) = slots;
        let z_front: f32 = tip_pos.get_z() - length;
        let z_bevel: f32 = tip_pos.get_z() - 0.015;
        let z_tip: f32 = tip_pos.get_z();
        let cx: f32 = tip_pos.get_x();
        let cy: f32 = tip_pos.get_y();
        let spine: [Vec3; 3] = [
            Vec3::new(cx, cy, z_front),
            Vec3::new(cx, cy, z_bevel),
            Vec3::new(cx, cy, z_tip),
        ];
        let radii: [(f32, f32); 3] = [(rx * 0.94, ry * 0.94), (rx, ry), (rx * 0.96, ry * 0.96)];
        self.push_curved_tube(
            &spine,
            &radii,
            Vec3::new(0.0, 1.0, 0.0),
            sides,
            metal_slot,
            true,
        );
        let bore_spine: [Vec3; 2] = [
            Vec3::new(cx, cy, z_tip - 0.045),
            Vec3::new(cx, cy, z_tip + 0.002),
        ];
        let bore_radii: [(f32, f32); 2] = [(rx * 0.72, ry * 0.72), (rx * 0.74, ry * 0.74)];
        self.push_curved_tube(
            &bore_spine,
            &bore_radii,
            Vec3::new(0.0, 1.0, 0.0),
            sides,
            bore_slot,
            true,
        );
    }

    /// Appends a smooth curved aerodynamic fender-flare lip arch and recessed dark inner wheel-well drum liner over one wheel.
    ///
    /// # Arguments
    ///
    /// - `WheelArchSpec` - Axle wheel arch specification.
    /// - `f32` - Side sign (`-1.0` left, `+1.0` right).
    /// - `usize` - Angular segment count along the arch.
    /// - `(u16, u16)` - `(body_slot, liner_slot)` sub-material slots.
    pub(crate) fn push_curved_fender_arch(
        &mut self,
        arch: WheelArchSpec,
        side: f32,
        segs: usize,
        slots: (u16, u16),
    ) {
        let (body_slot, liner_slot): (u16, u16) = slots;
        let r_arch: f32 = arch.get_tire_radius() + arch.get_arch_clearance() + 0.015;
        let outer_x: f32 = side * (arch.get_center_x() + arch.get_tire_width() * 0.48);
        let cy: f32 = arch.get_tire_radius();
        let cz: f32 = arch.get_center_z();
        let mut spine: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut radii: Vec<(f32, f32)> = Vec::with_capacity(segs + 1);
        for idx in 0..=segs {
            let u: f32 = (idx as f32) / (segs as f32);
            let phi: f32 = -1.48 + u * 2.96;
            let (sp, cp): (f32, f32) = phi.sin_cos();
            let taper: f32 = (1.0 - (u * 2.0 - 1.0).powi(4)).max(0.35);
            spine.push(Vec3::new(
                outer_x + side * (0.012 * taper),
                (cy + r_arch * cp).max(0.14),
                cz + r_arch * sp,
            ));
            radii.push((0.036 * taper, 0.042 * taper));
        }
        self.push_curved_tube(
            spine.as_slice(),
            radii.as_slice(),
            Vec3::new(side, 0.0, 0.0),
            6,
            body_slot,
            true,
        );
        let r_liner: f32 = arch.get_tire_radius() + arch.get_arch_clearance() * 0.72;
        let inner_x: f32 = side * (arch.get_center_x() - arch.get_tire_width() * 0.56);
        let outer_liner_x: f32 = side * (arch.get_center_x() + arch.get_tire_width() * 0.36);
        let x_lo: f32 = inner_x.min(outer_liner_x);
        let x_hi: f32 = inner_x.max(outer_liner_x);
        let mut flange_outer: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut flange_inner: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut row_a: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut row_b: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut back_row_a: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut back_row_b: Vec<Vec3> = Vec::with_capacity(segs + 1);
        let mut bulkhead_ring: Vec<Vec3> = Vec::with_capacity(segs + 2);
        let mut bulkhead_back_ring: Vec<Vec3> = Vec::with_capacity(segs + 2);
        let inner_back_x: f32 = inner_x - side * 0.010;
        for idx in 0..=segs {
            let u: f32 = (idx as f32) / (segs as f32);
            let phi: f32 = -1.46 + u * 2.92;
            let (sp, cp): (f32, f32) = phi.sin_cos();
            let fy: f32 = (cy + r_arch * cp).max(0.14);
            let fz: f32 = cz + r_arch * sp;
            let ly: f32 = (cy + r_liner * cp).max(0.14);
            let lz: f32 = cz + r_liner * sp;
            let by: f32 = (cy + (r_liner + 0.012) * cp).max(0.14);
            let bz: f32 = cz + (r_liner + 0.012) * sp;
            flange_outer.push(Vec3::new(outer_x, fy, fz));
            flange_inner.push(Vec3::new(outer_liner_x, ly, lz));
            row_a.push(Vec3::new(x_lo, ly, lz));
            row_b.push(Vec3::new(x_hi, ly, lz));
            back_row_a.push(Vec3::new(x_lo, by, bz));
            back_row_b.push(Vec3::new(x_hi, by, bz));
            bulkhead_ring.push(Vec3::new(inner_x, ly, lz));
            bulkhead_back_ring.push(Vec3::new(inner_back_x, ly, lz));
        }
        bulkhead_ring.push(Vec3::new(inner_x, 0.14, cz));
        bulkhead_back_ring.push(Vec3::new(inner_back_x, 0.14, cz));
        let flange_grid: [Vec<Vec3>; 2] = if side > 0.0 {
            [flange_outer.clone(), flange_inner.clone()]
        } else {
            [flange_inner.clone(), flange_outer.clone()]
        };
        let flange_back_grid: [Vec<Vec3>; 2] = if side > 0.0 {
            [flange_inner, flange_outer]
        } else {
            [flange_outer, flange_inner]
        };
        self.push_smooth_grid(&flange_grid, body_slot);
        self.push_smooth_grid(&flange_back_grid, liner_slot);
        let liner_grid: [Vec<Vec3>; 2] = [row_a, row_b];
        let liner_back_grid: [Vec<Vec3>; 2] = [back_row_b, back_row_a];
        self.push_smooth_grid(&liner_grid, liner_slot);
        self.push_smooth_grid(&liner_back_grid, liner_slot);
        let bulkhead_center: Vec3 = Vec3::new(inner_x, cy.max(0.16), cz);
        self.push_domed_cap(
            bulkhead_ring.as_slice(),
            bulkhead_center,
            Vec3::new(side, 0.0, 0.0),
            liner_slot,
        );
        let bulkhead_back_center: Vec3 = Vec3::new(inner_back_x, cy.max(0.16), cz);
        self.push_domed_cap(
            bulkhead_back_ring.as_slice(),
            bulkhead_back_center,
            Vec3::new(-side, 0.0, 0.0),
            liner_slot,
        );
    }

    /// Appends a complete smooth-shaded multi-part wheel assembly with rounded toroidal-profile rubber tire, deep-dish concave alloy barrel, drilled steel brake rotor, curved 6-piston brake caliper, and sculpted 3D spokes.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Wheel hub center `(cx, tire_radius, cz)`.
    /// - `(f32, f32, f32)` - `(tire_radius, rim_radius, tire_width)`.
    /// - `usize` - Circumferential angular segments (`16` for hero supercars, `12` for NPC fleet).
    /// - `(u16, u16, u16, u16)` - `(tire_slot, rim_slot, rotor_slot, caliper_slot)` sub-material slots.
    /// - `WheelSpokePattern` - Forged alloy spoke geometry pattern.
    pub(crate) fn push_sculpted_wheel(
        &mut self,
        center: Vec3,
        dims: (f32, f32, f32),
        segs: usize,
        slots: (u16, u16, u16, u16),
        pattern: WheelSpokePattern,
    ) {
        let (tire_r, rim_r, tire_w): (f32, f32, f32) = dims;
        let (tire_slot, rim_slot, rotor_slot, caliper_slot): (u16, u16, u16, u16) = slots;
        let cx: f32 = center.get_x();
        let cy: f32 = center.get_y();
        let cz: f32 = center.get_z();
        let half_w: f32 = tire_w * 0.5;
        let outer_sign: f32 = if cx >= 0.0 { 1.0 } else { -1.0 };
        let sidewall_r: f32 = rim_r + (tire_r - rim_r) * 0.62;
        let bulge: f32 = tire_w * 0.055;
        let is_npc_wheel: bool = matches!(pattern, WheelSpokePattern::ModernMultiSpoke);
        if is_npc_wheel {
            let npc_tire_profile: [(f32, f32); 4] = [
                (-half_w * 0.94, rim_r),
                (-half_w * 0.56, tire_r),
                (half_w * 0.56, tire_r),
                (half_w * 0.94, rim_r),
            ];
            self.push_x_revolved_strip(center, &npc_tire_profile, segs, tire_slot);
        } else {
            let tire_profile: [(f32, f32); 5] = [
                (-half_w * 0.94, rim_r),
                (-half_w - bulge, sidewall_r),
                (0.0, tire_r),
                (half_w + bulge, sidewall_r),
                (half_w * 0.94, rim_r),
            ];
            self.push_x_revolved_strip(center, &tire_profile, segs, tire_slot);
        }
        let dish_depth: f32 = (tire_w * 0.24).clamp(0.045, 0.095);
        let outer_x: f32 = outer_sign * half_w * 0.94;
        let dish_x: f32 = outer_sign * (half_w * 0.94 - dish_depth);
        let inner_x: f32 = -outer_sign * half_w * 0.92;
        let rim_profile: [(f32, f32); 3] = if outer_sign > 0.0 {
            [
                (outer_x, rim_r),
                (dish_x, rim_r * 0.86),
                (dish_x, rim_r * 0.24),
            ]
        } else {
            [
                (dish_x, rim_r * 0.24),
                (dish_x, rim_r * 0.86),
                (outer_x, rim_r),
            ]
        };
        self.push_x_revolved_strip(center, &rim_profile, segs, rim_slot);
        if !is_npc_wheel {
            let rotor_x: f32 = cx + outer_sign * (half_w * 0.94 - dish_depth * 0.74);
            let rotor_r: f32 = rim_r * 0.78;
            let mut rotor_ring: Vec<Vec3> = Vec::with_capacity(segs);
            for idx in 0..segs {
                let a: f32 = ((idx as f32) / (segs as f32)) * TAU;
                let (sa, ca): (f32, f32) = a.sin_cos();
                rotor_ring.push(Vec3::new(rotor_x, cy + rotor_r * ca, cz + rotor_r * sa));
            }
            self.push_domed_cap(
                rotor_ring.as_slice(),
                Vec3::new(rotor_x + outer_sign * 0.004, cy, cz),
                Vec3::new(outer_sign, 0.0, 0.0),
                rotor_slot,
            );
        }
        let mut back_ring: Vec<Vec3> = Vec::with_capacity(segs);
        for idx in 0..segs {
            let a: f32 = ((idx as f32) / (segs as f32)) * TAU;
            let (sa, ca): (f32, f32) = a.sin_cos();
            back_ring.push(Vec3::new(cx + inner_x, cy + rim_r * ca, cz + rim_r * sa));
        }
        self.push_domed_cap(
            back_ring.as_slice(),
            Vec3::new(cx + inner_x, cy, cz),
            Vec3::new(-outer_sign, 0.0, 0.0),
            tire_slot,
        );
        if !is_npc_wheel {
            let cal_arc_center: f32 = if cz < 0.0 { 1.25 } else { -1.25 };
            let cal_x: f32 = cx + outer_sign * (half_w * 0.94 - dish_depth * 0.42);
            let cal_r: f32 = rim_r * 0.67;
            let cal_spine: [Vec3; 4] = [
                Vec3::new(
                    cal_x,
                    cy + cal_r * (cal_arc_center - 0.48).cos(),
                    cz + cal_r * (cal_arc_center - 0.48).sin(),
                ),
                Vec3::new(
                    cal_x,
                    cy + cal_r * (cal_arc_center - 0.16).cos(),
                    cz + cal_r * (cal_arc_center - 0.16).sin(),
                ),
                Vec3::new(
                    cal_x,
                    cy + cal_r * (cal_arc_center + 0.16).cos(),
                    cz + cal_r * (cal_arc_center + 0.16).sin(),
                ),
                Vec3::new(
                    cal_x,
                    cy + cal_r * (cal_arc_center + 0.48).cos(),
                    cz + cal_r * (cal_arc_center + 0.48).sin(),
                ),
            ];
            let cal_radii: [(f32, f32); 4] = [
                (0.022, rim_r * 0.14),
                (0.028, rim_r * 0.18),
                (0.028, rim_r * 0.18),
                (0.022, rim_r * 0.14),
            ];
            self.push_curved_tube(
                &cal_spine,
                &cal_radii,
                Vec3::new(outer_sign, 0.0, 0.0),
                4,
                caliper_slot,
                true,
            );
        }
        let hub_x: f32 = cx + outer_sign * (half_w * 0.94 - dish_depth * 0.52);
        let spoke_outer_x: f32 = cx + outer_sign * (half_w * 0.94 - 0.012);
        let hub_spine: [Vec3; 2] = [
            Vec3::new(hub_x - outer_sign * 0.018, cy, cz),
            Vec3::new(hub_x + outer_sign * 0.024, cy, cz),
        ];
        let hub_radii: [(f32, f32); 2] =
            [(rim_r * 0.25, rim_r * 0.25), (rim_r * 0.19, rim_r * 0.19)];
        let hub_sides: usize = if is_npc_wheel { 4 } else { 6 };
        self.push_curved_tube(
            &hub_spine,
            &hub_radii,
            Vec3::new(0.0, 1.0, 0.0),
            hub_sides,
            rim_slot,
            true,
        );
        match pattern {
            WheelSpokePattern::LamborghiniY10 => {
                for spoke_i in 0..5usize {
                    let base_a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.18;
                    let (sb, cb): (f32, f32) = base_a.sin_cos();
                    let mid_r: f32 = rim_r * 0.48;
                    let mid_x: f32 = hub_x + (spoke_outer_x - hub_x) * 0.45;
                    let hub_pt: Vec3 =
                        Vec3::new(hub_x, cy + rim_r * 0.18 * cb, cz + rim_r * 0.18 * sb);
                    let fork_pt: Vec3 = Vec3::new(mid_x, cy + mid_r * cb, cz + mid_r * sb);
                    self.push_curved_tube(
                        &[hub_pt, fork_pt],
                        &[(0.016, 0.018), (0.013, 0.014)],
                        Vec3::new(outer_sign, 0.0, 0.0),
                        4,
                        rim_slot,
                        true,
                    );
                    for branch in [-0.23_f32, 0.23_f32] {
                        let ba: f32 = base_a + branch;
                        let (s_br, c_br): (f32, f32) = ba.sin_cos();
                        let tip_pt: Vec3 = Vec3::new(
                            spoke_outer_x,
                            cy + rim_r * 0.90 * c_br,
                            cz + rim_r * 0.90 * s_br,
                        );
                        self.push_curved_tube(
                            &[fork_pt, tip_pt],
                            &[(0.012, 0.013), (0.010, 0.011)],
                            Vec3::new(outer_sign, 0.0, 0.0),
                            4,
                            rim_slot,
                            true,
                        );
                    }
                }
            }
            WheelSpokePattern::MustangSplit5 => {
                for spoke_i in 0..5usize {
                    let base_a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.12;
                    for pair_off in [-0.14_f32, 0.14_f32] {
                        let a_in: f32 = base_a + pair_off * 0.65;
                        let a_out: f32 = base_a + pair_off;
                        let (s0, c0): (f32, f32) = a_in.sin_cos();
                        let (s1, c1): (f32, f32) = a_out.sin_cos();
                        let p_in: Vec3 =
                            Vec3::new(hub_x, cy + rim_r * 0.20 * c0, cz + rim_r * 0.20 * s0);
                        let p_out: Vec3 = Vec3::new(
                            spoke_outer_x,
                            cy + rim_r * 0.90 * c1,
                            cz + rim_r * 0.90 * s1,
                        );
                        self.push_curved_tube(
                            &[p_in, p_out],
                            &[(0.015, 0.014), (0.011, 0.011)],
                            Vec3::new(outer_sign, 0.0, 0.0),
                            4,
                            rim_slot,
                            true,
                        );
                    }
                }
            }
            WheelSpokePattern::ModernMultiSpoke => {
                for spoke_i in 0..5usize {
                    let a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.20;
                    let (sa, ca): (f32, f32) = a.sin_cos();
                    let p_in: Vec3 =
                        Vec3::new(hub_x, cy + rim_r * 0.19 * ca, cz + rim_r * 0.19 * sa);
                    let p_out: Vec3 = Vec3::new(
                        spoke_outer_x,
                        cy + rim_r * 0.89 * ca,
                        cz + rim_r * 0.89 * sa,
                    );
                    self.push_curved_tube(
                        &[p_in, p_out],
                        &[(0.016, 0.017), (0.012, 0.013)],
                        Vec3::new(outer_sign, 0.0, 0.0),
                        4,
                        rim_slot,
                        true,
                    );
                }
            }
        }
    }

    /// Appends a standalone dynamic rotating wheel centered at local `(0, 0, 0)` with axle along local `X`, a forged concave alloy outer face with sculpted 3D spokes, lug bolts, and center-lock rotation accent on `+X`, and a recessed inner barrel with brake rotor and axle backing shield on `-X`.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32)` - `(tire_radius, rim_radius, tire_width)`.
    /// - `usize` - Circumferential angular segments (`16` for hero supercars, `12` for NPC fleet).
    /// - `(u16, u16, u16, u16, u16)` - `(tire_slot, rim_slot, barrel_slot, rotor_slot, accent_slot)` sub-material slots.
    /// - `WheelSpokePattern` - Forged alloy spoke geometry pattern.
    pub(crate) fn push_standalone_rotating_wheel(
        &mut self,
        dims: (f32, f32, f32),
        segs: usize,
        slots: (u16, u16, u16, u16, u16),
        pattern: WheelSpokePattern,
    ) {
        let (tire_r, rim_r, tire_w): (f32, f32, f32) = dims;
        let (tire_slot, rim_slot, barrel_slot, rotor_slot, accent_slot): (u16, u16, u16, u16, u16) =
            slots;
        let half_w: f32 = tire_w * 0.5;
        let sidewall_r: f32 = rim_r + (tire_r - rim_r) * 0.56;
        let shoulder_r: f32 = tire_r - (tire_r - rim_r) * 0.08;
        let bulge: f32 = tire_w * 0.065;
        let bevel: f32 = tire_w * 0.16;
        let tire_profile: [(f32, f32); 7] = [
            (-half_w * 0.94, rim_r),
            (-half_w - bulge, sidewall_r),
            (-half_w + bevel, shoulder_r),
            (0.0, tire_r),
            (half_w - bevel, shoulder_r),
            (half_w + bulge, sidewall_r),
            (half_w * 0.94, rim_r),
        ];
        self.push_x_revolved_strip(Vec3::zero(), &tire_profile, segs, tire_slot);
        let dish_depth: f32 = (tire_w * 0.24).clamp(0.045, 0.090);
        let outer_x: f32 = half_w * 0.94;
        let lip_x: f32 = outer_x + 0.008;
        let dish_x: f32 = outer_x - dish_depth;
        let outer_lip_profile: [(f32, f32); 3] = [
            (outer_x, rim_r),
            (lip_x, rim_r * 0.94),
            (outer_x - 0.015, rim_r * 0.88),
        ];
        self.push_x_revolved_strip(Vec3::zero(), &outer_lip_profile, segs, rim_slot);
        let outer_barrel_profile: [(f32, f32); 3] = [
            (outer_x - 0.015, rim_r * 0.88),
            (dish_x, rim_r * 0.84),
            (dish_x, rim_r * 0.22),
        ];
        self.push_x_revolved_strip(Vec3::zero(), &outer_barrel_profile, segs, barrel_slot);
        let inner_x: f32 = -half_w * 0.94;
        let inner_recess_x: f32 = inner_x + dish_depth * 0.85;
        let inner_barrel_profile: [(f32, f32); 4] = [
            (inner_recess_x, rim_r * 0.24),
            (inner_recess_x, rim_r * 0.84),
            (inner_x + 0.012, rim_r * 0.91),
            (inner_x, rim_r),
        ];
        self.push_x_revolved_strip(Vec3::zero(), &inner_barrel_profile, segs, barrel_slot);
        let inner_shield_r: f32 = rim_r * 0.68;
        let mut inner_shield_ring: Vec<Vec3> = Vec::with_capacity(segs);
        let mut outer_hub_ring: Vec<Vec3> = Vec::with_capacity(segs);
        let mut outer_rotor_ring: Vec<Vec3> = Vec::with_capacity(segs);
        let outer_hub_r: f32 = rim_r * 0.23;
        let rotor_x: f32 = outer_x - dish_depth * 0.72;
        let rotor_r: f32 = rim_r * 0.76;
        for idx in 0..segs {
            let a: f32 = ((idx as f32) / (segs as f32)) * TAU;
            let (sa, ca): (f32, f32) = a.sin_cos();
            inner_shield_ring.push(Vec3::new(
                inner_recess_x,
                inner_shield_r * ca,
                inner_shield_r * sa,
            ));
            outer_hub_ring.push(Vec3::new(dish_x, outer_hub_r * ca, outer_hub_r * sa));
            outer_rotor_ring.push(Vec3::new(rotor_x, rotor_r * ca, rotor_r * sa));
        }
        self.push_domed_cap(
            inner_shield_ring.as_slice(),
            Vec3::new(inner_recess_x - 0.008, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            barrel_slot,
        );
        self.push_domed_cap(
            outer_hub_ring.as_slice(),
            Vec3::new(dish_x, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            barrel_slot,
        );
        self.push_domed_cap(
            outer_rotor_ring.as_slice(),
            Vec3::new(rotor_x + 0.004, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            rotor_slot,
        );
        let hub_x: f32 = outer_x - dish_depth * 0.45;
        let spoke_outer_x: f32 = outer_x - 0.008;
        self.push_curved_tube(
            &[
                Vec3::new(hub_x - 0.014, 0.0, 0.0),
                Vec3::new(hub_x + 0.024, 0.0, 0.0),
            ],
            &[(rim_r * 0.25, rim_r * 0.25), (rim_r * 0.18, rim_r * 0.18)],
            Vec3::new(0.0, 1.0, 0.0),
            10,
            accent_slot,
            true,
        );
        let lug_ring_rad: f32 = rim_r * 0.34;
        for lug_idx in 0..5usize {
            let lug_angle: f32 = (lug_idx as f32) * TAU / 5.0;
            let (sin_lug, cos_lug): (f32, f32) = lug_angle.sin_cos();
            let lug_elev: f32 = lug_ring_rad * cos_lug;
            let lug_depth: f32 = lug_ring_rad * sin_lug;
            self.push_curved_tube(
                &[
                    Vec3::new(hub_x - 0.008, lug_elev, lug_depth),
                    Vec3::new(hub_x + 0.018, lug_elev, lug_depth),
                ],
                &[(0.013, 0.013), (0.011, 0.011)],
                Vec3::new(0.0, 1.0, 0.0),
                6,
                rotor_slot,
                true,
            );
        }
        let marker_r: f32 = rim_r * 0.83;
        let marker_spine: [Vec3; 2] = [
            Vec3::new(spoke_outer_x, marker_r * 0.96, -marker_r * 0.26),
            Vec3::new(spoke_outer_x, marker_r * 0.96, marker_r * 0.26),
        ];
        self.push_curved_tube(
            &marker_spine,
            &[(0.012, 0.018), (0.012, 0.018)],
            Vec3::new(1.0, 0.0, 0.0),
            4,
            accent_slot,
            true,
        );
        self.push_wheel_spokes(
            Vec3::zero(),
            1.0,
            (hub_x, spoke_outer_x, rim_r),
            rim_slot,
            pattern,
        );
    }

    /// Appends sculpted 3D alloy spokes on one face of a wheel centered at `center`.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Wheel hub center `(cx, cy, cz)`.
    /// - `f32` - Outward face sign (`-1.0` left face, `+1.0` right face).
    /// - `(f32, f32, f32)` - `(hub_x, spoke_outer_x, rim_radius)`.
    /// - `u16` - Forged alloy rim spoke material slot.
    /// - `WheelSpokePattern` - Spoke geometry pattern.
    fn push_wheel_spokes(
        &mut self,
        center: Vec3,
        outer_sign: f32,
        geom: (f32, f32, f32),
        rim_slot: u16,
        pattern: WheelSpokePattern,
    ) {
        let (hub_x, spoke_outer_x, rim_r): (f32, f32, f32) = geom;
        let cy: f32 = center.get_y();
        let cz: f32 = center.get_z();
        match pattern {
            WheelSpokePattern::LamborghiniY10 => {
                for spoke_i in 0..5usize {
                    let base_a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.18;
                    let (sb, cb): (f32, f32) = base_a.sin_cos();
                    let mid_r: f32 = rim_r * 0.48;
                    let mid_x: f32 = hub_x + (spoke_outer_x - hub_x) * 0.45;
                    let hub_pt: Vec3 =
                        Vec3::new(hub_x, cy + rim_r * 0.18 * cb, cz + rim_r * 0.18 * sb);
                    let fork_pt: Vec3 = Vec3::new(mid_x, cy + mid_r * cb, cz + mid_r * sb);
                    self.push_curved_tube(
                        &[hub_pt, fork_pt],
                        &[(0.017, 0.019), (0.014, 0.015)],
                        Vec3::new(outer_sign, 0.0, 0.0),
                        4,
                        rim_slot,
                        true,
                    );
                    for branch in [-0.23_f32, 0.23_f32] {
                        let ba: f32 = base_a + branch;
                        let (s_br, c_br): (f32, f32) = ba.sin_cos();
                        let tip_pt: Vec3 = Vec3::new(
                            spoke_outer_x,
                            cy + rim_r * 0.90 * c_br,
                            cz + rim_r * 0.90 * s_br,
                        );
                        self.push_curved_tube(
                            &[fork_pt, tip_pt],
                            &[(0.013, 0.014), (0.011, 0.012)],
                            Vec3::new(outer_sign, 0.0, 0.0),
                            4,
                            rim_slot,
                            true,
                        );
                    }
                }
            }
            WheelSpokePattern::MustangSplit5 => {
                for spoke_i in 0..5usize {
                    let base_a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.12;
                    for pair_off in [-0.14_f32, 0.14_f32] {
                        let a_in: f32 = base_a + pair_off * 0.65;
                        let a_out: f32 = base_a + pair_off;
                        let (s0, c0): (f32, f32) = a_in.sin_cos();
                        let (s1, c1): (f32, f32) = a_out.sin_cos();
                        let p_in: Vec3 =
                            Vec3::new(hub_x, cy + rim_r * 0.20 * c0, cz + rim_r * 0.20 * s0);
                        let p_out: Vec3 = Vec3::new(
                            spoke_outer_x,
                            cy + rim_r * 0.90 * c1,
                            cz + rim_r * 0.90 * s1,
                        );
                        self.push_curved_tube(
                            &[p_in, p_out],
                            &[(0.016, 0.015), (0.012, 0.012)],
                            Vec3::new(outer_sign, 0.0, 0.0),
                            4,
                            rim_slot,
                            true,
                        );
                    }
                }
            }
            WheelSpokePattern::ModernMultiSpoke => {
                for spoke_i in 0..5usize {
                    let a: f32 = ((spoke_i as f32) / 5.0) * TAU + 0.20;
                    let (sa, ca): (f32, f32) = a.sin_cos();
                    let p_in: Vec3 =
                        Vec3::new(hub_x, cy + rim_r * 0.19 * ca, cz + rim_r * 0.19 * sa);
                    let p_out: Vec3 = Vec3::new(
                        spoke_outer_x,
                        cy + rim_r * 0.89 * ca,
                        cz + rim_r * 0.89 * sa,
                    );
                    self.push_curved_tube(
                        &[p_in, p_out],
                        &[(0.017, 0.018), (0.013, 0.014)],
                        Vec3::new(outer_sign, 0.0, 0.0),
                        4,
                        rim_slot,
                        true,
                    );
                }
            }
        }
    }

    /// Revolves a 2D `(x_offset, radius)` profile around the X axle through `center` with smooth outward CCW normals and seamless circumferential stitching.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - Axle hub center `(cx, cy, cz)`.
    /// - `&[(f32, f32)]` - Ordered `(x_offset, radius)` profile samples.
    /// - `usize` - Circumferential angular segments (`>= 6`).
    /// - `u16` - Sub-material slot index.
    fn push_x_revolved_strip(
        &mut self,
        center: Vec3,
        profile: &[(f32, f32)],
        segs: usize,
        slot: u16,
    ) {
        let p_count: usize = profile.len();
        if p_count < 2 || segs < 6 {
            return;
        }
        let cx: f32 = center.get_x();
        let cy: f32 = center.get_y();
        let cz: f32 = center.get_z();
        let stride: usize = segs + 1;
        let vert_start: usize = self.get_vertices().len();
        let tri_start: usize = self.get_indices().len();
        let p_denom: f32 = (p_count - 1) as f32;
        for (p_idx, &(dx, r)) in profile.iter().enumerate() {
            let v_uv: f32 = (p_idx as f32) / p_denom;
            for s_idx in 0..=segs {
                let a: f32 = ((s_idx % segs) as f32) / (segs as f32) * TAU;
                let (sa, ca): (f32, f32) = a.sin_cos();
                let pt: Vec3 = Vec3::new(cx + dx, cy + r * ca, cz + r * sa);
                let u_uv: f32 = (s_idx as f32) / (segs as f32);
                self.get_mut_vertices().push(Self::make_vertex(
                    pt,
                    Vec3::new(0.0, ca, sa),
                    [u_uv, v_uv],
                ));
            }
        }
        for p_idx in 0..(p_count - 1) {
            let row0: u32 = (vert_start + p_idx * stride) as u32;
            let row1: u32 = (vert_start + (p_idx + 1) * stride) as u32;
            for s_idx in 0..segs {
                let su: u32 = s_idx as u32;
                let v00: u32 = row0 + su;
                let v10: u32 = row0 + su + 1;
                let v01: u32 = row1 + su;
                let v11: u32 = row1 + su + 1;
                self.push_checked_tri([v00, v10, v11], slot);
                self.push_checked_tri([v00, v11, v01], slot);
            }
        }
        self.recompute_smooth_group(vert_start, tri_start, Some((p_count, stride)));
    }

    /// Appends a pair of sculpted teardrop aerodynamic side mirrors on slim curved stalks.
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32)` - Right-side mirror mount point `(mount_x, mount_y, mount_z)` (automatically mirrored to `-mount_x`).
    /// - `(u16, u16)` - `(body_slot, stalk_slot)` sub-material slots.
    pub(crate) fn push_aerodynamic_mirrors(
        &mut self,
        mount_right: (f32, f32, f32),
        slots: (u16, u16),
    ) {
        let (mx, my, mz): (f32, f32, f32) = mount_right;
        let (body_slot, stalk_slot): (u16, u16) = slots;
        for side in [-1.0_f32, 1.0_f32] {
            let stalk_spine: [Vec3; 3] = [
                Vec3::new(side * (mx - 0.03), my - 0.02, mz),
                Vec3::new(side * (mx + 0.06), my + 0.035, mz + 0.02),
                Vec3::new(side * (mx + 0.13), my + 0.065, mz + 0.04),
            ];
            let stalk_radii: [(f32, f32); 3] = [(0.018, 0.014), (0.015, 0.012), (0.016, 0.012)];
            self.push_curved_tube(
                &stalk_spine,
                &stalk_radii,
                Vec3::new(0.0, 1.0, 0.0),
                7,
                stalk_slot,
                true,
            );
            let cap_spine: [Vec3; 3] = [
                Vec3::new(side * (mx + 0.08), my + 0.068, mz - 0.01),
                Vec3::new(side * (mx + 0.15), my + 0.078, mz + 0.045),
                Vec3::new(side * (mx + 0.21), my + 0.072, mz + 0.085),
            ];
            let cap_radii: [(f32, f32); 3] = [(0.026, 0.026), (0.045, 0.036), (0.020, 0.020)];
            self.push_curved_tube(
                &cap_spine,
                &cap_radii,
                Vec3::new(0.0, 1.0, 0.0),
                8,
                body_slot,
                true,
            );
            let glass_spine: [Vec3; 2] = [
                Vec3::new(side * (mx + 0.10), my + 0.072, mz + 0.072),
                Vec3::new(side * (mx + 0.19), my + 0.075, mz + 0.086),
            ];
            self.push_curved_tube(
                &glass_spine,
                &[(0.010, 0.024), (0.010, 0.020)],
                Vec3::new(0.0, 1.0, 0.0),
                6,
                VEHICLE_SLOT_GLASS,
                true,
            );
        }
    }

    /// Appends realistic automotive exterior realism details (framed A/B window pillars, twin windshield wipers, flush side door handles, rear license plate recess & plate, and optional roof shark-fin antenna).
    ///
    /// # Arguments
    ///
    /// - `(f32, f32, f32)` - Windshield cowl `(half_w, cowl_y, cowl_z)`.
    /// - `(f32, f32, f32)` - Roof peak `(roof_half_w, roof_y, roof_z)`.
    /// - `(f32, f32, f32)` - Door handle & side trim `(side_x, handle_y, handle_z)`.
    /// - `(f32, f32)` - Rear license plate `(plate_y, plate_z)`.
    /// - `(u16, u16, u16, bool)` - `(trim_slot, chrome_slot, body_slot, with_shark_fin)`.
    pub(crate) fn push_exterior_detail_package(
        &mut self,
        cowl: (f32, f32, f32),
        roof: (f32, f32, f32),
        handle: (f32, f32, f32),
        rear_plate: (f32, f32),
        style: (u16, u16, u16, bool),
    ) {
        let (cowl_hw, cowl_elev, cowl_depth): (f32, f32, f32) = cowl;
        let (roof_hw, roof_elev, roof_depth): (f32, f32, f32) = roof;
        let (handle_side, handle_elev, handle_depth): (f32, f32, f32) = handle;
        let (plate_elev, plate_depth): (f32, f32) = rear_plate;
        let (trim_slot, chrome_slot, body_slot, with_shark_fin): (u16, u16, u16, bool) = style;
        for side in [-1.0_f32, 1.0_f32] {
            let front_pillar: [Vec3; 3] = [
                Vec3::new(side * cowl_hw, cowl_elev, cowl_depth),
                Vec3::new(
                    side * ((cowl_hw + roof_hw) * 0.5),
                    (cowl_elev + roof_elev) * 0.5 + 0.02,
                    (cowl_depth + roof_depth) * 0.5,
                ),
                Vec3::new(side * roof_hw, roof_elev - 0.015, roof_depth),
            ];
            self.push_curved_tube(
                &front_pillar,
                &[(0.024, 0.022), (0.022, 0.020), (0.022, 0.020)],
                Vec3::new(side, 0.0, 0.0),
                6,
                trim_slot,
                true,
            );
            let center_pillar_depth: f32 = roof_depth + 0.52;
            let center_pillar: [Vec3; 2] = [
                Vec3::new(
                    side * (cowl_hw + 0.02),
                    cowl_elev + 0.03,
                    center_pillar_depth,
                ),
                Vec3::new(
                    side * (roof_hw + 0.01),
                    roof_elev - 0.02,
                    center_pillar_depth + 0.04,
                ),
            ];
            self.push_curved_tube(
                &center_pillar,
                &[(0.024, 0.028), (0.022, 0.024)],
                Vec3::new(side, 0.0, 0.0),
                6,
                trim_slot,
                true,
            );
            let handle_spine: [Vec3; 3] = [
                Vec3::new(side * handle_side, handle_elev, handle_depth - 0.085),
                Vec3::new(
                    side * (handle_side + 0.018),
                    handle_elev + 0.005,
                    handle_depth,
                ),
                Vec3::new(side * handle_side, handle_elev, handle_depth + 0.085),
            ];
            self.push_curved_tube(
                &handle_spine,
                &[(0.011, 0.015), (0.014, 0.018), (0.011, 0.015)],
                Vec3::new(0.0, 1.0, 0.0),
                6,
                chrome_slot,
                true,
            );
        }
        for &(wiper_start, wiper_end) in [(-0.48_f32, -0.04_f32), (0.04_f32, 0.48_f32)].iter() {
            let wiper_spine: [Vec3; 2] = [
                Vec3::new(wiper_start, cowl_elev + 0.018, cowl_depth + 0.03),
                Vec3::new(wiper_end, cowl_elev + 0.045, cowl_depth + 0.06),
            ];
            self.push_curved_tube(
                &wiper_spine,
                &[(0.010, 0.011), (0.008, 0.009)],
                Vec3::new(0.0, 1.0, 0.0),
                5,
                trim_slot,
                true,
            );
        }
        let bz_back: f32 = plate_depth - 0.006;
        let bz_front: f32 = plate_depth + 0.010;
        let bz_ring: [Vec3; 4] = [
            Vec3::new(-0.265, plate_elev - 0.072, bz_front),
            Vec3::new(0.265, plate_elev - 0.072, bz_front),
            Vec3::new(0.265, plate_elev + 0.072, bz_front),
            Vec3::new(-0.265, plate_elev + 0.072, bz_front),
        ];
        let bz_grid: [Vec<Vec3>; 2] = [
            vec![bz_ring[0], bz_ring[1], bz_ring[2], bz_ring[3], bz_ring[0]],
            vec![
                Vec3::new(-0.265, plate_elev - 0.072, bz_back),
                Vec3::new(0.265, plate_elev - 0.072, bz_back),
                Vec3::new(0.265, plate_elev + 0.072, bz_back),
                Vec3::new(-0.265, plate_elev + 0.072, bz_back),
                Vec3::new(-0.265, plate_elev - 0.072, bz_back),
            ],
        ];
        self.push_smooth_grid(&bz_grid, trim_slot);
        self.push_domed_cap(
            &bz_ring,
            Vec3::new(0.0, plate_elev, bz_front + 0.001),
            Vec3::new(0.0, 0.0, 1.0),
            trim_slot,
        );
        let pl_front: f32 = plate_depth + 0.016;
        let pl_ring: [Vec3; 4] = [
            Vec3::new(-0.235, plate_elev - 0.056, pl_front),
            Vec3::new(0.235, plate_elev - 0.056, pl_front),
            Vec3::new(0.235, plate_elev + 0.056, pl_front),
            Vec3::new(-0.235, plate_elev + 0.056, pl_front),
        ];
        self.push_domed_cap(
            &pl_ring,
            Vec3::new(0.0, plate_elev, pl_front + 0.001),
            Vec3::new(0.0, 0.0, 1.0),
            chrome_slot,
        );
        if with_shark_fin {
            let fin_spine: [Vec3; 3] = [
                Vec3::new(0.0, roof_elev + 0.01, roof_depth + 0.92),
                Vec3::new(0.0, roof_elev + 0.055, roof_depth + 1.02),
                Vec3::new(0.0, roof_elev + 0.075, roof_depth + 1.12),
            ];
            self.push_curved_tube(
                &fin_spine,
                &[(0.014, 0.022), (0.012, 0.028), (0.006, 0.016)],
                Vec3::new(1.0, 0.0, 0.0),
                6,
                body_slot,
                true,
            );
        }
    }

    /// Finalizes the accumulated vertices, triangles, smooth normals, Lengyel tangents, sub-materials, and meshlets into a closed `Mesh3D`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable asset name.
    /// - `PbrMaterial` - Primary exterior clearcoat paint PBR material (`slot 0`).
    /// - `Vec<PbrMaterial>` - Ordered sub-material table (`slot 1..=N`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Complete closed, smooth-shaded, multi-material 3D vehicle mesh.
    #[must_use]
    pub(crate) fn finish(
        self,
        name: &str,
        primary_material: PbrMaterial,
        sub_materials: Vec<PbrMaterial>,
    ) -> Mesh3D {
        self.finish_with_closed(name, primary_material, sub_materials, true)
    }

    /// Finalizes an open-windshield cockpit `Mesh3D` with `is_closed = false` so interior surfaces are never backface-culled from driver views.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable asset name.
    /// - `PbrMaterial` - Primary exterior clearcoat paint PBR material (`slot 0`).
    /// - `Vec<PbrMaterial>` - Ordered sub-material table (`slot 1..=N`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Smooth-shaded open-shell multi-material cockpit mesh.
    #[must_use]
    pub(crate) fn finish_open(
        self,
        name: &str,
        primary_material: PbrMaterial,
        sub_materials: Vec<PbrMaterial>,
    ) -> Mesh3D {
        self.finish_with_closed(name, primary_material, sub_materials, false)
    }

    /// Finalizes accumulated geometry into a `Mesh3D` with explicit manifold closure flag.
    ///
    /// # Arguments
    ///
    /// - `&str` - Human-readable asset name.
    /// - `PbrMaterial` - Primary exterior paint material (`slot 0`).
    /// - `Vec<PbrMaterial>` - Ordered sub-material table (`slot 1..=N`).
    /// - `bool` - Whether the mesh represents a closed manifold solid.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Finalized 3D vehicle mesh.
    #[must_use]
    fn finish_with_closed(
        self,
        name: &str,
        primary_material: PbrMaterial,
        sub_materials: Vec<PbrMaterial>,
        is_closed: bool,
    ) -> Mesh3D {
        let Self {
            vertices,
            indices,
            tri_materials,
        } = self;
        let mut mesh: Mesh3D =
            Mesh3D::from_parts(name.to_string(), vertices, indices, primary_material);
        mesh.compute_lengyel_tangents();
        mesh.set_sub_materials(sub_materials);
        mesh.set_tri_materials(tri_materials);
        mesh.set_is_closed(is_closed);
        mesh
    }
}

/// Extended static associated API wrappers on `VehicleWheelLayout3D`.
impl VehicleWheelLayout3D {
    /// Dispatches to the complete sculpted curved vehicle mesh builder matching `kind`.
    ///
    /// # Arguments
    ///
    /// - `SculptedVehicleKind` - Target hero supercar or modern NPC vehicle silhouette.
    /// - `&str` - Asset name assigned to the generated mesh (falls back to default archetype name when empty).
    /// - `PbrMaterial` - Primary exterior metallic clearcoat paint PBR material (`slot 0`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Closed, smooth-shaded, multi-material 3D vehicle mesh oriented along `-Z` forward and resting on `y = 0`.
    #[must_use]
    pub fn build_sculpted_vehicle(
        kind: SculptedVehicleKind,
        name: &str,
        material: PbrMaterial,
    ) -> Mesh3D {
        build_sculpted_vehicle(kind, name, material)
    }
}
