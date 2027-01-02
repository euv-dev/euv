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
    /// Looks up a registered Objective-C protocol by null-terminated name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Protocol name (e.g. `"NSTextInputClient\0"`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Protocol pointer or null if unavailable.
    fn objc_getProtocol(name: *const c_char) -> *mut c_void;
    /// Declares protocol conformance on an Objective-C class.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target class pointer.
    /// - `*mut c_void` - Protocol pointer returned by `objc_getProtocol`.
    ///
    /// # Returns
    ///
    /// - `i8` - Non-zero on success.
    fn class_addProtocol(cls: *mut c_void, protocol: *mut c_void) -> i8;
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
    /// Superclass dispatch entry point for overridden Objective-C methods (`-[super ...]`).
    fn objc_msgSendSuper();
    /// Struct-return `objc_msgSend_stret` entry point required for `CGRect` returns on x86_64 macOS.
    #[cfg(target_arch = "x86_64")]
    fn objc_msgSend_stret();
    /// Pushes a thread-local Objective-C autorelease pool frame.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Opaque pool token for `objc_autoreleasePoolPop`.
    fn objc_autoreleasePoolPush() -> *mut c_void;
    /// Drains and pops an Objective-C autorelease pool frame.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Pool token previously returned by `objc_autoreleasePoolPush`.
    fn objc_autoreleasePoolPop(pool: *mut c_void);
    /// Allocates a new Objective-C runtime class pair subclassing `superclass`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Superclass `Class` pointer.
    /// - `*const c_char` - Null-terminated class name.
    /// - `usize` - Extra ivar bytes (`0`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Newly allocated `Class` pointer, or null on failure.
    pub(crate) fn objc_allocateClassPair(
        superclass: *mut c_void,
        name: *const c_char,
        extra_bytes: usize,
    ) -> *mut c_void;
    /// Registers an Objective-C class pair created by `objc_allocateClassPair`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Allocated `Class` pointer.
    pub(crate) fn objc_registerClassPair(cls: *mut c_void);
    /// Installs an Objective-C method implementation on `cls`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `Class` pointer.
    /// - `*mut c_void` - Selector pointer (`SEL`).
    /// - `*const c_void` - C function pointer (`IMP`).
    /// - `*const c_char` - Objective-C type encoding string.
    ///
    /// # Returns
    ///
    /// - `i8` - Non-zero when the method was added.
    pub(crate) fn class_addMethod(
        cls: *mut c_void,
        name: *mut c_void,
        imp: *const c_void,
        types: *const c_char,
    ) -> i8;
}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    /// Creates a `CVDisplayLink` synchronized with all active macOS CoreGraphics displays.
    ///
    /// # Arguments
    ///
    /// - `*mut *mut c_void` - Out-pointer receiving the retained `CVDisplayLinkRef`.
    ///
    /// # Returns
    ///
    /// - `i32` - `kCVReturnSuccess` (`0`) on success.
    fn CVDisplayLinkCreateWithActiveCGDisplays(display_link_out: *mut *mut c_void) -> i32;
    /// Registers the hardware VSync callback invoked on the CoreVideo display link thread.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `CVDisplayLinkRef`.
    /// - `*const c_void` - C output callback function pointer.
    /// - `*mut c_void` - Opaque user context pointer.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    fn CVDisplayLinkSetOutputCallback(
        display_link: *mut c_void,
        callback: *const c_void,
        user_info: *mut c_void,
    ) -> i32;
    /// Starts the hardware `CVDisplayLink` VSync callback thread.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `CVDisplayLinkRef`.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    fn CVDisplayLinkStart(display_link: *mut c_void) -> i32;
    /// Stops the hardware `CVDisplayLink` VSync callback thread with zero background wakeups.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `CVDisplayLinkRef`.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success.
    fn CVDisplayLinkStop(display_link: *mut c_void) -> i32;
    /// Releases a retained `CVDisplayLinkRef`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - `CVDisplayLinkRef` to release.
    fn CVDisplayLinkRelease(display_link: *mut c_void);
    /// Queries the nominal display refresh period from a `CVDisplayLinkRef`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Active `CVDisplayLinkRef`.
    ///
    /// # Returns
    ///
    /// - `CvTime` - Nominal display refresh interval (`time_value / time_scale` seconds).
    fn CVDisplayLinkGetNominalOutputVideoRefreshPeriod(display_link: *mut c_void) -> CvTime;
}

#[link(name = "AppKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "QuartzCore", kind = "framework")]
unsafe extern "C" {}

#[link(name = "WebKit", kind = "framework")]
unsafe extern "C" {}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Copies a byte slice into an immutable CoreFoundation `CFDataRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Optional allocator (`null` for default).
    /// - `*const u8` - Source pixel byte pointer.
    /// - `isize` - Byte length.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CFDataRef` owning a copy of the pixels.
    fn CFDataCreate(allocator: *const c_void, bytes: *const u8, length: isize) -> *mut c_void;
    /// Releases a CoreFoundation object reference.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation object pointer.
    fn CFRelease(cf: *const c_void);
    /// Returns the CoreFoundation runtime type identifier for `cf`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation object pointer.
    ///
    /// # Returns
    ///
    /// - `usize` - CoreFoundation type identifier.
    fn CFGetTypeID(cf: *const c_void) -> usize;
    /// Returns the CoreFoundation runtime type identifier for `CFStringRef`.
    ///
    /// # Returns
    ///
    /// - `usize` - `CFString` type identifier.
    fn CFStringGetTypeID() -> usize;
    /// Global domain identifier (`kCFPreferencesAnyApplication`) for macOS system preferences.
    static kCFPreferencesAnyApplication: *const c_void;
    /// Synchronizes cached CoreFoundation preferences for `application_id` from disk/cfprefsd.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation application identifier (`kCFPreferencesAnyApplication`).
    ///
    /// # Returns
    ///
    /// - `u8` - Non-zero when synchronization succeeded.
    fn CFPreferencesAppSynchronize(application_id: *const c_void) -> u8;
    /// Copies the live preference value for `key` from `application_id`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Preference key (`CFStringRef`).
    /// - `*const c_void` - Application domain (`kCFPreferencesAnyApplication`).
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Retained `CFPropertyListRef` or null if unset.
    fn CFPreferencesCopyAppValue(
        key: *const c_void,
        application_id: *const c_void,
    ) -> *const c_void;
    /// Returns the macOS CoreFoundation distributed notification center handle.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Distributed `CFNotificationCenterRef`.
    fn CFNotificationCenterGetDistributedCenter() -> *mut c_void;
    /// Registers an observer callback on a CoreFoundation notification center.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CFNotificationCenterRef`.
    /// - `*const c_void` - Arbitrary observer token pointer.
    /// - `*const c_void` - Notification callback function pointer.
    /// - `*const c_void` - Notification name (`CFStringRef`).
    /// - `*const c_void` - Optional sender object filter.
    /// - `isize` - Suspension behavior constant.
    fn CFNotificationCenterAddObserver(
        center: *mut c_void,
        observer: *const c_void,
        callback: *const c_void,
        name: *const c_void,
        object: *const c_void,
        suspension_behavior: isize,
    );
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
    /// Connects or disconnects mouse movement from cursor position (`0` = dissociated for pointer lock, `1` = connected).
    ///
    /// # Arguments
    ///
    /// - `u32` - Boolean flag (`0` to dissociate, `1` to associate).
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status (`0` on success).
    fn CGAssociateMouseAndMouseCursorPosition(connected: u32) -> i32;
    /// Hides the macOS cursor on the specified display during pointer lock.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target `CGDirectDisplayID` (`0` for main display).
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status (`0` on success).
    fn CGDisplayHideCursor(display: u32) -> i32;
    /// Restores macOS cursor visibility on the specified display when exiting pointer lock.
    ///
    /// # Arguments
    ///
    /// - `u32` - Target `CGDirectDisplayID` (`0` for main display).
    ///
    /// # Returns
    ///
    /// - `i32` - CoreGraphics error status (`0` on success).
    fn CGDisplayShowCursor(display: u32) -> i32;
    /// Creates a `CGDataProviderRef` retaining `data` (`CFDataRef`) safely across asynchronous compositing.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Source `CFDataRef`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Created `CGDataProviderRef`.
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

/// Pushes an Objective-C autorelease pool for the duration of `f` so temporary Cocoa objects never accumulate across frames.
///
/// # Arguments
///
/// - `CallbackFn` - Closure executing Objective-C runtime calls.
///
/// # Returns
///
/// - `ReturnValue` - Return value produced by `f`.
pub(crate) fn macos_with_autorelease_pool<ReturnValue, CallbackFn>(
    factor_val: CallbackFn,
) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    // SAFETY: `objc_autoreleasePoolPush` returns an opaque token popped by `MacOsAutoreleasePoolGuard::drop`.
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let _guard: MacOsAutoreleasePoolGuard = MacOsAutoreleasePoolGuard { pool };
    factor_val()
}

/// Drains an Objective-C autorelease pool token obtained from `objc_autoreleasePoolPush`.
///
/// # Arguments
///
/// - `*mut c_void` - Pool token to pop.
pub(crate) fn macos_pop_autorelease_pool(pool: *mut c_void) {
    if !pool.is_null() {
        // SAFETY: `pool` was returned by `objc_autoreleasePoolPush` on the current thread.
        unsafe {
            objc_autoreleasePoolPop(pool);
        }
    }
}

/// Hardware `CVDisplayLink` callback recording monotonic VSync ticks and live refresh rate.
///
/// # Arguments
///
/// - `*mut c_void` - Active `CVDisplayLinkRef`.
/// - `*const CvTimeStamp` - Current display timestamp.
/// - `*const CvTimeStamp` - Target output display timestamp.
/// - `u64` - Input flags.
/// - `*mut u64` - Output flags.
/// - `*mut c_void` - Opaque user context pointer.
///
/// # Returns
///
/// - `i32` - `kCVReturnSuccess` (`0`).
unsafe extern "C" fn macos_cv_display_link_callback(
    _display_link: *mut c_void,
    _in_now: *const CvTimeStamp,
    in_output_time: *const CvTimeStamp,
    _flags_in: u64,
    _flags_out: *mut u64,
    _user_info: *mut c_void,
) -> i32 {
    let _: u64 = MACOS_CV_DISPLAY_LINK_TICKS.fetch_add(1, Ordering::Relaxed);
    if !in_output_time.is_null() {
        // SAFETY: CoreVideo passes a valid `CVTimeStamp` pointer for the duration of the callback.
        let timestamp_val: CvTimeStamp = unsafe { *in_output_time };
        if timestamp_val.video_refresh_period > 0 && timestamp_val.video_time_scale > 0 {
            let hz: f32 = ((timestamp_val.video_time_scale as f64)
                / (timestamp_val.video_refresh_period as f64)) as f32;
            let clamped: f32 = hz.max(MIN_REFRESH_RATE_HZ);
            MACOS_CV_DISPLAY_LINK_HZ_BITS.store(u64::from(clamped.to_bits()), Ordering::Relaxed);
        }
    }
    0
}

/// Creates and starts a native CoreVideo `CVDisplayLink` synchronized to the active macOS displays.
///
/// # Returns
///
/// - `usize` - Raw `CVDisplayLinkRef` pointer, or `0` if headless/unavailable.
#[must_use]
pub(crate) fn macos_create_display_link() -> usize {
    let mut link: *mut c_void = null_mut();
    // SAFETY: Standard CoreVideo `CVDisplayLink` creation, callback registration, and start.
    unsafe {
        if CVDisplayLinkCreateWithActiveCGDisplays(&mut link) != 0 || link.is_null() {
            return 0;
        }
        let _: i32 = CVDisplayLinkSetOutputCallback(
            link,
            macos_cv_display_link_callback as *const c_void,
            null_mut(),
        );
        let _: i32 = CVDisplayLinkStart(link);
    }
    link as usize
}

/// Pauses or resumes a live `CVDisplayLinkRef` so backgrounded macOS apps trigger zero VSync wakeups.
///
/// # Arguments
///
/// - `usize` - Raw `CVDisplayLinkRef` pointer.
/// - `bool` - `true` to stop the display link; `false` to start it.
pub(crate) fn macos_set_display_link_paused(link: usize, paused: bool) {
    if link == 0 {
        return;
    }
    // SAFETY: `link` was returned by `CVDisplayLinkCreateWithActiveCGDisplays`.
    unsafe {
        if paused {
            let _: i32 = CVDisplayLinkStop(link as *mut c_void);
        } else {
            let _: i32 = CVDisplayLinkStart(link as *mut c_void);
        }
    }
}

/// Stops and releases a `CVDisplayLinkRef`.
///
/// # Arguments
///
/// - `usize` - Raw `CVDisplayLinkRef` pointer (`0` is a no-op).
pub(crate) fn macos_destroy_display_link(link: usize) {
    if link == 0 {
        return;
    }
    // SAFETY: `link` was created by `macos_create_display_link` and is released once.
    unsafe {
        let _: i32 = CVDisplayLinkStop(link as *mut c_void);
        CVDisplayLinkRelease(link as *mut c_void);
    }
}

/// Queries the hardware display refresh rate from an active `CVDisplayLinkRef` or its latest VSync callback sample.
///
/// # Arguments
///
/// - `usize` - Raw `CVDisplayLinkRef` pointer.
///
/// # Returns
///
/// - `Option<f32>` - Detected refresh rate in Hertz if valid.
#[must_use]
pub(crate) fn macos_display_link_refresh_hz(link: usize) -> Option<f32> {
    let sampled_bits: u64 = MACOS_CV_DISPLAY_LINK_HZ_BITS.load(Ordering::Relaxed);
    if sampled_bits != 0 {
        let hz: f32 = f32::from_bits(sampled_bits as u32);
        if hz.is_finite() && hz >= MIN_REFRESH_RATE_HZ {
            return Some(hz.max(MIN_REFRESH_RATE_HZ));
        }
    }
    if link == 0 {
        return None;
    }
    // SAFETY: `link` is a valid `CVDisplayLinkRef`.
    let period: CvTime =
        unsafe { CVDisplayLinkGetNominalOutputVideoRefreshPeriod(link as *mut c_void) };
    if (period.flags & 1) == 0 && period.time_value > 0 && period.time_scale > 0 {
        let hz: f32 = ((period.time_scale as f64) / (period.time_value as f64)) as f32;
        if hz.is_finite() && hz >= MIN_REFRESH_RATE_HZ {
            return Some(hz.max(MIN_REFRESH_RATE_HZ));
        }
    }
    None
}

/// Returns the monotonic tick count emitted by the active macOS `CVDisplayLink`.
///
/// # Returns
///
/// - `u64` - Total `CVDisplayLink` callbacks observed in this process.
#[must_use]
pub(crate) fn macos_display_link_tick_count() -> u64 {
    MACOS_CV_DISPLAY_LINK_TICKS.load(Ordering::Relaxed)
}

/// Sends a single `usize` argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `usize` - Unsigned integer argument (`NSUInteger`).
pub(crate) fn objc_send_void_usize(receiver: *mut c_void, sel: *mut c_void, value: usize) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, NSUInteger)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, value);
    }
}

/// Looks up an Objective-C class pointer from a null-terminated class name constant.
///
/// # Arguments
///
/// - `&'static str` - Null-terminated Objective-C class name.
///
/// # Returns
///
/// - `*mut c_void` - Class pointer, or null if unavailable.
pub(crate) fn objc_class(name: &'static str) -> *mut c_void {
    // SAFETY: `name` is a static null-terminated ASCII string passed to libobjc.
    unsafe { objc_getClass(name.as_ptr().cast::<c_char>()) }
}

/// Registers an Objective-C selector pointer from a null-terminated selector name constant.
///
/// # Arguments
///
/// - `&'static str` - Null-terminated Objective-C selector name.
///
/// # Returns
///
/// - `*mut c_void` - Selector pointer.
pub(crate) fn objc_sel(name: &'static str) -> *mut c_void {
    // SAFETY: `name` is a static null-terminated ASCII string passed to libobjc.
    unsafe { sel_registerName(name.as_ptr().cast::<c_char>()) }
}

/// Sends a zero-argument Objective-C message returning a pointer.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `*mut c_void` - Returned object pointer.
pub(crate) fn objc_send_ptr0(receiver: *mut c_void, sel: *mut c_void) -> *mut c_void {
    if receiver.is_null() {
        return null_mut();
    }
    // SAFETY: `objc_msgSend` is transmuted to match the exact 0-arg Objective-C ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a zero-argument Objective-C message returning `f64` (`CGFloat` on 64-bit Apple platforms).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `f64` - Returned floating-point scalar.
pub(crate) fn objc_send_f64_0(receiver: *mut c_void, sel: *mut c_void) -> f64 {
    if receiver.is_null() {
        return 1.0;
    }
    // SAFETY: `objc_msgSend` matches the 64-bit Apple ABI returning `CGFloat` in `d0`/`xmm0`.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> f64 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a zero-argument Objective-C message returning `isize` (`NSInteger` on 64-bit Apple platforms).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `isize` - Returned signed integer scalar (`0` when receiver is null).
pub(crate) fn objc_send_isize0(receiver: *mut c_void, sel: *mut c_void) -> isize {
    if receiver.is_null() {
        return 0;
    }
    // SAFETY: `objc_msgSend` matches the 64-bit Apple ABI returning `NSInteger`.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> isize =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a single pointer-argument Objective-C message returning a pointer.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Argument pointer.
///
/// # Returns
///
/// - `*mut c_void` - Returned object pointer.
pub(crate) fn objc_send_ptr1(
    receiver: *mut c_void,
    sel: *mut c_void,
    arg: *mut c_void,
) -> *mut c_void {
    if receiver.is_null() {
        return null_mut();
    }
    // SAFETY: `objc_msgSend` matches the 1-pointer-arg Objective-C ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, arg)
    }
}

/// Sends a single boolean-argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `bool` - Objective-C `BOOL` argument.
pub(crate) fn objc_send_void_bool(receiver: *mut c_void, sel: *mut c_void, value: bool) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, BOOL)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, i8) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, if value { 1 } else { 0 });
    }
}

/// Sends a single `isize` argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `isize` - Integer argument.
pub(crate) fn objc_send_void_isize(receiver: *mut c_void, sel: *mut c_void, value: isize) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, NSInteger)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, isize) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, value);
    }
}

/// Sends a single `CgSize` argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `CgSize` - Size argument.
pub(crate) fn objc_send_void_size(receiver: *mut c_void, sel: *mut c_void, size: CgSize) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, NSSize)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgSize) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, size);
    }
}

/// Sends a single `f64` argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `f64` - `CGFloat` argument.
pub(crate) fn objc_send_void_f64(receiver: *mut c_void, sel: *mut c_void, value: f64) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, CGFloat)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, value);
    }
}

/// Sends a zero-argument Objective-C message returning `bool`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `bool` - Objective-C `BOOL` result.
pub(crate) fn objc_send_bool0(receiver: *mut c_void, sel: *mut c_void) -> bool {
    if receiver.is_null() {
        return false;
    }
    // SAFETY: `objc_msgSend` matches `BOOL (id, SEL)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i8 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel) != 0
    }
}

/// Sends a zero-argument Objective-C message returning `usize`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `usize` - Returned `NSUInteger`.
pub(crate) fn objc_send_usize0(receiver: *mut c_void, sel: *mut c_void) -> usize {
    if receiver.is_null() {
        return 0;
    }
    // SAFETY: `objc_msgSend` matches `NSUInteger (id, SEL)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a zero-argument Objective-C message returning `u16`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `u16` - Returned unsigned 16-bit hardware key code.
pub(crate) fn objc_send_u16_0(receiver: *mut c_void, sel: *mut c_void) -> u16 {
    if receiver.is_null() {
        return 0;
    }
    // SAFETY: `objc_msgSend` matches `unsigned short (id, SEL)` ABI.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u16 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a zero-argument Objective-C message returning `CgPoint`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `CgPoint` - Returned 2D point in window coordinates.
pub(crate) fn objc_send_point0(receiver: *mut c_void, sel: *mut c_void) -> CgPoint {
    if receiver.is_null() {
        return CgPoint::default();
    }
    // SAFETY: `CGPoint` (16 bytes, two `f64`) is returned in floating-point registers on arm64 and x86_64.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgPoint =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    }
}

/// Sends a single-`CgPoint` Objective-C message returning `CgPoint` (e.g. `convertPointToScreen:` / `convertPointFromScreen:`).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `CgPoint` - Source 2D point.
///
/// # Returns
///
/// - `CgPoint` - Converted 2D point.
pub(crate) fn objc_send_point_point1(
    receiver: *mut c_void,
    sel: *mut c_void,
    point: CgPoint,
) -> CgPoint {
    if receiver.is_null() {
        return CgPoint::default();
    }
    // SAFETY: `CGPoint` (two `f64`, 16 bytes) is passed and returned in floating-point registers on arm64 and x86_64.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgPoint) -> CgPoint =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, point)
    }
}

/// Sends `-[NSView convertPoint:fromView:]` returning the converted `CgPoint`.
///
/// # Arguments
///
/// - `*mut c_void` - Destination `NSView*` receiver.
/// - `*mut c_void` - Objective-C selector (`convertPoint:fromView:`).
/// - `CgPoint` - Source point in `from_view` coordinates (or window base coordinates when `from_view` is null).
/// - `*mut c_void` - Optional source `NSView*` (`null_mut()` for window base coordinates).
///
/// # Returns
///
/// - `CgPoint` - Point converted into `receiver` view coordinates.
pub(crate) fn objc_send_point_from_view(
    receiver: *mut c_void,
    sel: *mut c_void,
    point: CgPoint,
    from_view: *mut c_void,
) -> CgPoint {
    if receiver.is_null() {
        return point;
    }
    // SAFETY: `CGPoint` is passed and returned in floating-point registers on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgPoint, *mut c_void) -> CgPoint =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, point, from_view)
    }
}

/// Sends `+[NSWindow windowNumberAtPoint:belowWindowWithWindowNumber:]` returning the topmost window number at `screen_point`.
///
/// # Arguments
///
/// - `*mut c_void` - `NSWindow` Objective-C class pointer.
/// - `*mut c_void` - Objective-C selector (`windowNumberAtPoint:belowWindowWithWindowNumber:`).
/// - `CgPoint` - Global screen coordinate point (bottom-left primary display origin).
/// - `isize` - Window number boundary (`0` queries from the very top of the desktop window stack).
///
/// # Returns
///
/// - `isize` - Frontmost window number at `screen_point` (`0` when no window owns that point).
pub(crate) fn objc_send_window_number_at_point(
    win_cls: *mut c_void,
    sel: *mut c_void,
    screen_point: CgPoint,
    below_window_number: isize,
) -> isize {
    if win_cls.is_null() {
        return 0;
    }
    // SAFETY: Matches `NSInteger (Class, SEL, NSPoint, NSInteger)` ABI on arm64 and x86_64 macOS.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgPoint, isize) -> isize =
            transmute(objc_msgSend as *const ());
        func(win_cls, sel, screen_point, below_window_number)
    }
}

/// Sends a single pointer-argument Objective-C message returning void.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Pointer argument.
pub(crate) fn objc_send_void_ptr1(receiver: *mut c_void, sel: *mut c_void, arg: *mut c_void) {
    if receiver.is_null() {
        return;
    }
    // SAFETY: `objc_msgSend` matches `void (id, SEL, id)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, arg);
    }
}

/// Sends a 1-pointer-argument Objective-C message returning `BOOL`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Pointer argument.
///
/// # Returns
///
/// - `bool` - Boolean return value (`false` when receiver is null).
pub(crate) fn objc_send_bool1(receiver: *mut c_void, sel: *mut c_void, arg: *mut c_void) -> bool {
    if receiver.is_null() {
        return false;
    }
    // SAFETY: `objc_msgSend` matches `BOOL (id, SEL, id)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i8 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, arg) != 0
    }
}

/// Extracts UTF-8 Rust text from either an `NSString*` or an `NSAttributedString*`.
///
/// # Arguments
///
/// - `*mut c_void` - `NSString*` or `NSAttributedString*` passed by AppKit IME callbacks.
///
/// # Returns
///
/// - `String` - Decoded UTF-8 string (empty when null).
pub(crate) fn macos_extract_ns_text(a_string: *mut c_void) -> String {
    if a_string.is_null() {
        return String::new();
    }
    let string_sel: *mut c_void = objc_sel(OBJC_SEL_STRING);
    let ns_str: *mut c_void = if objc_send_bool1(
        a_string,
        objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR),
        string_sel,
    ) {
        objc_send_ptr0(a_string, string_sel)
    } else {
        a_string
    };
    if ns_str.is_null() {
        return String::new();
    }
    let utf8_ptr: *const c_char = objc_send_ptr0(ns_str, objc_sel(OBJC_SEL_UTF8_STRING)).cast();
    if utf8_ptr.is_null() {
        return String::new();
    }
    // SAFETY: `UTF8String` returns a valid null-terminated UTF-8 C string when non-null.
    unsafe { CStr::from_ptr(utf8_ptr).to_str().unwrap_or("").to_string() }
}

