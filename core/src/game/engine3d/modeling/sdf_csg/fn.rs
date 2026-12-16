use super::*;

/// Computes linear-index lookup into the flat `(nx + 1) * (ny + 1) * (nz + 1)` scalar field grid.
///
/// # Arguments
///
/// - `usize` - Grid X index.
/// - `usize` - Grid Y index.
/// - `usize` - Grid Z index.
/// - `usize` - Grid X vertex count (`nx + 1`).
/// - `usize` - Grid Y vertex count (`ny + 1`).
///
/// # Returns
///
/// - `usize` - Flat grid element offset.
#[must_use]
fn grid_index(x: usize, y: usize, z: usize, sx: usize, sy: usize) -> usize {
    (z * sy + y) * sx + x
}

/// Refines an edge isosurface crossing between `p0` and `p1` with bisection steps for crisp surface accuracy.
///
/// # Arguments
///
/// - `&SdfNode` - Implicit signed distance field.
/// - `Vec3` - First edge endpoint.
/// - `Vec3` - Second edge endpoint.
/// - `f32` - SDF value at `p0`.
/// - `f32` - SDF value at `p1`.
///
/// # Returns
///
/// - `Vec3` - Refined zero-crossing point on the edge segment.
#[must_use]
fn refine_edge_crossing(sdf: &SdfNode, p0: Vec3, p1: Vec3, v0: f32, v1: f32) -> Vec3 {
    let denom: f32 = v1 - v0;
    let t_init: f32 = if denom.abs() > 1e-8 && denom.is_finite() {
        (-v0 / denom).clamp(0.0, 1.0)
    } else {
        0.5
    };
    let mut lo_p: Vec3 = p0;
    let mut hi_p: Vec3 = p1;
    let mut lo_v: f32 = v0;
    let mut best_p: Vec3 = p0.lerp(p1, t_init);
    for _ in 0..2 {
        let mid_v: f32 = sdf.evaluate(best_p);
        if mid_v.abs() < 1e-5 {
            break;
        }
        if (lo_v < 0.0 && mid_v < 0.0) || (lo_v >= 0.0 && mid_v >= 0.0) {
            lo_p = best_p;
            lo_v = mid_v;
        } else {
            hi_p = best_p;
        }
        best_p = lo_p.lerp(hi_p, 0.5);
    }
    sanitize_vec3(best_p, p0.lerp(p1, 0.5))
}

