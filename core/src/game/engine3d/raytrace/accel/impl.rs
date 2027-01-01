use super::*;

/// Constructors and barycentric attribute interpolation helpers for `RtTriangle`.
impl RtTriangle {
    /// Constructs a local-space triangle with explicit positions, smooth vertex normals, UVs, and material slot.
    ///
    /// # Arguments
    ///
    /// - `[Vec3; 3]` - Triangle vertex positions `[v0, v1, v2]`.
    /// - `[Vec3; 3]` - Smooth vertex normals `[n0, n1, n2]`.
    /// - `[Vec2; 3]` - Primary texture coordinates `[uv0, uv1, uv2]`.
    /// - `u16` - Sub-material slot index.
    ///
    /// # Returns
    ///
    /// - `Self` - Precomputed ray-traceable triangle.
    #[must_use]
    pub fn from_vertices(
        positions: [Vec3; 3],
        normals: [Vec3; 3],
        uvs: [Vec2; 3],
        material_slot: u16,
    ) -> Self {
        let v0: Vec3 = positions[0];
        let v1: Vec3 = positions[1];
        let v2: Vec3 = positions[2];
        let edge1: Vec3 = v1.sub(v0);
        let edge2: Vec3 = v2.sub(v0);
        let geometric_normal: Vec3 = edge1.cross(edge2).normalize();
        let mut bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        bounds.expand_point(v0);
        bounds.expand_point(v1);
        bounds.expand_point(v2);
        let centroid: Vec3 = v0.add(v1).add(v2).scale(1.0 / 3.0);
        Self {
            v0,
            edge1,
            edge2,
            n0: if normals[0].length_sq() > RT_EPSILON {
                normals[0].normalize()
            } else {
                geometric_normal
            },
            n1: if normals[1].length_sq() > RT_EPSILON {
                normals[1].normalize()
            } else {
                geometric_normal
            },
            n2: if normals[2].length_sq() > RT_EPSILON {
                normals[2].normalize()
            } else {
                geometric_normal
            },
            uv0: uvs[0],
            uv1: uvs[1],
            uv2: uvs[2],
            geometric_normal,
            bounds,
            centroid,
            material_slot,
        }
    }

    /// Constructs a flat-shaded triangle directly from three vertex positions.
    ///
    /// # Arguments
    ///
    /// - `Vec3` - First vertex position.
    /// - `Vec3` - Second vertex position.
    /// - `Vec3` - Third vertex position.
    ///
    /// # Returns
    ///
    /// - `Self` - Flat-shaded ray-traceable triangle.
    #[must_use]
    pub fn from_positions(v0: Vec3, v1: Vec3, v2: Vec3) -> Self {
        let face_normal: Vec3 = v1.sub(v0).cross(v2.sub(v0)).normalize();
        Self::from_vertices(
            [v0, v1, v2],
            [face_normal, face_normal, face_normal],
            [
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 1.0),
            ],
            0,
        )
    }

    /// Interpolates the unit shading normal at barycentric coordinates `(u, v)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Triangle reference.
    /// - `f32` - Barycentric coordinate `u` for vertex 1.
    /// - `f32` - Barycentric coordinate `v` for vertex 2.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Interpolated unit shading normal.
    #[must_use]
    pub fn interpolate_normal(&self, bary_u: f32, bary_v: f32) -> Vec3 {
        let w: f32 = (1.0 - bary_u - bary_v).max(0.0);
        let blended: Vec3 = self
            .get_n0()
            .scale(w)
            .add(self.get_n1().scale(bary_u))
            .add(self.get_n2().scale(bary_v));
        if blended.length_sq() > RT_EPSILON {
            blended.normalize()
        } else {
            self.get_geometric_normal()
        }
    }

    /// Interpolates the texture coordinate at barycentric coordinates `(u, v)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Triangle reference.
    /// - `f32` - Barycentric coordinate `u` for vertex 1.
    /// - `f32` - Barycentric coordinate `v` for vertex 2.
    ///
    /// # Returns
    ///
    /// - `Vec2` - Interpolated `(u, v)` texture coordinate.
    #[must_use]
    pub fn interpolate_uv(&self, bary_u: f32, bary_v: f32) -> Vec2 {
        let w: f32 = (1.0 - bary_u - bary_v).max(0.0);
        let uv0: Vec2 = self.get_uv0();
        let uv1: Vec2 = self.get_uv1();
        let uv2: Vec2 = self.get_uv2();
        Vec2::new(
            uv0.get_x() * w + uv1.get_x() * bary_u + uv2.get_x() * bary_v,
            uv0.get_y() * w + uv1.get_y() * bary_u + uv2.get_y() * bary_v,
        )
    }
}

/// Default empty bucket constructor for `SahBin`.
impl Default for SahBin {
    /// Creates an empty SAH bucket with inverted bounds and zero primitive count.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty SAH bin.
    fn default() -> Self {
        Self {
            bounds: AxisAlignedBox3D::empty(),
            count: 0,
        }
    }
}

/// Default empty bottom-level acceleration structure constructor for `Blas3D`.
impl Default for Blas3D {
    /// Creates an empty `Blas3D` with inverted empty bounds.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty BLAS.
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            triangles: Vec::new(),
            bounds: AxisAlignedBox3D::empty(),
        }
    }
}

/// SAH-binned construction, iterative zero-alloc traversal, and parity testing for `Blas3D`.
impl Blas3D {
    /// Builds a SAH-binned triangle BVH from a flat list of local-space triangles.
    ///
    /// # Arguments
    ///
    /// - `Vec<RtTriangle>` - Local-space triangles to partition.
    ///
    /// # Returns
    ///
    /// - `Self` - Built bottom-level acceleration structure.
    #[must_use]
    pub fn from_triangles(mut triangles: Vec<RtTriangle>) -> Self {
        if triangles.is_empty() {
            return Self {
                nodes: Vec::new(),
                triangles,
                bounds: AxisAlignedBox3D::empty(),
            };
        }
        let tri_count: usize = triangles.len();
        let mut nodes: Vec<BlasNode3D> = Vec::with_capacity(tri_count * 2);
        let root_idx: u32 = Self::build_recursive(&mut nodes, &mut triangles, 0, tri_count);
        let root_bounds: AxisAlignedBox3D = nodes
            .get(root_idx as usize)
            .map_or(AxisAlignedBox3D::empty(), |node: &BlasNode3D| {
                node.get_bounds()
            });
        Self {
            nodes,
            triangles,
            bounds: root_bounds,
        }
    }

    /// Builds a `Blas3D` directly from an existing `euv-core` `Mesh3D`.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source indexed 3D mesh.
    ///
    /// # Returns
    ///
    /// - `Self` - Local-space BLAS over all valid mesh triangles.
    #[must_use]
    pub fn from_mesh(mesh: &Mesh3D) -> Self {
        let vertices: &[Vertex3D] = mesh.get_vertices().as_slice();
        let indices: &[[u32; 3]] = mesh.get_indices().as_slice();
        let tri_mats: &[u16] = mesh.get_tri_materials().as_slice();
        let mut triangles: Vec<RtTriangle> = Vec::with_capacity(indices.len());
        for (tri_idx, tri) in indices.iter().enumerate() {
            let i0: usize = tri[0] as usize;
            let i1: usize = tri[1] as usize;
            let i2: usize = tri[2] as usize;
            if i0 >= vertices.len() || i1 >= vertices.len() || i2 >= vertices.len() {
                continue;
            }
            let vert0: Vertex3D = vertices[i0];
            let vert1: Vertex3D = vertices[i1];
            let vert2: Vertex3D = vertices[i2];
            let slot: u16 = tri_mats.get(tri_idx).copied().unwrap_or(0);
            let uv0_arr: [f32; 2] = vert0.get_uv0();
            let uv1_arr: [f32; 2] = vert1.get_uv0();
            let uv2_arr: [f32; 2] = vert2.get_uv0();
            triangles.push(RtTriangle::from_vertices(
                [
                    vert0.get_position(),
                    vert1.get_position(),
                    vert2.get_position(),
                ],
                [vert0.get_normal(), vert1.get_normal(), vert2.get_normal()],
                [
                    Vec2::new(uv0_arr[0], uv0_arr[1]),
                    Vec2::new(uv1_arr[0], uv1_arr[1]),
                    Vec2::new(uv2_arr[0], uv2_arr[1]),
                ],
                slot,
            ));
        }
        Self::from_triangles(triangles)
    }

