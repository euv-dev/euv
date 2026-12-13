use super::*;

/// Opens an ALSA PCM playback handle.
pub(crate) type SndPcmOpen = unsafe extern "C" fn(*mut *mut c_void, *const c_char, i32, i32) -> i32;
/// Configures ALSA PCM format, access, channels, rate, and latency.
pub(crate) type SndPcmSetParams =
    unsafe extern "C" fn(*mut c_void, i32, i32, u32, u32, i32, u32) -> i32;
/// Enables or disables ALSA nonblocking operation.
pub(crate) type SndPcmNonblock = unsafe extern "C" fn(*mut c_void, i32) -> i32;
/// Writes interleaved ALSA PCM frames and returns accepted frames or a negative error.
pub(crate) type SndPcmWritei = unsafe extern "C" fn(*mut c_void, *const c_void, usize) -> isize;
/// Performs a single-state ALSA PCM operation.
pub(crate) type SndPcmSimple = unsafe extern "C" fn(*mut c_void) -> i32;
/// Closes a POSIX shared object handle.
pub(crate) type LinuxDlclose = unsafe extern "C" fn(*mut c_void) -> i32;
