use super::*;

/// Process-wide cached `libX11.so.6` dynamic symbol table (eliminates per-frame `dlsym` calls).
pub(crate) static LINUX_X11_SYMS: OnceLock<LinuxX11Syms> = OnceLock::new();

/// Process-wide cached `libXrandr.so.2` dynamic symbol table (eliminates repeated `dlopen` handle leaks).
pub(crate) static LINUX_XRANDR_SYMS: OnceLock<LinuxXRandrSyms> = OnceLock::new();

/// Process-wide cached `libXext.so.6` MIT-SHM dynamic symbol table.
pub(crate) static LINUX_XSHM_SYMS: OnceLock<LinuxXShmSyms> = OnceLock::new();

/// Process-wide cached `libwayland-client.so.0` + Vulkan WSI dynamic symbol table.
pub(crate) static LINUX_WAYLAND_SYMS: OnceLock<LinuxWaylandSyms> = OnceLock::new();

/// Process-wide cached `libEGL.so.1` + `libGLESv2.so.2` + `libwayland-egl.so.1` symbol table.
pub(crate) static LINUX_EGL_GLES_SYMS: OnceLock<LinuxEglGlesSyms> = OnceLock::new();

/// Static `wl_callback_listener` clearing the surface's pending VSync flag on compositor frame done.
pub(crate) static WL_CALLBACK_LISTENER: WlCallbackListener = WlCallbackListener {
    done: linux_wl_frame_callback_done,
};

/// Monotonic sequence counter guaranteeing unique `/dev/shm` fallback filenames per process.
pub(crate) static LINUX_SHM_SEQ: AtomicU64 = AtomicU64::new(1);

/// Active `LinuxPlatform` wake-pipe write file descriptor (`-1` when none is registered) so background threads wake `poll()` immediately.
pub(crate) static LINUX_ACTIVE_WAKE_WRITE_FD: AtomicI32 = AtomicI32::new(-1);

/// Per-window X11 XDND v5 atoms and in-flight drag-and-drop transfer states keyed by X11 `Window` XID.
pub(crate) static LINUX_X11_XDND_STATES: RwLock<Option<HashMap<u64, XdndState>>> =
    RwLock::const_new(None);

/// Static `wl_registry_listener` binding `wl_compositor` and `wl_shm` globals during Wayland setup.
pub(crate) static WL_REGISTRY_LISTENER: WlRegistryListener = WlRegistryListener {
    global: linux_wl_registry_global,
    global_remove: linux_wl_registry_global_remove,
};

/// Static `wl_buffer_listener` clearing the slot's atomic busy flag when the compositor releases a buffer.
pub(crate) static WL_BUFFER_LISTENER: WlBufferListener = WlBufferListener {
    release: linux_wl_buffer_release,
};

/// Static `xdg_wm_base_listener` answering compositor ping keepalives immediately.
pub(crate) static XDG_WM_BASE_LISTENER: XdgWmBaseListener = XdgWmBaseListener {
    ping: linux_xdg_wm_base_ping,
};

/// Static `xdg_surface_listener` acknowledging compositor configure serials immediately.
pub(crate) static XDG_SURFACE_LISTENER: XdgSurfaceListener = XdgSurfaceListener {
    configure: linux_xdg_surface_configure,
};

/// Static `xdg_toplevel_listener` recording live Wayland compositor resize and close events.
pub(crate) static XDG_TOPLEVEL_LISTENER: XdgToplevelListener = XdgToplevelListener {
    configure: linux_xdg_toplevel_configure,
    close: linux_xdg_toplevel_close,
};

/// Null-type argument list reused across Wayland `xdg-shell` messages without child-interface arguments.
pub(crate) static XDG_NULL_TYPES: [WlInterfacePtr; 4] = [
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
];

/// Child-interface type list for `xdg_wm_base.get_xdg_surface(new_id xdg_surface, object wl_surface)`.
pub(crate) static XDG_GET_SURFACE_TYPES: [WlInterfacePtr; 2] = [
    WlInterfacePtr(&raw const XDG_SURFACE_INTERFACE),
    WlInterfacePtr(null()),
];

