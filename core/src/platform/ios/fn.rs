use super::*;

#[link(name = "objc")]
unsafe extern "C" {
    /// Body of the `objc_getClass` free function.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - A `*const c_char` parameter.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - A `*mut c_void` value.
    fn objc_getClass(name: *const c_char) -> *mut c_void;
    /// Body of the `sel_registerName` free function.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - A `*const c_char` parameter.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - A `*mut c_void` value.
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    /// Body of the `objc_msgSend` free function.
    fn objc_msgSend();
    /// Pushes an Objective-C autorelease pool frame on the current thread.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque pool token released via `objc_autoreleasePoolPop`.
    fn objc_autoreleasePoolPush() -> *mut c_void;
    /// Pops and drains an Objective-C autorelease pool frame previously pushed on the current thread.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Opaque pool token returned by `objc_autoreleasePoolPush`.
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}

#[link(name = "UIKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Copies pixel bytes into an immutable CoreFoundation `CFDataRef` safe for async CoreAnimation retention.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Optional allocator (`null` for default).
    /// - `*const u8` - Source RGBA8 pixel bytes.
    /// - `isize` - Byte count.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CFDataRef`.
    fn CFDataCreate(allocator: *const c_void, bytes: *const u8, length: isize) -> *mut c_void;
    /// Releases a retained CoreFoundation object.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation object pointer.
    fn CFRelease(cf: *const c_void);
}

#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Creates a calibrated `CGColorSpaceRef` matching the named color space (e.g. `kCGColorSpaceSRGB`).
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Named CoreGraphics color space constant (`CFStringRef`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CGColorSpaceRef`, or null if unavailable.
    fn CGColorSpaceCreateWithName(name: *const c_void) -> *mut c_void;
    /// Global CoreGraphics constant identifying the standard sRGB IEC61966-2.1 color space.
    static kCGColorSpaceSRGB: *const c_void;
    /// Body of the `CGColorSpaceCreateDeviceRGB` free function.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - A `*mut c_void` value.
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    /// Body of the `CGColorSpaceRelease` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    fn CGColorSpaceRelease(space: *mut c_void);
    /// Creates a `CGDataProviderRef` retaining an immutable `CFDataRef` without dangling pointers.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Retained `CFDataRef` backing the image pixels.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CGDataProviderRef`.
    fn CGDataProviderCreateWithCFData(data: *mut c_void) -> *mut c_void;
    /// Body of the `CGDataProviderRelease` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    fn CGDataProviderRelease(provider: *mut c_void);
    /// Body of the `CGImageCreate` free function.
    ///
    /// # Arguments
    ///
    /// - `usize` - A non-negative integer (`usize`).
    /// - `usize` - A non-negative integer (`usize`).
    /// - `usize` - A non-negative integer (`usize`).
    /// - `usize` - A non-negative integer (`usize`).
    /// - `usize` - A non-negative integer (`usize`).
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `u32` - A 32-bit unsigned integer (`u32`).
    /// - `*mut c_void` - A `*mut c_void` parameter.
    /// - `*const f64` - A `*const f64` parameter.
    /// - `bool` - A boolean (`bool`).
    /// - `i32` - A 32-bit signed integer (`i32`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - A `*mut c_void` value.
    fn CGImageCreate(
        width: usize,
        height: usize,
        bits_per_component: usize,
        bits_per_pixel: usize,
        bytes_per_row: usize,
        space: *mut c_void,
        bitmap_info: u32,
        provider: *mut c_void,
        decode: *const f64,
        should_interpolate: bool,
        intent: i32,
    ) -> *mut c_void;
    /// Body of the `CGImageRelease` free function.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - A `*mut c_void` parameter.
    fn CGImageRelease(image: *mut c_void);
}