/// `NSTextInputClient` / `NSResponder` callback allowing `EuvImeView` to accept first responder focus.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `i8` - `1` (`YES`).
unsafe extern "C" fn macos_ime_yes(_self: *mut c_void, _cmd: *mut c_void) -> i8 {
    1
}

/// `NSTextInputClient` callback returning whether marked (pre-edit) IME composition text is active.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `i8` - `1` when marked text is non-empty, `0` otherwise.
unsafe extern "C" fn macos_ime_has_marked_text(_self: *mut c_void, _cmd: *mut c_void) -> i8 {
    i8::from(!read_macos_ime_state().marked_text.is_empty())
}

/// `NSTextInputClient` callback returning the UTF-16 range of currently marked composition text.
///
/// Converts a UTF-16 code-unit offset into a clamped UTF-8 byte boundary inside `text`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
/// - `usize` - UTF-16 code-unit offset (`MACOS_NS_NOT_FOUND` clamps to `text.len()`).
///
/// # Returns
///
/// - `usize` - Clamped UTF-8 byte offset in `0..=text.len()`.
#[must_use]
fn macos_utf16_offset_to_utf8(text: &str, utf16_off: usize) -> usize {
    if utf16_off >= MACOS_NS_NOT_FOUND {
        return text.len();
    }
    let mut seen_u16: usize = 0;
    for (byte_idx, ch) in text.char_indices() {
        if seen_u16 >= utf16_off {
            return byte_idx;
        }
        seen_u16 = seen_u16.saturating_add(ch.len_utf16());
    }
    text.len()
}

/// Converts a view-local `CgRect` into enclosing window coordinates on arm64 macOS via `-[NSView convertRect:toView:nil]`.
///
/// # Arguments
///
/// - `*mut c_void` - Source `NSView*` receiver.
/// - `CgRect` - View-local AppKit rectangle.
///
/// # Returns
///
/// - `CgRect` - Rectangle expressed in window base coordinates.
#[cfg(target_arch = "aarch64")]
#[must_use]
fn macos_view_convert_rect_to_window(ns_view: *mut c_void, rect: CgRect) -> CgRect {
    // SAFETY: On arm64 macOS, `CGRect` (4 x `f64` HFA) is passed and returned directly in FP registers.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect, *mut c_void) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(
            ns_view,
            objc_sel(OBJC_SEL_CONVERT_RECT_TO_VIEW),
            rect,
            null_mut(),
        )
    }
}

/// Converts a view-local `CgRect` into enclosing window coordinates on x86_64 macOS via `objc_msgSend_stret`.
///
/// # Arguments
///
/// - `*mut c_void` - Source `NSView*` receiver.
/// - `CgRect` - View-local AppKit rectangle.
///
/// # Returns
///
/// - `CgRect` - Rectangle expressed in window base coordinates.
#[cfg(target_arch = "x86_64")]
#[must_use]
fn macos_view_convert_rect_to_window(ns_view: *mut c_void, rect: CgRect) -> CgRect {
    let mut out: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, 32-byte `CGRect` return uses `objc_msgSend_stret`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void, CgRect, *mut c_void) =
            transmute(objc_msgSend_stret as *const ());
        func(
            &mut out,
            ns_view,
            objc_sel(OBJC_SEL_CONVERT_RECT_TO_VIEW),
            rect,
            null_mut(),
        );
    }
    out
}

/// Fallback view-to-window rect conversion on unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused `NSView*` receiver.
/// - `CgRect` - Input rectangle.
///
/// # Returns
///
/// - `CgRect` - Unchanged input rectangle.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[must_use]
fn macos_view_convert_rect_to_window(_ns_view: *mut c_void, rect: CgRect) -> CgRect {
    rect
}

/// Converts a window-coordinate `CgRect` into global macOS screen coordinates on arm64 via `-[NSWindow convertRectToScreen:]`.
///
/// # Arguments
///
/// - `*mut c_void` - Enclosing `NSWindow*` receiver.
/// - `CgRect` - Window-local AppKit rectangle.
///
/// # Returns
///
/// - `CgRect` - Rectangle in global AppKit screen coordinates.
#[cfg(target_arch = "aarch64")]
#[must_use]
fn macos_window_convert_rect_to_screen(ns_window: *mut c_void, rect: CgRect) -> CgRect {
    // SAFETY: On arm64 macOS, `CGRect` is passed and returned directly in FP registers.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(ns_window, objc_sel(OBJC_SEL_CONVERT_RECT_TO_SCREEN), rect)
    }
}

/// Converts a window-coordinate `CgRect` into global macOS screen coordinates on x86_64 via `objc_msgSend_stret`.
///
/// # Arguments
///
/// - `*mut c_void` - Enclosing `NSWindow*` receiver.
/// - `CgRect` - Window-local AppKit rectangle.
///
/// # Returns
///
/// - `CgRect` - Rectangle in global AppKit screen coordinates.
#[cfg(target_arch = "x86_64")]
#[must_use]
fn macos_window_convert_rect_to_screen(ns_window: *mut c_void, rect: CgRect) -> CgRect {
    let mut out: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, 32-byte `CGRect` return uses `objc_msgSend_stret`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void, CgRect) =
            transmute(objc_msgSend_stret as *const ());
        func(
            &mut out,
            ns_window,
            objc_sel(OBJC_SEL_CONVERT_RECT_TO_SCREEN),
            rect,
        );
    }
    out
}

/// Fallback window-to-screen rect conversion on unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused `NSWindow*` receiver.
/// - `CgRect` - Input rectangle.
///
/// # Returns
///
/// - `CgRect` - Unchanged input rectangle.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[must_use]
fn macos_window_convert_rect_to_screen(_ns_window: *mut c_void, rect: CgRect) -> CgRect {
    rect
}

/// Returns whether two logical rectangles differ by more than `0.05` points on any edge.
///
/// # Arguments
///
/// - `Rect` - Previous rectangle.
/// - `Rect` - Next rectangle.
///
/// # Returns
///
/// - `bool` - `true` when any coordinate or dimension changed significantly.
#[must_use]
fn macos_rects_differ(prev: Rect, next: Rect) -> bool {
    let dx: bool = (prev.get_x() - next.get_x()).abs() > 0.05;
    let dy: bool = (prev.get_y() - next.get_y()).abs() > 0.05;
    let dw: bool = (prev.get_width() - next.get_width()).abs() > 0.05;
    let dh: bool = (prev.get_height() - next.get_height()).abs() > 0.05;
    let pos_moved: bool = dx || dy;
    let size_moved: bool = dw || dh;
    pos_moved || size_moved
}

/// Appends any pending Press-and-Hold backward-delete key events followed by buffered `ImeEvent`s into `out_events`.
///
/// # Arguments
///
/// - `WindowId` - Target window identifier.
/// - `usize` - Number of grapheme-deleting backspace events to emit before the buffered IME events.
/// - `Vec<ImeEvent>` - Buffered IME events.
/// - `&mut Vec<WindowEvent>` - Output window event queue.
fn macos_push_drained_ime_events(
    wid: WindowId,
    delete_before: usize,
    ime_events: Vec<ImeEvent>,
    out_events: &mut Vec<WindowEvent>,
) {
    for _ in 0..delete_before {
        out_events.push(WindowEvent::KeyDown(
            wid,
            KeyEvent::new(KeyCode::Backspace, Modifiers::default(), false),
        ));
    }
    for ime_ev in ime_events.into_iter() {
        out_events.push(WindowEvent::Ime(wid, ime_ev));
    }
}

/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `NsRange` - Active marked range or `{NSNotFound, 0}` when inactive.
unsafe extern "C" fn macos_ime_marked_range(_self: *mut c_void, _cmd: *mut c_void) -> NsRange {
    let guard: RwLockReadGuard<'static, MacOsImeState> = read_macos_ime_state();
    if !guard.marked_text.is_empty() {
        return NsRange {
            location: guard.selected_utf16_loc,
            length: guard.marked_text.encode_utf16().count(),
        };
    }
    NsRange {
        location: MACOS_NS_NOT_FOUND,
        length: 0,
    }
}

/// `NSTextInputClient` callback returning the active caret/selection UTF-16 `NSRange` so macOS IME stays synchronized.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `NsRange` - Active UTF-16 selection range.
unsafe extern "C" fn macos_ime_selected_range(_self: *mut c_void, _cmd: *mut c_void) -> NsRange {
    let guard: RwLockReadGuard<'static, MacOsImeState> = read_macos_ime_state();
    NsRange {
        location: guard.selected_utf16_loc,
        length: guard.selected_utf16_len,
    }
}

/// `NSTextInputClient` callback returning supported marked-text attributes (`[NSArray array]`).
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
///
/// # Returns
///
/// - `*mut c_void` - Empty autoreleased `NSArray*`.
unsafe extern "C" fn macos_ime_valid_attributes(
    _self: *mut c_void,
    _cmd: *mut c_void,
) -> *mut c_void {
    let arr_cls: *mut c_void = objc_class(OBJC_CLS_NS_ARRAY);
    objc_send_ptr0(arr_cls, objc_sel(OBJC_SEL_ARRAY))
}

/// `NSTextInputClient` callback returning an autoreleased `NSAttributedString*` covering the active line or marked composition text for `range`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `NsRange` - Proposed UTF-16 character range.
/// - `*mut NsRange` - Optional output actual range pointer.
///
/// # Returns
///
/// - `*mut c_void` - Autoreleased `NSAttributedString*`, or null when `range` lies outside the active text.
unsafe extern "C" fn macos_ime_attributed_substring(
    _self: *mut c_void,
    _cmd: *mut c_void,
    range: NsRange,
    actual: *mut NsRange,
) -> *mut c_void {
    let combined: String = {
        let guard: RwLockReadGuard<'static, MacOsImeState> = read_macos_ime_state();
        if guard.marked_text.is_empty() {
            guard.context_text.clone()
        } else {
            let split_b: usize =
                macos_utf16_offset_to_utf8(guard.context_text.as_str(), guard.selected_utf16_loc);
            let mut merged: String =
                String::with_capacity(guard.context_text.len() + guard.marked_text.len());
            merged.push_str(&guard.context_text[..split_b]);
            merged.push_str(guard.marked_text.as_str());
            merged.push_str(&guard.context_text[split_b..]);
            merged
        }
    };
    let total_u16: usize = combined.encode_utf16().count();
    if range.location >= MACOS_NS_NOT_FOUND || range.location >= total_u16 || range.length == 0 {
        if !actual.is_null() {
            // SAFETY: Caller passes a valid writable `NSRange*` when non-null.
            unsafe {
                *actual = NsRange {
                    location: MACOS_NS_NOT_FOUND,
                    length: 0,
                };
            }
        }
        return null_mut();
    }
    let clamped_end_u16: usize = range.location.saturating_add(range.length).min(total_u16);
    let clamped_len_u16: usize = clamped_end_u16.saturating_sub(range.location);
    if !actual.is_null() {
        // SAFETY: Caller passes a valid writable `NSRange*` when non-null.
        unsafe {
            *actual = NsRange {
                location: range.location,
                length: clamped_len_u16,
            };
        }
    }
    let start_b: usize = macos_utf16_offset_to_utf8(combined.as_str(), range.location);
    let end_b: usize = macos_utf16_offset_to_utf8(combined.as_str(), clamped_end_u16);
    let slice: &str = &combined[start_b..end_b];
    let ns_str: *mut c_void = macos_ns_string(slice);
    let attr_cls: *mut c_void = objc_class(OBJC_CLS_NS_ATTRIBUTED_STRING);
    if ns_str.is_null() || attr_cls.is_null() {
        return null_mut();
    }
    let allocated: *mut c_void = objc_send_ptr0(attr_cls, objc_sel(OBJC_SEL_ALLOC));
    if allocated.is_null() {
        return null_mut();
    }
    let initialized: *mut c_void =
        objc_send_ptr1(allocated, objc_sel(OBJC_SEL_INIT_WITH_STRING), ns_str);
    if initialized.is_null() {
        return null_mut();
    }
    objc_send_ptr0(initialized, objc_sel(OBJC_SEL_AUTORELEASE))
}

/// `NSTextInputClient` callback mapping a screen point to a character index (`0`).
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `CgPoint` - Screen point.
///
/// # Returns
///
/// - `usize` - Character index (`0`).
unsafe extern "C" fn macos_ime_char_index_for_point(
    _self: *mut c_void,
    _cmd: *mut c_void,
    _pt: CgPoint,
) -> usize {
    0
}

/// `NSTextInputClient` callback returning the macOS screen-space cursor rectangle so the CJK candidate window floats directly below the caret.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `NsRange` - Character range requested by AppKit IME.
/// - `*mut NsRange` - Optional output actual range pointer.
///
/// # Returns
///
/// - `CgRect` - Screen-space `NSRect` anchored beneath the active text input.
unsafe extern "C" fn macos_ime_first_rect(
    self_view: *mut c_void,
    _cmd: *mut c_void,
    range: NsRange,
    actual: *mut NsRange,
) -> CgRect {
    let (cursor_rect, win_ptr, sel_loc, marked_len_u16): (Rect, usize, usize, usize) = {
        let guard: RwLockReadGuard<'static, MacOsImeState> = read_macos_ime_state();
        (
            guard.cursor_rect,
            guard.active_window_ptr,
            guard.selected_utf16_loc,
            guard.marked_text.encode_utf16().count(),
        )
    };
    if !actual.is_null() {
        let resolved_range: NsRange = if range.location >= MACOS_NS_NOT_FOUND {
            NsRange {
                location: sel_loc,
                length: marked_len_u16,
            }
        } else {
            range
        };
        // SAFETY: Caller passes a valid writable `NSRange*` when non-null.
        unsafe {
            *actual = resolved_range;
        }
    }
    let view_h: f64 = macos_view_logical_size_f64(self_view)
        .map(|(_, height): (f64, f64)| height.max(1.0))
        .unwrap_or_else(|| {
            f64::from(
                macos_view_logical_size(self_view)
                    .map(|(_, height): (u32, u32)| height.max(1))
                    .unwrap_or(1),
            )
        });
    let local_x: f64 = f64::from(cursor_rect.get_x());
    let local_h: f64 = f64::from(cursor_rect.get_height().max(12.0));
    let local_w: f64 = f64::from(cursor_rect.get_width().max(1.0));
    let local_y_appkit: f64 = view_h - f64::from(cursor_rect.get_y()) - local_h;
    let local_rect: CgRect = CgRect {
        origin: CgPoint {
            x: local_x,
            y: local_y_appkit,
        },
        size: CgSize {
            width: local_w,
            height: local_h,
        },
    };
    let win_rect: CgRect = if !self_view.is_null() {
        macos_view_convert_rect_to_window(self_view, local_rect)
    } else {
        local_rect
    };
    let target_win: *mut c_void = if !self_view.is_null() {
        let view_win: *mut c_void = objc_send_ptr0(self_view, objc_sel(OBJC_SEL_WINDOW));
        if !view_win.is_null() {
            view_win
        } else {
            win_ptr as *mut c_void
        }
    } else {
        win_ptr as *mut c_void
    };
    if !target_win.is_null() {
        return macos_window_convert_rect_to_screen(target_win, win_rect);
    }
    win_rect
}

/// `NSTextInputClient` callback committing final UTF-8 text (CJK, dead-key, English, Space, emoji) from macOS IME.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Committed `NSString*` or `NSAttributedString*`.
/// - `NsRange` - Replacement range.
unsafe extern "C" fn macos_ime_insert_text(
    _self: *mut c_void,
    _cmd: *mut c_void,
    a_string: *mut c_void,
    replacement: NsRange,
) {
    let raw_text: String = macos_extract_ns_text(a_string);
    let text: String = raw_text
        .chars()
        .filter(|ch: &char| !('\u{F700}'..='\u{F8FF}').contains(ch))
        .collect();
    let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
    let had_marked: bool = !guard.marked_text.is_empty();
    let has_replacement: bool =
        !had_marked && replacement.location < MACOS_NS_NOT_FOUND && replacement.length > 0;
    if !had_marked
        && !has_replacement
        && (text.is_empty()
            || text
                .chars()
                .all(|ch: char| ch.is_control() || ('\u{F700}'..='\u{F8FF}').contains(&ch)))
    {
        return;
    }
    if has_replacement {
        let rep_end: usize = replacement.location.saturating_add(replacement.length);
        if rep_end == guard.selected_utf16_loc || guard.selected_utf16_loc == 0 {
            let start_b: usize =
                macos_utf16_offset_to_utf8(guard.context_text.as_str(), replacement.location);
            let end_b: usize = macos_utf16_offset_to_utf8(guard.context_text.as_str(), rep_end);
            let del_count: usize = if end_b > start_b {
                InputNodeState::grapheme_count(&guard.context_text[start_b..end_b]).max(1)
            } else {
                replacement.length
            };
            guard.pending_delete_before = guard.pending_delete_before.saturating_add(del_count);
        }
    }
    if had_marked {
        guard.marked_text.clear();
        guard
            .pending_events
            .push(ImeEvent::Preedit(String::new(), None));
    }
    let clean: String = text
        .chars()
        .filter(|ch: &char| !ch.is_control() && !('\u{F700}'..='\u{F8FF}').contains(ch))
        .collect();
    if !clean.is_empty() {
        guard.pending_events.push(ImeEvent::Commit(clean));
    }
    guard.consumed_keydown = true;
}

/// `NSTextInputClient` callback updating live marked (pre-edit) text during CJK or dead-key composition.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Marked `NSString*` or `NSAttributedString*`.
/// - `NsRange` - Selected sub-range within marked text.
/// - `NsRange` - Replacement range.
unsafe extern "C" fn macos_ime_set_marked_text(
    _self: *mut c_void,
    _cmd: *mut c_void,
    a_string: *mut c_void,
    selected_range: NsRange,
    _replacement: NsRange,
) {
    let text: String = macos_extract_ns_text(a_string);
    let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
    guard.marked_text = text.clone();
    let sel: Option<(usize, usize)> = if text.is_empty() {
        None
    } else if selected_range.location >= MACOS_NS_NOT_FOUND {
        let end_b: usize = text.len();
        Some((end_b, end_b))
    } else {
        let start_b: usize = macos_utf16_offset_to_utf8(text.as_str(), selected_range.location);
        let end_u16: usize = selected_range
            .location
            .saturating_add(selected_range.length);
        let end_b: usize = macos_utf16_offset_to_utf8(text.as_str(), end_u16);
        Some((start_b, end_b.max(start_b)))
    };
    guard.pending_events.push(ImeEvent::Preedit(text, sel));
    guard.consumed_keydown = true;
}

/// `NSTextInputClient` callback committing and clearing active marked composition text.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
unsafe extern "C" fn macos_ime_unmark_text(_self: *mut c_void, _cmd: *mut c_void) {
    let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
    let committed: String = take(&mut guard.marked_text);
    guard
        .pending_events
        .push(ImeEvent::Preedit(String::new(), None));
    if !committed.is_empty() {
        guard.pending_events.push(ImeEvent::Commit(committed));
    }
    guard.consumed_keydown = true;
}

/// `NSResponder` callback swallowing AppKit editing selectors (`insertNewline:`, `deleteBackward:`, `moveLeft:`, etc.) without system alert beeps so `euv-core` handles editing keys cleanly.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Command selector argument.
unsafe extern "C" fn macos_ime_do_command(
    _self: *mut c_void,
    _cmd: *mut c_void,
    _selector: *mut c_void,
) {
}

/// Synchronizes the hosted `CAMetalLayer` frame without CoreAnimation lag and pumps live-resize callbacks after `NSView` frame updates.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver (or mock view responding to `layer` and `window`).
/// - `CgSize` - Updated view frame size in logical points.
pub(crate) fn macos_ime_view_sync_after_frame_resize(self_view: *mut c_void, new_size: CgSize) {
    if self_view.is_null() {
        return;
    }
    if new_size.width < 1.0 || new_size.height < 1.0 {
        return;
    }
    let layer_ptr: *mut c_void = objc_send_ptr0(self_view, objc_sel(OBJC_SEL_LAYER));
    if !layer_ptr.is_null() {
        let tx_cls: *mut c_void = objc_class(OBJC_CLS_CA_TRANSACTION);
        if !tx_cls.is_null() {
            let _: *mut c_void = objc_send_ptr0(tx_cls, objc_sel(OBJC_SEL_BEGIN));
            objc_send_void_bool(tx_cls, objc_sel(OBJC_SEL_SET_DISABLE_ACTIONS), true);
        }
        let target_frame: CgRect = CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: new_size,
        };
        // SAFETY: Invokes `-[CALayer setFrame:]` with exact `CGRect` ABI.
        unsafe {
            let set_frame: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) =
                transmute(objc_msgSend as *const ());
            set_frame(layer_ptr, objc_sel(OBJC_SEL_SET_FRAME), target_frame);
        }
        if !tx_cls.is_null() {
            let _: *mut c_void = objc_send_ptr0(tx_cls, objc_sel(OBJC_SEL_COMMIT));
        }
    }
    let ns_window: *mut c_void = objc_send_ptr0(self_view, objc_sel(OBJC_SEL_WINDOW));
    let in_live_sel: *mut c_void = objc_sel(OBJC_SEL_IN_LIVE_RESIZE);
    if !ns_window.is_null()
        && objc_send_bool1(
            ns_window,
            objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR),
            in_live_sel,
        )
        && objc_send_bool0(ns_window, in_live_sel)
    {
        let scale: f32 = clamp_viewport_scale(macos_window_backing_scale(ns_window));
        let phys_w: u32 = compute_lossless_physical_dim(new_size.width, scale);
        let phys_h: u32 = compute_lossless_physical_dim(new_size.height, scale);
        let log_w: u32 = new_size.width.round().max(1.0) as u32;
        let log_h: u32 = new_size.height.round().max(1.0) as u32;
        let handled: bool = notify_native_live_resize(NativeLiveResizeAction::Resize {
            native_window: ns_window as usize,
            logical_width: log_w,
            logical_height: log_h,
            physical_width: phys_w,
            physical_height: phys_h,
            scale_factor: scale,
        });
        if !handled {
            macos_post_wakeup_event();
        }
    }
}

/// `NSView` override forwarding `setFrameSize:` to `NSView`, keeping the hosted `CAMetalLayer` frame synchronized without CoreAnimation lag, and pumping live-resize frames inside AppKit's modal resize tracking loop.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector (`setFrameSize:`).
/// - `CgSize` - Updated view frame size in logical points.
unsafe extern "C" fn macos_ime_view_set_frame_size(
    self_view: *mut c_void,
    cmd: *mut c_void,
    new_size: CgSize,
) {
    if self_view.is_null() {
        return;
    }
    let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_VIEW);
    if !super_cls.is_null() {
        let mut sup: ObjcSuper = ObjcSuper {
            receiver: self_view,
            super_class: super_cls,
        };
        // SAFETY: Invokes `-[NSView setFrameSize:]` on `super` with matching `NSSize` (`CgSize`) ABI.
        unsafe {
            let func: unsafe extern "C" fn(*mut ObjcSuper, *mut c_void, CgSize) =
                transmute(objc_msgSendSuper as *const ());
            func(&mut sup, cmd, new_size);
        }
    }
    macos_ime_view_sync_after_frame_resize(self_view, new_size);
}

