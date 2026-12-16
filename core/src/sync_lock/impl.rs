use super::*;

/// Static associated API wrappers on `SafeSync`.
impl SafeSync {
    /// Acquires a shared read guard on `lock` without panicking inside a `CurrentThread` Tokio runtime.
    ///
    /// Multi-threaded runtimes use `block_in_place`, plain OS threads use Tokio's blocking acquire, and
    /// `CurrentThread` runtimes retry for a bounded number of attempts before returning `None`, while
    /// WebAssembly uses a single nonblocking attempt because no other thread can release the lock.
    ///
    /// # Arguments
    ///
    /// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockReadGuard<'_, T>>` - Acquired shared read guard, or `None` when `CurrentThread` contention persists.
    pub fn rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
        safe_rwlock_read(lock)
    }

    /// Acquires an exclusive write guard on `lock` without panicking inside a `CurrentThread` Tokio runtime.
    ///
    /// Multi-threaded runtimes use `block_in_place`, plain OS threads use Tokio's blocking acquire, and
    /// `CurrentThread` runtimes retry for a bounded number of attempts before returning `None`, while
    /// WebAssembly uses a single nonblocking attempt because no other thread can release the lock.
    ///
    /// # Arguments
    ///
    /// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockWriteGuard<'_, T>>` - Acquired exclusive write guard, or `None` when `CurrentThread` contention persists.
    pub fn rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
        safe_rwlock_write(lock)
    }

    /// Attempts to acquire a shared read guard on `lock` without blocking on any Tokio runtime flavor or WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&RwLock<T>` - Target `tokio::sync::RwLock` to read.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockReadGuard<'_, T>>` - Shared read guard when immediately available, or `None` on contention.
    #[must_use]
    pub fn try_rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
        try_safe_rwlock_read(lock)
    }

    /// Attempts to acquire an exclusive write guard on `lock` without blocking on any Tokio runtime flavor or WebAssembly.
    ///
    /// # Arguments
    ///
    /// - `&RwLock<T>` - Target `tokio::sync::RwLock` to write.
    ///
    /// # Returns
    ///
    /// - `Option<RwLockWriteGuard<'_, T>>` - Exclusive write guard when immediately available, or `None` on contention.
    #[must_use]
    pub fn try_rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
        try_safe_rwlock_write(lock)
    }

    /// Clamps `value` between `bound_a` and `bound_b` without ever panicking when `bound_a > bound_b` or when any input is `NaN`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Candidate floating-point value to clamp.
    /// - `f32` - First bound (automatically ordered against the second bound).
    /// - `f32` - Second bound (automatically ordered against the first bound).
    ///
    /// # Returns
    ///
    /// - `f32` - Finite or clamped floating-point value within `[min(bound_a, bound_b), max(bound_a, bound_b)]`.
    #[must_use]
    pub fn clamp_f32(value: f32, bound_a: f32, bound_b: f32) -> f32 {
        safe_clamp_f32(value, bound_a, bound_b)
    }

    /// Clamps `value` between `bound_a` and `bound_b` (`f64`) without ever panicking when `bound_a > bound_b` or when any input is `NaN`.
    ///
    /// # Arguments
    ///
    /// - `f64` - Candidate floating-point value to clamp.
    /// - `f64` - First bound (automatically ordered against the second bound).
    /// - `f64` - Second bound (automatically ordered against the first bound).
    ///
    /// # Returns
    ///
    /// - `f64` - Finite or clamped floating-point value within `[min(bound_a, bound_b), max(bound_a, bound_b)]`.
    #[must_use]
    pub fn clamp_f64(value: f64, bound_a: f64, bound_b: f64) -> f64 {
        safe_clamp_f64(value, bound_a, bound_b)
    }

    /// Returns the longest UTF-8 character-aligned prefix of `text` occupying at most `max_bytes` bytes (never panicking on CJK or emoji boundaries).
    ///
    /// # Arguments
    ///
    /// - `&str` - Source UTF-8 string slice.
    /// - `usize` - Maximum byte budget.
    ///
    /// # Returns
    ///
    /// - `&str` - Valid UTF-8 prefix slice of length `<= max_bytes`.
    #[must_use]
    pub fn utf8_prefix(text: &str, max_bytes: usize) -> &str {
        safe_utf8_prefix(text, max_bytes)
    }
}
