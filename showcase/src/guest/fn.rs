use super::*;

/// Exports Guest ABI v2 version integer (`2`) for `euv-showcase` full-app dynamic WASM bundles.
///
/// # Returns
///
/// - `u32` - Supported Guest ABI version (`GUEST_APP_ABI_VERSION`).
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_abi_version() -> u32 {
    GuestSdkHost::abi_version()
}

/// Allocates `len` bytes aligned to `align` in guest linear memory for host-to-guest transfers.
///
/// # Arguments
///
/// - `u32` - Requested allocation byte length.
/// - `u32` - Requested alignment in bytes.
///
/// # Returns
///
/// - `u32` - Linear memory pointer address, or `0` on allocation failure.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_alloc(len: u32, align: u32) -> u32 {
    GuestSdkHost::alloc(len as i32, align as i32) as u32
}

/// Releases a linear memory block previously allocated via `euv_app_alloc`.
///
/// # Arguments
///
/// - `u32` - Linear memory pointer address.
/// - `u32` - Allocated byte length.
/// - `u32` - Allocated alignment in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_dealloc(ptr: u32, len: u32, align: u32) {
    GuestSdkHost::dealloc(ptr as i32, len as i32, align as i32);
}

/// Initializes the singleton `ExampleGuestApp` instance from host-provided `GuestHostInit` JSON bytes.
///
/// # Arguments
///
/// - `u32` - Linear memory pointer to UTF-8 JSON bytes.
/// - `u32` - Byte length of the JSON payload.
///
/// # Returns
///
/// - `u32` - `0` on success, non-zero error code on failure.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_init(ptr: u32, len: u32) -> u32 {
    GuestSdkHost::init_app::<ExampleGuestApp>(ptr as i32, len as i32) as u32
}

/// Dispatches an encoded `GuestHostEvent` wire buffer into `ExampleGuestApp`.
///
/// # Arguments
///
/// - `u32` - Linear memory pointer to encoded event bytes.
/// - `u32` - Byte length of the encoded event.
///
/// # Returns
///
/// - `u32` - `0` on success, non-zero error code on failure.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_handle_event(ptr: u32, len: u32) -> u32 {
    GuestSdkHost::handle_event::<ExampleGuestApp>(ptr as i32, len as i32) as u32
}

/// Advances `ExampleGuestApp` timers and returns packed `GuestTickOutcome` scheduling flags.
///
/// # Arguments
///
/// - `u64` - Monotonic host timestamp in nanoseconds.
/// - `u64` - Elapsed delta time since previous tick in nanoseconds.
///
/// # Returns
///
/// - `u64` - Packed `(next_wakeup_ms, flags)` word.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_tick(now_ns: u64, dt_ns: u64) -> u64 {
    GuestSdkHost::tick_ns::<ExampleGuestApp>(now_ns, dt_ns)
}

/// Renders a frame from `ExampleGuestApp` into a wire-encoded `DisplayList` and writes `(ptr, len)` to the host out-slots.
///
/// # Arguments
///
/// - `f32` - Logical viewport width.
/// - `f32` - Logical viewport height.
/// - `f32` - Display DPI scale factor.
/// - `u32` - Linear memory address receiving the `u32` output buffer pointer.
/// - `u32` - Linear memory address receiving the `u32` output buffer byte length.
///
/// # Returns
///
/// - `u32` - `GUEST_RENDER_STATUS_OK` (`0`), `GUEST_RENDER_STATUS_UNCHANGED` (`1`), or error code.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_render(w: f32, h: f32, scale: f32, out_ptr: u32, out_len: u32) -> u32 {
    GuestSdkHost::render::<ExampleGuestApp>(w, h, scale, out_ptr as i32, out_len as i32) as u32
}

/// Serializes `ExampleGuestApp` hot-swap state into a `GuestSwapEnvelope` and writes `(ptr, len)` to the host out-slots.
///
/// # Arguments
///
/// - `u32` - Linear memory address receiving the `u32` output buffer pointer.
/// - `u32` - Linear memory address receiving the `u32` output buffer byte length.
///
/// # Returns
///
/// - `u32` - `0` on success, non-zero error code on failure.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_snapshot_state(out_ptr: u32, out_len: u32) -> u32 {
    GuestSdkHost::snapshot_state::<ExampleGuestApp>(out_ptr as i32, out_len as i32) as u32
}

/// Restores `ExampleGuestApp` state from an encoded `GuestSwapEnvelope` buffer.
///
/// # Arguments
///
/// - `u32` - Linear memory pointer to encoded `GuestSwapEnvelope` bytes.
/// - `u32` - Byte length of the encoded envelope.
///
/// # Returns
///
/// - `u32` - `0` on success, non-zero error code on failure.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_restore_state(ptr: u32, len: u32) -> u32 {
    GuestSdkHost::restore_state::<ExampleGuestApp>(ptr as i32, len as i32) as u32
}

/// Releases the singleton `ExampleGuestApp` instance cleanly on module teardown.
#[unsafe(no_mangle)]
pub extern "C" fn euv_app_shutdown() {
    GuestSdkHost::shutdown::<ExampleGuestApp>();
}
