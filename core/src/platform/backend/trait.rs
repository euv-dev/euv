use super::*;

/// Unified system abstraction implemented directly over each OS native API (Web, Android, iOS, iPadOS, macOS, Windows, Linux, Headless).
pub trait PlatformBackend: WindowController {
    /// Returns the concrete `PlatformKind` served by this backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - Active platform kind.
    fn kind(&self) -> PlatformKind;

    /// Returns the normalized capability matrix for this backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Hardware and OS capability flags.
    fn capabilities(&self) -> PlatformCapabilities;

    /// Creates a native or web window configured by `config`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `&WindowConfig` - Declarative window configuration.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial live window state on success.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError>;

    /// Returns the latest `WindowState` for `id`, if alive.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Live window state.
    fn window_state(&self, id: WindowId) -> Option<WindowState>;

    /// Returns the ABI-stable `RawWindowHandle` for hardware GPU surface binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    /// - `WindowId` - Window identifier.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Native OS surface pointer bundle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle;

    /// Drains all pending OS window, input, and lifecycle events since the last poll.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent>;

    /// Blocks with zero CPU usage until at least one OS or lifecycle event arrives, then drains all pending events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        self.poll_events()
    }

    /// Blocks with zero CPU usage until at least one OS event arrives or `timeout_ms` elapses, then drains all pending events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `u32` - Maximum wait duration in milliseconds before returning.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Ordered events received upon wake (empty when timed out).
    fn wait_for_events_timeout(&mut self, _timeout_ms: u32) -> Vec<WindowEvent> {
        self.wait_for_events()
    }

    /// Pauses or resumes the native host frame pump when entering or leaving background-frozen state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `bool` - `true` to pause frame pumping for background freeze; `false` to resume.
    fn set_frame_pump_paused(&mut self, _paused: bool) {}

    /// Returns whether the platform backend's frame pump is currently paused for background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when frame pumping is paused.
    fn is_frame_pump_paused(&self) -> bool {
        false
    }

    /// Presents a CPU-rendered RGBA8 `Framebuffer` directly onto the native window surface.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<(), PlatformError>;

    /// Presents a damaged sub-region of a CPU-rendered RGBA8 `Framebuffer` when supported by the backend.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `DamageRegion` - Damaged pixel region updated this frame.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer_region(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        _damage: DamageRegion,
    ) -> Result<(), PlatformError> {
        self.present_framebuffer(id, framebuffer)
    }

    /// Presents compiled 64-byte GPU primitive batches directly to the native GPU swapchain (`CAMetalLayer` / WebGL2 / WebGPU / Vulkan / DX12) with zero steady-state CPU RGBA readback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU batches, blur passes, and incremental atlas uploads.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Presentation receipt (`presented = false` when backend uses CPU framebuffer fallback).
    fn present_gpu_frame(
        &mut self,
        _id: WindowId,
        _submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        Ok(GpuPresentReceipt::default())
    }

    /// Reads the current system clipboard text if available.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Clipboard UTF-8 contents.
    fn read_clipboard(&self) -> Option<String>;

    /// Writes `text` into the system clipboard.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `&str` - UTF-8 text to store.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clipboard write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError>;

    /// Returns whether an active assistive-technology consumer (OS screen reader, DOM ARIA mirror, or test harness) currently observes accessibility updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when accessibility snapshots should be synchronized after rendered frames.
    #[must_use]
    fn a11y_consumer_active(&self) -> bool {
        false
    }

    /// Synchronizes the compiled accessibility tree and incremental diff to the host OS screen reader or DOM ARIA mirror.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest full accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental diff against the previous synchronized snapshot.
    fn sync_accessibility(&mut self, _id: WindowId, _tree: &A11yTree, _diff: &A11yTreeDiff) {}

    /// Dispatches a live screen-reader announcement (`Polite` or `Assertive`) to the host OS or ARIA live region.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload and politeness level.
    fn announce_accessibility(&mut self, _id: WindowId, _announcement: &A11yAnnouncement) {}

    /// Queries host operating-system or browser accessibility preferences (reduced motion, high contrast, screen reader, font scale).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Active host accessibility preferences snapshot.
    fn accessibility_preferences(&self) -> A11yPreferences {
        A11yPreferences::default()
    }

    /// Drains any inbound assistive-technology actions invoked from VoiceOver, TalkBack, UIA, AT-SPI2, or Web ARIA.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    ///
    /// # Returns
    ///
    /// - `Vec<A11yActionRequest>` - Ordered pending accessibility actions.
    fn poll_accessibility_actions(&mut self) -> Vec<A11yActionRequest> {
        Vec::new()
    }

    /// Queries the current operating system theme mode (`Light` / `Dark`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Detected OS appearance mode.
    fn system_theme(&self) -> ThemeMode;

    /// Returns whether the active operating system or browser currently prefers dark appearance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the active OS appearance is `ThemeMode::Dark`.
    fn system_prefers_dark(&self) -> bool {
        self.system_theme() == ThemeMode::Dark
    }

    /// Returns a shared `PlatformStorageHandle` backing immediate persistent preference reads and writes from `Context` and `App`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Cloneable persistent key-value storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::in_memory()
    }

    /// Reads a UTF-8 value associated with `key` from this backend's persistent preference store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    /// - `&str` - Preference key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored preference value when present.
    fn read_persisted_value(&self, key: &str) -> Option<String> {
        self.persistent_storage().get(key)
    }

    /// Persists a UTF-8 `value` under `key` in this backend's persistent preference store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable backend reference.
    /// - `&str` - Preference key.
    /// - `&str` - UTF-8 value to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn write_persisted_value(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.persistent_storage().set(key, value)
    }

    /// Removes `key` from this backend's persistent preference store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable backend reference.
    /// - `&str` - Preference key to delete.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn remove_persisted_value(&mut self, key: &str) -> Result<(), PlatformError> {
        self.persistent_storage().remove(key)
    }

    /// Clears all keys from this backend's persistent preference store.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable backend reference.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn clear_persisted_values(&mut self) -> Result<(), PlatformError> {
        self.persistent_storage().clear()
    }

    /// Queries the active display's native hardware refresh rate in Hertz (`60.0` fallback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Native display refresh rate in Hertz (e.g. `120.0`, `144.0`, `180.0`).
    fn display_refresh_rate_hz(&self) -> f32 {
        60.0
    }

    /// Configures the swapchain presentation synchronization mode (`Immediate` uncapped default, `Mailbox`, or `VSync`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `PresentMode` - Desired presentation synchronization policy.
    fn set_present_mode(&mut self, _mode: PresentMode) {}

    /// Returns the active swapchain presentation synchronization mode (`PresentMode::VSync` by default).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active presentation synchronization policy.
    fn present_mode(&self) -> PresentMode {
        PresentMode::VSync
    }

    /// Hints whether window `id` is currently undergoing an interactive OS live resize so compositors can lock presentation transactions temporarily.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window handle.
    /// - `bool` - `true` while interactive live resize is active; `false` when settled.
    fn set_live_resize_active(&mut self, _id: WindowId, _active: bool) {}

    /// Synchronizes the native window and compositor layer backing color to eliminate unrendered border flashes during resize or maximize transitions.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `Color` - Effective opaque theme or root background color.
    fn set_window_background_color(&mut self, _id: WindowId, _color: Color) {}

    /// Synchronizes the focused text input's active value and UTF-16 selection range so OS IME callbacks can answer range and substring queries accurately.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `&str` - Active focused input text value.
    /// - `usize` - Selection start offset in UTF-16 code units.
    /// - `usize` - Selection length in UTF-16 code units.
    fn sync_ime_context(
        &mut self,
        _id: WindowId,
        _text: &str,
        _sel_utf16_start: usize,
        _sel_utf16_len: usize,
    ) {
    }

    /// Applies `cmd` immediately, or returns a deferred [`NativeModalToken`] when executing the command may synchronously re-enter `App` via OS resize delegates.
    ///
    /// # Arguments
    ///
    /// - `WindowCommand` - Imperative window command to execute.
    ///
    /// # Returns
    ///
    /// - `Result<Option<(WindowId, NativeModalToken)>, PlatformError>` - Deferred `(window_id, token)` awaiting zero-aliasing dispatch, or `None` when completed inline.
    fn apply_command_or_defer_modal(
        &mut self,
        cmd: WindowCommand,
    ) -> Result<Option<(WindowId, NativeModalToken)>, PlatformError> {
        self.apply_command(cmd)?;
        Ok(None)
    }

    /// Phase-1 two-phase event dequeue returning already-translated events plus deferred native modal tokens dispatched without holding `&mut PlatformBackend`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `NativeEventWait` - Non-blocking poll or kernel blocking wait policy.
    ///
    /// # Returns
    ///
    /// - `NativeEventBatch` - Translated events and deferred modal tokens.
    fn dequeue_native_events(&mut self, wait: NativeEventWait) -> NativeEventBatch {
        let events: Vec<WindowEvent> = match wait {
            NativeEventWait::Poll => self.poll_events(),
            NativeEventWait::Infinite => self.wait_for_events(),
            NativeEventWait::Timeout(ms) => self.wait_for_events_timeout(ms),
        };
        NativeEventBatch {
            events,
            modal_tokens: Vec::new(),
            needs_post_sync: false,
        }
    }

    /// Phase-3 post-modal synchronization merging OS state changes observed after native modal event dispatch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `Vec<WindowEvent>` - Events collected during Phase-1 dequeue.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Combined ordered window events.
    fn finish_native_events(&mut self, events: Vec<WindowEvent>) -> Vec<WindowEvent> {
        events
    }

    /// Resolves a managed `WindowId` from a raw OS window handle (`NSWindow*` or `HWND`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Backend reference.
    /// - `usize` - Raw OS window pointer or handle.
    ///
    /// # Returns
    ///
    /// - `Option<WindowId>` - Matching managed window identifier when found.
    fn window_id_for_native_handle(&self, _native_window: usize) -> Option<WindowId> {
        None
    }

    /// Synchronizes native swapchain/layer dimensions and cached `WindowState` immediately during a synchronous OS live resize callback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform backend.
    /// - `WindowId` - Target window identifier.
    /// - `u32` - Updated logical content width in points.
    /// - `u32` - Updated logical content height in points.
    /// - `u32` - Updated physical surface width in device pixels.
    /// - `u32` - Updated physical surface height in device pixels.
    /// - `f32` - Updated display backing scale factor.
    fn sync_live_resize_surface(
        &mut self,
        _id: WindowId,
        _logical_width: u32,
        _logical_height: u32,
        _physical_width: u32,
        _physical_height: u32,
        _scale_factor: f32,
    ) {
    }
}

