/// Error returned when an `.euvpak` archive file cannot be opened or read from disk.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_EUVPAK_OPEN_FAILED: &str = "euvpak: failed to open archive";

/// Error returned when the OS descriptor or handle for an `.euvpak` file is invalid.
#[cfg(any(unix, windows))]
pub(crate) const ERR_EUVPAK_INVALID_HANDLE: &str = "euvpak: invalid OS file handle";

/// Error returned when `open_mmap` is invoked on `wasm32` where filesystem mapping is unavailable.
#[cfg(target_arch = "wasm32")]
pub(crate) const ERR_EUVPAK_WASM_UNSUPPORTED: &str =
    "euvpak: filesystem mmap unavailable on wasm32; use from_bytes";