    /// Recursively constructs a SAH-binned BLAS subtree over `triangles[start..end]`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<BlasNode3D>` - Destination node pool.
    /// - `&mut [RtTriangle]` - Mutable triangle array partitioned in place.
    /// - `usize` - Inclusive starting triangle index.
    /// - `usize` - Exclusive ending triangle index.
    ///
    /// # Returns
    ///
    /// - `u32` - Index of the created `BlasNode3D`.
    fn build_recursive(
        nodes: &mut Vec<BlasNode3D>,
        triangles: &mut [RtTriangle],
        start: usize,
        end: usize,
    ) -> u32 {
        let mut node_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        let mut centroid_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        for tri in &triangles[start..end] {
            node_bounds.expand_box(tri.get_bounds());
            centroid_bounds.expand_point(tri.get_centroid());
        }
        let node_idx: u32 = nodes.len() as u32;
        let count: usize = end - start;
        nodes.push(BlasNode3D {
            bounds: node_bounds,
            left: 0,
            right: 0,
            first_tri: start as u32,
            tri_count: count as u32,
        });
        if count <= RT_BLAS_LEAF_MAX_TRIS {
            return node_idx;
        }
        let parent_area: f32 = node_bounds.surface_area().max(RT_EPSILON);
        let leaf_cost: f32 = count as f32;
        let mut best_cost: f32 = f32::INFINITY;
        let mut best_axis: usize = 0;
        let mut best_split_pos: f32 = 0.0;
        let mut found_sah_split: bool = false;
        for axis in 0..3 {
            let c_min: f32 = vec3_axis(centroid_bounds.get_min(), axis);
            let c_max: f32 = vec3_axis(centroid_bounds.get_max(), axis);
            let span: f32 = c_max - c_min;
            if span <= RT_EPSILON {
                continue;
            }
            let mut bins: [SahBin; RT_SAH_BIN_COUNT] = [SahBin::default(); RT_SAH_BIN_COUNT];
            let scale: f32 = (RT_SAH_BIN_COUNT as f32) / span;
            for tri in &triangles[start..end] {
                let raw_bin: usize =
                    ((vec3_axis(tri.get_centroid(), axis) - c_min) * scale) as usize;
                let bin_idx: usize = raw_bin.min(RT_SAH_BIN_COUNT - 1);
                let mut bin_bounds: AxisAlignedBox3D = bins[bin_idx].get_bounds();
                bin_bounds.expand_box(tri.get_bounds());
                bins[bin_idx].set_bounds(bin_bounds);
                let next_count: u32 = bins[bin_idx].get_count() + 1;
                bins[bin_idx].set_count(next_count);
            }
            let mut left_area: [f32; RT_SAH_BIN_COUNT - 1] = [0.0; RT_SAH_BIN_COUNT - 1];
            let mut left_count: [u32; RT_SAH_BIN_COUNT - 1] = [0; RT_SAH_BIN_COUNT - 1];
            let mut acc_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut acc_count: u32 = 0;
            for split_idx in 0..(RT_SAH_BIN_COUNT - 1) {
                acc_bounds.expand_box(bins[split_idx].get_bounds());
                acc_count += bins[split_idx].get_count();
                left_area[split_idx] = acc_bounds.surface_area();
                left_count[split_idx] = acc_count;
            }
            let mut right_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut right_count: u32 = 0;
            for split_idx in (0..(RT_SAH_BIN_COUNT - 1)).rev() {
                right_bounds.expand_box(bins[split_idx + 1].get_bounds());
                right_count += bins[split_idx + 1].get_count();
                let l_cnt: u32 = left_count[split_idx];
                if l_cnt == 0 || right_count == 0 {
                    continue;
                }
                let cost: f32 = 0.5
                    + ((left_area[split_idx] * (l_cnt as f32))
                        + (right_bounds.surface_area() * (right_count as f32)))
                        / parent_area;
                if cost < best_cost {
                    best_cost = cost;
                    best_axis = axis;
                    best_split_pos =
                        c_min + ((split_idx + 1) as f32) * (span / (RT_SAH_BIN_COUNT as f32));
                    found_sah_split = true;
                }
            }
        }
        let mut mid: usize = if found_sah_split && best_cost < leaf_cost {
            Self::partition_triangles(triangles, start, end, best_axis, best_split_pos)
        } else {
            let extent: Vec3 = centroid_bounds.get_max().sub(centroid_bounds.get_min());
            let fallback_axis: usize =
                if extent.get_x() >= extent.get_y() && extent.get_x() >= extent.get_z() {
                    0
                } else if extent.get_y() >= extent.get_z() {
                    1
                } else {
                    2
                };
            let split_mid: f32 = (vec3_axis(centroid_bounds.get_min(), fallback_axis)
                + vec3_axis(centroid_bounds.get_max(), fallback_axis))
                * 0.5;
            Self::partition_triangles(triangles, start, end, fallback_axis, split_mid)
        };
        if mid == start || mid == end {
            mid = start + count / 2;
        }
        let left_idx: u32 = Self::build_recursive(nodes, triangles, start, mid);
        let right_idx: u32 = Self::build_recursive(nodes, triangles, mid, end);
        if let Some(node_ref) = nodes.get_mut(node_idx as usize) {
            node_ref.set_left(left_idx);
            node_ref.set_right(right_idx);
            node_ref.set_tri_count(0);
        }
        node_idx
    }

    /// Partitions `triangles[start..end]` in place around `split_pos` along `axis`.
    ///
    /// # Arguments
    ///
    /// - `&mut [RtTriangle]` - Mutable triangle slice.
    /// - `usize` - Inclusive start index.
    /// - `usize` - Exclusive end index.
    /// - `usize` - Split axis (`0`, `1`, or `2`).
    /// - `f32` - Split coordinate along `axis`.
    ///
    /// # Returns
    ///
    /// - `usize` - Partition midpoint index.
    fn partition_triangles(
        triangles: &mut [RtTriangle],
        start: usize,
        end: usize,
        axis: usize,
        split_pos: f32,
    ) -> usize {
        let mut left: usize = start;
        let mut right: usize = end;
        while left < right {
            if vec3_axis(triangles[left].get_centroid(), axis) < split_pos {
                left += 1;
            } else {
                right -= 1;
                triangles.swap(left, right);
            }
        }
        left
    }

    /// Returns the number of triangles stored in this BLAS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Triangle count.
    #[must_use]
    pub fn triangle_count(&self) -> usize {
        self.get_triangles().len()
    }

