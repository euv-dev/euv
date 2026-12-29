use super::*;

/// Wayland `wl_shm` 32-bit ARGB8888 pixel format code (little-endian `[B, G, R, A]`).
pub const WL_SHM_FORMAT_ARGB8888: u32 = 0;

/// Wayland `wl_shm` 32-bit XRGB8888 pixel format code (little-endian `[B, G, R, 0xFF]`).
pub const WL_SHM_FORMAT_XRGB8888: u32 = 1;

/// Xlib `Xutf8LookupString` status `XBufferOverflow` (`-1`).
pub const X11_BUFFER_OVERFLOW: i32 = -1;

/// Xlib `Xutf8LookupString` status `XLookupNone` (`1`).
pub const X11_LOOKUP_NONE: i32 = 1;

/// Xlib `Xutf8LookupString` status `XLookupChars` (`2`).
pub const X11_LOOKUP_CHARS: i32 = 2;

/// Xlib `Xutf8LookupString` status `XLookupKeySym` (`3`).
pub const X11_LOOKUP_KEYSYM: i32 = 3;

/// Xlib `Xutf8LookupString` status `XLookupBoth` (`4`).
pub const X11_LOOKUP_BOTH: i32 = 4;

/// Wayland `wl_seat.capability.keyboard` bitmask (`2`).
pub const WL_SEAT_CAPABILITY_KEYBOARD: u32 = 2;

/// Wayland `wl_seat.get_keyboard` request opcode (`1`).
pub const WL_SEAT_OPCODE_GET_KEYBOARD: u32 = 1;

/// Wayland `wl_seat.release` request opcode (`3`).
pub const WL_SEAT_OPCODE_RELEASE: u32 = 3;

/// Wayland `wl_keyboard.release` request opcode (`0`).
pub const WL_KEYBOARD_OPCODE_RELEASE: u32 = 0;

/// Wayland `zwp_text_input_manager_v3.destroy` request opcode (`0`).
pub const ZWP_TEXT_INPUT_MANAGER_V3_OPCODE_DESTROY: u32 = 0;

/// Wayland `zwp_text_input_manager_v3.get_text_input` request opcode (`1`).
pub const ZWP_TEXT_INPUT_MANAGER_V3_OPCODE_GET_TEXT_INPUT: u32 = 1;

/// Wayland `zwp_text_input_v3.destroy` request opcode (`0`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_DESTROY: u32 = 0;

/// Wayland `zwp_text_input_v3.enable` request opcode (`1`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_ENABLE: u32 = 1;

/// Wayland `zwp_text_input_v3.disable` request opcode (`2`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_DISABLE: u32 = 2;

/// Wayland `zwp_text_input_v3.set_surrounding_text` request opcode (`3`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_SET_SURROUNDING_TEXT: u32 = 3;

/// Wayland `zwp_text_input_v3.set_text_change_cause` request opcode (`4`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_SET_TEXT_CHANGE_CAUSE: u32 = 4;

/// Wayland `zwp_text_input_v3.set_content_type` request opcode (`5`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_SET_CONTENT_TYPE: u32 = 5;

/// Wayland `zwp_text_input_v3.set_cursor_rectangle` request opcode (`6`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_SET_CURSOR_RECTANGLE: u32 = 6;

/// Wayland `zwp_text_input_v3.commit` request opcode (`7`).
pub const ZWP_TEXT_INPUT_V3_OPCODE_COMMIT: u32 = 7;

/// Maximum UTF-8 byte length sent over `zwp_text_input_v3.set_surrounding_text` (safe under Wayland 4096-byte wire limit).
pub const WL_IME_MAX_SURROUNDING_BYTES: usize = 4000;

/// Shared library name for Linux X11 client runtime.
pub(crate) const LINUX_LIB_X11: &str = "libX11.so.6\0";

/// Shared library name for Linux Wayland client runtime.
pub(crate) const LINUX_LIB_WAYLAND: &str = "libwayland-client.so.0\0";

/// Shared library name for Linux XRandR extension runtime.
pub(crate) const LINUX_LIB_XRANDR: &str = "libXrandr.so.2\0";

/// Shared library name for Linux MIT-SHM Xext extension runtime.
pub(crate) const LINUX_LIB_XEXT: &str = "libXext.so.6\0";

/// Shared library name for Linux Vulkan loader (probed for `VK_KHR_wayland_surface` WSI).
pub(crate) const LINUX_LIB_VULKAN: &str = "libvulkan.so.1\0";

/// Environment variable detecting an active native Wayland compositor socket.
pub(crate) const LINUX_WAYLAND_DISPLAY_ENV: &str = "WAYLAND_DISPLAY";

/// Optional environment variable forcing legacy X11 over native Wayland when set to `"1"`.
pub(crate) const LINUX_FORCE_X11_ENV: &str = "EUV_LINUX_FORCE_X11";

/// Dynamic symbol for `XShmQueryExtension`.
pub(crate) const SYM_XSHM_QUERY_EXTENSION: &str = "XShmQueryExtension\0";

/// Dynamic symbol for `XShmCreateImage`.
pub(crate) const SYM_XSHM_CREATE_IMAGE: &str = "XShmCreateImage\0";

/// Dynamic symbol for `XShmAttach`.
pub(crate) const SYM_XSHM_ATTACH: &str = "XShmAttach\0";

/// Dynamic symbol for `XShmDetach`.
pub(crate) const SYM_XSHM_DETACH: &str = "XShmDetach\0";

/// Dynamic symbol for `XShmPutImage`.
pub(crate) const SYM_XSHM_PUT_IMAGE: &str = "XShmPutImage\0";

/// Dynamic symbol for `wl_display_dispatch_pending`.
pub(crate) const SYM_WL_DISPLAY_DISPATCH_PENDING: &str = "wl_display_dispatch_pending\0";

/// Dynamic symbol for `wl_display_dispatch`.
pub(crate) const SYM_WL_DISPLAY_DISPATCH: &str = "wl_display_dispatch\0";

/// Dynamic symbol for `wl_display_flush`.
pub(crate) const SYM_WL_DISPLAY_FLUSH: &str = "wl_display_flush\0";

/// Dynamic symbol for `wl_display_roundtrip`.
pub(crate) const SYM_WL_DISPLAY_ROUNDTRIP: &str = "wl_display_roundtrip\0";

/// Dynamic symbol for `wl_display_disconnect`.
pub(crate) const SYM_WL_DISPLAY_DISCONNECT: &str = "wl_display_disconnect\0";

/// Dynamic symbol for `vkCreateWaylandSurfaceKHR` in `libvulkan.so.1`.
pub(crate) const SYM_VK_CREATE_WAYLAND_SURFACE: &str = "vkCreateWaylandSurfaceKHR\0";

/// Dynamic symbol for `XRRGetScreenInfo`.
pub(crate) const SYM_XRR_GET_SCREEN_INFO: &str = "XRRGetScreenInfo\0";

/// Dynamic symbol for `XRRConfigCurrentRate`.
pub(crate) const SYM_XRR_CONFIG_CURRENT_RATE: &str = "XRRConfigCurrentRate\0";

/// Dynamic symbol for `XRRFreeScreenConfigInfo`.
pub(crate) const SYM_XRR_FREE_SCREEN_CONFIG_INFO: &str = "XRRFreeScreenConfigInfo\0";

/// Environment variable overriding detected display refresh rate in Hertz on Linux.
pub(crate) const LINUX_REFRESH_ENV_VAR: &str = "EUV_REFRESH_RATE_HZ";

/// Dynamic symbol for `XOpenDisplay`.
pub(crate) const SYM_X_OPEN_DISPLAY: &str = "XOpenDisplay\0";

/// Dynamic symbol for `XDefaultScreen`.
pub(crate) const SYM_X_DEFAULT_SCREEN: &str = "XDefaultScreen\0";

/// Dynamic symbol for `XRootWindow`.
pub(crate) const SYM_X_ROOT_WINDOW: &str = "XRootWindow\0";

/// Dynamic symbol for `XCreateSimpleWindow`.
pub(crate) const SYM_X_CREATE_SIMPLE_WINDOW: &str = "XCreateSimpleWindow\0";

/// Dynamic symbol for `XStoreName`.
pub(crate) const SYM_X_STORE_NAME: &str = "XStoreName\0";

/// Dynamic symbol for `XMapWindow`.
pub(crate) const SYM_X_MAP_WINDOW: &str = "XMapWindow\0";

/// Dynamic symbol for `XResizeWindow`.
pub(crate) const SYM_X_RESIZE_WINDOW: &str = "XResizeWindow\0";

/// Dynamic symbol for `XDestroyWindow`.
pub(crate) const SYM_X_DESTROY_WINDOW: &str = "XDestroyWindow\0";

/// Dynamic symbol for `XFlush`.
pub(crate) const SYM_X_FLUSH: &str = "XFlush\0";

/// Dynamic symbol for `XDefaultGC`.
pub(crate) const SYM_X_DEFAULT_GC: &str = "XDefaultGC\0";

/// Dynamic symbol for `XDefaultVisual`.
pub(crate) const SYM_X_DEFAULT_VISUAL: &str = "XDefaultVisual\0";

/// Dynamic symbol for `XDefaultDepth`.
pub(crate) const SYM_X_DEFAULT_DEPTH: &str = "XDefaultDepth\0";

/// Dynamic symbol for `XCreateImage`.
pub(crate) const SYM_X_CREATE_IMAGE: &str = "XCreateImage\0";

/// Dynamic symbol for `XPutImage`.
pub(crate) const SYM_X_PUT_IMAGE: &str = "XPutImage\0";

/// Dynamic symbol for `XFree`.
pub(crate) const SYM_X_FREE: &str = "XFree\0";

/// Dynamic symbol for `XSelectInput`.
pub(crate) const SYM_X_SELECT_INPUT: &str = "XSelectInput\0";

/// Dynamic symbol for `XInternAtom`.
pub(crate) const SYM_X_INTERN_ATOM: &str = "XInternAtom\0";

/// Dynamic symbol for `XSetWMProtocols`.
pub(crate) const SYM_X_SET_WM_PROTOCOLS: &str = "XSetWMProtocols\0";

/// Dynamic symbol for `XPending`.
pub(crate) const SYM_X_PENDING: &str = "XPending\0";

/// Dynamic symbol for `XNextEvent`.
pub(crate) const SYM_X_NEXT_EVENT: &str = "XNextEvent\0";

/// Dynamic symbol for `XLookupString`.
pub(crate) const SYM_X_LOOKUP_STRING: &str = "XLookupString\0";

