use super::*;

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
pub(crate) fn safe_rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(guard) = lock.try_read() {
            return Some(guard);
        }
        match Handle::try_current() {
            Ok(handle) if handle.runtime_flavor() == RuntimeFlavor::MultiThread => {
                Some(block_in_place(|| lock.blocking_read()))
            }
            Ok(_) => {
                let mut attempts: usize = 0;
                loop {
                    if let Ok(guard) = lock.try_read() {
                        return Some(guard);
                    }
                    if attempts >= SAFE_RWLOCK_CURRENT_THREAD_MAX_ATTEMPTS {
                        return None;
                    }
                    attempts += 1;
                    yield_now();
                    sleep(Duration::from_micros(SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US));
                }
            }
            Err(_) => Some(lock.blocking_read()),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        lock.try_read().ok()
    }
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
pub(crate) fn safe_rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(guard) = lock.try_write() {
            return Some(guard);
        }
        match Handle::try_current() {
            Ok(handle) if handle.runtime_flavor() == RuntimeFlavor::MultiThread => {
                Some(block_in_place(|| lock.blocking_write()))
            }
            Ok(_) => {
                let mut attempts: usize = 0;
                loop {
                    if let Ok(guard) = lock.try_write() {
                        return Some(guard);
                    }
                    if attempts >= SAFE_RWLOCK_CURRENT_THREAD_MAX_ATTEMPTS {
                        return None;
                    }
                    attempts += 1;
                    yield_now();
                    sleep(Duration::from_micros(SAFE_RWLOCK_CURRENT_THREAD_BACKOFF_US));
                }
            }
            Err(_) => Some(lock.blocking_write()),
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        lock.try_write().ok()
    }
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
pub(crate) fn try_safe_rwlock_read<T>(lock: &RwLock<T>) -> Option<RwLockReadGuard<'_, T>> {
    lock.try_read().ok()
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
pub(crate) fn try_safe_rwlock_write<T>(lock: &RwLock<T>) -> Option<RwLockWriteGuard<'_, T>> {
    lock.try_write().ok()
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
pub(crate) fn safe_clamp_f32(value: f32, bound_a: f32, bound_b: f32) -> f32 {
    let (lo, hi): (f32, f32) = match (bound_a.is_nan(), bound_b.is_nan()) {
        (false, false) => {
            if bound_a <= bound_b {
                (bound_a, bound_b)
            } else {
                (bound_b, bound_a)
            }
        }
        (false, true) => (bound_a, bound_a),
        (true, false) => (bound_b, bound_b),
        (true, true) => (0.0, 0.0),
    };
    if value.is_nan() {
        lo
    } else {
        value.max(lo).min(hi)
    }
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
pub(crate) fn safe_clamp_f64(value: f64, bound_a: f64, bound_b: f64) -> f64 {
    let (lo, hi): (f64, f64) = match (bound_a.is_nan(), bound_b.is_nan()) {
        (false, false) => {
            if bound_a <= bound_b {
                (bound_a, bound_b)
            } else {
                (bound_b, bound_a)
            }
        }
        (false, true) => (bound_a, bound_a),
        (true, false) => (bound_b, bound_b),
        (true, true) => (0.0, 0.0),
    };
    if value.is_nan() {
        lo
    } else {
        value.max(lo).min(hi)
    }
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
pub(crate) fn safe_utf8_prefix(text: &str, max_bytes: usize) -> &str {
    if max_bytes >= text.len() {
        return text;
    }
    let mut end: usize = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text.get(..end).unwrap_or("")
}
