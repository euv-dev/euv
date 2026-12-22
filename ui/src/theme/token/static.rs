use super::*;

/// Lazily initialized static lookup table holding all 34 `(DesignScheme, ThemeMode)` `ThemeTokens` bundles with zero heap allocation.
pub static THEME_TOKENS_LUT: OnceLock<[ThemeTokens; 34]> = OnceLock::new();

thread_local! {
    pub(crate) static REDUCED_MOTION_SIG: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
    pub(crate) static HIGH_CONTRAST_SIG: RefCell<Option<Signal<bool>>> = const { RefCell::new(None) };
}
