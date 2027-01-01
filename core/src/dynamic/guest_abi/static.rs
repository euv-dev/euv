use super::*;

thread_local! {
    /// Reusable command and text-buffer pool eliminating per-frame heap allocations during `DisplayListWireCodec::decode_into_with_resolver`.
    pub(crate) static WIRE_DECODE_SCRATCH: RefCell<(Vec<DrawCommand>, Vec<String>)> =
        const { RefCell::new((Vec::new(), Vec::new())) };
}