/// Registers (once per process) and returns the custom `EuvImeView` Objective-C `Class` implementing `NSView` + `NSTextInputClient`.
///
/// # Returns
///
/// - `*mut c_void` - Registered `EuvImeView` `Class` pointer (falls back to `NSView` on failure).
pub(crate) fn macos_ime_view_class() -> *mut c_void {
    let addr: usize = *MACOS_IME_VIEW_CLASS.get_or_init(|| {
        let existing: *mut c_void = objc_class(OBJC_CLS_EUV_IME_VIEW);
        if !existing.is_null() {
            return existing as usize;
        }
        let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_VIEW);
        if super_cls.is_null() {
            return 0;
        }
        // SAFETY: Allocates and registers a unique `NSView` subclass implementing `NSTextInputClient` once per process.
        unsafe {
            let cls: *mut c_void = objc_allocateClassPair(
                super_cls,
                OBJC_CLS_EUV_IME_VIEW.as_ptr().cast::<c_char>(),
                0,
            );
            if cls.is_null() {
                return super_cls as usize;
            }
            let proto: *mut c_void =
                objc_getProtocol(OBJC_PROTO_NS_TEXT_INPUT_CLIENT.as_ptr().cast::<c_char>());
            if !proto.is_null() {
                let _: i8 = class_addProtocol(cls, proto);
            }
            let _: i8 = class_addMethod(
                cls,
                objc_sel("acceptsFirstResponder\0"),
                macos_ime_yes as *const c_void,
                c"c@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("canBecomeKeyView\0"),
                macos_ime_yes as *const c_void,
                c"c@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("hasMarkedText\0"),
                macos_ime_has_marked_text as *const c_void,
                c"c@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("markedRange\0"),
                macos_ime_marked_range as *const c_void,
                OBJC_ENC_NSRANGE_RET.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("selectedRange\0"),
                macos_ime_selected_range as *const c_void,
                OBJC_ENC_NSRANGE_RET.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("validAttributesForMarkedText\0"),
                macos_ime_valid_attributes as *const c_void,
                c"@@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("attributedSubstringForProposedRange:actualRange:\0"),
                macos_ime_attributed_substring as *const c_void,
                c"@@:{_NSRange=QQ}^{_NSRange=QQ}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("characterIndexForPoint:\0"),
                macos_ime_char_index_for_point as *const c_void,
                c"Q@:{CGPoint=dd}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("firstRectForCharacterRange:actualRange:\0"),
                macos_ime_first_rect as *const c_void,
                c"{CGRect={CGPoint=dd}{CGSize=dd}}@:{_NSRange=QQ}^{_NSRange=QQ}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("insertText:replacementRange:\0"),
                macos_ime_insert_text as *const c_void,
                c"v@:@{_NSRange=QQ}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("setMarkedText:selectedRange:replacementRange:\0"),
                macos_ime_set_marked_text as *const c_void,
                c"v@:@{_NSRange=QQ}{_NSRange=QQ}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("unmarkText\0"),
                macos_ime_unmark_text as *const c_void,
                c"v@:".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel("doCommandBySelector:\0"),
                macos_ime_do_command as *const c_void,
                c"v@::".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_SET_FRAME_SIZE),
                macos_ime_view_set_frame_size as *const c_void,
                c"v@:{CGSize=dd}".as_ptr(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_CURSOR_UPDATE),
                macos_ime_view_cursor_update as *const c_void,
                OBJC_ENC_VOID_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let drag_proto: *mut c_void =
                objc_getProtocol(OBJC_PROTO_NS_DRAGGING_DESTINATION.as_ptr().cast::<c_char>());
            if !drag_proto.is_null() {
                let _: i8 = class_addProtocol(cls, drag_proto);
            }
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_DRAGGING_ENTERED),
                macos_view_dragging_entered as *const c_void,
                OBJC_ENC_USIZE_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_DRAGGING_UPDATED),
                macos_view_dragging_updated as *const c_void,
                OBJC_ENC_USIZE_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_DRAGGING_EXITED),
                macos_view_dragging_exited as *const c_void,
                OBJC_ENC_VOID_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_PREPARE_FOR_DRAG_OPERATION),
                macos_view_prepare_for_drag_operation as *const c_void,
                OBJC_ENC_BOOL_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_PERFORM_DRAG_OPERATION),
                macos_view_perform_drag_operation as *const c_void,
                OBJC_ENC_BOOL_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WANTS_PERIODIC_DRAGGING_UPDATES),
                macos_view_wants_periodic_dragging_updates as *const c_void,
                OBJC_ENC_BOOL_ID_SEL.as_ptr().cast::<c_char>(),
            );
            objc_registerClassPair(cls);
            cls as usize
        }
    });
    addr as *mut c_void
}

/// Sends an Objective-C message returning `id` with one `usize` index argument (e.g. `-[NSArray objectAtIndex:]`).
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver pointer.
/// - `*mut c_void` - Objective-C selector pointer.
/// - `usize` - Unsigned integer argument.
///
/// # Returns
///
/// - `*mut c_void` - Returned Objective-C object pointer or null.
pub(crate) fn objc_send_ptr_usize(
    receiver: *mut c_void,
    sel: *mut c_void,
    index: usize,
) -> *mut c_void {
    if receiver.is_null() {
        return null_mut();
    }
    // SAFETY: `objc_msgSend` matches `id (id, SEL, NSUInteger)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, index)
    }
}

/// Sends an Objective-C message returning `BOOL` with two object pointer arguments.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver pointer.
/// - `*mut c_void` - Objective-C selector pointer.
/// - `*mut c_void` - First object argument.
/// - `*mut c_void` - Second object argument.
///
/// # Returns
///
/// - `bool` - Boolean return value (`false` when receiver is null).
pub(crate) fn objc_send_bool2(
    receiver: *mut c_void,
    sel: *mut c_void,
    arg1: *mut c_void,
    arg2: *mut c_void,
) -> bool {
    if receiver.is_null() {
        return false;
    }
    // SAFETY: `objc_msgSend` matches `BOOL (id, SEL, id, id)` ABI on 64-bit Apple targets.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void) -> i8 =
            transmute(objc_msgSend as *const ());
        func(receiver, sel, arg1, arg2) != 0
    }
}

/// Registers `public.file-url` (`NSPasteboardTypeFileURL`) and legacy `NSFilenamesPboardType` drag types on `ns_view`.
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSView*` content view pointer.
pub(crate) fn macos_register_view_for_file_drop(ns_view: *mut c_void) {
    if ns_view.is_null() {
        return;
    }
    let file_url_type: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILE_URL);
    let filenames_type: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILENAMES);
    let arr_cls: *mut c_void = objc_class(OBJC_CLS_NS_ARRAY);
    let items: [*mut c_void; 2] = [file_url_type, filenames_type];
    // SAFETY: `+[NSArray arrayWithObjects:count:]` reads `count` valid object pointers from `items`.
    let types_arr: *mut c_void = unsafe {
        let func: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const *mut c_void,
            usize,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        func(
            arr_cls,
            objc_sel(OBJC_SEL_ARRAY_WITH_OBJECTS_COUNT),
            items.as_ptr(),
            items.len(),
        )
    };
    objc_send_void_ptr1(
        ns_view,
        objc_sel(OBJC_SEL_REGISTER_FOR_DRAGGED_TYPES),
        types_arr,
    );
}

/// Pushes `path` into `paths` when non-empty and not already present.
///
/// # Arguments
///
/// - `&mut Vec<String>` - Destination deduplicated path list.
/// - `String` - Candidate local path string.
fn macos_push_unique_drag_path(paths: &mut Vec<String>, path: String) {
    if !path.is_empty() && !paths.contains(&path) {
        paths.push(path);
    }
}

/// Extracts local filesystem paths from an AppKit `NSDraggingInfo` pasteboard, supporting modern `public.file-url` (including Finder file-reference URLs) and legacy `NSFilenamesPboardType`.
///
/// # Arguments
///
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer passed to `NSDraggingDestination`.
///
/// # Returns
///
/// - `Vec<String>` - Decoded local file paths in drag order.
pub(crate) fn macos_extract_drag_file_paths(sender: *mut c_void) -> Vec<String> {
    let pb: *mut c_void = objc_send_ptr0(sender, objc_sel(OBJC_SEL_DRAGGING_PASTEBOARD));
    if pb.is_null() {
        return Vec::new();
    }
    let mut paths: Vec<String> = Vec::new();
    let count_sel: *mut c_void = objc_sel(OBJC_SEL_COUNT);
    let obj_at_sel: *mut c_void = objc_sel(OBJC_SEL_OBJECT_AT_INDEX);
    let file_url_type: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILE_URL);
    let items: *mut c_void = objc_send_ptr0(pb, objc_sel(OBJC_SEL_PASTEBOARD_ITEMS));
    let item_count: usize = objc_send_usize0(items, count_sel);
    let str_for_type_sel: *mut c_void = objc_sel(OBJC_SEL_STRING_FOR_TYPE);
    let url_cls: *mut c_void = objc_class(OBJC_CLS_NS_URL);
    let url_with_str_sel: *mut c_void = objc_sel(OBJC_SEL_URL_WITH_STRING);
    let file_path_url_sel: *mut c_void = objc_sel(OBJC_SEL_FILE_PATH_URL);
    let is_file_url_sel: *mut c_void = objc_sel(OBJC_SEL_IS_FILE_URL);
    let path_sel: *mut c_void = objc_sel(OBJC_SEL_PATH);
    for idx in 0..item_count {
        let item: *mut c_void = objc_send_ptr_usize(items, obj_at_sel, idx);
        let url_ns_str: *mut c_void = objc_send_ptr1(item, str_for_type_sel, file_url_type);
        if url_ns_str.is_null() {
            continue;
        }
        let raw_uri: String = macos_extract_ns_text(url_ns_str);
        let ns_url: *mut c_void = if raw_uri.contains('\n') || raw_uri.contains('\r') {
            null_mut()
        } else {
            objc_send_ptr1(url_cls, url_with_str_sel, url_ns_str)
        };
        let fp_url: *mut c_void = objc_send_ptr0(ns_url, file_path_url_sel);
        let target_url: *mut c_void = if !fp_url.is_null() { fp_url } else { ns_url };
        if objc_send_bool0(target_url, is_file_url_sel) {
            let path_ns: *mut c_void = objc_send_ptr0(target_url, path_sel);
            macos_push_unique_drag_path(&mut paths, macos_extract_ns_text(path_ns));
        } else {
            for decoded in FileDropEvent::parse_file_uri_list(&raw_uri).into_iter() {
                macos_push_unique_drag_path(&mut paths, decoded);
            }
        }
    }
    if paths.is_empty() {
        let filenames_type: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_FILENAMES);
        let plist: *mut c_void = objc_send_ptr1(
            pb,
            objc_sel(OBJC_SEL_PROPERTY_LIST_FOR_TYPE),
            filenames_type,
        );
        if objc_responds_to(plist, count_sel) && objc_responds_to(plist, obj_at_sel) {
            let count: usize = objc_send_usize0(plist, count_sel);
            for idx in 0..count {
                let elem: *mut c_void = objc_send_ptr_usize(plist, obj_at_sel, idx);
                macos_push_unique_drag_path(&mut paths, macos_extract_ns_text(elem));
            }
        }
    }
    paths
}

/// Converts `NSDraggingInfo.draggingLocation` from macOS bottom-left window coordinates to top-left logical view `Point`.
///
/// # Arguments
///
/// - `*mut c_void` - Target `EuvImeView` pointer.
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `Point` - Logical view coordinate in top-left origin space.
pub(crate) fn macos_drag_logical_point(self_view: *mut c_void, sender: *mut c_void) -> Point {
    if self_view.is_null() || sender.is_null() {
        return Point::default();
    }
    let win_pt: CgPoint = objc_send_point0(sender, objc_sel(OBJC_SEL_DRAGGING_LOCATION));
    let view_pt: CgPoint = objc_send_point_from_view(
        self_view,
        objc_sel(OBJC_SEL_CONVERT_POINT_FROM_VIEW),
        win_pt,
        null_mut(),
    );
    let view_h: f64 = macos_view_logical_size_f64(self_view)
        .map(|(_, h): (f64, f64)| h)
        .unwrap_or(0.0);
    Point::new(view_pt.x as f32, ((view_h - view_pt.y).max(0.0)) as f32)
}

/// Appends a `(ns_window_addr, FileDropEvent)` entry into the macOS pending file-drop queue.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` pointer address (`0` when unresolved).
/// - `FileDropEvent` - External file drag-and-drop event payload.
///
/// # Returns
///
/// - `bool` - `true` when the event was queued successfully.
#[must_use]
pub(crate) fn macos_record_pending_file_drop(
    ns_window_addr: usize,
    drop_evt: FileDropEvent,
) -> bool {
    if let Some(mut guard) = safe_rwlock_write(&MACOS_PENDING_FILE_DROPS) {
        guard.push((ns_window_addr, drop_evt));
        return true;
    }
    false
}

/// Queues a macOS `FileDropEvent` for main-loop dispatch and posts an immediate AppKit wakeup event.
///
/// # Arguments
///
/// - `*mut c_void` - Target `EuvImeView` pointer.
/// - `FileDropEvent` - External file drag-and-drop event payload.
fn macos_queue_pending_file_drop(self_view: *mut c_void, drop_evt: FileDropEvent) {
    let ns_window_addr: usize = objc_send_ptr0(self_view, objc_sel(OBJC_SEL_WINDOW)) as usize;
    if macos_record_pending_file_drop(ns_window_addr, drop_evt) {
        macos_post_wakeup_event();
    }
}

/// Drains queued macOS `NSDraggingDestination` events into `out_events` bound to each matching `WindowId`.
///
/// # Arguments
///
/// - `&HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue receiving `WindowEvent::FileDrop` items.
pub(crate) fn macos_drain_pending_file_drops(
    windows: &HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    let drained: Vec<(usize, FileDropEvent)> = {
        let Some(mut guard) = try_safe_rwlock_write(&MACOS_PENDING_FILE_DROPS) else {
            return;
        };
        if guard.is_empty() {
            return;
        }
        take(&mut *guard)
    };
    let fallback_wid: Option<WindowId> = windows.keys().next().copied();
    for (win_addr, drop_evt) in drained.into_iter() {
        let target_wid: Option<WindowId> = windows
            .iter()
            .find_map(|(&wid, rec): (&WindowId, &MacOsWindowRecord)| {
                if win_addr != 0 && rec.get_ns_window() == win_addr {
                    Some(wid)
                } else {
                    None
                }
            })
            .or(fallback_wid);
        if let Some(wid) = target_wid {
            out_events.push(WindowEvent::FileDrop(wid, drop_evt));
        }
    }
}

/// Shared hover handler backing both `draggingEntered:` and `draggingUpdated:` on `EuvImeView`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `usize` - `NS_DRAG_OPERATION_COPY` when local files are present, otherwise `NS_DRAG_OPERATION_NONE`.
fn macos_view_dragging_hover(self_view: *mut c_void, sender: *mut c_void) -> usize {
    let paths: Vec<String> = macos_extract_drag_file_paths(sender);
    if paths.is_empty() {
        return NS_DRAG_OPERATION_NONE;
    }
    let pos: Point = macos_drag_logical_point(self_view, sender);
    macos_queue_pending_file_drop(self_view, FileDropEvent::Hovered(paths, pos));
    NS_DRAG_OPERATION_COPY
}

/// `NSDraggingDestination` callback invoked when an external drag enters `EuvImeView`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`draggingEntered:`).
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `usize` - `NS_DRAG_OPERATION_COPY` when local files are present, otherwise `NS_DRAG_OPERATION_NONE`.
pub(crate) unsafe extern "C" fn macos_view_dragging_entered(
    self_view: *mut c_void,
    _cmd: *mut c_void,
    sender: *mut c_void,
) -> usize {
    macos_view_dragging_hover(self_view, sender)
}

/// `NSDraggingDestination` callback invoked as an external drag moves within `EuvImeView`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`draggingUpdated:`).
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `usize` - `NS_DRAG_OPERATION_COPY` when local files are present, otherwise `NS_DRAG_OPERATION_NONE`.
pub(crate) unsafe extern "C" fn macos_view_dragging_updated(
    self_view: *mut c_void,
    _cmd: *mut c_void,
    sender: *mut c_void,
) -> usize {
    macos_view_dragging_hover(self_view, sender)
}

/// `NSDraggingDestination` callback invoked when an external drag exits `EuvImeView` without dropping.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`draggingExited:`).
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
pub(crate) unsafe extern "C" fn macos_view_dragging_exited(
    self_view: *mut c_void,
    _cmd: *mut c_void,
    _sender: *mut c_void,
) {
    macos_queue_pending_file_drop(self_view, FileDropEvent::Cancelled);
}

/// `NSDraggingDestination` callback confirming `EuvImeView` is ready to receive the dropped payload.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`prepareForDragOperation:`).
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `i8` - `1` (`YES`).
pub(crate) unsafe extern "C" fn macos_view_prepare_for_drag_operation(
    _self_view: *mut c_void,
    _cmd: *mut c_void,
    _sender: *mut c_void,
) -> i8 {
    1
}

/// `NSDraggingDestination` callback invoked when the user releases dragged files over `EuvImeView`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`performDragOperation:`).
/// - `*mut c_void` - `id<NSDraggingInfo>` sender pointer.
///
/// # Returns
///
/// - `i8` - `1` (`YES`) when at least one local file path was extracted, `0` (`NO`) otherwise.
pub(crate) unsafe extern "C" fn macos_view_perform_drag_operation(
    self_view: *mut c_void,
    _cmd: *mut c_void,
    sender: *mut c_void,
) -> i8 {
    let paths: Vec<String> = macos_extract_drag_file_paths(sender);
    if paths.is_empty() {
        return 0;
    }
    let pos: Point = macos_drag_logical_point(self_view, sender);
    macos_queue_pending_file_drop(self_view, FileDropEvent::Dropped(paths, pos));
    1
}

/// `NSDraggingDestination` callback disabling periodic stationary hover polling while the cursor is still.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver pointer.
/// - `*mut c_void` - Objective-C selector (`wantsPeriodicDraggingUpdates`).
///
/// # Returns
///
/// - `i8` - `0` (`NO`).
pub(crate) unsafe extern "C" fn macos_view_wants_periodic_dragging_updates(
    _self_view: *mut c_void,
    _cmd: *mut c_void,
) -> i8 {
    0
}

/// Acquires the shared macOS IME state for reading without treating transient contention as inactive state.
/// IME guards never span await points, so the final blocking fallback cannot wait on a same-thread holder.
///
/// # Returns
///
/// - `RwLockReadGuard<'static, MacOsImeState>` - Acquired IME state read guard.
fn read_macos_ime_state() -> RwLockReadGuard<'static, MacOsImeState> {
    safe_rwlock_read(&MACOS_IME_STATE).unwrap_or_else(|| MACOS_IME_STATE.blocking_read())
}

/// Acquires the shared macOS IME state for writing without dropping transient input transitions.
/// IME guards never span await points, so the final blocking fallback cannot wait on a same-thread holder.
///
/// # Returns
///
/// - `RwLockWriteGuard<'static, MacOsImeState>` - Acquired IME state write guard.
fn write_macos_ime_state() -> RwLockWriteGuard<'static, MacOsImeState> {
    safe_rwlock_write(&MACOS_IME_STATE).unwrap_or_else(|| MACOS_IME_STATE.blocking_write())
}

/// Clears global macOS IME focus state if it references `ns_window` so window teardown never leaves a dangling window pointer.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` handle being closed (`0` is a no-op).
pub(crate) fn macos_clear_ime_for_window(ns_window: usize) {
    if ns_window == 0 {
        return;
    }
    let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
    if guard.active_window_ptr == ns_window {
        guard.active = false;
        guard.active_window_ptr = 0;
        guard.active_view_ptr = 0;
        guard.marked_text.clear();
        guard.context_text.clear();
        guard.selected_utf16_loc = 0;
        guard.selected_utf16_len = 0;
        guard.pending_delete_before = 0;
        guard.pending_events.clear();
        guard.consumed_keydown = false;
    }
}

/// Synchronizes the focused input's committed UTF-8 text and UTF-16 selection range into the shared macOS `NSTextInputClient` state.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` handle.
/// - `&str` - Active focused input text value.
/// - `usize` - Selection start offset in UTF-16 code units.
/// - `usize` - Selection length in UTF-16 code units.
pub(crate) fn macos_sync_ime_context(
    ns_window: usize,
    text: &str,
    sel_utf16_start: usize,
    sel_utf16_len: usize,
) {
    if ns_window == 0 {
        return;
    }
    let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
    if guard.active_window_ptr != ns_window {
        return;
    }
    if guard.context_text.as_str() != text {
        guard.context_text.clear();
        guard.context_text.push_str(text);
    }
    guard.selected_utf16_loc = sel_utf16_start;
    guard.selected_utf16_len = sel_utf16_len;
}

/// Updates the active macOS IME focus state and candidate-window anchor rectangle from `WindowCommand::SetIme`, separating initial activation from coordinate invalidation so active compositions are never reset.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` handle.
/// - `usize` - Raw `EuvImeView*` content view handle.
/// - `bool` - Whether an `euv` text input is currently focused.
/// - `Rect` - Focused input caret rectangle in logical top-left content coordinates.
pub(crate) fn macos_set_ime_state(
    ns_window: usize,
    ns_view: usize,
    enabled: bool,
    cursor_rect: Rect,
) {
    let (had_marked, was_same_focus, rect_changed): (bool, bool, bool) = {
        let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
        let prev_marked: bool = !guard.marked_text.is_empty();
        let same_focus: bool = guard.active
            && guard.active_window_ptr == ns_window
            && guard.active_view_ptr == ns_view;
        let moved: bool = macos_rects_differ(guard.cursor_rect, cursor_rect);
        guard.active = enabled;
        guard.active_window_ptr = ns_window;
        guard.active_view_ptr = if enabled { ns_view } else { 0 };
        guard.cursor_rect = cursor_rect;
        if !enabled {
            guard.marked_text.clear();
            guard.context_text.clear();
            guard.selected_utf16_loc = 0;
            guard.selected_utf16_len = 0;
            guard.pending_delete_before = 0;
        }
        (prev_marked, same_focus, moved)
    };
    if enabled && ns_window != 0 && ns_view != 0 {
        let input_ctx: *mut c_void =
            objc_send_ptr0(ns_view as *mut c_void, objc_sel(OBJC_SEL_INPUT_CONTEXT));
        if !was_same_focus {
            let _: bool = objc_send_bool1(
                ns_window as *mut c_void,
                objc_sel(OBJC_SEL_MAKE_FIRST_RESPONDER),
                ns_view as *mut c_void,
            );
            if !input_ctx.is_null() {
                let _: *mut c_void = objc_send_ptr0(input_ctx, objc_sel(OBJC_SEL_ACTIVATE));
            }
        }
        if !input_ctx.is_null() && (!was_same_focus || rect_changed) {
            let _: *mut c_void =
                objc_send_ptr0(input_ctx, objc_sel(OBJC_SEL_INVALIDATE_CHAR_COORDS));
        }
    } else if !enabled && had_marked && ns_view != 0 {
        let input_ctx: *mut c_void =
            objc_send_ptr0(ns_view as *mut c_void, objc_sel(OBJC_SEL_INPUT_CONTEXT));
        if !input_ctx.is_null() {
            let _: *mut c_void = objc_send_ptr0(input_ctx, objc_sel(OBJC_SEL_DISCARD_MARKED_TEXT));
        }
    }
}

/// Queries an `NSView`'s exact fractional logical bounds size in points (`f64`) on Apple Silicon.
///
/// # Arguments
///
/// - `*mut c_void` - `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(f64, f64)>` - Current fractional logical `(width, height)` in points if measurable.
#[cfg(target_arch = "aarch64")]
pub(crate) fn macos_view_logical_size_f64(ns_view: *mut c_void) -> Option<(f64, f64)> {
    if ns_view.is_null() {
        return None;
    }
    // SAFETY: On arm64 macOS, `objc_msgSend` returns `CGRect` directly in `d0..d3`.
    let rect: CgRect = unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(ns_view, objc_sel(OBJC_SEL_BOUNDS))
    };
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some((rect.size.width, rect.size.height))
    } else {
        None
    }
}

/// Queries an `NSView`'s exact fractional logical bounds size in points (`f64`) on x86_64 macOS.
///
/// # Arguments
///
/// - `*mut c_void` - `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(f64, f64)>` - Current fractional logical `(width, height)` in points if measurable.
#[cfg(target_arch = "x86_64")]
pub(crate) fn macos_view_logical_size_f64(ns_view: *mut c_void) -> Option<(f64, f64)> {
    if ns_view.is_null() {
        return None;
    }
    let mut rect: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, `CGRect` (32 bytes) exceeds the 16-byte register return limit and uses `objc_msgSend_stret`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void) =
            transmute(objc_msgSend_stret as *const ());
        func(&mut rect, ns_view, objc_sel(OBJC_SEL_BOUNDS));
    }
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some((rect.size.width, rect.size.height))
    } else {
        None
    }
}

/// Fallback fractional logical size query for unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(f64, f64)>` - Always `None`.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
pub(crate) fn macos_view_logical_size_f64(_ns_view: *mut c_void) -> Option<(f64, f64)> {
    None
}

