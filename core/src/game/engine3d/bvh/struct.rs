use super::*;

/// World-space triangle stored in the flat BVH leaf array for ray-traced shadows, reflections, and GI.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct BvhTriangle {
    /// First vertex position in world space.
    #[get(type(copy))]
    pub(crate) v0: Vec3,
    /// Edge vector `v1 - v0`.
    #[get(type(copy))]
    pub(crate) edge1: Vec3,
    /// Edge vector `v2 - v0`.
    #[get(type(copy))]
    pub(crate) edge2: Vec3,
    /// Unit face normal.
    #[get(type(copy))]
    pub(crate) normal: Vec3,
    /// Precomputed triangle centroid for O(N log N) BVH partitioning.
    #[get(type(copy))]
    pub(crate) centroid: Vec3,
    /// Precomputed triangle bounding box.
    #[get(type(copy))]
    pub(crate) bounds: AxisAlignedBox3D,
    /// Surface PBR material referenced on reflection/GI hits.
    #[get(type(copy))]
    pub(crate) material: PbrMaterial,
    /// Per-triangle material slot (`0` = primary instance material, `> 0` = fixed mesh sub-material).
    #[get(type(copy))]
    pub(crate) material_slot: u16,
}

/// Cache-friendly flat BVH tree node (interior node or leaf triangle range).
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct BvhNode3D {
    /// World-space axis-aligned bounding box enclosing this subtree.
    #[get(type(copy))]
    pub(crate) bounds: AxisAlignedBox3D,
    /// Left child node index (`0` for leaves).
    #[get(type(copy))]
    pub(crate) left: u32,
    /// Right child node index (`0` for leaves).
    #[get(type(copy))]
    pub(crate) right: u32,
    /// First triangle index in `Bvh3D::triangles` for leaves.
    #[get(type(copy))]
    pub(crate) first_tri: u32,
    /// Triangle count (`> 0` denotes a leaf node).
    #[get(type(copy))]
    pub(crate) tri_count: u32,
}

/// Closest ray-triangle hit result returned by `Bvh3D::trace_closest`.
#[derive(Clone, Copy, Data, Debug, PartialEq)]
pub struct RayHit3D {
    /// Ray parametric hit distance `t`.
    #[get(type(copy))]
    pub(crate) distance: f32,
    /// World-space hit position.
    #[get(type(copy))]
    pub(crate) point: Vec3,
    /// Unit surface normal at the hit point.
    #[get(type(copy))]
    pub(crate) normal: Vec3,
    /// Surface PBR material at the hit point.
    #[get(type(copy))]
    pub(crate) material: PbrMaterial,
}

/// Cache-compact 36-byte hot geometry triangle for L1-dense Möller–Trumbore ray intersections.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BvhGeomTri {
    /// First vertex `(x, y, z)`.
    pub(crate) v0: [f32; 3],
    /// First edge `(v1 - v0)`.
    pub(crate) e1: [f32; 3],
    /// Second edge `(v2 - v0)`.
    pub(crate) e2: [f32; 3],
}

/// 4-wide Structure-of-Arrays leaf triangle packet enabling auto-vectorized 4-lane Möller–Trumbore ray tests.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BvhTri4 {
    /// Four triangle `v0.x` coordinates.
    pub(crate) v0x: [f32; 4],
    /// Four triangle `v0.y` coordinates.
    pub(crate) v0y: [f32; 4],
    /// Four triangle `v0.z` coordinates.
    pub(crate) v0z: [f32; 4],
    /// Four triangle `edge1.x` components (`0.0` for inactive padded lanes).
    pub(crate) e1x: [f32; 4],
    /// Four triangle `edge1.y` components (`0.0` for inactive padded lanes).
    pub(crate) e1y: [f32; 4],
    /// Four triangle `edge1.z` components (`0.0` for inactive padded lanes).
    pub(crate) e1z: [f32; 4],
    /// Four triangle `edge2.x` components (`0.0` for inactive padded lanes).
    pub(crate) e2x: [f32; 4],
    /// Four triangle `edge2.y` components (`0.0` for inactive padded lanes).
    pub(crate) e2y: [f32; 4],
    /// Four triangle `edge2.z` components (`0.0` for inactive padded lanes).
    pub(crate) e2z: [f32; 4],
    /// Global triangle indices inside `Bvh3D::triangles` for each lane (`u32::MAX` for padded lanes).
    pub(crate) tri_indices: [u32; 4],
}

/// Cache-line-paired 32-byte BVH node storing sibling pairs `(2k, 2k + 1)` together in one 64-byte cache line.
#[repr(C, align(32))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BvhFlatNode {
    /// Minimum axis-aligned bounding box corner `(x, y, z)`.
    pub(crate) min: [f32; 3],
    /// Even index of the contiguous child pair `(first_child, first_child + 1)` when `tri_count == 0`, or first `BvhTri4` packet index when `tri_count > 0`.
    pub(crate) child_or_first: u32,
    /// Maximum axis-aligned bounding box corner `(x, y, z)`.
    pub(crate) max: [f32; 3],
    /// Leaf `BvhTri4` packet count (`0` for interior nodes).
    pub(crate) tri_count: u32,
}

