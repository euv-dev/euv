use super::*;

unsafe extern "C" {
    /// Dynamically opens a POSIX shared object.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Shared library name.
    /// - `i32` - Dynamic loader flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Library handle or null.
    pub(crate) fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    /// Resolves a symbol from an open POSIX shared object.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Library handle.
    /// - `*const c_char` - Null-terminated symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Symbol address or null.
    pub(crate) fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    /// Closes a POSIX shared object handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Library handle.
    ///
    /// # Returns
    ///
    /// - `i32` - Zero on success or a negative native error code.
    pub(crate) fn dlclose(handle: *mut c_void) -> i32;
}

/// Resolves one null-terminated ALSA symbol from an open library handle.
///
/// # Arguments
///
/// - `*mut c_void` - Handle returned by `dlopen`.
/// - `&'static str` - Symbol name without an embedded null byte.
///
/// # Returns
///
/// - `*mut c_void` - Symbol address or null.
pub(crate) fn resolve_symbol(library: *mut c_void, symbol: &'static str) -> *mut c_void {
    let Ok(name) = CString::new(symbol) else {
        return null_mut();
    };
    unsafe { dlsym(library, name.as_ptr().cast::<c_char>()) }
}

/// Converts one finite or non-finite float sample to clamped signed 16-bit PCM.
///
/// # Arguments
///
/// - `f32` - Interleaved input sample.
///
/// # Returns
///
/// - `i16` - Sanitized little-endian PCM sample value.
pub(crate) fn sanitize_sample(sample: f32) -> i16 {
    if sample.is_nan() {
        return 0;
    }
    (sample.clamp(-1.0, 1.0) * ALSA_PCM_FULL_SCALE).round() as i16
}