/// Queries an `NSView`'s logical bounds size on Apple Silicon.
///
/// # Arguments
///
/// - `*mut c_void` - `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(u32, u32)>` - Current logical `(width, height)` in points if measurable.
#[cfg(target_arch = "aarch64")]
pub(crate) fn macos_view_logical_size(ns_view: *mut c_void) -> Option<(u32, u32)> {
    if ns_view.is_null() {
        return None;
    }
    // SAFETY: On arm64 macOS, `objc_msgSend` returns `CGRect` directly in `d0..d3`.
    let rect: CgRect = unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(ns_view, objc_sel(OBJC_SEL_BOUNDS))
    };
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some((
            rect.size.width.round() as u32,
            rect.size.height.round() as u32,
        ))
    } else {
        None
    }
}

/// Queries an `NSView`'s logical bounds size on x86_64 macOS via `objc_msgSend_stret`.
///
/// # Arguments
///
/// - `*mut c_void` - `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(u32, u32)>` - Current logical `(width, height)` in points if measurable.
#[cfg(target_arch = "x86_64")]
pub(crate) fn macos_view_logical_size(ns_view: *mut c_void) -> Option<(u32, u32)> {
    if ns_view.is_null() {
        return None;
    }
    let mut rect: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, `CGRect` (32 bytes) exceeds the 16-byte register return limit and uses `objc_msgSend_stret`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void) =
            transmute(objc_msgSend_stret as *const ());
        func(&mut rect, ns_view, objc_sel(OBJC_SEL_BOUNDS));
    }
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some((
            rect.size.width.round() as u32,
            rect.size.height.round() as u32,
        ))
    } else {
        None
    }
}

/// Fallback logical size query for unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused `NSView*` pointer.
///
/// # Returns
///
/// - `Option<(u32, u32)>` - Always `None` on unsupported architectures.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
pub(crate) fn macos_view_logical_size(_ns_view: *mut c_void) -> Option<(u32, u32)> {
    None
}

/// Translates a macOS virtual key code and optional character into a cross-platform `KeyCode`.
///
/// # Arguments
///
/// - `u16` - AppKit virtual key code.
/// - `&str` - UTF-8 characters reported by `NSEvent.characters`.
///
/// # Returns
///
/// - `KeyCode` - Normalized `euv` key code.
pub(crate) fn macos_map_key_code(raw_code: u16, chars: &str) -> KeyCode {
    match raw_code {
        36 | 76 => KeyCode::Enter,
        51 => KeyCode::Backspace,
        117 => KeyCode::Delete,
        53 => KeyCode::Escape,
        48 => KeyCode::Tab,
        49 => KeyCode::Space,
        123 => KeyCode::ArrowLeft,
        124 => KeyCode::ArrowRight,
        125 => KeyCode::ArrowDown,
        126 => KeyCode::ArrowUp,
        115 => KeyCode::Home,
        119 => KeyCode::End,
        116 => KeyCode::PageUp,
        121 => KeyCode::PageDown,
        0 => KeyCode::Character('a'),
        11 => KeyCode::Character('b'),
        8 => KeyCode::Character('c'),
        2 => KeyCode::Character('d'),
        14 => KeyCode::Character('e'),
        3 => KeyCode::Character('f'),
        5 => KeyCode::Character('g'),
        4 => KeyCode::Character('h'),
        34 => KeyCode::Character('i'),
        38 => KeyCode::Character('j'),
        40 => KeyCode::Character('k'),
        37 => KeyCode::Character('l'),
        46 => KeyCode::Character('m'),
        45 => KeyCode::Character('n'),
        31 => KeyCode::Character('o'),
        35 => KeyCode::Character('p'),
        12 => KeyCode::Character('q'),
        15 => KeyCode::Character('r'),
        1 => KeyCode::Character('s'),
        17 => KeyCode::Character('t'),
        32 => KeyCode::Character('u'),
        9 => KeyCode::Character('v'),
        13 => KeyCode::Character('w'),
        7 => KeyCode::Character('x'),
        16 => KeyCode::Character('y'),
        6 => KeyCode::Character('z'),
        _ => chars
            .chars()
            .next()
            .map(KeyCode::Character)
            .unwrap_or(KeyCode::Unknown),
    }
}

/// Decodes AppKit modifier flags into cross-platform `Modifiers`.
///
/// # Arguments
///
/// - `usize` - Raw `NSEventModifierFlags` bitmask.
///
/// # Returns
///
/// - `Modifiers` - Normalized modifier state.
pub(crate) fn macos_map_modifiers(flags: usize) -> Modifiers {
    Modifiers::new(
        (flags & NS_MOD_SHIFT) != 0,
        (flags & NS_MOD_CTRL) != 0,
        (flags & NS_MOD_ALT) != 0,
        (flags & NS_MOD_CMD) != 0,
    )
}

/// Returns whether top-left logical content coordinates `(pos_x, pos_y)` lie strictly inside `[0, logical_width) x [0, logical_height)`.
///
/// # Arguments
///
/// - `f32` - Logical X coordinate in content view space.
/// - `f32` - Logical Y coordinate in top-left content view space.
/// - `f32` - Content view logical width in points.
/// - `f32` - Content view logical height in points.
///
/// # Returns
///
/// - `bool` - `true` only when all values are finite, bounds are non-empty, and `(pos_x, pos_y)` lies inside the content view.
#[must_use]
pub(crate) fn macos_point_inside_content_bounds(
    pos_x: f32,
    pos_y: f32,
    logical_width: f32,
    logical_height: f32,
) -> bool {
    pos_x.is_finite()
        && pos_y.is_finite()
        && logical_width.is_finite()
        && logical_height.is_finite()
        && logical_width > 0.0
        && logical_height > 0.0
        && pos_x >= 0.0
        && pos_y >= 0.0
        && pos_x < logical_width
        && pos_y < logical_height
}

/// Returns whether `target_window_number` is a valid positive macOS window number matching the frontmost window number at the cursor point.
///
/// # Arguments
///
/// - `isize` - Window number returned by `-[NSWindow windowNumber]`.
/// - `isize` - Frontmost window number returned by `+[NSWindow windowNumberAtPoint:belowWindowWithWindowNumber:0]`.
///
/// # Returns
///
/// - `bool` - `true` only when `target_window_number > 0` and no other window occludes it at the probed screen point.
#[must_use]
pub(crate) fn macos_window_number_is_unoccluded(
    target_window_number: isize,
    topmost_window_number: isize,
) -> bool {
    target_window_number > 0 && topmost_window_number == target_window_number
}

/// Validates that an AppKit pointer event belongs to `target_window_ptr`, lands inside content bounds, and is not occluded by another macOS window.
///
/// # Arguments
///
/// - `usize` - Raw `NSEvent.window` pointer (`0` for unassociated screen-space events).
/// - `usize` - Raw target `NSWindow*` pointer.
/// - `isize` - Target `NSWindow.windowNumber`.
/// - `isize` - Frontmost `NSWindow` number at the event's screen point.
/// - `Point` - Converted logical coordinates in top-left content view space.
/// - `Size` - Content view logical dimensions in points.
///
/// # Returns
///
/// - `bool` - `true` only when the event targets this exact unoccluded window within its content bounds.
#[must_use]
pub(crate) fn macos_pointer_event_targets_unoccluded_window(
    event_window_ptr: usize,
    target_window_ptr: usize,
    target_window_number: isize,
    topmost_window_number: isize,
    ui_point: Point,
    logical_size: Size,
) -> bool {
    event_window_ptr != 0
        && event_window_ptr == target_window_ptr
        && macos_window_number_is_unoccluded(target_window_number, topmost_window_number)
        && macos_point_inside_content_bounds(
            ui_point.get_x(),
            ui_point.get_y(),
            logical_size.get_width(),
            logical_size.get_height(),
        )
}

/// Queries AppKit whether `ns_window` is the frontmost unoccluded window at window-space coordinate `win_pt`.
///
/// # Arguments
///
/// - `*mut c_void` - Native `NSWindow*` pointer.
/// - `CgPoint` - Point in `ns_window` base coordinates (as returned by `NSEvent.locationInWindow`).
///
/// # Returns
///
/// - `bool` - `true` only when `ns_window` owns the topmost WindowServer hit at `win_pt`.
pub(crate) fn macos_window_is_unoccluded_at_window_point(
    ns_window: *mut c_void,
    win_pt: CgPoint,
) -> bool {
    if ns_window.is_null() {
        return false;
    }
    let target_num: isize = objc_send_isize0(ns_window, objc_sel(OBJC_SEL_WINDOW_NUMBER));
    if target_num <= 0 {
        return false;
    }
    let screen_pt: CgPoint = objc_send_point_point1(
        ns_window,
        objc_sel(OBJC_SEL_CONVERT_POINT_TO_SCREEN),
        win_pt,
    );
    let win_cls: *mut c_void = objc_class(OBJC_CLS_NS_WINDOW);
    let top_num: isize = objc_send_window_number_at_point(
        win_cls,
        objc_sel(OBJC_SEL_WINDOW_NUMBER_AT_POINT),
        screen_pt,
        0,
    );
    macos_window_number_is_unoccluded(target_num, top_num)
}

/// Queries AppKit whether the live desktop cursor currently lies inside `ns_view`'s unoccluded content bounds.
///
/// # Arguments
///
/// - `*mut c_void` - Native `NSWindow*` pointer.
/// - `*mut c_void` - Native `NSView*` content view pointer.
/// - `f32` - Content view logical width in points.
/// - `f32` - Content view logical height in points.
///
/// # Returns
///
/// - `bool` - `true` when the global mouse cursor is currently inside `ns_view` and not occluded by another window.
pub(crate) fn macos_live_cursor_inside_unoccluded_window(
    ns_window: *mut c_void,
    ns_view: *mut c_void,
    logical_width: f32,
    logical_height: f32,
) -> bool {
    if ns_window.is_null() || ns_view.is_null() {
        return false;
    }
    let target_num: isize = objc_send_isize0(ns_window, objc_sel(OBJC_SEL_WINDOW_NUMBER));
    if target_num <= 0 {
        return false;
    }
    let ev_cls: *mut c_void = objc_class(OBJC_CLS_NS_EVENT);
    let screen_pt: CgPoint = objc_send_point0(ev_cls, objc_sel(OBJC_SEL_MOUSE_LOCATION));
    let win_cls: *mut c_void = objc_class(OBJC_CLS_NS_WINDOW);
    let top_num: isize = objc_send_window_number_at_point(
        win_cls,
        objc_sel(OBJC_SEL_WINDOW_NUMBER_AT_POINT),
        screen_pt,
        0,
    );
    if !macos_window_number_is_unoccluded(target_num, top_num) {
        return false;
    }
    let win_pt: CgPoint = objc_send_point_point1(
        ns_window,
        objc_sel(OBJC_SEL_CONVERT_POINT_FROM_SCREEN),
        screen_pt,
    );
    let view_pt: CgPoint = objc_send_point_from_view(
        ns_view,
        objc_sel(OBJC_SEL_CONVERT_POINT_FROM_VIEW),
        win_pt,
        null_mut(),
    );
    let ui_x: f32 = view_pt.x as f32;
    let ui_y: f32 = logical_height - (view_pt.y as f32);
    macos_point_inside_content_bounds(ui_x, ui_y, logical_width, logical_height)
}

/// Appends a deduplicated `WindowEvent::PointerLeave(wid)` onto `out_events`.
///
/// # Arguments
///
/// - `WindowId` - Window identifier whose pointer exited.
/// - `&mut Vec<WindowEvent>` - Output event queue.
fn macos_emit_pointer_leave_if_needed(wid: WindowId, out_events: &mut Vec<WindowEvent>) {
    if out_events.last() != Some(&WindowEvent::PointerLeave(wid)) {
        out_events.push(WindowEvent::PointerLeave(wid));
    }
}

/// Clears `pointer_inside` and emits `WindowEvent::PointerLeave` for every window except `keep_wid` that previously tracked the cursor inside.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `Option<WindowId>` - Optional window identifier to skip clearing.
/// - `&mut Vec<WindowEvent>` - Output event queue.
fn macos_clear_other_windows_pointer_inside(
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    keep_wid: Option<WindowId>,
    out_events: &mut Vec<WindowEvent>,
) {
    for (wid, rec) in windows.iter_mut() {
        if keep_wid != Some(*wid) && rec.get_pointer_inside() {
            rec.set_pointer_inside(false);
            macos_emit_pointer_leave_if_needed(*wid, out_events);
        }
    }
}

/// Installs an `NSTrackingArea` on `ns_view` so AppKit posts `NSEventTypeMouseExited` whenever the cursor leaves the visible content rect.
///
/// # Arguments
///
/// - `*mut c_void` - Native `NSView*` content view pointer.
pub(crate) fn macos_install_tracking_area(ns_view: *mut c_void) {
    if ns_view.is_null() {
        return;
    }
    let ta_cls: *mut c_void = objc_class(OBJC_CLS_NS_TRACKING_AREA);
    if ta_cls.is_null() {
        return;
    }
    let allocated: *mut c_void = objc_send_ptr0(ta_cls, objc_sel(OBJC_SEL_ALLOC));
    if allocated.is_null() {
        return;
    }
    let options: usize = NS_TRACKING_MOUSE_ENTERED_AND_EXITED
        | NS_TRACKING_CURSOR_UPDATE
        | NS_TRACKING_ACTIVE_ALWAYS
        | NS_TRACKING_IN_VISIBLE_RECT;
    // SAFETY: Invokes `-[NSTrackingArea initWithRect:options:owner:userInfo:]` with exact 64-bit Apple ABI.
    let tracking_area: *mut c_void = unsafe {
        let init_fn: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            CgRect,
            usize,
            *mut c_void,
            *mut c_void,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        init_fn(
            allocated,
            objc_sel(OBJC_SEL_INIT_TRACKING_AREA),
            CgRect::default(),
            options,
            ns_view,
            null_mut(),
        )
    };
    if !tracking_area.is_null() {
        objc_send_void_ptr1(ns_view, objc_sel(OBJC_SEL_ADD_TRACKING_AREA), tracking_area);
        let _: *mut c_void = objc_send_ptr0(tracking_area, objc_sel(OBJC_SEL_RELEASE));
    }
}