    /// Returns the number of BVH nodes stored in this BLAS.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Node count.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.get_nodes().len()
    }

    /// Returns `true` when this BLAS contains no triangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the BLAS is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_triangles().is_empty()
    }

    /// Traces a normalized local-space `Ray3D` against the BLAS using zero-allocation front-to-back traversal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `&Ray3D` - Local-space ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtLocalHit>` - Closest local-space triangle hit if any.
    #[must_use]
    pub fn trace_closest(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> Option<RtLocalHit> {
        self.trace_closest_unnormalized(
            ray.get_origin(),
            ray.get_direction(),
            ray.get_inv_direction(),
            t_min,
            t_max,
        )
    }

    /// Fast FMA-based slab intersection returning entry distance `t_near` (or `f32::INFINITY` on miss) using precomputed `neg_oi = -origin * inv_dir`.
    ///
    /// # Arguments
    ///
    /// - `AxisAlignedBox3D` - Candidate local-space bounding box.
    /// - `Vec3` - Reciprocal ray direction `inv_dir`.
    /// - `Vec3` - Precomputed `-origin * inv_dir`.
    /// - `f32` - Minimum valid hit distance.
    /// - `f32` - Maximum valid hit distance.
    ///
    /// # Returns
    ///
    /// - `f32` - Entry `t_near` when the slab intersects `[t_min, t_max]`, otherwise `f32::INFINITY`.
    #[cfg_attr(not(target_arch = "wasm32"), inline(always))]
    #[must_use]
    fn intersect_bounds_near_fma(
        bounds: AxisAlignedBox3D,
        inv_dir: Vec3,
        neg_oi: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> f32 {
        let bmin: Vec3 = bounds.get_min();
        let bmax: Vec3 = bounds.get_max();
        let tx1: f32 = bmin.get_x().mul_add(inv_dir.get_x(), neg_oi.get_x());
        let tx2: f32 = bmax.get_x().mul_add(inv_dir.get_x(), neg_oi.get_x());
        let mut tmin: f32 = t_min.max(tx1.min(tx2));
        let mut tmax: f32 = t_max.min(tx1.max(tx2));
        let ty1: f32 = bmin.get_y().mul_add(inv_dir.get_y(), neg_oi.get_y());
        let ty2: f32 = bmax.get_y().mul_add(inv_dir.get_y(), neg_oi.get_y());
        tmin = tmin.max(ty1.min(ty2));
        tmax = tmax.min(ty1.max(ty2));
        let tz1: f32 = bmin.get_z().mul_add(inv_dir.get_z(), neg_oi.get_z());
        let tz2: f32 = bmax.get_z().mul_add(inv_dir.get_z(), neg_oi.get_z());
        tmin = tmin.max(tz1.min(tz2));
        tmax = tmax.min(tz1.max(tz2));
        if tmax >= tmin && tmax >= 0.0 {
            tmin
        } else {
            f32::INFINITY
        }
    }

    /// Traces a possibly unnormalized local-space ray against the BLAS preserving parametric `t` across non-uniform instance transforms.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `Vec3` - Ray origin in local BLAS space.
    /// - `Vec3` - Ray direction in local BLAS space.
    /// - `Vec3` - Safe reciprocal ray direction for slab AABB testing.
    /// - `f32` - Minimum accepted parametric hit distance.
    /// - `f32` - Maximum accepted parametric hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtLocalHit>` - Closest local-space triangle intersection if any.
    #[must_use]
    pub fn trace_closest_unnormalized(
        &self,
        origin: Vec3,
        direction: Vec3,
        inv_dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtLocalHit> {
        let nodes: &[BlasNode3D] = self.get_nodes().as_slice();
        let triangles: &[RtTriangle] = self.get_triangles().as_slice();
        if nodes.is_empty() {
            return None;
        }
        let neg_oi: Vec3 = Vec3::new(
            -origin.get_x() * inv_dir.get_x(),
            -origin.get_y() * inv_dir.get_y(),
            -origin.get_z() * inv_dir.get_z(),
        );
        let root_near: f32 =
            Self::intersect_bounds_near_fma(nodes[0].get_bounds(), inv_dir, neg_oi, t_min, t_max);
        if !root_near.is_finite() {
            return None;
        }
        let mut stack: [(u32, f32); RT_BVH_STACK_CAPACITY] =
            [(0, root_near); RT_BVH_STACK_CAPACITY];
        let mut stack_len: usize = 1;
        let mut best_t: f32 = t_max;
        let mut best_tri_idx: u32 = u32::MAX;
        let mut best_u: f32 = 0.0;
        let mut best_v: f32 = 0.0;
        while stack_len > 0 {
            stack_len -= 1;
            let (node_id, node_near): (u32, f32) = stack[stack_len];
            if node_near > best_t {
                continue;
            }
            let node: BlasNode3D = nodes[node_id as usize];
            let tri_count: u32 = node.get_tri_count();
            if tri_count > 0 {
                let first: usize = node.get_first_tri() as usize;
                let last: usize = first + (tri_count as usize);
                for (offset, tri) in triangles[first..last].iter().enumerate() {
                    if let Some((hit_t, bary_u, bary_v)) =
                        intersect_triangle_moller_trumbore(origin, direction, tri, t_min, best_t)
                    {
                        best_t = hit_t;
                        best_tri_idx = (first + offset) as u32;
                        best_u = bary_u;
                        best_v = bary_v;
                    }
                }
            } else {
                let left_idx: u32 = node.get_left();
                let right_idx: u32 = node.get_right();
                let t_left: f32 = Self::intersect_bounds_near_fma(
                    nodes[left_idx as usize].get_bounds(),
                    inv_dir,
                    neg_oi,
                    t_min,
                    best_t,
                );
                let t_right: f32 = Self::intersect_bounds_near_fma(
                    nodes[right_idx as usize].get_bounds(),
                    inv_dir,
                    neg_oi,
                    t_min,
                    best_t,
                );
                let hit_left: bool = t_left <= best_t;
                let hit_right: bool = t_right <= best_t;
                if hit_left && hit_right {
                    let ((near_idx, near_t), (far_idx, far_t)): ((u32, f32), (u32, f32)) =
                        if t_left <= t_right {
                            ((left_idx, t_left), (right_idx, t_right))
                        } else {
                            ((right_idx, t_right), (left_idx, t_left))
                        };
                    if stack_len + 2 <= RT_BVH_STACK_CAPACITY {
                        stack[stack_len] = (far_idx, far_t);
                        stack[stack_len + 1] = (near_idx, near_t);
                        stack_len += 2;
                    }
                } else if hit_left && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = (left_idx, t_left);
                    stack_len += 1;
                } else if hit_right && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = (right_idx, t_right);
                    stack_len += 1;
                }
            }
        }
        if best_tri_idx == u32::MAX {
            return None;
        }
        let tri: RtTriangle = triangles[best_tri_idx as usize];
        let position: Vec3 = origin.add(direction.scale(best_t));
        Some(RtLocalHit {
            distance: best_t,
            barycentric_u: best_u,
            barycentric_v: best_v,
            position,
            geometric_normal: tri.get_geometric_normal(),
            shading_normal: tri.interpolate_normal(best_u, best_v),
            uv: tri.interpolate_uv(best_u, best_v),
            triangle_index: best_tri_idx,
            material_slot: tri.get_material_slot(),
        })
    }

    /// Tests whether a normalized local-space ray intersects any triangle in `[t_min, t_max]` with early termination.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `&Ray3D` - Local-space shadow or occlusion ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if any triangle occludes the ray interval.
    #[must_use]
    pub fn trace_any_hit(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        self.trace_any_hit_unnormalized(
            ray.get_origin(),
            ray.get_direction(),
            ray.get_inv_direction(),
            t_min,
            t_max,
        )
    }

    /// Tests whether an unnormalized local-space ray intersects any triangle in `[t_min, t_max]` with immediate exit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `Vec3` - Ray origin in local space.
    /// - `Vec3` - Ray direction in local space.
    /// - `Vec3` - Safe reciprocal ray direction.
    /// - `f32` - Minimum accepted parametric distance.
    /// - `f32` - Maximum accepted parametric distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if any triangle intersects the ray segment.
    #[must_use]
    pub fn trace_any_hit_unnormalized(
        &self,
        origin: Vec3,
        direction: Vec3,
        inv_dir: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> bool {
        let nodes: &[BlasNode3D] = self.get_nodes().as_slice();
        let triangles: &[RtTriangle] = self.get_triangles().as_slice();
        if nodes.is_empty() {
            return false;
        }
        let neg_oi: Vec3 = Vec3::new(
            -origin.get_x() * inv_dir.get_x(),
            -origin.get_y() * inv_dir.get_y(),
            -origin.get_z() * inv_dir.get_z(),
        );
        if !Self::intersect_bounds_near_fma(nodes[0].get_bounds(), inv_dir, neg_oi, t_min, t_max)
            .is_finite()
        {
            return false;
        }
        let mut stack: [u32; RT_BVH_STACK_CAPACITY] = [0; RT_BVH_STACK_CAPACITY];
        let mut stack_len: usize = 1;
        while stack_len > 0 {
            stack_len -= 1;
            let node: BlasNode3D = nodes[stack[stack_len] as usize];
            let tri_count: u32 = node.get_tri_count();
            if tri_count > 0 {
                let first: usize = node.get_first_tri() as usize;
                let last: usize = first + (tri_count as usize);
                for tri in &triangles[first..last] {
                    if intersect_triangle_moller_trumbore(origin, direction, tri, t_min, t_max)
                        .is_some()
                    {
                        return true;
                    }
                }
            } else {
                let left_idx: u32 = node.get_left();
                let right_idx: u32 = node.get_right();
                let t_left: f32 = Self::intersect_bounds_near_fma(
                    nodes[left_idx as usize].get_bounds(),
                    inv_dir,
                    neg_oi,
                    t_min,
                    t_max,
                );
                let t_right: f32 = Self::intersect_bounds_near_fma(
                    nodes[right_idx as usize].get_bounds(),
                    inv_dir,
                    neg_oi,
                    t_min,
                    t_max,
                );
                let hit_left: bool = t_left <= t_max;
                let hit_right: bool = t_right <= t_max;
                if hit_left && hit_right {
                    let (near_idx, far_idx): (u32, u32) = if t_left <= t_right {
                        (left_idx, right_idx)
                    } else {
                        (right_idx, left_idx)
                    };
                    if stack_len + 2 <= RT_BVH_STACK_CAPACITY {
                        stack[stack_len] = far_idx;
                        stack[stack_len + 1] = near_idx;
                        stack_len += 2;
                    }
                } else if hit_left && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = left_idx;
                    stack_len += 1;
                } else if hit_right && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = right_idx;
                    stack_len += 1;
                }
            }
        }
        false
    }

    /// Reference O(N) brute-force triangle intersection scanning every triangle linearly for exact BVH parity verification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `&Ray3D` - Local-space ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtLocalHit>` - Exact closest local-space triangle intersection.
    #[must_use]
    pub fn trace_closest_brute_force(
        &self,
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtLocalHit> {
        self.trace_closest_brute_force_unnormalized(
            ray.get_origin(),
            ray.get_direction(),
            t_min,
            t_max,
        )
    }

    /// Reference O(N) brute-force unnormalized-ray triangle intersection for instanced TLAS parity verification.
    ///
    /// # Arguments
    ///
    /// - `&Self` - BLAS reference.
    /// - `Vec3` - Ray origin in local space.
    /// - `Vec3` - Ray direction in local space.
    /// - `f32` - Minimum accepted parametric distance.
    /// - `f32` - Maximum accepted parametric distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtLocalHit>` - Exact closest local-space triangle intersection.
    #[must_use]
    pub fn trace_closest_brute_force_unnormalized(
        &self,
        origin: Vec3,
        direction: Vec3,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtLocalHit> {
        let triangles: &[RtTriangle] = self.get_triangles().as_slice();
        let mut best_t: f32 = t_max;
        let mut best_tri_idx: u32 = u32::MAX;
        let mut best_u: f32 = 0.0;
        let mut best_v: f32 = 0.0;
        for (idx, tri) in triangles.iter().enumerate() {
            if let Some((hit_t, bary_u, bary_v)) =
                intersect_triangle_moller_trumbore(origin, direction, tri, t_min, best_t)
            {
                best_t = hit_t;
                best_tri_idx = idx as u32;
                best_u = bary_u;
                best_v = bary_v;
            }
        }
        if best_tri_idx == u32::MAX {
            return None;
        }
        let tri: RtTriangle = triangles[best_tri_idx as usize];
        let position: Vec3 = origin.add(direction.scale(best_t));
        Some(RtLocalHit {
            distance: best_t,
            barycentric_u: best_u,
            barycentric_v: best_v,
            position,
            geometric_normal: tri.get_geometric_normal(),
            shading_normal: tri.interpolate_normal(best_u, best_v),
            uv: tri.interpolate_uv(best_u, best_v),
            triangle_index: best_tri_idx,
            material_slot: tri.get_material_slot(),
        })
    }
}

/// Transform precomputation and update helpers for `RtInstance`.
impl RtInstance {
    /// Creates an instanced BLAS reference with precomputed inverse matrix, normal matrix, and world bounding box.
    ///
    /// # Arguments
    ///
    /// - `u32` - Index of the referenced `Blas3D`.
    /// - `Mat4` - Local-to-world affine transform matrix.
    /// - `u32` - Bound material index.
    /// - `AxisAlignedBox3D` - Local-space bounding box of the referenced `Blas3D`.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready-to-trace scene instance.
    #[must_use]
    pub fn new(
        blas_id: u32,
        transform: Mat4,
        material_id: u32,
        local_bounds: AxisAlignedBox3D,
    ) -> Self {
        let inv_transform: Mat4 = transform.inverse().unwrap_or(Mat4::identity());
        let normal_matrix: [Vec3; 3] = transform.normal_matrix_3x3();
        let world_bounds: AxisAlignedBox3D = transform.transform_bounds(local_bounds);
        let det: f32 = mat4_linear_determinant(&transform);
        let determinant_sign: f32 = if det < 0.0 { -1.0 } else { 1.0 };
        Self {
            blas_id,
            transform,
            inv_transform,
            normal_matrix,
            material_id,
            world_bounds,
            visible: true,
            determinant_sign,
        }
    }

    /// Recomputes the inverse transform, normal matrix, and world bounding box for a moved or scaled instance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable instance reference.
    /// - `Mat4` - Updated local-to-world affine transform matrix.
    /// - `AxisAlignedBox3D` - Local-space bounding box of the referenced `Blas3D`.
    pub fn update_transform(&mut self, transform: Mat4, local_bounds: AxisAlignedBox3D) {
        let inv_transform: Mat4 = transform.inverse().unwrap_or(Mat4::identity());
        let normal_matrix: [Vec3; 3] = transform.normal_matrix_3x3();
        let world_bounds: AxisAlignedBox3D = transform.transform_bounds(local_bounds);
        let det: f32 = mat4_linear_determinant(&transform);
        self.set_transform(transform);
        self.set_inv_transform(inv_transform);
        self.set_normal_matrix(normal_matrix);
        self.set_world_bounds(world_bounds);
        self.set_determinant_sign(if det < 0.0 { -1.0 } else { 1.0 });
    }
}

/// Default empty top-level acceleration structure constructor for `Tlas3D`.
impl Default for Tlas3D {
    /// Creates an empty `Tlas3D`.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty TLAS.
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            instances: Vec::new(),
            instance_order: Vec::new(),
            bounds: AxisAlignedBox3D::empty(),
            refit_count: 0,
            rebuild_count: 0,
        }
    }
}

