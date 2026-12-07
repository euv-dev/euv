use super::*;

/// Detects the compile-time target `PlatformKind` for the current binary.
///
/// # Returns
///
/// - `PlatformKind` - Active platform kind (`iPadOS` is refined dynamically on iOS via `UIDevice`).
#[must_use]
pub fn detect_current_platform() -> PlatformKind {
    #[cfg(target_arch = "wasm32")]
    {
        PlatformKind::Web
    }
    #[cfg(target_env = "ohos")]
    {
        PlatformKind::HarmonyOs
    }
    #[cfg(target_os = "android")]
    {
        PlatformKind::Android
    }
    #[cfg(target_os = "ios")]
    {
        ios_detect_platform_kind()
    }
    #[cfg(target_os = "watchos")]
    {
        PlatformKind::Wearable
    }
    #[cfg(target_os = "macos")]
    {
        PlatformKind::MacOs
    }
    #[cfg(target_os = "windows")]
    {
        PlatformKind::Windows
    }
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    {
        PlatformKind::Linux
    }
    #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
    {
        PlatformKind::Headless
    }
}

/// Instantiates the native `PlatformBackend` for the active compile target.
///
/// # Returns
///
/// - `Box<dyn PlatformBackend>` - Ready-to-use native OS or web platform backend.
#[must_use]
pub fn create_native_platform() -> Box<dyn PlatformBackend> {
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(WebPlatform::default())
    }
    #[cfg(target_env = "ohos")]
    {
        Box::new(HarmonyPlatform::default())
    }
    #[cfg(target_os = "android")]
    {
        Box::new(AndroidPlatform::default())
    }
    #[cfg(target_os = "ios")]
    {
        Box::new(IosPlatform::default())
    }
    #[cfg(target_os = "watchos")]
    {
        Box::new(WearablePlatform::for_vendor(WearableVendor::WatchOs))
    }
    #[cfg(target_os = "macos")]
    {
        Box::new(MacOsPlatform::default())
    }
    #[cfg(target_os = "windows")]
    {
        Box::new(WindowsPlatform::default())
    }
    #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
    {
        Box::new(LinuxPlatform::default())
    }
    #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
    {
        Box::new(HeadlessPlatform::default())
    }
}

/// Instantiates a ready-to-use `PlatformBackend` for any explicit `PlatformKind` uniformly across all hosts.
///
/// # Arguments
///
/// - `PlatformKind` - Target execution platform kind.
///
/// # Returns
///
/// - `Box<dyn PlatformBackend>` - Concrete native, adaptive, or emulated platform backend.
#[must_use]
pub fn create_platform_for_kind(kind: PlatformKind) -> Box<dyn PlatformBackend> {
    match kind {
        PlatformKind::Terminal => Box::new(TerminalPlatform::with_mode(
            TerminalHostMode::InteractiveTui,
        )),
        PlatformKind::TerminalCli => {
            Box::new(TerminalPlatform::with_mode(TerminalHostMode::StaticCli))
        }
        PlatformKind::Wearable => Box::new(WearablePlatform::default()),
        PlatformKind::HarmonyOs => Box::new(HarmonyPlatform::default()),
        PlatformKind::MiniApp => Box::new(MiniAppPlatform::default()),
        PlatformKind::QuickApp => Box::new(QuickAppPlatform::default()),
        PlatformKind::Headless => Box::new(HeadlessPlatform::default()),
        other => {
            if other == detect_current_platform() {
                create_native_platform()
            } else {
                Box::new(HeadlessPlatform::emulating(
                    other,
                    1.0,
                    SafeAreaInsets::default(),
                ))
            }
        }
    }
}

