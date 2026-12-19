/// Default maximum frames in flight for CPU/GPU pipelined overlap inside `RenderGraph`.
pub const RENDER_GRAPH_DEFAULT_MAX_IN_FLIGHT: u32 = 2;
/// Maximum byte gap (`256` bytes = 4 primitives / 4 cache lines) across which adjacent dirty spans are coalesced.
pub const RENDER_GRAPH_DIRTY_SPAN_GAP_BYTES: usize = 256;
/// Default initial width in pixels for the persistent incremental R8 GPU glyph atlas.
pub const GPU_GLYPH_ATLAS_INITIAL_WIDTH: u32 = 1024;
/// Default initial height in pixels for the persistent incremental R8 GPU glyph atlas.
pub const GPU_GLYPH_ATLAS_INITIAL_HEIGHT: u32 = 512;
/// Maximum width/height dimension in pixels for the persistent incremental R8 GPU glyph atlas.
pub const GPU_GLYPH_ATLAS_MAX_DIM: u32 = 4096;
/// Padding in texels separating neighboring glyphs inside the shelf-packed GPU glyph atlas.
pub const GPU_GLYPH_ATLAS_PAD_PX: u32 = 1;
/// Maximum Dual-Kawase blur ping-pong passes encoded per frame.
pub const RENDER_GRAPH_MAX_BLUR_PASSES: usize = 16;
/// Default initial width in pixels for the persistent incremental RGBA8 GPU image atlas.
pub const GPU_IMAGE_ATLAS_INITIAL_WIDTH: u32 = 1024;
/// Default initial height in pixels for the persistent incremental RGBA8 GPU image atlas.
pub const GPU_IMAGE_ATLAS_INITIAL_HEIGHT: u32 = 512;
/// Maximum width/height dimension in pixels for the persistent incremental RGBA8 GPU image atlas.
pub const GPU_IMAGE_ATLAS_MAX_DIM: u32 = 4096;
/// Default maximum single-image dimension in texels so two 2K photos always pack side-by-side inside a `4096px` shelf.
pub const GPU_IMAGE_ATLAS_DEFAULT_SLOT_MAX_DIM: u32 = 2044;
/// Gutter padding in texels separating packed images inside the RGBA8 GPU image atlas.
pub const GPU_IMAGE_ATLAS_PAD_PX: u32 = 1;
/// Maximum RGBA8 payload byte size (`256 KiB`) hashed in full with exact pixel-equality verification, bypassing the pointer identity cache.
pub(crate) const GPU_IMAGE_ATLAS_FULL_HASH_MAX_BYTES: usize = 262_144;