/// SAH construction, zero-alloc bottom-up refit, and instanced traversal for `Tlas3D`.
impl Tlas3D {
    /// Registers a new `RtInstance` and returns its stable caller-facing instance identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable TLAS reference.
    /// - `RtInstance` - Instance descriptor to append.
    ///
    /// # Returns
    ///
    /// - `usize` - Stable `instance_id` index.
    pub fn add_instance(&mut self, instance: RtInstance) -> usize {
        let id: usize = self.get_instances().len();
        self.get_mut_instances().push(instance);
        id
    }

    /// Updates an existing instance's transform in place so `refit()` can update bounds without rebuilding BLAS geometry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable TLAS reference.
    /// - `usize` - Stable instance identifier.
    /// - `Mat4` - New local-to-world affine transform.
    /// - `AxisAlignedBox3D` - Local bounding box of the instance's BLAS.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `instance_id` exists and was updated.
    pub fn update_instance_transform(
        &mut self,
        instance_id: usize,
        transform: Mat4,
        local_bounds: AxisAlignedBox3D,
    ) -> bool {
        if let Some(instance) = self.get_mut_instances().get_mut(instance_id) {
            instance.update_transform(transform, local_bounds);
            true
        } else {
            false
        }
    }

    /// Returns the number of registered instances.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Instance count.
    #[must_use]
    pub fn instance_count(&self) -> usize {
        self.get_instances().len()
    }

