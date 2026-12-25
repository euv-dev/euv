use super::*;

/// Dynamically resolved `libaaudio.so` function table so APKs run on Android 7.0+ (API 24+) without static AAudio link failures.
#[derive(Clone, Copy, Getter)]
pub(crate) struct AaudioApi {
    /// Dynamic `libaaudio.so` handle kept alive until stream teardown.
    #[get(pub(super), type(copy))]
    pub(super) library: *mut c_void,
    /// `AAudio_createStreamBuilder` entry point.
    #[get(pub(super), type(copy))]
    pub(super) create_builder: AaudioCreateBuilderFn,
    /// `AAudioStreamBuilder_delete` entry point.
    #[get(pub(super), type(copy))]
    pub(super) delete_builder: AaudioHandleResultFn,
    /// `AAudioStreamBuilder_openStream` entry point.
    #[get(pub(super), type(copy))]
    pub(super) open_stream: AaudioOpenStreamFn,
    /// `AAudioStreamBuilder_setSampleRate` entry point.
    #[get(pub(super), type(copy))]
    pub(super) set_sample_rate: AaudioBuilderSetIntFn,
    /// `AAudioStreamBuilder_setChannelCount` entry point.
    #[get(pub(super), type(copy))]
    pub(super) set_channel_count: AaudioBuilderSetIntFn,
    /// Optional `AAudioStreamBuilder_setUsage` entry point (API 28+).
    #[get(pub(super), type(copy))]
    pub(super) set_usage: Option<AaudioBuilderSetIntFn>,
    /// Optional `AAudioStreamBuilder_setContentType` entry point (API 28+).
    #[get(pub(super), type(copy))]
    pub(super) set_content_type: Option<AaudioBuilderSetIntFn>,
    /// `AAudioStreamBuilder_setPerformanceMode` entry point.
    #[get(pub(super), type(copy))]
    pub(super) set_performance_mode: AaudioBuilderSetIntFn,
    /// `AAudioStreamBuilder_setFormat` entry point.
    #[get(pub(super), type(copy))]
    pub(super) set_format: AaudioBuilderSetIntFn,
    /// `AAudioStream_requestStart` entry point.
    #[get(pub(super), type(copy))]
    pub(super) request_start: AaudioHandleResultFn,
    /// `AAudioStream_requestStop` entry point.
    #[get(pub(super), type(copy))]
    pub(super) request_stop: AaudioHandleResultFn,
    /// `AAudioStream_close` entry point.
    #[get(pub(super), type(copy))]
    pub(super) close_stream: AaudioHandleResultFn,
    /// `AAudioStream_write` entry point.
    #[get(pub(super), type(copy))]
    pub(super) write_stream: AaudioStreamWriteFn,
    /// `AAudioStream_getFramesPerBurst` entry point.
    #[get(pub(super), type(copy))]
    pub(super) get_frames_per_burst: AaudioHandleResultFn,
    /// `AAudioStream_setBufferSizeInFrames` entry point.
    #[get(pub(super), type(copy))]
    pub(super) set_buffer_size: AaudioStreamSetIntFn,
    /// `dlclose` handle release callback.
    #[get(pub(super), type(copy))]
    pub(super) close_library: AaudioDlcloseFn,
}

/// Android AAudio output owned and closed on one native worker thread.
#[derive(Getter)]
pub(crate) struct NativePcmSink {
    /// Dynamically resolved `libaaudio.so` API table.
    #[get(pub(super), type(copy))]
    pub(super) api: AaudioApi,
    /// Non-null opened output stream, never shared with the render thread.
    #[get(pub(super), type(copy))]
    pub(super) stream: NonNull<c_void>,
}
