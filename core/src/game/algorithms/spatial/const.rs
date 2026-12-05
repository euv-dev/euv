/// Sentinel marking an empty child slot or linked-list head in spatial indices.
pub(crate) const SPATIAL_EMPTY_SLOT: usize = usize::MAX;

/// Initial power-of-two bucket count for open-addressed spatial hash grids.
pub(crate) const SPATIAL_HASH_INIT_CAP: usize = 256;

/// Default maximum leaf item capacity before subdividing a `Quadtree2D` or `Octree3D` node.
pub(crate) const DEFAULT_TREE_LEAF_CAPACITY: usize = 8;

/// Default maximum subdivision depth for `Octree3D`.
pub(crate) const DEFAULT_OCTREE_MAX_DEPTH: usize = 8;

/// Default maximum subdivision depth for `Quadtree2D`.
pub(crate) const DEFAULT_QUADTREE_MAX_DEPTH: usize = 10;