    /// Returns the number of built TLAS BVH nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Node count.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.get_nodes().len()
    }

    /// Returns `true` when the TLAS contains no built nodes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the TLAS is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.get_nodes().is_empty()
    }

    /// Rebuilds the SAH top-level BVH over all visible instances while keeping `instances` indices stable.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable TLAS reference.
    pub fn rebuild(&mut self) {
        let Self {
            nodes,
            instances,
            instance_order,
            bounds,
            rebuild_count,
            ..
        } = self;
        nodes.clear();
        instance_order.clear();
        for (idx, inst) in instances.iter().enumerate() {
            if inst.get_visible() {
                instance_order.push(idx as u32);
            }
        }
        if instance_order.is_empty() {
            *bounds = AxisAlignedBox3D::empty();
            *rebuild_count += 1;
            return;
        }
        let order_len: usize = instance_order.len();
        nodes.reserve(order_len * 2);
        let root_idx: u32 =
            Self::build_tlas_recursive(nodes, instances, instance_order, 0, order_len);
        *bounds = nodes
            .get(root_idx as usize)
            .map_or(AxisAlignedBox3D::empty(), |node: &TlasNode3D| {
                node.get_bounds()
            });
        *rebuild_count += 1;
    }

    /// Performs an O(N) zero-allocation bottom-up bounding box refit over the existing TLAS topology.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable TLAS reference.
    pub fn refit(&mut self) {
        let visible_count: usize = self
            .get_instances()
            .iter()
            .filter(|inst: &&RtInstance| inst.get_visible())
            .count();
        if self.get_nodes().is_empty() || self.get_instance_order().len() != visible_count {
            self.rebuild();
            return;
        }
        let Self {
            nodes,
            instances,
            instance_order,
            bounds,
            refit_count,
            ..
        } = self;
        let node_count: usize = nodes.len();
        for idx in (0..node_count).rev() {
            let inst_count: u32 = nodes[idx].get_instance_count();
            if inst_count > 0 {
                let first: usize = nodes[idx].get_first_instance() as usize;
                let last: usize = first + (inst_count as usize);
                let mut leaf_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                for &inst_id in &instance_order[first..last] {
                    leaf_bounds.expand_box(instances[inst_id as usize].get_world_bounds());
                }
                nodes[idx].set_bounds(leaf_bounds);
            } else {
                let left_idx: usize = nodes[idx].get_left() as usize;
                let right_idx: usize = nodes[idx].get_right() as usize;
                let mut merged: AxisAlignedBox3D = nodes[left_idx].get_bounds();
                merged.expand_box(nodes[right_idx].get_bounds());
                nodes[idx].set_bounds(merged);
            }
        }
        *bounds = nodes[0].get_bounds();
        *refit_count += 1;
    }

    /// Recursively constructs a SAH-binned TLAS subtree partitioning `instance_order[start..end]`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<TlasNode3D>` - Destination TLAS node buffer.
    /// - `&[RtInstance]` - Stable instance array.
    /// - `&mut [u32]` - Mutable instance index indirection slice.
    /// - `usize` - Inclusive start index.
    /// - `usize` - Exclusive end index.
    ///
    /// # Returns
    ///
    /// - `u32` - Index of the created `TlasNode3D`.
    fn build_tlas_recursive(
        nodes: &mut Vec<TlasNode3D>,
        instances: &[RtInstance],
        instance_order: &mut [u32],
        start: usize,
        end: usize,
    ) -> u32 {
        let mut node_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        let mut centroid_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
        for &inst_id in &instance_order[start..end] {
            let wb: AxisAlignedBox3D = instances[inst_id as usize].get_world_bounds();
            node_bounds.expand_box(wb);
            centroid_bounds.expand_point(wb.center());
        }
        let node_idx: u32 = nodes.len() as u32;
        let count: usize = end - start;
        nodes.push(TlasNode3D {
            bounds: node_bounds,
            left: 0,
            right: 0,
            first_instance: start as u32,
            instance_count: count as u32,
        });
        if count <= RT_TLAS_LEAF_MAX_INSTANCES {
            return node_idx;
        }
        let parent_area: f32 = node_bounds.surface_area().max(RT_EPSILON);
        let leaf_cost: f32 = count as f32;
        let mut best_cost: f32 = f32::INFINITY;
        let mut best_axis: usize = 0;
        let mut best_split_pos: f32 = 0.0;
        let mut found_sah: bool = false;
        for axis in 0..3 {
            let c_min: f32 = vec3_axis(centroid_bounds.get_min(), axis);
            let c_max: f32 = vec3_axis(centroid_bounds.get_max(), axis);
            let span: f32 = c_max - c_min;
            if span <= RT_EPSILON {
                continue;
            }
            let mut bins: [SahBin; RT_SAH_BIN_COUNT] = [SahBin::default(); RT_SAH_BIN_COUNT];
            let scale: f32 = (RT_SAH_BIN_COUNT as f32) / span;
            for &inst_id in &instance_order[start..end] {
                let wb: AxisAlignedBox3D = instances[inst_id as usize].get_world_bounds();
                let raw_bin: usize = ((vec3_axis(wb.center(), axis) - c_min) * scale) as usize;
                let bin_idx: usize = raw_bin.min(RT_SAH_BIN_COUNT - 1);
                let mut bin_bounds: AxisAlignedBox3D = bins[bin_idx].get_bounds();
                bin_bounds.expand_box(wb);
                bins[bin_idx].set_bounds(bin_bounds);
                let next_count: u32 = bins[bin_idx].get_count() + 1;
                bins[bin_idx].set_count(next_count);
            }
            let mut left_area: [f32; RT_SAH_BIN_COUNT - 1] = [0.0; RT_SAH_BIN_COUNT - 1];
            let mut left_count: [u32; RT_SAH_BIN_COUNT - 1] = [0; RT_SAH_BIN_COUNT - 1];
            let mut acc_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut acc_count: u32 = 0;
            for split_idx in 0..(RT_SAH_BIN_COUNT - 1) {
                acc_bounds.expand_box(bins[split_idx].get_bounds());
                acc_count += bins[split_idx].get_count();
                left_area[split_idx] = acc_bounds.surface_area();
                left_count[split_idx] = acc_count;
            }
            let mut right_bounds: AxisAlignedBox3D = AxisAlignedBox3D::empty();
            let mut right_count: u32 = 0;
            for split_idx in (0..(RT_SAH_BIN_COUNT - 1)).rev() {
                right_bounds.expand_box(bins[split_idx + 1].get_bounds());
                right_count += bins[split_idx + 1].get_count();
                let l_cnt: u32 = left_count[split_idx];
                if l_cnt == 0 || right_count == 0 {
                    continue;
                }
                let cost: f32 = 0.5
                    + ((left_area[split_idx] * (l_cnt as f32))
                        + (right_bounds.surface_area() * (right_count as f32)))
                        / parent_area;
                if cost < best_cost {
                    best_cost = cost;
                    best_axis = axis;
                    best_split_pos =
                        c_min + ((split_idx + 1) as f32) * (span / (RT_SAH_BIN_COUNT as f32));
                    found_sah = true;
                }
            }
        }
        let mut mid: usize = if found_sah && best_cost < leaf_cost {
            Self::partition_instances(
                instances,
                instance_order,
                start,
                end,
                best_axis,
                best_split_pos,
            )
        } else {
            let extent: Vec3 = centroid_bounds.get_max().sub(centroid_bounds.get_min());
            let fallback_axis: usize =
                if extent.get_x() >= extent.get_y() && extent.get_x() >= extent.get_z() {
                    0
                } else if extent.get_y() >= extent.get_z() {
                    1
                } else {
                    2
                };
            let split_mid: f32 = (vec3_axis(centroid_bounds.get_min(), fallback_axis)
                + vec3_axis(centroid_bounds.get_max(), fallback_axis))
                * 0.5;
            Self::partition_instances(
                instances,
                instance_order,
                start,
                end,
                fallback_axis,
                split_mid,
            )
        };
        if mid == start || mid == end {
            mid = start + count / 2;
        }
        let left_idx: u32 =
            Self::build_tlas_recursive(nodes, instances, instance_order, start, mid);
        let right_idx: u32 = Self::build_tlas_recursive(nodes, instances, instance_order, mid, end);
        if let Some(node_ref) = nodes.get_mut(node_idx as usize) {
            node_ref.set_left(left_idx);
            node_ref.set_right(right_idx);
            node_ref.set_instance_count(0);
        }
        node_idx
    }

    /// Partitions `instance_order[start..end]` in place around `split_pos` along `axis`.
    ///
    /// # Arguments
    ///
    /// - `&[RtInstance]` - Stable instance array.
    /// - `&mut [u32]` - Mutable instance index indirection slice.
    /// - `usize` - Inclusive start index.
    /// - `usize` - Exclusive end index.
    /// - `usize` - Split axis (`0`, `1`, or `2`).
    /// - `f32` - Split coordinate along `axis`.
    ///
    /// # Returns
    ///
    /// - `usize` - Partition midpoint index.
    fn partition_instances(
        instances: &[RtInstance],
        instance_order: &mut [u32],
        start: usize,
        end: usize,
        axis: usize,
        split_pos: f32,
    ) -> usize {
        let mut left: usize = start;
        let mut right: usize = end;
        while left < right {
            let center: Vec3 = instances[instance_order[left] as usize]
                .get_world_bounds()
                .center();
            if vec3_axis(center, axis) < split_pos {
                left += 1;
            } else {
                right -= 1;
                instance_order.swap(left, right);
            }
        }
        left
    }

    /// Intersects a single instanced BLAS and transforms the closest hit back into world space.
    ///
    /// # Arguments
    ///
    /// - `u32` - Instance index.
    /// - `RtInstance` - Instance descriptor.
    /// - `&[Blas3D]` - Scene BLAS table.
    /// - `&Ray3D` - World-space ray.
    /// - `f32` - Minimum accepted distance.
    /// - `f32` - Maximum accepted distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtHit>` - World-space intersection if hit.
    fn intersect_instance(
        instance_id: u32,
        instance: RtInstance,
        blas_list: &[Blas3D],
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtHit> {
        if !instance.get_visible() {
            return None;
        }
        let blas: &Blas3D = blas_list.get(instance.get_blas_id() as usize)?;
        let inv: Mat4 = instance.get_inv_transform();
        let local_origin: Vec3 = inv.mul_point3(ray.get_origin());
        let local_dir: Vec3 = inv.mul_vec3(ray.get_direction());
        let local_inv_dir: Vec3 = Ray3D::safe_inv_vec(local_dir);
        let local_hit: RtLocalHit =
            blas.trace_closest_unnormalized(local_origin, local_dir, local_inv_dir, t_min, t_max)?;
        let normal_mat: [Vec3; 3] = instance.get_normal_matrix();
        let world_geom_n: Vec3 =
            Mat4::transform_normal_with_basis(local_hit.get_geometric_normal(), normal_mat);
        let world_shade_n: Vec3 =
            Mat4::transform_normal_with_basis(local_hit.get_shading_normal(), normal_mat);
        let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
            orient_hit_normals(ray.get_direction(), world_geom_n, world_shade_n);
        let world_point: Vec3 = ray
            .get_origin()
            .add(ray.get_direction().scale(local_hit.get_distance()));
        Some(RtHit {
            distance: local_hit.get_distance(),
            point: world_point,
            geometric_normal: geom_n,
            shading_normal: shade_n,
            uv: local_hit.get_uv(),
            material_id: instance.get_material_id(),
            instance_id,
            primitive_index: local_hit.get_triangle_index(),
            front_face,
        })
    }

    /// Traces a world-space ray through the TLAS and referenced `Blas3D` structures using zero-alloc iterative traversal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    /// - `&[Blas3D]` - Scene BLAS array indexed by `RtInstance::blas_id`.
    /// - `&Ray3D` - World-space normalized ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtHit>` - Closest world-space hit across all visible instances.
    #[must_use]
    pub fn trace_closest(
        &self,
        blas_list: &[Blas3D],
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtHit> {
        let nodes: &[TlasNode3D] = self.get_nodes().as_slice();
        let instances: &[RtInstance] = self.get_instances().as_slice();
        let order: &[u32] = self.get_instance_order().as_slice();
        if nodes.is_empty() {
            return None;
        }
        let origin: Vec3 = ray.get_origin();
        let inv_dir: Vec3 = ray.get_inv_direction();
        if !nodes[0]
            .get_bounds()
            .intersect_ray_near(origin, inv_dir, t_min, t_max)
            .is_finite()
        {
            return None;
        }
        let mut stack: [u32; RT_BVH_STACK_CAPACITY] = [0; RT_BVH_STACK_CAPACITY];
        let mut stack_len: usize = 1;
        let mut best_t: f32 = t_max;
        let mut best_hit: Option<RtHit> = None;
        while stack_len > 0 {
            stack_len -= 1;
            let node: TlasNode3D = nodes[stack[stack_len] as usize];
            let inst_count: u32 = node.get_instance_count();
            if inst_count > 0 {
                let first: usize = node.get_first_instance() as usize;
                let last: usize = first + (inst_count as usize);
                for &inst_id in &order[first..last] {
                    let inst: RtInstance = instances[inst_id as usize];
                    if !inst
                        .get_world_bounds()
                        .intersect_ray_near(origin, inv_dir, t_min, best_t)
                        .is_finite()
                    {
                        continue;
                    }
                    if let Some(hit) =
                        Self::intersect_instance(inst_id, inst, blas_list, ray, t_min, best_t)
                    {
                        best_t = hit.get_distance();
                        best_hit = Some(hit);
                    }
                }
            } else {
                let left_idx: u32 = node.get_left();
                let right_idx: u32 = node.get_right();
                let t_left: f32 = nodes[left_idx as usize]
                    .get_bounds()
                    .intersect_ray_near(origin, inv_dir, t_min, best_t);
                let t_right: f32 = nodes[right_idx as usize]
                    .get_bounds()
                    .intersect_ray_near(origin, inv_dir, t_min, best_t);
                let hit_left: bool = t_left.is_finite() && t_left <= best_t;
                let hit_right: bool = t_right.is_finite() && t_right <= best_t;
                if hit_left && hit_right {
                    let (near_idx, far_idx): (u32, u32) = if t_left <= t_right {
                        (left_idx, right_idx)
                    } else {
                        (right_idx, left_idx)
                    };
                    if stack_len + 2 <= RT_BVH_STACK_CAPACITY {
                        stack[stack_len] = far_idx;
                        stack[stack_len + 1] = near_idx;
                        stack_len += 2;
                    }
                } else if hit_left && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = left_idx;
                    stack_len += 1;
                } else if hit_right && stack_len < RT_BVH_STACK_CAPACITY {
                    stack[stack_len] = right_idx;
                    stack_len += 1;
                }
            }
        }
        best_hit
    }

    /// Tests whether a world-space shadow or occlusion ray hits any visible instance in `[t_min, t_max]` with early exit.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    /// - `&[Blas3D]` - Scene BLAS table.
    /// - `&Ray3D` - World-space ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if any triangle in any visible instance occludes the ray.
    #[must_use]
    pub fn trace_any_hit(&self, blas_list: &[Blas3D], ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        let nodes: &[TlasNode3D] = self.get_nodes().as_slice();
        let instances: &[RtInstance] = self.get_instances().as_slice();
        let order: &[u32] = self.get_instance_order().as_slice();
        if nodes.is_empty() {
            return false;
        }
        let origin: Vec3 = ray.get_origin();
        let inv_dir: Vec3 = ray.get_inv_direction();
        if !nodes[0]
            .get_bounds()
            .intersect_ray_near(origin, inv_dir, t_min, t_max)
            .is_finite()
        {
            return false;
        }
        let mut stack: [u32; RT_BVH_STACK_CAPACITY] = [0; RT_BVH_STACK_CAPACITY];
        let mut stack_len: usize = 1;
        while stack_len > 0 {
            stack_len -= 1;
            let node: TlasNode3D = nodes[stack[stack_len] as usize];
            let inst_count: u32 = node.get_instance_count();
            if inst_count > 0 {
                let first: usize = node.get_first_instance() as usize;
                let last: usize = first + (inst_count as usize);
                for &inst_id in &order[first..last] {
                    let inst: RtInstance = instances[inst_id as usize];
                    if !inst.get_visible() {
                        continue;
                    }
                    if !inst
                        .get_world_bounds()
                        .intersect_ray_near(origin, inv_dir, t_min, t_max)
                        .is_finite()
                    {
                        continue;
                    }
                    if let Some(blas) = blas_list.get(inst.get_blas_id() as usize) {
                        let inv: Mat4 = inst.get_inv_transform();
                        let local_origin: Vec3 = inv.mul_point3(origin);
                        let local_dir: Vec3 = inv.mul_vec3(ray.get_direction());
                        let local_inv_dir: Vec3 = Ray3D::safe_inv_vec(local_dir);
                        if blas.trace_any_hit_unnormalized(
                            local_origin,
                            local_dir,
                            local_inv_dir,
                            t_min,
                            t_max,
                        ) {
                            return true;
                        }
                    }
                }
            } else {
                let left_idx: u32 = node.get_left();
                let right_idx: u32 = node.get_right();
                if nodes[left_idx as usize]
                    .get_bounds()
                    .intersect_ray_near(origin, inv_dir, t_min, t_max)
                    .is_finite()
                    && stack_len < RT_BVH_STACK_CAPACITY
                {
                    stack[stack_len] = left_idx;
                    stack_len += 1;
                }
                if nodes[right_idx as usize]
                    .get_bounds()
                    .intersect_ray_near(origin, inv_dir, t_min, t_max)
                    .is_finite()
                    && stack_len < RT_BVH_STACK_CAPACITY
                {
                    stack[stack_len] = right_idx;
                    stack_len += 1;
                }
            }
        }
        false
    }

    /// Reference O(N * M) brute-force intersection scanning every visible instance and triangle for exact TLAS/BLAS parity testing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - TLAS reference.
    /// - `&[Blas3D]` - Scene BLAS table.
    /// - `&Ray3D` - World-space ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `Option<RtHit>` - Exact closest world-space hit.
    #[must_use]
    pub fn trace_closest_brute_force(
        &self,
        blas_list: &[Blas3D],
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
    ) -> Option<RtHit> {
        let mut best_t: f32 = t_max;
        let mut best_hit: Option<RtHit> = None;
        for (inst_idx, &inst) in self.get_instances().iter().enumerate() {
            if !inst.get_visible() {
                continue;
            }
            let blas: &Blas3D = match blas_list.get(inst.get_blas_id() as usize) {
                Some(b) => b,
                None => continue,
            };
            let inv: Mat4 = inst.get_inv_transform();
            let local_origin: Vec3 = inv.mul_point3(ray.get_origin());
            let local_dir: Vec3 = inv.mul_vec3(ray.get_direction());
            if let Some(local_hit) =
                blas.trace_closest_brute_force_unnormalized(local_origin, local_dir, t_min, best_t)
            {
                let normal_mat: [Vec3; 3] = inst.get_normal_matrix();
                let world_geom_n: Vec3 =
                    Mat4::transform_normal_with_basis(local_hit.get_geometric_normal(), normal_mat);
                let world_shade_n: Vec3 =
                    Mat4::transform_normal_with_basis(local_hit.get_shading_normal(), normal_mat);
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(ray.get_direction(), world_geom_n, world_shade_n);
                let world_point: Vec3 = ray
                    .get_origin()
                    .add(ray.get_direction().scale(local_hit.get_distance()));
                best_t = local_hit.get_distance();
                best_hit = Some(RtHit {
                    distance: local_hit.get_distance(),
                    point: world_point,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: local_hit.get_uv(),
                    material_id: inst.get_material_id(),
                    instance_id: inst_idx as u32,
                    primitive_index: local_hit.get_triangle_index(),
                    front_face,
                });
            }
        }
        best_hit
    }
}

