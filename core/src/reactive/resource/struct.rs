use super::*;

/// Generation-scoped cancellation handle paired with an in-flight `Resource` load.
#[derive(Clone, Debug, Default, Getter)]
pub struct ResourceCancelToken {
    /// Atomic cancellation flag flipped when a newer load supersedes or cancels this request.
    #[get(pub(crate))]
    pub(crate) cancelled: Arc<AtomicBool>,
}

/// Copyable fine-grained reactive async resource handle supporting Stale-While-Revalidate and generation-scoped cancellation.
#[derive(Debug)]
pub struct Resource<ValueType>
where
    ValueType: 'static,
{
    /// Current reactive lifecycle state (`Idle`, `Loading`, `Revalidating`, `Ready`, `Error`).
    pub(crate) state: Signal<ResourceState<ValueType>>,
    /// Monotonic load generation preventing stale out-of-order completions from overwriting fresh data.
    pub(crate) generation: Signal<u64>,
    /// Active cancellation token for the latest in-flight request.
    pub(crate) token: Signal<ResourceCancelToken>,
    /// Whether refreshing from `Ready(v)` keeps showing stale data (`Revalidating(v)`) instead of clearing to `Loading`.
    pub(crate) swr: Signal<bool>,
    /// Fast boolean signal (`true` strictly during `ResourceState::Loading`) for O(1) `SuspenseBoundary` integration.
    pub(crate) loading_flag: Signal<bool>,
    /// Fast boolean signal (`true` strictly during `ResourceState::Revalidating`) for non-blocking refresh indicators.
    pub(crate) revalidating_flag: Signal<bool>,
}

/// Reactive loading boundary aggregating one or more `Resource` or boolean pending signals into a unified `SuspenseViewState`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SuspenseBoundary {
    /// Tracked initial-loading signals (`true` triggers `SuspenseViewState::Pending`).
    pub(crate) pending_sources: Signal<Vec<Signal<bool>>>,
    /// Tracked background-revalidation signals (`true` triggers `SuspenseViewState::Revalidating` when not pending).
    pub(crate) revalidating_sources: Signal<Vec<Signal<bool>>>,
}
