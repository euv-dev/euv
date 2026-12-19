use super::*;

thread_local! {
    /// Thread-local bounded text shaping cache backing whole-run OS shaping and BiDi measurement.
    pub(crate) static TEXT_SHAPING_CACHE: RefCell<TextShapingCache> = RefCell::new(TextShapingCache::default());
    /// Thread-local reusable scratch buffers eliminating per-line BiDi and visual-cluster heap allocations.
    pub(crate) static BIDI_LINE_SCRATCH: RefCell<BidiLineScratch> = RefCell::new(BidiLineScratch::default());
}
