use super::*;

/// Cache key identifying a rasterized VS Code SVG icon by path, pixel dimension, and dimmed state.
pub type VscodeRasterIconKey = (PathBuf, u32, bool);

/// Thread-local map of rasterized VS Code SVG icons cached as straight-RGBA8 buffers.
pub type VscodeRasterIconMap = HashMap<VscodeRasterIconKey, Option<VscodeRasterIcon>>;

/// Callback invoked when a user selects a file or directory row inside `EuvFileExplorer`.
pub type EuvFileExplorerCallback = Rc<RefCell<dyn FnMut(&str) + 'static>>;

/// Callback invoked when a user expands or collapses a directory row inside `EuvFileExplorer`.
pub type EuvFileExplorerToggleCallback = Rc<RefCell<dyn FnMut(&str, bool) + 'static>>;
