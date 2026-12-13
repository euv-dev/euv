use super::*;

/// Owns a nonblocking ALSA playback handle and its dynamically loaded API.
#[derive(Data, Debug)]
pub(crate) struct NativePcmSink {
    /// Resolved ALSA playback functions.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) api: AlsaPcmApi,
    /// Opaque ALSA PCM handle.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pcm: *mut c_void,
    /// Reusable little-endian stereo S16 conversion buffer.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) pcm_bytes: Vec<u8>,
}

/// ALSA playback function table resolved without a build dependency.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct AlsaPcmApi {
    /// Dynamic library handle kept alive until PCM closure.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) library: *mut c_void,
    /// Opens a named PCM stream.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) open: SndPcmOpen,
    /// Configures fixed PCM stream parameters.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) set_params: SndPcmSetParams,
    /// Enables nonblocking writes.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) nonblock: SndPcmNonblock,
    /// Writes interleaved PCM frames.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) writei: SndPcmWritei,
    /// Discards pending frames.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) drop_pcm: SndPcmSimple,
    /// Closes the PCM handle.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) close: SndPcmSimple,
    /// Releases the dynamic library handle.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) close_library: LinuxDlclose,
}