/// Analytic ray-primitive intersection and bounding box evaluation for `RtPrimitive`.
impl RtPrimitive {
    /// Intersects a world-space ray against this analytic primitive within `[t_min, t_max]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Primitive reference.
    /// - `&Ray3D` - World-space normalized ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    /// - `u32` - Primitive table index recorded on the hit.
    ///
    /// # Returns
    ///
    /// - `Option<RtHit>` - Analytic intersection hit if any.
    #[must_use]
    pub fn intersect(
        &self,
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
        primitive_index: u32,
    ) -> Option<RtHit> {
        let origin: Vec3 = ray.get_origin();
        let dir: Vec3 = ray.get_direction();
        let mat_id: u32 = self.get_material_id();
        match self.get_shape() {
            RtPrimitiveShape::Sphere { center, radius } => {
                let r: f32 = radius.abs();
                if r <= RT_EPSILON {
                    return None;
                }
                let oc: Vec3 = origin.sub(center);
                let b: f32 = oc.dot(dir);
                let c: f32 = oc.dot(oc) - r * r;
                let disc: f32 = b * b - c;
                if disc < 0.0 {
                    return None;
                }
                let sqrt_d: f32 = disc.sqrt();
                let mut root: f32 = -b - sqrt_d;
                if root < t_min || root > t_max {
                    root = -b + sqrt_d;
                    if root < t_min || root > t_max {
                        return None;
                    }
                }
                let point: Vec3 = origin.add(dir.scale(root));
                let outward: Vec3 = point.sub(center).scale(1.0 / r).normalize();
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, outward, outward);
                let u: f32 = 0.5 + outward.get_z().atan2(outward.get_x()) / TAU;
                let v: f32 = 0.5 - outward.get_y().clamp(-1.0, 1.0).asin() / PI;
                Some(RtHit {
                    distance: root,
                    point,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: Vec2::new(u, v),
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
            RtPrimitiveShape::Plane {
                point: plane_pt,
                normal,
            } => {
                let n: Vec3 = normal.normalize();
                let denom: f32 = n.dot(dir);
                if denom.abs() < RT_EPSILON {
                    return None;
                }
                let dist: f32 = plane_pt.sub(origin).dot(n) / denom;
                if !dist.is_finite() {
                    return None;
                }
                if dist < t_min || dist > t_max {
                    return None;
                }
                let hit_pt: Vec3 = origin.add(dir.scale(dist));
                let (tangent, bitangent): (Vec3, Vec3) = build_orthonormal_basis(n);
                let rel: Vec3 = hit_pt.sub(plane_pt);
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, n, n);
                Some(RtHit {
                    distance: dist,
                    point: hit_pt,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: Vec2::new(rel.dot(tangent), rel.dot(bitangent)),
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
            RtPrimitiveShape::Box { min, max } => {
                let inv: Vec3 = ray.get_inv_direction();
                let tx1: f32 = (min.get_x() - origin.get_x()) * inv.get_x();
                let tx2: f32 = (max.get_x() - origin.get_x()) * inv.get_x();
                let tx_min: f32 = tx1.min(tx2);
                let tx_max: f32 = tx1.max(tx2);
                let ty1: f32 = (min.get_y() - origin.get_y()) * inv.get_y();
                let ty2: f32 = (max.get_y() - origin.get_y()) * inv.get_y();
                let ty_min: f32 = ty1.min(ty2);
                let ty_max: f32 = ty1.max(ty2);
                let tz1: f32 = (min.get_z() - origin.get_z()) * inv.get_z();
                let tz2: f32 = (max.get_z() - origin.get_z()) * inv.get_z();
                let tz_min: f32 = tz1.min(tz2);
                let tz_max: f32 = tz1.max(tz2);
                let t_enter: f32 = tx_min.max(ty_min).max(tz_min);
                let t_exit: f32 = tx_max.min(ty_max).min(tz_max);
                if t_exit < t_enter {
                    return None;
                }
                if t_exit < t_min || t_enter > t_max {
                    return None;
                }
                let (hit_t, is_enter): (f32, bool) = if t_enter >= t_min {
                    (t_enter, true)
                } else if t_exit <= t_max {
                    (t_exit, false)
                } else {
                    return None;
                };
                let hit_pt: Vec3 = origin.add(dir.scale(hit_t));
                let size: Vec3 = max.sub(min);
                let sx: f32 = size.get_x().max(RT_EPSILON);
                let sy: f32 = size.get_y().max(RT_EPSILON);
                let sz: f32 = size.get_z().max(RT_EPSILON);
                let outward: Vec3 = if is_enter {
                    if t_enter == tx_min {
                        Vec3::new(if dir.get_x() > 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0)
                    } else if t_enter == ty_min {
                        Vec3::new(0.0, if dir.get_y() > 0.0 { -1.0 } else { 1.0 }, 0.0)
                    } else {
                        Vec3::new(0.0, 0.0, if dir.get_z() > 0.0 { -1.0 } else { 1.0 })
                    }
                } else if t_exit == tx_max {
                    Vec3::new(if dir.get_x() > 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0)
                } else if t_exit == ty_max {
                    Vec3::new(0.0, if dir.get_y() > 0.0 { 1.0 } else { -1.0 }, 0.0)
                } else {
                    Vec3::new(0.0, 0.0, if dir.get_z() > 0.0 { 1.0 } else { -1.0 })
                };
                let (u, v): (f32, f32) = if outward.get_x().abs() > 0.5 {
                    (
                        (hit_pt.get_z() - min.get_z()) / sz,
                        (hit_pt.get_y() - min.get_y()) / sy,
                    )
                } else if outward.get_y().abs() > 0.5 {
                    (
                        (hit_pt.get_x() - min.get_x()) / sx,
                        (hit_pt.get_z() - min.get_z()) / sz,
                    )
                } else {
                    (
                        (hit_pt.get_x() - min.get_x()) / sx,
                        (hit_pt.get_y() - min.get_y()) / sy,
                    )
                };
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, outward, outward);
                Some(RtHit {
                    distance: hit_t,
                    point: hit_pt,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: Vec2::new(u.clamp(0.0, 1.0), v.clamp(0.0, 1.0)),
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
            RtPrimitiveShape::Disk {
                center,
                normal,
                radius,
            } => {
                let r: f32 = radius.abs();
                if r <= RT_EPSILON {
                    return None;
                }
                let n: Vec3 = normal.normalize();
                let denom: f32 = n.dot(dir);
                if denom.abs() < RT_EPSILON {
                    return None;
                }
                let dist: f32 = center.sub(origin).dot(n) / denom;
                if !dist.is_finite() {
                    return None;
                }
                if dist < t_min || dist > t_max {
                    return None;
                }
                let hit_pt: Vec3 = origin.add(dir.scale(dist));
                let offset: Vec3 = hit_pt.sub(center);
                if offset.length_sq() > r * r {
                    return None;
                }
                let (tangent, bitangent): (Vec3, Vec3) = build_orthonormal_basis(n);
                let u: f32 = (offset.dot(tangent) / (2.0 * r) + 0.5).clamp(0.0, 1.0);
                let v: f32 = (offset.dot(bitangent) / (2.0 * r) + 0.5).clamp(0.0, 1.0);
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, n, n);
                Some(RtHit {
                    distance: dist,
                    point: hit_pt,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: Vec2::new(u, v),
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
            RtPrimitiveShape::Quad {
                corner,
                edge_u,
                edge_v,
            } => {
                let cross_uv: Vec3 = edge_u.cross(edge_v);
                let area_sq: f32 = cross_uv.length_sq();
                if area_sq <= RT_EPSILON * RT_EPSILON {
                    return None;
                }
                let n: Vec3 = cross_uv.scale(1.0 / area_sq.sqrt());
                let denom: f32 = n.dot(dir);
                if denom.abs() < RT_EPSILON {
                    return None;
                }
                let dist: f32 = corner.sub(origin).dot(n) / denom;
                if !dist.is_finite() {
                    return None;
                }
                if dist < t_min || dist > t_max {
                    return None;
                }
                let hit_pt: Vec3 = origin.add(dir.scale(dist));
                let rel: Vec3 = hit_pt.sub(corner);
                let w_vec: Vec3 = cross_uv.scale(1.0 / area_sq);
                let alpha: f32 = w_vec.dot(rel.cross(edge_v));
                let beta: f32 = w_vec.dot(edge_u.cross(rel));
                if !(0.0..=1.0).contains(&alpha) || !(0.0..=1.0).contains(&beta) {
                    return None;
                }
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, n, n);
                Some(RtHit {
                    distance: dist,
                    point: hit_pt,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: Vec2::new(alpha, beta),
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
            RtPrimitiveShape::Cylinder {
                center,
                radius,
                half_height,
                capped,
            } => {
                let r: f32 = radius.abs();
                let hh: f32 = half_height.abs();
                if r <= RT_EPSILON || hh <= RT_EPSILON {
                    return None;
                }
                let rel_o: Vec3 = origin.sub(center);
                let ox: f32 = rel_o.get_x();
                let oy: f32 = rel_o.get_y();
                let oz: f32 = rel_o.get_z();
                let dx: f32 = dir.get_x();
                let dy: f32 = dir.get_y();
                let dz: f32 = dir.get_z();
                let mut best_t: f32 = t_max;
                let mut best_outward: Vec3 = Vec3::new(0.0, 1.0, 0.0);
                let mut best_uv: Vec2 = Vec2::zero();
                let mut found: bool = false;
                let a: f32 = dx * dx + dz * dz;
                if a > RT_EPSILON {
                    let half_b: f32 = ox * dx + oz * dz;
                    let c: f32 = ox * ox + oz * oz - r * r;
                    let disc: f32 = half_b * half_b - a * c;
                    if disc >= 0.0 {
                        let sqrt_d: f32 = disc.sqrt();
                        let roots: [f32; 2] = [(-half_b - sqrt_d) / a, (-half_b + sqrt_d) / a];
                        for root in roots {
                            if root >= t_min && root < best_t {
                                let y_local: f32 = oy + root * dy;
                                if y_local >= -hh && y_local <= hh {
                                    let hx: f32 = ox + root * dx;
                                    let hz: f32 = oz + root * dz;
                                    best_t = root;
                                    best_outward = Vec3::new(hx / r, 0.0, hz / r).normalize();
                                    let u: f32 = 0.5 + hz.atan2(hx) / TAU;
                                    let v: f32 = ((y_local + hh) / (2.0 * hh)).clamp(0.0, 1.0);
                                    best_uv = Vec2::new(u, v);
                                    found = true;
                                }
                            }
                        }
                    }
                }
                if capped && dy.abs() > RT_EPSILON {
                    let cap_planes: [(f32, f32); 2] = [(hh, 1.0), (-hh, -1.0)];
                    for (cap_y, sign_y) in cap_planes {
                        let cap_t: f32 = (cap_y - oy) / dy;
                        if cap_t >= t_min && cap_t < best_t {
                            let hx: f32 = ox + cap_t * dx;
                            let hz: f32 = oz + cap_t * dz;
                            if hx * hx + hz * hz <= r * r {
                                best_t = cap_t;
                                best_outward = Vec3::new(0.0, sign_y, 0.0);
                                best_uv = Vec2::new(
                                    (hx / (2.0 * r) + 0.5).clamp(0.0, 1.0),
                                    (hz / (2.0 * r) + 0.5).clamp(0.0, 1.0),
                                );
                                found = true;
                            }
                        }
                    }
                }
                if !found {
                    return None;
                }
                let hit_pt: Vec3 = origin.add(dir.scale(best_t));
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, best_outward, best_outward);
                Some(RtHit {
                    distance: best_t,
                    point: hit_pt,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv: best_uv,
                    material_id: mat_id,
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                })
            }
        }
    }

    /// Tests whether a world-space ray intersects this analytic primitive within `[t_min, t_max]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Primitive reference.
    /// - `&Ray3D` - World-space ray.
    /// - `f32` - Minimum accepted distance.
    /// - `f32` - Maximum accepted distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the primitive occludes the ray interval.
    #[must_use]
    pub fn any_hit(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        self.intersect(ray, t_min, t_max, 0).is_some()
    }

    /// Computes a conservative world-space bounding box enclosing this analytic primitive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Primitive reference.
    ///
    /// # Returns
    ///
    /// - `AxisAlignedBox3D` - Enclosing world-space bounding box.
    #[must_use]
    pub fn bounds(&self) -> AxisAlignedBox3D {
        match self.get_shape() {
            RtPrimitiveShape::Sphere { center, radius } => {
                let r: Vec3 = Vec3::splat(radius.abs());
                AxisAlignedBox3D::new(center.sub(r), center.add(r))
            }
            RtPrimitiveShape::Plane { .. } => {
                AxisAlignedBox3D::new(Vec3::splat(-1e5), Vec3::splat(1e5))
            }
            RtPrimitiveShape::Box { min, max } => AxisAlignedBox3D::new(min.min(max), min.max(max)),
            RtPrimitiveShape::Disk { center, radius, .. } => {
                let r: Vec3 = Vec3::splat(radius.abs());
                AxisAlignedBox3D::new(center.sub(r), center.add(r))
            }
            RtPrimitiveShape::Quad {
                corner,
                edge_u,
                edge_v,
            } => {
                let mut bbox: AxisAlignedBox3D = AxisAlignedBox3D::empty();
                bbox.expand_point(corner);
                bbox.expand_point(corner.add(edge_u));
                bbox.expand_point(corner.add(edge_v));
                bbox.expand_point(corner.add(edge_u).add(edge_v));
                bbox
            }
            RtPrimitiveShape::Cylinder {
                center,
                radius,
                half_height,
                ..
            } => {
                let r: f32 = radius.abs();
                let hh: f32 = half_height.abs();
                let ext: Vec3 = Vec3::new(r, hh, r);
                AxisAlignedBox3D::new(center.sub(ext), center.add(ext))
            }
        }
    }
}

/// Default empty SDF sphere tracer constructor for `SdfSphereTracer`.
impl Default for SdfSphereTracer {
    /// Creates an empty `SdfSphereTracer` with empty bounds and default marching parameters.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty sphere tracer.
    fn default() -> Self {
        Self::new(0, AxisAlignedBox3D::empty())
    }
}

/// Lipschitz sphere-tracing, CSG evaluation, and central-difference normal estimation for `SdfSphereTracer`.
impl SdfSphereTracer {
    /// Creates an empty `SdfSphereTracer` bound to `material_id` and culling `bounds`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Material index assigned to hits on this implicit surface.
    /// - `AxisAlignedBox3D` - Conservative world-space bounding box enclosing the SDF.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured sphere tracer ready for SDF ops.
    #[must_use]
    pub fn new(material_id: u32, bounds: AxisAlignedBox3D) -> Self {
        Self {
            ops: Vec::new(),
            root_index: 0,
            material_id,
            bounds,
            max_steps: RT_SDF_DEFAULT_MAX_STEPS,
            hit_epsilon: RT_SDF_DEFAULT_EPSILON,
            normal_epsilon: RT_SDF_NORMAL_EPSILON,
            max_distance: RT_SDF_DEFAULT_MAX_DISTANCE,
            lipschitz_factor: 1.0,
        }
    }

    /// Appends an `RtSdfOp` node, updates `root_index` to the new node, and returns its node index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable sphere tracer reference.
    /// - `RtSdfOp` - SDF primitive or CSG combinator node.
    ///
    /// # Returns
    ///
    /// - `u32` - Node index inside `ops`.
    pub fn push_op(&mut self, op: RtSdfOp) -> u32 {
        let idx: u32 = self.get_ops().len() as u32;
        self.get_mut_ops().push(op);
        self.set_root_index(idx);
        idx
    }

    /// Evaluates the signed distance field at `point` using a zero-allocation iterative fixed-stack evaluator.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sphere tracer reference.
    /// - `Vec3` - Query position in world space.
    ///
    /// # Returns
    ///
    /// - `f32` - Signed distance (`< 0` inside, `0` on surface, `> 0` outside).
    #[must_use]
    pub fn evaluate_distance(&self, point: Vec3) -> f32 {
        let ops: &[RtSdfOp] = self.get_ops().as_slice();
        let root: usize = self.get_root_index() as usize;
        if root >= ops.len() {
            return f32::INFINITY;
        }
        let mut visit_stack: [(u32, bool); RT_SDF_EVAL_STACK_CAPACITY] =
            [(0, false); RT_SDF_EVAL_STACK_CAPACITY];
        let mut visit_len: usize = 1;
        visit_stack[0] = (root as u32, false);
        let mut val_stack: [f32; RT_SDF_EVAL_STACK_CAPACITY] = [0.0; RT_SDF_EVAL_STACK_CAPACITY];
        let mut val_len: usize = 0;
        while visit_len > 0 {
            visit_len -= 1;
            let (node_idx, expanded): (u32, bool) = visit_stack[visit_len];
            let op: RtSdfOp = match ops.get(node_idx as usize) {
                Some(&found) => found,
                None => return f32::INFINITY,
            };
            match op {
                RtSdfOp::Sphere { center, radius } => {
                    if val_len < RT_SDF_EVAL_STACK_CAPACITY {
                        val_stack[val_len] = point.sub(center).length() - radius.abs();
                        val_len += 1;
                    }
                }
                RtSdfOp::Box {
                    center,
                    half_extents,
                    rounding,
                } => {
                    let rel: Vec3 = point.sub(center);
                    let qx: f32 = rel.get_x().abs() - half_extents.get_x().abs();
                    let qy: f32 = rel.get_y().abs() - half_extents.get_y().abs();
                    let qz: f32 = rel.get_z().abs() - half_extents.get_z().abs();
                    let out_len: f32 = Vec3::new(qx.max(0.0), qy.max(0.0), qz.max(0.0)).length();
                    let in_dist: f32 = qx.max(qy.max(qz)).min(0.0);
                    if val_len < RT_SDF_EVAL_STACK_CAPACITY {
                        val_stack[val_len] = out_len + in_dist - rounding.max(0.0);
                        val_len += 1;
                    }
                }
                RtSdfOp::Torus {
                    center,
                    major_radius,
                    minor_radius,
                } => {
                    let rel: Vec3 = point.sub(center);
                    let qx: f32 = (rel.get_x() * rel.get_x() + rel.get_z() * rel.get_z()).sqrt()
                        - major_radius.abs();
                    let qy: f32 = rel.get_y();
                    if val_len < RT_SDF_EVAL_STACK_CAPACITY {
                        val_stack[val_len] = (qx * qx + qy * qy).sqrt() - minor_radius.abs();
                        val_len += 1;
                    }
                }
                RtSdfOp::Capsule { start, end, radius } => {
                    let pa: Vec3 = point.sub(start);
                    let ba: Vec3 = end.sub(start);
                    let denom: f32 = ba.dot(ba).max(RT_EPSILON);
                    let h: f32 = (pa.dot(ba) / denom).clamp(0.0, 1.0);
                    if val_len < RT_SDF_EVAL_STACK_CAPACITY {
                        val_stack[val_len] = pa.sub(ba.scale(h)).length() - radius.abs();
                        val_len += 1;
                    }
                }
                RtSdfOp::Union { left, right }
                | RtSdfOp::Subtract {
                    base: left,
                    cutout: right,
                }
                | RtSdfOp::Intersect { left, right }
                | RtSdfOp::SmoothUnion { left, right, .. }
                | RtSdfOp::SmoothSubtract {
                    base: left,
                    cutout: right,
                    ..
                } => {
                    if !expanded {
                        if visit_len + 3 <= RT_SDF_EVAL_STACK_CAPACITY {
                            visit_stack[visit_len] = (node_idx, true);
                            visit_stack[visit_len + 1] = (right, false);
                            visit_stack[visit_len + 2] = (left, false);
                            visit_len += 3;
                        }
                    } else if val_len >= 2 {
                        let rhs_val: f32 = val_stack[val_len - 1];
                        let lhs_val: f32 = val_stack[val_len - 2];
                        val_len -= 1;
                        let combined: f32 = match op {
                            RtSdfOp::Union { .. } => lhs_val.min(rhs_val),
                            RtSdfOp::Subtract { .. } => lhs_val.max(-rhs_val),
                            RtSdfOp::Intersect { .. } => lhs_val.max(rhs_val),
                            RtSdfOp::SmoothUnion { smoothness, .. } => {
                                sdf_smooth_min(lhs_val, rhs_val, smoothness)
                            }
                            RtSdfOp::SmoothSubtract { smoothness, .. } => {
                                sdf_smooth_subtract(lhs_val, rhs_val, smoothness)
                            }
                            _ => lhs_val,
                        };
                        val_stack[val_len - 1] = combined;
                    }
                }
            }
        }
        if val_len > 0 {
            val_stack[val_len - 1]
        } else {
            f32::INFINITY
        }
    }

    /// Computes the unit surface normal at `point` using a 4-sample tetrahedral central-difference gradient.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sphere tracer reference.
    /// - `Vec3` - Surface point in world space.
    ///
    /// # Returns
    ///
    /// - `Vec3` - Outward unit normal vector.
    #[must_use]
    pub fn evaluate_normal(&self, point: Vec3) -> Vec3 {
        let eps: f32 = self.get_normal_epsilon().max(1e-5);
        let k0: Vec3 = Vec3::new(1.0, -1.0, -1.0);
        let k1: Vec3 = Vec3::new(-1.0, -1.0, 1.0);
        let k2: Vec3 = Vec3::new(-1.0, 1.0, -1.0);
        let k3: Vec3 = Vec3::new(1.0, 1.0, 1.0);
        let d0: f32 = self.evaluate_distance(point.add(k0.scale(eps)));
        let d1: f32 = self.evaluate_distance(point.add(k1.scale(eps)));
        let d2: f32 = self.evaluate_distance(point.add(k2.scale(eps)));
        let d3: f32 = self.evaluate_distance(point.add(k3.scale(eps)));
        k0.scale(d0)
            .add(k1.scale(d1))
            .add(k2.scale(d2))
            .add(k3.scale(d3))
            .normalize()
    }

    /// Sphere-traces a world-space ray against this implicit SDF volume within `[t_min, t_max]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sphere tracer reference.
    /// - `&Ray3D` - World-space normalized ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    /// - `u32` - SDF primitive table index.
    ///
    /// # Returns
    ///
    /// - `Option<RtHit>` - Surface hit with analytic tetrahedral normal if intersected.
    #[must_use]
    pub fn trace(
        &self,
        ray: &Ray3D,
        t_min: f32,
        t_max: f32,
        primitive_index: u32,
    ) -> Option<RtHit> {
        if self.get_ops().is_empty() {
            return None;
        }
        let bounds: AxisAlignedBox3D = self.get_bounds();
        let origin: Vec3 = ray.get_origin();
        let dir: Vec3 = ray.get_direction();
        let inv_dir: Vec3 = ray.get_inv_direction();
        let tx1: f32 = (bounds.get_min().get_x() - origin.get_x()) * inv_dir.get_x();
        let tx2: f32 = (bounds.get_max().get_x() - origin.get_x()) * inv_dir.get_x();
        let ty1: f32 = (bounds.get_min().get_y() - origin.get_y()) * inv_dir.get_y();
        let ty2: f32 = (bounds.get_max().get_y() - origin.get_y()) * inv_dir.get_y();
        let tz1: f32 = (bounds.get_min().get_z() - origin.get_z()) * inv_dir.get_z();
        let tz2: f32 = (bounds.get_max().get_z() - origin.get_z()) * inv_dir.get_z();
        let march_start: f32 = t_min.max(tx1.min(tx2).max(ty1.min(ty2)).max(tz1.min(tz2)));
        let march_end: f32 = t_max
            .min(self.get_max_distance())
            .min(tx1.max(tx2).min(ty1.max(ty2)).min(tz1.max(tz2)));
        if march_end < march_start {
            return None;
        }
        let max_steps: u32 = self.get_max_steps().max(1);
        let hit_eps: f32 = self.get_hit_epsilon().max(1e-6);
        let lip: f32 = self.get_lipschitz_factor().clamp(0.1, 1.0);
        let mut t: f32 = march_start;
        for _ in 0..max_steps {
            if t > march_end {
                break;
            }
            let pos: Vec3 = origin.add(dir.scale(t));
            let signed_dist: f32 = self.evaluate_distance(pos);
            let abs_dist: f32 = signed_dist.abs();
            if abs_dist <= hit_eps {
                let outward: Vec3 = self.evaluate_normal(pos);
                let (geom_n, shade_n, front_face): (Vec3, Vec3, bool) =
                    orient_hit_normals(dir, outward, outward);
                let rel: Vec3 = pos.sub(bounds.get_min());
                let ext: Vec3 = bounds.get_max().sub(bounds.get_min());
                let uv: Vec2 = Vec2::new(
                    (rel.get_x() / ext.get_x().max(RT_EPSILON)).clamp(0.0, 1.0),
                    (rel.get_z() / ext.get_z().max(RT_EPSILON)).clamp(0.0, 1.0),
                );
                return Some(RtHit {
                    distance: t,
                    point: pos,
                    geometric_normal: geom_n,
                    shading_normal: shade_n,
                    uv,
                    material_id: self.get_material_id(),
                    instance_id: RT_PRIMITIVE_INSTANCE_ID,
                    primitive_index,
                    front_face,
                });
            }
            t += abs_dist * lip;
        }
        None
    }

    /// Tests whether a world-space ray hits this implicit SDF surface within `[t_min, t_max]`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Sphere tracer reference.
    /// - `&Ray3D` - World-space normalized ray.
    /// - `f32` - Minimum accepted hit distance.
    /// - `f32` - Maximum accepted hit distance.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the ray strikes the implicit surface.
    #[must_use]
    pub fn any_hit(&self, ray: &Ray3D, t_min: f32, t_max: f32) -> bool {
        self.trace(ray, t_min, t_max, 0).is_some()
    }
}