/// Dynamic symbol for `XResourceManagerString`.
pub(crate) const SYM_X_RESOURCE_MANAGER_STRING: &str = "XResourceManagerString\0";

/// Dynamic symbol for `XCreateFontCursor`.
pub(crate) const SYM_X_CREATE_FONT_CURSOR: &str = "XCreateFontCursor\0";

/// Dynamic symbol for `XDefineCursor`.
pub(crate) const SYM_X_DEFINE_CURSOR: &str = "XDefineCursor\0";

/// Dynamic symbol for `XUndefineCursor`.
pub(crate) const SYM_X_UNDEFINE_CURSOR: &str = "XUndefineCursor\0";

/// Dynamic symbol for `XFreeCursor`.
pub(crate) const SYM_X_FREE_CURSOR: &str = "XFreeCursor\0";

/// Dynamic symbol for `XGrabPointer`.
pub(crate) const SYM_X_GRAB_POINTER: &str = "XGrabPointer\0";

/// Dynamic symbol for `XUngrabPointer`.
pub(crate) const SYM_X_UNGRAB_POINTER: &str = "XUngrabPointer\0";

/// Dynamic symbol for `XWarpPointer`.
pub(crate) const SYM_X_WARP_POINTER: &str = "XWarpPointer\0";

/// X11 `GrabModeAsync` constant (`1`) used by `XGrabPointer`.
pub(crate) const X11_GRAB_MODE_ASYNC: i32 = 1;

/// X11 `CurrentTime` timestamp sentinel (`0`).
pub(crate) const X11_CURRENT_TIME: u64 = 0;

/// X11 `ButtonPressMask | ButtonReleaseMask | PointerMotionMask` mask for `XGrabPointer`.
pub(crate) const X11_POINTER_GRAB_MASK: u32 = (1 << 2) | (1 << 3) | (1 << 6);

/// X11 standard cursor font glyph ID for `XC_circle` / forbidden indicator.
pub(crate) const X11_XC_CIRCLE: u32 = 24;

/// X11 standard cursor font glyph ID for `XC_crosshair`.
pub(crate) const X11_XC_CROSSHAIR: u32 = 34;

/// X11 standard cursor font glyph ID for `XC_fleur` (4-way move / grab).
pub(crate) const X11_XC_FLEUR: u32 = 52;

/// X11 standard cursor font glyph ID for `XC_hand1` (open grab hand).
pub(crate) const X11_XC_HAND1: u32 = 58;

/// X11 standard cursor font glyph ID for `XC_hand2` (pointing hand).
pub(crate) const X11_XC_HAND2: u32 = 60;

/// X11 standard cursor font glyph ID for `XC_left_side` (west-edge resize).
pub(crate) const X11_XC_LEFT_SIDE: u32 = 70;

/// X11 standard cursor font glyph ID for `XC_right_side` (east-edge resize).
pub(crate) const X11_XC_RIGHT_SIDE: u32 = 96;

/// X11 standard cursor font glyph ID for `XC_sb_h_double_arrow` (horizontal resize).
pub(crate) const X11_XC_SB_H_DOUBLE_ARROW: u32 = 108;

/// X11 standard cursor font glyph ID for `XC_sb_v_double_arrow` (vertical resize).
pub(crate) const X11_XC_SB_V_DOUBLE_ARROW: u32 = 116;

/// X11 standard cursor font glyph ID for `XC_xterm` (text I-beam).
pub(crate) const X11_XC_XTERM: u32 = 152;

/// Dynamic symbol for `wl_display_connect`.
pub(crate) const SYM_WL_DISPLAY_CONNECT: &str = "wl_display_connect\0";

/// ICCCM atom name for window manager close requests.
pub(crate) const ATOM_WM_DELETE_WINDOW: &str = "WM_DELETE_WINDOW\0";

/// Environment variable names inspected for HiDPI scale overrides on Linux.
pub(crate) const LINUX_DPI_ENV_VARS: [&str; 3] =
    ["EUV_SCALE_FACTOR", "GDK_SCALE", "QT_SCALE_FACTOR"];

/// Xrdb resource key specifying logical DPI on Linux X11 desktops.
pub(crate) const XFT_DPI_PREFIX: &str = "Xft.dpi:";

/// Standard 96 DPI baseline for X11 scale conversion.
pub(crate) const X11_DEFAULT_DPI: f32 = 96.0;

/// POSIX `RTLD_LAZY` flag for `dlopen`.
pub(crate) const RTLD_LAZY: i32 = 1;

/// X11 `ZPixmap` image format identifier.
pub(crate) const X11_Z_PIXMAP: i32 = 2;

/// Combined X11 input mask (`KeyPress | KeyRelease | ButtonPress | ButtonRelease | PointerMotion | Exposure | VisibilityChange | StructureNotify | FocusChange`).
pub(crate) const X11_EVENT_MASK: isize = 0x0023_804F;

/// X11 `KeyPress` event type.
pub(crate) const X11_KEY_PRESS: i32 = 2;

/// X11 `KeyRelease` event type.
pub(crate) const X11_KEY_RELEASE: i32 = 3;

/// X11 `ButtonPress` event type.
pub(crate) const X11_BUTTON_PRESS: i32 = 4;

/// X11 `ButtonRelease` event type.
pub(crate) const X11_BUTTON_RELEASE: i32 = 5;

/// X11 `MotionNotify` event type.
pub(crate) const X11_MOTION_NOTIFY: i32 = 6;

/// X11 `FocusIn` event type.
pub(crate) const X11_FOCUS_IN: i32 = 9;

/// X11 `FocusOut` event type.
pub(crate) const X11_FOCUS_OUT: i32 = 10;

/// X11 `Expose` event type.
pub(crate) const X11_EXPOSE: i32 = 12;

/// X11 `DestroyNotify` event type.
pub(crate) const X11_DESTROY_NOTIFY: i32 = 17;

/// X11 `UnmapNotify` event type.
pub(crate) const X11_UNMAP_NOTIFY: i32 = 18;

/// X11 `MapNotify` event type.
pub(crate) const X11_MAP_NOTIFY: i32 = 19;

/// X11 `ConfigureNotify` event type.
pub(crate) const X11_CONFIGURE_NOTIFY: i32 = 22;

/// X11 `ClientMessage` event type.
pub(crate) const X11_CLIENT_MESSAGE: i32 = 33;

/// X11 modifier mask for Shift.
pub(crate) const X11_SHIFT_MASK: u32 = 1;

/// X11 modifier mask for Control.
pub(crate) const X11_CTRL_MASK: u32 = 4;

/// X11 modifier mask for Alt (`Mod1`).
pub(crate) const X11_ALT_MASK: u32 = 8;

/// X11 modifier mask for Super/Meta (`Mod4`).
pub(crate) const X11_META_MASK: u32 = 64;

/// Error message when neither Wayland nor X11 display server is reachable.
pub(crate) const ERR_LINUX_NO_DISPLAY: &str = "neither X11 nor Wayland display server available";

/// Dynamic symbol for `wl_display_get_error`.
pub(crate) const SYM_WL_DISPLAY_GET_ERROR: &str = "wl_display_get_error\0";

/// Dynamic symbol for `wl_proxy_marshal_flags`.
pub(crate) const SYM_WL_PROXY_MARSHAL_FLAGS: &str = "wl_proxy_marshal_flags\0";

/// Dynamic symbol for `wl_proxy_add_listener`.
pub(crate) const SYM_WL_PROXY_ADD_LISTENER: &str = "wl_proxy_add_listener\0";

/// Dynamic symbol for `wl_proxy_destroy`.
pub(crate) const SYM_WL_PROXY_DESTROY: &str = "wl_proxy_destroy\0";

/// Dynamic symbol for `wl_proxy_get_version`.
pub(crate) const SYM_WL_PROXY_GET_VERSION: &str = "wl_proxy_get_version\0";

/// Exported Wayland protocol descriptor symbol for `wl_registry_interface`.
pub(crate) const SYM_WL_REGISTRY_INTERFACE: &str = "wl_registry_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_compositor_interface`.
pub(crate) const SYM_WL_COMPOSITOR_INTERFACE: &str = "wl_compositor_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_surface_interface`.
pub(crate) const SYM_WL_SURFACE_INTERFACE: &str = "wl_surface_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_shm_interface`.
pub(crate) const SYM_WL_SHM_INTERFACE: &str = "wl_shm_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_shm_pool_interface`.
pub(crate) const SYM_WL_SHM_POOL_INTERFACE: &str = "wl_shm_pool_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_buffer_interface`.
pub(crate) const SYM_WL_BUFFER_INTERFACE: &str = "wl_buffer_interface\0";

/// Dynamic symbol for `vkCreateXlibSurfaceKHR` in `libvulkan.so.1`.
pub(crate) const SYM_VK_CREATE_XLIB_SURFACE: &str = "vkCreateXlibSurfaceKHR\0";

/// Dynamic libc symbol for anonymous Linux shared memory (`memfd_create`).
pub(crate) const SYM_MEMFD_CREATE: &str = "memfd_create\0";

/// Wayland registry global interface name for `wl_compositor`.
pub(crate) const WL_IFACE_COMPOSITOR: &str = "wl_compositor";

/// Wayland registry global interface name for `wl_shm`.
pub(crate) const WL_IFACE_SHM: &str = "wl_shm";

/// Wayland registry global interface name for `xdg_wm_base`.
pub(crate) const WL_IFACE_XDG_WM_BASE: &str = "xdg_wm_base";

/// Null-terminated Wayland interface name for `xdg_wm_base`.
pub(crate) const WL_C_IFACE_XDG_WM_BASE: &str = "xdg_wm_base\0";

/// Null-terminated Wayland interface name for `xdg_surface`.
pub(crate) const WL_C_IFACE_XDG_SURFACE: &str = "xdg_surface\0";

/// Null-terminated Wayland interface name for `xdg_toplevel`.
pub(crate) const WL_C_IFACE_XDG_TOPLEVEL: &str = "xdg_toplevel\0";

/// Null-terminated Wayland message name for `destroy`.
pub(crate) const WL_C_MSG_DESTROY: &str = "destroy\0";

/// Null-terminated Wayland message name for `create_positioner`.
pub(crate) const WL_C_MSG_CREATE_POSITIONER: &str = "create_positioner\0";

/// Null-terminated Wayland message name for `get_xdg_surface`.
pub(crate) const WL_C_MSG_GET_XDG_SURFACE: &str = "get_xdg_surface\0";