/// Unified key-value local storage contract shared across Web, Mobile, HarmonyOS, Wearables, Mini-Programs, and QuickApps.
pub trait PlatformStorage {
    /// Reads a UTF-8 value associated with `key` from sandboxed local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Storage adapter reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value, if present.
    fn storage_get(&self, key: &str) -> Option<String>;

    /// Stores a UTF-8 `value` under `key` in sandboxed local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage adapter.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value to persist.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError>;

    /// Removes `key` from sandboxed local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage adapter.
    /// - `&str` - Storage key to remove.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError>;

    /// Clears all keys from sandboxed local storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable storage adapter.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError>;
}

/// Unified host-level navigation bridge abstracting OS routers, MiniApp page stacks, and QuickApp `@system.router`.
pub trait PlatformNavigation {
    /// Pushes or navigates to `route` on the host navigation stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable navigation adapter.
    /// - `&str` - Target logical route path.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Navigation dispatch status.
    fn navigate_to(&mut self, route: &str) -> Result<(), PlatformError>;

    /// Pops `delta` entries from the host navigation stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable navigation adapter.
    /// - `u32` - Number of pages to navigate back (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Back navigation status.
    fn navigate_back(&mut self, delta: u32) -> Result<(), PlatformError>;

    /// Returns the currently active logical route path.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Navigation adapter reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Active route path string.
    fn current_route(&self) -> &str;
}

