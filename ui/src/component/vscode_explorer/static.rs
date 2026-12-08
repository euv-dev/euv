use super::*;

/// Lazily decoded process-wide embedded official `vscode-icons` bundle (lock-free after initialization).
pub(crate) static EMBEDDED_VSCODE_ICONS_BUNDLE: OnceLock<EmbeddedVscodeIconsBundle> =
    OnceLock::new();

/// Process-wide cached active VS Code file icon theme (local extension when installed, otherwise embedded `vscode-icons`).
pub(crate) static VSCODE_ACTIVE_ICON_THEME: OnceLock<Arc<VscodeIconTheme>> = OnceLock::new();

/// Process-wide cached Light VS Code Explorer palette (defaulting to Eva Light Bold).
pub(crate) static VSCODE_LIGHT_EXPLORER_PALETTE: OnceLock<VscodeExplorerPalette> = OnceLock::new();

/// Process-wide cached Dark VS Code Explorer palette (defaulting to Eva Dark Bold).
pub(crate) static VSCODE_DARK_EXPLORER_PALETTE: OnceLock<VscodeExplorerPalette> = OnceLock::new();

thread_local! {
    /// Lock-free thread-local cache of rasterized VS Code SVG icons (`(path, size_px, dimmed)` -> RGBA8 buffer) shared across native and WebAssembly targets.
    pub(crate) static VSCODE_SVG_ICON_CACHE: RefCell<VscodeRasterIconMap> = RefCell::new(HashMap::new());
}
