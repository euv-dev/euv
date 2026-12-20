use super::*;

/// Full-application lifecycle trait implemented by `wasm32` guest apps targeting Guest ABI v2.
pub trait GuestApp: Sized + 'static {
    /// Initializes a new guest application instance from the host environment descriptor.
    ///
    /// # Arguments
    ///
    /// - `GuestHostInit` - Initial viewport, DPI, safe-area, theme, locale, and capabilities descriptor.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized guest application instance.
    fn init(init: GuestHostInit) -> Self;

    /// Processes a host-dispatched window, system, or asynchronous I/O completion event.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestHostEvent` - Decoded host event envelope.
    fn handle_event(&mut self, event: GuestHostEvent);

    /// Advances application animations, timers, and reactive updates for a frame tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Elapsed frame delta in seconds.
    /// - `f64` - Monotonic host timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `GuestTickOutcome` - Redraw/animation flags and desired next wake delay.
    fn tick(&mut self, dt_secs: f32, now_ms: f64) -> GuestTickOutcome;

    /// Emits the current frame's `DisplayList` into `out` when visual state changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `f32` - Logical viewport width in device-independent pixels.
    /// - `f32` - Logical viewport height in device-independent pixels.
    /// - `f32` - Display DPI scale factor.
    /// - `&mut DisplayList` - Reusable display-list destination cleared and populated on render.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `out` contains a fresh frame to present, `false` when unchanged.
    fn render(&mut self, width: f32, height: f32, scale_factor: f32, out: &mut DisplayList)
    -> bool;

    /// Captures live application UI, navigation, and active stream handles for atomic hot-swap handoff.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Guest application reference.
    ///
    /// # Returns
    ///
    /// - `GuestSwapEnvelope` - Versioned opaque state snapshot and active host stream handles.
    fn snapshot_state(&self) -> GuestSwapEnvelope;

    /// Restores live application state captured from a previous version during atomic hot-swap.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guest application reference.
    /// - `GuestSwapEnvelope` - Versioned state envelope produced by the outgoing instance.
    ///
    /// # Returns
    ///
    /// - `Result<(), GuestAbiError>` - `Ok(())` when restoration succeeded, or schema/decode error.
    fn restore_state(&mut self, envelope: GuestSwapEnvelope) -> Result<(), GuestAbiError>;
}