/// Child-interface type list for `xdg_surface.get_toplevel(new_id xdg_toplevel)`.
pub(crate) static XDG_GET_TOPLEVEL_TYPES: [WlInterfacePtr; 1] =
    [WlInterfacePtr(&raw const XDG_TOPLEVEL_INTERFACE)];

/// Request descriptor table for `xdg_wm_base` v1.
pub(crate) static XDG_WM_BASE_REQUESTS: [WlMessageRaw; 4] = [
    WlMessageRaw {
        name: WL_C_MSG_DESTROY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_CREATE_POSITIONER.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_XDG_SURFACE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_NO.as_ptr().cast::<c_char>(),
        types: XDG_GET_SURFACE_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_PONG.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
];

/// Event descriptor table for `xdg_wm_base` v1.
pub(crate) static XDG_WM_BASE_EVENTS: [WlMessageRaw; 1] = [WlMessageRaw {
    name: WL_C_MSG_PING.as_ptr().cast::<c_char>(),
    signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
    types: XDG_NULL_TYPES.as_ptr(),
}];

/// Static `wl_interface` definition for `xdg_wm_base` v1.
pub(crate) static XDG_WM_BASE_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_XDG_WM_BASE.as_ptr().cast::<c_char>(),
    version: 1,
    method_count: 4,
    methods: XDG_WM_BASE_REQUESTS.as_ptr(),
    event_count: 1,
    events: XDG_WM_BASE_EVENTS.as_ptr(),
};

/// Request descriptor table for `xdg_surface` v1.
pub(crate) static XDG_SURFACE_REQUESTS: [WlMessageRaw; 5] = [
    WlMessageRaw {
        name: WL_C_MSG_DESTROY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_TOPLEVEL.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N.as_ptr().cast::<c_char>(),
        types: XDG_GET_TOPLEVEL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_POPUP.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N_OPT_OO.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_WINDOW_GEOMETRY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_IIII.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_ACK_CONFIGURE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
];

/// Event descriptor table for `xdg_surface` v1.
pub(crate) static XDG_SURFACE_EVENTS: [WlMessageRaw; 1] = [WlMessageRaw {
    name: WL_C_MSG_CONFIGURE.as_ptr().cast::<c_char>(),
    signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
    types: XDG_NULL_TYPES.as_ptr(),
}];

/// Static `wl_interface` definition for `xdg_surface` v1.
pub(crate) static XDG_SURFACE_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_XDG_SURFACE.as_ptr().cast::<c_char>(),
    version: 1,
    method_count: 5,
    methods: XDG_SURFACE_REQUESTS.as_ptr(),
    event_count: 1,
    events: XDG_SURFACE_EVENTS.as_ptr(),
};

/// Request descriptor table for `xdg_toplevel` v1.
pub(crate) static XDG_TOPLEVEL_REQUESTS: [WlMessageRaw; 14] = [
    WlMessageRaw {
        name: WL_C_MSG_DESTROY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_PARENT.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OPT_O.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_TITLE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_S.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_APP_ID.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_S.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SHOW_WINDOW_MENU.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OUII.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_MOVE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OU.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_RESIZE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OUU.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_MAX_SIZE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_II.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_MIN_SIZE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_II.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_MAXIMIZED.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_UNSET_MAXIMIZED.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_FULLSCREEN.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OPT_O.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_UNSET_FULLSCREEN.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_MINIMIZED.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
];

/// Event descriptor table for `xdg_toplevel` v1.
pub(crate) static XDG_TOPLEVEL_EVENTS: [WlMessageRaw; 2] = [
    WlMessageRaw {
        name: WL_C_MSG_CONFIGURE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_IIA.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_CLOSE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: XDG_NULL_TYPES.as_ptr(),
    },
];

/// Static `wl_interface` definition for `xdg_toplevel` v1.
pub(crate) static XDG_TOPLEVEL_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_XDG_TOPLEVEL.as_ptr().cast::<c_char>(),
    version: 1,
    method_count: 14,
    methods: XDG_TOPLEVEL_REQUESTS.as_ptr(),
    event_count: 2,
    events: XDG_TOPLEVEL_EVENTS.as_ptr(),
};

