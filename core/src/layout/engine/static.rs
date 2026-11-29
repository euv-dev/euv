use super::*;

thread_local! {
    /// Per-thread reusable overflow scratch buffers used by `hit_test` only above stack thresholds.
    pub(crate) static HIT_TEST_SCRATCH: RefCell<HitTestScratch> = RefCell::new(HitTestScratch::default());
}