/// Compact 128-byte 4-wide SoA BVH node (`BVH4`) storing four child axis-aligned bounding boxes in one cache line for NEON/SSE2 4-box SIMD traversal.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bvh4Node {
    /// Four child axis-aligned bounding box minimum X coordinates.
    pub(crate) min_x: [f32; 4],
    /// Four child axis-aligned bounding box minimum Y coordinates.
    pub(crate) min_y: [f32; 4],
    /// Four child axis-aligned bounding box minimum Z coordinates.
    pub(crate) min_z: [f32; 4],
    /// Four child axis-aligned bounding box maximum X coordinates.
    pub(crate) max_x: [f32; 4],
    /// Four child axis-aligned bounding box maximum Y coordinates.
    pub(crate) max_y: [f32; 4],
    /// Four child axis-aligned bounding box maximum Z coordinates.
    pub(crate) max_z: [f32; 4],
    /// Child `Bvh4Node` index when `leaf_count[c] == 0`, or first `BvhTri4` packet index when `leaf_count[c] > 0`.
    pub(crate) child: [u32; 4],
    /// Number of `BvhTri4` leaf packets for each child (`0` denotes an interior child node).
    pub(crate) leaf_count: [u8; 4],
    /// Number of populated child lanes (`1..=4`).
    pub(crate) valid_count: u8,
    /// Padding aligning `Bvh4Node` to 128 bytes.
    pub(crate) _pad: [u8; 11],
}

/// Compact 256-byte 8-wide SoA BVH node (`BVH8`) storing eight child axis-aligned bounding boxes for x86_64 AVX2 8-box SIMD traversal.
#[cfg(target_arch = "x86_64")]
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bvh8Node {
    /// Eight child axis-aligned bounding box minimum X coordinates.
    pub(crate) min_x: [f32; 8],
    /// Eight child axis-aligned bounding box minimum Y coordinates.
    pub(crate) min_y: [f32; 8],
    /// Eight child axis-aligned bounding box minimum Z coordinates.
    pub(crate) min_z: [f32; 8],
    /// Eight child axis-aligned bounding box maximum X coordinates.
    pub(crate) max_x: [f32; 8],
    /// Eight child axis-aligned bounding box maximum Y coordinates.
    pub(crate) max_y: [f32; 8],
    /// Eight child axis-aligned bounding box maximum Z coordinates.
    pub(crate) max_z: [f32; 8],
    /// Child `Bvh8Node` index when `leaf_count[c] == 0`, or first `BvhTri4` packet index when `leaf_count[c] > 0`.
    pub(crate) child: [u32; 8],
    /// Number of `BvhTri4` leaf packets for each child (`0` denotes an interior child node).
    pub(crate) leaf_count: [u8; 8],
    /// Number of populated child lanes (`1..=8`).
    pub(crate) valid_count: u8,
    /// Padding aligning `Bvh8Node` to 256 bytes.
    pub(crate) _pad: [u8; 23],
}

/// Four-ray Structure-of-Arrays coherent ray packet for simultaneous 2x2 probe traversal.
#[derive(Clone, Copy, Debug)]
pub struct RayPacket4 {
    /// Ray origins X across 4 lanes.
    pub(crate) ox: [f32; 4],
    /// Ray origins Y across 4 lanes.
    pub(crate) oy: [f32; 4],
    /// Ray origins Z across 4 lanes.
    pub(crate) oz: [f32; 4],
    /// Ray directions X across 4 lanes.
    pub(crate) dx: [f32; 4],
    /// Ray directions Y across 4 lanes.
    pub(crate) dy: [f32; 4],
    /// Ray directions Z across 4 lanes.
    pub(crate) dz: [f32; 4],
    /// Safe reciprocal directions X across 4 lanes.
    pub(crate) ix: [f32; 4],
    /// Safe reciprocal directions Y across 4 lanes.
    pub(crate) iy: [f32; 4],
    /// Safe reciprocal directions Z across 4 lanes.
    pub(crate) iz: [f32; 4],
}

