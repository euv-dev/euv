/// Cache key `(is_mono, font_size_bits, bold_factor_bits, letter_spacing_bits)` for deterministic ASCII advance tables.
pub(crate) type AsciiLutCacheKey = (bool, u32, u32, u32);

/// Cached key-table pair stored inside the thread-local deterministic ASCII advance LUT.
pub(crate) type AsciiLutCacheEntry = (AsciiLutCacheKey, [f32; 128]);
