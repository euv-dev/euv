use super::*;

/// Objective-C `objc_super` dispatch header for invoking superclass implementations (`objc_msgSendSuper`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct ObjcSuper {
    /// Target Objective-C instance receiver (`id`).
    pub(crate) receiver: *mut c_void,
    /// Superclass pointer (`Class`).
    pub(crate) super_class: *mut c_void,
}

/// Foundation `NSRange` ABI layout (`NSUInteger location; NSUInteger length;`).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct NsRange {
    /// Zero-based UTF-16 offset (`MACOS_NS_NOT_FOUND` when empty/unset).
    pub(crate) location: usize,
    /// UTF-16 code unit length.
    pub(crate) length: usize,
}

/// Synchronized macOS `NSTextInputClient` IME composition state shared between Objective-C callbacks and `macos_dispatch_single_event`.
#[derive(Clone, Debug, Default)]
pub(crate) struct MacOsImeState {
    /// Whether an `euv` text input currently has IME focus enabled.
    pub(crate) active: bool,
    /// Raw `NSWindow*` address owning the active IME input.
    pub(crate) active_window_ptr: usize,
    /// Raw `EuvImeView*` address currently holding IME focus.
    pub(crate) active_view_ptr: usize,
    /// Focused text input bounding rectangle in logical top-left content view coordinates.
    pub(crate) cursor_rect: Rect,
    /// Active marked (pre-edit) UTF-8 string during CJK / dead-key composition.
    pub(crate) marked_text: String,
    /// Snapshot of the focused input's committed UTF-8 text used for `attributedSubstringForProposedRange:` and `replacementRange`.
    pub(crate) context_text: String,
    /// Focused input selection start offset in UTF-16 code units.
    pub(crate) selected_utf16_loc: usize,
    /// Focused input selection length in UTF-16 code units.
    pub(crate) selected_utf16_len: usize,
    /// Number of grapheme clusters to delete before emitting the next buffered commit (e.g. macOS Press-and-Hold replacement).
    pub(crate) pending_delete_before: usize,
    /// Buffered IME events emitted by `NSTextInputClient` callbacks during `interpretKeyEvents:`.
    pub(crate) pending_events: Vec<ImeEvent>,
    /// Whether `insertText:`, `setMarkedText:`, or `unmarkText` consumed the current keydown event.
    pub(crate) consumed_keydown: bool,
}

/// CoreGraphics 2D point ABI layout matching `CGPoint`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CgPoint {
    /// Horizontal coordinate.
    pub(crate) x: f64,
    /// Vertical coordinate.
    pub(crate) y: f64,
}

/// CoreGraphics 2D size ABI layout matching `CGSize`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CgSize {
    /// Width in points.
    pub(crate) width: f64,
    /// Height in points.
    pub(crate) height: f64,
}

/// CoreGraphics rectangle ABI layout matching `CGRect`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CgRect {
    /// Rectangle origin.
    pub(crate) origin: CgPoint,
    /// Rectangle size.
    pub(crate) size: CgSize,
}

/// CoreVideo `CVTime` ABI layout returned by `CVDisplayLinkGetNominalOutputVideoRefreshPeriod`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CvTime {
    /// Numerator time value in `time_scale` units.
    pub(crate) time_value: i64,
    /// Denominator time scale in ticks per second.
    pub(crate) time_scale: i32,
    /// `CVTimeFlags` bitmask (`kCVTimeIsIndefinite = 1`).
    pub(crate) flags: i32,
}

/// CoreVideo `CVTimeStamp` ABI layout passed to `CVDisplayLinkOutputCallback`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct CvTimeStamp {
    /// Structure version (`0`).
    pub(crate) version: u32,
    /// Video time scale in ticks per second.
    pub(crate) video_time_scale: i32,
    /// Current video time tick.
    pub(crate) video_time: i64,
    /// Monotonic Mach host time.
    pub(crate) host_time: u64,
    /// Instantaneous playback rate scalar.
    pub(crate) rate_scalar: f64,
    /// Video refresh period in `video_time_scale` ticks.
    pub(crate) video_refresh_period: i64,
    /// Embedded `CVSMPTETime` struct (24 bytes).
    pub(crate) smpte_time: [u32; 6],
    /// Validity flags (`CVTimeStampFlags`).
    pub(crate) flags: u64,
    /// Reserved padding word.
    pub(crate) reserved: u64,
}