/// Translates a single dequeued AppKit `NSEvent*` into `out_events` without invoking `-[NSApplication sendEvent:]`.
///
/// # Arguments
///
/// - `*mut c_void` - Dequeued `NSEvent*` pointer.
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue.
///
/// # Returns
///
/// - `bool` - `true` when AppKit should still receive `-[NSApplication sendEvent:]` for window chrome, focus, or resize tracking.
pub(crate) fn macos_translate_single_event(
    event: *mut c_void,
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) -> bool {
    let type_sel: *mut c_void = objc_sel(OBJC_SEL_TYPE);
    let win_sel: *mut c_void = objc_sel(OBJC_SEL_WINDOW);
    let loc_sel: *mut c_void = objc_sel(OBJC_SEL_LOCATION_IN_WINDOW);
    let mod_sel: *mut c_void = objc_sel(OBJC_SEL_MODIFIER_FLAGS);
    let key_sel: *mut c_void = objc_sel(OBJC_SEL_KEY_CODE);
    let chars_sel: *mut c_void = objc_sel(OBJC_SEL_CHARACTERS);
    let utf8_sel: *mut c_void = objc_sel(OBJC_SEL_UTF8_STRING);
    let scroll_x_sel: *mut c_void = objc_sel(OBJC_SEL_SCROLLING_DELTA_X);
    let scroll_y_sel: *mut c_void = objc_sel(OBJC_SEL_SCROLLING_DELTA_Y);
    let delta_x_sel: *mut c_void = objc_sel(OBJC_SEL_DELTA_X);
    let delta_y_sel: *mut c_void = objc_sel(OBJC_SEL_DELTA_Y);
    let precise_scroll_sel: *mut c_void = objc_sel(OBJC_SEL_HAS_PRECISE_SCROLL);
    let ev_type: usize = objc_send_usize0(event, type_sel);
    if ev_type == NS_EVENT_APPLICATION_DEFINED {
        return false;
    }
    let ev_win: usize = objc_send_ptr0(event, win_sel) as usize;
    let mods: Modifiers = macos_map_modifiers(objc_send_usize0(event, mod_sel));
    let is_keyboard_event: bool = ev_type == NS_EVENT_KEY_DOWN
        || ev_type == NS_EVENT_KEY_UP
        || ev_type == NS_EVENT_FLAGS_CHANGED;
    let is_mouse_motion: bool =
        ev_type == NS_EVENT_MOUSE_MOVED || ev_type == NS_EVENT_LEFT_MOUSE_DRAGGED;
    let matched: Option<(WindowId, usize, f32, f32, usize, bool)> = windows
        .iter()
        .find(|(_, rec): &(&WindowId, &MacOsWindowRecord)| {
            (ev_win != 0 && rec.get_ns_window() == ev_win)
                || (is_keyboard_event && ev_win == 0)
                || (is_mouse_motion && rec.get_pointer_locked())
        })
        .map(|(id, rec): (&WindowId, &MacOsWindowRecord)| {
            (
                *id,
                rec.get_ns_window(),
                rec.get_state().get_logical_width(),
                rec.get_state().get_logical_height(),
                rec.get_ns_view(),
                rec.get_pointer_locked(),
            )
        });
    let mut forward_to_appkit: bool = true;
    if matched.is_none() && matches!(ev_type, NS_EVENT_MOUSE_MOVED | NS_EVENT_MOUSE_EXITED) {
        macos_clear_other_windows_pointer_inside(windows, None, out_events);
    }
    if let Some((wid, ns_window, logical_w, logical_h, view_ptr, pointer_locked)) = matched {
        let loc: CgPoint = objc_send_point0(event, loc_sel);
        let view_pt: CgPoint = if view_ptr != 0 && ev_win != 0 {
            objc_send_point_from_view(
                view_ptr as *mut c_void,
                objc_sel(OBJC_SEL_CONVERT_POINT_FROM_VIEW),
                loc,
                null_mut(),
            )
        } else {
            loc
        };
        let ui_x: f32 = view_pt.x as f32;
        let ui_y: f32 = logical_h - (view_pt.y as f32);
        let inside_content: bool =
            macos_point_inside_content_bounds(ui_x, ui_y, logical_w, logical_h);
        match ev_type {
            NS_EVENT_LEFT_MOUSE_DOWN => {
                let win_ptr: *mut c_void = ns_window as *mut c_void;
                let is_key_targeted: bool = ev_win == ns_window
                    && !win_ptr.is_null()
                    && objc_send_bool0(win_ptr, objc_sel(OBJC_SEL_IS_KEY_WINDOW));
                let unoccluded: bool = inside_content
                    && (is_key_targeted
                        || macos_window_is_unoccluded_at_window_point(win_ptr, loc));
                if unoccluded {
                    if let Some(rec) = windows.get_mut(&wid) {
                        rec.set_pointer_inside(true);
                    }
                    let has_marked: bool = !read_macos_ime_state().marked_text.is_empty();
                    if has_marked && view_ptr != 0 {
                        let input_ctx: *mut c_void = objc_send_ptr0(
                            view_ptr as *mut c_void,
                            objc_sel(OBJC_SEL_INPUT_CONTEXT),
                        );
                        if !input_ctx.is_null() {
                            let _: bool =
                                objc_send_bool1(input_ctx, objc_sel(OBJC_SEL_HANDLE_EVENT), event);
                        }
                        let (del_before, drained): (usize, Vec<ImeEvent>) = {
                            let mut guard: RwLockWriteGuard<'static, MacOsImeState> =
                                write_macos_ime_state();
                            (
                                take(&mut guard.pending_delete_before),
                                take(&mut guard.pending_events),
                            )
                        };
                        macos_push_drained_ime_events(wid, del_before, drained, out_events);
                    }
                    out_events.push(WindowEvent::PointerDown(
                        wid,
                        PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            Point::new(ui_x, ui_y),
                            PointerButton::Primary,
                            1.0,
                            mods,
                        ),
                    ));
                }
            }
            NS_EVENT_LEFT_MOUSE_UP => {
                out_events.push(WindowEvent::PointerUp(
                    wid,
                    PointerEvent::new(
                        1,
                        PointerDevice::Mouse,
                        Point::new(ui_x, ui_y),
                        PointerButton::Primary,
                        0.0,
                        mods,
                    ),
                ));
                let unoccluded: bool = inside_content
                    && macos_window_is_unoccluded_at_window_point(ns_window as *mut c_void, loc);
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.set_pointer_inside(unoccluded);
                }
                if !unoccluded {
                    macos_emit_pointer_leave_if_needed(wid, out_events);
                }
            }
            NS_EVENT_RIGHT_MOUSE_DOWN => {
                let unoccluded: bool = inside_content
                    && macos_window_is_unoccluded_at_window_point(ns_window as *mut c_void, loc);
                if unoccluded {
                    if let Some(rec) = windows.get_mut(&wid) {
                        rec.set_pointer_inside(true);
                    }
                    out_events.push(WindowEvent::PointerDown(
                        wid,
                        PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            Point::new(ui_x, ui_y),
                            PointerButton::Secondary,
                            1.0,
                            mods,
                        ),
                    ));
                }
            }
            NS_EVENT_RIGHT_MOUSE_UP => {
                let unoccluded: bool = inside_content
                    && macos_window_is_unoccluded_at_window_point(ns_window as *mut c_void, loc);
                if unoccluded {
                    out_events.push(WindowEvent::PointerUp(
                        wid,
                        PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            Point::new(ui_x, ui_y),
                            PointerButton::Secondary,
                            0.0,
                            mods,
                        ),
                    ));
                }
            }
            NS_EVENT_MOUSE_MOVED => {
                macos_clear_other_windows_pointer_inside(windows, Some(wid), out_events);
                let unoccluded: bool = pointer_locked
                    || (inside_content
                        && macos_window_is_unoccluded_at_window_point(
                            ns_window as *mut c_void,
                            loc,
                        ));
                if unoccluded {
                    if let Some(rec) = windows.get_mut(&wid) {
                        rec.set_pointer_inside(true);
                    }
                    let raw_dx: f32 = if objc_responds_to(event, delta_x_sel) {
                        objc_send_f64_0(event, delta_x_sel) as f32
                    } else {
                        0.0
                    };
                    let raw_dy: f32 = if objc_responds_to(event, delta_y_sel) {
                        objc_send_f64_0(event, delta_y_sel) as f32
                    } else {
                        0.0
                    };
                    let raw_delta: Option<Point> = if raw_dx.is_finite()
                        && raw_dy.is_finite()
                        && (pointer_locked || raw_dx != 0.0 || raw_dy != 0.0)
                    {
                        Some(Point::new(raw_dx, raw_dy))
                    } else {
                        None
                    };
                    let mut next_ptr: PointerEvent = PointerEvent::new(
                        1,
                        PointerDevice::Mouse,
                        Point::new(ui_x, ui_y),
                        PointerButton::Primary,
                        0.0,
                        mods,
                    );
                    next_ptr.set_raw_delta(raw_delta);
                    if let Some(WindowEvent::PointerMove(prev_wid, prev_ptr)) =
                        out_events.last_mut()
                        && *prev_wid == wid
                    {
                        let combined_raw: Option<Point> =
                            match (prev_ptr.get_raw_delta(), next_ptr.get_raw_delta()) {
                                (Some(a), Some(b)) => {
                                    Some(Point::new(a.get_x() + b.get_x(), a.get_y() + b.get_y()))
                                }
                                (Some(a), None) => Some(a),
                                (None, Some(b)) => Some(b),
                                (None, None) => None,
                            };
                        *prev_ptr = next_ptr;
                        prev_ptr.set_raw_delta(combined_raw);
                    } else {
                        out_events.push(WindowEvent::PointerMove(wid, next_ptr));
                    }
                } else if let Some(rec) = windows.get_mut(&wid)
                    && rec.get_pointer_inside()
                {
                    rec.set_pointer_inside(false);
                    macos_emit_pointer_leave_if_needed(wid, out_events);
                }
            }
            NS_EVENT_MOUSE_EXITED => {
                if !pointer_locked {
                    if let Some(rec) = windows.get_mut(&wid) {
                        rec.set_pointer_inside(false);
                    }
                    macos_emit_pointer_leave_if_needed(wid, out_events);
                }
            }
            NS_EVENT_LEFT_MOUSE_DRAGGED => {
                let unoccluded: bool = pointer_locked
                    || (inside_content
                        && macos_window_is_unoccluded_at_window_point(
                            ns_window as *mut c_void,
                            loc,
                        ));
                if let Some(rec) = windows.get_mut(&wid) {
                    rec.set_pointer_inside(unoccluded);
                }
                let raw_dx: f32 = if objc_responds_to(event, delta_x_sel) {
                    objc_send_f64_0(event, delta_x_sel) as f32
                } else {
                    0.0
                };
                let raw_dy: f32 = if objc_responds_to(event, delta_y_sel) {
                    objc_send_f64_0(event, delta_y_sel) as f32
                } else {
                    0.0
                };
                let raw_delta: Option<Point> = if raw_dx.is_finite()
                    && raw_dy.is_finite()
                    && (pointer_locked || raw_dx != 0.0 || raw_dy != 0.0)
                {
                    Some(Point::new(raw_dx, raw_dy))
                } else {
                    None
                };
                let mut next_ptr: PointerEvent = PointerEvent::new(
                    1,
                    PointerDevice::Mouse,
                    Point::new(ui_x, ui_y),
                    PointerButton::Primary,
                    1.0,
                    mods,
                );
                next_ptr.set_raw_delta(raw_delta);
                if let Some(WindowEvent::PointerMove(prev_wid, prev_ptr)) = out_events.last_mut()
                    && *prev_wid == wid
                {
                    let combined_raw: Option<Point> =
                        match (prev_ptr.get_raw_delta(), next_ptr.get_raw_delta()) {
                            (Some(a), Some(b)) => {
                                Some(Point::new(a.get_x() + b.get_x(), a.get_y() + b.get_y()))
                            }
                            (Some(a), None) => Some(a),
                            (None, Some(b)) => Some(b),
                            (None, None) => None,
                        };
                    *prev_ptr = next_ptr;
                    prev_ptr.set_raw_delta(combined_raw);
                } else {
                    out_events.push(WindowEvent::PointerMove(wid, next_ptr));
                }
            }
            NS_EVENT_SCROLL_WHEEL => {
                let unoccluded: bool = inside_content
                    && macos_window_is_unoccluded_at_window_point(ns_window as *mut c_void, loc);
                if unoccluded {
                    let is_precise: bool = objc_send_bool0(event, precise_scroll_sel);
                    let scroll_raw_x: f32 = -(objc_send_f64_0(event, scroll_x_sel) as f32);
                    let scroll_raw_y: f32 = -(objc_send_f64_0(event, scroll_y_sel) as f32);
                    let (raw_dx, raw_dy): (f32, f32) = if is_precise {
                        (scroll_raw_x, scroll_raw_y)
                    } else {
                        let discrete_mult: f32 = 9.0;
                        let discrete_cap: f32 = 72.0;
                        (
                            (scroll_raw_x * discrete_mult).clamp(-discrete_cap, discrete_cap),
                            (scroll_raw_y * discrete_mult).clamp(-discrete_cap, discrete_cap),
                        )
                    };
                    let (dx, dy): (f32, f32) =
                        if mods.get_shift() && raw_dx.abs() <= 0.01 && raw_dy.abs() > 0.01 {
                            (raw_dy, 0.0)
                        } else {
                            (raw_dx, raw_dy)
                        };
                    if dx.abs() > 1.0e-5 || dy.abs() > 1.0e-5 {
                        if let Some(WindowEvent::Scroll(prev_wid, prev_delta)) =
                            out_events.last_mut()
                            && *prev_wid == wid
                        {
                            *prev_delta =
                                Point::new(prev_delta.get_x() + dx, prev_delta.get_y() + dy);
                        } else {
                            out_events.push(WindowEvent::Scroll(wid, Point::new(dx, dy)));
                        }
                    }
                }
            }
            NS_EVENT_KEY_DOWN => {
                let raw_key: u16 = objc_send_u16_0(event, key_sel);
                let chars_ns: *mut c_void = objc_send_ptr0(event, chars_sel);
                let utf8_ptr: *const c_char = objc_send_ptr0(chars_ns, utf8_sel).cast::<c_char>();
                let text: String = if utf8_ptr.is_null() {
                    String::new()
                } else {
                    // SAFETY: `UTF8String` returns a valid null-terminated UTF-8 string when non-null.
                    unsafe { CStr::from_ptr(utf8_ptr).to_str().unwrap_or("").to_string() }
                };
                let key_text: String = if mods.get_meta() || mods.get_ctrl() {
                    let unmod_ns: *mut c_void =
                        objc_send_ptr0(event, objc_sel(OBJC_SEL_CHARS_IGNORING_MODS));
                    let unmod_ptr: *const c_char =
                        objc_send_ptr0(unmod_ns, utf8_sel).cast::<c_char>();
                    if unmod_ptr.is_null() {
                        text.clone()
                    } else {
                        // SAFETY: `UTF8String` returns a valid null-terminated UTF-8 string when non-null.
                        unsafe { CStr::from_ptr(unmod_ptr).to_str().unwrap_or("").to_string() }
                    }
                } else {
                    text.clone()
                };
                let key_code: KeyCode = macos_map_key_code(raw_key, &key_text);
                let is_input_source_shortcut: bool =
                    key_code == KeyCode::Space && (mods.get_ctrl() || mods.get_meta());
                if is_input_source_shortcut {
                    forward_to_appkit = true;
                } else if !mods.get_meta() && !mods.get_ctrl() {
                    let ime_active: bool = read_macos_ime_state().active;
                    if ime_active && view_ptr != 0 {
                        let had_marked_before: bool = {
                            let mut guard: RwLockWriteGuard<'static, MacOsImeState> =
                                write_macos_ime_state();
                            guard.consumed_keydown = false;
                            !guard.marked_text.is_empty()
                        };
                        let arr_cls: *mut c_void = objc_class(OBJC_CLS_NS_ARRAY);
                        let event_arr: *mut c_void =
                            objc_send_ptr1(arr_cls, objc_sel(OBJC_SEL_ARRAY_WITH_OBJECT), event);
                        if !event_arr.is_null() {
                            let _: *mut c_void = objc_send_ptr1(
                                view_ptr as *mut c_void,
                                objc_sel(OBJC_SEL_INTERPRET_KEY_EVENTS),
                                event_arr,
                            );
                        }
                        let (del_before, ime_events, has_marked_now, consumed): (
                            usize,
                            Vec<ImeEvent>,
                            bool,
                            bool,
                        ) = {
                            let mut guard: RwLockWriteGuard<'static, MacOsImeState> =
                                write_macos_ime_state();
                            let del_cnt: usize = take(&mut guard.pending_delete_before);
                            let drained: Vec<ImeEvent> = take(&mut guard.pending_events);
                            (
                                del_cnt,
                                drained,
                                !guard.marked_text.is_empty(),
                                guard.consumed_keydown,
                            )
                        };
                        macos_push_drained_ime_events(wid, del_before, ime_events, out_events);
                        if !had_marked_before && !has_marked_now && !consumed {
                            out_events.push(WindowEvent::KeyDown(
                                wid,
                                KeyEvent::new(key_code, mods, false),
                            ));
                        }
                        forward_to_appkit = false;
                    } else {
                        out_events.push(WindowEvent::KeyDown(
                            wid,
                            KeyEvent::new(key_code, mods, false),
                        ));
                        let printable: String = text
                            .chars()
                            .filter(|char_value: &char| {
                                !char_value.is_control()
                                    && !('\u{F700}'..='\u{F8FF}').contains(char_value)
                            })
                            .collect();
                        if !printable.is_empty() {
                            out_events.push(WindowEvent::TextInput(wid, printable));
                        } else if key_code == KeyCode::Space && !mods.get_alt() {
                            out_events.push(WindowEvent::TextInput(wid, " ".to_string()));
                        }
                        forward_to_appkit = false;
                    }
                } else if mods.get_meta()
                    && !mods.get_ctrl()
                    && !mods.get_alt()
                    && matches!(key_code, KeyCode::Character('q' | 'Q'))
                {
                    let mut open_ids: Vec<WindowId> = windows.keys().copied().collect();
                    open_ids.sort_by_key(|id: &WindowId| id.get_value());
                    for open_id in open_ids.into_iter() {
                        out_events.push(WindowEvent::CloseRequested(open_id));
                    }
                    forward_to_appkit = false;
                } else if mods.get_meta()
                    && !mods.get_ctrl()
                    && !mods.get_alt()
                    && matches!(key_code, KeyCode::Character('w' | 'W'))
                {
                    out_events.push(WindowEvent::CloseRequested(wid));
                    forward_to_appkit = false;
                } else {
                    out_events.push(WindowEvent::KeyDown(
                        wid,
                        KeyEvent::new(key_code, mods, false),
                    ));
                    if matches!(
                        key_code,
                        KeyCode::ArrowLeft
                            | KeyCode::ArrowRight
                            | KeyCode::ArrowUp
                            | KeyCode::ArrowDown
                            | KeyCode::Home
                            | KeyCode::End
                            | KeyCode::Backspace
                            | KeyCode::Delete
                            | KeyCode::Character(
                                'c' | 'C'
                                    | 'a'
                                    | 'A'
                                    | 'v'
                                    | 'V'
                                    | 'x'
                                    | 'X'
                                    | 'k'
                                    | 'K'
                                    | 'z'
                                    | 'Z'
                                    | 'y'
                                    | 'Y'
                            )
                    ) {
                        forward_to_appkit = false;
                    }
                }
            }
            NS_EVENT_KEY_UP => {
                let raw_key: u16 = objc_send_u16_0(event, key_sel);
                let chars_ns: *mut c_void =
                    objc_send_ptr0(event, objc_sel(OBJC_SEL_CHARS_IGNORING_MODS));
                let utf8_ptr: *const c_char = objc_send_ptr0(chars_ns, utf8_sel).cast::<c_char>();
                let text: String = if utf8_ptr.is_null() {
                    String::new()
                } else {
                    // SAFETY: `UTF8String` returns a valid null-terminated C string when non-null.
                    unsafe { CStr::from_ptr(utf8_ptr).to_str().unwrap_or("").to_string() }
                };
                let key_code: KeyCode = macos_map_key_code(raw_key, &text);
                out_events.push(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(key_code, mods, false),
                ));
                if !mods.get_meta() && !mods.get_ctrl() {
                    forward_to_appkit = false;
                }
            }
            NS_EVENT_FLAGS_CHANGED => {
                if view_ptr != 0 {
                    let input_ctx: *mut c_void =
                        objc_send_ptr0(view_ptr as *mut c_void, objc_sel(OBJC_SEL_INPUT_CONTEXT));
                    if !input_ctx.is_null() {
                        let _: bool =
                            objc_send_bool1(input_ctx, objc_sel(OBJC_SEL_HANDLE_EVENT), event);
                    }
                }
                out_events.push(WindowEvent::KeyUp(
                    wid,
                    KeyEvent::new(KeyCode::Unknown, mods, false),
                ));
            }
            _ => {}
        }
    }
    forward_to_appkit
}

/// Drains asynchronous macOS `NSTextInputClient` events (such as Emoji & Symbols Character Viewer, Touch Bar, or Dictation commits) into `out_events`.
///
/// # Arguments
///
/// - `&HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue receiving drained `WindowEvent::Ime` items.
pub(crate) fn macos_drain_pending_ime_events(
    windows: &HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    let (active_win_ptr, del_before, drained): (usize, usize, Vec<ImeEvent>) = {
        let mut guard: RwLockWriteGuard<'static, MacOsImeState> = write_macos_ime_state();
        if guard.pending_events.is_empty() && guard.pending_delete_before == 0 {
            return;
        }
        (
            guard.active_window_ptr,
            take(&mut guard.pending_delete_before),
            take(&mut guard.pending_events),
        )
    };
    let target_wid_opt: Option<WindowId> = windows
        .iter()
        .find_map(|(&wid, rec): (&WindowId, &MacOsWindowRecord)| {
            if active_win_ptr != 0 && rec.get_ns_window() == active_win_ptr {
                Some(wid)
            } else {
                None
            }
        })
        .or_else(|| windows.keys().next().copied());
    if let Some(target_wid) = target_wid_opt {
        macos_push_drained_ime_events(target_wid, del_before, drained, out_events);
    }
}

/// Translates and forwards a single dequeued AppKit `NSEvent*` into `out_events` and AppKit's responder chain.
///
/// # Arguments
///
/// - `*mut c_void` - Shared `NSApplication*` pointer.
/// - `*mut c_void` - Dequeued `NSEvent*` pointer.
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue.
pub(crate) fn macos_dispatch_single_event(
    app: *mut c_void,
    event: *mut c_void,
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    if macos_translate_single_event(event, windows, out_events) {
        let _: *mut c_void = objc_send_ptr1(app, objc_sel(OBJC_SEL_SEND_EVENT), event);
    }
    macos_drain_pending_ime_events(windows, out_events);
    macos_drain_pending_file_drops(windows, out_events);
}

/// Dequeues AppKit `NSEvent`s without invoking `sendEvent:`, retaining forwarded events as `NativeModalToken::MacOsEvent` for zero-aliasing modal dispatch.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `NativeEventWait` - Non-blocking poll or blocking wait policy.
/// - `&mut Vec<WindowEvent>` - Sink receiving translated cross-platform events.
/// - `&mut Vec<NativeModalToken>` - Sink receiving retained AppKit events awaiting `sendEvent:`.
pub(crate) fn macos_dequeue_native_events(
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    wait: NativeEventWait,
    out_events: &mut Vec<WindowEvent>,
    modal_tokens: &mut Vec<NativeModalToken>,
) {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return;
    }
    let mode_ns: *mut c_void =
        macos_cached_ns_string(&MACOS_DEFAULT_RUNLOOP_MODE_NS, NS_DEFAULT_RUN_LOOP_MODE);
    let next_sel: *mut c_void = objc_sel(OBJC_SEL_NEXT_EVENT);
    let retain_sel: *mut c_void = objc_sel(OBJC_SEL_RETAIN);
    let first_until: *mut c_void = match wait {
        NativeEventWait::Poll => null_mut(),
        NativeEventWait::Infinite if !windows.is_empty() => {
            let date_cls: *mut c_void = objc_class(OBJC_CLS_NS_DATE);
            objc_send_ptr0(date_cls, objc_sel(OBJC_SEL_DISTANT_FUTURE))
        }
        NativeEventWait::Timeout(ms) if !windows.is_empty() => {
            let date_cls: *mut c_void = objc_class(OBJC_CLS_NS_DATE);
            let secs: f64 = f64::from(ms) * 0.001;
            let date_sel: *mut c_void = objc_sel(OBJC_SEL_DATE_WITH_TIME_INTERVAL_SINCE_NOW);
            // SAFETY: Invokes `+[NSDate dateWithTimeIntervalSinceNow:]` with finite `NSTimeInterval`.
            unsafe {
                let date_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) -> *mut c_void =
                    transmute(objc_msgSend as *const ());
                date_fn(date_cls, date_sel, secs)
            }
        }
        _ => null_mut(),
    };
    let mut processed: usize = 0;
    while processed < 64 {
        let until_date: *mut c_void = if processed == 0 {
            first_until
        } else {
            null_mut()
        };
        // SAFETY: Invokes `-[NSApplication nextEventMatchingMask:untilDate:inMode:dequeue:]`.
        let event: *mut c_void = unsafe {
            let next_fn: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                usize,
                *mut c_void,
                *mut c_void,
                i8,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            next_fn(app, next_sel, NS_EVENT_MASK_ANY, until_date, mode_ns, 1)
        };
        if event.is_null() {
            break;
        }
        if macos_translate_single_event(event, windows, out_events) {
            let retained: *mut c_void = objc_send_ptr0(event, retain_sel);
            if !retained.is_null() {
                modal_tokens.push(NativeModalToken::MacOsEvent(retained as usize));
            }
        }
        processed += 1;
    }
    macos_drain_pending_ime_events(windows, out_events);
    macos_drain_pending_file_drops(windows, out_events);
}

/// Forwards retained macOS modal events via `-[NSApplication sendEvent:]` and releases each event outside `&mut PlatformBackend` borrows.
///
/// # Arguments
///
/// - `&[NativeModalToken]` - Retained macOS event tokens produced by `macos_dequeue_native_events`.
pub(crate) fn macos_dispatch_retained_modal_events(tokens: &[NativeModalToken]) {
    if tokens.is_empty() {
        return;
    }
    macos_with_autorelease_pool(|| {
        let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
        let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
        let send_sel: *mut c_void = objc_sel(OBJC_SEL_SEND_EVENT);
        let release_sel: *mut c_void = objc_sel(OBJC_SEL_RELEASE);
        for &token in tokens.iter() {
            match token {
                NativeModalToken::MacOsEvent(ev_addr) if ev_addr != 0 => {
                    let ev_ptr: *mut c_void = ev_addr as *mut c_void;
                    if !app.is_null() {
                        let _: *mut c_void = objc_send_ptr1(app, send_sel, ev_ptr);
                    }
                    let _: *mut c_void = objc_send_ptr0(ev_ptr, release_sel);
                }
                NativeModalToken::MacOsZoom(win_addr) if win_addr != 0 => {
                    let win_ptr: *mut c_void = win_addr as *mut c_void;
                    let _: *mut c_void =
                        objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_ZOOM), null_mut());
                    let _: *mut c_void = objc_send_ptr0(win_ptr, release_sel);
                }
                NativeModalToken::MacOsToggleFullscreen(win_addr) if win_addr != 0 => {
                    let win_ptr: *mut c_void = win_addr as *mut c_void;
                    let _: *mut c_void =
                        objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_TOGGLE_FULLSCREEN), null_mut());
                    let _: *mut c_void = objc_send_ptr0(win_ptr, release_sel);
                }
                _ => {}
            }
        }
        if !app.is_null() {
            let _: *mut c_void = objc_send_ptr0(app, objc_sel(OBJC_SEL_UPDATE_WINDOWS));
        }
    });
}

/// Posts a lightweight synthetic `NSEventTypeApplicationDefined` event so idle `nextEventMatchingMask:` wakes immediately on external window resizes.
pub(crate) fn macos_post_wakeup_event() {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    let ev_cls: *mut c_void = objc_class(OBJC_CLS_NS_EVENT);
    if app.is_null() || ev_cls.is_null() {
        return;
    }
    let other_sel: *mut c_void = objc_sel(OBJC_SEL_OTHER_EVENT);
    // SAFETY: `+[NSEvent otherEventWithType:location:modifierFlags:timestamp:windowNumber:context:subtype:data1:data2:]` matches 64-bit AppKit ABI.
    let wake_ev: *mut c_void = unsafe {
        let ctor: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            CgPoint,
            usize,
            f64,
            isize,
            *mut c_void,
            i16,
            isize,
            isize,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        ctor(
            ev_cls,
            other_sel,
            NS_EVENT_APPLICATION_DEFINED,
            CgPoint { x: 0.0, y: 0.0 },
            0,
            0.0,
            0,
            null_mut(),
            0,
            0,
            0,
        )
    };
    if !wake_ev.is_null() {
        // SAFETY: `-[NSApplication postEvent:atStart:]` takes `(NSEvent*, BOOL)`.
        unsafe {
            let post_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, i8) =
                transmute(objc_msgSend as *const ());
            post_fn(app, objc_sel(OBJC_SEL_POST_EVENT_AT_START), wake_ev, 1);
        }
    }
}

/// Objective-C `NSWindowDelegate` callback invoked when AppKit begins interactive live window border resizing.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - `NSNotification*` whose `object` is the resizing `NSWindow*`.
pub(crate) unsafe extern "C" fn macos_delegate_will_start_live_resize(
    _this: *mut c_void,
    _cmd: *mut c_void,
    notification: *mut c_void,
) {
    if notification.is_null() {
        return;
    }
    let ns_window: *mut c_void = objc_send_ptr0(notification, objc_sel(OBJC_SEL_OBJECT));
    if !ns_window.is_null() {
        let _: bool = notify_native_live_resize(NativeLiveResizeAction::Begin {
            native_window: ns_window as usize,
        });
    }
}

/// Objective-C `NSWindowDelegate` callback invoked synchronously on every pixel step of window resize or DPI backing scale change.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - `NSNotification*` whose `object` is the resized `NSWindow*`.
pub(crate) unsafe extern "C" fn macos_delegate_did_resize(
    _this: *mut c_void,
    _cmd: *mut c_void,
    notification: *mut c_void,
) {
    if notification.is_null() {
        return;
    }
    let ns_window: *mut c_void = objc_send_ptr0(notification, objc_sel(OBJC_SEL_OBJECT));
    if ns_window.is_null() {
        return;
    }
    let ns_view: *mut c_void = objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_CONTENT_VIEW));
    let Some((lw_f64, lh_f64)) = macos_view_logical_size_f64(ns_view) else {
        return;
    };
    let scale: f32 = clamp_viewport_scale(macos_window_backing_scale(ns_window));
    let phys_w: u32 = compute_lossless_physical_dim(lw_f64, scale);
    let phys_h: u32 = compute_lossless_physical_dim(lh_f64, scale);
    let log_w: u32 = lw_f64.round().max(1.0) as u32;
    let log_h: u32 = lh_f64.round().max(1.0) as u32;
    let handled: bool = notify_native_live_resize(NativeLiveResizeAction::Resize {
        native_window: ns_window as usize,
        logical_width: log_w,
        logical_height: log_h,
        physical_width: phys_w,
        physical_height: phys_h,
        scale_factor: scale,
    });
    if !handled {
        macos_post_wakeup_event();
    }
}

/// Objective-C `NSWindowDelegate` callback invoked when AppKit finishes interactive live window border resizing.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - `NSNotification*` whose `object` is the resized `NSWindow*`.
pub(crate) unsafe extern "C" fn macos_delegate_did_end_live_resize(
    _this: *mut c_void,
    _cmd: *mut c_void,
    notification: *mut c_void,
) {
    if notification.is_null() {
        return;
    }
    let ns_window: *mut c_void = objc_send_ptr0(notification, objc_sel(OBJC_SEL_OBJECT));
    if !ns_window.is_null() {
        let handled: bool = notify_native_live_resize(NativeLiveResizeAction::End {
            native_window: ns_window as usize,
        });
        if !handled {
            macos_post_wakeup_event();
        }
    }
}

