use super::*;

thread_local! {
    /// Cached deterministic ASCII advance LUT keyed by `(is_mono, font_size_bits, bold_factor_bits, letter_spacing_bits)`.
    pub(crate) static DET_ASCII_LUT_CACHE: RefCell<AsciiLutCacheEntry> =
        const { RefCell::new(((false, u32::MAX, u32::MAX, u32::MAX), [0.0; 128])) };
}