/// Sends a 0-arg Objective-C message returning a pointer on iOS / iPadOS.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `*mut c_void` - Returned object pointer.
pub(crate) fn uikit_send_ptr0(receiver: *mut c_void, sel: *mut c_void) -> *mut c_void {
    if receiver.is_null() {
        return null_mut();
    }
    // SAFETY: Matches 64-bit ARM64/x86_64 Apple Objective-C ABI for 0-arg pointer return.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a 0-arg Objective-C message returning `isize` (`NSInteger`).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `isize` - Returned `NSInteger`.
pub(crate) fn uikit_send_isize0(receiver: *mut c_void, sel: *mut c_void) -> isize {
    if receiver.is_null() {
        return 0;
    }
    // SAFETY: Matches 64-bit Apple Objective-C ABI for `NSInteger`.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a 0-arg Objective-C message returning `f64` (`CGFloat`).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Selector pointer.
///
/// # Returns
///
/// - `f64` - Returned `CGFloat`.
pub(crate) fn uikit_send_f64_0(receiver: *mut c_void, sel: *mut c_void) -> f64 {
    if receiver.is_null() {
        return 2.0;
    }
    // SAFETY: Matches 64-bit Apple Objective-C ABI for `CGFloat`.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> f64 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Queries `UIDevice.currentDevice.userInterfaceIdiom` to distinguish iOS Phone vs iPadOS Tablet.
///
/// # Returns
///
/// - `PlatformKind` - `PlatformKind::IpadOs` on iPad hardware, `PlatformKind::Ios` on iPhone.
#[must_use]
pub fn ios_detect_platform_kind() -> PlatformKind {
    // SAFETY: Static null-terminated Objective-C class and selector names.
    let (device_cls, sel_current, sel_idiom): (*mut c_void, *mut c_void, *mut c_void) = unsafe {
        (
            objc_getClass(UIKIT_CLS_UI_DEVICE.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_CURRENT_DEVICE.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_USER_INTERFACE_IDIOM.as_ptr().cast::<c_char>()),
        )
    };
    let device: *mut c_void = uikit_send_ptr0(device_cls, sel_current);
    let idiom: isize = uikit_send_isize0(device, sel_idiom);
    if idiom == UI_USER_INTERFACE_IDIOM_PAD {
        PlatformKind::IpadOs
    } else {
        PlatformKind::Ios
    }
}

/// Queries the native Retina scale factor via `UIScreen.mainScreen.nativeScale`.
///
/// # Returns
///
/// - `f32` - Device scale factor (`2.0` or `3.0`).
#[must_use]
pub fn ios_screen_scale() -> f32 {
    // SAFETY: Static null-terminated Objective-C class and selector names.
    let (screen_cls, sel_main, sel_scale): (*mut c_void, *mut c_void, *mut c_void) = unsafe {
        (
            objc_getClass(UIKIT_CLS_UI_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_MAIN_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_NATIVE_SCALE.as_ptr().cast::<c_char>()),
        )
    };
    let screen: *mut c_void = uikit_send_ptr0(screen_cls, sel_main);
    let scale: f64 = uikit_send_f64_0(screen, sel_scale);
    if scale > 0.0 { scale as f32 } else { 2.0 }
}

/// Queries the active iOS / iPadOS dark mode appearance via `UIScreen.mainScreen.traitCollection.userInterfaceStyle`.
///
/// # Returns
///
/// - `ThemeMode` - Active UIKit interface style.
#[must_use]
pub fn ios_system_theme() -> ThemeMode {
    // SAFETY: Static null-terminated Objective-C class and selector names.
    let (screen_cls, sel_main, sel_traits, sel_style): (
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
    ) = unsafe {
        (
            objc_getClass(UIKIT_CLS_UI_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_MAIN_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_TRAIT_COLLECTION.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_USER_INTERFACE_STYLE.as_ptr().cast::<c_char>()),
        )
    };
    let screen: *mut c_void = uikit_send_ptr0(screen_cls, sel_main);
    let traits: *mut c_void = uikit_send_ptr0(screen, sel_traits);
    let style: isize = uikit_send_isize0(traits, sel_style);
    if style == UI_USER_INTERFACE_STYLE_DARK {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Queries the native display maximum refresh rate via `UIScreen.mainScreen.maximumFramesPerSecond`.
///
/// # Returns
///
/// - `f32` - Active display refresh rate in Hertz (`120.0` on ProMotion iPhones/iPads, `60.0` fallback).
#[must_use]
pub fn ios_display_refresh_rate_hz() -> f32 {
    // SAFETY: Static null-terminated Objective-C class and selector names.
    let (screen_cls, sel_main, sel_max_fps): (*mut c_void, *mut c_void, *mut c_void) = unsafe {
        (
            objc_getClass(UIKIT_CLS_UI_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_MAIN_SCREEN.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_MAX_FPS.as_ptr().cast::<c_char>()),
        )
    };
    let screen: *mut c_void = uikit_send_ptr0(screen_cls, sel_main);
    let hz: isize = uikit_send_isize0(screen, sel_max_fps);
    if hz >= 24 {
        (hz as f32).max(MIN_REFRESH_RATE_HZ)
    } else {
        FALLBACK_REFRESH_RATE_HZ
    }
}

/// Allocates a `UIWindow`, `UIView`, and triple-buffered `CAMetalLayer` via direct UIKit / QuartzCore FFI.
///
/// # Returns
///
/// - `(usize, usize, usize)` - Tuple `(ui_window, ui_view, metal_layer)`.
pub(crate) fn ios_create_native_handles() -> (usize, usize, usize) {
    // SAFETY: Static null-terminated Objective-C names.
    let (win_cls, view_cls, layer_cls, sel_alloc, sel_init, sel_layer, sel_max_drawables): (
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
        *mut c_void,
    ) = unsafe {
        (
            objc_getClass(UIKIT_CLS_UI_WINDOW.as_ptr().cast::<c_char>()),
            objc_getClass(UIKIT_CLS_UI_VIEW.as_ptr().cast::<c_char>()),
            objc_getClass(UIKIT_CLS_CA_METAL_LAYER.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_ALLOC.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_INIT.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_LAYER.as_ptr().cast::<c_char>()),
            sel_registerName(UIKIT_SEL_SET_MAX_DRAWABLE_COUNT.as_ptr().cast::<c_char>()),
        )
    };
    let ui_window: *mut c_void = uikit_send_ptr0(uikit_send_ptr0(win_cls, sel_alloc), sel_init);
    let ui_view: *mut c_void = uikit_send_ptr0(uikit_send_ptr0(view_cls, sel_alloc), sel_init);
    let metal_layer: *mut c_void = uikit_send_ptr0(layer_cls, sel_layer);
    if !metal_layer.is_null() {
        let scale: f64 = ios_screen_scale() as f64;
        // SAFETY: Configures `CAMetalLayer` with native Retina `contentsScale`, `framebufferOnly = YES`, and triple-buffered drawable count.
        unsafe {
            let sel_scale: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_CONTENTS_SCALE.as_ptr().cast::<c_char>());
            let set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) =
                transmute(objc_msgSend as *const ());
            set_f64(metal_layer, sel_scale, scale);
            let sel_fb_only: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_FRAMEBUFFER_ONLY.as_ptr().cast::<c_char>());
            let set_bool: unsafe extern "C" fn(*mut c_void, *mut c_void, i8) =
                transmute(objc_msgSend as *const ());
            set_bool(metal_layer, sel_fb_only, 1);
            let sel_tx: *mut c_void = sel_registerName(
                UIKIT_SEL_SET_PRESENTS_WITH_TRANSACTION
                    .as_ptr()
                    .cast::<c_char>(),
            );
            set_bool(metal_layer, sel_tx, 0);
            let set_usize: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
                transmute(objc_msgSend as *const ());
            set_usize(
                metal_layer,
                sel_max_drawables,
                IOS_METAL_TRIPLE_BUFFER_COUNT,
            );
        }
    }
    (ui_window as usize, ui_view as usize, metal_layer as usize)
}

/// Executes `operation` inside a scoped Objective-C autorelease pool so transient `CAMetalDrawable` objects release immediately.
///
/// # Arguments
///
/// - `F` - Closure executing Metal/UIKit Objective-C calls.
///
/// # Returns
///
/// - `T` - Value returned by `operation`.
pub(crate) fn ios_with_autorelease_pool<T, F>(operation: F) -> T
where
    F: FnOnce() -> T,
{
    // SAFETY: `objc_autoreleasePoolPush` returns an opaque token popped by `IosAutoreleasePoolGuard::drop`.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let _guard: IosAutoreleasePoolGuard = IosAutoreleasePoolGuard { pool };
    operation()
}

/// Pops an Objective-C autorelease pool token obtained from `objc_autoreleasePoolPush`.
///
/// # Arguments
///
/// - `*mut c_void` - Pool token to drain (`null` is ignored).
pub(crate) fn ios_autorelease_pool_pop(pool: *mut c_void) {
    if !pool.is_null() {
        // SAFETY: `pool` was returned by `objc_autoreleasePoolPush` on the current thread.
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
    }
}

/// Synchronizes a UIKit `CAMetalLayer`'s `contentsScale` and physical `drawableSize` only when dimensions or scale change, avoiding unnecessary drawable-pool invalidations.
///
/// # Arguments
///
/// - `usize` - Raw `CAMetalLayer*` pointer.
/// - `u32` - Physical drawable width in pixels.
/// - `u32` - Physical drawable height in pixels.
/// - `f32` - Active display scale factor.
pub(crate) fn ios_sync_metal_layer_metrics(layer_ptr: usize, phys_w: u32, phys_h: u32, scale: f32) {
    if layer_ptr == 0 {
        return;
    }
    let layer: *mut c_void = layer_ptr as *mut c_void;
    let clamped_scale: f64 = (scale.clamp(0.25, 16.0)) as f64;
    let target_w: f64 = phys_w.clamp(1, IOS_METAL_MAX_TEXTURE_DIM) as f64;
    let target_h: f64 = phys_h.clamp(1, IOS_METAL_MAX_TEXTURE_DIM) as f64;
    // SAFETY: `CAMetalLayer` implements `contentsScale`, `setContentsScale:`, `drawableSize`, and `setDrawableSize:` on 64-bit iOS/iPadOS.
    unsafe {
        let sel_get_scale: *mut c_void =
            sel_registerName(UIKIT_SEL_CONTENTS_SCALE.as_ptr().cast::<c_char>());
        let cur_scale: f64 = uikit_send_f64_0(layer, sel_get_scale);
        if (cur_scale - clamped_scale).abs() > 0.01 {
            let sel_scale: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_CONTENTS_SCALE.as_ptr().cast::<c_char>());
            let set_f64: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) =
                transmute(objc_msgSend as *const ());
            set_f64(layer, sel_scale, clamped_scale);
        }
        let sel_get_size: *mut c_void =
            sel_registerName(UIKIT_SEL_DRAWABLE_SIZE.as_ptr().cast::<c_char>());
        let get_size: unsafe extern "C" fn(*mut c_void, *mut c_void) -> IosCgSize =
            transmute(objc_msgSend as *const ());
        let cur_size: IosCgSize = get_size(layer, sel_get_size);
        if (cur_size.width - target_w).abs() > 0.5 || (cur_size.height - target_h).abs() > 0.5 {
            let sel_drawable_size: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_DRAWABLE_SIZE.as_ptr().cast::<c_char>());
            let set_size: unsafe extern "C" fn(*mut c_void, *mut c_void, IosCgSize) =
                transmute(objc_msgSend as *const ());
            set_size(
                layer,
                sel_drawable_size,
                IosCgSize {
                    width: target_w,
                    height: target_h,
                },
            );
        }
    }
}

