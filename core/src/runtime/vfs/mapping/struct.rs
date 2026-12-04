use super::*;

/// Read-only backing byte mapping for an `.euvpak` virtual filesystem archive.
#[derive(Clone, Debug, Default)]
pub struct EuvPakMapping {
    /// Zero-copy owned backing buffer (or fallback read buffer before OS `mmap` activation).
    pub(crate) bytes: Arc<Vec<u8>>,
    /// True when this mapping is backed by an OS virtual memory map.
    pub(crate) is_os_mapped: bool,
}