/// Null-terminated Wayland message name for `pong`.
pub(crate) const WL_C_MSG_PONG: &str = "pong\0";

/// Null-terminated Wayland message name for `ping`.
pub(crate) const WL_C_MSG_PING: &str = "ping\0";

/// Null-terminated Wayland message name for `get_toplevel`.
pub(crate) const WL_C_MSG_GET_TOPLEVEL: &str = "get_toplevel\0";

/// Null-terminated Wayland message name for `get_popup`.
pub(crate) const WL_C_MSG_GET_POPUP: &str = "get_popup\0";

/// Null-terminated Wayland message name for `set_window_geometry`.
pub(crate) const WL_C_MSG_SET_WINDOW_GEOMETRY: &str = "set_window_geometry\0";

/// Null-terminated Wayland message name for `ack_configure`.
pub(crate) const WL_C_MSG_ACK_CONFIGURE: &str = "ack_configure\0";

/// Null-terminated Wayland message name for `configure`.
pub(crate) const WL_C_MSG_CONFIGURE: &str = "configure\0";

/// Null-terminated Wayland message name for `set_parent`.
pub(crate) const WL_C_MSG_SET_PARENT: &str = "set_parent\0";

/// Null-terminated Wayland message name for `set_title`.
pub(crate) const WL_C_MSG_SET_TITLE: &str = "set_title\0";

/// Null-terminated Wayland message name for `set_app_id`.
pub(crate) const WL_C_MSG_SET_APP_ID: &str = "set_app_id\0";

/// Null-terminated Wayland message name for `show_window_menu`.
pub(crate) const WL_C_MSG_SHOW_WINDOW_MENU: &str = "show_window_menu\0";

/// Null-terminated Wayland message name for `move`.
pub(crate) const WL_C_MSG_MOVE: &str = "move\0";

/// Null-terminated Wayland message name for `resize`.
pub(crate) const WL_C_MSG_RESIZE: &str = "resize\0";

/// Null-terminated Wayland message name for `set_max_size`.
pub(crate) const WL_C_MSG_SET_MAX_SIZE: &str = "set_max_size\0";

/// Null-terminated Wayland message name for `set_min_size`.
pub(crate) const WL_C_MSG_SET_MIN_SIZE: &str = "set_min_size\0";

/// Null-terminated Wayland message name for `set_maximized`.
pub(crate) const WL_C_MSG_SET_MAXIMIZED: &str = "set_maximized\0";

/// Null-terminated Wayland message name for `unset_maximized`.
pub(crate) const WL_C_MSG_UNSET_MAXIMIZED: &str = "unset_maximized\0";

/// Null-terminated Wayland message name for `set_fullscreen`.
pub(crate) const WL_C_MSG_SET_FULLSCREEN: &str = "set_fullscreen\0";

/// Null-terminated Wayland message name for `unset_fullscreen`.
pub(crate) const WL_C_MSG_UNSET_FULLSCREEN: &str = "unset_fullscreen\0";

/// Null-terminated Wayland message name for `set_minimized`.
pub(crate) const WL_C_MSG_SET_MINIMIZED: &str = "set_minimized\0";

/// Null-terminated Wayland message name for `close`.
pub(crate) const WL_C_MSG_CLOSE: &str = "close\0";

/// Null-terminated Wayland empty message signature.
pub(crate) const WL_C_SIG_EMPTY: &str = "\0";

/// Null-terminated Wayland `n` signature.
pub(crate) const WL_C_SIG_N: &str = "n\0";

/// Null-terminated Wayland `no` signature.
pub(crate) const WL_C_SIG_NO: &str = "no\0";

/// Null-terminated Wayland `u` signature.
pub(crate) const WL_C_SIG_U: &str = "u\0";

/// Null-terminated Wayland `n?oo` signature.
pub(crate) const WL_C_SIG_N_OPT_OO: &str = "n?oo\0";

/// Null-terminated Wayland `iiii` signature.
pub(crate) const WL_C_SIG_IIII: &str = "iiii\0";

/// Null-terminated Wayland `?o` signature.
pub(crate) const WL_C_SIG_OPT_O: &str = "?o\0";

/// Null-terminated Wayland `s` signature.
pub(crate) const WL_C_SIG_S: &str = "s\0";

/// Null-terminated Wayland `ouii` signature.
pub(crate) const WL_C_SIG_OUII: &str = "ouii\0";

/// Null-terminated Wayland `ou` signature.
pub(crate) const WL_C_SIG_OU: &str = "ou\0";

/// Null-terminated Wayland `ouu` signature.
pub(crate) const WL_C_SIG_OUU: &str = "ouu\0";

/// Null-terminated Wayland `ii` signature.
pub(crate) const WL_C_SIG_II: &str = "ii\0";

/// Null-terminated Wayland `iia` signature.
pub(crate) const WL_C_SIG_IIA: &str = "iia\0";

/// Wayland `xdg_wm_base.get_xdg_surface` request opcode.
pub(crate) const XDG_WM_BASE_OPCODE_GET_XDG_SURFACE: u32 = 2;

/// Wayland `xdg_wm_base.pong` request opcode.
pub(crate) const XDG_WM_BASE_OPCODE_PONG: u32 = 3;

/// Wayland `xdg_surface.destroy` request opcode.
pub(crate) const XDG_SURFACE_OPCODE_DESTROY: u32 = 0;

/// Wayland `xdg_surface.get_toplevel` request opcode.
pub(crate) const XDG_SURFACE_OPCODE_GET_TOPLEVEL: u32 = 1;

/// Wayland `xdg_surface.ack_configure` request opcode.
pub(crate) const XDG_SURFACE_OPCODE_ACK_CONFIGURE: u32 = 4;

/// Wayland `xdg_toplevel.destroy` request opcode.
pub(crate) const XDG_TOPLEVEL_OPCODE_DESTROY: u32 = 0;

/// Wayland `xdg_toplevel.set_title` request opcode.
pub(crate) const XDG_TOPLEVEL_OPCODE_SET_TITLE: u32 = 2;

/// Anonymous `memfd_create` buffer name for Wayland software presentation.
pub(crate) const WL_MEMFD_NAME: &str = "euv-wayland-shm\0";

/// Fallback `/dev/shm` directory prefix when `memfd_create` is unavailable.
pub(crate) const LINUX_DEV_SHM_PREFIX: &str = "/dev/shm/euv-wl-shm";

/// Wayland `wl_display.get_registry` request opcode.
pub(crate) const WL_OPCODE_DISPLAY_GET_REGISTRY: u32 = 1;

/// Wayland `wl_registry.bind` request opcode.
pub(crate) const WL_OPCODE_REGISTRY_BIND: u32 = 0;

/// Wayland `wl_compositor.create_surface` request opcode.
pub(crate) const WL_OPCODE_COMPOSITOR_CREATE_SURFACE: u32 = 0;

/// Wayland `wl_shm.create_pool` request opcode.
pub(crate) const WL_OPCODE_SHM_CREATE_POOL: u32 = 0;

/// Wayland `wl_shm_pool.create_buffer` request opcode.
pub(crate) const WL_OPCODE_SHM_POOL_CREATE_BUFFER: u32 = 0;

/// Wayland `wl_shm_pool.destroy` request opcode.
pub(crate) const WL_OPCODE_SHM_POOL_DESTROY: u32 = 1;

/// Wayland `wl_buffer.destroy` request opcode.
pub(crate) const WL_OPCODE_BUFFER_DESTROY: u32 = 0;

/// Wayland `wl_surface.attach` request opcode.
pub(crate) const WL_OPCODE_SURFACE_ATTACH: u32 = 1;

/// Wayland `wl_surface.damage` request opcode (surface version < 4 fallback).
pub(crate) const WL_OPCODE_SURFACE_DAMAGE: u32 = 2;

/// Wayland `wl_surface.commit` request opcode.
pub(crate) const WL_OPCODE_SURFACE_COMMIT: u32 = 6;

/// Wayland `wl_surface.set_buffer_scale` request opcode (surface version >= 3).
pub(crate) const WL_OPCODE_SURFACE_SET_BUFFER_SCALE: u32 = 8;

/// Wayland `wl_surface.damage_buffer` request opcode (surface version >= 4).
pub(crate) const WL_OPCODE_SURFACE_DAMAGE_BUFFER: u32 = 9;

/// Minimum `wl_surface` interface version required for `wl_surface.set_buffer_scale`.
pub(crate) const WL_SURFACE_BUFFER_SCALE_MIN_VERSION: u32 = 3;

/// Wayland `WL_MARSHAL_FLAG_DESTROY` flag destroying a client proxy on marshal.
pub(crate) const WL_MARSHAL_FLAG_DESTROY: u32 = 1;

/// Maximum `wl_compositor` protocol version bound for `wl_surface.damage_buffer` support.
pub(crate) const WL_COMPOSITOR_MAX_VERSION: u32 = 4;

/// Maximum `wl_shm` protocol version bound for software pool creation.
pub(crate) const WL_SHM_MAX_VERSION: u32 = 1;

/// POSIX `PROT_READ | PROT_WRITE` protection mask for `mmap`.
pub(crate) const LINUX_MMAP_PROT_RW: i32 = 3;

/// POSIX `MAP_SHARED` flag for `mmap`.
pub(crate) const LINUX_MMAP_SHARED: i32 = 1;

/// Linux `MFD_CLOEXEC` flag for `memfd_create`.
pub(crate) const LINUX_MFD_CLOEXEC: u32 = 1;

/// POSIX `O_RDWR | O_CREAT | O_EXCL | O_CLOEXEC` open flags on Linux (`2 | 64 | 128 | 524288`).
pub(crate) const LINUX_SHM_OPEN_FLAGS: i32 = 524_482;

/// POSIX file mode `0o600` for fallback `/dev/shm` files.
pub(crate) const LINUX_SHM_FILE_MODE: u32 = 0o600;

/// Number of double-buffered Wayland `wl_shm` slots per window.
pub(crate) const WL_SHM_SLOT_COUNT: usize = 2;

/// Error message when Wayland software presentation lacks a live display, surface, or `wl_shm` global.
pub(crate) const ERR_LINUX_WL_SURFACE_MISSING: &str =
    "wayland software presentation missing wl_display, wl_surface, or wl_shm";

/// Error message when POSIX shared-memory allocation (`memfd_create` / `mmap`) fails.
pub(crate) const ERR_LINUX_WL_SHM_ALLOC: &str = "failed to allocate Wayland wl_shm memory mapping";