/// Static `wl_seat_listener` binding `wl_keyboard` when keyboard capability is advertised.
pub(crate) static WL_SEAT_LISTENER: WlSeatListener = WlSeatListener {
    capabilities: wl_seat_caps,
    name: wl_seat_name,
};

/// Static `wl_keyboard_listener` tracking keyboard focus, modifiers, and closing keymap FDs.
pub(crate) static WL_KEYBOARD_LISTENER: WlKeyboardListener = WlKeyboardListener {
    keymap: wl_kbd_keymap,
    enter: wl_kbd_enter,
    leave: wl_kbd_leave,
    key: wl_kbd_key,
    modifiers: wl_kbd_mods,
    repeat_info: wl_kbd_repeat,
};

/// Static `zwp_text_input_v3_listener` handling Wayland double-buffered IME events.
pub(crate) static ZWP_TEXT_INPUT_V3_LISTENER: ZwpTextInputV3Listener = ZwpTextInputV3Listener {
    enter: wl_ti_enter,
    leave: wl_ti_leave,
    preedit_string: wl_ti_preedit,
    commit_string: wl_ti_commit,
    delete_surrounding_text: wl_ti_delete,
    done: wl_ti_done,
};

/// Five-entry null interface pointer table reused by `wl_seat`, `wl_keyboard`, and `zwp_text_input_v3` messages.
pub(crate) static WL_IME_NULL_TYPES: [WlInterfacePtr; 5] = [
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
    WlInterfacePtr(null()),
];

/// Child-interface type list for `wl_seat.get_keyboard(new_id wl_keyboard)`.
pub(crate) static WL_SEAT_GET_KEYBOARD_TYPES: [WlInterfacePtr; 1] =
    [WlInterfacePtr(&raw const WL_KEYBOARD_INTERFACE)];

/// Child-interface type list for `zwp_text_input_manager_v3.get_text_input(new_id zwp_text_input_v3, object wl_seat)`.
pub(crate) static ZWP_GET_TEXT_INPUT_TYPES: [WlInterfacePtr; 2] = [
    WlInterfacePtr(&raw const ZWP_TEXT_INPUT_V3_INTERFACE),
    WlInterfacePtr(&raw const WL_SEAT_INTERFACE),
];

