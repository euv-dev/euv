use super::*;

/// Cross-platform monotonic timing methods on `MonotonicInstant`.
impl MonotonicInstant {
    /// Captures the current monotonic timestamp without target-specific `#[cfg]` code.
    ///
    /// # Returns
    ///
    /// - `Self` - Monotonic timestamp sampled at call time.
    #[must_use]
    pub fn now() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self {
                inner: Instant::now(),
            }
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            Self {
                nanos: GuestSdkHost::host_now_monotonic_ns(),
            }
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let perf_nanos: Option<u64> = window()
                .and_then(|win: Window| win.performance())
                .map(|perf: Performance| perf.now())
                .filter(|ms: &f64| ms.is_finite() && *ms >= 0.0)
                .map(|ms: f64| (ms * TIME_NS_PER_MS_F64) as u64);
            let nanos: u64 =
                perf_nanos.unwrap_or_else(|| Self::unix_time_ms().saturating_mul(TIME_NS_PER_MS));
            Self { nanos }
        }
    }

    /// Returns current wall-clock Unix epoch timestamp in milliseconds across native, browser WebAssembly, and `guest-wasm`.
    ///
    /// # Returns
    ///
    /// - `u64` - Milliseconds elapsed since `1970-01-01T00:00:00Z` (saturated at `0` if unavailable).
    #[must_use]
    pub fn unix_time_ms() -> u64 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |dur: Duration| {
                    dur.as_millis().min(u128::from(u64::MAX)) as u64
                })
        }
        #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
        {
            GuestSdkHost::host_now_unix_ms()
        }
        #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
        {
            let now_ms: f64 = Date::now();
            if now_ms.is_finite() && now_ms > 0.0 {
                now_ms as u64
            } else {
                0
            }
        }
    }

    /// Returns current wall-clock Unix epoch timestamp in whole seconds across all platforms.
    ///
    /// # Returns
    ///
    /// - `u64` - Whole seconds elapsed since `1970-01-01T00:00:00Z`.
    #[must_use]
    pub fn unix_time_secs() -> u64 {
        Self::unix_time_ms() / TIME_MS_PER_SECOND
    }

    /// Returns the elapsed `Duration` since this instant was captured.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previously sampled monotonic instant.
    ///
    /// # Returns
    ///
    /// - `Duration` - Non-negative elapsed duration.
    #[must_use]
    pub fn elapsed(&self) -> Duration {
        Self::now().saturating_duration_since(*self)
    }

    /// Returns the elapsed duration in fractional milliseconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previously sampled monotonic instant.
    ///
    /// # Returns
    ///
    /// - `f64` - Elapsed duration in milliseconds.
    #[must_use]
    pub fn elapsed_ms(&self) -> f64 {
        self.elapsed().as_secs_f64() * (TIME_MS_PER_SECOND as f64)
    }

    /// Returns the elapsed duration in fractional seconds.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Previously sampled monotonic instant.
    ///
    /// # Returns
    ///
    /// - `f64` - Elapsed duration in seconds.
    #[must_use]
    pub fn elapsed_secs_f64(&self) -> f64 {
        self.elapsed().as_secs_f64()
    }

    /// Returns the non-negative duration elapsed from `earlier` to `self`, saturating at zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Later monotonic instant.
    /// - `Self` - Earlier monotonic instant.
    ///
    /// # Returns
    ///
    /// - `Duration` - Elapsed duration between `earlier` and `self`.
    #[must_use]
    pub fn duration_since(&self, earlier: Self) -> Duration {
        self.saturating_duration_since(earlier)
    }

    /// Returns the duration elapsed from `earlier` to `self`, or `None` if `earlier > *self`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Later monotonic instant.
    /// - `Self` - Earlier monotonic instant.
    ///
    /// # Returns
    ///
    /// - `Option<Duration>` - Checked non-negative duration.
    #[must_use]
    pub fn checked_duration_since(&self, earlier: Self) -> Option<Duration> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { inner } = *self;
            let Self {
                inner: earlier_inner,
            } = earlier;
            inner.checked_duration_since(earlier_inner)
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { nanos } = *self;
            let Self {
                nanos: earlier_nanos,
            } = earlier;
            nanos.checked_sub(earlier_nanos).map(Duration::from_nanos)
        }
    }

    /// Returns the duration elapsed from `earlier` to `self`, saturating to `Duration::ZERO`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Later monotonic instant.
    /// - `Self` - Earlier monotonic instant.
    ///
    /// # Returns
    ///
    /// - `Duration` - Saturating elapsed duration.
    #[must_use]
    pub fn saturating_duration_since(&self, earlier: Self) -> Duration {
        self.checked_duration_since(earlier)
            .unwrap_or(Duration::ZERO)
    }

    /// Advances this instant by `duration`, returning `None` on overflow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Base monotonic instant.
    /// - `Duration` - Duration delta to add.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Advanced instant on success.
    #[must_use]
    pub fn checked_add(&self, duration: Duration) -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { inner } = *self;
            inner
                .checked_add(duration)
                .map(|next_inner: Instant| Self { inner: next_inner })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { nanos } = *self;
            let delta_ns: u64 = u64::try_from(duration.as_nanos()).ok()?;
            nanos
                .checked_add(delta_ns)
                .map(|next_nanos: u64| Self { nanos: next_nanos })
        }
    }

    /// Subtracts `duration` from this instant, returning `None` on underflow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Base monotonic instant.
    /// - `Duration` - Duration delta to subtract.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Earlier instant on success.
    #[must_use]
    pub fn checked_sub(&self, duration: Duration) -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Self { inner } = *self;
            inner
                .checked_sub(duration)
                .map(|next_inner: Instant| Self { inner: next_inner })
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Self { nanos } = *self;
            let delta_ns: u64 = u64::try_from(duration.as_nanos()).ok()?;
            nanos
                .checked_sub(delta_ns)
                .map(|next_nanos: u64| Self { nanos: next_nanos })
        }
    }
}

/// Default construction returning `MonotonicInstant::now()`.
impl Default for MonotonicInstant {
    /// Captures the current monotonic instant.
    ///
    /// # Returns
    ///
    /// - `Self` - Current monotonic timestamp.
    fn default() -> Self {
        Self::now()
    }
}