/// Flat-array Bounding Volume Hierarchy accelerating ray-traced shadows, reflections, and GI in O(log N).
#[derive(Clone, Data, Debug, Default)]
pub struct Bvh3D {
    /// Contiguous BVH nodes with root at index `0`.
    pub(crate) nodes: Vec<BvhNode3D>,
    /// Partitioned world-space triangle metadata and shading materials.
    pub(crate) triangles: Vec<BvhTriangle>,
    /// Hot 36-byte packed geometry mirror aligned 1:1 with `triangles` for fast single-triangle occluder hits.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) geom: Vec<BvhGeomTri>,
    /// 4-wide SoA leaf triangle packets referenced by `Bvh4Node` and `BvhFlatNode` leaves for SIMD ray intersection.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) leaf_packets: Vec<BvhTri4>,
    /// Hot 32-byte DFS-ordered BVH mirror preserved for incremental refit consistency.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) flat_nodes: Vec<BvhFlatNode>,
    /// Compact 4-wide SoA BVH4 tree collapsed from `nodes` for SIMD 4-child traversal.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bvh4_nodes: Vec<Bvh4Node>,
    /// Source binary `nodes` index corresponding to each `(bvh4_node, lane)` slot for zero-alloc O(N) refits.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bvh4_src_children: Vec<[u32; 4]>,
    /// Root axis-aligned bounding box cached for O(1) miss rejection before entering `bvh4_nodes`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) root_min: [f32; 3],
    /// Root axis-aligned bounding box maximum corner cached for O(1) miss rejection before entering `bvh4_nodes`.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) root_max: [f32; 3],
    /// Compact 8-wide SoA BVH8 tree collapsed from `nodes` for x86_64 AVX2 traversal.
    #[cfg(target_arch = "x86_64")]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bvh8_nodes: Vec<Bvh8Node>,
    /// Source binary `nodes` index corresponding to each `(bvh8_node, lane)` slot for zero-alloc O(N) refits.
    #[cfg(target_arch = "x86_64")]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) bvh8_src_children: Vec<[u32; 8]>,
    /// Mapping from partitioned `triangles[slot]` index back to its original caller triangle index for O(N) incremental refit.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) orig_indices: Vec<u32>,
    /// Mapping from `nodes[src_idx]` index to its flat mirror slot in `flat_nodes` for O(N) bottom-up refit.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) node_to_flat: Vec<u32>,
    /// Baseline SAH tree surface-area cost captured at build time to detect refit degradation.
    #[get(type(copy))]
    pub(crate) build_sah_cost: f32,
}

/// 4-wide Structure-of-Arrays object-level BVH node accelerating `World3D` frustum and draw-distance culling.
#[repr(C, align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ObjectBvh4Node {
    /// Four child axis-aligned bounding box minimum X coordinates.
    pub(crate) min_x: [f32; 4],
    /// Four child axis-aligned bounding box minimum Y coordinates.
    pub(crate) min_y: [f32; 4],
    /// Four child axis-aligned bounding box minimum Z coordinates.
    pub(crate) min_z: [f32; 4],
    /// Four child axis-aligned bounding box maximum X coordinates.
    pub(crate) max_x: [f32; 4],
    /// Four child axis-aligned bounding box maximum Y coordinates.
    pub(crate) max_y: [f32; 4],
    /// Four child axis-aligned bounding box maximum Z coordinates.
    pub(crate) max_z: [f32; 4],
    /// Interior child `ObjectBvh4Node` index when `leaf_count[c] == 0`, or starting index in `ObjectBvh4::leaf_objects` when `leaf_count[c] > 0`.
    pub(crate) child_or_start: [u32; 4],
    /// Sum of base meshlet counts for all visible objects inside each child subtree for O(1) rejected-subtree statistics.
    pub(crate) culled_meshlets: [u32; 4],
    /// Number of object indices in `leaf_objects` for leaf lanes (`0` denotes an interior child node).
    pub(crate) leaf_count: [u16; 4],
    /// Number of populated child lanes (`1..=4`).
    pub(crate) valid_count: u8,
    /// 4-bit mask of child lanes containing at least one currently visible object.
    pub(crate) visible_lane_mask: u8,
    /// 4-bit mask of child lanes whose bounding box coordinates are all finite.
    pub(crate) finite_lane_mask: u8,
}

/// Dedicated object-level 4-wide BVH with zero-allocation O(N) live refit for bit-exact `PbrScene` and `World3d` frustum culling.
#[derive(Clone, Debug, Default)]
pub(crate) struct ObjectBvh4 {
    /// Breadth-first ordered 4-wide BVH nodes with root at index `0` and every child index strictly greater than its parent.
    pub(crate) nodes: Vec<ObjectBvh4Node>,
    /// Contiguous permutation of `0..object_count` grouped by leaf (`<= 4` objects per leaf).
    pub(crate) leaf_objects: Vec<u32>,
    /// Object count when `nodes` and `leaf_objects` topology was last built.
    pub(crate) object_count: usize,
    /// Reusable centroid buffer populated only during topology rebuilds.
    pub(crate) build_centroids: Vec<[f32; 3]>,
    /// Reusable breadth-first split queue `(node_idx, start, end)` populated only during topology rebuilds.
    pub(crate) build_queue: Vec<(usize, usize, usize)>,
}