/// Installs a thread-local synchronous live-resize trampoline for the lifetime of the returned RAII guard.
///
/// # Arguments
///
/// - `fn(usize, NativeLiveResizeAction)` - Trampoline callback receiving context address and live-resize action.
/// - `usize` - Raw context address owned exclusively for the guard's lexical lifetime.
///
/// # Returns
///
/// - `LiveResizeTrampolineGuard` - Guard restoring any prior trampoline on drop.
#[must_use]
pub fn install_live_resize_trampoline(
    callback: fn(usize, NativeLiveResizeAction),
    ctx_addr: usize,
) -> LiveResizeTrampolineGuard {
    let previous: Option<LiveResizeTrampolineEntry> =
        LIVE_RESIZE_TRAMPOLINE.with(|slot: &Cell<Option<LiveResizeTrampolineEntry>>| {
            slot.replace(Some((callback, ctx_addr)))
        });
    LiveResizeTrampolineGuard { previous }
}

/// Routes a synchronous native window delegate live-resize notification into the active thread-local trampoline when installed.
///
/// # Arguments
///
/// - `NativeLiveResizeAction` - Live-resize lifecycle or geometry notification from the OS window delegate.
///
/// # Returns
///
/// - `bool` - `true` when an active trampoline handled the notification synchronously; `false` when none is installed.
pub fn notify_native_live_resize(action: NativeLiveResizeAction) -> bool {
    let entry: Option<LiveResizeTrampolineEntry> =
        LIVE_RESIZE_TRAMPOLINE.with(|slot: &Cell<Option<LiveResizeTrampolineEntry>>| slot.get());
    let Some((callback, ctx_addr)) = entry else {
        return false;
    };
    let already_active: bool = LIVE_RESIZE_IN_PROGRESS.with(|flag: &Cell<bool>| {
        if flag.get() {
            true
        } else {
            flag.set(true);
            false
        }
    });
    if already_active {
        return true;
    }
    let result: Result<(), Box<dyn Any + Send>> =
        catch_unwind(AssertUnwindSafe(|| callback(ctx_addr, action)));
    LIVE_RESIZE_IN_PROGRESS.with(|flag: &Cell<bool>| flag.set(false));
    if let Err(payload) = result {
        resume_unwind(payload);
    }
    true
}

/// Dispatches deferred native modal event tokens outside any `&mut PlatformBackend` borrow so OS modal resize loops re-enter `App` safely.
///
/// # Arguments
///
/// - `Vec<NativeModalToken>` - Ordered native modal event tokens previously dequeued by `PlatformBackend::dequeue_native_events`.
pub fn dispatch_native_modal_tokens(tokens: Vec<NativeModalToken>) {
    if tokens.is_empty() {
        return;
    }
    #[cfg(target_os = "macos")]
    {
        macos_dispatch_retained_modal_events(&tokens);
    }
    #[cfg(target_os = "windows")]
    {
        win32_dispatch_modal_tokens(&tokens);
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        let _: Vec<NativeModalToken> = tokens;
    }
}

/// Packs an RGBA8 framebuffer sub-rectangle `(x0, y0, width, height)` into tightly packed BGRA8 bytes for Linux/Win32 native blits.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer.
/// - `u32` - Inclusive left pixel coordinate.
/// - `u32` - Inclusive top pixel coordinate.
/// - `u32` - Sub-rectangle width in pixels.
/// - `u32` - Sub-rectangle height in pixels.
///
/// # Returns
///
/// - `Vec<u8>` - Packed BGRA8 sub-rectangle bytes (`width * height * 4`).
#[cfg(any(target_os = "linux", target_os = "windows"))]
#[must_use]
pub(crate) fn pack_bgra_subrect(
    framebuffer: &Framebuffer,
    x0: u32,
    y0: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let fb_w: usize = framebuffer.get_width() as usize;
    let src: &[u8] = framebuffer.get_pixels().as_slice();
    let mut bgra: Vec<u8> = Vec::with_capacity((width as usize) * (height as usize) * 4);
    for row in y0..(y0 + height) {
        let row_start: usize = ((row as usize) * fb_w + (x0 as usize)) * 4;
        let row_end: usize = row_start + (width as usize) * 4;
        if row_end <= src.len() {
            for px in src[row_start..row_end].as_chunks::<4>().0 {
                bgra.push(px[2]);
                bgra.push(px[1]);
                bgra.push(px[0]);
                bgra.push(px[3]);
            }
        }
    }
    bgra
}
