/// Guest SDK return code indicating successful invocation.
pub const GUEST_SDK_STATUS_OK: i32 = 0;

/// Guest SDK return code indicating invalid pointer, length, or alignment arguments.
pub const GUEST_SDK_STATUS_INVALID_ARGS: i32 = 2;

/// Guest SDK return code indicating the guest app has not been initialized yet.
pub const GUEST_SDK_STATUS_NOT_INITIALIZED: i32 = 3;

/// Guest SDK return code indicating wire decoding failed inside the guest.
pub const GUEST_SDK_STATUS_DECODE_ERROR: i32 = 4;

/// Guest SDK return code indicating wire encoding failed inside the guest.
pub const GUEST_SDK_STATUS_ENCODE_ERROR: i32 = 5;

/// Guest SDK return code indicating state restoration rejected the supplied envelope.
pub const GUEST_SDK_STATUS_RESTORE_ERROR: i32 = 6;

/// Maximum cached entries stored in the guest-side text measurement LRU cache.
pub const GUEST_SDK_TEXT_CACHE_CAPACITY: usize = 8_192;

/// Initial non-zero byte offset reserved at the start of the native test linear-memory arena.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GUEST_SDK_NATIVE_ARENA_BASE: usize = 8;

/// Maximum permitted alignment for guest linear memory allocations in bytes.
pub(crate) const GUEST_SDK_MAX_ALIGN: usize = 64;

/// Initial reserved byte capacity for reusable guest DisplayList wire output buffers.
pub(crate) const GUEST_SDK_RENDER_BUF_INIT_CAP: usize = 65_536;

/// Initial reserved byte capacity for reusable guest snapshot wire output buffers.
pub(crate) const GUEST_SDK_SNAPSHOT_BUF_INIT_CAP: usize = 8_192;