/// Error message when `wl_shm_pool` or `wl_buffer` creation fails.
pub(crate) const ERR_LINUX_WL_BUFFER_CREATE: &str =
    "failed to create Wayland wl_shm_pool or wl_buffer";

/// Error message when all double-buffered Wayland shm slots are still busy awaiting `wl_buffer.release`.
pub(crate) const ERR_LINUX_WL_NO_FREE_BUFFER: &str =
    "no free Wayland wl_shm buffer slot available (all buffers busy)";

/// Error message when `wl_display_flush` or `wl_display_get_error` reports a compositor failure.
pub(crate) const ERR_LINUX_WL_DISPLAY_FLUSH: &str =
    "wayland surface commit or wl_display_flush failed";

/// Error message when framebuffer pixel dimensions or backing slice are invalid for presentation.
pub(crate) const ERR_LINUX_INVALID_FRAMEBUFFER: &str =
    "invalid framebuffer dimensions or truncated pixel buffer";

/// Error message when X11 presentation lacks a valid `Display*`, `Window`, `GC`, or `Visual*`.
pub(crate) const ERR_LINUX_X11_SURFACE_MISSING: &str =
    "X11 presentation missing Display, Window, GC, Visual, or XPutImage symbols";

/// Error message when direct GPU presentation is requested without available Vulkan WSI surface support.
pub(crate) const ERR_LINUX_GPU_DIRECT_UNAVAILABLE: &str =
    "Linux direct GPU presentation requires active Vulkan WSI or EGL/GLES3 surface support";

/// Error message when Linux dynamic EGL/GLES3 initialization or swap fails.
pub(crate) const ERR_LINUX_EGL_UNAVAILABLE: &str =
    "Linux dynamic libEGL.so.1 / libGLESv2.so.2 presentation unavailable";

/// Error message when Linux EGL reports a lost surface, native window, or context requiring surface recreation.
pub(crate) const ERR_LINUX_EGL_DEVICE_LOST: &str =
    "Linux EGL surface or context lost; recreation required";

/// EGL error code indicating the underlying native window is no longer valid (`EGL_BAD_NATIVE_WINDOW`).
pub(crate) const EGL_BAD_NATIVE_WINDOW: u32 = 0x300B;

/// EGL error code indicating the `EGLSurface` is no longer valid (`EGL_BAD_SURFACE`).
pub(crate) const EGL_BAD_SURFACE: u32 = 0x300D;

/// EGL error code indicating the EGL context was lost (`EGL_CONTEXT_LOST`).
pub(crate) const EGL_CONTEXT_LOST: u32 = 0x300E;

/// Shared library name for dynamic EGL loading on Linux.
pub(crate) const LINUX_LIB_EGL: &str = "libEGL.so.1\0";

/// Shared library name for dynamic OpenGL ES 3 loading on Linux.
pub(crate) const LINUX_LIB_GLESV2: &str = "libGLESv2.so.2\0";

/// Shared library name for dynamic Wayland EGL window bindings on Linux.
pub(crate) const LINUX_LIB_WAYLAND_EGL: &str = "libwayland-egl.so.1\0";

/// Dynamic Xlib symbol returning the underlying socket file descriptor for `poll()`.
pub(crate) const SYM_X_CONNECTION_NUMBER: &str = "XConnectionNumber\0";

/// Dynamic Xlib symbol installing a process-wide non-fatal X11 protocol error handler (`XSetErrorHandler`).
pub(crate) const SYM_X_SET_ERROR_HANDLER: &str = "XSetErrorHandler\0";

/// Maximum safe 2D GLES/EGL surface and texture dimension clamped across Linux X11 and Wayland drivers.
pub(crate) const LINUX_GLES_MAX_TEXTURE_DIM: u32 = 16_384;

/// Dynamic Wayland symbol returning the compositor socket file descriptor for `poll()`.
pub(crate) const SYM_WL_DISPLAY_GET_FD: &str = "wl_display_get_fd\0";

/// Dynamic Wayland symbol preparing a thread-safe `poll()` read on `wl_display`.
pub(crate) const SYM_WL_DISPLAY_PREPARE_READ: &str = "wl_display_prepare_read\0";

/// Dynamic Wayland symbol reading events from the Wayland socket after `poll()`.
pub(crate) const SYM_WL_DISPLAY_READ_EVENTS: &str = "wl_display_read_events\0";

/// Dynamic Wayland symbol canceling a prepared read when `poll()` woke on another fd.
pub(crate) const SYM_WL_DISPLAY_CANCEL_READ: &str = "wl_display_cancel_read\0";

/// Exported Wayland protocol descriptor symbol for `wl_callback_interface`.
pub(crate) const SYM_WL_CALLBACK_INTERFACE: &str = "wl_callback_interface\0";

/// Wayland `wl_surface.frame` request opcode (`3`) for compositor VSync pacing.
pub(crate) const WL_OPCODE_SURFACE_FRAME: u32 = 3;

/// POSIX `POLLIN` event bit (`0x0001`).
pub(crate) const LINUX_POLLIN: i16 = 0x0001;
/// Throttle interval in milliseconds for polling Linux desktop theme changes.
pub(crate) const LINUX_SYSTEM_POLL_INTERVAL_MS: u64 = 500;

/// Linux `O_NONBLOCK | O_CLOEXEC` flags (`0x0008_0800`) for `pipe2`.
pub(crate) const LINUX_PIPE_NONBLOCK_CLOEXEC: i32 = 0x0008_0800;

/// Dynamic EGL symbol `eglGetDisplay`.
pub(crate) const SYM_EGL_GET_DISPLAY: &str = "eglGetDisplay\0";

/// Dynamic EGL symbol `eglInitialize`.
pub(crate) const SYM_EGL_INITIALIZE: &str = "eglInitialize\0";

/// Dynamic EGL symbol `eglBindAPI`.
pub(crate) const SYM_EGL_BIND_API: &str = "eglBindAPI\0";

/// Dynamic EGL symbol `eglChooseConfig`.
pub(crate) const SYM_EGL_CHOOSE_CONFIG: &str = "eglChooseConfig\0";

/// Dynamic EGL symbol `eglCreateContext`.
pub(crate) const SYM_EGL_CREATE_CONTEXT: &str = "eglCreateContext\0";

/// Dynamic EGL symbol `eglCreateWindowSurface`.
pub(crate) const SYM_EGL_CREATE_WINDOW_SURFACE: &str = "eglCreateWindowSurface\0";

/// Dynamic EGL symbol `eglMakeCurrent`.
pub(crate) const SYM_EGL_MAKE_CURRENT: &str = "eglMakeCurrent\0";

/// Dynamic EGL symbol `eglSwapInterval`.
pub(crate) const SYM_EGL_SWAP_INTERVAL: &str = "eglSwapInterval\0";

/// Dynamic EGL symbol `eglSwapBuffers`.
pub(crate) const SYM_EGL_SWAP_BUFFERS: &str = "eglSwapBuffers\0";

/// Dynamic EGL symbol `eglGetError`.
pub(crate) const SYM_EGL_GET_ERROR: &str = "eglGetError\0";

/// Dynamic EGL symbol `eglDestroySurface`.
pub(crate) const SYM_EGL_DESTROY_SURFACE: &str = "eglDestroySurface\0";

/// Dynamic EGL symbol `eglDestroyContext`.
pub(crate) const SYM_EGL_DESTROY_CONTEXT: &str = "eglDestroyContext\0";

/// Dynamic EGL symbol `eglTerminate`.
pub(crate) const SYM_EGL_TERMINATE: &str = "eglTerminate\0";

/// Dynamic Wayland-EGL symbol `wl_egl_window_create`.
pub(crate) const SYM_WL_EGL_WINDOW_CREATE: &str = "wl_egl_window_create\0";

/// Dynamic Wayland-EGL symbol `wl_egl_window_resize`.
pub(crate) const SYM_WL_EGL_WINDOW_RESIZE: &str = "wl_egl_window_resize\0";

/// Dynamic Wayland-EGL symbol `wl_egl_window_destroy`.
pub(crate) const SYM_WL_EGL_WINDOW_DESTROY: &str = "wl_egl_window_destroy\0";

/// Dynamic GLES3 symbol `glCreateShader`.
pub(crate) const SYM_GL_CREATE_SHADER: &str = "glCreateShader\0";

/// Dynamic GLES3 symbol `glShaderSource`.
pub(crate) const SYM_GL_SHADER_SOURCE: &str = "glShaderSource\0";

/// Dynamic GLES3 symbol `glCompileShader`.
pub(crate) const SYM_GL_COMPILE_SHADER: &str = "glCompileShader\0";

/// Dynamic GLES3 symbol `glGetShaderiv`.
pub(crate) const SYM_GL_GET_SHADERIV: &str = "glGetShaderiv\0";

/// Dynamic GLES3 symbol `glDeleteShader`.
pub(crate) const SYM_GL_DELETE_SHADER: &str = "glDeleteShader\0";

/// Dynamic GLES3 symbol `glCreateProgram`.
pub(crate) const SYM_GL_CREATE_PROGRAM: &str = "glCreateProgram\0";

/// Dynamic GLES3 symbol `glAttachShader`.
pub(crate) const SYM_GL_ATTACH_SHADER: &str = "glAttachShader\0";

/// Dynamic GLES3 symbol `glLinkProgram`.
pub(crate) const SYM_GL_LINK_PROGRAM: &str = "glLinkProgram\0";

/// Dynamic GLES3 symbol `glGetProgramiv`.
pub(crate) const SYM_GL_GET_PROGRAMIV: &str = "glGetProgramiv\0";

/// Dynamic GLES3 symbol `glDeleteProgram`.
pub(crate) const SYM_GL_DELETE_PROGRAM: &str = "glDeleteProgram\0";

/// Dynamic GLES3 symbol `glUseProgram`.
pub(crate) const SYM_GL_USE_PROGRAM: &str = "glUseProgram\0";

/// Dynamic GLES3 symbol `glGetUniformLocation`.
pub(crate) const SYM_GL_GET_UNIFORM_LOCATION: &str = "glGetUniformLocation\0";

/// Dynamic GLES3 symbol `glUniform1i`.
pub(crate) const SYM_GL_UNIFORM1I: &str = "glUniform1i\0";

/// Dynamic GLES3 symbol `glUniform2f`.
pub(crate) const SYM_GL_UNIFORM2F: &str = "glUniform2f\0";

/// Dynamic GLES3 symbol `glGenVertexArrays`.
pub(crate) const SYM_GL_GEN_VERTEX_ARRAYS: &str = "glGenVertexArrays\0";

