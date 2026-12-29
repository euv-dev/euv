use super::*;

/// Unified error type returned by cross-platform OS window and rendering operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlatformError {
    /// Referenced window handle does not exist or was closed.
    WindowNotFound(u64),
    /// Native OS API initialization or resource creation failed.
    InitializationFailed(String),
    /// Surface presentation or GPU submission failed.
    SurfaceError(String),
    /// Requested operation is unsupported on the active platform.
    Unsupported(String),
}

/// Hardware GPU offscreen scene render pass rendered into the compositor's resident `external_tex` before UI compositing.
#[derive(Clone, Debug, PartialEq)]
pub enum DirectGpuScenePass {
    /// Photorealistic 8-wave Gerstner ocean, storm sky, PBF wake foam, and 3D origami paper boat pass.
    OceanFluid(Box<GpuOceanScenePass>),
    /// Hardware Z-buffered instanced 3D PBR open-world city and atmospheric sky dome pass.
    World3d(Box<GpuWorld3dScenePass>),
    /// Hardware Z-buffered textured Principled BSDF PBR, GPU-skinned, morph-targeted, and meshlet-culled 3D scene pass.
    PbrScene(Box<GpuPbrScenePass>),
}

/// Blocking wait policy passed to `PlatformBackend::dequeue_native_events`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum NativeEventWait {
    /// Non-blocking poll draining currently queued OS events immediately.
    #[default]
    Poll,
    /// Block with zero CPU usage until an OS event arrives.
    Infinite,
    /// Block until an OS event arrives or the given millisecond timeout elapses.
    Timeout(u32),
}

/// Deferred native OS event token dispatched outside `&mut PlatformBackend` borrows so modal live-resize loops invoke `App` synchronously with zero aliasing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeModalToken {
    /// Retained macOS `NSEvent*` address forwarded to `-[NSApplication sendEvent:]` and released afterward.
    MacOsEvent(usize),
    /// Retained macOS `NSWindow*` address invoking `-[NSWindow zoom:nil]` outside `&mut PlatformBackend` borrows and released afterward.
    MacOsZoom(usize),
    /// Retained macOS `NSWindow*` address invoking `-[NSWindow toggleFullScreen:nil]` outside `&mut PlatformBackend` borrows and released afterward.
    MacOsToggleFullscreen(usize),
    /// Dequeued Win32 `MSG` forwarded to `TranslateMessage` and `DispatchMessageW`.
    Win32Message {
        /// Target `HWND` handle.
        hwnd: isize,
        /// Win32 message identifier.
        message: u32,
        /// Message `WPARAM` payload.
        w_param: usize,
        /// Message `LPARAM` payload.
        l_param: isize,
        /// Message timestamp.
        time: u32,
        /// Cursor screen X coordinate.
        pt_x: i32,
        /// Cursor screen Y coordinate.
        pt_y: i32,
    },
}

/// Synchronous OS live-resize lifecycle notification emitted by native window delegates (`NSWindowDelegate` / `WndProc`) during modal border dragging.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NativeLiveResizeAction {
    /// Interactive OS live resize began for `native_window`.
    Begin {
        /// Raw native window handle (`NSWindow*` or `HWND`).
        native_window: usize,
    },
    /// Native window geometry or DPI backing scale changed during live resize.
    Resize {
        /// Raw native window handle (`NSWindow*` or `HWND`).
        native_window: usize,
        /// Updated logical content width in points.
        logical_width: u32,
        /// Updated logical content height in points.
        logical_height: u32,
        /// Updated physical surface width in device pixels.
        physical_width: u32,
        /// Updated physical surface height in device pixels.
        physical_height: u32,
        /// Active display scale factor.
        scale_factor: f32,
    },
    /// Interactive OS live resize ended for `native_window`.
    End {
        /// Raw native window handle (`NSWindow*` or `HWND`).
        native_window: usize,
    },
}

/// Concrete storage backend backing a `PlatformStorageHandle`.
#[derive(Clone, CustomDebug)]
pub(crate) enum PlatformStorageBackend {
    /// Isolated thread-safe in-memory key-value map for headless, test, and host-mirrored runtimes.
    InMemory(#[debug(skip)] Arc<RwLock<HashMap<String, String>>>),
    /// Atomic temp-file-and-rename JSON preference store on native desktop and CLI filesystems.
    #[cfg(not(target_arch = "wasm32"))]
    DiskJson(Option<PathBuf>),
    /// Browser `window.localStorage` with automatic in-memory fallback when restricted.
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    WebLocalStorage(#[debug(skip)] Arc<RwLock<HashMap<String, String>>>),
    /// Apple `NSUserDefaults.standardUserDefaults` with in-memory fallback on iOS.
    #[cfg(target_os = "ios")]
    AppleUserDefaults(#[debug(skip)] Arc<RwLock<HashMap<String, String>>>),
    /// Guest WASM local mirror synchronized to host persistent storage via `GuestSdkHost::host_storage_op`.
    #[cfg(any(test, all(target_arch = "wasm32", feature = "guest-wasm")))]
    GuestHost(#[debug(skip)] Arc<RwLock<HashMap<String, String>>>),
}
