/// Lifecycle state of an asynchronous reactive `Resource<T>` with Stale-While-Revalidate support.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ResourceState<ValueType> {
    /// No load has started yet or the resource was explicitly invalidated.
    #[default]
    Idle,
    /// Initial load is in flight with no prior cached value available.
    Loading,
    /// A refresh is in flight while the previous ready value remains visible (Stale-While-Revalidate).
    Revalidating(ValueType),
    /// Latest load succeeded and holds a fresh value.
    Ready(ValueType),
    /// Latest load failed with an error message.
    Error(String),
}

/// Aggregated visual loading state exposed by a `SuspenseBoundary`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SuspenseViewState {
    /// All tracked resources have data ready or are idle.
    #[default]
    Ready,
    /// At least one tracked resource is performing an initial load without cached data.
    Pending,
    /// All tracked resources have cached data, while at least one is refreshing in the background.
    Revalidating,
}