/// Dynamic GLES3 symbol `glBindVertexArray`.
pub(crate) const SYM_GL_BIND_VERTEX_ARRAY: &str = "glBindVertexArray\0";

/// Dynamic GLES3 symbol `glDeleteVertexArrays`.
pub(crate) const SYM_GL_DELETE_VERTEX_ARRAYS: &str = "glDeleteVertexArrays\0";

/// Dynamic GLES3 symbol `glGenBuffers`.
pub(crate) const SYM_GL_GEN_BUFFERS: &str = "glGenBuffers\0";

/// Dynamic GLES3 symbol `glBindBuffer`.
pub(crate) const SYM_GL_BIND_BUFFER: &str = "glBindBuffer\0";

/// Dynamic GLES3 symbol `glBufferData`.
pub(crate) const SYM_GL_BUFFER_DATA: &str = "glBufferData\0";

/// Dynamic GLES3 symbol `glBufferSubData`.
pub(crate) const SYM_GL_BUFFER_SUB_DATA: &str = "glBufferSubData\0";

/// Dynamic GLES3 symbol `glDeleteBuffers`.
pub(crate) const SYM_GL_DELETE_BUFFERS: &str = "glDeleteBuffers\0";

/// Dynamic GLES3 symbol `glEnableVertexAttribArray`.
pub(crate) const SYM_GL_ENABLE_VERTEX_ATTRIB_ARRAY: &str = "glEnableVertexAttribArray\0";

/// Dynamic GLES3 symbol `glVertexAttribPointer`.
pub(crate) const SYM_GL_VERTEX_ATTRIB_POINTER: &str = "glVertexAttribPointer\0";

/// Dynamic GLES3 symbol `glVertexAttribIPointer`.
pub(crate) const SYM_GL_VERTEX_ATTRIB_IPOINTER: &str = "glVertexAttribIPointer\0";

/// Dynamic GLES3 symbol `glVertexAttribDivisor`.
pub(crate) const SYM_GL_VERTEX_ATTRIB_DIVISOR: &str = "glVertexAttribDivisor\0";

/// Dynamic GLES3 symbol `glGenTextures`.
pub(crate) const SYM_GL_GEN_TEXTURES: &str = "glGenTextures\0";

/// Dynamic GLES3 symbol `glBindTexture`.
pub(crate) const SYM_GL_BIND_TEXTURE: &str = "glBindTexture\0";

/// Dynamic GLES3 symbol `glTexParameteri`.
pub(crate) const SYM_GL_TEX_PARAMETERI: &str = "glTexParameteri\0";

/// Dynamic GLES3 symbol `glTexStorage2D`.
pub(crate) const SYM_GL_TEX_STORAGE_2D: &str = "glTexStorage2D\0";

/// Dynamic GLES3 symbol `glTexImage2D`.
pub(crate) const SYM_GL_TEX_IMAGE_2D: &str = "glTexImage2D\0";

/// Dynamic GLES3 symbol `glTexSubImage2D`.
pub(crate) const SYM_GL_TEX_SUB_IMAGE_2D: &str = "glTexSubImage2D\0";

/// Dynamic GLES3 symbol `glDeleteTextures`.
pub(crate) const SYM_GL_DELETE_TEXTURES: &str = "glDeleteTextures\0";

/// Dynamic GLES3 symbol `glActiveTexture`.
pub(crate) const SYM_GL_ACTIVE_TEXTURE: &str = "glActiveTexture\0";

/// Dynamic GLES3 symbol `glPixelStorei`.
pub(crate) const SYM_GL_PIXEL_STOREI: &str = "glPixelStorei\0";

/// Dynamic GLES3 symbol `glViewport`.
pub(crate) const SYM_GL_VIEWPORT: &str = "glViewport\0";

/// Dynamic GLES3 symbol `glEnable`.
pub(crate) const SYM_GL_ENABLE: &str = "glEnable\0";

/// Dynamic GLES3 symbol `glDisable`.
pub(crate) const SYM_GL_DISABLE: &str = "glDisable\0";

/// Dynamic GLES3 symbol `glBlendFuncSeparate`.
pub(crate) const SYM_GL_BLEND_FUNC_SEPARATE: &str = "glBlendFuncSeparate\0";

/// Dynamic GLES3 symbol `glScissor`.
pub(crate) const SYM_GL_SCISSOR: &str = "glScissor\0";

/// Dynamic GLES3 symbol `glClearColor`.
pub(crate) const SYM_GL_CLEAR_COLOR: &str = "glClearColor\0";

/// Dynamic GLES3 symbol `glClear`.
pub(crate) const SYM_GL_CLEAR: &str = "glClear\0";

/// Dynamic GLES3 symbol `glDrawArraysInstanced`.
pub(crate) const SYM_GL_DRAW_ARRAYS_INSTANCED: &str = "glDrawArraysInstanced\0";

/// Dynamic GLES3 symbol `glDrawArrays`.
pub(crate) const SYM_GL_DRAW_ARRAYS: &str = "glDrawArrays\0";

/// Dynamic GLES3 symbol `glUniform4f`.
pub(crate) const SYM_GL_UNIFORM4F: &str = "glUniform4f\0";

/// Dynamic GLES3 symbol `glUniformMatrix4fv`.
pub(crate) const SYM_GL_UNIFORM_MATRIX4FV: &str = "glUniformMatrix4fv\0";

/// Dynamic GLES3 symbol `glGetIntegerv`.
pub(crate) const SYM_GL_GET_INTEGERV: &str = "glGetIntegerv\0";

/// Dynamic GLES3 symbol `glGenFramebuffers`.
pub(crate) const SYM_GL_GEN_FRAMEBUFFERS: &str = "glGenFramebuffers\0";

/// Dynamic GLES3 symbol `glBindFramebuffer`.
pub(crate) const SYM_GL_BIND_FRAMEBUFFER: &str = "glBindFramebuffer\0";

/// Dynamic GLES3 symbol `glFramebufferTexture2D`.
pub(crate) const SYM_GL_FRAMEBUFFER_TEXTURE_2D: &str = "glFramebufferTexture2D\0";

/// Dynamic GLES3 symbol `glDeleteFramebuffers`.
pub(crate) const SYM_GL_DELETE_FRAMEBUFFERS: &str = "glDeleteFramebuffers\0";

/// Dynamic GLES3 symbol `glGenRenderbuffers`.
pub(crate) const SYM_GL_GEN_RENDERBUFFERS: &str = "glGenRenderbuffers\0";

/// Dynamic GLES3 symbol `glBindRenderbuffer`.
pub(crate) const SYM_GL_BIND_RENDERBUFFER: &str = "glBindRenderbuffer\0";

/// Dynamic GLES3 symbol `glRenderbufferStorage`.
pub(crate) const SYM_GL_RENDERBUFFER_STORAGE: &str = "glRenderbufferStorage\0";

/// Dynamic GLES3 symbol `glFramebufferRenderbuffer`.
pub(crate) const SYM_GL_FRAMEBUFFER_RENDERBUFFER: &str = "glFramebufferRenderbuffer\0";

/// Dynamic GLES3 symbol `glDeleteRenderbuffers`.
pub(crate) const SYM_GL_DELETE_RENDERBUFFERS: &str = "glDeleteRenderbuffers\0";

/// Dynamic GLES3 symbol `glDepthMask`.
pub(crate) const SYM_GL_DEPTH_MASK: &str = "glDepthMask\0";

/// Dynamic GLES3 symbol `glDepthFunc`.
pub(crate) const SYM_GL_DEPTH_FUNC: &str = "glDepthFunc\0";

/// Dynamic GLES3 symbol `glClearDepthf`.
pub(crate) const SYM_GL_CLEAR_DEPTHF: &str = "glClearDepthf\0";

/// Dynamic GLES3 symbol `glDrawElementsInstanced`.
pub(crate) const SYM_GL_DRAW_ELEMENTS_INSTANCED: &str = "glDrawElementsInstanced\0";

/// Dynamic GLES3 symbol `glUniform4i`.
pub(crate) const SYM_GL_UNIFORM4I: &str = "glUniform4i\0";

/// Dynamic GLES3 symbol `glUniform4fv`.
pub(crate) const SYM_GL_UNIFORM4FV: &str = "glUniform4fv\0";

/// Dynamic GLES3 symbol `glDisableVertexAttribArray`.
pub(crate) const SYM_GL_DISABLE_VERTEX_ATTRIB_ARRAY: &str = "glDisableVertexAttribArray\0";

/// Dynamic GLES3 symbol `glVertexAttribI4ui`.
pub(crate) const SYM_GL_VERTEX_ATTRIB_I4UI: &str = "glVertexAttribI4ui\0";

/// Dynamic GLES3 symbol `glVertexAttrib4f`.
pub(crate) const SYM_GL_VERTEX_ATTRIB_4F: &str = "glVertexAttrib4f\0";

/// Dynamic GLES3 symbol `glProgramParameteri`.
pub(crate) const SYM_GL_PROGRAM_PARAMETERI: &str = "glProgramParameteri\0";

/// Dynamic GLES3 symbol `glGetProgramBinary`.
pub(crate) const SYM_GL_GET_PROGRAM_BINARY: &str = "glGetProgramBinary\0";

/// Dynamic GLES3 symbol `glProgramBinary`.
pub(crate) const SYM_GL_PROGRAM_BINARY: &str = "glProgramBinary\0";

/// Dynamic GLES3 symbol `glGetString`.
pub(crate) const SYM_GL_GET_STRING: &str = "glGetString\0";

/// GLSL ES3 PBR scene uniform `u_camera_pos_exposure`.
pub(crate) const LINUX_GL_PBR_UNIFORM_CAM_EXP: &str = "u_camera_pos_exposure\0";

/// GLSL ES3 PBR scene uniform `u_sky_zenith_agx`.
pub(crate) const LINUX_GL_PBR_UNIFORM_SKY_ZEN_AGX: &str = "u_sky_zenith_agx\0";

/// GLSL ES3 PBR scene uniform `u_ibl_sh[0]`.
pub(crate) const LINUX_GL_PBR_UNIFORM_IBL_SH: &str = "u_ibl_sh[0]\0";

/// GLSL ES3 PBR scene uniform `u_batch_params`.
pub(crate) const LINUX_GL_PBR_UNIFORM_BATCH_PARAMS: &str = "u_batch_params\0";

/// GLSL ES3 PBR scene uniform `u_draw_offsets`.
pub(crate) const LINUX_GL_PBR_UNIFORM_DRAW_OFFSETS: &str = "u_draw_offsets\0";

