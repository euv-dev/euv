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
