use super::*;

/// Cache key identifying a rasterized VS Code SVG icon by absolute path, pixel dimension, and dimmed state.
pub type VscodeRasterIconKey = (PathBuf, u32, bool);

/// Process-wide map of rasterized VS Code SVG icons cached as straight-RGBA8 buffers.
pub type VscodeRasterIconMap = HashMap<VscodeRasterIconKey, Option<VscodeRasterIcon>>;