/// GLSL ES3 PBR scene uniform `u_morph_weights[0]`.
pub(crate) const LINUX_GL_PBR_UNIFORM_MORPH_WEIGHTS: &str = "u_morph_weights[0]\0";

/// GLSL ES3 PBR scene sampler uniform `u_tex_base`.
pub(crate) const LINUX_GL_PBR_UNIFORM_TEX_BASE: &str = "u_tex_base\0";

/// GLSL ES3 PBR scene sampler uniform `u_tex_mr`.
pub(crate) const LINUX_GL_PBR_UNIFORM_TEX_MR: &str = "u_tex_mr\0";

/// GLSL ES3 PBR scene sampler uniform `u_tex_normal`.
pub(crate) const LINUX_GL_PBR_UNIFORM_TEX_NORMAL: &str = "u_tex_normal\0";

/// GLSL ES3 PBR scene sampler uniform `u_tex_occ`.
pub(crate) const LINUX_GL_PBR_UNIFORM_TEX_OCC: &str = "u_tex_occ\0";

/// GLSL ES3 PBR scene sampler uniform `u_tex_emissive`.
pub(crate) const LINUX_GL_PBR_UNIFORM_TEX_EMISSIVE: &str = "u_tex_emissive\0";

/// GLSL ES3 PBR scene sampler uniform `u_bone_tex`.
pub(crate) const LINUX_GL_PBR_UNIFORM_BONE_TEX: &str = "u_bone_tex\0";

/// GLSL ES3 PBR scene sampler uniform `u_mat_tex`.
pub(crate) const LINUX_GL_PBR_UNIFORM_MAT_TEX: &str = "u_mat_tex\0";

/// GLSL ES3 PBR scene sampler uniform `u_light_tex`.
pub(crate) const LINUX_GL_PBR_UNIFORM_LIGHT_TEX: &str = "u_light_tex\0";

/// GLSL ES3 PBR scene sampler uniform `u_morph_tex`.
pub(crate) const LINUX_GL_PBR_UNIFORM_MORPH_TEX: &str = "u_morph_tex\0";

/// Persistent disk cache filename prefix for Linux GLES3 `glProgramBinary` blobs.
pub(crate) const LINUX_GL_PROG_CACHE_PREFIX: &str = "euv_gles3_pbr_";

/// Persistent disk cache filename suffix for Linux GLES3 `glProgramBinary` blobs.
pub(crate) const LINUX_GL_PROG_CACHE_SUFFIX: &str = ".glbin";

/// GLES3 `GL_ELEMENT_ARRAY_BUFFER`.
pub(crate) const LINUX_GL_ELEMENT_ARRAY_BUFFER: u32 = 0x8893;

/// GLES3 `GL_SHORT`.
pub(crate) const LINUX_GL_SHORT: u32 = 0x1402;

/// GLES3 `GL_UNSIGNED_SHORT`.
pub(crate) const LINUX_GL_UNSIGNED_SHORT: u32 = 0x1403;

/// GLES3 `GL_RGBA32F`.
pub(crate) const LINUX_GL_RGBA32F: u32 = 0x8814;

/// GLES3 `GL_NEAREST`.
pub(crate) const LINUX_GL_NEAREST: i32 = 0x2600;

/// GLES3 `GL_LINEAR_MIPMAP_LINEAR`.
pub(crate) const LINUX_GL_LINEAR_MIPMAP_LINEAR: i32 = 0x2703;

/// GLES3 `GL_REPEAT`.
pub(crate) const LINUX_GL_REPEAT: i32 = 0x2901;

/// GLES3 `GL_TEXTURE_BASE_LEVEL`.
pub(crate) const LINUX_GL_TEXTURE_BASE_LEVEL: u32 = 0x813C;

/// GLES3 `GL_TEXTURE_MAX_LEVEL`.
pub(crate) const LINUX_GL_TEXTURE_MAX_LEVEL: u32 = 0x813D;

/// GLES3 `GL_PROGRAM_BINARY_RETRIEVABLE_HINT`.
pub(crate) const LINUX_GL_PROGRAM_BINARY_RETRIEVABLE_HINT: u32 = 0x8257;

/// GLES3 `GL_PROGRAM_BINARY_LENGTH`.
pub(crate) const LINUX_GL_PROGRAM_BINARY_LENGTH: u32 = 0x8741;

/// GLES3 `GL_RENDERER`.
pub(crate) const LINUX_GL_RENDERER: u32 = 0x1F01;

/// GLES3 `GL_VERSION`.
pub(crate) const LINUX_GL_VERSION: u32 = 0x1F02;

/// GLSL ES3 scene uniform `u_wake_tex`.
pub(crate) const LINUX_GL_UNIFORM_WAKE_TEX: &str = "u_wake_tex\0";

/// GLSL ES3 scene uniform `u_time_agit_hor_aspect`.
pub(crate) const LINUX_GL_UNIFORM_OCEAN_TIME: &str = "u_time_agit_hor_aspect\0";

/// GLSL ES3 scene uniform `u_roll_boat_uv`.
pub(crate) const LINUX_GL_UNIFORM_OCEAN_ROLL: &str = "u_roll_boat_uv\0";

/// GLSL ES3 scene uniform `u_sun_dir_wake`.
pub(crate) const LINUX_GL_UNIFORM_OCEAN_SUN: &str = "u_sun_dir_wake\0";

/// GLSL ES3 scene uniform `u_camera_pos`.
pub(crate) const LINUX_GL_UNIFORM_CAM_POS: &str = "u_camera_pos\0";

/// GLSL ES3 scene uniform `u_sun_dir_fog`.
pub(crate) const LINUX_GL_UNIFORM_SUN_FOG: &str = "u_sun_dir_fog\0";

/// GLSL ES3 scene uniform `u_sun_color_ambient`.
pub(crate) const LINUX_GL_UNIFORM_SUN_COL: &str = "u_sun_color_ambient\0";

/// GLSL ES3 scene uniform `u_sky_horizon_tod`.
pub(crate) const LINUX_GL_UNIFORM_SKY_HOR: &str = "u_sky_horizon_tod\0";

/// GLSL ES3 scene uniform `u_sky_zenith_aspect`.
pub(crate) const LINUX_GL_UNIFORM_SKY_ZEN: &str = "u_sky_zenith_aspect\0";

/// GLSL ES3 scene uniform `u_view_proj`.
pub(crate) const LINUX_GL_UNIFORM_VIEW_PROJ: &str = "u_view_proj\0";

/// GLSL ES3 uniform name `u_viewport`.
pub(crate) const LINUX_GL_UNIFORM_VIEWPORT: &str = "u_viewport\0";

/// GLSL ES3 uniform name `u_scroll_offset`.
pub(crate) const LINUX_GL_UNIFORM_SCROLL_OFFSET: &str = "u_scroll_offset\0";

/// GLSL ES3 sampler uniform `u_glyph_r8`.
pub(crate) const LINUX_GL_UNIFORM_GLYPH_R8: &str = "u_glyph_r8\0";

/// GLSL ES3 sampler uniform `u_glyph_rgba8`.
pub(crate) const LINUX_GL_UNIFORM_GLYPH_RGBA8: &str = "u_glyph_rgba8\0";

/// GLSL ES3 sampler uniform `u_image_tex`.
pub(crate) const LINUX_GL_UNIFORM_IMAGE_TEX: &str = "u_image_tex\0";

/// GLSL ES3 sampler uniform `u_external_tex`.
pub(crate) const LINUX_GL_UNIFORM_EXTERNAL_TEX: &str = "u_external_tex\0";

/// `EGL_OPENGL_ES_API` (`0x30A0`).
pub(crate) const LINUX_EGL_OPENGL_ES_API: u32 = 0x30A0;

/// `EGL_SURFACE_TYPE` (`0x3033`).
pub(crate) const LINUX_EGL_SURFACE_TYPE: i32 = 0x3033;

/// `EGL_WINDOW_BIT` (`0x0004`).
pub(crate) const LINUX_EGL_WINDOW_BIT: i32 = 0x0004;

/// `EGL_RENDERABLE_TYPE` (`0x3040`).
pub(crate) const LINUX_EGL_RENDERABLE_TYPE: i32 = 0x3040;

/// `EGL_OPENGL_ES3_BIT` (`0x0040`).
pub(crate) const LINUX_EGL_OPENGL_ES3_BIT: i32 = 0x0040;

/// `EGL_RED_SIZE` (`0x3024`).
pub(crate) const LINUX_EGL_RED_SIZE: i32 = 0x3024;

/// `EGL_GREEN_SIZE` (`0x3023`).
pub(crate) const LINUX_EGL_GREEN_SIZE: i32 = 0x3023;

/// `EGL_BLUE_SIZE` (`0x3022`).
pub(crate) const LINUX_EGL_BLUE_SIZE: i32 = 0x3022;

/// `EGL_ALPHA_SIZE` (`0x3021`).
pub(crate) const LINUX_EGL_ALPHA_SIZE: i32 = 0x3021;

/// `EGL_NONE` (`0x3038`).
pub(crate) const LINUX_EGL_NONE: i32 = 0x3038;

/// `EGL_CONTEXT_CLIENT_VERSION` (`0x3098`).
pub(crate) const LINUX_EGL_CONTEXT_CLIENT_VERSION: i32 = 0x3098;

/// `GL_VERTEX_SHADER` (`0x8B31`).
pub(crate) const LINUX_GL_VERTEX_SHADER: u32 = 0x8B31;

/// `GL_FRAGMENT_SHADER` (`0x8B30`).
pub(crate) const LINUX_GL_FRAGMENT_SHADER: u32 = 0x8B30;

/// `GL_COMPILE_STATUS` (`0x8B81`).
pub(crate) const LINUX_GL_COMPILE_STATUS: u32 = 0x8B81;

/// `GL_LINK_STATUS` (`0x8B82`).
pub(crate) const LINUX_GL_LINK_STATUS: u32 = 0x8B82;

/// `GL_ARRAY_BUFFER` (`0x8892`).
pub(crate) const LINUX_GL_ARRAY_BUFFER: u32 = 0x8892;

/// `GL_STATIC_DRAW` (`0x88E4`).
pub(crate) const LINUX_GL_STATIC_DRAW: u32 = 0x88E4;

/// `GL_STREAM_DRAW` (`0x88E0`).
pub(crate) const LINUX_GL_STREAM_DRAW: u32 = 0x88E0;

/// `GL_TRIANGLES` (`0x0004`).
pub(crate) const LINUX_GL_TRIANGLES: u32 = 0x0004;

