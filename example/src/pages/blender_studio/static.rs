use super::*;

/// Cached `(blend_version, sdna_summary, baked_glb_bytes)` computed once from the embedded Blender studio fixtures.
pub(crate) static BLENDER_FIXTURE_METADATA: OnceLock<(String, String, usize)> = OnceLock::new();
