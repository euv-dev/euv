use super::*;

/// Process-wide cache of rasterized VS Code SVG icons (`(path, size_px, dimmed)` -> RGBA8 buffer).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) static VSCODE_SVG_ICON_CACHE: OnceLock<Mutex<VscodeRasterIconMap>> = OnceLock::new();

/// Process-wide cached active VS Code file icon theme (e.g. `vscode-icons`).
pub(crate) static VSCODE_ACTIVE_ICON_THEME: OnceLock<Arc<VscodeIconTheme>> = OnceLock::new();

/// Process-wide cached Light VS Code Explorer palette (defaulting to Eva Light Bold).
pub(crate) static VSCODE_LIGHT_EXPLORER_PALETTE: OnceLock<VscodeExplorerPalette> = OnceLock::new();

/// Process-wide cached Dark VS Code Explorer palette (defaulting to Eva Dark Bold).
pub(crate) static VSCODE_DARK_EXPLORER_PALETTE: OnceLock<VscodeExplorerPalette> = OnceLock::new();
