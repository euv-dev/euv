use super::*;

/// Static associated API wrappers on `MeshPrimitives3D`.
impl MeshPrimitives3D {
    /// Builds a watertight vertical capsule along Y consisting of a shaft of length `height` and two hemispherical caps.
    ///
    /// # Arguments
    ///
    /// - `f32` - Capsule radius (clamped to `>= 1e-4`).
    /// - `f32` - Cylindrical midsection height (clamped to `>= 0.0`).
    /// - `u32` - Radial segment count (clamped to `>= 6`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound capsule mesh with smooth normals and UVs.
    #[must_use]
    pub fn capsule(radius: f32, height: f32, segs: u32) -> Mesh3D {
        capsule(radius, height, segs)
    }

    /// Builds a watertight vertical cone centered at the origin with analytic sloped normals and a flat circular base cap.
    ///
    /// # Arguments
    ///
    /// - `f32` - Base radius (clamped to `>= 1e-4`).
    /// - `f32` - Cone height along Y (clamped to `>= 1e-4`).
    /// - `u32` - Radial segment count (clamped to `>= 3`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound cone mesh.
    #[must_use]
    pub fn cone(radius: f32, height: f32, segs: u32) -> Mesh3D {
        cone(radius, height, segs)
    }

    /// Builds a watertight torus lying in the XZ plane around the Y axis with analytic smooth normals.
    ///
    /// # Arguments
    ///
    /// - `f32` - Major ring radius from center to tube axis.
    /// - `f32` - Minor tube cross-section radius.
    /// - `u32` - Major ring segment count (clamped to `>= 6`).
    /// - `u32` - Minor tube segment count (clamped to `>= 4`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound torus mesh.
    #[must_use]
    pub fn torus(major_r: f32, minor_r: f32, segs_u: u32, segs_v: u32) -> Mesh3D {
        torus(major_r, minor_r, segs_u, segs_v)
    }
}

/// Extended static associated API wrappers on `MeshPrimitives3D`.
impl MeshPrimitives3D {
    /// Welds vertices within Euclidean distance `epsilon` using a 27-neighbor spatial hash grid.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source mesh to weld.
    /// - `f32` - Position merge tolerance (`>= 1e-6`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Welded mesh with deduplicated vertices and degenerate triangles removed.
    #[must_use]
    pub fn weld_vertices(mesh: &Mesh3D, epsilon: f32) -> Mesh3D {
        weld_vertices(mesh, epsilon)
    }

    /// Splits triangle vertices and assigns crisp flat outward unit normals to every triangle face.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source mesh.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Faceted mesh with per-triangle flat unit normals.
    #[must_use]
    pub fn recompute_flat_normals(mesh: &Mesh3D) -> Mesh3D {
        recompute_flat_normals(mesh)
    }

    /// Generates tri-planar box-projected `uv0` coordinates scaled by `scale` from each vertex's dominant normal axis.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source mesh.
    /// - `f32` - UV tiling scale factor applied to projected coordinates.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Copy of `mesh` with finite box-projected `uv0` coordinates and `uv0` flags set.
    #[must_use]
    pub fn generate_box_projected_uvs(mesh: &Mesh3D, scale: f32) -> Mesh3D {
        generate_box_projected_uvs(mesh, scale)
    }

    /// Simplifies a triangle mesh using Garland-Heckbert Quadric Error Metric (QEM) iterative edge collapse.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source triangle mesh.
    /// - `f32` - Desired triangle ratio in `(0.0, 1.0]` relative to input triangle count.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Decimated mesh preserving topology, materials, normals, bounds, and meshlets.
    #[must_use]
    pub fn decimate_mesh(mesh: &Mesh3D, target_ratio: f32) -> Mesh3D {
        decimate_mesh(mesh, target_ratio)
    }

    /// Builds an ordered multi-level `MeshLodChain` from `mesh` using the specified triangle-retention ratios.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Highest-detail source `LOD0` mesh.
    /// - `&[f32]` - Requested triangle-count ratios in `(0.0, 1.0]` (automatically sorted descending).
    ///
    /// # Returns
    ///
    /// - `MeshLodChain` - Ordered detail chain from highest to lowest triangle count.
    #[must_use]
    pub fn build_lod_chain(mesh: &Mesh3D, ratios: &[f32]) -> MeshLodChain {
        build_lod_chain(mesh, ratios)
    }