/// Allocates a calibrated CoreGraphics sRGB color space pointer (falling back to DeviceRGB) suitable for caching across frames.
///
/// # Returns
///
/// - `usize` - Raw `CGColorSpaceRef` pointer as `usize`.
pub(crate) fn ios_create_device_rgb_space() -> usize {
    // SAFETY: `kCGColorSpaceSRGB` is a CoreGraphics framework constant; falls back to `CGColorSpaceCreateDeviceRGB`.
    unsafe {
        let srgb: *mut c_void = CGColorSpaceCreateWithName(kCGColorSpaceSRGB);
        if !srgb.is_null() {
            srgb as usize
        } else {
            CGColorSpaceCreateDeviceRGB() as usize
        }
    }
}

/// Presents an RGBA8 `Framebuffer` directly onto a UIKit `CALayer` / `CAMetalLayer` via safe `CFData` + cached `CGColorSpace`.
///
/// # Arguments
///
/// - `usize` - Raw `CALayer*` pointer.
/// - `usize` - Cached `CGColorSpaceRef` pointer (`0` allocates a transient fallback).
/// - `&Framebuffer` - Rendered RGBA8 pixel buffer.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Presentation status.
pub(crate) fn ios_present_cg_image(
    layer_ptr: usize,
    cached_space: usize,
    framebuffer: &Framebuffer,
) -> Result<(), PlatformError> {
    if layer_ptr == 0 {
        return Ok(());
    }
    let width: usize = framebuffer.get_width() as usize;
    let height: usize = framebuffer.get_height() as usize;
    let bytes: &[u8] = framebuffer.get_pixels().as_slice();
    let expected_bytes: usize = width.saturating_mul(height).saturating_mul(4);
    if width == 0 || height == 0 || expected_bytes == 0 || bytes.len() < expected_bytes {
        return Ok(());
    }
    // SAFETY: `CFDataCreate` copies `bytes` into Apple-owned immutable storage retained safely by CoreAnimation.
    unsafe {
        let owned_space: bool = cached_space == 0;
        let color_space: *mut c_void = if owned_space {
            ios_create_device_rgb_space() as *mut c_void
        } else {
            cached_space as *mut c_void
        };
        let cf_data: *mut c_void = CFDataCreate(null(), bytes.as_ptr(), bytes.len() as isize);
        let provider: *mut c_void = if cf_data.is_null() {
            null_mut()
        } else {
            CGDataProviderCreateWithCFData(cf_data)
        };
        let cg_image: *mut c_void = if provider.is_null() {
            null_mut()
        } else {
            CGImageCreate(
                width,
                height,
                8,
                32,
                width * 4,
                color_space,
                IOS_CG_BITMAP_INFO_RGBA8,
                provider,
                null(),
                false,
                0,
            )
        };
        if !cg_image.is_null() {
            let sel: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_CONTENTS.as_ptr().cast::<c_char>());
            let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            let _: *mut c_void = func(layer_ptr as *mut c_void, sel, cg_image);
            CGImageRelease(cg_image);
        }
        if !provider.is_null() {
            CGDataProviderRelease(provider);
        }
        if !cf_data.is_null() {
            CFRelease(cf_data.cast_const());
        }
        if owned_space && !color_space.is_null() {
            CGColorSpaceRelease(color_space);
        }
    }
    Ok(())
}

