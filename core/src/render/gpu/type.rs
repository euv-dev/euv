use super::*;

/// Pending glyph or RGBA8 cluster entry accumulated per line inside `compile_display_list_direct_gpu_batch`.
pub(crate) type DirectGpuLineGlyphEntry = (
    Option<GlyphKey>,
    Option<(usize, bool)>,
    u32,
    u32,
    f32,
    i16,
    u16,
);