    /// Builds a watertight latitude-longitude UV sphere centered at the origin with analytic smooth normals.
    ///
    /// # Arguments
    ///
    /// - `f32` - Sphere radius (clamped to `>= 1e-4`).
    /// - `u32` - Latitude stack count (clamped to `>= 3`).
    /// - `u32` - Longitude slice count (clamped to `>= 4`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound UV sphere mesh.
    #[must_use]
    pub fn uv_sphere(radius: f32, stacks: u32, slices: u32) -> Mesh3D {
        uv_sphere(radius, stacks, slices)
    }

    /// Builds a watertight geodesic icosphere by recursively subdividing a regular icosahedron.
    ///
    /// # Arguments
    ///
    /// - `f32` - Sphere radius (clamped to `>= 1e-4`).
    /// - `u32` - Subdivision depth (clamped to `0..=5`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound icosphere mesh with uniform triangle density.
    #[must_use]
    pub fn icosphere(radius: f32, subdivisions: u32) -> Mesh3D {
        icosphere(radius, subdivisions)
    }

    /// Builds a watertight geodesic hemisphere resting on `y = 0` with a flat circular base cap.
    ///
    /// # Arguments
    ///
    /// - `f32` - Dome radius (clamped to `>= 1e-4`).
    /// - `u32` - Geodesic subdivision depth (clamped to `0..=5`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound geodesic dome mesh.
    #[must_use]
    pub fn geodesic_dome(radius: f32, subdivisions: u32) -> Mesh3D {
        geodesic_dome(radius, subdivisions)
    }

    /// Builds a watertight regular N-sided prism centered at the origin with crisp flat face normals.
    ///
    /// # Arguments
    ///
    /// - `u32` - Number of lateral polygon sides (clamped to `>= 3`).
    /// - `f32` - Circumradius of the regular polygon cross-section.
    /// - `f32` - Prism height along Y.
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Watertight outward-wound regular prism mesh.
    #[must_use]
    pub fn prism(sides: u32, radius: f32, height: f32) -> Mesh3D {
        prism(sides, radius, height)
    }

    /// Builds a subdivided horizontal XZ plane grid centered at the origin with `+Y` upward normals.
    ///
    /// # Arguments
    ///
    /// - `f32` - Plane width along X.
    /// - `f32` - Plane depth along Z.
    /// - `u32` - Grid segment count along X (clamped to `>= 1`).
    /// - `u32` - Grid segment count along Z (clamped to `>= 1`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Open subdivided plane grid mesh with clean `[0, 1]^2` UVs.
    #[must_use]
    pub fn plane_grid(width: f32, height: f32, segs_x: u32, segs_z: u32) -> Mesh3D {
        plane_grid(width, height, segs_x, segs_z)
    }

    /// Performs quad-dominant Catmull-Clark smooth surface subdivision with boundary crease preservation.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source mesh to subdivide.
    /// - `u32` - Number of subdivision levels (clamped to `0..=5`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Smoothly subdivided mesh with recomputed unit normals, tangents, and meshlets.
    #[must_use]
    pub fn subdivide_catmull_clark(mesh: &Mesh3D, levels: u32) -> Mesh3D {
        subdivide_catmull_clark(mesh, levels)
    }

    /// Performs Loop smooth triangle subdivision with exact `4x` per-level triangle growth and boundary crease preservation.
    ///
    /// # Arguments
    ///
    /// - `&Mesh3D` - Source triangle mesh to subdivide.
    /// - `u32` - Number of subdivision levels (clamped to `0..=5`).
    ///
    /// # Returns
    ///
    /// - `Mesh3D` - Smoothly subdivided triangle mesh with recomputed unit normals, tangents, and meshlets.
    #[must_use]
    pub fn subdivide_loop(mesh: &Mesh3D, levels: u32) -> Mesh3D {
        subdivide_loop(mesh, levels)
    }
}
