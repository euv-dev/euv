use super::*;

/// Cancellation operations for `ResourceCancelToken`.
impl ResourceCancelToken {
    /// Creates an active, non-cancelled `ResourceCancelToken`.
    ///
    /// # Returns
    ///
    /// - `Self` - Fresh cancellation token.
    #[must_use]
    pub fn fresh() -> Self {
        Self {
            cancelled: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Marks this request token as cancelled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cancellation token reference.
    pub fn cancel(&self) {
        self.get_cancelled().store(true, Ordering::Release);
    }

    /// Returns `true` if `cancel()` has been invoked on this token.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Cancellation token reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether this token has been cancelled.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.get_cancelled().load(Ordering::Acquire)
    }
}

/// Manual `Clone` implementation so `Resource<T>` is always `Copy` regardless of `T`.
impl<ValueType> Clone for Resource<ValueType>
where
    ValueType: 'static,
{
    /// Copies the lightweight arena-backed resource handle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle to copy.
    ///
    /// # Returns
    ///
    /// - `Self` - Identical copy of the resource handle.
    fn clone(&self) -> Self {
        *self
    }
}

/// Marker `Copy` implementation for `Resource<T>`.
impl<ValueType> Copy for Resource<ValueType> where ValueType: 'static {}

/// Equality comparison by underlying reactive state signal identity.
impl<ValueType> PartialEq for Resource<ValueType>
where
    ValueType: 'static,
{
    /// Compares two `Resource<T>` handles by their underlying reactive state signal ID.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left-hand resource handle.
    /// - `&Self` - Right-hand resource handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both handles point to the same resource slot.
    fn eq(&self, other: &Self) -> bool {
        let Self { state, .. } = *self;
        let Self {
            state: other_state, ..
        } = *other;
        state == other_state
    }
}

/// Reflexive equality for `Resource<T>`.
impl<ValueType> Eq for Resource<ValueType> where ValueType: 'static {}

/// Default idle `Resource<T>` allocation with Stale-While-Revalidate enabled.
impl<ValueType> Default for Resource<ValueType>
where
    ValueType: 'static,
{
    /// Creates an idle `Resource<T>` with SWR enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Idle resource handle.
    fn default() -> Self {
        Self::idle()
    }
}

/// Lifecycle, cancellation, and Stale-While-Revalidate operations for `Resource<T>`.
impl<ValueType> Resource<ValueType>
where
    ValueType: 'static,
{
    /// Allocates a new idle `Resource<T>` with Stale-While-Revalidate enabled by default.
    ///
    /// # Returns
    ///
    /// - `Self` - Copyable reactive resource handle.
    #[must_use]
    pub fn idle() -> Self {
        Self {
            state: Signal::new(ResourceState::Idle),
            generation: Signal::new(0),
            token: Signal::new(ResourceCancelToken::fresh()),
            swr: Signal::new(true),
            loading_flag: Signal::new(false),
            revalidating_flag: Signal::new(false),
        }
    }

    /// Allocates a new `Resource<T>` pre-seeded in `ResourceState::Ready(initial)` with SWR enabled.
    ///
    /// # Arguments
    ///
    /// - `ValueType` - Initial cached ready value.
    ///
    /// # Returns
    ///
    /// - `Self` - Pre-populated copyable reactive resource handle.
    #[must_use]
    pub fn with_initial(initial: ValueType) -> Self {
        Self {
            state: Signal::new(ResourceState::Ready(initial)),
            generation: Signal::new(0),
            token: Signal::new(ResourceCancelToken::fresh()),
            swr: Signal::new(true),
            loading_flag: Signal::new(false),
            revalidating_flag: Signal::new(false),
        }
    }

    /// Enables or disables Stale-While-Revalidate transitions when reloading from `Ready`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    /// - `bool` - `true` to keep serving stale data during refresh, `false` to reset to `Loading`.
    pub fn set_swr(&self, enabled: bool) {
        let Self { swr, .. } = *self;
        swr.set(enabled);
    }

    /// Returns whether Stale-While-Revalidate is currently enabled on this resource.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Active SWR policy flag.
    #[must_use]
    pub fn is_swr_enabled(&self) -> bool {
        let Self { swr, .. } = *self;
        swr.get_untracked()
    }

    /// Returns the current monotonic load generation counter.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `u64` - Active generation number.
    #[must_use]
    pub fn generation(&self) -> u64 {
        let Self { generation, .. } = *self;
        generation.get_untracked()
    }

    /// Returns the `Signal<bool>` indicating initial `Loading` state for `SuspenseBoundary`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive loading indicator signal.
    #[must_use]
    pub fn loading_signal(&self) -> Signal<bool> {
        let Self { loading_flag, .. } = *self;
        loading_flag
    }

    /// Returns the `Signal<bool>` indicating background `Revalidating` state for `SuspenseBoundary`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `Signal<bool>` - Reactive background-refresh indicator signal.
    #[must_use]
    pub fn revalidating_signal(&self) -> Signal<bool> {
        let Self {
            revalidating_flag, ..
        } = *self;
        revalidating_flag
    }

    /// Returns whether this resource is in initial `Loading` state (tracks dependency).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when performing an initial load without cached data.
    #[must_use]
    pub fn is_loading(&self) -> bool {
        let Self { loading_flag, .. } = *self;
        loading_flag.get()
    }

    /// Returns whether this resource is refreshing stale data in the background (tracks dependency).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when in `ResourceState::Revalidating`.
    #[must_use]
    pub fn is_revalidating(&self) -> bool {
        let Self {
            revalidating_flag, ..
        } = *self;
        revalidating_flag.get()
    }
}

/// Clone-requiring state reads, SWR transitions, and completion committers on `Resource<T>`.
impl<ValueType> Resource<ValueType>
where
    ValueType: Clone + 'static,
{
    /// Reads the current `ResourceState<T>` and subscribes the active reactive observer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `ResourceState<ValueType>` - Cloned resource state.
    #[must_use]
    pub fn state(&self) -> ResourceState<ValueType> {
        let Self { state, .. } = *self;
        state.get()
    }

    /// Returns the latest available value (`Ready(v)` or stale `Revalidating(v)`) and tracks dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `Option<ValueType>` - Fresh or stale value if available.
    #[must_use]
    pub fn latest(&self) -> Option<ValueType> {
        match self.state() {
            ResourceState::Ready(val) | ResourceState::Revalidating(val) => Some(val),
            ResourceState::Idle | ResourceState::Loading | ResourceState::Error(_) => None,
        }
    }

    /// Returns the current error message when in `ResourceState::Error`, tracking dependency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Error string if failed.
    #[must_use]
    pub fn error(&self) -> Option<String> {
        match self.state() {
            ResourceState::Error(msg) => Some(msg),
            ResourceState::Idle
            | ResourceState::Loading
            | ResourceState::Revalidating(_)
            | ResourceState::Ready(_) => None,
        }
    }

    /// Starts a new load generation, cancelling any prior in-flight request token and applying SWR transitions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    ///
    /// # Returns
    ///
    /// - `(u64, ResourceCancelToken)` - New generation identifier and fresh cancellation token.
    #[must_use]
    pub fn begin_load(&self) -> (u64, ResourceCancelToken) {
        let Self {
            state,
            generation,
            token,
            swr,
            loading_flag,
            revalidating_flag,
        } = *self;
        let prev_token: ResourceCancelToken = token.get_untracked();
        prev_token.cancel();
        let next_gen: u64 = generation.get_untracked().wrapping_add(1).max(1);
        let next_token: ResourceCancelToken = ResourceCancelToken::fresh();
        let swr_on: bool = swr.get_untracked();
        let prev_state: ResourceState<ValueType> = state.get_untracked();
        let (next_state, is_loading, is_reval): (ResourceState<ValueType>, bool, bool) =
            match prev_state {
                ResourceState::Ready(val) | ResourceState::Revalidating(val) if swr_on => {
                    (ResourceState::Revalidating(val), false, true)
                }
                _ => (ResourceState::Loading, true, false),
            };
        batch(move || {
            generation.set(next_gen);
            token.set(next_token.clone());
            state.set(next_state);
            loading_flag.set(is_loading);
            revalidating_flag.set(is_reval);
        });
        (next_gen, token.get_untracked())
    }

    /// Commits a successful load result if `gen_id` matches the active non-cancelled generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    /// - `u64` - Generation returned by `begin_load()`.
    /// - `ValueType` - Loaded value to commit.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when committed, `false` when discarded as stale or cancelled.
    pub fn resolve(&self, gen_id: u64, value: ValueType) -> bool {
        let Self {
            state,
            generation,
            token,
            loading_flag,
            revalidating_flag,
            ..
        } = *self;
        if generation.get_untracked() != gen_id || token.get_untracked().is_cancelled() {
            return false;
        }
        batch(move || {
            state.set(ResourceState::Ready(value));
            loading_flag.set(false);
            revalidating_flag.set(false);
        });
        true
    }

    /// Commits a load failure if `gen_id` matches the active non-cancelled generation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    /// - `u64` - Generation returned by `begin_load()`.
    /// - `String` - Error diagnostic message.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when committed, `false` when discarded as stale or cancelled.
    pub fn reject(&self, gen_id: u64, error_message: String) -> bool {
        let Self {
            state,
            generation,
            token,
            loading_flag,
            revalidating_flag,
            ..
        } = *self;
        if generation.get_untracked() != gen_id || token.get_untracked().is_cancelled() {
            return false;
        }
        batch(move || {
            state.set(ResourceState::Error(error_message));
            loading_flag.set(false);
            revalidating_flag.set(false);
        });
        true
    }

    /// Cancels any active load, reverting `Revalidating(v)` back to `Ready(v)` or `Loading` back to `Idle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    pub fn cancel(&self) {
        let Self {
            state,
            generation,
            token,
            loading_flag,
            revalidating_flag,
            ..
        } = *self;
        token.get_untracked().cancel();
        let next_gen: u64 = generation.get_untracked().wrapping_add(1);
        let restored: ResourceState<ValueType> = match state.get_untracked() {
            ResourceState::Revalidating(val) => ResourceState::Ready(val),
            ResourceState::Loading => ResourceState::Idle,
            other => other,
        };
        batch(move || {
            generation.set(next_gen);
            state.set(restored);
            loading_flag.set(false);
            revalidating_flag.set(false);
        });
    }

