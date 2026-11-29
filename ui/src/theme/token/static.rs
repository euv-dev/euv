use super::*;

/// Lazily initialized static lookup table holding all 34 `(DesignScheme, ThemeMode)` `ThemeTokens` bundles with zero heap allocation.
pub static THEME_TOKENS_LUT: OnceLock<[ThemeTokens; 34]> = OnceLock::new();
