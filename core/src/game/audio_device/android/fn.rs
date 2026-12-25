use super::*;

/// Converts a nonblocking AAudio write result to an accepted stereo frame count.
///
/// # Arguments
///
/// - `i32` - Frame count or a negative native status.
///
/// # Returns
///
/// - `Result<usize, AudioOutputError>` - Accepted frames or a stream failure.
pub(crate) fn aaudio_write_result(accepted: i32) -> Result<usize, AudioOutputError> {
    if accepted == AAUDIO_ERROR_WOULD_BLOCK {
        return Ok(0);
    }
    usize::try_from(accepted).map_err(|_| AudioOutputError::StartFailed(accepted))
}

#[cfg(target_os = "android")]
unsafe extern "C" {
    /// Dynamically opens a POSIX shared object on Android.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated shared library name.
    /// - `i32` - Loader flags (`RTLD_NOW`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Library handle or null when absent on older API levels.
    pub(crate) fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;

    /// Resolves a symbol from an open Android shared object handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Library handle returned by `dlopen`.
    /// - `*const c_char` - Null-terminated symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Symbol address or null.
    pub(crate) fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;

    /// Closes an open Android shared object handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Library handle returned by `dlopen`.
    ///
    /// # Returns
    ///
    /// - `i32` - Zero on success or a non-zero error code.
    pub(crate) fn dlclose(handle: *mut c_void) -> i32;
}

/// Resolves one null-terminated AAudio symbol from an opened `libaaudio.so` handle.
///
/// # Arguments
///
/// - `*mut c_void` - Open `libaaudio.so` library handle.
/// - `&'static str` - Symbol name without embedded null bytes.
///
/// # Returns
///
/// - `*mut c_void` - Symbol pointer or null when unavailable on the device API level.
#[cfg(target_os = "android")]
pub(crate) fn resolve_aaudio_symbol(library: *mut c_void, symbol: &'static str) -> *mut c_void {
    let Ok(name) = CString::new(symbol) else {
        return null_mut();
    };
    // SAFETY: `library` is a live handle returned by `dlopen` and `name` is null-terminated.
    unsafe { dlsym(library, name.as_ptr().cast::<c_char>()) }
}