/// Extracts a watertight, edge-welded `Mesh3D` from `sdf` over `bounds` using 256-case Marching Cubes.
///
/// # Arguments
///
/// - `&SdfNode` - Composable signed distance field expression tree.
/// - `AxisAlignedBox3D` - Sampling bounding volume enclosing the desired surface.
/// - `[u32; 3]` - Voxel cell resolution `[nx, ny, nz]` (each clamped to `2..=128`).
///
/// # Returns
///
/// - `Mesh3D` - Welded outward-wound triangle mesh with central-difference smooth normals, box UVs, and tangents.
#[must_use]
pub(crate) fn marching_cubes_to_mesh(
    sdf: &SdfNode,
    bounds: AxisAlignedBox3D,
    resolution: [u32; 3],
) -> Mesh3D {
    let nx: usize = resolution[0].clamp(SDF_MIN_RES, SDF_MAX_RES) as usize;
    let ny: usize = resolution[1].clamp(SDF_MIN_RES, SDF_MAX_RES) as usize;
    let nz: usize = resolution[2].clamp(SDF_MIN_RES, SDF_MAX_RES) as usize;
    let min_p: Vec3 = sanitize_vec3(bounds.get_min(), Vec3::splat(-1.0));
    let max_p: Vec3 = sanitize_vec3(bounds.get_max(), Vec3::splat(1.0));
    let span: Vec3 = Vec3::new(
        (max_p.get_x() - min_p.get_x()).abs().max(1e-4),
        (max_p.get_y() - min_p.get_y()).abs().max(1e-4),
        (max_p.get_z() - min_p.get_z()).abs().max(1e-4),
    );
    let step_x: f32 = span.get_x() / (nx as f32);
    let step_y: f32 = span.get_y() / (ny as f32);
    let step_z: f32 = span.get_z() / (nz as f32);
    let grad_eps: f32 = (step_x.min(step_y).min(step_z) * 0.25).clamp(1e-4, 0.05);
    let sx: usize = nx + 1;
    let sy: usize = ny + 1;
    let sz: usize = nz + 1;
    let mut field: Vec<f32> = Vec::with_capacity(sx * sy * sz);
    for iz in 0..sz {
        let wz: f32 = min_p.get_z() + (iz as f32) * step_z;
        for iy in 0..sy {
            let wy: f32 = min_p.get_y() + (iy as f32) * step_y;
            for ix in 0..sx {
                let wx: f32 = min_p.get_x() + (ix as f32) * step_x;
                field.push(sdf.evaluate(Vec3::new(wx, wy, wz)));
            }
        }
    }
    let mut edge_vertex_map: HashMap<(u32, u32, u32, u8), u32> =
        HashMap::with_capacity((nx * ny + ny * nz + nz * nx) * 2);
    let mut vertices: Vec<Vertex3D> = Vec::with_capacity((nx * ny + ny * nz + nz * nx) * 2);
    let mut indices: Vec<[u32; 3]> = Vec::with_capacity((nx * ny + ny * nz + nz * nx) * 4);
    let mut corner_vals: [f32; 8] = [0.0; 8];
    let mut corner_pos: [Vec3; 8] = [Vec3::zero(); 8];
    let mut edge_verts: [u32; 12] = [0; 12];
    for iz in 0..nz {
        for iy in 0..ny {
            for ix in 0..nx {
                let mut cube_mask: usize = 0;
                for (ci, offset) in MC_CORNER_OFFSETS.iter().enumerate() {
                    let gx: usize = ix + (offset[0] as usize);
                    let gy: usize = iy + (offset[1] as usize);
                    let gz: usize = iz + (offset[2] as usize);
                    let val: f32 = field[grid_index(gx, gy, gz, sx, sy)];
                    corner_vals[ci] = val;
                    if val < 0.0 {
                        cube_mask |= 1 << ci;
                    }
                }
                let edge_bits: u16 = MC_EDGE_TABLE[cube_mask];
                if edge_bits == 0 {
                    continue;
                }
                for (ci, offset) in MC_CORNER_OFFSETS.iter().enumerate() {
                    corner_pos[ci] = Vec3::new(
                        min_p.get_x() + ((ix + (offset[0] as usize)) as f32) * step_x,
                        min_p.get_y() + ((iy + (offset[1] as usize)) as f32) * step_y,
                        min_p.get_z() + ((iz + (offset[2] as usize)) as f32) * step_z,
                    );
                }
                for (edge_idx, &key_off) in MC_EDGE_GLOBAL_KEYS.iter().enumerate() {
                    if (edge_bits & (1_u16 << edge_idx)) == 0 {
                        continue;
                    }
                    let global_key: (u32, u32, u32, u8) = (
                        (ix as u32) + key_off[0],
                        (iy as u32) + key_off[1],
                        (iz as u32) + key_off[2],
                        key_off[3] as u8,
                    );
                    if let Some(&existing_vid) = edge_vertex_map.get(&global_key) {
                        edge_verts[edge_idx] = existing_vid;
                    } else {
                        let c0: usize = MC_EDGE_CORNERS[edge_idx][0];
                        let c1: usize = MC_EDGE_CORNERS[edge_idx][1];
                        let pos: Vec3 = refine_edge_crossing(
                            sdf,
                            corner_pos[c0],
                            corner_pos[c1],
                            corner_vals[c0],
                            corner_vals[c1],
                        );
                        let normal: Vec3 = sdf.gradient(pos, grad_eps);
                        let vid: u32 = vertices.len() as u32;
                        vertices.push(make_textured_vertex(pos, normal, [0.0, 0.0]));
                        edge_vertex_map.insert(global_key, vid);
                        edge_verts[edge_idx] = vid;
                    }
                }
                let tri_row: [i8; 16] = MC_TRI_TABLE[cube_mask];
                let mut t_off: usize = 0;
                while t_off + 2 < 16 && tri_row[t_off] >= 0 {
                    let v0: u32 = edge_verts[tri_row[t_off] as usize];
                    let v1: u32 = edge_verts[tri_row[t_off + 1] as usize];
                    let v2: u32 = edge_verts[tri_row[t_off + 2] as usize];
                    if v0 != v1 && v1 != v2 && v2 != v0 {
                        indices.push([v0, v1, v2]);
                    }
                    t_off += 3;
                }
            }
        }
    }
    let mut half_edge_counts: HashMap<(u32, u32), u32> = HashMap::with_capacity(indices.len() * 3);
    for tri in indices.iter() {
        for &(u, v) in &[(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            let entry: &mut u32 = half_edge_counts.entry((u, v)).or_insert(0);
            *entry += 1;
        }
    }
    let is_closed: bool = !indices.is_empty()
        && half_edge_counts
            .iter()
            .all(|(&(u, v), &cnt): (&(u32, u32), &u32)| {
                half_edge_counts.get(&(v, u)).copied().unwrap_or(0) == cnt
            });
    let mut mesh: Mesh3D = Mesh3D::from_parts(
        SDF_NAME_MESH.to_string(),
        vertices,
        indices,
        PbrMaterial::default(),
    );
    mesh.set_is_closed(is_closed);
    let inv_scale: f32 = 1.0 / span.get_x().max(span.get_y()).max(span.get_z()).max(1e-4);
    let with_uvs: Mesh3D = generate_box_projected_uvs(&mesh, inv_scale);
    compute_tangents(&with_uvs)
}
