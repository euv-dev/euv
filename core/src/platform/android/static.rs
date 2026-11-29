use super::*;

/// Process-wide cached `(ANativeWindow_setFrameRateWithChangeStrategy, ANativeWindow_setFrameRate)` pointers resolved once from `libandroid.so`.
pub(crate) static ANDROID_FRAME_RATE_SYMS: OnceLock<(usize, usize)> = OnceLock::new();
