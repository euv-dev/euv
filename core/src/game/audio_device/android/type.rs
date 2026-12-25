use super::*;

/// Allocates an AAudio stream builder.
pub(crate) type AaudioCreateBuilderFn = unsafe extern "C" fn(*mut *mut c_void) -> i32;
/// Releases an AAudio stream builder or controls a stream handle.
pub(crate) type AaudioHandleResultFn = unsafe extern "C" fn(*mut c_void) -> i32;
/// Opens a configured AAudio stream from a builder.
pub(crate) type AaudioOpenStreamFn = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32;
/// Sets an integer configuration property on an AAudio stream builder.
pub(crate) type AaudioBuilderSetIntFn = unsafe extern "C" fn(*mut c_void, i32);
/// Configures a stream buffer size in frames.
pub(crate) type AaudioStreamSetIntFn = unsafe extern "C" fn(*mut c_void, i32) -> i32;
/// Writes interleaved audio frames to an opened AAudio stream.
pub(crate) type AaudioStreamWriteFn =
    unsafe extern "C" fn(*mut c_void, *const c_void, i32, i64) -> i32;
/// Closes a POSIX shared library handle returned by `dlopen`.
pub(crate) type AaudioDlcloseFn = unsafe extern "C" fn(*mut c_void) -> i32;