/// Maps a [`CursorIcon`] to its primary and fallback `NSCursor` class selector names.
///
/// # Arguments
///
/// - `CursorIcon` - Requested EUV cursor icon.
///
/// # Returns
///
/// - `(&'static str, &'static str)` - `(primary_selector, fallback_selector)` null-terminated names.
#[must_use]
pub(crate) const fn macos_cursor_selectors(cursor: CursorIcon) -> (&'static str, &'static str) {
    match cursor {
        CursorIcon::Pointer => (OBJC_SEL_POINTING_HAND_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::Text => (OBJC_SEL_IBEAM_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::Crosshair => (OBJC_SEL_CROSSHAIR_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::Move | CursorIcon::Grab => (OBJC_SEL_OPEN_HAND_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::Grabbing => (OBJC_SEL_CLOSED_HAND_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::NotAllowed => (OBJC_SEL_NOT_ALLOWED_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::EwResize => (OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::NsResize => (OBJC_SEL_RESIZE_UP_DOWN_CURSOR, OBJC_SEL_ARROW_CURSOR),
        CursorIcon::ColResize => (
            OBJC_SEL_COLUMN_RESIZE_CURSOR,
            OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR,
        ),
        CursorIcon::RowResize => (OBJC_SEL_ROW_RESIZE_CURSOR, OBJC_SEL_RESIZE_UP_DOWN_CURSOR),
        CursorIcon::EResize => (
            OBJC_SEL_RESIZE_RIGHT_CURSOR,
            OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR,
        ),
        CursorIcon::WResize => (
            OBJC_SEL_RESIZE_LEFT_CURSOR,
            OBJC_SEL_RESIZE_LEFT_RIGHT_CURSOR,
        ),
        CursorIcon::Default => (OBJC_SEL_ARROW_CURSOR, OBJC_SEL_ARROW_CURSOR),
    }
}

/// Encodes a [`CursorIcon`] into a compact byte stored in `MACOS_ACTIVE_CURSOR_CODE`.
///
/// # Arguments
///
/// - `CursorIcon` - Cursor icon variant to encode.
///
/// # Returns
///
/// - `u8` - Compact discriminant byte.
#[must_use]
pub(crate) const fn macos_encode_cursor(cursor: CursorIcon) -> u8 {
    match cursor {
        CursorIcon::Default => 0,
        CursorIcon::Pointer => 1,
        CursorIcon::Text => 2,
        CursorIcon::Crosshair => 3,
        CursorIcon::Move => 4,
        CursorIcon::NotAllowed => 5,
        CursorIcon::EwResize => 6,
        CursorIcon::NsResize => 7,
        CursorIcon::Grab => 8,
        CursorIcon::Grabbing => 9,
        CursorIcon::ColResize => 10,
        CursorIcon::RowResize => 11,
        CursorIcon::EResize => 12,
        CursorIcon::WResize => 13,
    }
}

/// Decodes a compact byte from `MACOS_ACTIVE_CURSOR_CODE` back into [`CursorIcon`].
///
/// # Arguments
///
/// - `u8` - Stored discriminant byte.
///
/// # Returns
///
/// - `CursorIcon` - Decoded cursor icon variant.
#[must_use]
pub(crate) const fn macos_decode_cursor(code: u8) -> CursorIcon {
    match code {
        1 => CursorIcon::Pointer,
        2 => CursorIcon::Text,
        3 => CursorIcon::Crosshair,
        4 => CursorIcon::Move,
        5 => CursorIcon::NotAllowed,
        6 => CursorIcon::EwResize,
        7 => CursorIcon::NsResize,
        8 => CursorIcon::Grab,
        9 => CursorIcon::Grabbing,
        10 => CursorIcon::ColResize,
        11 => CursorIcon::RowResize,
        12 => CursorIcon::EResize,
        13 => CursorIcon::WResize,
        _ => CursorIcon::Default,
    }
}

/// Applies `cursor` through `NSCursor` with `respondsToSelector:` fallback and null-pointer guard.
///
/// # Arguments
///
/// - `CursorIcon` - Target cursor icon.
pub(crate) fn macos_apply_cursor(cursor: CursorIcon) {
    let cls: *mut c_void = objc_class(OBJC_CLS_NS_CURSOR);
    if cls.is_null() {
        return;
    }
    let (primary_name, fallback_name): (&'static str, &'static str) =
        macos_cursor_selectors(cursor);
    let primary_sel: *mut c_void = objc_sel(primary_name);
    let chosen_sel: *mut c_void =
        if objc_send_bool1(cls, objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR), primary_sel) {
            primary_sel
        } else {
            objc_sel(fallback_name)
        };
    let ns_cursor: *mut c_void = objc_send_ptr0(cls, chosen_sel);
    if !ns_cursor.is_null() {
        let _: *mut c_void = objc_send_ptr0(ns_cursor, objc_sel(OBJC_SEL_SET_CURSOR));
    }
}

/// `NSView` override re-applying the active EUV cursor when AppKit dispatches `cursorUpdate:`.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvImeView` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - AppKit `NSEvent*` (unused).
pub(crate) unsafe extern "C" fn macos_ime_view_cursor_update(
    _this: *mut c_void,
    _cmd: *mut c_void,
    _event: *mut c_void,
) {
    let active: CursorIcon = macos_decode_cursor(MACOS_ACTIVE_CURSOR_CODE.load(Ordering::Acquire));
    macos_apply_cursor(active);
}

/// Inserts `ns_window_addr` into the pending close queue without duplicates.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` pointer address.
///
/// # Returns
///
/// - `bool` - `true` when inserted for the first time, `false` when zero or already queued.
pub(crate) fn macos_record_pending_close_window(ns_window_addr: usize) -> bool {
    if ns_window_addr == 0 {
        return false;
    }
    let guard_opt: Option<RwLockWriteGuard<'static, Vec<usize>>> =
        try_safe_rwlock_write(&MACOS_PENDING_CLOSE_WINDOWS)
            .or_else(|| safe_rwlock_write(&MACOS_PENDING_CLOSE_WINDOWS));
    if let Some(mut guard) = guard_opt
        && !guard.contains(&ns_window_addr)
    {
        guard.push(ns_window_addr);
        return true;
    }
    false
}

/// Queues a raw `NSWindow*` address for `WindowEvent::CloseRequested` delivery and wakes AppKit.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` pointer address.
fn macos_queue_pending_close_window(ns_window_addr: usize) {
    if macos_record_pending_close_window(ns_window_addr) {
        macos_post_wakeup_event();
    }
}

/// Drains all `NSWindow*` addresses queued by `windowShouldClose:` or `windowWillClose:`.
///
/// # Returns
///
/// - `Vec<usize>` - Pending `NSWindow*` addresses awaiting close dispatch.
#[must_use]
pub(crate) fn macos_drain_pending_close_windows() -> Vec<usize> {
    if let Some(mut guard) = try_safe_rwlock_write(&MACOS_PENDING_CLOSE_WINDOWS) {
        return take(&mut *guard);
    }
    Vec::new()
}

/// Objective-C `NSWindowDelegate` callback intercepting the titlebar close button so EUV closes the window cleanly on its main loop.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - Closing `NSWindow*` sender.
///
/// # Returns
///
/// - `i8` - Always `0` (`NO`) so AppKit waits for `WindowCommand::Close` teardown.
pub(crate) unsafe extern "C" fn macos_delegate_window_should_close(
    _this: *mut c_void,
    _cmd: *mut c_void,
    sender: *mut c_void,
) -> i8 {
    macos_queue_pending_close_window(sender as usize);
    0
}

/// Objective-C `NSWindowDelegate` callback invalidating AppKit's cached IME character coordinates whenever the window moves on screen.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - `NSNotification*` whose `object` is the moved `NSWindow*`.
pub(crate) unsafe extern "C" fn macos_delegate_did_move(
    _this: *mut c_void,
    _cmd: *mut c_void,
    notification: *mut c_void,
) {
    if notification.is_null() {
        return;
    }
    let ns_window: *mut c_void = objc_send_ptr0(notification, objc_sel(OBJC_SEL_OBJECT));
    if ns_window.is_null() {
        return;
    }
    let ns_view: *mut c_void = objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_CONTENT_VIEW));
    if ns_view.is_null() {
        return;
    }
    let input_ctx: *mut c_void = objc_send_ptr0(ns_view, objc_sel(OBJC_SEL_INPUT_CONTEXT));
    if !input_ctx.is_null() {
        let _: *mut c_void = objc_send_ptr0(input_ctx, objc_sel(OBJC_SEL_INVALIDATE_CHAR_COORDS));
    }
}

/// Objective-C `NSWindowDelegate` callback recording `NSWindowWillCloseNotification` before teardown completes.
///
/// # Arguments
///
/// - `*mut c_void` - `EuvWindowDelegate` receiver.
/// - `*mut c_void` - Objective-C selector.
/// - `*mut c_void` - `NSNotification*` whose `object` is the closing `NSWindow*`.
pub(crate) unsafe extern "C" fn macos_delegate_window_will_close(
    _this: *mut c_void,
    _cmd: *mut c_void,
    notification: *mut c_void,
) {
    if notification.is_null() {
        return;
    }
    let ns_window: *mut c_void = objc_send_ptr0(notification, objc_sel(OBJC_SEL_OBJECT));
    macos_queue_pending_close_window(ns_window as usize);
}

/// Registers (once) and allocates a retained `EuvWindowDelegate` instance handling macOS live resize and DPI notifications.
///
/// # Returns
///
/// - `*mut c_void` - Retained `EuvWindowDelegate*` instance, or null on failure.
pub(crate) fn macos_create_window_delegate() -> *mut c_void {
    let cls_addr: usize = *MACOS_WINDOW_DELEGATE_CLASS.get_or_init(|| {
        let existing: *mut c_void = objc_class(OBJC_CLS_EUV_WINDOW_DELEGATE);
        if !existing.is_null() {
            return existing as usize;
        }
        let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_OBJECT);
        if super_cls.is_null() {
            return 0;
        }
        // SAFETY: Registers `EuvWindowDelegate : NSObject` once with standard AppKit notification method signatures.
        unsafe {
            let cls: *mut c_void = objc_allocateClassPair(
                super_cls,
                OBJC_CLS_EUV_WINDOW_DELEGATE.as_ptr().cast::<c_char>(),
                0,
            );
            if cls.is_null() {
                return 0;
            }
            let enc: *const c_char = OBJC_ENC_VOID_ID_SEL_ID.as_ptr().cast::<c_char>();
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_WILL_START_LIVE_RESIZE),
                macos_delegate_will_start_live_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_RESIZE),
                macos_delegate_did_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_END_LIVE_RESIZE),
                macos_delegate_did_end_live_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_CHANGE_BACKING),
                macos_delegate_did_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_SHOULD_CLOSE),
                macos_delegate_window_should_close as *const c_void,
                OBJC_ENC_BOOL_ID_SEL_ID.as_ptr().cast::<c_char>(),
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_WILL_CLOSE),
                macos_delegate_window_will_close as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_MOVE),
                macos_delegate_did_move as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_WILL_ENTER_FULLSCREEN),
                macos_delegate_will_start_live_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_ENTER_FULLSCREEN),
                macos_delegate_did_end_live_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_WILL_EXIT_FULLSCREEN),
                macos_delegate_will_start_live_resize as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_WINDOW_DID_EXIT_FULLSCREEN),
                macos_delegate_did_end_live_resize as *const c_void,
                enc,
            );
            objc_registerClassPair(cls);
            cls as usize
        }
    });
    if cls_addr == 0 {
        return null_mut();
    }
    let allocated: *mut c_void = objc_send_ptr0(cls_addr as *mut c_void, objc_sel(OBJC_SEL_ALLOC));
    if allocated.is_null() {
        return null_mut();
    }
    objc_send_ptr0(allocated, objc_sel(OBJC_SEL_INIT))
}

/// Pumps pending AppKit `NSEvent`s non-blockingly and translates mouse, scroll, and keyboard input into `WindowEvent`s.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue.
pub(crate) fn macos_pump_events(
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return;
    }
    let mode_ns: *mut c_void =
        macos_cached_ns_string(&MACOS_DEFAULT_RUNLOOP_MODE_NS, NS_DEFAULT_RUN_LOOP_MODE);
    let next_sel: *mut c_void = objc_sel(OBJC_SEL_NEXT_EVENT);
    let mut processed: usize = 0;
    while processed < 64 {
        // SAFETY: Invokes `-[NSApplication nextEventMatchingMask:untilDate:inMode:dequeue:]` non-blockingly (`untilDate:nil`).
        let event: *mut c_void = unsafe {
            let next_fn: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                usize,
                *mut c_void,
                *mut c_void,
                i8,
            ) -> *mut c_void = transmute(objc_msgSend as *const ());
            next_fn(app, next_sel, NS_EVENT_MASK_ANY, null_mut(), mode_ns, 1)
        };
        if event.is_null() {
            break;
        }
        macos_dispatch_single_event(app, event, windows, out_events);
        processed += 1;
    }
    macos_drain_pending_ime_events(windows, out_events);
    macos_drain_pending_file_drops(windows, out_events);
    let _: *mut c_void = objc_send_ptr0(app, objc_sel(OBJC_SEL_UPDATE_WINDOWS));
}

/// Blocks inside AppKit's kernel run loop (`[NSDate distantFuture]`) with zero CPU usage until an OS event wakes the app.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue receiving the waking event.
pub(crate) fn macos_wait_next_event(
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    macos_wait_next_event_timeout(windows, out_events, None);
}

/// Blocks inside `-[NSApplication nextEventMatchingMask:untilDate:inMode:dequeue:]` until an OS event arrives or `timeout_ms` elapses.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, MacOsWindowRecord>` - Open native macOS windows.
/// - `&mut Vec<WindowEvent>` - Output event queue receiving the waking event.
/// - `Option<u32>` - Optional wait timeout in milliseconds (`None` blocks until `distantFuture`).
pub(crate) fn macos_wait_next_event_timeout(
    windows: &mut HashMap<WindowId, MacOsWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
    timeout_ms: Option<u32>,
) {
    if windows.is_empty() {
        return;
    }
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return;
    }
    let date_cls: *mut c_void = objc_class(OBJC_CLS_NS_DATE);
    let until_date: *mut c_void = match timeout_ms {
        Some(ms) => {
            let secs: f64 = f64::from(ms) * 0.001;
            let date_sel: *mut c_void = objc_sel(OBJC_SEL_DATE_WITH_TIME_INTERVAL_SINCE_NOW);
            // SAFETY: Invokes `+[NSDate dateWithTimeIntervalSinceNow:]` with finite `NSTimeInterval` (`f64`).
            unsafe {
                let date_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, f64) -> *mut c_void =
                    transmute(objc_msgSend as *const ());
                date_fn(date_cls, date_sel, secs)
            }
        }
        None => objc_send_ptr0(date_cls, objc_sel(OBJC_SEL_DISTANT_FUTURE)),
    };
    let mode_ns: *mut c_void =
        macos_cached_ns_string(&MACOS_DEFAULT_RUNLOOP_MODE_NS, NS_DEFAULT_RUN_LOOP_MODE);
    let next_sel: *mut c_void = objc_sel(OBJC_SEL_NEXT_EVENT);
    // SAFETY: Invokes `-[NSApplication nextEventMatchingMask:untilDate:inMode:dequeue:]` blocking up to `until_date`.
    let event: *mut c_void = unsafe {
        let next_fn: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            *mut c_void,
            *mut c_void,
            i8,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        next_fn(app, next_sel, NS_EVENT_MASK_ANY, until_date, mode_ns, 1)
    };
    if !event.is_null() {
        macos_dispatch_single_event(app, event, windows, out_events);
    }
    macos_drain_pending_ime_events(windows, out_events);
    macos_drain_pending_file_drops(windows, out_events);
    let _: *mut c_void = objc_send_ptr0(app, objc_sel(OBJC_SEL_UPDATE_WINDOWS));
}

/// Allocates an `NSString*` from a Rust `&str`.
///
/// # Arguments
///
/// - `&str` - UTF-8 string slice.
///
/// # Returns
///
/// - `*mut c_void` - Autoreleased `NSString*` pointer, or null on failure.
pub(crate) fn macos_ns_string(text: &str) -> *mut c_void {
    let Ok(cstr) = CString::new(text) else {
        return null_mut();
    };
    let cls: *mut c_void = objc_class(OBJC_CLS_NS_STRING);
    let sel: *mut c_void = objc_sel(OBJC_SEL_STRING_WITH_UTF8);
    objc_send_ptr1(cls, sel, cstr.as_ptr().cast_mut().cast::<c_void>())
}

/// Writes `text` directly to the macOS general `NSPasteboard` as UTF-8 plain text.
///
/// # Arguments
///
/// - `&str` - UTF-8 string to place on the system pasteboard.
///
/// # Returns
///
/// - `bool` - `true` when `NSPasteboard.setString:forType:` succeeded.
pub(crate) fn macos_write_pasteboard(text: &str) -> bool {
    let pb_cls: *mut c_void = objc_class(OBJC_CLS_NS_PASTEBOARD);
    let pb: *mut c_void = objc_send_ptr0(pb_cls, objc_sel(OBJC_SEL_GENERAL_PASTEBOARD));
    if pb.is_null() {
        return false;
    }
    let value_ns: *mut c_void = macos_ns_string(text);
    let type_ns: *mut c_void = macos_ns_string(MACOS_PASTEBOARD_TYPE_UTF8);
    if value_ns.is_null() || type_ns.is_null() {
        return false;
    }
    let _: isize = objc_send_isize0(pb, objc_sel(OBJC_SEL_CLEAR_CONTENTS));
    objc_send_bool2(
        pb,
        objc_sel(OBJC_SEL_SET_STRING_FOR_TYPE),
        value_ns,
        type_ns,
    )
}

/// Queries the live backing scale factor for a specific `NSWindow` (or main screen fallback).
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
///
/// # Returns
///
/// - `f32` - Active Retina backing scale factor (`1.0`, `2.0`, etc.).
#[must_use]
pub(crate) fn macos_window_backing_scale(ns_window: *mut c_void) -> f32 {
    if !ns_window.is_null() {
        let scale: f64 = objc_send_f64_0(ns_window, objc_sel(OBJC_SEL_BACKING_SCALE));
        if scale > 0.0 {
            return scale as f32;
        }
    }
    macos_backing_scale_factor()
}

/// Returns the raw `NSScreen*` pointer currently hosting `ns_window` (`0` when unattached).
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
///
/// # Returns
///
/// - `usize` - Raw `NSScreen*` address or `0`.
#[must_use]
pub(crate) fn macos_window_screen_ptr(ns_window: *mut c_void) -> usize {
    if ns_window.is_null() {
        return 0;
    }
    objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_SCREEN)) as usize
}

/// Reveals a macOS `NSWindow` and activates the application after Frame 1 has been presented.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` pointer.
pub(crate) fn macos_reveal_native_window(ns_window: usize) {
    if ns_window == 0 {
        return;
    }
    let win_ptr: *mut c_void = ns_window as *mut c_void;
    let _: *mut c_void = objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_MAKE_KEY_FRONT), null_mut());
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if !app.is_null() {
        objc_send_void_bool(app, objc_sel(OBJC_SEL_ACTIVATE_IGNORING), true);
    }
}

/// Checks whether an Objective-C object responds to `sel` before invoking version-gated macOS APIs.
///
/// # Arguments
///
/// - `*mut c_void` - Target Objective-C object pointer.
/// - `*mut c_void` - Selector pointer returned by `objc_sel`.
///
/// # Returns
///
/// - `bool` - `true` when `receiver` is non-null and responds to `sel`.
#[must_use]
pub(crate) fn objc_responds_to(receiver: *mut c_void, sel: *mut c_void) -> bool {
    if receiver.is_null() || sel.is_null() {
        return false;
    }
    objc_send_bool1(receiver, objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR), sel)
}

/// Queries the native hardware refresh rate of a specific `NSWindow`'s screen (or main screen fallback).
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer (may be null to query the main screen).
///
/// # Returns
///
/// - `f32` - Active display refresh rate in Hertz (`60.0` fallback).
#[must_use]
pub(crate) fn macos_window_refresh_rate_hz(ns_window: *mut c_void) -> f32 {
    if !ns_window.is_null() {
        let win_screen: *mut c_void = objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_SCREEN));
        let max_fps_sel: *mut c_void = objc_sel(OBJC_SEL_MAX_FPS);
        if objc_responds_to(win_screen, max_fps_sel) {
            let hz: isize = objc_send_isize0(win_screen, max_fps_sel);
            if hz >= 24 {
                return (hz as f32).max(MIN_REFRESH_RATE_HZ);
            }
        }
    }
    macos_display_refresh_rate_hz()
}

/// Queries the macOS main display maximum refresh rate via `NSScreen.mainScreen.maximumFramesPerSecond` when supported (macOS 12.0+).
///
/// # Returns
///
/// - `f32` - Native display refresh rate in Hertz (e.g. `120.0`, `144.0`, `180.0`, or `60.0` fallback).
#[must_use]
pub(crate) fn macos_display_refresh_rate_hz() -> f32 {
    let screen_cls: *mut c_void = objc_class(OBJC_CLS_NS_SCREEN);
    let screen: *mut c_void = objc_send_ptr0(screen_cls, objc_sel(OBJC_SEL_MAIN_SCREEN));
    let max_fps_sel: *mut c_void = objc_sel(OBJC_SEL_MAX_FPS);
    if !objc_responds_to(screen, max_fps_sel) {
        return FALLBACK_REFRESH_RATE_HZ;
    }
    let hz: isize = objc_send_isize0(screen, max_fps_sel);
    if hz >= 24 {
        (hz as f32).max(MIN_REFRESH_RATE_HZ)
    } else {
        FALLBACK_REFRESH_RATE_HZ
    }
}

/// Queries the macOS main display backing scale factor via `NSScreen.mainScreen.backingScaleFactor`.
///
/// # Returns
///
/// - `f32` - Retina display scale factor (`1.0`, `2.0`, etc.).
#[must_use]
pub(crate) fn macos_backing_scale_factor() -> f32 {
    let screen_cls: *mut c_void = objc_class(OBJC_CLS_NS_SCREEN);
    let screen: *mut c_void = objc_send_ptr0(screen_cls, objc_sel(OBJC_SEL_MAIN_SCREEN));
    if screen.is_null() {
        return 1.0;
    }
    let scale: f64 = objc_send_f64_0(screen, objc_sel(OBJC_SEL_BACKING_SCALE));
    if scale > 0.0 { scale as f32 } else { 1.0 }
}

/// Marks the macOS system appearance state dirty and wakes any idle AppKit event loop immediately.
pub(crate) fn macos_notify_system_theme_changed() {
    MACOS_SYSTEM_THEME_DIRTY.store(true, Ordering::Release);
    macos_post_wakeup_event();
}

/// CoreFoundation distributed notification callback invoked when macOS Light/Dark appearance switches live.
///
/// # Arguments
///
/// - `*mut c_void` - Notification center pointer (unused).
/// - `*mut c_void` - Observer token pointer (unused).
/// - `*const c_void` - Notification name pointer (unused).
/// - `*const c_void` - Sender object pointer (unused).
/// - `*const c_void` - Optional user-info dictionary pointer (unused).
unsafe extern "C" fn macos_theme_changed_callback(
    _center: *mut c_void,
    _observer: *mut c_void,
    _name: *const c_void,
    _object: *const c_void,
    _user_info: *const c_void,
) {
    macos_notify_system_theme_changed();
}

/// Registers a one-time distributed CoreFoundation observer for `AppleInterfaceThemeChangedNotification` waking idle AppKit windows immediately.
pub(crate) fn macos_install_theme_observer() {
    if MACOS_THEME_OBSERVER_INSTALLED
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return;
    }
    let notif_name: *const c_void =
        macos_ns_string(MACOS_APPLE_INTERFACE_THEME_CHANGED_NOTIF).cast_const();
    unsafe {
        let center: *mut c_void = CFNotificationCenterGetDistributedCenter();
        if !notif_name.is_null() && !center.is_null() {
            let null_ptr: *const c_void = null_mut::<c_void>().cast_const();
            CFNotificationCenterAddObserver(
                center,
                null_ptr,
                macos_theme_changed_callback as *const c_void,
                notif_name,
                null_ptr,
                CF_NOTIFICATION_SUSPENSION_BEHAVIOR_DELIVER_IMMEDIATELY,
            );
        }
    }
}

/// Reads a live string preference from the global macOS `CFPreferences` domain (`kCFPreferencesAnyApplication`).
///
/// # Arguments
///
/// - `&str` - Preference key name (for example `"AppleInterfaceStyle"`).
///
/// # Returns
///
/// - `Option<String>` - Decoded UTF-8 preference string when present and typed as `CFString`.
#[must_use]
pub(crate) fn macos_cf_string_preference(key: &str) -> Option<String> {
    let key_cf: *const c_void = macos_ns_string(key).cast_const();
    if key_cf.is_null() {
        return None;
    }
    unsafe {
        let domain: *const c_void = kCFPreferencesAnyApplication;
        let _: u8 = CFPreferencesAppSynchronize(domain);
        let val_cf: *const c_void = CFPreferencesCopyAppValue(key_cf, domain);
        if val_cf.is_null() {
            return None;
        }
        let result: Option<String> = if CFGetTypeID(val_cf) == CFStringGetTypeID() {
            let utf8_ptr: *const c_char =
                objc_send_ptr0(val_cf as *mut c_void, objc_sel(OBJC_SEL_UTF8_STRING))
                    .cast::<c_char>();
            if utf8_ptr.is_null() {
                None
            } else {
                CStr::from_ptr(utf8_ptr).to_str().ok().map(str::to_string)
            }
        } else {
            None
        };
        CFRelease(val_cf);
        result
    }
}

/// Queries live macOS accessibility preferences (`NSWorkspace.sharedWorkspace` reduce motion, increase contrast, and VoiceOver).
///
/// # Returns
///
/// - `A11yPreferences` - Active macOS accessibility preferences snapshot.
#[must_use]
pub(crate) fn macos_query_a11y_preferences() -> A11yPreferences {
    let ws_cls: *mut c_void = objc_class(OBJC_CLS_NS_WORKSPACE);
    if ws_cls.is_null() {
        return A11yPreferences::default();
    }
    let ws: *mut c_void = objc_send_ptr0(ws_cls, objc_sel(OBJC_SEL_SHARED_WORKSPACE));
    if ws.is_null() {
        return A11yPreferences::default();
    }
    let reduce_sel: *mut c_void = objc_sel(OBJC_SEL_REDUCE_MOTION);
    let contrast_sel: *mut c_void = objc_sel(OBJC_SEL_INCREASE_CONTRAST);
    let vo_sel: *mut c_void = objc_sel(OBJC_SEL_VOICEOVER_ENABLED);
    let reduce_motion: bool = objc_responds_to(ws, reduce_sel) && objc_send_bool0(ws, reduce_sel);
    let high_contrast: bool =
        objc_responds_to(ws, contrast_sel) && objc_send_bool0(ws, contrast_sel);
    let voiceover: bool = objc_responds_to(ws, vo_sel) && objc_send_bool0(ws, vo_sel);
    A11yPreferences::new(
        reduce_motion,
        high_contrast,
        voiceover,
        A11Y_FONT_SCALE_DEFAULT,
    )
    .sanitized()
}