/// `GL_FLOAT` (`0x1406`).
pub(crate) const LINUX_GL_FLOAT: u32 = 0x1406;

/// `GL_UNSIGNED_INT` (`0x1405`).
pub(crate) const LINUX_GL_UNSIGNED_INT: u32 = 0x1405;

/// `GL_UNSIGNED_BYTE` (`0x1401`).
pub(crate) const LINUX_GL_UNSIGNED_BYTE: u32 = 0x1401;

/// `GL_TEXTURE_2D` (`0x0DE1`).
pub(crate) const LINUX_GL_TEXTURE_2D: u32 = 0x0DE1;

/// `GL_TEXTURE0` (`0x84C0`).
pub(crate) const LINUX_GL_TEXTURE0: u32 = 0x84C0;

/// `GL_TEXTURE1` (`0x84C1`).
pub(crate) const LINUX_GL_TEXTURE1: u32 = 0x84C1;

/// `GL_TEXTURE2` (`0x84C2`).
pub(crate) const LINUX_GL_TEXTURE2: u32 = 0x84C2;

/// `GL_TEXTURE3` (`0x84C3`).
pub(crate) const LINUX_GL_TEXTURE3: u32 = 0x84C3;

/// `GL_TEXTURE_MIN_FILTER` (`0x2801`).
pub(crate) const LINUX_GL_TEXTURE_MIN_FILTER: u32 = 0x2801;

/// `GL_TEXTURE_MAG_FILTER` (`0x2800`).
pub(crate) const LINUX_GL_TEXTURE_MAG_FILTER: u32 = 0x2800;

/// `GL_TEXTURE_WRAP_S` (`0x2802`).
pub(crate) const LINUX_GL_TEXTURE_WRAP_S: u32 = 0x2802;

/// `GL_TEXTURE_WRAP_T` (`0x2803`).
pub(crate) const LINUX_GL_TEXTURE_WRAP_T: u32 = 0x2803;

/// `GL_LINEAR` (`0x2601`).
pub(crate) const LINUX_GL_LINEAR: i32 = 0x2601;

/// `GL_CLAMP_TO_EDGE` (`0x812F`).
pub(crate) const LINUX_GL_CLAMP_TO_EDGE: i32 = 0x812F;

/// `GL_R8` (`0x8229`).
pub(crate) const LINUX_GL_R8: u32 = 0x8229;

/// `GL_RED` (`0x1903`).
pub(crate) const LINUX_GL_RED: u32 = 0x1903;

/// `GL_RGBA8` (`0x8058`).
pub(crate) const LINUX_GL_RGBA8: u32 = 0x8058;

/// `GL_RGBA` (`0x1908`).
pub(crate) const LINUX_GL_RGBA: u32 = 0x1908;

/// `GL_UNPACK_ALIGNMENT` (`0x0CF5`).
pub(crate) const LINUX_GL_UNPACK_ALIGNMENT: u32 = 0x0CF5;

/// `GL_UNPACK_ROW_LENGTH` (`0x0CF2`).
pub(crate) const LINUX_GL_UNPACK_ROW_LENGTH: u32 = 0x0CF2;

/// `GL_BLEND` (`0x0BE2`).
pub(crate) const LINUX_GL_BLEND: u32 = 0x0BE2;

/// `GL_SCISSOR_TEST` (`0x0C11`).
pub(crate) const LINUX_GL_SCISSOR_TEST: u32 = 0x0C11;

/// `GL_SRC_ALPHA` (`0x0302`).
pub(crate) const LINUX_GL_SRC_ALPHA: u32 = 0x0302;

/// `GL_ONE_MINUS_SRC_ALPHA` (`0x0303`).
pub(crate) const LINUX_GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;

/// `GL_ONE` (`1`).
pub(crate) const LINUX_GL_ONE: u32 = 1;

/// `GL_COLOR_BUFFER_BIT` (`0x4000`).
pub(crate) const LINUX_GL_COLOR_BUFFER_BIT: u32 = 0x4000;

/// `GL_DEPTH_BUFFER_BIT` (`0x0100`).
pub(crate) const LINUX_GL_DEPTH_BUFFER_BIT: u32 = 0x0100;

/// `GL_DEPTH_TEST` (`0x0B71`).
pub(crate) const LINUX_GL_DEPTH_TEST: u32 = 0x0B71;

/// `GL_LESS` (`0x0201`).
pub(crate) const LINUX_GL_LESS: u32 = 0x0201;

/// `GL_LEQUAL` (`0x0203`).
pub(crate) const LINUX_GL_LEQUAL: u32 = 0x0203;

/// `GL_FRAMEBUFFER` (`0x8D40`).
pub(crate) const LINUX_GL_FRAMEBUFFER: u32 = 0x8D40;

/// `GL_RENDERBUFFER` (`0x8D41`).
pub(crate) const LINUX_GL_RENDERBUFFER: u32 = 0x8D41;

/// `GL_COLOR_ATTACHMENT0` (`0x8CE0`).
pub(crate) const LINUX_GL_COLOR_ATTACHMENT0: u32 = 0x8CE0;

/// `GL_DEPTH_ATTACHMENT` (`0x8D00`).
pub(crate) const LINUX_GL_DEPTH_ATTACHMENT: u32 = 0x8D00;

/// `GL_DEPTH_COMPONENT24` (`0x81A6`).
pub(crate) const LINUX_GL_DEPTH_COMPONENT24: u32 = 0x81A6;

/// `GL_MAX_TEXTURE_SIZE` (`0x0D33`).
pub(crate) const LINUX_GL_MAX_TEXTURE_SIZE: u32 = 0x0D33;

/// `GL_UNPACK_SKIP_ROWS` (`0x0CF3`).
pub(crate) const LINUX_GL_UNPACK_SKIP_ROWS: u32 = 0x0CF3;

/// `GL_UNPACK_SKIP_PIXELS` (`0x0CF4`).
pub(crate) const LINUX_GL_UNPACK_SKIP_PIXELS: u32 = 0x0CF4;

/// Unit quad triangle corners matching `GLSL_ES3_UI_VERTEX_SHADER` attribute location `0`.
pub(crate) const LINUX_GL_UNIT_QUAD: [f32; 12] =
    [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];

/// Empty null-terminated C string reused for POSIX `setlocale(LC_CTYPE, "")` and `XSetLocaleModifiers("")`.
pub(crate) const LINUX_C_EMPTY: &str = "\0";

/// Linux glibc/musl `LC_CTYPE` locale category (`0`), leaving `LC_NUMERIC` untouched as `"C"`.
pub(crate) const LINUX_LC_CTYPE: i32 = 0;

/// Dynamic `libX11.so.6` symbol for `XSetLocaleModifiers`.
pub(crate) const SYM_X_SET_LOCALE_MODIFIERS: &str = "XSetLocaleModifiers\0";

/// Dynamic `libX11.so.6` symbol for `XOpenIM`.
pub(crate) const SYM_X_OPEN_IM: &str = "XOpenIM\0";

/// Dynamic `libX11.so.6` symbol for `XCloseIM`.
pub(crate) const SYM_X_CLOSE_IM: &str = "XCloseIM\0";

/// Dynamic `libX11.so.6` symbol for `XCreateIC`.
pub(crate) const SYM_X_CREATE_IC: &str = "XCreateIC\0";

/// Dynamic `libX11.so.6` symbol for `XDestroyIC`.
pub(crate) const SYM_X_DESTROY_IC: &str = "XDestroyIC\0";

/// Dynamic `libX11.so.6` symbol for `XSetICFocus`.
pub(crate) const SYM_X_SET_IC_FOCUS: &str = "XSetICFocus\0";

/// Dynamic `libX11.so.6` symbol for `XUnsetICFocus`.
pub(crate) const SYM_X_UNSET_IC_FOCUS: &str = "XUnsetICFocus\0";

/// Dynamic `libX11.so.6` symbol for `XSetICValues`.
pub(crate) const SYM_X_SET_IC_VALUES: &str = "XSetICValues\0";

/// Dynamic `libX11.so.6` symbol for `XVaCreateNestedList`.
pub(crate) const SYM_X_VA_CREATE_NESTED_LIST: &str = "XVaCreateNestedList\0";

/// Dynamic `libX11.so.6` symbol for `XFilterEvent`.
pub(crate) const SYM_X_FILTER_EVENT: &str = "XFilterEvent\0";

/// Dynamic `libX11.so.6` symbol for `Xutf8LookupString`.
pub(crate) const SYM_X_UTF8_LOOKUP_STRING: &str = "Xutf8LookupString\0";

/// Dynamic `libX11.so.6` symbol for `Xutf8ResetIC`.
pub(crate) const SYM_X_UTF8_RESET_IC: &str = "Xutf8ResetIC\0";

/// XIM attribute name `XNInputStyle` (`"inputStyle"`).
pub(crate) const XIM_XN_INPUT_STYLE: &str = "inputStyle\0";

/// XIM attribute name `XNClientWindow` (`"clientWindow"`).
pub(crate) const XIM_XN_CLIENT_WINDOW: &str = "clientWindow\0";

/// XIM attribute name `XNFocusWindow` (`"focusWindow"`).
pub(crate) const XIM_XN_FOCUS_WINDOW: &str = "focusWindow\0";

/// XIM attribute name `XNPreeditAttributes` (`"preeditAttributes"`).
pub(crate) const XIM_XN_PREEDIT_ATTRIBUTES: &str = "preeditAttributes\0";

/// XIM attribute name `XNSpotLocation` (`"spotLocation"`).
pub(crate) const XIM_XN_SPOT_LOCATION: &str = "spotLocation\0";

/// XIM input style bit `XIMPreeditPosition` (`0x0004`).
pub(crate) const XIM_PREEDIT_POSITION: u64 = 0x0004;

/// XIM input style bit `XIMPreeditNothing` (`0x0008`).
pub(crate) const XIM_PREEDIT_NOTHING: u64 = 0x0008;

/// XIM input style bit `XIMStatusNothing` (`0x0400`).
pub(crate) const XIM_STATUS_NOTHING: u64 = 0x0400;

/// Preferred XIM over-the-spot style (`XIMPreeditPosition | XIMStatusNothing`).
pub(crate) const XIM_STYLE_OVER_THE_SPOT: u64 = XIM_PREEDIT_POSITION | XIM_STATUS_NOTHING;

/// Fallback XIM root-window style (`XIMPreeditNothing | XIMStatusNothing`).
pub(crate) const XIM_STYLE_ROOT: u64 = XIM_PREEDIT_NOTHING | XIM_STATUS_NOTHING;