    /// Cancels any active load and resets cached data back to `ResourceState::Idle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    pub fn invalidate(&self) {
        let Self {
            state,
            generation,
            token,
            loading_flag,
            revalidating_flag,
            ..
        } = *self;
        token.get_untracked().cancel();
        let next_gen: u64 = generation.get_untracked().wrapping_add(1);
        batch(move || {
            generation.set(next_gen);
            state.set(ResourceState::Idle);
            loading_flag.set(false);
            revalidating_flag.set(false);
        });
    }

    /// Executes a synchronous or pre-fetched loader closure under a fresh generation and cancellation token.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Resource handle.
    /// - `FetchFn` - Closure receiving `&ResourceCancelToken` and returning `Result<ValueType, String>`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the fetch result committed cleanly (not superseded/cancelled).
    pub fn load_with<FetchFn>(&self, fetcher: FetchFn) -> bool
    where
        FetchFn: FnOnce(&ResourceCancelToken) -> Result<ValueType, String>,
    {
        let (gen_id, cancel_token): (u64, ResourceCancelToken) = self.begin_load();
        match fetcher(&cancel_token) {
            Ok(val) => self.resolve(gen_id, val),
            Err(err) => self.reject(gen_id, err),
        }
    }
}

/// Default empty `SuspenseBoundary`.
impl Default for SuspenseBoundary {
    /// Creates a `SuspenseBoundary` tracking zero resources (`SuspenseViewState::Ready`).
    ///
    /// # Returns
    ///
    /// - `Self` - Empty suspense boundary.
    fn default() -> Self {
        Self::empty()
    }
}