/// Detects the current macOS system appearance (`Light` or `Dark`) via live global `CFPreferences` with `NSApplication.effectiveAppearance` fallback.
///
/// # Returns
///
/// - `ThemeMode` - Detected macOS appearance mode.
#[must_use]
pub(crate) fn macos_system_theme() -> ThemeMode {
    if let Some(cf_style) = macos_cf_string_preference(MACOS_APPLE_INTERFACE_STYLE_KEY) {
        return parse_macos_appearance_name(None, Some(cf_style.as_str()));
    }
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    let eff_sel: *mut c_void = objc_sel(OBJC_SEL_EFFECTIVE_APPEARANCE);
    if !objc_responds_to(app, eff_sel) {
        return ThemeMode::Light;
    }
    let appearance: *mut c_void = objc_send_ptr0(app, eff_sel);
    let name_ns: *mut c_void = objc_send_ptr0(appearance, objc_sel(OBJC_SEL_NAME));
    let utf8_ptr: *const c_char =
        objc_send_ptr0(name_ns, objc_sel(OBJC_SEL_UTF8_STRING)).cast::<c_char>();
    let appearance_name: Option<String> = if utf8_ptr.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(utf8_ptr).to_str().ok().map(str::to_string) }
    };
    parse_macos_appearance_name(appearance_name.as_deref(), None)
}

/// Applies anti-stretch top-left gravity, display sync mode, and initial transaction state onto a `CAMetalLayer*`.
///
/// # Arguments
///
/// - `*mut c_void` - Target `CAMetalLayer*` pointer.
/// - `PresentMode` - Requested initial swapchain presentation mode.
pub(crate) fn macos_configure_metal_layer_defaults(
    metal_layer: *mut c_void,
    present_mode: PresentMode,
) {
    if metal_layer.is_null() {
        return;
    }
    let sync_sel: *mut c_void = objc_sel(OBJC_SEL_SET_DISPLAY_SYNC_ENABLED);
    if objc_responds_to(metal_layer, sync_sel) {
        objc_send_void_bool(
            metal_layer,
            sync_sel,
            metal_preferred_display_sync_enabled_for_mode(present_mode),
        );
    }
    let gravity_ns: *mut c_void =
        macos_cached_ns_string(&MACOS_CA_GRAVITY_TOP_LEFT_NS, CA_GRAVITY_TOP_LEFT);
    if !gravity_ns.is_null() {
        let _: *mut c_void = objc_send_ptr1(
            metal_layer,
            objc_sel(OBJC_SEL_SET_CONTENTS_GRAVITY),
            gravity_ns,
        );
    }
    let tx_sel: *mut c_void = objc_sel(OBJC_SEL_SET_PRESENTS_WITH_TRANSACTION);
    if objc_responds_to(metal_layer, tx_sel) {
        objc_send_void_bool(metal_layer, tx_sel, false);
    }
    let cs_sel: *mut c_void = objc_sel(OBJC_SEL_SET_COLORSPACE);
    let srgb_space: usize = macos_create_device_rgb_space();
    if srgb_space != 0 {
        if objc_responds_to(metal_layer, cs_sel) {
            let _: *mut c_void = objc_send_ptr1(metal_layer, cs_sel, srgb_space as *mut c_void);
        }
        macos_release_color_space(srgb_space);
    }
}

/// Applies `color` to `NSWindow.backgroundColor` and `CAMetalLayer.backgroundColor`, marking both opaque when `alpha == 255`.
///
/// # Arguments
///
/// - `usize` - Raw `NSWindow*` pointer address (`0` skips window update).
/// - `usize` - Raw `CAMetalLayer*` pointer address (`0` skips layer update).
/// - `Color` - Effective sRGB background color.
pub(crate) fn macos_apply_window_background_color(
    ns_window: usize,
    metal_layer: usize,
    color: Color,
) {
    if ns_window == 0 && metal_layer == 0 {
        return;
    }
    let color_cls: *mut c_void = objc_class(OBJC_CLS_NS_COLOR);
    if color_cls.is_null() {
        return;
    }
    let red_val: f64 = f64::from(color.get_red()) / 255.0;
    let green_val: f64 = f64::from(color.get_green()) / 255.0;
    let blue_val: f64 = f64::from(color.get_blue()) / 255.0;
    let alpha_val: f64 = f64::from(color.get_alpha()) / 255.0;
    let is_opaque: bool = color.get_alpha() == 255;
    // SAFETY: `+[NSColor colorWithSRGBRed:green:blue:alpha:]` takes four `CGFloat` (`f64`) args on 64-bit macOS.
    let bg_color: *mut c_void = unsafe {
        let func: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            f64,
            f64,
            f64,
            f64,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        func(
            color_cls,
            objc_sel(OBJC_SEL_COLOR_WITH_SRGB),
            red_val,
            green_val,
            blue_val,
            alpha_val,
        )
    };
    if bg_color.is_null() {
        return;
    }
    if ns_window != 0 {
        let win_ptr: *mut c_void = ns_window as *mut c_void;
        let _: *mut c_void =
            objc_send_ptr1(win_ptr, objc_sel(OBJC_SEL_SET_BACKGROUND_COLOR), bg_color);
        objc_send_void_bool(win_ptr, objc_sel(OBJC_SEL_SET_OPAQUE), is_opaque);
    }
    if metal_layer != 0 {
        let layer_ptr: *mut c_void = metal_layer as *mut c_void;
        let cg_color: *mut c_void = objc_send_ptr0(bg_color, objc_sel(OBJC_SEL_CG_COLOR));
        if !cg_color.is_null() {
            let _: *mut c_void =
                objc_send_ptr1(layer_ptr, objc_sel(OBJC_SEL_SET_BACKGROUND_COLOR), cg_color);
        }
        objc_send_void_bool(layer_ptr, objc_sel(OBJC_SEL_SET_OPAQUE), is_opaque);
    }
}

/// Objective-C callback returning `YES` (`1`) so borderless `EuvNativeWindow` instances always retain key and main window eligibility.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C `EuvNativeWindow` receiver.
/// - `*mut c_void` - Objective-C selector (`canBecomeKeyWindow` or `canBecomeMainWindow`).
///
/// # Returns
///
/// - `i8` - Always `1` (`YES`).
unsafe extern "C" fn macos_native_window_yes(_self: *mut c_void, _cmd: *mut c_void) -> i8 {
    1
}

/// Registers (once per process) and returns the custom `EuvNativeWindow` Objective-C `Class` subclassing `NSWindow` with `canBecomeKeyWindow` and `canBecomeMainWindow` returning `YES`.
///
/// # Returns
///
/// - `*mut c_void` - Registered `EuvNativeWindow` `Class` pointer, falling back to `NSWindow` if dynamic class registration fails.
pub(crate) fn macos_native_window_class() -> *mut c_void {
    let addr: usize = *MACOS_NATIVE_WINDOW_CLASS.get_or_init(|| {
        let existing: *mut c_void = objc_class(OBJC_CLS_EUV_NATIVE_WINDOW);
        if !existing.is_null() {
            return existing as usize;
        }
        let super_cls: *mut c_void = objc_class(OBJC_CLS_NS_WINDOW);
        if super_cls.is_null() {
            return 0;
        }
        // SAFETY: Registers `EuvNativeWindow : NSWindow` once per process with exact `BOOL (id, SEL)` method signatures.
        unsafe {
            let cls: *mut c_void = objc_allocateClassPair(
                super_cls,
                OBJC_CLS_EUV_NATIVE_WINDOW.as_ptr().cast::<c_char>(),
                0,
            );
            if cls.is_null() {
                return super_cls as usize;
            }
            let enc: *const c_char = OBJC_ENC_BOOL_ID_SEL.as_ptr().cast::<c_char>();
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_CAN_BECOME_KEY_WINDOW),
                macos_native_window_yes as *const c_void,
                enc,
            );
            let _: i8 = class_addMethod(
                cls,
                objc_sel(OBJC_SEL_CAN_BECOME_MAIN_WINDOW),
                macos_native_window_yes as *const c_void,
                enc,
            );
            objc_registerClassPair(cls);
            cls as usize
        }
    });
    addr as *mut c_void
}

/// Creates a native `NSWindow` with an attached `CAMetalLayer` directly via AppKit + QuartzCore FFI.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window configuration.
/// - `PresentMode` - Initial swapchain presentation pacing mode.
///
/// # Returns
///
/// - `Result<(usize, usize, usize, usize), PlatformError>` - Tuple `(ns_window, ns_view, metal_layer, ns_delegate)`.
pub(crate) fn macos_create_native_window(
    config: &WindowConfig,
    present_mode: PresentMode,
) -> Result<(usize, usize, usize, usize), PlatformError> {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if !app.is_null() {
        objc_send_void_isize(app, objc_sel(OBJC_SEL_SET_ACTIVATION_POLICY), 0);
        let _: *mut c_void = objc_send_ptr0(app, objc_sel(OBJC_SEL_FINISH_LAUNCHING));
    }
    let win_cls: *mut c_void = macos_native_window_class();
    if win_cls.is_null() {
        return Err(PlatformError::InitializationFailed(
            ERR_MACOS_APPKIT_MISSING.to_string(),
        ));
    }
    let allocated: *mut c_void = objc_send_ptr0(win_cls, objc_sel(OBJC_SEL_ALLOC));
    let mut style_mask: usize = if config.get_decorations() {
        let base_mask: usize = NS_WINDOW_STYLE_TITLED | NS_WINDOW_STYLE_CLOSABLE;
        let chrome_mask: usize = base_mask | NS_WINDOW_STYLE_MINIATURIZABLE;
        chrome_mask | NS_WINDOW_STYLE_FULL_SIZE_CONTENT
    } else {
        NS_WINDOW_STYLE_BORDERLESS
    };
    if config.get_resizable() {
        style_mask |= NS_WINDOW_STYLE_RESIZABLE;
    }
    let (pos_x, pos_y): (f64, f64) = config
        .position_value()
        .map(|(coord_x, coord_y): (i32, i32)| (coord_x as f64, coord_y as f64))
        .unwrap_or((120.0, 120.0));
    let rect: CgRect = CgRect {
        origin: CgPoint { x: pos_x, y: pos_y },
        size: CgSize {
            width: config.get_width() as f64,
            height: config.get_height() as f64,
        },
    };
    // SAFETY: Invokes `-[NSWindow initWithContentRect:styleMask:backing:defer:]` with exact ABI signature.
    let ns_window: *mut c_void = unsafe {
        let init_fn: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            CgRect,
            usize,
            usize,
            i8,
        ) -> *mut c_void = transmute(objc_msgSend as *const ());
        init_fn(
            allocated,
            objc_sel(OBJC_SEL_INIT_WINDOW),
            rect,
            style_mask,
            NS_BACKING_STORE_BUFFERED,
            0,
        )
    };
    if ns_window.is_null() {
        return Err(PlatformError::InitializationFailed(
            ERR_MACOS_APPKIT_MISSING.to_string(),
        ));
    }
    objc_send_void_bool(
        ns_window,
        objc_sel(OBJC_SEL_SET_RELEASED_WHEN_CLOSED),
        false,
    );
    let title_ns: *mut c_void = macos_ns_string(config.get_title());
    if !title_ns.is_null() {
        let _: *mut c_void = objc_send_ptr1(ns_window, objc_sel(OBJC_SEL_SET_TITLE), title_ns);
    }
    let is_dark: bool = match config.preferred_theme_value() {
        Some(ThemeMode::Dark) => true,
        Some(ThemeMode::Light) => false,
        None => macos_system_theme() == ThemeMode::Dark,
    };
    let init_bg_color: Color = if is_dark {
        Color::rgba(9, 9, 11, 255)
    } else {
        Color::rgba(250, 250, 250, 255)
    };
    macos_apply_window_background_color(ns_window as usize, 0, init_bg_color);
    if config.get_decorations() {
        objc_send_void_bool(ns_window, objc_sel(OBJC_SEL_SET_TITLEBAR_TRANSPARENT), true);
        objc_send_void_isize(ns_window, objc_sel(OBJC_SEL_SET_TITLE_VISIBILITY), 1);
    }
    if let Some((min_w, min_h)) = config.min_size_value() {
        objc_send_void_size(
            ns_window,
            objc_sel(OBJC_SEL_SET_CONTENT_MIN_SIZE),
            CgSize {
                width: min_w.max(1) as f64,
                height: min_h.max(1) as f64,
            },
        );
    }
    let ime_cls: *mut c_void = macos_ime_view_class();
    let ns_view: *mut c_void = if !ime_cls.is_null() {
        let raw_view: *mut c_void = objc_send_ptr0(ime_cls, objc_sel(OBJC_SEL_ALLOC));
        let init_frame: CgRect = CgRect {
            origin: CgPoint { x: 0.0, y: 0.0 },
            size: CgSize {
                width: config.get_width().max(1) as f64,
                height: config.get_height().max(1) as f64,
            },
        };
        // SAFETY: `-[NSView initWithFrame:]` takes one `NSRect` (`CgRect`) and returns initialized `id`.
        let initialized: *mut c_void = unsafe {
            let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                transmute(objc_msgSend as *const ());
            func(raw_view, objc_sel(OBJC_SEL_INIT_WITH_FRAME), init_frame)
        };
        if !initialized.is_null() {
            objc_send_void_usize(
                initialized,
                objc_sel(OBJC_SEL_SET_AUTORESIZING_MASK),
                NS_VIEW_WIDTH_HEIGHT_SIZABLE,
            );
            let _: *mut c_void =
                objc_send_ptr1(ns_window, objc_sel(OBJC_SEL_SET_CONTENT_VIEW), initialized);
            let _: bool = objc_send_bool1(
                ns_window,
                objc_sel(OBJC_SEL_MAKE_FIRST_RESPONDER),
                initialized,
            );
            let _: *mut c_void = objc_send_ptr0(initialized, objc_sel(OBJC_SEL_RELEASE));
            initialized
        } else {
            objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_CONTENT_VIEW))
        }
    } else {
        objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_CONTENT_VIEW))
    };
    let layer_cls: *mut c_void = objc_class(OBJC_CLS_CA_METAL_LAYER);
    let metal_layer: *mut c_void = objc_send_ptr0(layer_cls, objc_sel(OBJC_SEL_LAYER));
    if !ns_view.is_null() && !metal_layer.is_null() {
        let scale: f64 = macos_window_backing_scale(ns_window) as f64;
        let phys_w: f64 = ((config.get_width() as f64) * scale).round().max(1.0);
        let phys_h: f64 = ((config.get_height() as f64) * scale).round().max(1.0);
        objc_send_void_f64(metal_layer, objc_sel(OBJC_SEL_SET_CONTENTS_SCALE), scale);
        objc_send_void_size(
            metal_layer,
            objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
            CgSize {
                width: phys_w,
                height: phys_h,
            },
        );
        objc_send_void_bool(metal_layer, objc_sel(OBJC_SEL_SET_FRAMEBUFFER_ONLY), true);
        let max_draw_sel: *mut c_void = objc_sel(OBJC_SEL_SET_MAX_DRAWABLE_COUNT);
        if objc_responds_to(metal_layer, max_draw_sel) {
            objc_send_void_usize(metal_layer, max_draw_sel, MACOS_METAL_MAX_DRAWABLE_COUNT);
        }
        macos_configure_metal_layer_defaults(metal_layer, present_mode);
        macos_apply_window_background_color(0, metal_layer as usize, init_bg_color);
        let _: *mut c_void = objc_send_ptr1(ns_view, objc_sel(OBJC_SEL_SET_LAYER), metal_layer);
        objc_send_void_bool(ns_view, objc_sel(OBJC_SEL_SET_WANTS_LAYER), true);
        objc_send_void_isize(
            ns_view,
            objc_sel(OBJC_SEL_SET_LAYER_CONTENTS_PLACEMENT),
            NS_VIEW_LAYER_CONTENTS_PLACEMENT_TOP_LEFT,
        );
        objc_send_void_isize(
            ns_view,
            objc_sel(OBJC_SEL_SET_LAYER_CONTENTS_REDRAW_POLICY),
            NS_VIEW_LAYER_CONTENTS_REDRAW_NEVER,
        );
    }
    let ns_delegate: *mut c_void = macos_create_window_delegate();
    if !ns_delegate.is_null() {
        let _: *mut c_void =
            objc_send_ptr1(ns_window, objc_sel(OBJC_SEL_SET_DELEGATE), ns_delegate);
    }
    if !ns_view.is_null() {
        macos_install_tracking_area(ns_view);
        macos_register_view_for_file_drop(ns_view);
        MACOS_PRIMARY_CONTENT_VIEW.store(ns_view, Ordering::Release);
    }
    if config.get_always_on_top() {
        objc_send_void_isize(
            ns_window,
            objc_sel(OBJC_SEL_SET_LEVEL),
            NS_FLOATING_WINDOW_LEVEL,
        );
    }
    if config.get_visible() {
        objc_send_void_bool(ns_window, objc_sel(OBJC_SEL_SET_ACCEPTS_MOUSE_MOVED), true);
        let _: *mut c_void = objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_CENTER));
    }
    Ok((
        ns_window as usize,
        ns_view as usize,
        metal_layer as usize,
        ns_delegate as usize,
    ))
}

/// Synchronizes a `CAMetalLayer`'s `contentsScale` and `drawableSize` to exact HiDPI physical pixel dimensions only when scale or dimensions changed, avoiding spurious drawable-pool invalidations.
///
/// # Arguments
///
/// - `usize` - Raw `CAMetalLayer*` pointer (`0` is a no-op).
/// - `u32` - Physical drawable width in pixels.
/// - `u32` - Physical drawable height in pixels.
/// - `f32` - Validated backing scale factor.
pub(crate) fn macos_sync_metal_layer_metrics(
    layer_ptr: usize,
    phys_w: u32,
    phys_h: u32,
    scale: f32,
) {
    if layer_ptr == 0 {
        return;
    }
    let layer: *mut c_void = layer_ptr as *mut c_void;
    let clamped_scale: f32 = clamp_viewport_scale(scale);
    let target_scale: f64 = f64::from(clamped_scale);
    let target_w: f64 = f64::from(phys_w.clamp(1, MACOS_METAL_MAX_TEXTURE_DIM));
    let target_h: f64 = f64::from(phys_h.clamp(1, MACOS_METAL_MAX_TEXTURE_DIM));
    let responds_sel: *mut c_void = objc_sel(OBJC_SEL_RESPONDS_TO_SELECTOR);
    let scale_sel: *mut c_void = objc_sel(OBJC_SEL_CONTENTS_SCALE);
    let needs_scale: bool = if objc_send_bool1(layer, responds_sel, scale_sel) {
        (objc_send_f64_0(layer, scale_sel) - target_scale).abs() > 0.001
    } else {
        true
    };
    if needs_scale {
        objc_send_void_f64(layer, objc_sel(OBJC_SEL_SET_CONTENTS_SCALE), target_scale);
    }
    let draw_sel: *mut c_void = objc_sel(OBJC_SEL_DRAWABLE_SIZE);
    let needs_size: bool = if objc_send_bool1(layer, responds_sel, draw_sel) {
        // SAFETY: `-[CAMetalLayer drawableSize]` returns a 16-byte `CGSize` directly in FP registers on 64-bit Apple targets.
        let cur: CgSize = unsafe {
            let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgSize =
                transmute(objc_msgSend as *const ());
            func(layer, draw_sel)
        };
        (cur.width - target_w).abs() > 0.5 || (cur.height - target_h).abs() > 0.5
    } else {
        true
    };
    if needs_size {
        objc_send_void_size(
            layer,
            objc_sel(OBJC_SEL_SET_DRAWABLE_SIZE),
            CgSize {
                width: target_w,
                height: target_h,
            },
        );
    }
}

/// Allocates a retained `NSString*` once and caches it in `cache` for zero-allocation hot-path reuse.
///
/// # Arguments
///
/// - `&OnceLock<usize>` - Process-wide cache slot storing the retained `NSString*` address.
/// - `&'static str` - UTF-8 string value to materialize on first access.
///
/// # Returns
///
/// - `*mut c_void` - Retained `NSString*` pointer, or null if Objective-C string creation failed.
pub(crate) fn macos_cached_ns_string(cache: &OnceLock<usize>, text: &'static str) -> *mut c_void {
    let addr: usize = *cache.get_or_init(|| -> usize {
        let created: *mut c_void = macos_ns_string(text);
        if created.is_null() {
            return 0;
        }
        let retained: *mut c_void = objc_send_ptr0(created, objc_sel(OBJC_SEL_RETAIN));
        retained as usize
    });
    addr as *mut c_void
}

/// Enables or disables macOS pointer lock via CoreGraphics mouse-cursor dissociation and cursor hiding.
///
/// # Arguments
///
/// - `bool` - `true` to lock and hide the cursor for raw relative `deltaX`/`deltaY`; `false` to restore cursor tracking.
pub(crate) fn macos_set_pointer_lock(locked: bool) {
    // SAFETY: CoreGraphics display/cursor functions are safe process-global C entry points on macOS.
    unsafe {
        if locked {
            let _: i32 = CGAssociateMouseAndMouseCursorPosition(0);
            let _: i32 = CGDisplayHideCursor(MACOS_CG_MAIN_DISPLAY_ID);
        } else {
            let _: i32 = CGAssociateMouseAndMouseCursorPosition(1);
            let _: i32 = CGDisplayShowCursor(MACOS_CG_MAIN_DISPLAY_ID);
        }
    }
}

