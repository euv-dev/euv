use super::*;

/// Desktop and terminal build targets handled by `cli/src/builder/desktop/`.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum DesktopTargetKind {
    /// macOS native AppKit/Metal client (`euv.icns`, `.tar.gz`).
    Macos,
    /// Windows native Win32/D3D12 client (`euv.ico`, `.zip`).
    Windows,
    /// Linux native Wayland/X11/Vulkan client (`euv.png`, `.tar.gz`).
    Linux,
    /// Interactive PTY Terminal UI client (`.tar.gz`).
    Tui,
    /// Static/pipe CLI terminal binary (`.tar.gz`).
    Cli,
}
