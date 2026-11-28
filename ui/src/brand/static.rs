use super::*;

/// Process-wide cached RGBA8 `ImageBuffer` decoded from the canonical `euv.png` brand logo.
pub(crate) static EUV_BRAND_LOGO_CACHE: OnceLock<ImageBuffer> = OnceLock::new();