/// Exported Wayland protocol descriptor symbol for `wl_seat_interface`.
pub(crate) const SYM_WL_SEAT_INTERFACE: &str = "wl_seat_interface\0";

/// Exported Wayland protocol descriptor symbol for `wl_keyboard_interface`.
pub(crate) const SYM_WL_KEYBOARD_INTERFACE: &str = "wl_keyboard_interface\0";

/// Wayland registry global interface name for `wl_seat`.
pub(crate) const WL_IFACE_SEAT: &str = "wl_seat";

/// Wayland registry global interface name for `zwp_text_input_manager_v3`.
pub(crate) const WL_IFACE_ZWP_TEXT_INPUT_MANAGER_V3: &str = "zwp_text_input_manager_v3";

/// Null-terminated Wayland interface name for `wl_seat`.
pub(crate) const WL_C_IFACE_SEAT: &str = "wl_seat\0";

/// Null-terminated Wayland interface name for `wl_keyboard`.
pub(crate) const WL_C_IFACE_KEYBOARD: &str = "wl_keyboard\0";

/// Null-terminated Wayland interface name for `zwp_text_input_manager_v3`.
pub(crate) const WL_C_IFACE_ZWP_TEXT_INPUT_MANAGER_V3: &str = "zwp_text_input_manager_v3\0";

/// Null-terminated Wayland interface name for `zwp_text_input_v3`.
pub(crate) const WL_C_IFACE_ZWP_TEXT_INPUT_V3: &str = "zwp_text_input_v3\0";

/// Null-terminated Wayland message name for `get_pointer`.
pub(crate) const WL_C_MSG_GET_POINTER: &str = "get_pointer\0";

/// Null-terminated Wayland message name for `get_keyboard`.
pub(crate) const WL_C_MSG_GET_KEYBOARD: &str = "get_keyboard\0";

/// Null-terminated Wayland message name for `get_touch`.
pub(crate) const WL_C_MSG_GET_TOUCH: &str = "get_touch\0";

/// Null-terminated Wayland message name for `release`.
pub(crate) const WL_C_MSG_RELEASE: &str = "release\0";

/// Null-terminated Wayland message name for `capabilities`.
pub(crate) const WL_C_MSG_CAPABILITIES: &str = "capabilities\0";

/// Null-terminated Wayland message name for `name`.
pub(crate) const WL_C_MSG_NAME: &str = "name\0";

/// Null-terminated Wayland message name for `keymap`.
pub(crate) const WL_C_MSG_KEYMAP: &str = "keymap\0";

/// Null-terminated Wayland message name for `enter`.
pub(crate) const WL_C_MSG_ENTER: &str = "enter\0";

/// Null-terminated Wayland message name for `leave`.
pub(crate) const WL_C_MSG_LEAVE: &str = "leave\0";

/// Null-terminated Wayland message name for `key`.
pub(crate) const WL_C_MSG_KEY: &str = "key\0";

/// Null-terminated Wayland message name for `modifiers`.
pub(crate) const WL_C_MSG_MODIFIERS: &str = "modifiers\0";

/// Null-terminated Wayland message name for `repeat_info`.
pub(crate) const WL_C_MSG_REPEAT_INFO: &str = "repeat_info\0";

/// Null-terminated Wayland message name for `get_text_input`.
pub(crate) const WL_C_MSG_GET_TEXT_INPUT: &str = "get_text_input\0";

/// Null-terminated Wayland message name for `enable`.
pub(crate) const WL_C_MSG_ENABLE: &str = "enable\0";

/// Null-terminated Wayland message name for `disable`.
pub(crate) const WL_C_MSG_DISABLE: &str = "disable\0";

/// Null-terminated Wayland message name for `set_surrounding_text`.
pub(crate) const WL_C_MSG_SET_SURROUNDING_TEXT: &str = "set_surrounding_text\0";

/// Null-terminated Wayland message name for `set_text_change_cause`.
pub(crate) const WL_C_MSG_SET_TEXT_CHANGE_CAUSE: &str = "set_text_change_cause\0";

/// Null-terminated Wayland message name for `set_content_type`.
pub(crate) const WL_C_MSG_SET_CONTENT_TYPE: &str = "set_content_type\0";

/// Null-terminated Wayland message name for `set_cursor_rectangle`.
pub(crate) const WL_C_MSG_SET_CURSOR_RECTANGLE: &str = "set_cursor_rectangle\0";

/// Null-terminated Wayland message name for `commit`.
pub(crate) const WL_C_MSG_COMMIT: &str = "commit\0";

/// Null-terminated Wayland message name for `preedit_string`.
pub(crate) const WL_C_MSG_PREEDIT_STRING: &str = "preedit_string\0";

/// Null-terminated Wayland message name for `commit_string`.
pub(crate) const WL_C_MSG_COMMIT_STRING: &str = "commit_string\0";

/// Null-terminated Wayland message name for `delete_surrounding_text`.
pub(crate) const WL_C_MSG_DELETE_SURROUNDING_TEXT: &str = "delete_surrounding_text\0";

/// Null-terminated Wayland message name for `done`.
pub(crate) const WL_C_MSG_DONE: &str = "done\0";

/// Null-terminated Wayland `5` (since v5, empty args) signature.
pub(crate) const WL_C_SIG_SINCE_5: &str = "5\0";

/// Null-terminated Wayland `2s` (since v2, string arg) signature.
pub(crate) const WL_C_SIG_SINCE_2_S: &str = "2s\0";

/// Null-terminated Wayland `3` (since v3, empty args) signature.
pub(crate) const WL_C_SIG_SINCE_3: &str = "3\0";

/// Null-terminated Wayland `uhu` signature.
pub(crate) const WL_C_SIG_UHU: &str = "uhu\0";

/// Null-terminated Wayland `uoa` signature.
pub(crate) const WL_C_SIG_UOA: &str = "uoa\0";

/// Null-terminated Wayland `uo` signature.
pub(crate) const WL_C_SIG_UO: &str = "uo\0";

/// Null-terminated Wayland `uuuu` signature.
pub(crate) const WL_C_SIG_UUUU: &str = "uuuu\0";

/// Null-terminated Wayland `uuuuu` signature.
pub(crate) const WL_C_SIG_UUUUU: &str = "uuuuu\0";

/// Null-terminated Wayland `4ii` signature.
pub(crate) const WL_C_SIG_SINCE_4_II: &str = "4ii\0";

/// Null-terminated Wayland `sii` signature.
pub(crate) const WL_C_SIG_SII: &str = "sii\0";

/// Null-terminated Wayland `uu` signature.
pub(crate) const WL_C_SIG_UU: &str = "uu\0";

/// Null-terminated Wayland `o` signature.
pub(crate) const WL_C_SIG_O: &str = "o\0";

/// Null-terminated Wayland `?sii` signature.
pub(crate) const WL_C_SIG_OPT_SII: &str = "?sii\0";

/// Null-terminated Wayland `?s` signature.
pub(crate) const WL_C_SIG_OPT_S: &str = "?s\0";

/// Maximum `wl_seat` protocol version bound for keyboard + text-input support.
pub(crate) const WL_SEAT_MAX_VERSION: u32 = 7;

/// Minimum `wl_seat` version supporting the `release` destructor request.
pub(crate) const WL_SEAT_RELEASE_MIN_VERSION: u32 = 5;

/// Minimum `wl_keyboard` version supporting the `release` destructor request.
pub(crate) const WL_KEYBOARD_RELEASE_MIN_VERSION: u32 = 3;

/// Wayland `zwp_text_input_v3.change_cause.other` (`1`) for client-initiated surrounding text updates.
pub(crate) const WL_IME_CHANGE_CAUSE_OTHER: u32 = 1;

/// Upper bound on Backspace/Delete key events emitted from a single `delete_surrounding_text` event.
pub(crate) const WL_IME_MAX_DELETE_STEPS: usize = 64;

/// Symmetric logical coordinate clamp for Wayland `set_cursor_rectangle` integer conversion.
pub(crate) const WL_IME_COORD_LIMIT: f32 = 1_000_000.0;

/// Dynamic symbol for `XSetWindowBackground`.
pub(crate) const SYM_X_SET_WINDOW_BACKGROUND: &str = "XSetWindowBackground\0";

/// Dynamic symbol for `XClearWindow`.
pub(crate) const SYM_X_CLEAR_WINDOW: &str = "XClearWindow\0";

/// Dynamic symbol for `XRaiseWindow`.
pub(crate) const SYM_X_RAISE_WINDOW: &str = "XRaiseWindow\0";

/// Default dark-mode initial X11 window background color matching macOS/Android/iOS cold start.
pub(crate) const LINUX_INIT_BG_DARK: Color = Color::rgba(9, 9, 11, 255);

/// Default light-mode initial X11 window background color matching macOS/Android/iOS cold start.
pub(crate) const LINUX_INIT_BG_LIGHT: Color = Color::rgba(250, 250, 250, 255);

/// Dynamic symbol for `XChangeProperty`.
pub(crate) const SYM_X_CHANGE_PROPERTY: &str = "XChangeProperty\0";

/// Dynamic symbol for `XGetWindowProperty`.
pub(crate) const SYM_X_GET_WINDOW_PROPERTY: &str = "XGetWindowProperty\0";

/// Dynamic symbol for `XConvertSelection`.
pub(crate) const SYM_X_CONVERT_SELECTION: &str = "XConvertSelection\0";

/// Dynamic symbol for `XSendEvent`.
pub(crate) const SYM_X_SEND_EVENT: &str = "XSendEvent\0";

/// Dynamic symbol for `XTranslateCoordinates`.
pub(crate) const SYM_X_TRANSLATE_COORDINATES: &str = "XTranslateCoordinates\0";

/// X11 predefined `XA_ATOM` property type atom (`4`).
pub(crate) const X11_ATOM_TYPE: u64 = 4;

/// X11 `PropModeReplace` constant (`0`) for `XChangeProperty`.
pub(crate) const X11_PROP_MODE_REPLACE: i32 = 0;

/// X11 `AnyPropertyType` constant (`0`) for `XGetWindowProperty`.
pub(crate) const X11_ANY_PROPERTY_TYPE: u64 = 0;

/// X11 `SelectionNotify` event type (`31`).
pub(crate) const X11_SELECTION_NOTIFY: i32 = 31;

/// Maximum number of 32-bit words read from an XDND `text/uri-list` selection property (`256 KiB`).
pub(crate) const X11_XDND_MAX_PROP_LONGS: isize = 65_536;