/// RAII Objective-C autorelease pool guard draining per-tick Cocoa objects automatically.
pub(crate) struct MacOsAutoreleasePoolGuard {
    /// Opaque pool token returned by `objc_autoreleasePoolPush`.
    pub(crate) pool: *mut c_void,
}

/// Explicit per-frame macOS presentation telemetry separating Metal direct draw from `CGImage` software fallback.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct MacOsPresentTelemetry {
    /// Active presentation path (`GpuDirect` vs `SoftwareCgImage`).
    #[get(type(copy))]
    pub(crate) path: MacOsPresentationPath,
    /// Explicit CPU-mirror telemetry flag (`false` for `GpuDirect`; `true` for `SoftwareCgImage`).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Timing source (`CompositorMeasured` via `MTLDrawable.presentedTime` vs `SubmissionProxy`).
    #[get(type(copy))]
    pub(crate) timing_source: MacOsPresentTimingSource,
    /// Hardware presentation timestamp in nanoseconds reported by `MTLDrawable.addPresentedHandler:` (`0` when unavailable).
    #[get(type(copy))]
    pub(crate) presented_time_ns: u64,
    /// Hardware GPU execution time in nanoseconds (`GPUEndTime - GPUStartTime`, `0` on software fallback).
    #[get(type(copy))]
    pub(crate) gpu_exec_ns: u64,
    /// Framebuffer pixel bytes copied to `CGImage`/`CALayer` (`0` on `GpuDirect`).
    #[get(type(copy))]
    pub(crate) upload_bytes: u64,
    /// Cumulative frames presented directly through `CAMetalLayer` / `CAMetalDrawable`.
    #[get(type(copy))]
    pub(crate) direct_gpu_frames: u64,
    /// Cumulative frames presented through `CGImage` / `CALayer` software fallback.
    #[get(type(copy))]
    pub(crate) software_fallback_frames: u64,
    /// Cumulative failed presentation attempts.
    #[get(type(copy))]
    pub(crate) failed_frames: u64,
}

/// Native macOS window record storing direct Cocoa/AppKit/QuartzCore pointers and Metal direct presentation state.
#[derive(Clone, Data, Debug)]
pub struct MacOsWindowRecord {
    /// Active window configuration.
    pub(crate) config: WindowConfig,
    /// Live window state and metrics.
    #[get(type(copy))]
    pub(crate) state: WindowState,
    /// Raw `NSWindow*` pointer.
    #[get(type(copy))]
    pub(crate) ns_window: usize,
    /// Raw `NSView*` content view pointer.
    #[get(type(copy))]
    pub(crate) ns_view: usize,
    /// Raw `CAMetalLayer*` pointer attached to `ns_view`.
    #[get(type(copy))]
    pub(crate) metal_layer: usize,
    /// Retained `EuvWindowDelegate*` pointer attached as `ns_window.delegate`.
    #[get(type(copy))]
    pub(crate) ns_delegate: usize,
    /// Whether the native `NSWindow` has been ordered front after Frame 1 presentation.
    #[get(type(copy))]
    pub(crate) revealed: bool,
    /// Whether the primary mouse pointer was last observed inside this window's unoccluded content bounds.
    #[get(type(copy))]
    pub(crate) pointer_inside: bool,
    /// Whether Cocoa pointer lock (dissociated cursor + hidden OS cursor) is currently active for this window.
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
    /// Last observed `NSScreen*` pointer used to detect monitor changes and refresh Hz live.
    #[get(type(copy))]
    pub(crate) last_screen_ptr: usize,
    /// Saved windowed `NSWindow` frame restored immediately when exiting `FullscreenMode::Borderless`.
    #[get(type(copy))]
    pub(crate) saved_windowed_frame: Option<CgRect>,
    /// Saved windowed `NSWindow` style mask restored immediately when exiting `FullscreenMode::Borderless`.
    #[get(type(copy))]
    pub(crate) saved_style_mask: usize,
    /// Active presentation path (`GpuDirect` on Metal or `SoftwareCgImage` fallback).
    #[get(type(copy))]
    pub(crate) presentation_path: MacOsPresentationPath,
    /// Explicit CPU-mirror telemetry flag (`false` on Metal `GpuDirect`, `true` on `CGImage` software fallback).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Most recent macOS presentation telemetry snapshot.
    #[get(type(copy))]
    pub(crate) last_telemetry: MacOsPresentTelemetry,
    /// Retained native Metal GPU driver attached directly to `metal_layer` for zero-CPU-mirror rendering.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) metal_driver: Option<Arc<RwLock<NativeGpuDriver>>>,
    /// Last uploaded `(revision, width, height)` for the resident Metal R8 glyph atlas.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) cached_glyph_atlas: (u64, u32, u32),
    /// Last uploaded `(revision, width, height)` for the resident Metal RGBA8 image atlas.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) cached_image_atlas: (u64, u32, u32),
}

