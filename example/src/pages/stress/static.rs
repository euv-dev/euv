use super::*;

/// Process-wide serialization lock guaranteeing strictly one stress benchmark runs at any instant.
pub(crate) static STRESS_EXECUTION_LOCK: RwLock<()> = RwLock::const_new(());
/// Atomic counter tracking how many stress benchmarks are actively executing right now.
pub(crate) static STRESS_ACTIVE_RUNNERS: AtomicUsize = AtomicUsize::new(0);
/// Atomic high-water mark recording the maximum concurrent stress benchmarks ever observed.
pub(crate) static STRESS_PEAK_CONCURRENT_RUNNERS: AtomicUsize = AtomicUsize::new(0);