/// Request descriptor table for `wl_seat` v7.
pub(crate) static WL_SEAT_REQUESTS: [WlMessageRaw; 4] = [
    WlMessageRaw {
        name: WL_C_MSG_GET_POINTER.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_KEYBOARD.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N.as_ptr().cast::<c_char>(),
        types: WL_SEAT_GET_KEYBOARD_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_TOUCH.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_N.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_RELEASE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_SINCE_5.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
];

/// Event descriptor table for `wl_seat` v7.
pub(crate) static WL_SEAT_EVENTS: [WlMessageRaw; 2] = [
    WlMessageRaw {
        name: WL_C_MSG_CAPABILITIES.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_NAME.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_SINCE_2_S.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
];

/// Fallback static `wl_interface` definition for `wl_seat` v7 when `wl_seat_interface` is not exported.
pub(crate) static WL_SEAT_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_SEAT.as_ptr().cast::<c_char>(),
    version: 7,
    method_count: 4,
    methods: WL_SEAT_REQUESTS.as_ptr(),
    event_count: 2,
    events: WL_SEAT_EVENTS.as_ptr(),
};

/// Request descriptor table for `wl_keyboard` v7.
pub(crate) static WL_KEYBOARD_REQUESTS: [WlMessageRaw; 1] = [WlMessageRaw {
    name: WL_C_MSG_RELEASE.as_ptr().cast::<c_char>(),
    signature: WL_C_SIG_SINCE_3.as_ptr().cast::<c_char>(),
    types: WL_IME_NULL_TYPES.as_ptr(),
}];

/// Event descriptor table for `wl_keyboard` v7.
pub(crate) static WL_KEYBOARD_EVENTS: [WlMessageRaw; 6] = [
    WlMessageRaw {
        name: WL_C_MSG_KEYMAP.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UHU.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_ENTER.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UOA.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_LEAVE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UO.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_KEY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UUUU.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_MODIFIERS.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UUUUU.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_REPEAT_INFO.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_SINCE_4_II.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
];

/// Fallback static `wl_interface` definition for `wl_keyboard` v7 when `wl_keyboard_interface` is not exported.
pub(crate) static WL_KEYBOARD_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_KEYBOARD.as_ptr().cast::<c_char>(),
    version: 7,
    method_count: 1,
    methods: WL_KEYBOARD_REQUESTS.as_ptr(),
    event_count: 6,
    events: WL_KEYBOARD_EVENTS.as_ptr(),
};

/// Request descriptor table for `zwp_text_input_manager_v3` v1.
pub(crate) static ZWP_TEXT_INPUT_MANAGER_V3_REQUESTS: [WlMessageRaw; 2] = [
    WlMessageRaw {
        name: WL_C_MSG_DESTROY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_GET_TEXT_INPUT.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_NO.as_ptr().cast::<c_char>(),
        types: ZWP_GET_TEXT_INPUT_TYPES.as_ptr(),
    },
];

/// Static `wl_interface` definition for `zwp_text_input_manager_v3` v1.
pub(crate) static ZWP_TEXT_INPUT_MANAGER_V3_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_ZWP_TEXT_INPUT_MANAGER_V3
        .as_ptr()
        .cast::<c_char>(),
    version: 1,
    method_count: 2,
    methods: ZWP_TEXT_INPUT_MANAGER_V3_REQUESTS.as_ptr(),
    event_count: 0,
    events: null(),
};

/// Request descriptor table for `zwp_text_input_v3` v1.
pub(crate) static ZWP_TEXT_INPUT_V3_REQUESTS: [WlMessageRaw; 8] = [
    WlMessageRaw {
        name: WL_C_MSG_DESTROY.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_ENABLE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_DISABLE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_SURROUNDING_TEXT.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_SII.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_TEXT_CHANGE_CAUSE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_CONTENT_TYPE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UU.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_SET_CURSOR_RECTANGLE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_IIII.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_COMMIT.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_EMPTY.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
];

/// Event descriptor table for `zwp_text_input_v3` v1.
pub(crate) static ZWP_TEXT_INPUT_V3_EVENTS: [WlMessageRaw; 6] = [
    WlMessageRaw {
        name: WL_C_MSG_ENTER.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_O.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_LEAVE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_O.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_PREEDIT_STRING.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OPT_SII.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_COMMIT_STRING.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_OPT_S.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_DELETE_SURROUNDING_TEXT.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_UU.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
    WlMessageRaw {
        name: WL_C_MSG_DONE.as_ptr().cast::<c_char>(),
        signature: WL_C_SIG_U.as_ptr().cast::<c_char>(),
        types: WL_IME_NULL_TYPES.as_ptr(),
    },
];

/// Static `wl_interface` definition for `zwp_text_input_v3` v1.
pub(crate) static ZWP_TEXT_INPUT_V3_INTERFACE: WlInterfaceRaw = WlInterfaceRaw {
    name: WL_C_IFACE_ZWP_TEXT_INPUT_V3.as_ptr().cast::<c_char>(),
    version: 1,
    method_count: 8,
    methods: ZWP_TEXT_INPUT_V3_REQUESTS.as_ptr(),
    event_count: 6,
    events: ZWP_TEXT_INPUT_V3_EVENTS.as_ptr(),
};