/// Direct macOS Cocoa / AppKit / CoreGraphics / Metal platform backend.
#[derive(Data, Debug)]
pub struct MacOsPlatform {
    /// Monotonic window handle generator.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_id: u64,
    /// Open native macOS windows.
    pub(crate) windows: HashMap<WindowId, MacOsWindowRecord>,
    /// Queued window and input events.
    pub(crate) pending_events: Vec<WindowEvent>,
    /// Local clipboard cache synchronized with pasteboard operations.
    #[get(skip)]
    pub(crate) clipboard_cache: Option<String>,
    /// Cached `CGColorSpaceRef` reused across all frame presentations.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) cached_color_space: usize,
    /// Last polled `NSApplication.isActive` state for deduplicating foreground/inactive transitions.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_app_active: bool,
    /// Last polled `NSWindow.isMiniaturized` state for background/foreground normalization.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_miniaturized: bool,
    /// Last polled `NSProcessInfo.isLowPowerModeEnabled` flag.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_low_power: bool,
    /// Last polled `NSPasteboard.changeCount` sentinel (`-1` before first poll).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_pasteboard_count: isize,
    /// Last polled macOS appearance theme for change detection.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_theme: ThemeMode,
    /// Last polled `NSApplication.isHidden` state for Cmd+H background normalization.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_app_hidden: bool,
    /// Whether the macOS run-loop frame pump is paused while background-frozen.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pump_paused: bool,
    /// Active CoreVideo `CVDisplayLinkRef` handle (`0` when running headless or stopped).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) display_link: usize,
    /// Cached live display refresh rate in Hertz updated on screen change or `CVDisplayLink` tick.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) cached_refresh_hz: f32,
    /// Active swapchain presentation synchronization policy (`PresentMode::VSync` device-max-refresh default).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) active_present_mode: PresentMode,
    /// Timestamp of the last slow system metadata poll (throttling `NSPasteboard` Mach IPC).
    #[get(skip)]
    pub(crate) last_system_poll: Instant,
}

/// Cached geometry, host height, opacity, and visibility snapshot for deduplicating macOS `WKWebView` frame updates.
#[derive(Clone, Copy, Debug, Getter, PartialEq)]
pub(crate) struct MacOsWebViewFrameCache {
    /// Last applied left coordinate in logical points.
    #[get(pub(crate), type(copy))]
    pub(crate) left_px: f32,
    /// Last applied top coordinate in logical points.
    #[get(pub(crate), type(copy))]
    pub(crate) top_px: f32,
    /// Last applied width in logical points.
    #[get(pub(crate), type(copy))]
    pub(crate) width_px: f32,
    /// Last applied height in logical points.
    #[get(pub(crate), type(copy))]
    pub(crate) height_px: f32,
    /// Last host `NSView` logical height used to convert top-left to AppKit Y coordinates.
    #[get(pub(crate), type(copy))]
    pub(crate) content_height: f32,
    /// Last applied opacity in `0.0..=1.0`.
    #[get(pub(crate), type(copy))]
    pub(crate) alpha_val: f32,
    /// Whether the pooled `WKWebView` is currently hidden.
    #[get(pub(crate), type(copy))]
    pub(crate) hidden: bool,
}
