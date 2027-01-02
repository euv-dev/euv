use super::*;

/// Subscriber handle stored on reactive signal and memo dependency graphs.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SubscriberId {
    /// A memoized derived computation subscriber.
    Memo(MemoId),
    /// A side-effect subscriber.
    Effect(EffectId),
}

/// Source dependency handle recorded by an active observer.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum DependencyId {
    /// Dependency on a source signal.
    Signal(SignalId),
    /// Dependency on a memoized computation.
    Memo(MemoId),
}

/// Propagation state for glitch-free push-pull memo evaluation.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum NodeState {
    /// Cached value is up to date.
    #[default]
    Clean,
    /// Upstream dependency may have changed and requires verification.
    Check,
    /// Guaranteed dirty and must recompute before reading.
    Dirty,
}

/// Zero-allocation snapshot of upstream `MemoId` dependencies during `NodeState::Check` verification.
#[derive(Clone, Copy, Debug)]
pub(crate) enum MemoCheckDeps {
    /// Up to four upstream memo dependencies stored inline on the stack without heap allocation.
    Inline([MemoId; 4], u8),
    /// Cursor-sliced `(start, end)` range in `ReactiveRuntime::check_scratch` for five or more memo dependencies.
    Spill(usize, usize),
}

/// Fused single-borrow preparation outcome for reading a typed `Memo<T>`.
pub(crate) enum MemoReadPrep<ValueType> {
    /// Target memo slot is disposed or invalid.
    Dead,
    /// Memo was already `NodeState::Clean`; dependency tracked and value cloned in one borrow.
    Ready(Option<ValueType>),
    /// Memo is `NodeState::Dirty`; compute closure, prior value, and isolation token staged with tracking frame pushed.
    Compute(MemoComputeFn, SignalSlot, Option<ReactiveIsolationContext>),
    /// Memo is `NodeState::Check`; upstream memo dependencies extracted for pull verification.
    Check(MemoCheckDeps),
}

/// Fused single-borrow preparation outcome for `evaluate_memo`.
pub(crate) enum MemoEvalPrep {
    /// Memo is already `NodeState::Clean` or disposed and requires no work.
    Clean,
    /// Memo is `NodeState::Dirty`; compute closure, prior value, and isolation token staged with tracking frame pushed.
    Compute(MemoComputeFn, SignalSlot, Option<ReactiveIsolationContext>),
    /// Memo is `NodeState::Check`; upstream memo dependencies extracted for pull verification.
    Check(MemoCheckDeps),
}

/// Result of a single fused pending-effect drain step inside `flush_effects`.
pub(crate) enum FlushStep {
    /// No pending effects remain; `flushing` has been cleared and scratch capacity preserved.
    Done,
    /// Exactly one pending effect popped without touching batch scratch buffers.
    Single(EffectId),
    /// Multiple live pending effects drained into the reusable buffer with a sortedness flag.
    Batch(Vec<(u32, EffectId)>, bool),
}

/// Zero-allocation copyable subscriber dispatch target for inline dirty propagation.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DirtyTarget {
    /// Zero downstream subscribers; dirty propagation exits immediately.
    Empty,
    /// Single downstream packed subscriber tag handled inline without touching `dirty_queue`.
    One(u32),
    /// Two downstream packed subscriber tags handled inline without touching `dirty_queue`.
    Two(u32, u32),
    /// Three or more subscribers walked from the source's intrusive subscriber list through `dirty_queue`.
    Many,
}
