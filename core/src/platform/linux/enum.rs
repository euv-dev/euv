use super::*;

/// Explicit Linux presentation outcome separating committed frames, clean unchanged skips, and hard surface errors.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LinuxPresentOutcome {
    /// Framebuffer pixels or GPU commands were attached, damaged, committed, and flushed to the display server.
    Submitted,
    /// Zero dirty regions changed since the previous committed frame; skipped cleanly without redundant submission.
    #[default]
    SkippedUnchanged,
    /// Presentation failed due to missing surface/shm/display resources, buffer exhaustion, or compositor I/O error.
    Failed,
}

/// Active Linux rendering and presentation transport selected for a native window.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LinuxPresentationMode {
    /// Direct Vulkan WSI GPU presentation (`VK_KHR_wayland_surface` or `VK_KHR_xlib_surface`, `cpu_mirror_active = false`).
    GpuDirect,
    /// Real double-buffered Wayland `wl_shm` software presentation (`cpu_mirror_active = true`).
    WaylandShmSoftware,
    /// X11 multi-rect dirty `XPutImage` / MIT-SHM software presentation (`cpu_mirror_active = true`).
    #[default]
    X11Software,
}

/// Normalized event queued by Wayland `zwp_text_input_v3` double-buffered `done` commits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WaylandImeEmittedEvent {
    /// IME composition lifecycle, pre-edit, or commit payload.
    Ime(ImeEvent),
    /// Synthetic editing key (`Backspace` or `Delete`) emitted for `delete_surrounding_text`.
    KeyDown(KeyCode),
}