/// Configures a UIKit `CADisplayLink*` to lock active ProMotion / LTPO rendering at the display's maximum hardware refresh rate (`CAFrameRateRangeMake(maxHz, maxHz, maxHz)`).
///
/// # Arguments
///
/// - `usize` - Raw `CADisplayLink*` pointer (`0` when detached).
/// - `f32` - Active display maximum refresh rate in Hertz from `UIScreen.maximumFramesPerSecond`.
pub(crate) fn uikit_configure_display_link_refresh(display_link: usize, max_hz: f32) {
    if display_link == 0 {
        return;
    }
    let target_hz: f32 = if max_hz.is_finite() && max_hz >= MIN_REFRESH_RATE_HZ {
        max_hz
    } else {
        FALLBACK_REFRESH_RATE_HZ
    };
    let range: CaFrameRateRange = CaFrameRateRange {
        minimum: target_hz,
        maximum: target_hz,
        preferred: target_hz,
    };
    // SAFETY: Checks `respondsToSelector:` before sending iOS 15+ `CAFrameRateRange` or fallback `NSInteger` FPS.
    unsafe {
        let link: *mut c_void = display_link as *mut c_void;
        let sel_responds: *mut c_void =
            sel_registerName(UIKIT_SEL_RESPONDS_TO_SELECTOR.as_ptr().cast::<c_char>());
        let sel_range: *mut c_void = sel_registerName(
            UIKIT_SEL_SET_PREFERRED_FRAME_RATE_RANGE
                .as_ptr()
                .cast::<c_char>(),
        );
        let responds_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i8 =
            transmute(objc_msgSend as *const ());
        if responds_fn(link, sel_responds, sel_range) != 0 {
            let set_range: unsafe extern "C" fn(*mut c_void, *mut c_void, CaFrameRateRange) =
                transmute(objc_msgSend as *const ());
            set_range(link, sel_range, range);
        } else {
            let sel_fps: *mut c_void =
                sel_registerName(UIKIT_SEL_SET_PREFERRED_FPS.as_ptr().cast::<c_char>());
            let set_fps: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
                transmute(objc_msgSend as *const ());
            set_fps(link, sel_fps, target_hz.round() as isize);
        }
    }
}