/// Allocates a calibrated CoreGraphics sRGB color space pointer (falling back to DeviceRGB) suitable for caching across frames.
///
/// # Returns
///
/// - `usize` - Raw `CGColorSpaceRef` pointer as `usize`.
pub(crate) fn macos_create_device_rgb_space() -> usize {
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

/// Releases a retained CoreGraphics `CGColorSpaceRef` returned by `macos_create_device_rgb_space`.
///
/// # Arguments
///
/// - `usize` - Raw `CGColorSpaceRef` pointer (`0` is a no-op).
pub(crate) fn macos_release_color_space(space: usize) {
    if space == 0 {
        return;
    }
    // SAFETY: `space` was returned by `CGColorSpaceCreateWithName` or `CGColorSpaceCreateDeviceRGB`.
    unsafe {
        CGColorSpaceRelease(space as *mut c_void);
    }
}

/// Blits an RGBA8 `Framebuffer` directly into a `CALayer` / `CAMetalLayer` via `CFData` + `CGImageCreate` + `setContents:`.
///
/// # Arguments
///
/// - `usize` - Raw `CALayer*` pointer.
/// - `usize` - Cached `CGColorSpaceRef` pointer.
/// - `&Framebuffer` - Source RGBA8 pixel framebuffer.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Presentation status.
pub(crate) fn macos_present_cg_image(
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
    // SAFETY: `CFDataCreate` copies `bytes` into Apple-owned storage retained safely by CoreAnimation.
    unsafe {
        let owned_space: bool = cached_space == 0;
        let color_space: *mut c_void = if owned_space {
            macos_create_device_rgb_space() as *mut c_void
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
                CG_BITMAP_INFO_RGBA8,
                provider,
                null(),
                false,
                0,
            )
        };
        if !cg_image.is_null() {
            let gravity_str: *mut c_void =
                macos_cached_ns_string(&MACOS_CA_GRAVITY_TOP_LEFT_NS, CA_GRAVITY_TOP_LEFT);
            if !gravity_str.is_null() {
                let _: *mut c_void = objc_send_ptr1(
                    layer_ptr as *mut c_void,
                    objc_sel(OBJC_SEL_SET_CONTENTS_GRAVITY),
                    gravity_str,
                );
            }
            let _: *mut c_void = objc_send_ptr1(
                layer_ptr as *mut c_void,
                objc_sel(OBJC_SEL_SET_CONTENTS),
                cg_image,
            );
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

/// Queries whether the macOS `NSApplication` is currently the active foreground application.
///
/// # Returns
///
/// - `bool` - `true` when active or AppKit is unavailable.
#[must_use]
pub(crate) fn macos_app_is_active() -> bool {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return true;
    }
    objc_send_bool0(app, objc_sel(OBJC_SEL_IS_ACTIVE))
}

/// Queries whether the macOS `NSApplication` is currently hidden (e.g., via Cmd+H).
///
/// # Returns
///
/// - `bool` - `true` when hidden; `false` when visible or AppKit is unavailable.
#[must_use]
pub(crate) fn macos_app_is_hidden() -> bool {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return false;
    }
    objc_send_bool0(app, objc_sel(OBJC_SEL_IS_HIDDEN))
}

/// Queries whether macOS Low Power Mode is currently enabled via `NSProcessInfo.isLowPowerModeEnabled`.
///
/// # Returns
///
/// - `bool` - `true` when system Low Power Mode is active.
#[must_use]
pub(crate) fn macos_low_power_mode() -> bool {
    let cls: *mut c_void = objc_class(OBJC_CLS_NS_PROCESS_INFO);
    let info: *mut c_void = objc_send_ptr0(cls, objc_sel(OBJC_SEL_PROCESS_INFO));
    if info.is_null() {
        return false;
    }
    let low_power_sel: *mut c_void = objc_sel(OBJC_SEL_IS_LOW_POWER_MODE);
    objc_responds_to(info, low_power_sel) && objc_send_bool0(info, low_power_sel)
}

/// Queries the monotonic `changeCount` of the macOS general `NSPasteboard`.
///
/// # Returns
///
/// - `isize` - Pasteboard change counter, or `-1` when AppKit is unavailable.
#[must_use]
pub(crate) fn macos_pasteboard_change_count() -> isize {
    let pb_cls: *mut c_void = objc_class(OBJC_CLS_NS_PASTEBOARD);
    let pb: *mut c_void = objc_send_ptr0(pb_cls, objc_sel(OBJC_SEL_GENERAL_PASTEBOARD));
    if pb.is_null() {
        return -1;
    }
    objc_send_isize0(pb, objc_sel(OBJC_SEL_CHANGE_COUNT))
}

/// Queries a `CgRect` property (`frame` or `bounds`) on Apple Silicon via `objc_msgSend`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver (`NSWindow*`, `NSScreen*`, or `NSView*`).
/// - `*mut c_void` - Objective-C selector returning `NSRect` / `CGRect`.
///
/// # Returns
///
/// - `Option<CgRect>` - Returned rectangle when non-null and positive-sized.
#[cfg(target_arch = "aarch64")]
#[must_use]
pub(crate) fn macos_objc_rect(receiver: *mut c_void, sel: *mut c_void) -> Option<CgRect> {
    if receiver.is_null() || sel.is_null() {
        return None;
    }
    // SAFETY: On arm64 macOS, `objc_msgSend` returns `CGRect` directly in `d0..d3`.
    let rect: CgRect = unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    };
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some(rect)
    } else {
        None
    }
}

/// Queries a `CgRect` property (`frame` or `bounds`) on x86_64 macOS via `objc_msgSend_stret`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver (`NSWindow*`, `NSScreen*`, or `NSView*`).
/// - `*mut c_void` - Objective-C selector returning `NSRect` / `CGRect`.
///
/// # Returns
///
/// - `Option<CgRect>` - Returned rectangle when non-null and positive-sized.
#[cfg(target_arch = "x86_64")]
#[must_use]
pub(crate) fn macos_objc_rect(receiver: *mut c_void, sel: *mut c_void) -> Option<CgRect> {
    if receiver.is_null() || sel.is_null() {
        return None;
    }
    let mut rect: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, `CGRect` (32 bytes) uses `objc_msgSend_stret`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void) =
            transmute(objc_msgSend_stret as *const ());
        func(&mut rect, receiver, sel);
    }
    if rect.size.width >= 1.0 && rect.size.height >= 1.0 {
        Some(rect)
    } else {
        None
    }
}

/// Fallback `CgRect` query on unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused receiver.
/// - `*mut c_void` - Unused selector.
///
/// # Returns
///
/// - `Option<CgRect>` - Always `None`.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[must_use]
pub(crate) fn macos_objc_rect(_receiver: *mut c_void, _sel: *mut c_void) -> Option<CgRect> {
    None
}

/// Queries an `NSEdgeInsets` property (`top, left, bottom, right`) on arm64 macOS via `objc_msgSend`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver (`NSScreen*`).
/// - `*mut c_void` - Objective-C selector returning `NSEdgeInsets`.
///
/// # Returns
///
/// - `(f64, f64, f64, f64)` - Tuple `(top, left, bottom, right)` in logical points.
#[cfg(target_arch = "aarch64")]
#[must_use]
fn macos_objc_edge_insets(receiver: *mut c_void, sel: *mut c_void) -> (f64, f64, f64, f64) {
    if receiver.is_null() || sel.is_null() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    // SAFETY: On arm64 macOS, 4-`f64` HFA (`NSEdgeInsets`) shares exact ABI layout with `CgRect` in `d0..d3`.
    let raw: CgRect = unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void) -> CgRect =
            transmute(objc_msgSend as *const ());
        func(receiver, sel)
    };
    (raw.origin.x, raw.origin.y, raw.size.width, raw.size.height)
}

/// Queries an `NSEdgeInsets` property (`top, left, bottom, right`) on x86_64 macOS via `objc_msgSend_stret`.
///
/// # Arguments
///
/// - `*mut c_void` - Objective-C receiver (`NSScreen*`).
/// - `*mut c_void` - Objective-C selector returning `NSEdgeInsets`.
///
/// # Returns
///
/// - `(f64, f64, f64, f64)` - Tuple `(top, left, bottom, right)` in logical points.
#[cfg(target_arch = "x86_64")]
#[must_use]
fn macos_objc_edge_insets(receiver: *mut c_void, sel: *mut c_void) -> (f64, f64, f64, f64) {
    if receiver.is_null() || sel.is_null() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let mut raw: CgRect = CgRect::default();
    // SAFETY: On x86_64 macOS, 32-byte `NSEdgeInsets` uses `objc_msgSend_stret` identically to `CgRect`.
    unsafe {
        let func: unsafe extern "C" fn(*mut CgRect, *mut c_void, *mut c_void) =
            transmute(objc_msgSend_stret as *const ());
        func(&mut raw, receiver, sel);
    }
    (raw.origin.x, raw.origin.y, raw.size.width, raw.size.height)
}

/// Fallback `NSEdgeInsets` query on unsupported macOS architectures.
///
/// # Arguments
///
/// - `*mut c_void` - Unused receiver.
/// - `*mut c_void` - Unused selector.
///
/// # Returns
///
/// - `(f64, f64, f64, f64)` - Always zero insets.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[must_use]
fn macos_objc_edge_insets(_receiver: *mut c_void, _sel: *mut c_void) -> (f64, f64, f64, f64) {
    (0.0, 0.0, 0.0, 0.0)
}

/// Resolves the `NSScreen*` containing `ns_window`, falling back to `NSScreen.mainScreen`.
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
///
/// # Returns
///
/// - `*mut c_void` - Resolved `NSScreen*` pointer, or null when unavailable.
#[must_use]
fn macos_screen_for_window(ns_window: *mut c_void) -> *mut c_void {
    let mut screen: *mut c_void = if ns_window.is_null() {
        null_mut()
    } else {
        objc_send_ptr0(ns_window, objc_sel(OBJC_SEL_SCREEN))
    };
    if screen.is_null() {
        let screen_cls: *mut c_void = objc_class(OBJC_CLS_NS_SCREEN);
        screen = objc_send_ptr0(screen_cls, objc_sel(OBJC_SEL_MAIN_SCREEN));
    }
    screen
}

/// Resolves the full screen `CgRect` (`NSScreen.frame`) containing `ns_window`, falling back to `NSScreen.mainScreen`.
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
///
/// # Returns
///
/// - `Option<CgRect>` - Active screen frame in global AppKit coordinates.
#[must_use]
pub(crate) fn macos_screen_frame_for_window(ns_window: *mut c_void) -> Option<CgRect> {
    let screen: *mut c_void = macos_screen_for_window(ns_window);
    macos_objc_rect(screen, objc_sel(OBJC_SEL_FRAME))
}

/// Resolves macOS fullscreen `SafeAreaInsets` combining hardware notch `NSScreen.safeAreaInsets`, menu-bar clearance (`frame` minus `visibleFrame`), and `MACOS_FULLSCREEN_MIN_TOP_INSET` so fullscreen headers and exit controls stay safely below the notch and auto-hide menu bar.
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
///
/// # Returns
///
/// - `SafeAreaInsets` - Fullscreen safe-area clearance in logical points.
#[must_use]
pub(crate) fn macos_fullscreen_safe_area_for_window(ns_window: *mut c_void) -> SafeAreaInsets {
    let screen: *mut c_void = macos_screen_for_window(ns_window);
    let mut safe_top: f32 = 0.0;
    let mut safe_left: f32 = 0.0;
    let mut safe_bottom: f32 = 0.0;
    let mut safe_right: f32 = 0.0;
    if !screen.is_null() {
        let safe_sel: *mut c_void = objc_sel(OBJC_SEL_SAFE_AREA_INSETS);
        if objc_responds_to(screen, safe_sel) {
            let (top, left, bottom, right): (f64, f64, f64, f64) =
                macos_objc_edge_insets(screen, safe_sel);
            if top.is_finite() {
                safe_top = safe_top.max(top.max(0.0) as f32);
            }
            if left.is_finite() {
                safe_left = left.max(0.0) as f32;
            }
            if bottom.is_finite() {
                safe_bottom = bottom.max(0.0) as f32;
            }
            if right.is_finite() {
                safe_right = right.max(0.0) as f32;
            }
        }
        if let (Some(full_frame), Some(vis_frame)) = (
            macos_objc_rect(screen, objc_sel(OBJC_SEL_FRAME)),
            macos_objc_rect(screen, objc_sel(OBJC_SEL_VISIBLE_FRAME)),
        ) {
            let top_bar_h: f64 = (full_frame.origin.y + full_frame.size.height)
                - (vis_frame.origin.y + vis_frame.size.height);
            if top_bar_h.is_finite() && top_bar_h > 0.0 {
                safe_top = safe_top.max(top_bar_h as f32);
            }
        }
    }
    SafeAreaInsets::new(
        safe_top.max(MACOS_FULLSCREEN_MIN_TOP_INSET),
        safe_right,
        safe_bottom,
        safe_left,
    )
}

/// Immediately sets `ns_window`'s outer frame via `-[NSWindow setFrame:display:]` without AppKit Space-transition latency.
///
/// # Arguments
///
/// - `*mut c_void` - Target `NSWindow*` pointer.
/// - `CgRect` - Destination frame in global AppKit screen coordinates.
pub(crate) fn macos_set_window_frame(ns_window: *mut c_void, frame: CgRect) {
    if ns_window.is_null() {
        return;
    }
    // SAFETY: `-[NSWindow setFrame:display:]` takes `(NSRect, BOOL)` on 64-bit macOS.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect, i8) =
            transmute(objc_msgSend as *const ());
        func(ns_window, objc_sel(OBJC_SEL_SET_FRAME_DISPLAY), frame, 1);
    }
}

/// Updates `NSApplication.presentationOptions` to auto-hide or restore the macOS menu bar and Dock during borderless fullscreen.
///
/// # Arguments
///
/// - `bool` - `true` to auto-hide menu bar and Dock; `false` to restore default desktop chrome.
pub(crate) fn macos_set_immersive_presentation(immersive: bool) {
    let app_cls: *mut c_void = objc_class(OBJC_CLS_NS_APPLICATION);
    let app: *mut c_void = objc_send_ptr0(app_cls, objc_sel(OBJC_SEL_SHARED_APP));
    if app.is_null() {
        return;
    }
    let opts: usize = if immersive {
        NS_APP_PRESENTATION_IMMERSIVE
    } else {
        0
    };
    objc_send_void_usize(app, objc_sel(OBJC_SEL_SET_PRESENTATION_OPTIONS), opts);
}

/// Loads `url` into a retained macOS `WKWebView` using Foundation `NSURL` and `NSURLRequest`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `WKWebView*` instance.
/// - `&str` - Target URL string (validated `http://`, `https://`, or `about:blank`).
///
/// # Returns
///
/// - `bool` - `true` when `-[WKWebView loadRequest:]` was dispatched.
fn macos_webview_load_url(webview_ptr: *mut c_void, url: &str) -> bool {
    let url_ns: *mut c_void = macos_ns_string(url);
    let nsurl_cls: *mut c_void = objc_class(OBJC_CLS_NS_URL);
    let req_cls: *mut c_void = objc_class(OBJC_CLS_NS_URL_REQUEST);
    if url_ns.is_null() || nsurl_cls.is_null() || req_cls.is_null() {
        return false;
    }
    let ns_url: *mut c_void = objc_send_ptr1(nsurl_cls, objc_sel(OBJC_SEL_URL_WITH_STRING), url_ns);
    if ns_url.is_null() {
        return false;
    }
    let req_obj: *mut c_void = objc_send_ptr1(req_cls, objc_sel(OBJC_SEL_REQUEST_WITH_URL), ns_url);
    if req_obj.is_null() {
        return false;
    }
    let _: *mut c_void = objc_send_ptr1(webview_ptr, objc_sel(OBJC_SEL_LOAD_REQUEST), req_obj);
    true
}

/// Creates or reuses a pooled native macOS `WKWebView` subview hosted inside the active window's `NSView`.
///
/// # Arguments
///
/// - `&str` - Validated `http://` or `https://` target URL.
/// - `&str` - Accessible sheet title string.
///
/// # Returns
///
/// - `bool` - `true` when the native `WKWebView` loaded the request.
pub(crate) fn macos_webview_open(url: &str, title: &str) -> bool {
    let _: &str = title;
    let content_view: *mut c_void = MACOS_PRIMARY_CONTENT_VIEW.load(Ordering::Acquire);
    if content_view.is_null() {
        return false;
    }
    macos_with_autorelease_pool(|| -> bool {
        let mut webview_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.load(Ordering::Acquire);
        let host_view: *mut c_void = MACOS_WEBVIEW_HOST_VIEW.load(Ordering::Acquire);
        if !webview_ptr.is_null() && host_view != content_view {
            let stale_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.swap(null_mut(), Ordering::AcqRel);
            MACOS_WEBVIEW_HOST_VIEW.store(null_mut(), Ordering::Release);
            if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
                *cache_guard = None;
            }
            if !stale_ptr.is_null() {
                let _: *mut c_void = objc_send_ptr0(stale_ptr, objc_sel(OBJC_SEL_STOP_LOADING));
                objc_send_void_bool(stale_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), true);
                let _: *mut c_void =
                    objc_send_ptr0(stale_ptr, objc_sel(OBJC_SEL_REMOVE_FROM_SUPERVIEW));
                let _: *mut c_void = objc_send_ptr0(stale_ptr, objc_sel(OBJC_SEL_RELEASE));
            }
            webview_ptr = null_mut();
        }
        if webview_ptr.is_null() {
            let wk_cls: *mut c_void = objc_class(OBJC_CLS_WK_WEB_VIEW);
            if wk_cls.is_null() {
                return false;
            }
            let alloc_ptr: *mut c_void = objc_send_ptr0(wk_cls, objc_sel(OBJC_SEL_ALLOC));
            if alloc_ptr.is_null() {
                return false;
            }
            let zero_rect: CgRect = CgRect::default();
            // SAFETY: `-[WKWebView initWithFrame:]` takes `(CGRect)` and returns a retained `WKWebView*`.
            webview_ptr = unsafe {
                let init_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) -> *mut c_void =
                    transmute(objc_msgSend as *const ());
                init_fn(alloc_ptr, objc_sel(OBJC_SEL_INIT_WITH_FRAME), zero_rect)
            };
            if webview_ptr.is_null() {
                return false;
            }
            objc_send_void_bool(webview_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), true);
            objc_send_void_f64(webview_ptr, objc_sel(OBJC_SEL_SET_ALPHA_VALUE), 0.0);
            let _: *mut c_void =
                objc_send_ptr1(content_view, objc_sel(OBJC_SEL_ADD_SUBVIEW), webview_ptr);
            MACOS_ACTIVE_WEBVIEW.store(webview_ptr, Ordering::Release);
            MACOS_WEBVIEW_HOST_VIEW.store(content_view, Ordering::Release);
            if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
                *cache_guard = Some(MacOsWebViewFrameCache {
                    left_px: -1.0,
                    top_px: -1.0,
                    width_px: 0.0,
                    height_px: 0.0,
                    content_height: 0.0,
                    alpha_val: 0.0,
                    hidden: true,
                });
            }
        }
        macos_webview_load_url(webview_ptr, url)
    })
}

/// Synchronizes the native macOS `WKWebView` frame and alpha value with the half-sheet body rectangle, skipping redundant ObjC calls.
///
/// # Arguments
///
/// - `f32` - Left coordinate in top-left logical points.
/// - `f32` - Top coordinate in top-left logical points.
/// - `f32` - Width in logical points.
/// - `f32` - Height in logical points.
/// - `f32` - Effective composed opacity in `0.0..=1.0`.
///
/// # Returns
///
/// - `bool` - `true` when an active `WKWebView` frame was synchronized or already matched.
pub(crate) fn macos_webview_frame(
    left_px: f32,
    top_px: f32,
    width_px: f32,
    height_px: f32,
    alpha_val: f32,
) -> bool {
    let content_view: *mut c_void = MACOS_PRIMARY_CONTENT_VIEW.load(Ordering::Acquire);
    let webview_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.load(Ordering::Acquire);
    if content_view.is_null() || webview_ptr.is_null() {
        return false;
    }
    let is_empty_rect: bool = width_px < 1.0 || height_px < 1.0;
    let should_hide: bool = is_empty_rect || alpha_val <= MACOS_WEBVIEW_ALPHA_EPSILON;
    let prev_cache: Option<MacOsWebViewFrameCache> = MACOS_WEBVIEW_FRAME_CACHE
        .try_read()
        .ok()
        .and_then(|guard: RwLockReadGuard<'_, Option<MacOsWebViewFrameCache>>| *guard);
    if should_hide {
        if let Some(prev) = prev_cache
            && prev.get_hidden()
            && prev.get_alpha_val() <= MACOS_WEBVIEW_ALPHA_EPSILON
        {
            return true;
        }
        let updated: bool = macos_with_autorelease_pool(|| -> bool {
            objc_send_void_bool(webview_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), true);
            objc_send_void_f64(webview_ptr, objc_sel(OBJC_SEL_SET_ALPHA_VALUE), 0.0);
            true
        });
        if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
            *cache_guard = Some(MacOsWebViewFrameCache {
                left_px: -1.0,
                top_px: -1.0,
                width_px: 0.0,
                height_px: 0.0,
                content_height: 0.0,
                alpha_val: 0.0,
                hidden: true,
            });
        }
        return updated;
    }
    let content_height: f64 = macos_view_logical_size(content_view)
        .map(|(_, view_h): (u32, u32)| f64::from(view_h))
        .unwrap_or(f64::from(top_px + height_px));
    let content_height_f32: f32 = content_height as f32;
    let (rect_same, alpha_same, hidden_same): (bool, bool, bool) = if let Some(prev) = prev_cache {
        let same_rect: bool = (prev.get_left_px() - left_px).abs() <= MACOS_WEBVIEW_POS_EPSILON
            && (prev.get_top_px() - top_px).abs() <= MACOS_WEBVIEW_POS_EPSILON
            && (prev.get_width_px() - width_px).abs() <= MACOS_WEBVIEW_POS_EPSILON
            && (prev.get_height_px() - height_px).abs() <= MACOS_WEBVIEW_POS_EPSILON
            && (prev.get_content_height() - content_height_f32).abs() <= MACOS_WEBVIEW_POS_EPSILON;
        let same_alpha: bool =
            (prev.get_alpha_val() - alpha_val).abs() <= MACOS_WEBVIEW_ALPHA_EPSILON;
        (same_rect, same_alpha, !prev.get_hidden())
    } else {
        (false, false, false)
    };
    if rect_same && alpha_same && hidden_same {
        return true;
    }
    let updated: bool = macos_with_autorelease_pool(|| -> bool {
        if !rect_same {
            let appkit_y: f64 = content_height - f64::from(top_px) - f64::from(height_px);
            let next_frame: CgRect = CgRect {
                origin: CgPoint {
                    x: f64::from(left_px),
                    y: appkit_y,
                },
                size: CgSize {
                    width: f64::from(width_px),
                    height: f64::from(height_px),
                },
            };
            // SAFETY: `-[NSView setFrame:]` takes a single `NSRect` (`CgRect`) on 64-bit macOS.
            unsafe {
                let set_frame_fn: unsafe extern "C" fn(*mut c_void, *mut c_void, CgRect) =
                    transmute(objc_msgSend as *const ());
                set_frame_fn(webview_ptr, objc_sel(OBJC_SEL_SET_FRAME), next_frame);
            }
        }
        if !alpha_same {
            objc_send_void_f64(
                webview_ptr,
                objc_sel(OBJC_SEL_SET_ALPHA_VALUE),
                f64::from(alpha_val),
            );
        }
        if !hidden_same {
            objc_send_void_bool(webview_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), false);
        }
        true
    });
    if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
        *cache_guard = Some(MacOsWebViewFrameCache {
            left_px,
            top_px,
            width_px,
            height_px,
            content_height: content_height_f32,
            alpha_val,
            hidden: false,
        });
    }
    updated
}

/// Reloads the active macOS `WKWebView` page.
///
/// # Arguments
///
/// - `&str` - Active URL fallback if the webview has not loaded yet.
///
/// # Returns
///
/// - `bool` - `true` when reload was dispatched.
pub(crate) fn macos_webview_reload(url: &str) -> bool {
    let webview_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.load(Ordering::Acquire);
    if webview_ptr.is_null() {
        return macos_webview_open(url, "");
    }
    macos_with_autorelease_pool(|| -> bool {
        let _: *mut c_void = objc_send_ptr0(webview_ptr, objc_sel(OBJC_SEL_WEBVIEW_RELOAD));
        true
    })
}

/// Stops loading, clears to `about:blank`, and hides the pooled macOS `WKWebView` while retaining its warm WebKit process pool for instant reopen.
///
/// # Returns
///
/// - `bool` - `true` when a pooled `WKWebView` was hidden and reset.
pub(crate) fn macos_webview_close() -> bool {
    let webview_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.load(Ordering::Acquire);
    if webview_ptr.is_null() {
        return false;
    }
    let closed: bool = macos_with_autorelease_pool(|| -> bool {
        let _: *mut c_void = objc_send_ptr0(webview_ptr, objc_sel(OBJC_SEL_STOP_LOADING));
        objc_send_void_bool(webview_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), true);
        objc_send_void_f64(webview_ptr, objc_sel(OBJC_SEL_SET_ALPHA_VALUE), 0.0);
        let _: bool = macos_webview_load_url(webview_ptr, MACOS_WEBVIEW_BLANK_URL);
        true
    });
    if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
        *cache_guard = Some(MacOsWebViewFrameCache {
            left_px: -1.0,
            top_px: -1.0,
            width_px: 0.0,
            height_px: 0.0,
            content_height: 0.0,
            alpha_val: 0.0,
            hidden: true,
        });
    }
    closed
}

/// Permanently detaches and releases the pooled macOS `WKWebView` subview during primary window teardown.
///
/// # Returns
///
/// - `bool` - `true` when a pooled `WKWebView` existed and was released.
pub(crate) fn macos_webview_destroy() -> bool {
    let webview_ptr: *mut c_void = MACOS_ACTIVE_WEBVIEW.swap(null_mut(), Ordering::AcqRel);
    MACOS_WEBVIEW_HOST_VIEW.store(null_mut(), Ordering::Release);
    if let Ok(mut cache_guard) = MACOS_WEBVIEW_FRAME_CACHE.try_write() {
        *cache_guard = None;
    }
    if webview_ptr.is_null() {
        return false;
    }
    macos_with_autorelease_pool(|| -> bool {
        let _: *mut c_void = objc_send_ptr0(webview_ptr, objc_sel(OBJC_SEL_STOP_LOADING));
        objc_send_void_bool(webview_ptr, objc_sel(OBJC_SEL_SET_HIDDEN), true);
        let _: *mut c_void = objc_send_ptr0(webview_ptr, objc_sel(OBJC_SEL_REMOVE_FROM_SUPERVIEW));
        let _: *mut c_void = objc_send_ptr0(webview_ptr, objc_sel(OBJC_SEL_RELEASE));
        true
    })
}