/// Resource aggregation and reactive view switching for `SuspenseBoundary`.
impl SuspenseBoundary {
    /// Allocates an empty reactive `SuspenseBoundary`.
    ///
    /// # Returns
    ///
    /// - `Self` - Copyable suspense boundary handle.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            pending_sources: Signal::new(Vec::new()),
            revalidating_sources: Signal::new(Vec::new()),
        }
    }

    /// Registers a `Resource<T>` so its initial-loading and background-revalidating signals drive this boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    /// - `&Resource<ValueType>` - Resource to track.
    pub fn track_resource<ValueType>(&self, resource: &Resource<ValueType>)
    where
        ValueType: 'static,
    {
        let Self {
            pending_sources,
            revalidating_sources,
        } = *self;
        let load_sig: Signal<bool> = resource.loading_signal();
        let reval_sig: Signal<bool> = resource.revalidating_signal();
        pending_sources.update(move |list: &mut Vec<Signal<bool>>| {
            if !list.contains(&load_sig) {
                list.push(load_sig);
                true
            } else {
                false
            }
        });
        revalidating_sources.update(move |list: &mut Vec<Signal<bool>>| {
            if !list.contains(&reval_sig) {
                list.push(reval_sig);
                true
            } else {
                false
            }
        });
    }

    /// Registers a standalone boolean loading signal with this boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    /// - `Signal<bool>` - Boolean pending indicator signal.
    pub fn track_pending(&self, pending_sig: Signal<bool>) {
        let Self {
            pending_sources, ..
        } = *self;
        pending_sources.update(move |list: &mut Vec<Signal<bool>>| {
            if !list.contains(&pending_sig) {
                list.push(pending_sig);
                true
            } else {
                false
            }
        });
    }

    /// Evaluates the aggregated `SuspenseViewState` while tracking every registered source signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    ///
    /// # Returns
    ///
    /// - `SuspenseViewState` - `Pending`, `Revalidating`, or `Ready`.
    #[must_use]
    pub fn view_state(&self) -> SuspenseViewState {
        let Self {
            pending_sources,
            revalidating_sources,
        } = *self;
        let mut any_pending: bool = false;
        for sig in pending_sources.get() {
            if sig.get() {
                any_pending = true;
            }
        }
        let mut any_revalidating: bool = false;
        for sig in revalidating_sources.get() {
            if sig.get() {
                any_revalidating = true;
            }
        }
        if any_pending {
            SuspenseViewState::Pending
        } else if any_revalidating {
            SuspenseViewState::Revalidating
        } else {
            SuspenseViewState::Ready
        }
    }

    /// Returns `true` when at least one tracked source is in initial `Pending` state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether fallback UI should currently be displayed.
    #[must_use]
    pub fn is_pending(&self) -> bool {
        self.view_state() == SuspenseViewState::Pending
    }

    /// Returns `true` when cached content is visible while at least one tracked resource is revalidating.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether a non-blocking revalidation indicator should be displayed.
    #[must_use]
    pub fn is_revalidating(&self) -> bool {
        self.view_state() == SuspenseViewState::Revalidating
    }

    /// Mounts a reactive container that switches between `fallback_builder` (while `Pending`) and `content_builder` (when `Ready` or `Revalidating`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Suspense boundary handle.
    /// - `&mut Context` - Active UI build context.
    /// - `Style` - Container style for the suspense host view.
    /// - `FallbackFn` - Builder invoked whenever the boundary enters `SuspenseViewState::Pending`.
    /// - `ContentFn` - Builder invoked whenever the boundary is `Ready` or `Revalidating`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted host container node.
    #[must_use]
    pub fn mount<FallbackFn, ContentFn>(
        &self,
        ctx: &mut Context,
        container_style: Style,
        fallback_builder: FallbackFn,
        content_builder: ContentFn,
    ) -> NodeId
    where
        FallbackFn: Fn(&mut Context) -> NodeId + 'static,
        ContentFn: Fn(&mut Context, bool) -> NodeId + 'static,
    {
        let boundary: SuspenseBoundary = *self;
        let host: NodeId = ctx.view(container_style);
        ctx.bind_children(host, move || {
            let mut inner_ctx: Context = Context::current();
            match boundary.view_state() {
                SuspenseViewState::Pending => vec![fallback_builder(&mut inner_ctx)],
                SuspenseViewState::Revalidating => vec![content_builder(&mut inner_ctx, true)],
                SuspenseViewState::Ready => vec![content_builder(&mut inner_ctx, false)],
            }
        });
        host
    }
}
