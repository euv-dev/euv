use super::*;

/// Android AAudio output owned and closed on one native worker thread.
#[derive(Getter)]
pub(crate) struct NativePcmSink {
    /// Non-null opened output stream, never shared with the render thread.
    #[get(pub(super), type(copy))]
    pub(super) stream: NonNull<c_void>,
}
