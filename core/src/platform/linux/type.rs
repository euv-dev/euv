use super::*;

/// Opaque Wayland / X11 mutable C pointer shorthand.
pub(crate) type WlPtr = *mut c_void;

/// Null-terminated C string pointer shorthand for Wayland callbacks.
pub(crate) type WlStr = *const c_char;

/// Static Wayland seat, keyboard, and text-input listener vtable triple.
#[cfg(test)]
pub(crate) type WlImeListeners = (
    &'static WlSeatListener,
    &'static WlKeyboardListener,
    &'static ZwpTextInputV3Listener,
);

/// Wayland `wl_proxy_marshal_flags` zero-argument request signature (`enable`, `disable`, `commit`, `destroy`, `release`).
pub(crate) type WlMarshal0Fn =
    unsafe extern "C" fn(*mut c_void, u32, *const c_void, u32, u32) -> *mut c_void;

/// Wayland `wl_proxy_marshal_flags` signature taking one `u32` payload (`set_text_change_cause`).
pub(crate) type WlMarshalU32Fn =
    unsafe extern "C" fn(*mut c_void, u32, *const c_void, u32, u32, u32) -> *mut c_void;

/// Wayland `wl_proxy_marshal_flags` signature allocating one child proxy (`wl_seat.get_keyboard`).
pub(crate) type WlMarshalNewObjFn =
    unsafe extern "C" fn(*mut c_void, u32, *const c_void, u32, u32, *mut c_void) -> *mut c_void;

/// Wayland `wl_proxy_marshal_flags` signature allocating a proxy with one object arg (`get_text_input`).
pub(crate) type WlMarshalNewObj1Fn = unsafe extern "C" fn(
    *mut c_void,
    u32,
    *const c_void,
    u32,
    u32,
    *mut c_void,
    *mut c_void,
) -> *mut c_void;

/// Wayland `wl_proxy_marshal_flags` signature for `set_cursor_rectangle(x, y, w, h)`.
pub(crate) type WlMarshalRectFn = unsafe extern "C" fn(
    *mut c_void,
    u32,
    *const c_void,
    u32,
    u32,
    i32,
    i32,
    i32,
    i32,
) -> *mut c_void;

/// Wayland `wl_proxy_marshal_flags` signature for `set_surrounding_text(text, cursor, anchor)`.
pub(crate) type WlMarshalSurrFn = unsafe extern "C" fn(
    *mut c_void,
    u32,
    *const c_void,
    u32,
    u32,
    *const c_char,
    i32,
    i32,
) -> *mut c_void;

/// Wayland `wl_proxy_add_listener` signature.
pub(crate) type WlAddListenerFn =
    unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> i32;

/// Wayland `wl_proxy_destroy` / X11 void unary destructor signature (`XDestroyIC`, `XSetICFocus`, `XUnsetICFocus`).
pub(crate) type VoidPtrFn = unsafe extern "C" fn(*mut c_void);

/// Unary C function returning `i32` (`wl_display_flush`, `XCloseIM`, `XFree`, `XFlush`).
pub(crate) type IntPtrFn = unsafe extern "C" fn(*mut c_void) -> i32;

/// X11 `XSetLocaleModifiers` signature.
pub(crate) type X11SetModsFn = unsafe extern "C" fn(*const c_char) -> *mut c_char;

/// X11 `XOpenIM` signature.
pub(crate) type X11OpenImFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_char, *mut c_char) -> *mut c_void;

/// X11 `XVaCreateNestedList` variadic signature.
pub(crate) type X11VaListFn = unsafe extern "C" fn(i32, ...) -> *mut c_void;

/// X11 `XCreateIC` variadic signature.
pub(crate) type X11CreateIcFn = unsafe extern "C" fn(*mut c_void, ...) -> *mut c_void;

/// X11 `XSetICValues` variadic signature.
pub(crate) type X11SetIcValsFn = unsafe extern "C" fn(*mut c_void, ...) -> *mut c_char;

/// X11 `Xutf8ResetIC` signature.
pub(crate) type X11ResetIcFn = unsafe extern "C" fn(*mut c_void) -> *mut c_char;

/// X11 `XFilterEvent` signature.
pub(crate) type X11FilterFn = unsafe extern "C" fn(*mut X11EventRaw, u64) -> i32;

/// X11 `Xutf8LookupString` signature.
pub(crate) type X11Utf8LookupFn = unsafe extern "C" fn(
    *mut c_void,
    *mut X11KeyOrButtonEvent,
    *mut c_char,
    i32,
    *mut u64,
    *mut i32,
) -> i32;

/// X11 `XLookupString` fallback signature.
pub(crate) type X11LookupFn =
    unsafe extern "C" fn(*mut X11KeyOrButtonEvent, *mut c_char, i32, *mut u64, *mut c_void) -> i32;

/// X11 `XInternAtom` signature.
pub(crate) type X11InternAtomFn = unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> u64;

/// X11 `XChangeProperty` signature.
pub(crate) type X11ChangePropFn =
    unsafe extern "C" fn(*mut c_void, u64, u64, u64, i32, i32, *const u8, i32) -> i32;

/// X11 `XGetWindowProperty` signature.
pub(crate) type X11GetPropFn = unsafe extern "C" fn(
    *mut c_void,
    u64,
    u64,
    isize,
    isize,
    i32,
    u64,
    *mut u64,
    *mut i32,
    *mut usize,
    *mut usize,
    *mut *mut u8,
) -> i32;

/// X11 `XConvertSelection` signature.
pub(crate) type X11ConvertSelFn = unsafe extern "C" fn(*mut c_void, u64, u64, u64, u64, u64) -> i32;

/// X11 `XSendEvent` signature.
pub(crate) type X11SendEventFn =
    unsafe extern "C" fn(*mut c_void, u64, i32, isize, *mut X11EventRaw) -> i32;

/// X11 `XRootWindow` signature.
pub(crate) type X11RootWinFn = unsafe extern "C" fn(*mut c_void, i32) -> u64;

/// X11 `XTranslateCoordinates` signature.
pub(crate) type X11TranslateCoordsFn =
    unsafe extern "C" fn(*mut c_void, u64, u64, i32, i32, *mut i32, *mut i32, *mut u64) -> i32;
