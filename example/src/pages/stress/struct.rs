use super::*;

/// Measured performance telemetry for a single interactive UI stress benchmark scenario.
#[derive(Clone, Data, Debug, PartialEq)]
pub struct StressCaseResult {
    /// Stable scenario identifier matching one of `STRESS_ID_*`.
    pub(crate) id: String,
    /// Human-readable benchmark title displayed on the scenario card.
    pub(crate) title: String,
    /// Short category tag (`LIST`, `LAYOUT`, `REACTIVE`, `WASM OTA`, etc.).
    pub(crate) category: String,
    /// Short scenario workload description.
    pub(crate) description: String,
    /// Action button label triggering this scenario.
    pub(crate) button_label: String,
    /// Compliance status (`"IDLE"`, `"QUEUED"`, `"RUNNING"`, `"PASS"`, or `"OVER"`).
    pub(crate) status: String,
    /// Target per-iteration frame/operation latency budget in milliseconds.
    #[get(type(copy))]
    pub(crate) budget_ms: f64,
    /// Number of measured iterations executed in the most recent run.
    #[get(type(copy))]
    pub(crate) iterations: usize,
    /// Mean latency per iteration in milliseconds.
    #[get(type(copy))]
    pub(crate) avg_ms: f64,
    /// 95th-percentile latency per iteration in milliseconds.
    #[get(type(copy))]
    pub(crate) p95_ms: f64,
    /// Worst-case iteration latency in milliseconds.
    #[get(type(copy))]
    pub(crate) max_ms: f64,
    /// Formatted throughput readout (e.g. `"1,420 FPS"` or `"9,800 ops/s"`).
    pub(crate) throughput: String,
    /// Scenario-specific diagnostic details (node count, cache hits, shaded pixels, drift, etc.).
    pub(crate) details: String,
    /// Cumulative number of times the user has run this scenario in the current session.
    #[get(type(copy))]
    pub(crate) runs: u32,
}

/// Completed payload returned from an isolated serial stress benchmark worker.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug, Getter)]
pub(crate) struct StressWorkerOutput {
    /// Queue generation active when the scenario was dispatched, used to drop stale results after Reset.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Populated benchmark telemetry entry for the finished scenario.
    pub(crate) result: StressCaseResult,
    /// Total wall-clock elapsed duration for this scenario in milliseconds.
    #[get(type(copy))]
    pub(crate) elapsed_ms: f64,
}

/// Public snapshot of the Stress Lab serial execution queue and concurrency invariant counters.
#[derive(Clone, Debug, Eq, Getter, PartialEq)]
pub struct StressQueueSnapshot {
    /// Currently executing scenario identifier, if a benchmark is active.
    #[get(skip)]
    pub(crate) active_id: Option<String>,
    /// Number of additional scenarios waiting in FIFO order behind the active run.
    #[get(type(copy))]
    pub(crate) pending_len: usize,
    /// Number of benchmarks currently executing on this queue (`0` or `1`).
    #[get(type(copy))]
    pub(crate) current_running: usize,
    /// Peak concurrent benchmarks ever observed on this queue (invariant: `<= 1`).
    #[get(type(copy))]
    pub(crate) max_concurrent_running: usize,
    /// Exact ordered list of scenario identifiers executed by this queue.
    pub(crate) execution_order: Vec<String>,
}

/// Internal FIFO serial execution queue ensuring benchmarks run strictly one at a time without competing CPU load.
#[derive(Data, Default)]
pub(crate) struct StressSerialQueueState {
    /// Ordered FIFO queue of scenario IDs waiting to execute serially.
    pub(crate) pending: VecDeque<String>,
    /// Scenario ID currently executing (`None` when idle).
    #[get(skip)]
    pub(crate) active_id: Option<String>,
    /// Monotonic generation bumped on reset so in-flight stale workers are cleanly ignored.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Total number of scenarios scheduled in the active serial batch.
    #[get(type(copy))]
    pub(crate) batch_total: usize,
    /// Number of scenarios completed in the active serial batch.
    #[get(type(copy))]
    pub(crate) batch_completed: usize,
    /// Accumulated wall-clock milliseconds for the active serial batch.
    #[get(type(copy))]
    pub(crate) batch_elapsed_ms: f64,
    /// Single active off-thread benchmark worker (`None` when idle or on `wasm32`).
    #[cfg(not(target_arch = "wasm32"))]
    #[get(skip)]
    pub(crate) active_worker: Option<BackgroundTask<StressWorkerOutput>>,
    /// Number of active benchmarks currently executing on this queue (`0` or `1`).
    #[get(type(copy))]
    pub(crate) current_running: usize,
    /// Peak concurrent active benchmarks ever observed on this queue.
    #[get(type(copy))]
    pub(crate) max_concurrent_running: usize,
    /// Recorded FIFO execution order of every scenario executed by this queue.
    pub(crate) execution_order: Vec<String>,
}

/// RAII drop guard maintaining accurate active-runner counts even across early returns.
pub(crate) struct StressRunnerGuard;