/// Unified Freeze / Resume / Destroy surface lifecycle contract smoothing platform differences across all targets.
pub trait PlatformLifecycleBridge {
    /// Suspends frame pumping, cancels active pointers, and emits canonical freeze/background events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle adapter.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized freeze events to dispatch to `App`.
    fn freeze_surface(&mut self) -> Vec<WindowEvent>;

    /// Resumes frame pumping and emits canonical appear/foreground events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle adapter.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized resume events to dispatch to `App`.
    fn resume_surface(&mut self) -> Vec<WindowEvent>;

    /// Tears down surface attachments, cancels pointers, and emits canonical terminate events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable lifecycle adapter.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Normalized teardown events to dispatch to `App`.
    fn destroy_surface(&mut self) -> Vec<WindowEvent>;
}

/// Supertrait implemented by full cross-platform host adapters exposing uniform backend, storage, navigation, and lifecycle semantics.
pub trait PlatformHostAdapter:
    PlatformBackend + PlatformStorage + PlatformNavigation + PlatformLifecycleBridge
{
    /// Returns the concrete `DeviceFormFactor` of this running host instance.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host adapter reference.
    ///
    /// # Returns
    ///
    /// - `DeviceFormFactor` - Active physical or virtual form factor.
    fn device_form_factor(&self) -> DeviceFormFactor;

    /// Returns the canonical lowercase vendor or runtime name for diagnostics (never required by app UI code).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Host adapter reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Vendor or runtime identifier string.
    fn host_vendor_name(&self) -> &'static str;
}