/// Pauses or resumes a UIKit `CADisplayLink*` via `-[CADisplayLink setPaused:]`.
///
/// # Arguments
///
/// - `usize` - Raw `CADisplayLink*` pointer (`0` when no display link is attached).
/// - `bool` - `true` to pause display-link ticks in background; `false` to resume.
pub(crate) fn uikit_set_display_link_paused(display_link: usize, paused: bool) {
    if display_link == 0 {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, BOOL)` ABI on 64-bit Apple platforms.
    unsafe {
        let sel: *mut c_void = sel_registerName(UIKIT_SEL_SET_PAUSED.as_ptr().cast::<c_char>());
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, i8) =
            transmute(objc_msgSend as *const ());
        func(display_link as *mut c_void, sel, if paused { 1 } else { 0 });
    }
}

/// Returns `true` when compiled for an iOS / iPadOS Simulator target where hardware `MTLDrawable.presentedTime` is unobservable.
///
/// # Returns
///
/// - `bool` - `true` on `aarch64-apple-ios-sim` / `x86_64-apple-ios` simulator targets.
#[must_use]
pub const fn ios_is_simulator_target() -> bool {
    cfg!(target_abi = "sim")
}

/// Converts a positive finite Apple `CFTimeInterval` timestamp in seconds into nanoseconds (`None` when `<= 0.0` or non-finite).
///
/// # Arguments
///
/// - `f64` - `CFTimeInterval` value in seconds from `CADisplayLink` or `MTLDrawable.presentedTime`.
///
/// # Returns
///
/// - `Option<u64>` - Nanosecond timestamp, or `None` when unobservable/unset.
#[must_use]
pub fn ios_cf_time_secs_to_ns(secs: f64) -> Option<u64> {
    if secs.is_finite() && secs > 0.0 {
        Some((secs * 1_000_000_000.0).round() as u64)
    } else {
        None
    }
}

/// Converts a flat `DirectGpuFrameBatch` into ordered `GpuBatch` records ready for `NativeGpuDriver::submit_batches` onto `CAMetalLayer`.
///
/// # Arguments
///
/// - `&DirectGpuFrameBatch` - Compiled zero-CPU-mirror direct GPU frame batch.
///
/// # Returns
///
/// - `Vec<GpuBatch>` - Scissor-ordered GPU batches carrying packed 64-byte `GpuPrimitiveInstance` records.
#[must_use]
pub fn ios_direct_gpu_batches_from_frame(batch: &DirectGpuFrameBatch) -> Vec<GpuBatch> {
    let mut out: Vec<GpuBatch> = Vec::with_capacity(batch.get_draw_ranges().len());
    let all_prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
    for range in batch.get_draw_ranges().iter() {
        let start: usize = range.get_base_instance() as usize;
        let end: usize = start
            .saturating_add(range.get_instance_count() as usize)
            .min(all_prims.len());
        if start >= end {
            continue;
        }
        let mut gb: GpuBatch = GpuBatch::default();
        gb.set_scissor(Rect::new(
            range.get_scissor_x() as f32,
            range.get_scissor_y() as f32,
            range.get_scissor_w() as f32,
            range.get_scissor_h() as f32,
        ));
        gb.set_scroll_offset([range.get_scroll_x(), range.get_scroll_y()]);
        gb.set_texture_slot(range.get_texture_slot());
        gb.set_layer_id(range.get_layer_id());
        gb.get_mut_primitives()
            .extend_from_slice(&all_prims[start..end]);
        out.push(gb);
    }
    out
}

/// Allocates an autoreleased `NSString*` from UTF-8 text on iOS via `stringWithUTF8String:`.
///
/// # Arguments
///
/// - `&str` - UTF-8 string slice.
///
/// # Returns
///
/// - `*mut c_void` - Autoreleased `NSString*` pointer, or null on failure.
pub(crate) fn ios_ns_string(text: &str) -> *mut c_void {
    let Ok(c_str) = CString::new(text) else {
        return null_mut();
    };
    // SAFETY: Static null-terminated Objective-C class and selector names with valid `CString`.
    unsafe {
        let cls: *mut c_void = objc_getClass(UIKIT_CLS_NS_STRING.as_ptr().cast::<c_char>());
        if cls.is_null() {
            return null_mut();
        }
        let sel: *mut c_void =
            sel_registerName(UIKIT_SEL_STRING_WITH_UTF8.as_ptr().cast::<c_char>());
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        func(cls, sel, c_str.as_ptr())
    }
}

/// Reads a UTF-8 string preference from `NSUserDefaults.standardUserDefaults`.
///
/// # Arguments
///
/// - `&str` - Preference key.
///
/// # Returns
///
/// - `Option<String>` - Stored preference value when present.
#[must_use]
pub(crate) fn ios_user_defaults_get(key: &str) -> Option<String> {
    let key_ns: *mut c_void = ios_ns_string(key);
    if key_ns.is_null() {
        return None;
    }
    // SAFETY: Invokes `[[NSUserDefaults standardUserDefaults] stringForKey:]` and `UTF8String`.
    unsafe {
        let cls: *mut c_void = objc_getClass(UIKIT_CLS_NS_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let sel_std: *mut c_void =
            sel_registerName(UIKIT_SEL_STANDARD_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let defaults: *mut c_void = uikit_send_ptr0(cls, sel_std);
        if defaults.is_null() {
            return None;
        }
        let sel_get: *mut c_void =
            sel_registerName(UIKIT_SEL_STRING_FOR_KEY.as_ptr().cast::<c_char>());
        let get_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        let val_ns: *mut c_void = get_fn(defaults, sel_get, key_ns);
        if val_ns.is_null() {
            return None;
        }
        let sel_utf8: *mut c_void =
            sel_registerName(UIKIT_SEL_UTF8_STRING.as_ptr().cast::<c_char>());
        let utf8_ptr: *const c_char = uikit_send_ptr0(val_ns, sel_utf8).cast::<c_char>();
        if utf8_ptr.is_null() {
            return None;
        }
        CStr::from_ptr(utf8_ptr).to_str().ok().map(str::to_string)
    }
}

/// Persists a UTF-8 string preference into `NSUserDefaults.standardUserDefaults`.
///
/// # Arguments
///
/// - `&str` - Preference key.
/// - `&str` - Preference value.
///
/// # Returns
///
/// - `bool` - `true` when `NSUserDefaults` was available and updated.
#[must_use]
pub(crate) fn ios_user_defaults_set(key: &str, value: &str) -> bool {
    let key_ns: *mut c_void = ios_ns_string(key);
    let val_ns: *mut c_void = ios_ns_string(value);
    if key_ns.is_null() || val_ns.is_null() {
        return false;
    }
    // SAFETY: Invokes `[[NSUserDefaults standardUserDefaults] setObject:forKey:]`.
    unsafe {
        let cls: *mut c_void = objc_getClass(UIKIT_CLS_NS_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let sel_std: *mut c_void =
            sel_registerName(UIKIT_SEL_STANDARD_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let defaults: *mut c_void = uikit_send_ptr0(cls, sel_std);
        if defaults.is_null() {
            return false;
        }
        let sel_set: *mut c_void =
            sel_registerName(UIKIT_SEL_SET_OBJECT_FOR_KEY.as_ptr().cast::<c_char>());
        let set_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const ());
        set_fn(defaults, sel_set, val_ns, key_ns);
        true
    }
}

/// Removes a preference key from `NSUserDefaults.standardUserDefaults`.
///
/// # Arguments
///
/// - `&str` - Preference key.
///
/// # Returns
///
/// - `bool` - `true` when `NSUserDefaults` was available and updated.
#[must_use]
pub(crate) fn ios_user_defaults_remove(key: &str) -> bool {
    let key_ns: *mut c_void = ios_ns_string(key);
    if key_ns.is_null() {
        return false;
    }
    // SAFETY: Invokes `[[NSUserDefaults standardUserDefaults] removeObjectForKey:]`.
    unsafe {
        let cls: *mut c_void = objc_getClass(UIKIT_CLS_NS_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let sel_std: *mut c_void =
            sel_registerName(UIKIT_SEL_STANDARD_USER_DEFAULTS.as_ptr().cast::<c_char>());
        let defaults: *mut c_void = uikit_send_ptr0(cls, sel_std);
        if defaults.is_null() {
            return false;
        }
        let sel_rem: *mut c_void =
            sel_registerName(UIKIT_SEL_REMOVE_OBJECT_FOR_KEY.as_ptr().cast::<c_char>());
        let rem_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const ());
        rem_fn(defaults, sel_rem, key_ns);
        true
    }
}
