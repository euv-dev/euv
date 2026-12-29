use super::*;

unsafe extern "C" {
    /// Dynamically opens a POSIX shared object.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Shared library name.
    /// - `i32` - `RTLD_*` resolution flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Shared library handle or null.
    fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
    /// Resolves a dynamic symbol from an open shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Shared library handle.
    /// - `*const c_char` - Null-terminated symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Symbol address or null.
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    /// Opens or creates a POSIX file descriptor (used for `/dev/shm` fallback when `memfd_create` is unavailable).
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated filesystem path.
    /// - `i32` - Open flags bitmask.
    /// - `...` - Optional POSIX file creation mode when `O_CREAT` is set.
    ///
    /// # Returns
    ///
    /// - `i32` - File descriptor or `-1` on error.
    fn open(pathname: *const c_char, flags: i32, ...) -> i32;
    /// Removes a filesystem directory entry immediately after opening anonymous shared memory.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated filesystem path.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, `-1` on error.
    fn unlink(pathname: *const c_char) -> i32;
    /// Resizes an open POSIX shared-memory file descriptor to `length` bytes.
    ///
    /// # Arguments
    ///
    /// - `i32` - Open file descriptor.
    /// - `i64` - New file size in bytes.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, `-1` on error.
    fn ftruncate(fd: i32, length: i64) -> i32;
    /// Maps a POSIX file descriptor into the process address space.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Optional hint address (`null_mut()`).
    /// - `usize` - Mapping length in bytes.
    /// - `i32` - Protection flags (`PROT_READ | PROT_WRITE`).
    /// - `i32` - Mapping flags (`MAP_SHARED`).
    /// - `i32` - Open file descriptor.
    /// - `isize` - Byte offset into the file (`0`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Mapped base address or `MAP_FAILED` (`-1`).
    fn mmap(
        addr: *mut c_void,
        length: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: isize,
    ) -> *mut c_void;
    /// Unmaps a previously mapped shared-memory address range.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Base address returned by `mmap`.
    /// - `usize` - Mapping length in bytes.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, `-1` on error.
    fn munmap(addr: *mut c_void, length: usize) -> i32;
    /// Closes an open POSIX file descriptor.
    ///
    /// # Arguments
    ///
    /// - `i32` - Open file descriptor.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, `-1` on error.
    fn close(fd: i32) -> i32;
    /// Returns the current Linux process identifier for unique `/dev/shm` filenames.
    ///
    /// # Returns
    ///
    /// - `i32` - Current POSIX PID.
    fn getpid() -> i32;
    /// Blocks with zero CPU usage until one of `fds` becomes readable or `timeout` elapses.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Array of watched `LinuxPollFd` descriptors.
    /// - `usize` - Number of descriptors in `fds`.
    /// - `i32` - Timeout in milliseconds (`-1` for infinite wait).
    ///
    /// # Returns
    ///
    /// - `i32` - Count of ready descriptors, `0` on timeout, or `-1` on error.
    fn poll(fds: *mut c_void, nfds: usize, timeout: i32) -> i32;
    /// Creates an anonymous non-blocking close-on-exec POSIX pipe pair for waking `poll()`.
    ///
    /// # Arguments
    ///
    /// - `*mut i32` - Two-element output array `[read_fd, write_fd]`.
    /// - `i32` - Flags (`LINUX_PIPE_NONBLOCK_CLOEXEC`).
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success, `-1` on error.
    fn pipe2(fds: *mut i32, flags: i32) -> i32;
    /// Reads up to `count` bytes from POSIX file descriptor `fd`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Source file descriptor.
    /// - `*mut c_void` - Destination byte buffer.
    /// - `usize` - Maximum byte count.
    ///
    /// # Returns
    ///
    /// - `isize` - Bytes read, `0` on EOF, or `-1` on error/EAGAIN.
    fn read(fd: i32, buf: *mut c_void, count: usize) -> isize;
    /// Writes up to `count` bytes to POSIX file descriptor `fd`.
    ///
    /// # Arguments
    ///
    /// - `i32` - Destination file descriptor.
    /// - `*const c_void` - Source byte buffer.
    /// - `usize` - Byte count.
    ///
    /// # Returns
    ///
    /// - `isize` - Bytes written or `-1` on error.
    fn write(fd: i32, buf: *const c_void, count: usize) -> isize;
    /// Sets a single POSIX locale category (`LC_CTYPE`) while keeping `LC_NUMERIC` unchanged.
    ///
    /// # Arguments
    ///
    /// - `i32` - POSIX locale category constant (`LINUX_LC_CTYPE`).
    /// - `*const c_char` - Null-terminated locale string (`""` queries environment).
    ///
    /// # Returns
    ///
    /// - `*const c_char` - Active locale name or null on failure.
    fn setlocale(category: i32, locale: *const c_char) -> *const c_char;
}

/// Loads a symbol pointer from a `dlopen` handle.
///
/// # Arguments
///
/// - `*mut c_void` - Shared library handle.
/// - `&'static str` - Null-terminated symbol name.
///
/// # Returns
///
/// - `*mut c_void` - Resolved symbol pointer, or null.
pub(crate) fn linux_dlsym(handle: *mut c_void, sym: &'static str) -> *mut c_void {
    if handle.is_null() {
        return null_mut();
    }
    // SAFETY: `sym` is a static null-terminated ASCII symbol name.
    unsafe { dlsym(handle, sym.as_ptr().cast::<c_char>()) }
}

/// Non-fatal X11 protocol error handler preventing transient `BadWindow`/`BadDrawable` events during fast resize or close from calling `_XDefaultError -> exit(1)`.
///
/// # Arguments
///
/// - `*mut c_void` - X11 `Display*` pointer.
/// - `*mut c_void` - X11 `XErrorEvent*` pointer.
///
/// # Returns
///
/// - `i32` - Always `0` to continue execution safely.
pub(crate) unsafe extern "C" fn linux_x11_nonfatal_error_handler(
    _display: *mut c_void,
    _event: *mut c_void,
) -> i32 {
    0
}

/// Resolves and caches all `libX11.so.6` function pointers once per process (zero per-frame `dlsym`).
///
/// # Returns
///
/// - `&'static LinuxX11Syms` - Cached X11 symbol table.
pub(crate) fn linux_x11_syms() -> &'static LinuxX11Syms {
    LINUX_X11_SYMS.get_or_init(|| -> LinuxX11Syms {
        // SAFETY: Opens `libX11.so.6` once for the process lifetime and resolves static symbol names.
        unsafe {
            let x11: *mut c_void = dlopen(LINUX_LIB_X11.as_ptr().cast::<c_char>(), RTLD_LAZY);
            if x11.is_null() {
                return LinuxX11Syms::default();
            }
            let syms: LinuxX11Syms = LinuxX11Syms {
                lib: x11 as usize,
                open_display: linux_dlsym(x11, SYM_X_OPEN_DISPLAY) as usize,
                default_screen: linux_dlsym(x11, SYM_X_DEFAULT_SCREEN) as usize,
                root_window: linux_dlsym(x11, SYM_X_ROOT_WINDOW) as usize,
                create_simple_window: linux_dlsym(x11, SYM_X_CREATE_SIMPLE_WINDOW) as usize,
                store_name: linux_dlsym(x11, SYM_X_STORE_NAME) as usize,
                map_window: linux_dlsym(x11, SYM_X_MAP_WINDOW) as usize,
                resize_window: linux_dlsym(x11, SYM_X_RESIZE_WINDOW) as usize,
                destroy_window: linux_dlsym(x11, SYM_X_DESTROY_WINDOW) as usize,
                flush: linux_dlsym(x11, SYM_X_FLUSH) as usize,
                default_gc: linux_dlsym(x11, SYM_X_DEFAULT_GC) as usize,
                default_visual: linux_dlsym(x11, SYM_X_DEFAULT_VISUAL) as usize,
                default_depth: linux_dlsym(x11, SYM_X_DEFAULT_DEPTH) as usize,
                create_image: linux_dlsym(x11, SYM_X_CREATE_IMAGE) as usize,
                put_image: linux_dlsym(x11, SYM_X_PUT_IMAGE) as usize,
                free: linux_dlsym(x11, SYM_X_FREE) as usize,
                select_input: linux_dlsym(x11, SYM_X_SELECT_INPUT) as usize,
                intern_atom: linux_dlsym(x11, SYM_X_INTERN_ATOM) as usize,
                set_wm_protocols: linux_dlsym(x11, SYM_X_SET_WM_PROTOCOLS) as usize,
                pending: linux_dlsym(x11, SYM_X_PENDING) as usize,
                next_event: linux_dlsym(x11, SYM_X_NEXT_EVENT) as usize,
                lookup_string: linux_dlsym(x11, SYM_X_LOOKUP_STRING) as usize,
                resource_manager_string: linux_dlsym(x11, SYM_X_RESOURCE_MANAGER_STRING) as usize,
                connection_number: linux_dlsym(x11, SYM_X_CONNECTION_NUMBER) as usize,
                set_error_handler: linux_dlsym(x11, SYM_X_SET_ERROR_HANDLER) as usize,
                create_font_cursor: linux_dlsym(x11, SYM_X_CREATE_FONT_CURSOR) as usize,
                define_cursor: linux_dlsym(x11, SYM_X_DEFINE_CURSOR) as usize,
                undefine_cursor: linux_dlsym(x11, SYM_X_UNDEFINE_CURSOR) as usize,
                free_cursor: linux_dlsym(x11, SYM_X_FREE_CURSOR) as usize,
                grab_pointer: linux_dlsym(x11, SYM_X_GRAB_POINTER) as usize,
                ungrab_pointer: linux_dlsym(x11, SYM_X_UNGRAB_POINTER) as usize,
                warp_pointer: linux_dlsym(x11, SYM_X_WARP_POINTER) as usize,
                set_locale_modifiers: linux_dlsym(x11, SYM_X_SET_LOCALE_MODIFIERS) as usize,
                open_im: linux_dlsym(x11, SYM_X_OPEN_IM) as usize,
                close_im: linux_dlsym(x11, SYM_X_CLOSE_IM) as usize,
                create_ic: linux_dlsym(x11, SYM_X_CREATE_IC) as usize,
                destroy_ic: linux_dlsym(x11, SYM_X_DESTROY_IC) as usize,
                set_ic_focus: linux_dlsym(x11, SYM_X_SET_IC_FOCUS) as usize,
                unset_ic_focus: linux_dlsym(x11, SYM_X_UNSET_IC_FOCUS) as usize,
                set_ic_values: linux_dlsym(x11, SYM_X_SET_IC_VALUES) as usize,
                va_create_nested_list: linux_dlsym(x11, SYM_X_VA_CREATE_NESTED_LIST) as usize,
                filter_event: linux_dlsym(x11, SYM_X_FILTER_EVENT) as usize,
                utf8_lookup_string: linux_dlsym(x11, SYM_X_UTF8_LOOKUP_STRING) as usize,
                utf8_reset_ic: linux_dlsym(x11, SYM_X_UTF8_RESET_IC) as usize,
                set_window_background: linux_dlsym(x11, SYM_X_SET_WINDOW_BACKGROUND) as usize,
                clear_window: linux_dlsym(x11, SYM_X_CLEAR_WINDOW) as usize,
                raise_window: linux_dlsym(x11, SYM_X_RAISE_WINDOW) as usize,
                change_property: linux_dlsym(x11, SYM_X_CHANGE_PROPERTY) as usize,
                get_window_property: linux_dlsym(x11, SYM_X_GET_WINDOW_PROPERTY) as usize,
                convert_selection: linux_dlsym(x11, SYM_X_CONVERT_SELECTION) as usize,
                send_event: linux_dlsym(x11, SYM_X_SEND_EVENT) as usize,
                translate_coordinates: linux_dlsym(x11, SYM_X_TRANSLATE_COORDINATES) as usize,
            };
            if syms.set_error_handler != 0 {
                let set_handler: unsafe extern "C" fn(
                    unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32,
                ) -> *mut c_void = transmute(syms.set_error_handler as *const c_void);
                let _: *mut c_void = set_handler(linux_x11_nonfatal_error_handler);
            }
            syms
        }
    })
}

/// Resolves and caches `libXrandr.so.2` function pointers once per process (eliminates `dlopen` handle leak).
///
/// # Returns
///
/// - `&'static LinuxXRandrSyms` - Cached XRandR symbol table.
pub(crate) fn linux_xrandr_syms() -> &'static LinuxXRandrSyms {
    LINUX_XRANDR_SYMS.get_or_init(|| -> LinuxXRandrSyms {
        // SAFETY: Opens `libXrandr.so.2` once for the process lifetime and resolves static symbol names.
        unsafe {
            let xrandr: *mut c_void = dlopen(LINUX_LIB_XRANDR.as_ptr().cast::<c_char>(), RTLD_LAZY);
            if xrandr.is_null() {
                return LinuxXRandrSyms::default();
            }
            LinuxXRandrSyms {
                get_screen_info: linux_dlsym(xrandr, SYM_XRR_GET_SCREEN_INFO) as usize,
                config_current_rate: linux_dlsym(xrandr, SYM_XRR_CONFIG_CURRENT_RATE) as usize,
                free_screen_config_info: linux_dlsym(xrandr, SYM_XRR_FREE_SCREEN_CONFIG_INFO)
                    as usize,
            }
        }
    })
}

/// Resolves and caches `libXext.so.6` MIT-SHM function pointers once per process.
///
/// # Returns
///
/// - `&'static LinuxXShmSyms` - Cached MIT-SHM symbol table.
pub(crate) fn linux_xshm_syms() -> &'static LinuxXShmSyms {
    LINUX_XSHM_SYMS.get_or_init(|| -> LinuxXShmSyms {
        // SAFETY: Opens `libXext.so.6` once for the process lifetime and resolves MIT-SHM symbols.
        unsafe {
            let xext: *mut c_void = dlopen(LINUX_LIB_XEXT.as_ptr().cast::<c_char>(), RTLD_LAZY);
            if xext.is_null() {
                return LinuxXShmSyms::default();
            }
            LinuxXShmSyms {
                query_extension: linux_dlsym(xext, SYM_XSHM_QUERY_EXTENSION) as usize,
                create_image: linux_dlsym(xext, SYM_XSHM_CREATE_IMAGE) as usize,
                attach: linux_dlsym(xext, SYM_XSHM_ATTACH) as usize,
                detach: linux_dlsym(xext, SYM_XSHM_DETACH) as usize,
                put_image: linux_dlsym(xext, SYM_XSHM_PUT_IMAGE) as usize,
            }
        }
    })
}

/// Resolves and caches `libwayland-client.so.0` + Vulkan Wayland WSI symbols once per process.
///
/// # Returns
///
/// - `&'static LinuxWaylandSyms` - Cached Wayland symbol table.
pub(crate) fn linux_wayland_syms() -> &'static LinuxWaylandSyms {
    LINUX_WAYLAND_SYMS.get_or_init(|| -> LinuxWaylandSyms {
        // SAFETY: Opens `libwayland-client.so.0` and optional `libvulkan.so.1` once for the process lifetime.
        unsafe {
            let vk: *mut c_void = dlopen(LINUX_LIB_VULKAN.as_ptr().cast::<c_char>(), RTLD_LAZY);
            let vulkan_wsi_available: bool =
                !vk.is_null() && !linux_dlsym(vk, SYM_VK_CREATE_WAYLAND_SURFACE).is_null();
            let xlib_vulkan_wsi_available: bool =
                !vk.is_null() && !linux_dlsym(vk, SYM_VK_CREATE_XLIB_SURFACE).is_null();
            let wl: *mut c_void = dlopen(LINUX_LIB_WAYLAND.as_ptr().cast::<c_char>(), RTLD_LAZY);
            if wl.is_null() {
                return LinuxWaylandSyms {
                    vulkan_wsi_available,
                    xlib_vulkan_wsi_available,
                    ..LinuxWaylandSyms::default()
                };
            }
            LinuxWaylandSyms {
                lib: wl as usize,
                display_connect: linux_dlsym(wl, SYM_WL_DISPLAY_CONNECT) as usize,
                display_disconnect: linux_dlsym(wl, SYM_WL_DISPLAY_DISCONNECT) as usize,
                display_dispatch_pending: linux_dlsym(wl, SYM_WL_DISPLAY_DISPATCH_PENDING) as usize,
                display_dispatch: linux_dlsym(wl, SYM_WL_DISPLAY_DISPATCH) as usize,
                display_flush: linux_dlsym(wl, SYM_WL_DISPLAY_FLUSH) as usize,
                display_roundtrip: linux_dlsym(wl, SYM_WL_DISPLAY_ROUNDTRIP) as usize,
                display_get_error: linux_dlsym(wl, SYM_WL_DISPLAY_GET_ERROR) as usize,
                display_get_fd: linux_dlsym(wl, SYM_WL_DISPLAY_GET_FD) as usize,
                display_prepare_read: linux_dlsym(wl, SYM_WL_DISPLAY_PREPARE_READ) as usize,
                display_read_events: linux_dlsym(wl, SYM_WL_DISPLAY_READ_EVENTS) as usize,
                display_cancel_read: linux_dlsym(wl, SYM_WL_DISPLAY_CANCEL_READ) as usize,
                proxy_marshal_flags: linux_dlsym(wl, SYM_WL_PROXY_MARSHAL_FLAGS) as usize,
                proxy_add_listener: linux_dlsym(wl, SYM_WL_PROXY_ADD_LISTENER) as usize,
                proxy_destroy: linux_dlsym(wl, SYM_WL_PROXY_DESTROY) as usize,
                proxy_get_version: linux_dlsym(wl, SYM_WL_PROXY_GET_VERSION) as usize,
                registry_interface: linux_dlsym(wl, SYM_WL_REGISTRY_INTERFACE) as usize,
                compositor_interface: linux_dlsym(wl, SYM_WL_COMPOSITOR_INTERFACE) as usize,
                surface_interface: linux_dlsym(wl, SYM_WL_SURFACE_INTERFACE) as usize,
                shm_interface: linux_dlsym(wl, SYM_WL_SHM_INTERFACE) as usize,
                shm_pool_interface: linux_dlsym(wl, SYM_WL_SHM_POOL_INTERFACE) as usize,
                buffer_interface: linux_dlsym(wl, SYM_WL_BUFFER_INTERFACE) as usize,
                callback_interface: linux_dlsym(wl, SYM_WL_CALLBACK_INTERFACE) as usize,
                seat_interface: linux_dlsym(wl, SYM_WL_SEAT_INTERFACE) as usize,
                keyboard_interface: linux_dlsym(wl, SYM_WL_KEYBOARD_INTERFACE) as usize,
                vulkan_wsi_available,
                xlib_vulkan_wsi_available,
            }
        }
    })
}

/// Resolves and caches `libEGL.so.1`, `libGLESv2.so.2`, and optional `libwayland-egl.so.1` symbols once per process.
///
/// # Returns
///
/// - `&'static LinuxEglGlesSyms` - Cached dynamic EGL/GLES3 symbol table.
pub(crate) fn linux_egl_gles_syms() -> &'static LinuxEglGlesSyms {
    LINUX_EGL_GLES_SYMS.get_or_init(|| -> LinuxEglGlesSyms {
        // SAFETY: Opens Linux EGL, GLESv2, and Wayland-EGL shared libraries once for the process lifetime.
        unsafe {
            let egl: *mut c_void = dlopen(LINUX_LIB_EGL.as_ptr().cast::<c_char>(), RTLD_LAZY);
            let gles: *mut c_void = dlopen(LINUX_LIB_GLESV2.as_ptr().cast::<c_char>(), RTLD_LAZY);
            let wl_egl: *mut c_void =
                dlopen(LINUX_LIB_WAYLAND_EGL.as_ptr().cast::<c_char>(), RTLD_LAZY);
            if egl.is_null() || gles.is_null() {
                return LinuxEglGlesSyms::default();
            }
            let syms: LinuxEglGlesSyms = LinuxEglGlesSyms {
                ready: false,
                wayland_egl_ready: false,
                egl_get_display: linux_dlsym(egl, SYM_EGL_GET_DISPLAY) as usize,
                egl_initialize: linux_dlsym(egl, SYM_EGL_INITIALIZE) as usize,
                egl_bind_api: linux_dlsym(egl, SYM_EGL_BIND_API) as usize,
                egl_choose_config: linux_dlsym(egl, SYM_EGL_CHOOSE_CONFIG) as usize,
                egl_create_context: linux_dlsym(egl, SYM_EGL_CREATE_CONTEXT) as usize,
                egl_create_window_surface: linux_dlsym(egl, SYM_EGL_CREATE_WINDOW_SURFACE) as usize,
                egl_make_current: linux_dlsym(egl, SYM_EGL_MAKE_CURRENT) as usize,
                egl_swap_interval: linux_dlsym(egl, SYM_EGL_SWAP_INTERVAL) as usize,
                egl_swap_buffers: linux_dlsym(egl, SYM_EGL_SWAP_BUFFERS) as usize,
                egl_get_error: linux_dlsym(egl, SYM_EGL_GET_ERROR) as usize,
                egl_destroy_surface: linux_dlsym(egl, SYM_EGL_DESTROY_SURFACE) as usize,
                egl_destroy_context: linux_dlsym(egl, SYM_EGL_DESTROY_CONTEXT) as usize,
                egl_terminate: linux_dlsym(egl, SYM_EGL_TERMINATE) as usize,
                wl_egl_window_create: linux_dlsym(wl_egl, SYM_WL_EGL_WINDOW_CREATE) as usize,
                wl_egl_window_resize: linux_dlsym(wl_egl, SYM_WL_EGL_WINDOW_RESIZE) as usize,
                wl_egl_window_destroy: linux_dlsym(wl_egl, SYM_WL_EGL_WINDOW_DESTROY) as usize,
                gl_create_shader: linux_dlsym(gles, SYM_GL_CREATE_SHADER) as usize,
                gl_shader_source: linux_dlsym(gles, SYM_GL_SHADER_SOURCE) as usize,
                gl_compile_shader: linux_dlsym(gles, SYM_GL_COMPILE_SHADER) as usize,
                gl_get_shaderiv: linux_dlsym(gles, SYM_GL_GET_SHADERIV) as usize,
                gl_delete_shader: linux_dlsym(gles, SYM_GL_DELETE_SHADER) as usize,
                gl_create_program: linux_dlsym(gles, SYM_GL_CREATE_PROGRAM) as usize,
                gl_attach_shader: linux_dlsym(gles, SYM_GL_ATTACH_SHADER) as usize,
                gl_link_program: linux_dlsym(gles, SYM_GL_LINK_PROGRAM) as usize,
                gl_get_programiv: linux_dlsym(gles, SYM_GL_GET_PROGRAMIV) as usize,
                gl_delete_program: linux_dlsym(gles, SYM_GL_DELETE_PROGRAM) as usize,
                gl_use_program: linux_dlsym(gles, SYM_GL_USE_PROGRAM) as usize,
                gl_get_uniform_location: linux_dlsym(gles, SYM_GL_GET_UNIFORM_LOCATION) as usize,
                gl_uniform1i: linux_dlsym(gles, SYM_GL_UNIFORM1I) as usize,
                gl_uniform1f: linux_dlsym(gles, GPU_GL_SYM_UNIFORM1F) as usize,
                gl_uniform2f: linux_dlsym(gles, SYM_GL_UNIFORM2F) as usize,
                gl_gen_vertex_arrays: linux_dlsym(gles, SYM_GL_GEN_VERTEX_ARRAYS) as usize,
                gl_bind_vertex_array: linux_dlsym(gles, SYM_GL_BIND_VERTEX_ARRAY) as usize,
                gl_delete_vertex_arrays: linux_dlsym(gles, SYM_GL_DELETE_VERTEX_ARRAYS) as usize,
                gl_gen_buffers: linux_dlsym(gles, SYM_GL_GEN_BUFFERS) as usize,
                gl_bind_buffer: linux_dlsym(gles, SYM_GL_BIND_BUFFER) as usize,
                gl_buffer_data: linux_dlsym(gles, SYM_GL_BUFFER_DATA) as usize,
                gl_buffer_sub_data: linux_dlsym(gles, SYM_GL_BUFFER_SUB_DATA) as usize,
                gl_delete_buffers: linux_dlsym(gles, SYM_GL_DELETE_BUFFERS) as usize,
                gl_enable_vertex_attrib_array: linux_dlsym(gles, SYM_GL_ENABLE_VERTEX_ATTRIB_ARRAY)
                    as usize,
                gl_vertex_attrib_pointer: linux_dlsym(gles, SYM_GL_VERTEX_ATTRIB_POINTER) as usize,
                gl_vertex_attrib_ipointer: linux_dlsym(gles, SYM_GL_VERTEX_ATTRIB_IPOINTER)
                    as usize,
                gl_vertex_attrib_divisor: linux_dlsym(gles, SYM_GL_VERTEX_ATTRIB_DIVISOR) as usize,
                gl_gen_textures: linux_dlsym(gles, SYM_GL_GEN_TEXTURES) as usize,
                gl_bind_texture: linux_dlsym(gles, SYM_GL_BIND_TEXTURE) as usize,
                gl_tex_parameteri: linux_dlsym(gles, SYM_GL_TEX_PARAMETERI) as usize,
                gl_tex_storage_2d: linux_dlsym(gles, SYM_GL_TEX_STORAGE_2D) as usize,
                gl_tex_image_2d: linux_dlsym(gles, SYM_GL_TEX_IMAGE_2D) as usize,
                gl_tex_sub_image_2d: linux_dlsym(gles, SYM_GL_TEX_SUB_IMAGE_2D) as usize,
                gl_delete_textures: linux_dlsym(gles, SYM_GL_DELETE_TEXTURES) as usize,
                gl_active_texture: linux_dlsym(gles, SYM_GL_ACTIVE_TEXTURE) as usize,
                gl_pixel_storei: linux_dlsym(gles, SYM_GL_PIXEL_STOREI) as usize,
                gl_viewport: linux_dlsym(gles, SYM_GL_VIEWPORT) as usize,
                gl_enable: linux_dlsym(gles, SYM_GL_ENABLE) as usize,
                gl_disable: linux_dlsym(gles, SYM_GL_DISABLE) as usize,
                gl_blend_func_separate: linux_dlsym(gles, SYM_GL_BLEND_FUNC_SEPARATE) as usize,
                gl_scissor: linux_dlsym(gles, SYM_GL_SCISSOR) as usize,
                gl_clear_color: linux_dlsym(gles, SYM_GL_CLEAR_COLOR) as usize,
                gl_clear: linux_dlsym(gles, SYM_GL_CLEAR) as usize,
                gl_draw_arrays_instanced: linux_dlsym(gles, SYM_GL_DRAW_ARRAYS_INSTANCED) as usize,
                gl_draw_arrays: linux_dlsym(gles, SYM_GL_DRAW_ARRAYS) as usize,
                gl_uniform4f: linux_dlsym(gles, SYM_GL_UNIFORM4F) as usize,
                gl_uniform_matrix4fv: linux_dlsym(gles, SYM_GL_UNIFORM_MATRIX4FV) as usize,
                gl_get_integerv: linux_dlsym(gles, SYM_GL_GET_INTEGERV) as usize,
                gl_gen_framebuffers: linux_dlsym(gles, SYM_GL_GEN_FRAMEBUFFERS) as usize,
                gl_bind_framebuffer: linux_dlsym(gles, SYM_GL_BIND_FRAMEBUFFER) as usize,
                gl_framebuffer_texture_2d: linux_dlsym(gles, SYM_GL_FRAMEBUFFER_TEXTURE_2D)
                    as usize,
                gl_delete_framebuffers: linux_dlsym(gles, SYM_GL_DELETE_FRAMEBUFFERS) as usize,
                gl_gen_renderbuffers: linux_dlsym(gles, SYM_GL_GEN_RENDERBUFFERS) as usize,
                gl_bind_renderbuffer: linux_dlsym(gles, SYM_GL_BIND_RENDERBUFFER) as usize,
                gl_renderbuffer_storage: linux_dlsym(gles, SYM_GL_RENDERBUFFER_STORAGE) as usize,
                gl_framebuffer_renderbuffer: linux_dlsym(gles, SYM_GL_FRAMEBUFFER_RENDERBUFFER)
                    as usize,
                gl_delete_renderbuffers: linux_dlsym(gles, SYM_GL_DELETE_RENDERBUFFERS) as usize,
                gl_depth_mask: linux_dlsym(gles, SYM_GL_DEPTH_MASK) as usize,
                gl_depth_func: linux_dlsym(gles, SYM_GL_DEPTH_FUNC) as usize,
                gl_clear_depthf: linux_dlsym(gles, SYM_GL_CLEAR_DEPTHF) as usize,
                gl_draw_elements_instanced: linux_dlsym(gles, SYM_GL_DRAW_ELEMENTS_INSTANCED)
                    as usize,
                gl_uniform4i: linux_dlsym(gles, SYM_GL_UNIFORM4I) as usize,
                gl_uniform4fv: linux_dlsym(gles, SYM_GL_UNIFORM4FV) as usize,
                gl_disable_vertex_attrib_array: linux_dlsym(
                    gles,
                    SYM_GL_DISABLE_VERTEX_ATTRIB_ARRAY,
                ) as usize,
                gl_vertex_attrib_i4ui: linux_dlsym(gles, SYM_GL_VERTEX_ATTRIB_I4UI) as usize,
                gl_vertex_attrib_4f: linux_dlsym(gles, SYM_GL_VERTEX_ATTRIB_4F) as usize,
                gl_program_parameteri: linux_dlsym(gles, SYM_GL_PROGRAM_PARAMETERI) as usize,
                gl_get_program_binary: linux_dlsym(gles, SYM_GL_GET_PROGRAM_BINARY) as usize,
                gl_program_binary: linux_dlsym(gles, SYM_GL_PROGRAM_BINARY) as usize,
                gl_get_string: linux_dlsym(gles, SYM_GL_GET_STRING) as usize,
            };
            let core_ok: bool = syms.get_egl_get_display() != 0
                && syms.get_egl_initialize() != 0
                && syms.get_egl_choose_config() != 0
                && syms.get_egl_create_context() != 0
                && syms.get_egl_create_window_surface() != 0
                && syms.get_egl_make_current() != 0
                && syms.get_egl_swap_buffers() != 0
                && syms.get_gl_create_shader() != 0
                && syms.get_gl_create_program() != 0
                && syms.get_gl_draw_arrays_instanced() != 0
                && syms.get_gl_vertex_attrib_divisor() != 0;
            let wl_ok: bool = syms.get_wl_egl_window_create() != 0
                && syms.get_wl_egl_window_resize() != 0
                && syms.get_wl_egl_window_destroy() != 0;
            LinuxEglGlesSyms {
                ready: core_ok,
                wayland_egl_ready: core_ok && wl_ok,
                ..syms
            }
        }
    })
}

/// Creates a non-blocking close-on-exec POSIX wakeup pipe pair `(read_fd, write_fd)` for interrupting `poll()`.
///
/// # Returns
///
/// - `(i32, i32)` - `(read_fd, write_fd)` or `(-1, -1)` if pipe creation failed.
pub(crate) fn linux_create_wake_pipe() -> (i32, i32) {
    let mut fds: [i32; 2] = [-1, -1];
    // SAFETY: Standard Linux `pipe2` syscall writing two file descriptors into `fds`.
    let rc: i32 = unsafe { pipe2(fds.as_mut_ptr(), LINUX_PIPE_NONBLOCK_CLOEXEC) };
    if rc == 0 { (fds[0], fds[1]) } else { (-1, -1) }
}

/// Closes both ends of the Linux wakeup pipe when all native windows have been closed.
///
/// # Arguments
///
/// - `i32` - Pipe read file descriptor (`< 0` is ignored).
/// - `i32` - Pipe write file descriptor (`< 0` is ignored).
pub(crate) fn linux_close_wake_pipe(read_fd: i32, write_fd: i32) {
    // SAFETY: Closes owned pipe file descriptors created by `linux_create_wake_pipe`.
    unsafe {
        if read_fd >= 0 {
            let _: i32 = close(read_fd);
        }
        if write_fd >= 0 {
            let _: i32 = close(write_fd);
        }
    }
}

/// Writes a single wakeup byte into `write_fd` so a thread blocked in `poll(display_fd, wakeup_pipe)` resumes immediately.
///
/// # Arguments
///
/// - `i32` - Non-blocking wakeup pipe write descriptor.
///
/// # Returns
///
/// - `bool` - `true` when the byte was written.
pub(crate) fn linux_signal_wake_pipe(write_fd: i32) -> bool {
    if write_fd < 0 {
        return false;
    }
    let byte: [u8; 1] = [1];
    // SAFETY: Writes 1 byte to a valid non-blocking pipe write descriptor.
    unsafe { write(write_fd, byte.as_ptr().cast::<c_void>(), 1) == 1 }
}

/// Signals the currently registered active `LinuxPlatform` wakeup pipe so idle `poll()` resumes immediately from background threads.
///
/// # Returns
///
/// - `bool` - `true` when a wakeup byte was written to the active wake pipe.
pub(crate) fn linux_wake_active_event_loop() -> bool {
    let write_fd: i32 = LINUX_ACTIVE_WAKE_WRITE_FD.load(Ordering::Acquire);
    linux_signal_wake_pipe(write_fd)
}

/// Drains all queued bytes from the non-blocking wakeup pipe read descriptor.
///
/// # Arguments
///
/// - `i32` - Non-blocking wakeup pipe read descriptor.
pub(crate) fn linux_drain_wake_pipe(read_fd: i32) {
    if read_fd < 0 {
        return;
    }
    let mut scratch: [u8; 64] = [0; 64];
    // SAFETY: Drains non-blocking wakeup bytes until EAGAIN/EOF.
    unsafe {
        while read(
            read_fd,
            scratch.as_mut_ptr().cast::<c_void>(),
            scratch.len(),
        ) > 0
        {}
    }
}

/// Wayland `wl_callback.done` listener callback clearing the surface's pending VSync flag and destroying the one-shot `wl_callback` proxy.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to the surface's heap-stable `AtomicBool` VSync latch.
/// - `*mut c_void` - Completed `wl_callback*` proxy handle.
/// - `u32` - Compositor frame timestamp in milliseconds.
pub(crate) unsafe extern "C" fn linux_wl_frame_callback_done(
    data: *mut c_void,
    callback: *mut c_void,
    _callback_data: u32,
) {
    if !data.is_null() {
        // SAFETY: `data` points to `LinuxEglGlesSurface::vsync_pending` alive for the surface lifetime.
        let pending: &AtomicBool = unsafe { &*data.cast::<AtomicBool>() };
        pending.store(false, Ordering::Release);
    }
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if !callback.is_null() && wl.proxy_destroy != 0 {
        // SAFETY: Destroys the one-shot Wayland frame callback proxy delivered by the compositor.
        unsafe {
            let destroy_fn: unsafe extern "C" fn(*mut c_void) =
                transmute(wl.proxy_destroy as *const c_void);
            destroy_fn(callback);
        }
    }
}

/// Requests a `wl_surface.frame` VSync callback on `wl_surface` bound to `vsync_flag`.
///
/// # Arguments
///
/// - `usize` - Live `wl_surface*` proxy handle.
/// - `&AtomicBool` - Surface-owned VSync pending latch cleared when compositor emits `wl_callback.done`.
///
/// # Returns
///
/// - `bool` - `true` when `wl_surface.frame` was successfully armed.
pub(crate) fn linux_wl_arm_frame_callback(wl_surface: usize, vsync_flag: &AtomicBool) -> bool {
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl_surface == 0
        || wl.proxy_marshal_flags == 0
        || wl.proxy_add_listener == 0
        || wl.callback_interface == 0
    {
        return false;
    }
    if vsync_flag.swap(true, Ordering::AcqRel) {
        return true;
    }
    // SAFETY: Standard Wayland `wl_surface.frame` (opcode 3) returning a new `wl_callback*`.
    unsafe {
        let marshal: unsafe extern "C" fn(
            *mut c_void,
            u32,
            *const c_void,
            u32,
            u32,
            ...
        ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
        let add_listener: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> i32 =
            transmute(wl.proxy_add_listener as *const c_void);
        let cb: *mut c_void = marshal(
            wl_surface as *mut c_void,
            WL_OPCODE_SURFACE_FRAME,
            wl.callback_interface as *const c_void,
            1,
            0,
            null_mut::<c_void>(),
        );
        if cb.is_null() {
            vsync_flag.store(false, Ordering::Release);
            return false;
        }
        let listener_ptr: *const c_void =
            (&WL_CALLBACK_LISTENER as *const WlCallbackListener).cast();
        let data_ptr: *mut c_void = (vsync_flag as *const AtomicBool).cast_mut().cast();
        let _: i32 = add_listener(cb, listener_ptr, data_ptr);
        true
    }
}

/// Compiles a GLES 3.0 shader stage from UTF-8 source via dynamically loaded `libGLESv2.so.2`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `u32` - Shader stage (`LINUX_GL_VERTEX_SHADER` or `LINUX_GL_FRAGMENT_SHADER`).
/// - `&str` - GLSL ES 3.0 source code.
///
/// # Returns
///
/// - `Option<u32>` - Compiled GL shader object ID on success.
unsafe fn linux_gles_compile_shader(
    syms: &LinuxEglGlesSyms,
    stage: u32,
    source: &str,
) -> Option<u32> {
    // SAFETY: Invokes standard GLES 3.0 shader compilation entry points resolved from `libGLESv2.so.2`.
    unsafe {
        let create_shader: unsafe extern "C" fn(u32) -> u32 =
            transmute(syms.get_gl_create_shader() as *const c_void);
        let shader_source: unsafe extern "C" fn(u32, i32, *const *const c_char, *const i32) =
            transmute(syms.get_gl_shader_source() as *const c_void);
        let compile_shader: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_compile_shader() as *const c_void);
        let get_shaderiv: unsafe extern "C" fn(u32, u32, *mut i32) =
            transmute(syms.get_gl_get_shaderiv() as *const c_void);
        let delete_shader: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_delete_shader() as *const c_void);
        let shader: u32 = create_shader(stage);
        if shader == 0 {
            return None;
        }
        let ptrs: [*const c_char; 1] = [source.as_ptr().cast::<c_char>()];
        let lens: [i32; 1] = [source.len() as i32];
        shader_source(shader, 1, ptrs.as_ptr(), lens.as_ptr());
        compile_shader(shader);
        let mut ok: i32 = 0;
        get_shaderiv(shader, LINUX_GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            delete_shader(shader);
            return None;
        }
        Some(shader)
    }
}

/// Initializes a single persistent GLES3 texture with `GL_LINEAR` + `GL_CLAMP_TO_EDGE` filtering and initial pixel upload.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `u32` - Internal GL format (`LINUX_GL_R8` or `LINUX_GL_RGBA8`).
/// - `u32` - Pixel format (`LINUX_GL_RED` or `LINUX_GL_RGBA`).
/// - `u32` - Width in texels.
/// - `u32` - Height in texels.
/// - `&[u8]` - Initial texel payload.
/// - `i32` - Unpack byte alignment (`1` or `4`).
///
/// # Returns
///
/// - `u32` - Created GL texture object ID.
unsafe fn linux_gles_create_texture(
    syms: &LinuxEglGlesSyms,
    internal_fmt: u32,
    pixel_fmt: u32,
    width: u32,
    height: u32,
    pixels: &[u8],
    alignment: i32,
) -> u32 {
    // SAFETY: Standard GLES 3.0 texture allocation via dynamically loaded `libGLESv2.so.2`.
    unsafe {
        let gen_textures: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_textures() as *const c_void);
        let bind_texture: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let tex_param: unsafe extern "C" fn(u32, u32, i32) =
            transmute(syms.get_gl_tex_parameteri() as *const c_void);
        let pixel_store: unsafe extern "C" fn(u32, i32) =
            transmute(syms.get_gl_pixel_storei() as *const c_void);
        let tex_sub: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            transmute(syms.get_gl_tex_sub_image_2d() as *const c_void);
        let mut tex: u32 = 0;
        gen_textures(1, &mut tex);
        bind_texture(LINUX_GL_TEXTURE_2D, tex);
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MIN_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MAG_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_WRAP_S,
            LINUX_GL_CLAMP_TO_EDGE,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_WRAP_T,
            LINUX_GL_CLAMP_TO_EDGE,
        );
        pixel_store(LINUX_GL_UNPACK_ALIGNMENT, alignment);
        pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
        if syms.get_gl_tex_storage_2d() != 0 {
            let tex_storage: unsafe extern "C" fn(u32, i32, u32, i32, i32) =
                transmute(syms.get_gl_tex_storage_2d() as *const c_void);
            tex_storage(
                LINUX_GL_TEXTURE_2D,
                1,
                internal_fmt,
                width.max(1) as i32,
                height.max(1) as i32,
            );
            tex_sub(
                LINUX_GL_TEXTURE_2D,
                0,
                0,
                0,
                width.max(1) as i32,
                height.max(1) as i32,
                pixel_fmt,
                LINUX_GL_UNSIGNED_BYTE,
                pixels.as_ptr().cast::<c_void>(),
            );
        } else {
            let tex_image: unsafe extern "C" fn(
                u32,
                i32,
                i32,
                i32,
                i32,
                i32,
                u32,
                u32,
                *const c_void,
            ) = transmute(syms.get_gl_tex_image_2d() as *const c_void);
            tex_image(
                LINUX_GL_TEXTURE_2D,
                0,
                internal_fmt as i32,
                width.max(1) as i32,
                height.max(1) as i32,
                0,
                pixel_fmt,
                LINUX_GL_UNSIGNED_BYTE,
                pixels.as_ptr().cast::<c_void>(),
            );
        }
        tex
    }
}

/// Initializes a dynamic EGL + GLES 3.0 instanced uber-shader presentation surface over Wayland (`wl_egl_window`) or X11 (`Window`).
///
/// # Arguments
///
/// - `bool` - `true` for Wayland (`wl_display*` + `wl_surface*`), `false` for X11 (`Display*` + `Window`).
/// - `usize` - Native display pointer (`wl_display*` or X11 `Display*`).
/// - `u64` - Native window handle (`wl_surface*` cast to `u64` or X11 `Window` XID).
/// - `u32` - Initial physical width in pixels.
/// - `u32` - Initial physical height in pixels.
///
/// # Returns
///
/// - `Option<LinuxEglGlesSurface>` - Initialized EGL/GLES3 presenter, or `None` when EGL/GLES3 is unavailable.
pub(crate) fn linux_egl_create_surface(
    is_wayland: bool,
    display: usize,
    window: u64,
    width: u32,
    height: u32,
) -> Option<LinuxEglGlesSurface> {
    if width == 0 || height == 0 {
        return None;
    }
    let syms: &LinuxEglGlesSyms = linux_egl_gles_syms();
    if display == 0 || window == 0 || !syms.get_ready() {
        return None;
    }
    if is_wayland && !syms.get_wayland_egl_ready() {
        return None;
    }
    let w: u32 = width.clamp(1, LINUX_GLES_MAX_TEXTURE_DIM);
    let h: u32 = height.clamp(1, LINUX_GLES_MAX_TEXTURE_DIM);
    // SAFETY: Dynamically invokes standard EGL 1.4/1.5 + GLES 3.0 + Wayland-EGL functions with null checks.
    unsafe {
        let egl_get_display: unsafe extern "C" fn(*mut c_void) -> *mut c_void =
            transmute(syms.get_egl_get_display() as *const c_void);
        let egl_initialize: unsafe extern "C" fn(*mut c_void, *mut i32, *mut i32) -> u32 =
            transmute(syms.get_egl_initialize() as *const c_void);
        let egl_bind_api: unsafe extern "C" fn(u32) -> u32 =
            transmute(syms.get_egl_bind_api() as *const c_void);
        let egl_choose_config: unsafe extern "C" fn(
            *mut c_void,
            *const i32,
            *mut *mut c_void,
            i32,
            *mut i32,
        ) -> u32 = transmute(syms.get_egl_choose_config() as *const c_void);
        let egl_create_context: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *const i32,
        ) -> *mut c_void = transmute(syms.get_egl_create_context() as *const c_void);
        let egl_create_window_surface: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            *const i32,
        ) -> *mut c_void = transmute(syms.get_egl_create_window_surface() as *const c_void);
        let egl_make_current: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> u32 = transmute(syms.get_egl_make_current() as *const c_void);
        let egl_swap_interval: unsafe extern "C" fn(*mut c_void, i32) -> u32 =
            transmute(syms.get_egl_swap_interval() as *const c_void);
        let egl_dpy: *mut c_void = egl_get_display(display as *mut c_void);
        if egl_dpy.is_null() {
            return None;
        }
        let mut major: i32 = 0;
        let mut minor: i32 = 0;
        if egl_initialize(egl_dpy, &mut major, &mut minor) == 0 {
            return None;
        }
        let _: u32 = egl_bind_api(LINUX_EGL_OPENGL_ES_API);
        let cfg_attribs: [i32; 13] = [
            LINUX_EGL_SURFACE_TYPE,
            LINUX_EGL_WINDOW_BIT,
            LINUX_EGL_RENDERABLE_TYPE,
            LINUX_EGL_OPENGL_ES3_BIT,
            LINUX_EGL_RED_SIZE,
            8,
            LINUX_EGL_GREEN_SIZE,
            8,
            LINUX_EGL_BLUE_SIZE,
            8,
            LINUX_EGL_ALPHA_SIZE,
            8,
            LINUX_EGL_NONE,
        ];
        let mut cfg: *mut c_void = null_mut();
        let mut num_cfg: i32 = 0;
        if egl_choose_config(egl_dpy, cfg_attribs.as_ptr(), &mut cfg, 1, &mut num_cfg) == 0
            || num_cfg < 1
            || cfg.is_null()
        {
            return None;
        }
        let ctx_attribs: [i32; 3] = [LINUX_EGL_CONTEXT_CLIENT_VERSION, 3, LINUX_EGL_NONE];
        let egl_ctx: *mut c_void =
            egl_create_context(egl_dpy, cfg, null_mut(), ctx_attribs.as_ptr());
        if egl_ctx.is_null() {
            return None;
        }
        let mut wl_egl_win: usize = 0;
        let native_win_handle: usize = if is_wayland {
            let create_wl_egl: unsafe extern "C" fn(*mut c_void, i32, i32) -> *mut c_void =
                transmute(syms.get_wl_egl_window_create() as *const c_void);
            let created: *mut c_void =
                create_wl_egl(window as usize as *mut c_void, w as i32, h as i32);
            if created.is_null() {
                return None;
            }
            wl_egl_win = created as usize;
            wl_egl_win
        } else {
            window as usize
        };
        let egl_surf: *mut c_void =
            egl_create_window_surface(egl_dpy, cfg, native_win_handle, null());
        let mut state: LinuxEglGlesSurface = LinuxEglGlesSurface {
            egl_display: egl_dpy as usize,
            egl_context: egl_ctx as usize,
            egl_surface: egl_surf as usize,
            wl_egl_window: wl_egl_win,
            program: 0,
            vao: 0,
            quad_vbo: 0,
            instance_vbo: 0,
            instance_vbo_cap: 0,
            glyph_r8_tex: 0,
            glyph_r8_w: 1,
            glyph_r8_h: 1,
            glyph_r8_rev: 0,
            glyph_rgba8_tex: 0,
            image_tex: 0,
            image_w: 1,
            image_h: 1,
            image_rev: 0,
            external_tex: 0,
            viewport_loc: -1,
            scroll_loc: -1,
            width: w,
            height: h,
            is_wayland,
            vsync_enabled: false,
            max_tex_dim: 4096,
            scene: None,
            blur: None,
            scratch_prims: Vec::new(),
            scratch_ranges: Vec::new(),
            vsync_pending: Box::new(AtomicBool::new(false)),
        };
        if egl_surf.is_null() || egl_make_current(egl_dpy, egl_surf, egl_surf, egl_ctx) == 0 {
            return None;
        }
        if syms.get_egl_swap_interval() != 0 {
            let _: u32 = egl_swap_interval(egl_dpy, 0);
        }
        if syms.get_gl_get_integerv() != 0 {
            let get_int: unsafe extern "C" fn(u32, *mut i32) =
                transmute(syms.get_gl_get_integerv() as *const c_void);
            let mut max_tex: i32 = 4096;
            get_int(LINUX_GL_MAX_TEXTURE_SIZE, &mut max_tex);
            if max_tex > 0 {
                state.set_max_tex_dim((max_tex as u32).clamp(256, 8192));
            }
        }
        let vs: u32 =
            linux_gles_compile_shader(syms, LINUX_GL_VERTEX_SHADER, GLSL_ES3_UI_VERTEX_SHADER)?;
        let fs: u32 = match linux_gles_compile_shader(
            syms,
            LINUX_GL_FRAGMENT_SHADER,
            GLSL_ES3_UI_FRAGMENT_SHADER,
        ) {
            Some(shader) => shader,
            None => {
                let delete_shader: unsafe extern "C" fn(u32) =
                    transmute(syms.get_gl_delete_shader() as *const c_void);
                delete_shader(vs);
                return None;
            }
        };
        let create_program: unsafe extern "C" fn() -> u32 =
            transmute(syms.get_gl_create_program() as *const c_void);
        let attach_shader: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_attach_shader() as *const c_void);
        let link_program: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_link_program() as *const c_void);
        let get_programiv: unsafe extern "C" fn(u32, u32, *mut i32) =
            transmute(syms.get_gl_get_programiv() as *const c_void);
        let delete_shader: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_delete_shader() as *const c_void);
        let program: u32 = create_program();
        attach_shader(program, vs);
        attach_shader(program, fs);
        link_program(program);
        delete_shader(vs);
        delete_shader(fs);
        let mut linked: i32 = 0;
        get_programiv(program, LINUX_GL_LINK_STATUS, &mut linked);
        if linked == 0 {
            let delete_program: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_delete_program() as *const c_void);
            delete_program(program);
            return None;
        }
        state.set_program(program);
        let use_program: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let get_uniform: unsafe extern "C" fn(u32, *const c_char) -> i32 =
            transmute(syms.get_gl_get_uniform_location() as *const c_void);
        let uniform1i: unsafe extern "C" fn(i32, i32) =
            transmute(syms.get_gl_uniform1i() as *const c_void);
        use_program(program);
        state.set_viewport_loc(get_uniform(
            program,
            LINUX_GL_UNIFORM_VIEWPORT.as_ptr().cast::<c_char>(),
        ));
        state.set_scroll_loc(get_uniform(
            program,
            LINUX_GL_UNIFORM_SCROLL_OFFSET.as_ptr().cast::<c_char>(),
        ));
        let u_gr8: i32 = get_uniform(program, LINUX_GL_UNIFORM_GLYPH_R8.as_ptr().cast::<c_char>());
        if u_gr8 >= 0 {
            uniform1i(u_gr8, 0);
        }
        let u_grgba: i32 = get_uniform(
            program,
            LINUX_GL_UNIFORM_GLYPH_RGBA8.as_ptr().cast::<c_char>(),
        );
        if u_grgba >= 0 {
            uniform1i(u_grgba, 1);
        }
        let u_img: i32 = get_uniform(
            program,
            LINUX_GL_UNIFORM_IMAGE_TEX.as_ptr().cast::<c_char>(),
        );
        if u_img >= 0 {
            uniform1i(u_img, 2);
        }
        let u_ext: i32 = get_uniform(
            program,
            LINUX_GL_UNIFORM_EXTERNAL_TEX.as_ptr().cast::<c_char>(),
        );
        if u_ext >= 0 {
            uniform1i(u_ext, 3);
        }
        let gen_vaos: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_vertex_arrays() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let gen_bufs: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_buffers() as *const c_void);
        let bind_buf: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_buffer() as *const c_void);
        let buf_data: unsafe extern "C" fn(u32, isize, *const c_void, u32) =
            transmute(syms.get_gl_buffer_data() as *const c_void);
        let enable_attrib: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_enable_vertex_attrib_array() as *const c_void);
        let attrib_ptr: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_pointer() as *const c_void);
        let mut vao: u32 = 0;
        let mut bufs: [u32; 2] = [0; 2];
        gen_vaos(1, &mut vao);
        gen_bufs(2, bufs.as_mut_ptr());
        state.set_vao(vao);
        state.set_quad_vbo(bufs[0]);
        state.set_instance_vbo(bufs[1]);
        bind_vao(vao);
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[0]);
        buf_data(
            LINUX_GL_ARRAY_BUFFER,
            (LINUX_GL_UNIT_QUAD.len() * size_of::<f32>()) as isize,
            LINUX_GL_UNIT_QUAD.as_ptr().cast::<c_void>(),
            LINUX_GL_STATIC_DRAW,
        );
        enable_attrib(0);
        attrib_ptr(
            0,
            2,
            LINUX_GL_FLOAT,
            0,
            (2 * size_of::<f32>()) as i32,
            null(),
        );
        let one_r8: [u8; 1] = [255];
        let one_rgba: [u8; 4] = [255, 255, 255, 255];
        state.set_glyph_r8_tex(linux_gles_create_texture(
            syms,
            LINUX_GL_R8,
            LINUX_GL_RED,
            1,
            1,
            &one_r8,
            1,
        ));
        state.set_glyph_rgba8_tex(linux_gles_create_texture(
            syms,
            LINUX_GL_RGBA8,
            LINUX_GL_RGBA,
            1,
            1,
            &one_rgba,
            4,
        ));
        state.set_image_tex(linux_gles_create_texture(
            syms,
            LINUX_GL_RGBA8,
            LINUX_GL_RGBA,
            1,
            1,
            &one_rgba,
            4,
        ));
        state.set_external_tex(linux_gles_create_texture(
            syms,
            LINUX_GL_RGBA8,
            LINUX_GL_RGBA,
            1,
            1,
            &one_rgba,
            4,
        ));
        Some(state)
    }
}

/// Binds instanced 64-byte `GpuPrimitiveInstance` vertex attributes starting at byte offset `base_bytes`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `u32` - Streaming instance VBO handle.
/// - `usize` - Base byte offset (`base_instance * 64`).
unsafe fn linux_gles_bind_instance_attribs(
    syms: &LinuxEglGlesSyms,
    instance_vbo: u32,
    base_bytes: usize,
) {
    // SAFETY: Standard GLES 3.0 instanced attribute setup using `gles3_ui_instance_attribs()`.
    unsafe {
        let bind_buf: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_buffer() as *const c_void);
        let enable_attrib: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_enable_vertex_attrib_array() as *const c_void);
        let attrib_ptr: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_pointer() as *const c_void);
        let attrib_iptr: unsafe extern "C" fn(u32, i32, u32, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_ipointer() as *const c_void);
        let attrib_div: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_vertex_attrib_divisor() as *const c_void);
        bind_buf(LINUX_GL_ARRAY_BUFFER, instance_vbo);
        let attribs: [Gles3InstanceAttribSpec; 5] = gles3_ui_instance_attribs();
        for spec in attribs.iter() {
            let loc: u32 = spec.get_location();
            let offset: *const c_void =
                (base_bytes.saturating_add(spec.get_byte_offset())) as *const c_void;
            enable_attrib(loc);
            if spec.get_is_integer() {
                attrib_iptr(
                    loc,
                    spec.get_components(),
                    LINUX_GL_UNSIGNED_INT,
                    spec.get_stride(),
                    offset,
                );
            } else {
                attrib_ptr(
                    loc,
                    spec.get_components(),
                    LINUX_GL_FLOAT,
                    0,
                    spec.get_stride(),
                    offset,
                );
            }
            attrib_div(loc, 1);
        }
    }
}

/// Renders a compiled `DirectGpuFrameBatch` directly via dynamic EGL/GLES3 `glDrawArraysInstanced`, arming `wl_surface.frame` VSync pacing on Wayland.
///
/// # Arguments
///
/// - `&mut LinuxEglGlesSurface` - Live EGL/GLES3 presentation surface.
/// - `usize` - Wayland `wl_surface*` proxy (`0` on X11).
/// - `&DirectGpuFrameBatch` - Compiled 64-byte `GpuPrimitiveInstance` batch and optional atlas updates.
///
/// # Returns
///
/// - `Result<(), PlatformError>` - Presentation status (`Err` triggers clean `wl_shm`/X11 fallback).
pub(crate) fn linux_egl_present_batch(
    surface: &mut LinuxEglGlesSurface,
    wl_surface: usize,
    batch: &DirectGpuFrameBatch,
) -> Result<(), PlatformError> {
    let syms: &LinuxEglGlesSyms = linux_egl_gles_syms();
    if !syms.get_ready()
        || surface.get_egl_display() == 0
        || surface.get_egl_surface() == 0
        || surface.get_egl_context() == 0
    {
        return Err(PlatformError::SurfaceError(
            ERR_LINUX_EGL_UNAVAILABLE.to_string(),
        ));
    }
    // SAFETY: Dynamically invokes bound EGL + GLES 3.0 functions on the active surface context.
    unsafe {
        let (vw, vh): (u32, u32) = linux_egl_sync_surface_size(
            syms,
            surface,
            batch.get_viewport_width(),
            batch.get_viewport_height(),
        );
        let egl_make_current: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> u32 = transmute(syms.get_egl_make_current() as *const c_void);
        if egl_make_current(
            surface.get_egl_display() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
            surface.get_egl_context() as *mut c_void,
        ) == 0
        {
            return Err(linux_egl_failure_error(syms));
        }
        let active_tex: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_active_texture() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let pixel_store: unsafe extern "C" fn(u32, i32) =
            transmute(syms.get_gl_pixel_storei() as *const c_void);
        let tex_sub: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            transmute(syms.get_gl_tex_sub_image_2d() as *const c_void);
        let del_tex: unsafe extern "C" fn(i32, *const u32) =
            transmute(syms.get_gl_delete_textures() as *const c_void);
        if let Some(glyph_atlas) = batch.glyph_r8_atlas_ref()
            && glyph_atlas.get_width() > 0
            && glyph_atlas.get_height() > 0
            && glyph_atlas.get_revision() != surface.get_glyph_r8_rev()
        {
            let gw: u32 = glyph_atlas.get_width();
            let gh: u32 = glyph_atlas.get_height();
            active_tex(LINUX_GL_TEXTURE0);
            if gw == surface.get_glyph_r8_w() && gh == surface.get_glyph_r8_h() {
                bind_tex(LINUX_GL_TEXTURE_2D, surface.get_glyph_r8_tex());
                pixel_store(LINUX_GL_UNPACK_ALIGNMENT, 1);
                pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
                tex_sub(
                    LINUX_GL_TEXTURE_2D,
                    0,
                    0,
                    0,
                    gw as i32,
                    gh as i32,
                    LINUX_GL_RED,
                    LINUX_GL_UNSIGNED_BYTE,
                    glyph_atlas.get_pixels().as_ptr().cast::<c_void>(),
                );
            } else {
                let old_tex: u32 = surface.get_glyph_r8_tex();
                if old_tex != 0 {
                    del_tex(1, &old_tex);
                }
                let new_tex: u32 = linux_gles_create_texture(
                    syms,
                    LINUX_GL_R8,
                    LINUX_GL_RED,
                    gw,
                    gh,
                    &glyph_atlas.get_pixels()[..],
                    1,
                );
                surface.set_glyph_r8_tex(new_tex);
                surface.set_glyph_r8_w(gw);
                surface.set_glyph_r8_h(gh);
            }
            surface.set_glyph_r8_rev(glyph_atlas.get_revision());
        }
        if let Some(img_atlas) = batch.image_rgba8_atlas_ref()
            && img_atlas.get_width() > 0
            && img_atlas.get_height() > 0
            && img_atlas.get_revision() != surface.get_image_rev()
        {
            let iw: u32 = img_atlas.get_width();
            let ih: u32 = img_atlas.get_height();
            active_tex(LINUX_GL_TEXTURE2);
            if iw == surface.get_image_w() && ih == surface.get_image_h() {
                bind_tex(LINUX_GL_TEXTURE_2D, surface.get_image_tex());
                pixel_store(LINUX_GL_UNPACK_ALIGNMENT, 4);
                pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
                tex_sub(
                    LINUX_GL_TEXTURE_2D,
                    0,
                    0,
                    0,
                    iw as i32,
                    ih as i32,
                    LINUX_GL_RGBA,
                    LINUX_GL_UNSIGNED_BYTE,
                    img_atlas.get_pixels().as_ptr().cast::<c_void>(),
                );
            } else {
                let old_tex: u32 = surface.get_image_tex();
                if old_tex != 0 {
                    del_tex(1, &old_tex);
                }
                let new_tex: u32 = linux_gles_create_texture(
                    syms,
                    LINUX_GL_RGBA8,
                    LINUX_GL_RGBA,
                    iw,
                    ih,
                    &img_atlas.get_pixels()[..],
                    4,
                );
                surface.set_image_tex(new_tex);
                surface.set_image_w(iw);
                surface.set_image_h(ih);
            }
            surface.set_image_rev(img_atlas.get_revision());
        }
        let gl_viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            transmute(syms.get_gl_viewport() as *const c_void);
        let gl_disable: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable() as *const c_void);
        let gl_enable: unsafe extern "C" fn(u32) = transmute(syms.get_gl_enable() as *const c_void);
        let gl_clear_color: unsafe extern "C" fn(f32, f32, f32, f32) =
            transmute(syms.get_gl_clear_color() as *const c_void);
        let gl_clear: unsafe extern "C" fn(u32) = transmute(syms.get_gl_clear() as *const c_void);
        let prims: &[GpuPrimitiveInstance] = batch.get_primitives().as_slice();
        let total_prims: usize = prims.len();
        let frame_has_blur: bool = prims.iter().any(|prim_item: &GpuPrimitiveInstance| {
            prim_item.prim_kind() == PrimKind::BackdropBlur
        });
        let use_blur_fbo: bool = if frame_has_blur {
            let LinuxEglGlesSurface { blur, .. } = surface;
            linux_gles_ensure_blur_pipeline(syms, blur, vw, vh)
        } else {
            false
        };
        let target_fbo: u32 = if use_blur_fbo {
            let LinuxEglGlesSurface { blur, .. } = surface;
            blur.as_ref().map_or(0, LinuxEglBlurPipeline::get_scene_fbo)
        } else {
            0
        };
        if syms.get_gl_bind_framebuffer() != 0 {
            let bind_fbo: unsafe extern "C" fn(u32, u32) =
                transmute(syms.get_gl_bind_framebuffer() as *const c_void);
            bind_fbo(LINUX_GL_FRAMEBUFFER, target_fbo);
        }
        gl_viewport(0, 0, vw as i32, vh as i32);
        gl_disable(LINUX_GL_SCISSOR_TEST);
        let clear: [f32; 4] = batch.get_clear_rgba();
        gl_clear_color(clear[0], clear[1], clear[2], clear[3]);
        gl_clear(LINUX_GL_COLOR_BUFFER_BIT);
        let byte_len: usize = total_prims.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
        if byte_len > 0 {
            let bind_buf: unsafe extern "C" fn(u32, u32) =
                transmute(syms.get_gl_bind_buffer() as *const c_void);
            let buf_data: unsafe extern "C" fn(u32, isize, *const c_void, u32) =
                transmute(syms.get_gl_buffer_data() as *const c_void);
            let buf_sub: unsafe extern "C" fn(u32, isize, isize, *const c_void) =
                transmute(syms.get_gl_buffer_sub_data() as *const c_void);
            bind_buf(LINUX_GL_ARRAY_BUFFER, surface.get_instance_vbo());
            if byte_len > surface.get_instance_vbo_cap() {
                let alloc: usize = byte_len.max(4096).next_power_of_two();
                buf_data(
                    LINUX_GL_ARRAY_BUFFER,
                    alloc as isize,
                    null(),
                    LINUX_GL_STREAM_DRAW,
                );
                surface.set_instance_vbo_cap(alloc);
            }
            buf_sub(
                LINUX_GL_ARRAY_BUFFER,
                0,
                byte_len as isize,
                prims.as_ptr().cast::<c_void>(),
            );
            let blend_sep: unsafe extern "C" fn(u32, u32, u32, u32) =
                transmute(syms.get_gl_blend_func_separate() as *const c_void);
            let use_program: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_use_program() as *const c_void);
            let uniform2f: unsafe extern "C" fn(i32, f32, f32) =
                transmute(syms.get_gl_uniform2f() as *const c_void);
            let bind_vao: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_bind_vertex_array() as *const c_void);
            let gl_scissor: unsafe extern "C" fn(i32, i32, i32, i32) =
                transmute(syms.get_gl_scissor() as *const c_void);
            let draw_instanced: unsafe extern "C" fn(u32, i32, i32, i32) =
                transmute(syms.get_gl_draw_arrays_instanced() as *const c_void);
            let ui_prog: u32 = surface.get_program();
            let ui_vao: u32 = surface.get_vao();
            let viewport_loc: i32 = surface.get_viewport_loc();
            let scroll_loc: i32 = surface.get_scroll_loc();
            let inst_vbo: u32 = surface.get_instance_vbo();
            let glyph_r8_tex: u32 = surface.get_glyph_r8_tex();
            let external_tex: u32 = surface.get_external_tex();
            gl_enable(LINUX_GL_BLEND);
            blend_sep(
                LINUX_GL_SRC_ALPHA,
                LINUX_GL_ONE_MINUS_SRC_ALPHA,
                LINUX_GL_ONE,
                LINUX_GL_ONE_MINUS_SRC_ALPHA,
            );
            gl_enable(LINUX_GL_SCISSOR_TEST);
            use_program(ui_prog);
            if viewport_loc >= 0 {
                uniform2f(viewport_loc, vw as f32, vh as f32);
            }
            active_tex(LINUX_GL_TEXTURE0);
            bind_tex(LINUX_GL_TEXTURE_2D, glyph_r8_tex);
            active_tex(LINUX_GL_TEXTURE1);
            bind_tex(LINUX_GL_TEXTURE_2D, surface.get_glyph_rgba8_tex());
            active_tex(LINUX_GL_TEXTURE2);
            bind_tex(LINUX_GL_TEXTURE_2D, surface.get_image_tex());
            active_tex(LINUX_GL_TEXTURE3);
            bind_tex(LINUX_GL_TEXTURE_2D, external_tex);
            bind_vao(ui_vao);
            let LinuxEglGlesSurface { blur, .. } = surface;
            for range in batch.get_draw_ranges().iter() {
                let base_inst: usize = range.get_base_instance() as usize;
                let count: usize = range.get_instance_count() as usize;
                if count == 0 || base_inst >= total_prims {
                    continue;
                }
                if range.get_scissor_w() == 0 || range.get_scissor_h() == 0 {
                    continue;
                }
                let draw_count: usize = count.min(total_prims - base_inst);
                let range_slice: &[GpuPrimitiveInstance] =
                    &prims[base_inst..base_inst.saturating_add(draw_count)];
                let blur_prim_opt: Option<&GpuPrimitiveInstance> = if use_blur_fbo {
                    range_slice
                        .iter()
                        .find(|prim_item: &&GpuPrimitiveInstance| {
                            prim_item.prim_kind() == PrimKind::BackdropBlur
                        })
                } else {
                    None
                };
                if let (Some(blur_prim), Some(blur_pipe)) = (blur_prim_opt, blur.as_ref()) {
                    linux_gles_run_blur_pass(syms, blur_pipe, blur_prim, ui_vao, vw, vh);
                    let bind_fbo: unsafe extern "C" fn(u32, u32) =
                        transmute(syms.get_gl_bind_framebuffer() as *const c_void);
                    bind_fbo(LINUX_GL_FRAMEBUFFER, blur_pipe.get_scene_fbo());
                    gl_viewport(0, 0, vw as i32, vh as i32);
                    gl_enable(LINUX_GL_BLEND);
                    gl_enable(LINUX_GL_SCISSOR_TEST);
                    active_tex(LINUX_GL_TEXTURE0);
                    bind_tex(LINUX_GL_TEXTURE_2D, glyph_r8_tex);
                    active_tex(LINUX_GL_TEXTURE3);
                    bind_tex(LINUX_GL_TEXTURE_2D, blur_pipe.get_full_tex());
                    use_program(ui_prog);
                    if viewport_loc >= 0 {
                        uniform2f(viewport_loc, vw as f32, vh as f32);
                    }
                    bind_vao(ui_vao);
                }
                let sc: [i32; 4] = gles3_scissor_from_top_down(
                    vh,
                    range.get_scissor_x(),
                    range.get_scissor_y(),
                    range.get_scissor_w(),
                    range.get_scissor_h(),
                );
                if sc[2] <= 0 || sc[3] <= 0 {
                    continue;
                }
                gl_scissor(sc[0], sc[1], sc[2], sc[3]);
                if scroll_loc >= 0 {
                    uniform2f(scroll_loc, range.get_scroll_x(), range.get_scroll_y());
                }
                let base_bytes: usize = base_inst.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
                linux_gles_bind_instance_attribs(syms, inst_vbo, base_bytes);
                draw_instanced(LINUX_GL_TRIANGLES, 0, 6, draw_count as i32);
                if blur_prim_opt.is_some() {
                    active_tex(LINUX_GL_TEXTURE3);
                    bind_tex(LINUX_GL_TEXTURE_2D, external_tex);
                }
            }
            gl_disable(LINUX_GL_SCISSOR_TEST);
        }
        if use_blur_fbo {
            let ui_vao: u32 = surface.get_vao();
            let LinuxEglGlesSurface { blur, .. } = surface;
            if let Some(blur_pipe) = blur.as_ref() {
                linux_gles_copy_blur_scene_to_default(syms, blur_pipe, ui_vao, vw, vh);
            }
        }
        if surface.get_is_wayland() && surface.get_vsync_enabled() && wl_surface != 0 {
            let LinuxEglGlesSurface { vsync_pending, .. } = surface;
            let _: bool = linux_wl_arm_frame_callback(wl_surface, vsync_pending.as_ref());
        }
        let swap_buffers: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32 =
            transmute(syms.get_egl_swap_buffers() as *const c_void);
        if swap_buffers(
            surface.get_egl_display() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
        ) == 0
        {
            return Err(linux_egl_failure_error(syms));
        }
        Ok(())
    }
}

/// Returns `true` when an EGL error code indicates surface, native window, or context loss requiring recreation.
///
/// # Arguments
///
/// - `u32` - Error code returned by `eglGetError`.
///
/// # Returns
///
/// - `bool` - `true` for `EGL_CONTEXT_LOST`, `EGL_BAD_SURFACE`, or `EGL_BAD_NATIVE_WINDOW`.
pub(crate) fn linux_egl_error_is_device_lost(err: u32) -> bool {
    if err == EGL_CONTEXT_LOST || err == EGL_BAD_SURFACE {
        return true;
    }
    err == EGL_BAD_NATIVE_WINDOW
}

/// Clamps requested viewport dimensions to `[1, LINUX_GLES_MAX_TEXTURE_DIM]` and resizes Wayland `wl_egl_window` + cached surface geometry when changed.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&mut LinuxEglGlesSurface` - Active Linux EGL surface record.
/// - `u32` - Requested viewport width in pixels.
/// - `u32` - Requested viewport height in pixels.
///
/// # Returns
///
/// - `(u32, u32)` - Clamped `(vw, vh)` viewport dimensions in `[1, 16384]`.
pub(crate) unsafe fn linux_egl_sync_surface_size(
    syms: &LinuxEglGlesSyms,
    surface: &mut LinuxEglGlesSurface,
    raw_w: u32,
    raw_h: u32,
) -> (u32, u32) {
    let vw: u32 = raw_w.clamp(1, LINUX_GLES_MAX_TEXTURE_DIM);
    let vh: u32 = raw_h.clamp(1, LINUX_GLES_MAX_TEXTURE_DIM);
    if vw != surface.get_width() || vh != surface.get_height() {
        if surface.get_is_wayland()
            && surface.get_wl_egl_window() != 0
            && syms.get_wl_egl_window_resize() != 0
        {
            // SAFETY: Invokes validated `wl_egl_window_resize` function pointer with clamped positive dimensions.
            let resize_wl_egl: unsafe extern "C" fn(*mut c_void, i32, i32, i32, i32) =
                unsafe { transmute(syms.get_wl_egl_window_resize() as *const c_void) };
            unsafe {
                resize_wl_egl(
                    surface.get_wl_egl_window() as *mut c_void,
                    vw as i32,
                    vh as i32,
                    0,
                    0,
                );
            }
        }
        surface.set_width(vw);
        surface.set_height(vh);
    }
    (vw, vh)
}

/// Queries `eglGetError` when available and classifies the failure as device-lost or generic EGL unavailability.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
///
/// # Returns
///
/// - `PlatformError` - `SurfaceError` tagged with `ERR_LINUX_EGL_DEVICE_LOST` when the EGL surface/context was lost.
pub(crate) unsafe fn linux_egl_failure_error(syms: &LinuxEglGlesSyms) -> PlatformError {
    if syms.get_egl_get_error() != 0 {
        // SAFETY: `eglGetError` takes no parameters and returns the last EGL error code for the current thread.
        let get_error: unsafe extern "C" fn() -> u32 =
            unsafe { transmute(syms.get_egl_get_error() as *const c_void) };
        let err: u32 = unsafe { get_error() };
        if linux_egl_error_is_device_lost(err) {
            return PlatformError::SurfaceError(ERR_LINUX_EGL_DEVICE_LOST.to_string());
        }
    }
    PlatformError::SurfaceError(ERR_LINUX_EGL_UNAVAILABLE.to_string())
}

/// Allocates an uninitialized `GL_RGBA8` render-target texture with linear clamp-to-edge filtering.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `u32` - Texture width in texels.
/// - `u32` - Texture height in texels.
///
/// # Returns
///
/// - `u32` - Allocated GL texture ID.
unsafe fn linux_gles_create_empty_rgba8_texture(
    syms: &LinuxEglGlesSyms,
    width: u32,
    height: u32,
) -> u32 {
    // SAFETY: Standard GLES 3.0 texture allocation on the active context.
    unsafe {
        let gen_tex: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_textures() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let tex_param: unsafe extern "C" fn(u32, u32, i32) =
            transmute(syms.get_gl_tex_parameteri() as *const c_void);
        let mut tex: u32 = 0;
        gen_tex(1, &mut tex);
        bind_tex(LINUX_GL_TEXTURE_2D, tex);
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MIN_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MAG_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_WRAP_S,
            LINUX_GL_CLAMP_TO_EDGE,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_WRAP_T,
            LINUX_GL_CLAMP_TO_EDGE,
        );
        let w: i32 = width.max(1) as i32;
        let h: i32 = height.max(1) as i32;
        if syms.get_gl_tex_storage_2d() != 0 {
            let tex_storage: unsafe extern "C" fn(u32, i32, u32, i32, i32) =
                transmute(syms.get_gl_tex_storage_2d() as *const c_void);
            tex_storage(LINUX_GL_TEXTURE_2D, 1, LINUX_GL_RGBA8, w, h);
        } else {
            let tex_image: unsafe extern "C" fn(
                u32,
                i32,
                i32,
                i32,
                i32,
                i32,
                u32,
                u32,
                *const c_void,
            ) = transmute(syms.get_gl_tex_image_2d() as *const c_void);
            tex_image(
                LINUX_GL_TEXTURE_2D,
                0,
                LINUX_GL_RGBA8 as i32,
                w,
                h,
                0,
                LINUX_GL_RGBA,
                LINUX_GL_UNSIGNED_BYTE,
                null(),
            );
        }
        tex
    }
}

/// Compiles and links a GLSL ES 3.0 vertex/fragment shader pair into a linked GL program.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&str` - GLSL ES 3.0 vertex shader source.
/// - `&str` - GLSL ES 3.0 fragment shader source.
///
/// # Returns
///
/// - `Option<u32>` - Linked program handle, or `None` on compile/link failure.
unsafe fn linux_gles_link_program(
    syms: &LinuxEglGlesSyms,
    vs_src: &str,
    fs_src: &str,
) -> Option<u32> {
    // SAFETY: Standard GLES 3.0 shader compilation and program linking on the active context.
    unsafe {
        let delete_shader: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_delete_shader() as *const c_void);
        let vs: u32 = linux_gles_compile_shader(syms, LINUX_GL_VERTEX_SHADER, vs_src)?;
        let Some(fs) = linux_gles_compile_shader(syms, LINUX_GL_FRAGMENT_SHADER, fs_src) else {
            delete_shader(vs);
            return None;
        };
        let create_program: unsafe extern "C" fn() -> u32 =
            transmute(syms.get_gl_create_program() as *const c_void);
        let attach_shader: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_attach_shader() as *const c_void);
        let link_program: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_link_program() as *const c_void);
        let get_programiv: unsafe extern "C" fn(u32, u32, *mut i32) =
            transmute(syms.get_gl_get_programiv() as *const c_void);
        let program: u32 = create_program();
        attach_shader(program, vs);
        attach_shader(program, fs);
        link_program(program);
        delete_shader(vs);
        delete_shader(fs);
        let mut linked: i32 = 0;
        get_programiv(program, LINUX_GL_LINK_STATUS, &mut linked);
        if linked == 0 {
            let delete_program: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_delete_program() as *const c_void);
            delete_program(program);
            return None;
        }
        Some(program)
    }
}

/// Lazily initializes the Linux GLES 3.0 offscreen GPU scene pipeline (`OceanFluid` + `World3d`).
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
///
/// # Returns
///
/// - `Option<LinuxEglScenePipeline>` - Ready offscreen scene pipeline or `None` if scene GL symbols are unavailable.
unsafe fn linux_gles_init_scene_pipeline(syms: &LinuxEglGlesSyms) -> Option<LinuxEglScenePipeline> {
    if syms.get_gl_draw_arrays() == 0
        || syms.get_gl_uniform4f() == 0
        || syms.get_gl_uniform_matrix4fv() == 0
        || syms.get_gl_gen_framebuffers() == 0
        || syms.get_gl_bind_framebuffer() == 0
        || syms.get_gl_framebuffer_texture_2d() == 0
        || syms.get_gl_gen_renderbuffers() == 0
        || syms.get_gl_bind_renderbuffer() == 0
        || syms.get_gl_renderbuffer_storage() == 0
        || syms.get_gl_framebuffer_renderbuffer() == 0
        || syms.get_gl_depth_mask() == 0
        || syms.get_gl_depth_func() == 0
        || syms.get_gl_clear_depthf() == 0
    {
        return None;
    }
    // SAFETY: Compiles GLES 3.0 scene programs and allocates offscreen FBO/RBO/VAO/VBO resources on the bound context.
    unsafe {
        let del_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_delete_program() as *const c_void);
        let ocean_program: u32 = linux_gles_link_program(
            syms,
            GLSL_ES3_SCENE_FULLSCREEN_VERT,
            GLSL_ES3_SCENE_OCEAN_FRAG,
        )?;
        let Some(boat_program) =
            linux_gles_link_program(syms, GLSL_ES3_SCENE_BOAT_VERT, GLSL_ES3_SCENE_BOAT_FRAG)
        else {
            del_prog(ocean_program);
            return None;
        };
        let Some(sky3d_program) = linux_gles_link_program(
            syms,
            GLSL_ES3_SCENE_FULLSCREEN_VERT,
            GLSL_ES3_SCENE_3D_SKY_FRAG,
        ) else {
            del_prog(ocean_program);
            del_prog(boat_program);
            return None;
        };
        let Some(mesh3d_program) = linux_gles_link_program(
            syms,
            GLSL_ES3_SCENE_3D_MESH_VERT,
            GLSL_ES3_SCENE_3D_MESH_FRAG,
        ) else {
            del_prog(ocean_program);
            del_prog(boat_program);
            del_prog(sky3d_program);
            return None;
        };
        let use_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let get_uni: unsafe extern "C" fn(u32, *const c_char) -> i32 =
            transmute(syms.get_gl_get_uniform_location() as *const c_void);
        let uni1i: unsafe extern "C" fn(i32, i32) =
            transmute(syms.get_gl_uniform1i() as *const c_void);
        use_prog(ocean_program);
        let wake_loc: i32 = get_uni(
            ocean_program,
            LINUX_GL_UNIFORM_WAKE_TEX.as_ptr().cast::<c_char>(),
        );
        if wake_loc >= 0 {
            uni1i(wake_loc, 0);
        }
        let ocean_time_loc: i32 = get_uni(
            ocean_program,
            LINUX_GL_UNIFORM_OCEAN_TIME.as_ptr().cast::<c_char>(),
        );
        let ocean_roll_loc: i32 = get_uni(
            ocean_program,
            LINUX_GL_UNIFORM_OCEAN_ROLL.as_ptr().cast::<c_char>(),
        );
        let ocean_sun_loc: i32 = get_uni(
            ocean_program,
            LINUX_GL_UNIFORM_OCEAN_SUN.as_ptr().cast::<c_char>(),
        );
        let sky3d_vp_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_VIEW_PROJ.as_ptr().cast::<c_char>(),
        );
        let sky3d_cam_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_CAM_POS.as_ptr().cast::<c_char>(),
        );
        let sky3d_sun_dir_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_SUN_FOG.as_ptr().cast::<c_char>(),
        );
        let sky3d_sun_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_SUN_COL.as_ptr().cast::<c_char>(),
        );
        let sky3d_hor_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_SKY_HOR.as_ptr().cast::<c_char>(),
        );
        let sky3d_zen_loc: i32 = get_uni(
            sky3d_program,
            LINUX_GL_UNIFORM_SKY_ZEN.as_ptr().cast::<c_char>(),
        );
        let mesh3d_vp_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_VIEW_PROJ.as_ptr().cast::<c_char>(),
        );
        let mesh3d_cam_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_CAM_POS.as_ptr().cast::<c_char>(),
        );
        let mesh3d_sun_fog_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_SUN_FOG.as_ptr().cast::<c_char>(),
        );
        let mesh3d_sun_col_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_SUN_COL.as_ptr().cast::<c_char>(),
        );
        let mesh3d_hor_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_SKY_HOR.as_ptr().cast::<c_char>(),
        );
        let mesh3d_zen_loc: i32 = get_uni(
            mesh3d_program,
            LINUX_GL_UNIFORM_SKY_ZEN.as_ptr().cast::<c_char>(),
        );
        let gen_fbos: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_framebuffers() as *const c_void);
        let bind_fbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_framebuffer() as *const c_void);
        let fbo_tex2d: unsafe extern "C" fn(u32, u32, u32, u32, i32) =
            transmute(syms.get_gl_framebuffer_texture_2d() as *const c_void);
        let gen_rbos: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_renderbuffers() as *const c_void);
        let bind_rbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_renderbuffer() as *const c_void);
        let rbo_storage: unsafe extern "C" fn(u32, u32, i32, i32) =
            transmute(syms.get_gl_renderbuffer_storage() as *const c_void);
        let fbo_rbo: unsafe extern "C" fn(u32, u32, u32, u32) =
            transmute(syms.get_gl_framebuffer_renderbuffer() as *const c_void);
        let mut scene_fbo: u32 = 0;
        let mut scene_depth_rbo: u32 = 0;
        gen_fbos(1, &mut scene_fbo);
        gen_rbos(1, &mut scene_depth_rbo);
        let scene_color_tex: u32 = linux_gles_create_empty_rgba8_texture(syms, 1, 1);
        let one_rgba: [u8; 4] = [128, 128, 0, 255];
        let wake_tex: u32 =
            linux_gles_create_texture(syms, LINUX_GL_RGBA8, LINUX_GL_RGBA, 1, 1, &one_rgba, 4);
        bind_rbo(LINUX_GL_RENDERBUFFER, scene_depth_rbo);
        rbo_storage(LINUX_GL_RENDERBUFFER, LINUX_GL_DEPTH_COMPONENT24, 1, 1);
        bind_fbo(LINUX_GL_FRAMEBUFFER, scene_fbo);
        fbo_tex2d(
            LINUX_GL_FRAMEBUFFER,
            LINUX_GL_COLOR_ATTACHMENT0,
            LINUX_GL_TEXTURE_2D,
            scene_color_tex,
            0,
        );
        fbo_rbo(
            LINUX_GL_FRAMEBUFFER,
            LINUX_GL_DEPTH_ATTACHMENT,
            LINUX_GL_RENDERBUFFER,
            scene_depth_rbo,
        );
        bind_fbo(LINUX_GL_FRAMEBUFFER, 0);
        let gen_vaos: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_vertex_arrays() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let gen_bufs: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_buffers() as *const c_void);
        let bind_buf: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_buffer() as *const c_void);
        let enable_attrib: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_enable_vertex_attrib_array() as *const c_void);
        let attrib_ptr: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_pointer() as *const c_void);
        let attrib_div: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_vertex_attrib_divisor() as *const c_void);
        let mut vaos: [u32; 2] = [0; 2];
        let mut bufs: [u32; 3] = [0; 3];
        gen_vaos(2, vaos.as_mut_ptr());
        gen_bufs(3, bufs.as_mut_ptr());
        bind_vao(vaos[0]);
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[0]);
        enable_attrib(0);
        attrib_ptr(0, 4, LINUX_GL_FLOAT, 0, 32, null());
        enable_attrib(1);
        attrib_ptr(1, 4, LINUX_GL_FLOAT, 0, 32, 16 as *const c_void);
        bind_vao(vaos[1]);
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[1]);
        for slot in 0u32..3u32 {
            enable_attrib(slot);
            attrib_ptr(
                slot,
                4,
                LINUX_GL_FLOAT,
                0,
                48,
                ((slot as usize) * 16) as *const c_void,
            );
            attrib_div(slot, 0);
        }
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[2]);
        for slot in 0u32..6u32 {
            enable_attrib(3 + slot);
            attrib_ptr(
                3 + slot,
                4,
                LINUX_GL_FLOAT,
                0,
                96,
                ((slot as usize) * 16) as *const c_void,
            );
            attrib_div(3 + slot, 1);
        }
        bind_vao(0);
        Some(LinuxEglScenePipeline {
            scene_fbo,
            scene_color_tex,
            scene_depth_rbo,
            scene_w: 0,
            scene_h: 0,
            wake_tex,
            wake_w: 0,
            wake_h: 0,
            ocean_program,
            ocean_time_loc,
            ocean_roll_loc,
            ocean_sun_loc,
            boat_program,
            boat_vao: vaos[0],
            boat_vbo: bufs[0],
            boat_vbo_cap: 0,
            sky3d_program,
            sky3d_vp_loc,
            sky3d_cam_loc,
            sky3d_sun_dir_loc,
            sky3d_sun_loc,
            sky3d_hor_loc,
            sky3d_zen_loc,
            mesh3d_program,
            mesh3d_vao: vaos[1],
            mesh3d_vert_vbo: bufs[1],
            mesh3d_vert_cap: 0,
            mesh3d_vert_rev: 0,
            mesh3d_inst_vbo: bufs[2],
            mesh3d_inst_cap: 0,
            mesh3d_vp_loc,
            mesh3d_cam_loc,
            mesh3d_sun_fog_loc,
            mesh3d_sun_col_loc,
            mesh3d_hor_loc,
            mesh3d_zen_loc,
            pbr: None,
        })
    }
}

/// Computes a deterministic 64-bit FNV-1a cache key combining the active GLES3 renderer/version strings and shader sources.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved GLES3 symbol table.
/// - `&str` - GLSL ES 3.00 vertex shader source.
/// - `&str` - GLSL ES 3.00 fragment shader source.
///
/// # Returns
///
/// - `u64` - Deterministic cache key for `glProgramBinary` disk persistence.
unsafe fn linux_gles_program_cache_hash(
    syms: &LinuxEglGlesSyms,
    vert_src: &str,
    frag_src: &str,
) -> u64 {
    let mut hash: u64 = 0xCBF2_9CE4_8422_2325u64;
    if syms.get_gl_get_string() != 0 {
        // SAFETY: `glGetString` returns a valid static NUL-terminated GL string on a bound context.
        unsafe {
            let get_str: unsafe extern "C" fn(u32) -> *const c_char =
                transmute(syms.get_gl_get_string() as *const c_void);
            for query in [LINUX_GL_RENDERER, LINUX_GL_VERSION] {
                let ptr: *const c_char = get_str(query);
                if !ptr.is_null() {
                    for &byte in CStr::from_ptr(ptr).to_bytes() {
                        hash ^= u64::from(byte);
                        hash = hash.wrapping_mul(0x0000_0100_0000_01B3u64);
                    }
                }
            }
        }
    }
    for src in [vert_src.as_bytes(), frag_src.as_bytes()] {
        for &byte in src {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01B3u64);
        }
    }
    hash
}

/// Links a GLES 3.0 shader program using persistent `glGetProgramBinary`/`glProgramBinary` disk caching to eliminate warm-start shader compilation stalls.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved GLES3 symbol table.
/// - `&str` - GLSL ES 3.00 vertex shader source.
/// - `&str` - GLSL ES 3.00 fragment shader source.
///
/// # Returns
///
/// - `Option<u32>` - Ready GLES3 program handle loaded from disk cache or freshly linked.
unsafe fn linux_gles_link_program_cached(
    syms: &LinuxEglGlesSyms,
    vert_src: &str,
    frag_src: &str,
) -> Option<u32> {
    let can_cache: bool = syms.get_gl_program_binary() != 0
        && syms.get_gl_get_program_binary() != 0
        && syms.get_gl_program_parameteri() != 0
        && syms.get_gl_get_programiv() != 0
        && syms.get_gl_create_program() != 0
        && syms.get_gl_delete_program() != 0;
    // SAFETY: Queries GLES3 driver binary cache APIs through validated symbol pointers on the bound context.
    unsafe {
        let hash: u64 = linux_gles_program_cache_hash(syms, vert_src, frag_src);
        let cache_path: PathBuf = env::temp_dir().join(format!(
            "{LINUX_GL_PROG_CACHE_PREFIX}{hash:016x}{LINUX_GL_PROG_CACHE_SUFFIX}"
        ));
        if can_cache
            && let Ok(blob) = fs::read(&cache_path)
            && blob.len() > 4
        {
            let bin_fmt: u32 = u32::from_le_bytes([blob[0], blob[1], blob[2], blob[3]]);
            let create_prog: unsafe extern "C" fn() -> u32 =
                transmute(syms.get_gl_create_program() as *const c_void);
            let prog_bin: unsafe extern "C" fn(u32, u32, *const c_void, i32) =
                transmute(syms.get_gl_program_binary() as *const c_void);
            let get_piv: unsafe extern "C" fn(u32, u32, *mut i32) =
                transmute(syms.get_gl_get_programiv() as *const c_void);
            let del_prog: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_delete_program() as *const c_void);
            let prog: u32 = create_prog();
            if prog != 0 {
                let payload: &[u8] = &blob[4..];
                prog_bin(
                    prog,
                    bin_fmt,
                    payload.as_ptr().cast::<c_void>(),
                    payload.len() as i32,
                );
                let mut linked: i32 = 0;
                get_piv(prog, LINUX_GL_LINK_STATUS, &mut linked);
                if linked != 0 {
                    return Some(prog);
                }
                del_prog(prog);
            }
        }
        let prog: u32 = linux_gles_link_program(syms, vert_src, frag_src)?;
        if can_cache {
            let prog_param: unsafe extern "C" fn(u32, u32, i32) =
                transmute(syms.get_gl_program_parameteri() as *const c_void);
            let get_piv: unsafe extern "C" fn(u32, u32, *mut i32) =
                transmute(syms.get_gl_get_programiv() as *const c_void);
            let get_bin: unsafe extern "C" fn(u32, i32, *mut i32, *mut u32, *mut c_void) =
                transmute(syms.get_gl_get_program_binary() as *const c_void);
            prog_param(prog, LINUX_GL_PROGRAM_BINARY_RETRIEVABLE_HINT, 1);
            let mut bin_len: i32 = 0;
            get_piv(prog, LINUX_GL_PROGRAM_BINARY_LENGTH, &mut bin_len);
            if bin_len > 0 && bin_len <= 16 * 1024 * 1024 {
                let mut out_buf: Vec<u8> = vec![0; 4 + (bin_len as usize)];
                let mut written: i32 = 0;
                let mut bin_fmt: u32 = 0;
                get_bin(
                    prog,
                    bin_len,
                    &mut written,
                    &mut bin_fmt,
                    out_buf[4..].as_mut_ptr().cast::<c_void>(),
                );
                if written > 0 && (written as usize) <= bin_len as usize {
                    out_buf[0..4].copy_from_slice(&bin_fmt.to_le_bytes());
                    out_buf.truncate(4 + (written as usize));
                    let _: io::Result<()> = fs::write(&cache_path, &out_buf);
                }
            }
        }
        Some(prog)
    }
}

/// Lazily initializes Linux GLES 3.0 `DirectGpuScenePass::PbrScene` disk-cached programs, VAO/VBO/EBO, `RGBA32F` data textures, and fallback texture.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved GLES3 symbol table.
/// - `&mut Option<LinuxEglPbrResources>` - Lazy PBR pipeline slot on `LinuxEglScenePipeline`.
///
/// # Returns
///
/// - `bool` - `true` when PBR GPU resources are ready for drawing.
unsafe fn linux_gles_ensure_pbr_resources(
    syms: &LinuxEglGlesSyms,
    slot: &mut Option<LinuxEglPbrResources>,
) -> bool {
    if slot.is_some() {
        return true;
    }
    if syms.get_gl_draw_elements_instanced() == 0
        || syms.get_gl_uniform4i() == 0
        || syms.get_gl_uniform4fv() == 0
        || syms.get_gl_vertex_attrib_ipointer() == 0
        || syms.get_gl_tex_storage_2d() == 0
        || syms.get_gl_disable_vertex_attrib_array() == 0
    {
        return false;
    }
    // SAFETY: Allocates and configures GLES 3.0 PBR programs, buffers, VAO, and textures on the bound context.
    unsafe {
        let del_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_delete_program() as *const c_void);
        let Some(sky_program) = linux_gles_link_program_cached(
            syms,
            GLSL_ES3_PBR_SKY_VERT_SHADER,
            GLSL_ES3_PBR_SKY_FRAG_SHADER,
        ) else {
            return false;
        };
        let Some(scene_program) = linux_gles_link_program_cached(
            syms,
            GLSL_ES3_PBR_SCENE_VERT_SHADER,
            GLSL_ES3_PBR_SCENE_FRAG_SHADER,
        ) else {
            del_prog(sky_program);
            return false;
        };
        let get_uni: unsafe extern "C" fn(u32, *const c_char) -> i32 =
            transmute(syms.get_gl_get_uniform_location() as *const c_void);
        let use_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let uni1i: unsafe extern "C" fn(i32, i32) =
            transmute(syms.get_gl_uniform1i() as *const c_void);
        let gen_vaos: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_vertex_arrays() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let gen_bufs: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_buffers() as *const c_void);
        let bind_buf: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_buffer() as *const c_void);
        let enable_attr: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_enable_vertex_attrib_array() as *const c_void);
        let disable_attr: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable_vertex_attrib_array() as *const c_void);
        let attrib_ptr: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_pointer() as *const c_void);
        let attrib_iptr: unsafe extern "C" fn(u32, i32, u32, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_ipointer() as *const c_void);
        let attrib_div: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_vertex_attrib_divisor() as *const c_void);
        let gen_texs: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_textures() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let tex_param: unsafe extern "C" fn(u32, u32, i32) =
            transmute(syms.get_gl_tex_parameteri() as *const c_void);
        let tex_img: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            transmute(syms.get_gl_tex_image_2d() as *const c_void);
        let mut vao: u32 = 0;
        gen_vaos(1, &mut vao);
        let mut bufs: [u32; 4] = [0; 4];
        gen_bufs(4, bufs.as_mut_ptr());
        let mut texs: [u32; 5] = [0; 5];
        gen_texs(5, texs.as_mut_ptr());
        bind_vao(vao);
        bind_buf(LINUX_GL_ELEMENT_ARRAY_BUFFER, bufs[1]);
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[0]);
        enable_attr(0);
        attrib_iptr(0, 4, LINUX_GL_UNSIGNED_SHORT, 24, null());
        attrib_div(0, 0);
        enable_attr(1);
        attrib_iptr(1, 4, LINUX_GL_SHORT, 24, 8 as *const c_void);
        attrib_div(1, 0);
        enable_attr(2);
        attrib_iptr(2, 2, LINUX_GL_UNSIGNED_INT, 24, 16 as *const c_void);
        attrib_div(2, 0);
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[2]);
        disable_attr(3);
        disable_attr(4);
        if syms.get_gl_vertex_attrib_i4ui() != 0 {
            let attr_i4ui: unsafe extern "C" fn(u32, u32, u32, u32, u32) =
                transmute(syms.get_gl_vertex_attrib_i4ui() as *const c_void);
            attr_i4ui(3, 0, 0, 0, 0);
        }
        if syms.get_gl_vertex_attrib_4f() != 0 {
            let attr_4f: unsafe extern "C" fn(u32, f32, f32, f32, f32) =
                transmute(syms.get_gl_vertex_attrib_4f() as *const c_void);
            attr_4f(4, 1.0, 0.0, 0.0, 0.0);
        }
        bind_buf(LINUX_GL_ARRAY_BUFFER, bufs[3]);
        for attr in 0u32..6u32 {
            let loc: u32 = 5 + attr;
            enable_attr(loc);
            attrib_ptr(
                loc,
                4,
                LINUX_GL_FLOAT,
                0,
                112,
                ((attr as usize) * 16) as *const c_void,
            );
            attrib_div(loc, 1);
        }
        enable_attr(11);
        attrib_iptr(11, 4, LINUX_GL_UNSIGNED_INT, 112, 96 as *const c_void);
        attrib_div(11, 1);
        bind_vao(0);
        let zero_f4: [f32; 4] = [0.0; 4];
        for &dt in texs.iter().take(4) {
            bind_tex(LINUX_GL_TEXTURE_2D, dt);
            tex_param(
                LINUX_GL_TEXTURE_2D,
                LINUX_GL_TEXTURE_MIN_FILTER,
                LINUX_GL_NEAREST,
            );
            tex_param(
                LINUX_GL_TEXTURE_2D,
                LINUX_GL_TEXTURE_MAG_FILTER,
                LINUX_GL_NEAREST,
            );
            tex_param(
                LINUX_GL_TEXTURE_2D,
                LINUX_GL_TEXTURE_WRAP_S,
                LINUX_GL_CLAMP_TO_EDGE,
            );
            tex_param(
                LINUX_GL_TEXTURE_2D,
                LINUX_GL_TEXTURE_WRAP_T,
                LINUX_GL_CLAMP_TO_EDGE,
            );
            tex_img(
                LINUX_GL_TEXTURE_2D,
                0,
                LINUX_GL_RGBA32F as i32,
                1,
                1,
                0,
                LINUX_GL_RGBA,
                LINUX_GL_FLOAT,
                zero_f4.as_ptr().cast::<c_void>(),
            );
        }
        let white_px: [u8; 4] = [255, 255, 255, 255];
        bind_tex(LINUX_GL_TEXTURE_2D, texs[4]);
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MIN_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_param(
            LINUX_GL_TEXTURE_2D,
            LINUX_GL_TEXTURE_MAG_FILTER,
            LINUX_GL_LINEAR,
        );
        tex_img(
            LINUX_GL_TEXTURE_2D,
            0,
            LINUX_GL_RGBA8 as i32,
            1,
            1,
            0,
            LINUX_GL_RGBA,
            LINUX_GL_UNSIGNED_BYTE,
            white_px.as_ptr().cast::<c_void>(),
        );
        use_prog(scene_program);
        let samplers: [(&str, i32); 9] = [
            (LINUX_GL_PBR_UNIFORM_TEX_BASE, 0),
            (LINUX_GL_PBR_UNIFORM_TEX_MR, 1),
            (LINUX_GL_PBR_UNIFORM_TEX_NORMAL, 2),
            (LINUX_GL_PBR_UNIFORM_TEX_OCC, 3),
            (LINUX_GL_PBR_UNIFORM_TEX_EMISSIVE, 4),
            (LINUX_GL_PBR_UNIFORM_BONE_TEX, 5),
            (LINUX_GL_PBR_UNIFORM_MAT_TEX, 6),
            (LINUX_GL_PBR_UNIFORM_LIGHT_TEX, 7),
            (LINUX_GL_PBR_UNIFORM_MORPH_TEX, 8),
        ];
        for &(name, unit) in samplers.iter() {
            let loc: i32 = get_uni(scene_program, name.as_ptr().cast::<c_char>());
            if loc >= 0 {
                uni1i(loc, unit);
            }
        }
        *slot = Some(LinuxEglPbrResources {
            sky_program,
            scene_program,
            sky_vp_loc: get_uni(
                sky_program,
                LINUX_GL_UNIFORM_VIEW_PROJ.as_ptr().cast::<c_char>(),
            ),
            sky_cam_loc: get_uni(
                sky_program,
                LINUX_GL_PBR_UNIFORM_CAM_EXP.as_ptr().cast::<c_char>(),
            ),
            sky_sun_fog_loc: get_uni(
                sky_program,
                LINUX_GL_UNIFORM_SUN_FOG.as_ptr().cast::<c_char>(),
            ),
            sky_sun_col_loc: get_uni(
                sky_program,
                LINUX_GL_UNIFORM_SUN_COL.as_ptr().cast::<c_char>(),
            ),
            sky_hor_loc: get_uni(
                sky_program,
                LINUX_GL_UNIFORM_SKY_HOR.as_ptr().cast::<c_char>(),
            ),
            sky_zen_agx_loc: get_uni(
                sky_program,
                LINUX_GL_PBR_UNIFORM_SKY_ZEN_AGX.as_ptr().cast::<c_char>(),
            ),
            vp_loc: get_uni(
                scene_program,
                LINUX_GL_UNIFORM_VIEW_PROJ.as_ptr().cast::<c_char>(),
            ),
            cam_exp_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_CAM_EXP.as_ptr().cast::<c_char>(),
            ),
            sun_fog_loc: get_uni(
                scene_program,
                LINUX_GL_UNIFORM_SUN_FOG.as_ptr().cast::<c_char>(),
            ),
            sun_col_loc: get_uni(
                scene_program,
                LINUX_GL_UNIFORM_SUN_COL.as_ptr().cast::<c_char>(),
            ),
            hor_loc: get_uni(
                scene_program,
                LINUX_GL_UNIFORM_SKY_HOR.as_ptr().cast::<c_char>(),
            ),
            zen_agx_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_SKY_ZEN_AGX.as_ptr().cast::<c_char>(),
            ),
            ibl_sh_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_IBL_SH.as_ptr().cast::<c_char>(),
            ),
            batch_params_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_BATCH_PARAMS.as_ptr().cast::<c_char>(),
            ),
            draw_offsets_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_DRAW_OFFSETS.as_ptr().cast::<c_char>(),
            ),
            morph_weights_loc: get_uni(
                scene_program,
                LINUX_GL_PBR_UNIFORM_MORPH_WEIGHTS.as_ptr().cast::<c_char>(),
            ),
            vao,
            vert_vbo: bufs[0],
            vert_cap: 0,
            vert_base_off: 0,
            idx_ebo: bufs[1],
            idx_cap: 0,
            skin_vbo: bufs[2],
            skin_cap: 0,
            skin_base_off: 0,
            has_skin_verts: false,
            mesh_rev: 0,
            inst_vbo: bufs[3],
            inst_cap: 0,
            bone_tex: texs[0],
            mat_tex: texs[1],
            light_tex: texs[2],
            morph_tex: texs[3],
            dummy_white_tex: texs[4],
            textures: HashMap::new(),
            data_tex_scratch: Vec::new(),
        });
        true
    }
}

/// Applies frame-budgeted incremental `GpuTextureMipUpload` records to the Linux GLES 3.0 texture pool via `glTexSubImage2D` and `GL_TEXTURE_BASE_LEVEL` clamping.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved GLES3 symbol table.
/// - `&mut LinuxEglPbrResources` - Resident PBR texture pool.
/// - `&[GpuTextureMipUpload]` - Incremental mipmap uploads for this frame.
unsafe fn linux_gles_apply_pbr_mip_uploads(
    syms: &LinuxEglGlesSyms,
    res: &mut LinuxEglPbrResources,
    uploads: &[GpuTextureMipUpload],
) {
    if uploads.is_empty() {
        return;
    }
    // SAFETY: Invokes validated GLES 3.0 texture storage and mipmap upload entry points on the active context.
    unsafe {
        let gen_texs: unsafe extern "C" fn(i32, *mut u32) =
            transmute(syms.get_gl_gen_textures() as *const c_void);
        let del_texs: unsafe extern "C" fn(i32, *const u32) =
            transmute(syms.get_gl_delete_textures() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let tex_storage: unsafe extern "C" fn(u32, i32, u32, i32, i32) =
            transmute(syms.get_gl_tex_storage_2d() as *const c_void);
        let tex_sub: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            transmute(syms.get_gl_tex_sub_image_2d() as *const c_void);
        let tex_param: unsafe extern "C" fn(u32, u32, i32) =
            transmute(syms.get_gl_tex_parameteri() as *const c_void);
        let pixel_store: unsafe extern "C" fn(u32, i32) =
            transmute(syms.get_gl_pixel_storei() as *const c_void);
        pixel_store(LINUX_GL_UNPACK_ALIGNMENT, 1);
        for up in uploads.iter() {
            let mip: u8 = up.get_mip_level();
            let shift: u32 = u32::from(mip.min(13));
            let base_w: u32 = up
                .get_width()
                .max(1)
                .checked_shl(shift)
                .unwrap_or(4096)
                .clamp(1, 4096);
            let base_h: u32 = up
                .get_height()
                .max(1)
                .checked_shl(shift)
                .unwrap_or(4096)
                .clamp(1, 4096);
            let slot: u32 = up.get_texture_slot();
            let needs_alloc: bool = match res.textures.get(&slot) {
                Some(ex) => ex.tex_id == 0 || ex.base_width != base_w || ex.base_height != base_h,
                None => true,
            };
            if needs_alloc {
                if let Some(old) = res.textures.remove(&slot)
                    && old.tex_id != 0
                {
                    del_texs(1, &old.tex_id);
                }
                let mut tex_id: u32 = 0;
                gen_texs(1, &mut tex_id);
                if tex_id == 0 {
                    continue;
                }
                let max_dim: u32 = base_w.max(base_h);
                let total_mips: u8 =
                    (32u32.saturating_sub(max_dim.leading_zeros())).clamp(1, 13) as u8;
                bind_tex(LINUX_GL_TEXTURE_2D, tex_id);
                tex_storage(
                    LINUX_GL_TEXTURE_2D,
                    i32::from(total_mips),
                    LINUX_GL_RGBA8,
                    base_w as i32,
                    base_h as i32,
                );
                tex_param(
                    LINUX_GL_TEXTURE_2D,
                    LINUX_GL_TEXTURE_MIN_FILTER,
                    LINUX_GL_LINEAR_MIPMAP_LINEAR,
                );
                tex_param(
                    LINUX_GL_TEXTURE_2D,
                    LINUX_GL_TEXTURE_MAG_FILTER,
                    LINUX_GL_LINEAR,
                );
                tex_param(
                    LINUX_GL_TEXTURE_2D,
                    LINUX_GL_TEXTURE_WRAP_S,
                    LINUX_GL_REPEAT,
                );
                tex_param(
                    LINUX_GL_TEXTURE_2D,
                    LINUX_GL_TEXTURE_WRAP_T,
                    LINUX_GL_REPEAT,
                );
                tex_param(
                    LINUX_GL_TEXTURE_2D,
                    LINUX_GL_TEXTURE_MAX_LEVEL,
                    i32::from(total_mips.saturating_sub(1)),
                );
                let _: Option<LinuxResidentMipTexture> = res.textures.insert(
                    slot,
                    LinuxResidentMipTexture {
                        tex_id,
                        base_width: base_w,
                        base_height: base_h,
                        total_mips,
                        min_lod_clamp: total_mips.saturating_sub(1),
                    },
                );
            }
            let Some(entry) = res.textures.get_mut(&slot) else {
                continue;
            };
            if mip >= entry.total_mips {
                continue;
            }
            let mip_w: u32 = (entry.base_width >> shift).max(1);
            let mip_h: u32 = (entry.base_height >> shift).max(1);
            let need_bytes: usize = (mip_w as usize)
                .saturating_mul(mip_h as usize)
                .saturating_mul(4);
            let rgba8: &[u8] = up.get_rgba8().as_slice();
            if rgba8.len() < need_bytes {
                continue;
            }
            bind_tex(LINUX_GL_TEXTURE_2D, entry.tex_id);
            tex_sub(
                LINUX_GL_TEXTURE_2D,
                i32::from(mip),
                0,
                0,
                mip_w as i32,
                mip_h as i32,
                LINUX_GL_RGBA,
                LINUX_GL_UNSIGNED_BYTE,
                rgba8.as_ptr().cast::<c_void>(),
            );
            let next_clamp: u8 = up
                .get_min_lod_clamp()
                .min(mip)
                .min(entry.total_mips.saturating_sub(1));
            entry.min_lod_clamp = next_clamp;
            tex_param(
                LINUX_GL_TEXTURE_2D,
                LINUX_GL_TEXTURE_BASE_LEVEL,
                i32::from(next_clamp),
            );
        }
    }
}

/// Executes a hardware GLES 3.0 `DirectGpuScenePass` (`OceanFluid` or `World3d`) into the offscreen scene color texture.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&mut LinuxEglGlesSurface` - Live EGL/GLES3 surface owning the scene pipeline.
/// - `&DirectGpuScenePass` - Hardware ocean or 3D scene pass payload.
///
/// # Returns
///
/// - `u32` - GL texture ID to bind to `GL_TEXTURE3` (`u_external_tex`).
unsafe fn linux_gles_execute_scene_pass(
    syms: &LinuxEglGlesSyms,
    surface: &mut LinuxEglGlesSurface,
    pass: &DirectGpuScenePass,
) -> u32 {
    let fallback_ext: u32 = surface.get_external_tex();
    let max_dim: u32 = surface.get_max_tex_dim().clamp(256, 4096);
    let ui_vao: u32 = surface.get_vao();
    let LinuxEglGlesSurface { scene, .. } = surface;
    // SAFETY: Executes compiled GLES 3.0 scene shaders into the owned offscreen FBO on the active context.
    unsafe {
        if scene.is_none() {
            *scene = linux_gles_init_scene_pipeline(syms);
        }
        let Some(sc) = scene.as_mut() else {
            return fallback_ext;
        };
        let (req_w, req_h): (u32, u32) = match pass {
            DirectGpuScenePass::OceanFluid(ocean) => (
                ocean.get_target_width().clamp(64, max_dim),
                ocean.get_target_height().clamp(64, max_dim),
            ),
            DirectGpuScenePass::World3d(world) => (
                world.get_target_width().clamp(64, max_dim),
                world.get_target_height().clamp(64, max_dim),
            ),
            DirectGpuScenePass::PbrScene(pbr) => (
                pbr.get_target_width().clamp(64, max_dim),
                pbr.get_target_height().clamp(64, max_dim),
            ),
        };
        let active_tex: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_active_texture() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let del_tex: unsafe extern "C" fn(i32, *const u32) =
            transmute(syms.get_gl_delete_textures() as *const c_void);
        let bind_fbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_framebuffer() as *const c_void);
        let fbo_tex2d: unsafe extern "C" fn(u32, u32, u32, u32, i32) =
            transmute(syms.get_gl_framebuffer_texture_2d() as *const c_void);
        let bind_rbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_renderbuffer() as *const c_void);
        let rbo_storage: unsafe extern "C" fn(u32, u32, i32, i32) =
            transmute(syms.get_gl_renderbuffer_storage() as *const c_void);
        let fbo_rbo: unsafe extern "C" fn(u32, u32, u32, u32) =
            transmute(syms.get_gl_framebuffer_renderbuffer() as *const c_void);
        if sc.get_scene_w() != req_w || sc.get_scene_h() != req_h {
            active_tex(LINUX_GL_TEXTURE3);
            let old_tex: u32 = sc.get_scene_color_tex();
            if old_tex != 0 {
                del_tex(1, &old_tex);
            }
            let new_tex: u32 = linux_gles_create_empty_rgba8_texture(syms, req_w, req_h);
            sc.set_scene_color_tex(new_tex);
            bind_rbo(LINUX_GL_RENDERBUFFER, sc.get_scene_depth_rbo());
            rbo_storage(
                LINUX_GL_RENDERBUFFER,
                LINUX_GL_DEPTH_COMPONENT24,
                req_w as i32,
                req_h as i32,
            );
            bind_fbo(LINUX_GL_FRAMEBUFFER, sc.get_scene_fbo());
            fbo_tex2d(
                LINUX_GL_FRAMEBUFFER,
                LINUX_GL_COLOR_ATTACHMENT0,
                LINUX_GL_TEXTURE_2D,
                new_tex,
                0,
            );
            fbo_rbo(
                LINUX_GL_FRAMEBUFFER,
                LINUX_GL_DEPTH_ATTACHMENT,
                LINUX_GL_RENDERBUFFER,
                sc.get_scene_depth_rbo(),
            );
            sc.set_scene_w(req_w);
            sc.set_scene_h(req_h);
        }
        let gl_viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            transmute(syms.get_gl_viewport() as *const c_void);
        let gl_disable: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable() as *const c_void);
        let gl_enable: unsafe extern "C" fn(u32) = transmute(syms.get_gl_enable() as *const c_void);
        let depth_mask: unsafe extern "C" fn(u8) =
            transmute(syms.get_gl_depth_mask() as *const c_void);
        let depth_func: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_depth_func() as *const c_void);
        let clear_depthf: unsafe extern "C" fn(f32) =
            transmute(syms.get_gl_clear_depthf() as *const c_void);
        let clear_color: unsafe extern "C" fn(f32, f32, f32, f32) =
            transmute(syms.get_gl_clear_color() as *const c_void);
        let gl_clear: unsafe extern "C" fn(u32) = transmute(syms.get_gl_clear() as *const c_void);
        let use_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let uni4f: unsafe extern "C" fn(i32, f32, f32, f32, f32) =
            transmute(syms.get_gl_uniform4f() as *const c_void);
        let uni_mat4: unsafe extern "C" fn(i32, i32, u8, *const f32) =
            transmute(syms.get_gl_uniform_matrix4fv() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let bind_buf: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_buffer() as *const c_void);
        let buf_data: unsafe extern "C" fn(u32, isize, *const c_void, u32) =
            transmute(syms.get_gl_buffer_data() as *const c_void);
        let buf_sub: unsafe extern "C" fn(u32, isize, isize, *const c_void) =
            transmute(syms.get_gl_buffer_sub_data() as *const c_void);
        let draw_arrays: unsafe extern "C" fn(u32, i32, i32) =
            transmute(syms.get_gl_draw_arrays() as *const c_void);
        let draw_instanced: unsafe extern "C" fn(u32, i32, i32, i32) =
            transmute(syms.get_gl_draw_arrays_instanced() as *const c_void);
        let attrib_ptr: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void) =
            transmute(syms.get_gl_vertex_attrib_pointer() as *const c_void);
        bind_fbo(LINUX_GL_FRAMEBUFFER, sc.get_scene_fbo());
        gl_disable(LINUX_GL_SCISSOR_TEST);
        gl_viewport(0, 0, req_w as i32, req_h as i32);
        match pass {
            DirectGpuScenePass::OceanFluid(ocean) => {
                let wake_w: u32 = ocean.get_wake_width().max(1);
                let wake_h: u32 = ocean.get_wake_height().max(1);
                let wake_bytes: &[u8] = ocean.get_wake_rgba8().as_slice();
                let req_wake: usize = (wake_w as usize)
                    .saturating_mul(wake_h as usize)
                    .saturating_mul(4);
                if wake_bytes.len() >= req_wake
                    && (sc.get_wake_w() != wake_w
                        || sc.get_wake_h() != wake_h
                        || ocean.get_has_active_wake())
                {
                    let pixel_store: unsafe extern "C" fn(u32, i32) =
                        transmute(syms.get_gl_pixel_storei() as *const c_void);
                    let tex_sub: unsafe extern "C" fn(
                        u32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        u32,
                        u32,
                        *const c_void,
                    ) = transmute(syms.get_gl_tex_sub_image_2d() as *const c_void);
                    active_tex(LINUX_GL_TEXTURE0);
                    if sc.get_wake_w() != wake_w || sc.get_wake_h() != wake_h {
                        let old_wake: u32 = sc.get_wake_tex();
                        if old_wake != 0 {
                            del_tex(1, &old_wake);
                        }
                        let new_wake: u32 = linux_gles_create_texture(
                            syms,
                            LINUX_GL_RGBA8,
                            LINUX_GL_RGBA,
                            wake_w,
                            wake_h,
                            wake_bytes,
                            4,
                        );
                        sc.set_wake_tex(new_wake);
                        sc.set_wake_w(wake_w);
                        sc.set_wake_h(wake_h);
                    } else {
                        bind_tex(LINUX_GL_TEXTURE_2D, sc.get_wake_tex());
                        pixel_store(LINUX_GL_UNPACK_ALIGNMENT, 4);
                        pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
                        pixel_store(LINUX_GL_UNPACK_SKIP_ROWS, 0);
                        pixel_store(LINUX_GL_UNPACK_SKIP_PIXELS, 0);
                        tex_sub(
                            LINUX_GL_TEXTURE_2D,
                            0,
                            0,
                            0,
                            wake_w as i32,
                            wake_h as i32,
                            LINUX_GL_RGBA,
                            LINUX_GL_UNSIGNED_BYTE,
                            wake_bytes.as_ptr().cast::<c_void>(),
                        );
                    }
                }
                gl_disable(LINUX_GL_DEPTH_TEST);
                depth_mask(0);
                gl_disable(LINUX_GL_BLEND);
                use_prog(sc.get_ocean_program());
                active_tex(LINUX_GL_TEXTURE0);
                bind_tex(LINUX_GL_TEXTURE_2D, sc.get_wake_tex());
                let boat_uv: [f32; 2] = ocean.get_boat_uv();
                let sun: [f32; 3] = ocean.get_sun_dir();
                if sc.get_ocean_time_loc() >= 0 {
                    uni4f(
                        sc.get_ocean_time_loc(),
                        ocean.get_sim_time(),
                        ocean.get_agitation(),
                        ocean.get_horizon_v(),
                        ocean.get_aspect(),
                    );
                }
                if sc.get_ocean_roll_loc() >= 0 {
                    uni4f(
                        sc.get_ocean_roll_loc(),
                        ocean.get_roll_cos(),
                        ocean.get_roll_sin(),
                        boat_uv[0],
                        boat_uv[1],
                    );
                }
                if sc.get_ocean_sun_loc() >= 0 {
                    uni4f(
                        sc.get_ocean_sun_loc(),
                        sun[0],
                        sun[1],
                        sun[2],
                        if ocean.get_has_active_wake() {
                            1.0
                        } else {
                            0.0
                        },
                    );
                }
                bind_vao(ui_vao);
                draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
                let boat_verts: &[GpuOceanBoatVertex] = ocean.get_boat_vertices().as_slice();
                if !boat_verts.is_empty() {
                    let byte_len: usize = boat_verts
                        .len()
                        .saturating_mul(size_of::<GpuOceanBoatVertex>());
                    gl_disable(LINUX_GL_BLEND);
                    depth_mask(1);
                    clear_depthf(1.0);
                    gl_clear(LINUX_GL_DEPTH_BUFFER_BIT);
                    gl_enable(LINUX_GL_DEPTH_TEST);
                    depth_func(LINUX_GL_LESS);
                    use_prog(sc.get_boat_program());
                    bind_vao(sc.get_boat_vao());
                    bind_buf(LINUX_GL_ARRAY_BUFFER, sc.get_boat_vbo());
                    if byte_len > sc.get_boat_vbo_cap() {
                        let cap: usize = byte_len.max(1024).next_power_of_two();
                        buf_data(
                            LINUX_GL_ARRAY_BUFFER,
                            cap as isize,
                            null(),
                            LINUX_GL_STREAM_DRAW,
                        );
                        sc.set_boat_vbo_cap(cap);
                    }
                    buf_sub(
                        LINUX_GL_ARRAY_BUFFER,
                        0,
                        byte_len as isize,
                        boat_verts.as_ptr().cast::<c_void>(),
                    );
                    draw_arrays(LINUX_GL_TRIANGLES, 0, boat_verts.len() as i32);
                    bind_vao(0);
                    gl_disable(LINUX_GL_DEPTH_TEST);
                    depth_mask(0);
                }
            }
            DirectGpuScenePass::World3d(world) => {
                let cam: [f32; 4] = world.get_camera_pos();
                let sun_fog: [f32; 4] = world.get_sun_dir_fog();
                let sun_col: [f32; 4] = world.get_sun_color_ambient();
                let sky_hor: [f32; 4] = world.get_sky_horizon_tod();
                let sky_zen: [f32; 4] = world.get_sky_zenith_aspect();
                gl_disable(LINUX_GL_BLEND);
                depth_mask(1);
                clear_depthf(1.0);
                clear_color(0.04, 0.05, 0.09, 1.0);
                gl_clear(LINUX_GL_COLOR_BUFFER_BIT | LINUX_GL_DEPTH_BUFFER_BIT);
                let verts: &[GpuWorld3dVertex] = world.get_mesh_buffer().get_vertices().as_slice();
                let insts: &[GpuWorld3dInstance] = world.get_instances().as_slice();
                let has_meshes: bool = !verts.is_empty() && !insts.is_empty();
                if has_meshes {
                    let mesh_rev: u64 = world.get_mesh_buffer().get_revision();
                    bind_vao(sc.get_mesh3d_vao());
                    if sc.get_mesh3d_vert_rev() != mesh_rev || sc.get_mesh3d_vert_cap() == 0 {
                        let vbytes: usize =
                            verts.len().saturating_mul(size_of::<GpuWorld3dVertex>());
                        bind_buf(LINUX_GL_ARRAY_BUFFER, sc.get_mesh3d_vert_vbo());
                        if vbytes > sc.get_mesh3d_vert_cap() {
                            let cap: usize = vbytes.max(4096).next_power_of_two();
                            buf_data(
                                LINUX_GL_ARRAY_BUFFER,
                                cap as isize,
                                null(),
                                LINUX_GL_STATIC_DRAW,
                            );
                            sc.set_mesh3d_vert_cap(cap);
                        }
                        buf_sub(
                            LINUX_GL_ARRAY_BUFFER,
                            0,
                            vbytes as isize,
                            verts.as_ptr().cast::<c_void>(),
                        );
                        sc.set_mesh3d_vert_rev(mesh_rev);
                    }
                    let ibytes: usize = insts.len().saturating_mul(size_of::<GpuWorld3dInstance>());
                    bind_buf(LINUX_GL_ARRAY_BUFFER, sc.get_mesh3d_inst_vbo());
                    if ibytes > sc.get_mesh3d_inst_cap() {
                        let cap: usize = ibytes.max(4096).next_power_of_two();
                        buf_data(
                            LINUX_GL_ARRAY_BUFFER,
                            cap as isize,
                            null(),
                            LINUX_GL_STREAM_DRAW,
                        );
                        sc.set_mesh3d_inst_cap(cap);
                    }
                    buf_sub(
                        LINUX_GL_ARRAY_BUFFER,
                        0,
                        ibytes as isize,
                        insts.as_ptr().cast::<c_void>(),
                    );
                    gl_enable(LINUX_GL_DEPTH_TEST);
                    depth_func(LINUX_GL_LESS);
                    depth_mask(1);
                    use_prog(sc.get_mesh3d_program());
                    let vp: [f32; 16] = world.get_view_proj();
                    if sc.get_mesh3d_vp_loc() >= 0 {
                        uni_mat4(sc.get_mesh3d_vp_loc(), 1, 0, vp.as_ptr());
                    }
                    if sc.get_mesh3d_cam_loc() >= 0 {
                        uni4f(sc.get_mesh3d_cam_loc(), cam[0], cam[1], cam[2], cam[3]);
                    }
                    if sc.get_mesh3d_sun_fog_loc() >= 0 {
                        uni4f(
                            sc.get_mesh3d_sun_fog_loc(),
                            sun_fog[0],
                            sun_fog[1],
                            sun_fog[2],
                            sun_fog[3],
                        );
                    }
                    if sc.get_mesh3d_sun_col_loc() >= 0 {
                        uni4f(
                            sc.get_mesh3d_sun_col_loc(),
                            sun_col[0],
                            sun_col[1],
                            sun_col[2],
                            sun_col[3],
                        );
                    }
                    if sc.get_mesh3d_hor_loc() >= 0 {
                        uni4f(
                            sc.get_mesh3d_hor_loc(),
                            sky_hor[0],
                            sky_hor[1],
                            sky_hor[2],
                            sky_hor[3],
                        );
                    }
                    if sc.get_mesh3d_zen_loc() >= 0 {
                        uni4f(
                            sc.get_mesh3d_zen_loc(),
                            sky_zen[0],
                            sky_zen[1],
                            sky_zen[2],
                            sky_zen[3],
                        );
                    }
                    for batch in world.get_draw_batches().iter() {
                        if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                            continue;
                        }
                        let base_byte_off: usize =
                            (batch.get_instance_start() as usize).saturating_mul(96);
                        for slot in 0u32..6u32 {
                            attrib_ptr(
                                3 + slot,
                                4,
                                LINUX_GL_FLOAT,
                                0,
                                96,
                                (base_byte_off + (slot as usize) * 16) as *const c_void,
                            );
                        }
                        draw_instanced(
                            LINUX_GL_TRIANGLES,
                            batch.get_vertex_start() as i32,
                            batch.get_vertex_count() as i32,
                            batch.get_instance_count() as i32,
                        );
                    }
                }
                gl_enable(LINUX_GL_DEPTH_TEST);
                depth_func(LINUX_GL_LEQUAL);
                depth_mask(0);
                use_prog(sc.get_sky3d_program());
                let sky_vp: [f32; 16] = world.get_view_proj();
                if sc.get_sky3d_vp_loc() >= 0 {
                    uni_mat4(sc.get_sky3d_vp_loc(), 1, 0, sky_vp.as_ptr());
                }
                if sc.get_sky3d_cam_loc() >= 0 {
                    uni4f(sc.get_sky3d_cam_loc(), cam[0], cam[1], cam[2], cam[3]);
                }
                if sc.get_sky3d_sun_dir_loc() >= 0 {
                    uni4f(
                        sc.get_sky3d_sun_dir_loc(),
                        sun_fog[0],
                        sun_fog[1],
                        sun_fog[2],
                        sun_fog[3],
                    );
                }
                if sc.get_sky3d_sun_loc() >= 0 {
                    uni4f(
                        sc.get_sky3d_sun_loc(),
                        sun_col[0],
                        sun_col[1],
                        sun_col[2],
                        sun_col[3],
                    );
                }
                if sc.get_sky3d_hor_loc() >= 0 {
                    uni4f(
                        sc.get_sky3d_hor_loc(),
                        sky_hor[0],
                        sky_hor[1],
                        sky_hor[2],
                        sky_hor[3],
                    );
                }
                if sc.get_sky3d_zen_loc() >= 0 {
                    uni4f(
                        sc.get_sky3d_zen_loc(),
                        sky_zen[0],
                        sky_zen[1],
                        sky_zen[2],
                        sky_zen[3],
                    );
                }
                bind_vao(ui_vao);
                draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
                if has_meshes {
                    let alpha_batches: &[GpuWorld3dMeshRange] =
                        world.get_alpha_draw_batches().as_slice();
                    if !alpha_batches.is_empty() {
                        bind_vao(sc.get_mesh3d_vao());
                        bind_buf(LINUX_GL_ARRAY_BUFFER, sc.get_mesh3d_inst_vbo());
                        use_prog(sc.get_mesh3d_program());
                        depth_func(LINUX_GL_LESS);
                        let gl_blend_sep: unsafe extern "C" fn(u32, u32, u32, u32) =
                            transmute(syms.get_gl_blend_func_separate() as *const c_void);
                        gl_enable(LINUX_GL_BLEND);
                        gl_blend_sep(
                            LINUX_GL_SRC_ALPHA,
                            LINUX_GL_ONE_MINUS_SRC_ALPHA,
                            LINUX_GL_ONE,
                            LINUX_GL_ONE_MINUS_SRC_ALPHA,
                        );
                        depth_mask(0);
                        for batch in alpha_batches.iter() {
                            if batch.get_vertex_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            let base_byte_off: usize =
                                (batch.get_instance_start() as usize).saturating_mul(96);
                            for slot in 0u32..6u32 {
                                attrib_ptr(
                                    3 + slot,
                                    4,
                                    LINUX_GL_FLOAT,
                                    0,
                                    96,
                                    (base_byte_off + (slot as usize) * 16) as *const c_void,
                                );
                            }
                            draw_instanced(
                                LINUX_GL_TRIANGLES,
                                batch.get_vertex_start() as i32,
                                batch.get_vertex_count() as i32,
                                batch.get_instance_count() as i32,
                            );
                        }
                        gl_disable(LINUX_GL_BLEND);
                    }
                }
                bind_vao(0);
                gl_disable(LINUX_GL_DEPTH_TEST);
                depth_mask(0);
            }
            DirectGpuScenePass::PbrScene(pbr) => {
                gl_disable(LINUX_GL_BLEND);
                depth_mask(1);
                clear_depthf(1.0);
                clear_color(0.04, 0.05, 0.09, 1.0);
                gl_clear(LINUX_GL_COLOR_BUFFER_BIT | LINUX_GL_DEPTH_BUFFER_BIT);
                if linux_gles_ensure_pbr_resources(syms, &mut sc.pbr)
                    && let Some(res) = sc.pbr.as_mut()
                {
                    linux_gles_apply_pbr_mip_uploads(
                        syms,
                        res,
                        pbr.get_texture_uploads().as_slice(),
                    );
                    let tex_img: unsafe extern "C" fn(
                        u32,
                        i32,
                        i32,
                        i32,
                        i32,
                        i32,
                        u32,
                        u32,
                        *const c_void,
                    ) = transmute(syms.get_gl_tex_image_2d() as *const c_void);
                    let uni4i: unsafe extern "C" fn(i32, i32, i32, i32, i32) =
                        transmute(syms.get_gl_uniform4i() as *const c_void);
                    let uni4fv: unsafe extern "C" fn(i32, i32, *const f32) =
                        transmute(syms.get_gl_uniform4fv() as *const c_void);
                    let draw_elem_inst: unsafe extern "C" fn(u32, i32, u32, *const c_void, i32) =
                        transmute(syms.get_gl_draw_elements_instanced() as *const c_void);
                    let attrib_iptr: unsafe extern "C" fn(u32, i32, u32, i32, *const c_void) =
                        transmute(syms.get_gl_vertex_attrib_ipointer() as *const c_void);
                    let enable_attr: unsafe extern "C" fn(u32) =
                        transmute(syms.get_gl_enable_vertex_attrib_array() as *const c_void);
                    let disable_attr: unsafe extern "C" fn(u32) =
                        transmute(syms.get_gl_disable_vertex_attrib_array() as *const c_void);
                    let gl_enable_blend: unsafe extern "C" fn(u32, u32, u32, u32) =
                        transmute(syms.get_gl_blend_func_separate() as *const c_void);
                    let cam_exp: [f32; 4] = pbr.get_camera_pos_exposure();
                    let sun_fog: [f32; 4] = pbr.get_sun_dir_fog();
                    let sun_col: [f32; 4] = pbr.get_sun_color_ambient();
                    let sky_hor: [f32; 4] = pbr.get_sky_horizon_tod();
                    let sky_zen: [f32; 4] = pbr.get_sky_zenith_agx();
                    let sky_vp: [f32; 16] = pbr.get_view_proj();
                    gl_disable(LINUX_GL_DEPTH_TEST);
                    depth_mask(0);
                    use_prog(res.sky_program);
                    if res.sky_vp_loc >= 0 {
                        uni_mat4(res.sky_vp_loc, 1, 0, sky_vp.as_ptr());
                    }
                    if res.sky_cam_loc >= 0 {
                        uni4f(
                            res.sky_cam_loc,
                            cam_exp[0],
                            cam_exp[1],
                            cam_exp[2],
                            cam_exp[3],
                        );
                    }
                    if res.sky_sun_fog_loc >= 0 {
                        uni4f(
                            res.sky_sun_fog_loc,
                            sun_fog[0],
                            sun_fog[1],
                            sun_fog[2],
                            sun_fog[3],
                        );
                    }
                    if res.sky_sun_col_loc >= 0 {
                        uni4f(
                            res.sky_sun_col_loc,
                            sun_col[0],
                            sun_col[1],
                            sun_col[2],
                            sun_col[3],
                        );
                    }
                    if res.sky_hor_loc >= 0 {
                        uni4f(
                            res.sky_hor_loc,
                            sky_hor[0],
                            sky_hor[1],
                            sky_hor[2],
                            sky_hor[3],
                        );
                    }
                    if res.sky_zen_agx_loc >= 0 {
                        uni4f(
                            res.sky_zen_agx_loc,
                            sky_zen[0],
                            sky_zen[1],
                            sky_zen[2],
                            sky_zen[3],
                        );
                    }
                    bind_vao(ui_vao);
                    draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
                    let mesh_buf: &GpuPbrMeshBuffer = pbr.get_mesh_buffer();
                    let verts: &[QuantizedVertex3D] = mesh_buf.get_vertices().as_slice();
                    let indices: &[u32] = mesh_buf.get_indices().as_slice();
                    let insts: &[GpuPbrInstance3D] = pbr.get_instances().as_slice();
                    let batches: &[GpuPbrDrawBatch] = pbr.get_draw_batches().as_slice();
                    if !verts.is_empty()
                        && !indices.is_empty()
                        && !insts.is_empty()
                        && !batches.is_empty()
                    {
                        bind_vao(res.vao);
                        let rev: u64 = mesh_buf.get_revision();
                        if res.mesh_rev != rev || res.vert_cap == 0 || res.idx_cap == 0 {
                            let vbytes: usize =
                                verts.len().saturating_mul(size_of::<QuantizedVertex3D>());
                            bind_buf(LINUX_GL_ARRAY_BUFFER, res.vert_vbo);
                            if vbytes > res.vert_cap {
                                let cap: usize = vbytes.max(4096).next_power_of_two();
                                buf_data(
                                    LINUX_GL_ARRAY_BUFFER,
                                    cap as isize,
                                    null(),
                                    LINUX_GL_STATIC_DRAW,
                                );
                                res.vert_cap = cap;
                            }
                            buf_sub(
                                LINUX_GL_ARRAY_BUFFER,
                                0,
                                vbytes as isize,
                                verts.as_ptr().cast::<c_void>(),
                            );
                            let ibytes: usize = indices.len().saturating_mul(size_of::<u32>());
                            bind_buf(LINUX_GL_ELEMENT_ARRAY_BUFFER, res.idx_ebo);
                            if ibytes > res.idx_cap {
                                let cap: usize = ibytes.max(4096).next_power_of_two();
                                buf_data(
                                    LINUX_GL_ELEMENT_ARRAY_BUFFER,
                                    cap as isize,
                                    null(),
                                    LINUX_GL_STATIC_DRAW,
                                );
                                res.idx_cap = cap;
                            }
                            buf_sub(
                                LINUX_GL_ELEMENT_ARRAY_BUFFER,
                                0,
                                ibytes as isize,
                                indices.as_ptr().cast::<c_void>(),
                            );
                            let skin_verts: &[QuantizedSkinVertex3D] =
                                mesh_buf.get_skin_vertices().as_slice();
                            if !skin_verts.is_empty() {
                                let sbytes: usize = skin_verts
                                    .len()
                                    .saturating_mul(size_of::<QuantizedSkinVertex3D>());
                                bind_buf(LINUX_GL_ARRAY_BUFFER, res.skin_vbo);
                                if sbytes > res.skin_cap {
                                    let cap: usize = sbytes.max(4096).next_power_of_two();
                                    buf_data(
                                        LINUX_GL_ARRAY_BUFFER,
                                        cap as isize,
                                        null(),
                                        LINUX_GL_STATIC_DRAW,
                                    );
                                    res.skin_cap = cap;
                                }
                                buf_sub(
                                    LINUX_GL_ARRAY_BUFFER,
                                    0,
                                    sbytes as isize,
                                    skin_verts.as_ptr().cast::<c_void>(),
                                );
                                enable_attr(3);
                                attrib_iptr(3, 4, LINUX_GL_UNSIGNED_SHORT, 16, null());
                                enable_attr(4);
                                attrib_ptr(4, 4, LINUX_GL_UNSIGNED_BYTE, 1, 16, 8 as *const c_void);
                            } else {
                                disable_attr(3);
                                disable_attr(4);
                            }
                            res.has_skin_verts = !skin_verts.is_empty();
                            res.vert_base_off = 0;
                            res.skin_base_off = 0;
                            bind_buf(LINUX_GL_ARRAY_BUFFER, res.vert_vbo);
                            attrib_iptr(0, 4, LINUX_GL_UNSIGNED_SHORT, 24, null());
                            attrib_iptr(1, 4, LINUX_GL_SHORT, 24, 8 as *const c_void);
                            attrib_iptr(2, 2, LINUX_GL_UNSIGNED_INT, 24, 16 as *const c_void);
                            let morph_deltas: &[[f32; 4]] = mesh_buf.get_morph_deltas().as_slice();
                            if !morph_deltas.is_empty() {
                                let rows: usize = pack_pbr_morph_deltas_into(
                                    morph_deltas,
                                    &mut res.data_tex_scratch,
                                );
                                bind_tex(LINUX_GL_TEXTURE_2D, res.morph_tex);
                                tex_img(
                                    LINUX_GL_TEXTURE_2D,
                                    0,
                                    LINUX_GL_RGBA32F as i32,
                                    256,
                                    rows as i32,
                                    0,
                                    LINUX_GL_RGBA,
                                    LINUX_GL_FLOAT,
                                    res.data_tex_scratch.as_ptr().cast::<c_void>(),
                                );
                            }
                            res.mesh_rev = rev;
                        }
                        let inst_bytes: usize =
                            insts.len().saturating_mul(size_of::<GpuPbrInstance3D>());
                        bind_buf(LINUX_GL_ARRAY_BUFFER, res.inst_vbo);
                        if inst_bytes > res.inst_cap {
                            let cap: usize = inst_bytes.max(4096).next_power_of_two();
                            buf_data(
                                LINUX_GL_ARRAY_BUFFER,
                                cap as isize,
                                null(),
                                LINUX_GL_STREAM_DRAW,
                            );
                            res.inst_cap = cap;
                        }
                        buf_sub(
                            LINUX_GL_ARRAY_BUFFER,
                            0,
                            inst_bytes as isize,
                            insts.as_ptr().cast::<c_void>(),
                        );
                        let default_mat: [GpuMaterialData3D; 1] = [GpuMaterialData3D::default()];
                        let mats_slice: &[GpuMaterialData3D] = if pbr.get_materials().is_empty() {
                            &default_mat
                        } else {
                            pbr.get_materials().as_slice()
                        };
                        bind_tex(LINUX_GL_TEXTURE_2D, res.mat_tex);
                        tex_img(
                            LINUX_GL_TEXTURE_2D,
                            0,
                            LINUX_GL_RGBA32F as i32,
                            10,
                            mats_slice.len() as i32,
                            0,
                            LINUX_GL_RGBA,
                            LINUX_GL_FLOAT,
                            mats_slice.as_ptr().cast::<c_void>(),
                        );
                        let bones_slice: &[[f32; 16]] = pbr.get_bone_matrices().as_slice();
                        if !bones_slice.is_empty() {
                            let bone_rows: usize =
                                pack_pbr_bone_matrices_into(bones_slice, &mut res.data_tex_scratch);
                            bind_tex(LINUX_GL_TEXTURE_2D, res.bone_tex);
                            tex_img(
                                LINUX_GL_TEXTURE_2D,
                                0,
                                LINUX_GL_RGBA32F as i32,
                                256,
                                bone_rows as i32,
                                0,
                                LINUX_GL_RGBA,
                                LINUX_GL_FLOAT,
                                res.data_tex_scratch.as_ptr().cast::<c_void>(),
                            );
                        }
                        let lights_slice: &[GpuPackedLocalLight] =
                            pbr.get_local_lights().as_slice();
                        if !lights_slice.is_empty() {
                            let lcount: usize = lights_slice.len().min(PBR_MAX_LOCAL_LIGHTS);
                            bind_tex(LINUX_GL_TEXTURE_2D, res.light_tex);
                            tex_img(
                                LINUX_GL_TEXTURE_2D,
                                0,
                                LINUX_GL_RGBA32F as i32,
                                4,
                                lcount as i32,
                                0,
                                LINUX_GL_RGBA,
                                LINUX_GL_FLOAT,
                                lights_slice.as_ptr().cast::<c_void>(),
                            );
                        }
                        active_tex(LINUX_GL_TEXTURE0 + 5);
                        bind_tex(LINUX_GL_TEXTURE_2D, res.bone_tex);
                        active_tex(LINUX_GL_TEXTURE0 + 6);
                        bind_tex(LINUX_GL_TEXTURE_2D, res.mat_tex);
                        active_tex(LINUX_GL_TEXTURE0 + 7);
                        bind_tex(LINUX_GL_TEXTURE_2D, res.light_tex);
                        active_tex(LINUX_GL_TEXTURE0 + 8);
                        bind_tex(LINUX_GL_TEXTURE_2D, res.morph_tex);
                        gl_enable(LINUX_GL_DEPTH_TEST);
                        depth_func(LINUX_GL_LESS);
                        depth_mask(1);
                        use_prog(res.scene_program);
                        let vp: [f32; 16] = pbr.get_view_proj();
                        if res.vp_loc >= 0 {
                            uni_mat4(res.vp_loc, 1, 0, vp.as_ptr());
                        }
                        if res.cam_exp_loc >= 0 {
                            uni4f(
                                res.cam_exp_loc,
                                cam_exp[0],
                                cam_exp[1],
                                cam_exp[2],
                                cam_exp[3],
                            );
                        }
                        if res.sun_fog_loc >= 0 {
                            uni4f(
                                res.sun_fog_loc,
                                sun_fog[0],
                                sun_fog[1],
                                sun_fog[2],
                                sun_fog[3],
                            );
                        }
                        if res.sun_col_loc >= 0 {
                            uni4f(
                                res.sun_col_loc,
                                sun_col[0],
                                sun_col[1],
                                sun_col[2],
                                sun_col[3],
                            );
                        }
                        if res.hor_loc >= 0 {
                            uni4f(res.hor_loc, sky_hor[0], sky_hor[1], sky_hor[2], sky_hor[3]);
                        }
                        if res.zen_agx_loc >= 0 {
                            uni4f(
                                res.zen_agx_loc,
                                sky_zen[0],
                                sky_zen[1],
                                sky_zen[2],
                                sky_zen[3],
                            );
                        }
                        if res.ibl_sh_loc >= 0 {
                            let sh_arr: [[f32; 4]; 9] = pbr.get_ibl_sh();
                            uni4fv(res.ibl_sh_loc, 9, sh_arr.as_ptr().cast::<f32>());
                        }
                        if res.morph_weights_loc >= 0 {
                            let mut flat_mw: [f32; 16] = [0.0; 16];
                            let mw_src: &[f32] = pbr.get_morph_weights().as_slice();
                            let copy_len: usize = mw_src.len().min(16);
                            flat_mw[..copy_len].copy_from_slice(&mw_src[..copy_len]);
                            uni4fv(res.morph_weights_loc, 4, flat_mw.as_ptr());
                        }
                        let morph_stride: i32 = if !mesh_buf.get_morph_deltas().is_empty() {
                            verts.len() as i32
                        } else {
                            0
                        };
                        let light_count: i32 = lights_slice.len().min(PBR_MAX_LOCAL_LIGHTS) as i32;
                        let mut alpha_active: bool = false;
                        for batch in batches.iter() {
                            if batch.get_index_count() == 0 || batch.get_instance_count() == 0 {
                                continue;
                            }
                            let want_alpha: bool =
                                batch.get_pso_variant() == PBR_PSO_VARIANT_ALPHA_BLEND;
                            if want_alpha != alpha_active {
                                if want_alpha {
                                    gl_enable(LINUX_GL_BLEND);
                                    gl_enable_blend(
                                        LINUX_GL_SRC_ALPHA,
                                        LINUX_GL_ONE_MINUS_SRC_ALPHA,
                                        LINUX_GL_ONE,
                                        LINUX_GL_ONE_MINUS_SRC_ALPHA,
                                    );
                                    depth_mask(0);
                                } else {
                                    gl_disable(LINUX_GL_BLEND);
                                    depth_mask(1);
                                }
                                alpha_active = want_alpha;
                            }
                            let vert_byte_off: usize =
                                (batch.get_base_vertex() as usize).saturating_mul(24);
                            if res.vert_base_off != vert_byte_off {
                                bind_buf(LINUX_GL_ARRAY_BUFFER, res.vert_vbo);
                                attrib_iptr(
                                    0,
                                    4,
                                    LINUX_GL_UNSIGNED_SHORT,
                                    24,
                                    vert_byte_off as *const c_void,
                                );
                                attrib_iptr(
                                    1,
                                    4,
                                    LINUX_GL_SHORT,
                                    24,
                                    vert_byte_off.saturating_add(8) as *const c_void,
                                );
                                attrib_iptr(
                                    2,
                                    2,
                                    LINUX_GL_UNSIGNED_INT,
                                    24,
                                    vert_byte_off.saturating_add(16) as *const c_void,
                                );
                                res.vert_base_off = vert_byte_off;
                            }
                            if res.has_skin_verts {
                                let skin_byte_off: usize =
                                    (batch.get_base_vertex() as usize).saturating_mul(16);
                                if res.skin_base_off != skin_byte_off {
                                    bind_buf(LINUX_GL_ARRAY_BUFFER, res.skin_vbo);
                                    attrib_iptr(
                                        3,
                                        4,
                                        LINUX_GL_UNSIGNED_SHORT,
                                        16,
                                        skin_byte_off as *const c_void,
                                    );
                                    attrib_ptr(
                                        4,
                                        4,
                                        LINUX_GL_UNSIGNED_BYTE,
                                        1,
                                        16,
                                        skin_byte_off.saturating_add(8) as *const c_void,
                                    );
                                    res.skin_base_off = skin_byte_off;
                                }
                            }
                            bind_buf(LINUX_GL_ARRAY_BUFFER, res.inst_vbo);
                            let base_byte_off: usize =
                                (batch.get_instance_start() as usize).saturating_mul(112);
                            for attr in 0u32..6u32 {
                                attrib_ptr(
                                    5 + attr,
                                    4,
                                    LINUX_GL_FLOAT,
                                    0,
                                    112,
                                    (base_byte_off + (attr as usize) * 16) as *const c_void,
                                );
                            }
                            attrib_iptr(
                                11,
                                4,
                                LINUX_GL_UNSIGNED_INT,
                                112,
                                (base_byte_off + 96) as *const c_void,
                            );
                            let mat_idx: u32 = batch
                                .get_material_index()
                                .min(mats_slice.len().saturating_sub(1) as u32);
                            let mat_ref: &GpuMaterialData3D = &mats_slice[mat_idx as usize];
                            let tex_slots: [u32; 5] = [
                                mat_ref.get_tex_indices_a()[0],
                                mat_ref.get_tex_indices_a()[1],
                                mat_ref.get_tex_indices_a()[2],
                                mat_ref.get_tex_indices_a()[3],
                                mat_ref.get_tex_indices_b()[0],
                            ];
                            let mut tex_mask: i32 = 0;
                            let mut mip_tier: i32 = 3;
                            for (unit, &slot_id) in tex_slots.iter().enumerate() {
                                active_tex(LINUX_GL_TEXTURE0 + (unit as u32));
                                if slot_id != GPU_MATERIAL_NO_TEXTURE
                                    && let Some(res_tex) = res.textures.get(&slot_id)
                                    && res_tex.tex_id != 0
                                {
                                    tex_mask |= 1i32 << unit;
                                    if unit == 0 {
                                        mip_tier = if res_tex.min_lod_clamp == 0 {
                                            0
                                        } else if res_tex.min_lod_clamp <= 2 {
                                            1
                                        } else {
                                            2
                                        };
                                    }
                                    bind_tex(LINUX_GL_TEXTURE_2D, res_tex.tex_id);
                                } else {
                                    bind_tex(LINUX_GL_TEXTURE_2D, res.dummy_white_tex);
                                }
                            }
                            let lod_mip_mask: i32 = i32::from(batch.get_lod_level() & 3)
                                | ((mip_tier & 255) << 8)
                                | ((tex_mask & 31) << 16);
                            if res.batch_params_loc >= 0 {
                                uni4i(
                                    res.batch_params_loc,
                                    i32::from(pbr.get_debug_view_mode()),
                                    lod_mip_mask,
                                    light_count,
                                    mat_idx as i32,
                                );
                            }
                            if res.draw_offsets_loc >= 0 {
                                uni4i(
                                    res.draw_offsets_loc,
                                    batch.get_base_vertex() as i32,
                                    batch.get_instance_start() as i32,
                                    morph_stride,
                                    batch.get_index_start() as i32,
                                );
                            }
                            let idx_off: usize =
                                (batch.get_index_start() as usize).saturating_mul(4);
                            draw_elem_inst(
                                LINUX_GL_TRIANGLES,
                                batch.get_index_count() as i32,
                                LINUX_GL_UNSIGNED_INT,
                                idx_off as *const c_void,
                                batch.get_instance_count() as i32,
                            );
                        }
                        if alpha_active {
                            gl_disable(LINUX_GL_BLEND);
                            depth_mask(1);
                        }
                        active_tex(LINUX_GL_TEXTURE0);
                        bind_vao(0);
                        gl_disable(LINUX_GL_DEPTH_TEST);
                        depth_mask(0);
                    }
                }
            }
        }
        bind_fbo(LINUX_GL_FRAMEBUFFER, 0);
        sc.get_scene_color_tex()
    }
}

/// Releases GLES 3.0 scene pipeline resources owned by `scene`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&LinuxEglScenePipeline` - Scene pipeline to release on the current EGL context.
unsafe fn linux_gles_destroy_scene_pipeline(
    syms: &LinuxEglGlesSyms,
    scene: &LinuxEglScenePipeline,
) {
    // SAFETY: Releases owned GLES 3.0 objects through validated function pointers on the bound context.
    unsafe {
        if syms.get_gl_delete_textures() != 0 {
            let del_tex: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_textures() as *const c_void);
            let texs: [u32; 2] = [scene.get_scene_color_tex(), scene.get_wake_tex()];
            del_tex(2, texs.as_ptr());
        }
        if syms.get_gl_delete_renderbuffers() != 0 && scene.get_scene_depth_rbo() != 0 {
            let del_rbo: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_renderbuffers() as *const c_void);
            let rbo: u32 = scene.get_scene_depth_rbo();
            del_rbo(1, &rbo);
        }
        if syms.get_gl_delete_framebuffers() != 0 && scene.get_scene_fbo() != 0 {
            let del_fbo: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_framebuffers() as *const c_void);
            let fbo: u32 = scene.get_scene_fbo();
            del_fbo(1, &fbo);
        }
        if syms.get_gl_delete_buffers() != 0 {
            let del_buf: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_buffers() as *const c_void);
            let bufs: [u32; 3] = [
                scene.get_boat_vbo(),
                scene.get_mesh3d_vert_vbo(),
                scene.get_mesh3d_inst_vbo(),
            ];
            del_buf(3, bufs.as_ptr());
        }
        if syms.get_gl_delete_vertex_arrays() != 0 {
            let del_vao: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_vertex_arrays() as *const c_void);
            let vaos: [u32; 2] = [scene.get_boat_vao(), scene.get_mesh3d_vao()];
            del_vao(2, vaos.as_ptr());
        }
        if syms.get_gl_delete_program() != 0 {
            let del_prog: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_delete_program() as *const c_void);
            for prog in [
                scene.get_ocean_program(),
                scene.get_boat_program(),
                scene.get_sky3d_program(),
                scene.get_mesh3d_program(),
            ] {
                if prog != 0 {
                    del_prog(prog);
                }
            }
        }
        if let Some(pbr_res) = scene.pbr.as_ref() {
            if syms.get_gl_delete_textures() != 0 {
                let del_tex: unsafe extern "C" fn(i32, *const u32) =
                    transmute(syms.get_gl_delete_textures() as *const c_void);
                let data_texs: [u32; 5] = [
                    pbr_res.bone_tex,
                    pbr_res.mat_tex,
                    pbr_res.light_tex,
                    pbr_res.morph_tex,
                    pbr_res.dummy_white_tex,
                ];
                del_tex(5, data_texs.as_ptr());
                for entry in pbr_res.textures.values() {
                    if entry.tex_id != 0 {
                        del_tex(1, &entry.tex_id);
                    }
                }
            }
            if syms.get_gl_delete_buffers() != 0 {
                let del_buf: unsafe extern "C" fn(i32, *const u32) =
                    transmute(syms.get_gl_delete_buffers() as *const c_void);
                let pbr_bufs: [u32; 4] = [
                    pbr_res.vert_vbo,
                    pbr_res.idx_ebo,
                    pbr_res.skin_vbo,
                    pbr_res.inst_vbo,
                ];
                del_buf(4, pbr_bufs.as_ptr());
            }
            if syms.get_gl_delete_vertex_arrays() != 0 && pbr_res.vao != 0 {
                let del_vao: unsafe extern "C" fn(i32, *const u32) =
                    transmute(syms.get_gl_delete_vertex_arrays() as *const c_void);
                del_vao(1, &pbr_res.vao);
            }
            if syms.get_gl_delete_program() != 0 {
                let del_prog: unsafe extern "C" fn(u32) =
                    transmute(syms.get_gl_delete_program() as *const c_void);
                for prog in [pbr_res.sky_program, pbr_res.scene_program] {
                    if prog != 0 {
                        del_prog(prog);
                    }
                }
            }
        }
    }
}

/// Ensures the Linux GLES 3.0 Dual-Kawase `BackdropBlur` program and ping-pong offscreen FBO targets are allocated for `(width, height)`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&mut Option<LinuxEglBlurPipeline>` - Surface-owned blur pipeline slot.
/// - `u32` - Active viewport physical width in pixels.
/// - `u32` - Active viewport physical height in pixels.
///
/// # Returns
///
/// - `bool` - `true` when the blur pipeline and all three offscreen FBO targets are ready.
unsafe fn linux_gles_ensure_blur_pipeline(
    syms: &LinuxEglGlesSyms,
    slot: &mut Option<LinuxEglBlurPipeline>,
    width: u32,
    height: u32,
) -> bool {
    if syms.get_gl_gen_framebuffers() == 0
        || syms.get_gl_bind_framebuffer() == 0
        || syms.get_gl_framebuffer_texture_2d() == 0
        || syms.get_gl_uniform1f() == 0
        || syms.get_gl_uniform4f() == 0
        || syms.get_gl_draw_arrays() == 0
    {
        return false;
    }
    let req_w: u32 = width.max(1);
    let req_h: u32 = height.max(1);
    // SAFETY: Allocates and resizes GLES 3.0 offscreen FBOs and shaders on the bound EGL context.
    unsafe {
        if slot.is_none() {
            let Some(program) = linux_gles_link_program(
                syms,
                GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER,
                GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER,
            ) else {
                return false;
            };
            let use_prog: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_use_program() as *const c_void);
            let get_uni: unsafe extern "C" fn(u32, *const c_char) -> i32 =
                transmute(syms.get_gl_get_uniform_location() as *const c_void);
            let uni1i: unsafe extern "C" fn(i32, i32) =
                transmute(syms.get_gl_uniform1i() as *const c_void);
            let gen_fbos: unsafe extern "C" fn(i32, *mut u32) =
                transmute(syms.get_gl_gen_framebuffers() as *const c_void);
            use_prog(program);
            let tex_loc: i32 =
                get_uni(program, GPU_BLUR_UNIFORM_TEX_CSTR.as_ptr().cast::<c_char>());
            if tex_loc >= 0 {
                uni1i(tex_loc, 0);
            }
            let texel_loc: i32 = get_uni(
                program,
                GPU_BLUR_UNIFORM_TEXEL_CSTR.as_ptr().cast::<c_char>(),
            );
            let offset_loc: i32 = get_uni(
                program,
                GPU_BLUR_UNIFORM_OFFSET_CSTR.as_ptr().cast::<c_char>(),
            );
            let mode_loc: i32 = get_uni(
                program,
                GPU_BLUR_UNIFORM_MODE_CSTR.as_ptr().cast::<c_char>(),
            );
            let clip_uv_loc: i32 = get_uni(
                program,
                GPU_BLUR_UNIFORM_CLIP_UV_CSTR.as_ptr().cast::<c_char>(),
            );
            let mut fbos: [u32; 3] = [0; 3];
            gen_fbos(3, fbos.as_mut_ptr());
            *slot = Some(LinuxEglBlurPipeline {
                program,
                texel_loc,
                offset_loc,
                mode_loc,
                clip_uv_loc,
                scene_fbo: fbos[0],
                scene_tex: 0,
                half_fbo: fbos[1],
                half_tex: 0,
                full_fbo: fbos[2],
                full_tex: 0,
                width: 0,
                height: 0,
            });
        }
        let Some(blur) = slot.as_mut() else {
            return false;
        };
        if blur.get_width() != req_w || blur.get_height() != req_h {
            let del_tex: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_textures() as *const c_void);
            let bind_fbo: unsafe extern "C" fn(u32, u32) =
                transmute(syms.get_gl_bind_framebuffer() as *const c_void);
            let fbo_tex2d: unsafe extern "C" fn(u32, u32, u32, u32, i32) =
                transmute(syms.get_gl_framebuffer_texture_2d() as *const c_void);
            let old_texs: [u32; 3] = [
                blur.get_scene_tex(),
                blur.get_half_tex(),
                blur.get_full_tex(),
            ];
            for old_id in old_texs {
                if old_id != 0 {
                    del_tex(1, &old_id);
                }
            }
            let half_w: u32 = (req_w / 2).max(1);
            let half_h: u32 = (req_h / 2).max(1);
            let scene_tex: u32 = linux_gles_create_empty_rgba8_texture(syms, req_w, req_h);
            let half_tex: u32 = linux_gles_create_empty_rgba8_texture(syms, half_w, half_h);
            let full_tex: u32 = linux_gles_create_empty_rgba8_texture(syms, req_w, req_h);
            bind_fbo(LINUX_GL_FRAMEBUFFER, blur.get_scene_fbo());
            fbo_tex2d(
                LINUX_GL_FRAMEBUFFER,
                LINUX_GL_COLOR_ATTACHMENT0,
                LINUX_GL_TEXTURE_2D,
                scene_tex,
                0,
            );
            bind_fbo(LINUX_GL_FRAMEBUFFER, blur.get_half_fbo());
            fbo_tex2d(
                LINUX_GL_FRAMEBUFFER,
                LINUX_GL_COLOR_ATTACHMENT0,
                LINUX_GL_TEXTURE_2D,
                half_tex,
                0,
            );
            bind_fbo(LINUX_GL_FRAMEBUFFER, blur.get_full_fbo());
            fbo_tex2d(
                LINUX_GL_FRAMEBUFFER,
                LINUX_GL_COLOR_ATTACHMENT0,
                LINUX_GL_TEXTURE_2D,
                full_tex,
                0,
            );
            bind_fbo(LINUX_GL_FRAMEBUFFER, 0);
            blur.set_scene_tex(scene_tex);
            blur.set_half_tex(half_tex);
            blur.set_full_tex(full_tex);
            blur.set_width(req_w);
            blur.set_height(req_h);
        }
        blur.get_scene_tex() != 0 && blur.get_half_tex() != 0 && blur.get_full_tex() != 0
    }
}

/// Runs the in-order Dual-Kawase downsample + upsample blur passes from `blur.scene_tex` into `blur.full_tex` clamped to `blur_prim.clip_rect`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&LinuxEglBlurPipeline` - Active offscreen blur pipeline.
/// - `&GpuPrimitiveInstance` - Target `BackdropBlur` primitive supplying physical radius and clip bounds.
/// - `u32` - Bound UI vertex array object handle kept active for fullscreen triangle draws.
/// - `u32` - Active viewport physical width in pixels.
/// - `u32` - Active viewport physical height in pixels.
unsafe fn linux_gles_run_blur_pass(
    syms: &LinuxEglGlesSyms,
    blur: &LinuxEglBlurPipeline,
    blur_prim: &GpuPrimitiveInstance,
    ui_vao: u32,
    vw: u32,
    vh: u32,
) {
    let half_w: u32 = (vw / 2).max(1);
    let half_h: u32 = (vh / 2).max(1);
    let blur_offset: f32 = blur_prim.backdrop_blur_offset();
    let clip_uv: [f32; 4] =
        blur_prim.backdrop_blur_clip_uv((vw as f32, vh as f32), [0.0, 0.0], true);
    // SAFETY: Executes validated GLES 3.0 Dual-Kawase fullscreen passes on owned FBOs.
    unsafe {
        let gl_disable: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable() as *const c_void);
        let bind_fbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_framebuffer() as *const c_void);
        let gl_viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            transmute(syms.get_gl_viewport() as *const c_void);
        let use_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let active_tex: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_active_texture() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let uni2f: unsafe extern "C" fn(i32, f32, f32) =
            transmute(syms.get_gl_uniform2f() as *const c_void);
        let uni1f: unsafe extern "C" fn(i32, f32) =
            transmute(syms.get_gl_uniform1f() as *const c_void);
        let uni1i: unsafe extern "C" fn(i32, i32) =
            transmute(syms.get_gl_uniform1i() as *const c_void);
        let uni4f: unsafe extern "C" fn(i32, f32, f32, f32, f32) =
            transmute(syms.get_gl_uniform4f() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let draw_arrays: unsafe extern "C" fn(u32, i32, i32) =
            transmute(syms.get_gl_draw_arrays() as *const c_void);
        gl_disable(LINUX_GL_SCISSOR_TEST);
        gl_disable(LINUX_GL_BLEND);
        use_prog(blur.get_program());
        bind_vao(ui_vao);
        active_tex(LINUX_GL_TEXTURE0);
        if blur.get_offset_loc() >= 0 {
            uni1f(blur.get_offset_loc(), blur_offset);
        }
        if blur.get_clip_uv_loc() >= 0 {
            uni4f(
                blur.get_clip_uv_loc(),
                clip_uv[0],
                clip_uv[1],
                clip_uv[2],
                clip_uv[3],
            );
        }
        bind_fbo(LINUX_GL_FRAMEBUFFER, blur.get_half_fbo());
        gl_viewport(0, 0, half_w as i32, half_h as i32);
        bind_tex(LINUX_GL_TEXTURE_2D, blur.get_scene_tex());
        if blur.get_texel_loc() >= 0 {
            uni2f(
                blur.get_texel_loc(),
                1.0 / (vw.max(1) as f32),
                1.0 / (vh.max(1) as f32),
            );
        }
        if blur.get_mode_loc() >= 0 {
            uni1i(blur.get_mode_loc(), GPU_BLUR_PASS_MODE_DOWN as i32);
        }
        draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
        bind_fbo(LINUX_GL_FRAMEBUFFER, blur.get_full_fbo());
        gl_viewport(0, 0, vw as i32, vh as i32);
        bind_tex(LINUX_GL_TEXTURE_2D, blur.get_half_tex());
        if blur.get_texel_loc() >= 0 {
            uni2f(
                blur.get_texel_loc(),
                1.0 / (half_w as f32),
                1.0 / (half_h as f32),
            );
        }
        if blur.get_mode_loc() >= 0 {
            uni1i(blur.get_mode_loc(), GPU_BLUR_PASS_MODE_UP as i32);
        }
        draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
    }
}

/// Copies the composited offscreen `blur.scene_tex` color target onto the default swapchain framebuffer `0` without blending.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&LinuxEglBlurPipeline` - Active offscreen blur pipeline owning `scene_tex`.
/// - `u32` - Bound UI vertex array object handle kept active for fullscreen triangle draws.
/// - `u32` - Active viewport physical width in pixels.
/// - `u32` - Active viewport physical height in pixels.
unsafe fn linux_gles_copy_blur_scene_to_default(
    syms: &LinuxEglGlesSyms,
    blur: &LinuxEglBlurPipeline,
    ui_vao: u32,
    vw: u32,
    vh: u32,
) {
    // SAFETY: Executes opaque 1:1 fullscreen texture blit into default framebuffer `0`.
    unsafe {
        let gl_disable: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable() as *const c_void);
        let bind_fbo: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_framebuffer() as *const c_void);
        let gl_viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            transmute(syms.get_gl_viewport() as *const c_void);
        let use_prog: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_use_program() as *const c_void);
        let active_tex: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_active_texture() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let uni1i: unsafe extern "C" fn(i32, i32) =
            transmute(syms.get_gl_uniform1i() as *const c_void);
        let bind_vao: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_bind_vertex_array() as *const c_void);
        let draw_arrays: unsafe extern "C" fn(u32, i32, i32) =
            transmute(syms.get_gl_draw_arrays() as *const c_void);
        bind_fbo(LINUX_GL_FRAMEBUFFER, 0);
        gl_disable(LINUX_GL_SCISSOR_TEST);
        gl_disable(LINUX_GL_BLEND);
        gl_viewport(0, 0, vw as i32, vh as i32);
        use_prog(blur.get_program());
        bind_vao(ui_vao);
        active_tex(LINUX_GL_TEXTURE0);
        bind_tex(LINUX_GL_TEXTURE_2D, blur.get_scene_tex());
        if blur.get_mode_loc() >= 0 {
            uni1i(blur.get_mode_loc(), GPU_BLUR_PASS_MODE_COPY as i32);
        }
        draw_arrays(LINUX_GL_TRIANGLES, 0, 3);
    }
}

/// Releases all GLES 3.0 textures, framebuffers, and program owned by `blur`.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `&LinuxEglBlurPipeline` - Blur pipeline to release on the current EGL context.
unsafe fn linux_gles_destroy_blur_pipeline(syms: &LinuxEglGlesSyms, blur: &LinuxEglBlurPipeline) {
    // SAFETY: Releases owned GLES 3.0 objects through validated function pointers on the bound context.
    unsafe {
        if syms.get_gl_delete_textures() != 0 {
            let del_tex: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_textures() as *const c_void);
            let texs: [u32; 3] = [
                blur.get_scene_tex(),
                blur.get_half_tex(),
                blur.get_full_tex(),
            ];
            del_tex(3, texs.as_ptr());
        }
        if syms.get_gl_delete_framebuffers() != 0 {
            let del_fbo: unsafe extern "C" fn(i32, *const u32) =
                transmute(syms.get_gl_delete_framebuffers() as *const c_void);
            let fbos: [u32; 3] = [
                blur.get_scene_fbo(),
                blur.get_half_fbo(),
                blur.get_full_fbo(),
            ];
            del_fbo(3, fbos.as_ptr());
        }
        if syms.get_gl_delete_program() != 0 && blur.get_program() != 0 {
            let del_prog: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_delete_program() as *const c_void);
            del_prog(blur.get_program());
        }
    }
}

/// Uploads dirty atlas sub-rectangles via `glTexSubImage2D` with `GL_UNPACK_ROW_LENGTH`/`SKIP_*` state.
///
/// # Arguments
///
/// - `&LinuxEglGlesSyms` - Resolved EGL/GLES3 symbol table.
/// - `u32` - GL pixel format (`LINUX_GL_RED` or `LINUX_GL_RGBA`).
/// - `i32` - Unpack alignment in bytes (`1` or `4`).
/// - `u32` - Backing atlas width in texels.
/// - `u32` - Backing atlas height in texels.
/// - `&[u8]` - Tightly packed backing atlas pixel bytes.
/// - `&[PixelDirtyRect]` - Dirty sub-rectangles to upload (full texture when empty).
unsafe fn linux_gles_upload_atlas_dirty_rects(
    syms: &LinuxEglGlesSyms,
    pixel_fmt: u32,
    alignment: i32,
    atlas_w: u32,
    atlas_h: u32,
    pixels: &[u8],
    dirty_rects: &[PixelDirtyRect],
) {
    // SAFETY: Uploads bounded sub-rectangles from `pixels` to the currently bound 2D texture.
    unsafe {
        let pixel_store: unsafe extern "C" fn(u32, i32) =
            transmute(syms.get_gl_pixel_storei() as *const c_void);
        let tex_sub: unsafe extern "C" fn(u32, i32, i32, i32, i32, i32, u32, u32, *const c_void) =
            transmute(syms.get_gl_tex_sub_image_2d() as *const c_void);
        pixel_store(LINUX_GL_UNPACK_ALIGNMENT, alignment);
        if dirty_rects.is_empty() {
            pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
            pixel_store(LINUX_GL_UNPACK_SKIP_ROWS, 0);
            pixel_store(LINUX_GL_UNPACK_SKIP_PIXELS, 0);
            tex_sub(
                LINUX_GL_TEXTURE_2D,
                0,
                0,
                0,
                atlas_w as i32,
                atlas_h as i32,
                pixel_fmt,
                LINUX_GL_UNSIGNED_BYTE,
                pixels.as_ptr().cast::<c_void>(),
            );
            return;
        }
        pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, atlas_w as i32);
        for rect in dirty_rects.iter() {
            let rx: u32 = rect.get_x().min(atlas_w);
            let ry: u32 = rect.get_y().min(atlas_h);
            let rw: u32 = rect.get_width().min(atlas_w.saturating_sub(rx));
            let rh: u32 = rect.get_height().min(atlas_h.saturating_sub(ry));
            if rw == 0 || rh == 0 {
                continue;
            }
            pixel_store(LINUX_GL_UNPACK_SKIP_PIXELS, rx as i32);
            pixel_store(LINUX_GL_UNPACK_SKIP_ROWS, ry as i32);
            tex_sub(
                LINUX_GL_TEXTURE_2D,
                0,
                rx as i32,
                ry as i32,
                rw as i32,
                rh as i32,
                pixel_fmt,
                LINUX_GL_UNSIGNED_BYTE,
                pixels.as_ptr().cast::<c_void>(),
            );
        }
        pixel_store(LINUX_GL_UNPACK_ROW_LENGTH, 0);
        pixel_store(LINUX_GL_UNPACK_SKIP_ROWS, 0);
        pixel_store(LINUX_GL_UNPACK_SKIP_PIXELS, 0);
    }
}

/// Renders a complete `GpuFrameSubmission` directly via Linux EGL/GLES3, executing `DirectGpuScenePass` (`OceanFluid` + `World3d`) and dirty-subrect atlas uploads with zero CPU mirror.
///
/// # Arguments
///
/// - `&mut LinuxEglGlesSurface` - Live EGL/GLES3 presentation surface.
/// - `usize` - Wayland `wl_surface*` proxy (`0` on X11).
/// - `&GpuFrameSubmission` - Direct-GPU UI batches, optional `DirectGpuScenePass`, and incremental atlas updates.
///
/// # Returns
///
/// - `Result<(usize, usize), PlatformError>` - `(draw_calls, uploaded_instances)` on success, or `Err` to trigger fallback.
pub(crate) fn linux_egl_present_submission(
    surface: &mut LinuxEglGlesSurface,
    wl_surface: usize,
    submission: &GpuFrameSubmission,
) -> Result<(usize, usize), PlatformError> {
    let syms: &LinuxEglGlesSyms = linux_egl_gles_syms();
    if !syms.get_ready()
        || surface.get_egl_display() == 0
        || surface.get_egl_surface() == 0
        || surface.get_egl_context() == 0
    {
        return Err(PlatformError::SurfaceError(
            ERR_LINUX_EGL_UNAVAILABLE.to_string(),
        ));
    }
    // SAFETY: Dynamically invokes bound EGL + GLES 3.0 functions on the active surface context.
    unsafe {
        let (vw, vh): (u32, u32) = linux_egl_sync_surface_size(
            syms,
            surface,
            submission.get_width(),
            submission.get_height(),
        );
        let egl_make_current: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> u32 = transmute(syms.get_egl_make_current() as *const c_void);
        if egl_make_current(
            surface.get_egl_display() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
            surface.get_egl_context() as *mut c_void,
        ) == 0
        {
            return Err(linux_egl_failure_error(syms));
        }
        let active_tex: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_active_texture() as *const c_void);
        let bind_tex: unsafe extern "C" fn(u32, u32) =
            transmute(syms.get_gl_bind_texture() as *const c_void);
        let del_tex: unsafe extern "C" fn(i32, *const u32) =
            transmute(syms.get_gl_delete_textures() as *const c_void);
        if let Some(glyph_atlas) = submission.glyph_atlas_r8_ref() {
            let gw: u32 = glyph_atlas.get_width();
            let gh: u32 = glyph_atlas.get_height();
            let grev: u64 = glyph_atlas.get_revision();
            let dirty_rects: &[PixelDirtyRect] = submission.get_glyph_dirty_rects().as_slice();
            let pixels: &[u8] = &glyph_atlas.get_pixels()[..];
            if should_upload_atlas(
                surface.get_glyph_r8_rev(),
                surface.get_glyph_r8_w(),
                surface.get_glyph_r8_h(),
                grev,
                gw,
                gh,
                dirty_rects,
            ) && pixels.len() >= (gw as usize).saturating_mul(gh as usize)
            {
                active_tex(LINUX_GL_TEXTURE0);
                if gw == surface.get_glyph_r8_w() && gh == surface.get_glyph_r8_h() {
                    bind_tex(LINUX_GL_TEXTURE_2D, surface.get_glyph_r8_tex());
                    linux_gles_upload_atlas_dirty_rects(
                        syms,
                        LINUX_GL_RED,
                        1,
                        gw,
                        gh,
                        pixels,
                        dirty_rects,
                    );
                    surface.set_glyph_r8_rev(grev);
                } else {
                    let old_tex: u32 = surface.get_glyph_r8_tex();
                    if old_tex != 0 {
                        del_tex(1, &old_tex);
                    }
                    let new_tex: u32 = linux_gles_create_texture(
                        syms,
                        LINUX_GL_R8,
                        LINUX_GL_RED,
                        gw,
                        gh,
                        pixels,
                        1,
                    );
                    surface.set_glyph_r8_tex(new_tex);
                    if new_tex != 0 {
                        surface.set_glyph_r8_w(gw);
                        surface.set_glyph_r8_h(gh);
                        surface.set_glyph_r8_rev(grev);
                    } else {
                        surface.set_glyph_r8_w(0);
                        surface.set_glyph_r8_h(0);
                        surface.set_glyph_r8_rev(0);
                    }
                }
            }
        }
        if let Some(img_atlas) = submission.image_atlas_rgba8_ref() {
            let iw: u32 = img_atlas.get_width();
            let ih: u32 = img_atlas.get_height();
            let irev: u64 = img_atlas.get_revision();
            let dirty_rects: &[PixelDirtyRect] = submission.get_image_dirty_rects().as_slice();
            let pixels: &[u8] = &img_atlas.get_pixels()[..];
            if should_upload_atlas(
                surface.get_image_rev(),
                surface.get_image_w(),
                surface.get_image_h(),
                irev,
                iw,
                ih,
                dirty_rects,
            ) && pixels.len() >= (iw as usize).saturating_mul(ih as usize).saturating_mul(4)
            {
                active_tex(LINUX_GL_TEXTURE2);
                if iw == surface.get_image_w() && ih == surface.get_image_h() {
                    bind_tex(LINUX_GL_TEXTURE_2D, surface.get_image_tex());
                    linux_gles_upload_atlas_dirty_rects(
                        syms,
                        LINUX_GL_RGBA,
                        4,
                        iw,
                        ih,
                        pixels,
                        dirty_rects,
                    );
                    surface.set_image_rev(irev);
                } else {
                    let old_tex: u32 = surface.get_image_tex();
                    if old_tex != 0 {
                        del_tex(1, &old_tex);
                    }
                    let new_tex: u32 = linux_gles_create_texture(
                        syms,
                        LINUX_GL_RGBA8,
                        LINUX_GL_RGBA,
                        iw,
                        ih,
                        pixels,
                        4,
                    );
                    surface.set_image_tex(new_tex);
                    if new_tex != 0 {
                        surface.set_image_w(iw);
                        surface.set_image_h(ih);
                        surface.set_image_rev(irev);
                    } else {
                        surface.set_image_w(0);
                        surface.set_image_h(0);
                        surface.set_image_rev(0);
                    }
                }
            }
        }
        let active_external_tex: u32 = if let Some(pass) = submission.gpu_scene_pass_ref() {
            linux_gles_execute_scene_pass(syms, surface, pass)
        } else {
            surface.get_external_tex()
        };
        let gl_viewport: unsafe extern "C" fn(i32, i32, i32, i32) =
            transmute(syms.get_gl_viewport() as *const c_void);
        let gl_disable: unsafe extern "C" fn(u32) =
            transmute(syms.get_gl_disable() as *const c_void);
        let gl_enable: unsafe extern "C" fn(u32) = transmute(syms.get_gl_enable() as *const c_void);
        let gl_clear_color: unsafe extern "C" fn(f32, f32, f32, f32) =
            transmute(syms.get_gl_clear_color() as *const c_void);
        let gl_clear: unsafe extern "C" fn(u32) = transmute(syms.get_gl_clear() as *const c_void);
        let (total_prims, total_ranges, frame_has_blur): (usize, usize, bool) = {
            let LinuxEglGlesSurface {
                scratch_prims,
                scratch_ranges,
                ..
            } = surface;
            let has_any_blur: bool = flatten_gpu_batches_into(
                submission.get_batches().as_slice(),
                scratch_prims,
                scratch_ranges,
            );
            (scratch_prims.len(), scratch_ranges.len(), has_any_blur)
        };
        let use_blur_fbo: bool = if frame_has_blur {
            let LinuxEglGlesSurface { blur, .. } = surface;
            linux_gles_ensure_blur_pipeline(syms, blur, vw, vh)
        } else {
            false
        };
        let target_fbo: u32 = if use_blur_fbo {
            let LinuxEglGlesSurface { blur, .. } = surface;
            blur.as_ref().map_or(0, LinuxEglBlurPipeline::get_scene_fbo)
        } else {
            0
        };
        if syms.get_gl_bind_framebuffer() != 0 {
            let bind_fbo: unsafe extern "C" fn(u32, u32) =
                transmute(syms.get_gl_bind_framebuffer() as *const c_void);
            bind_fbo(LINUX_GL_FRAMEBUFFER, target_fbo);
        }
        gl_viewport(0, 0, vw as i32, vh as i32);
        gl_disable(LINUX_GL_SCISSOR_TEST);
        gl_disable(LINUX_GL_DEPTH_TEST);
        let clear: [f32; 4] = submission.get_clear_color().to_f32_array();
        gl_clear_color(clear[0], clear[1], clear[2], clear[3]);
        gl_clear(LINUX_GL_COLOR_BUFFER_BIT);
        let byte_len: usize = total_prims.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
        if byte_len > 0 {
            let bind_buf: unsafe extern "C" fn(u32, u32) =
                transmute(syms.get_gl_bind_buffer() as *const c_void);
            let buf_data: unsafe extern "C" fn(u32, isize, *const c_void, u32) =
                transmute(syms.get_gl_buffer_data() as *const c_void);
            let buf_sub: unsafe extern "C" fn(u32, isize, isize, *const c_void) =
                transmute(syms.get_gl_buffer_sub_data() as *const c_void);
            bind_buf(LINUX_GL_ARRAY_BUFFER, surface.get_instance_vbo());
            if byte_len > surface.get_instance_vbo_cap() {
                let alloc: usize = byte_len.max(4096).next_power_of_two();
                buf_data(
                    LINUX_GL_ARRAY_BUFFER,
                    alloc as isize,
                    null(),
                    LINUX_GL_STREAM_DRAW,
                );
                surface.set_instance_vbo_cap(alloc);
            }
            let prims_ptr: *const c_void = {
                let LinuxEglGlesSurface { scratch_prims, .. } = surface;
                scratch_prims.as_ptr().cast::<c_void>()
            };
            buf_sub(LINUX_GL_ARRAY_BUFFER, 0, byte_len as isize, prims_ptr);
            let blend_sep: unsafe extern "C" fn(u32, u32, u32, u32) =
                transmute(syms.get_gl_blend_func_separate() as *const c_void);
            let use_program: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_use_program() as *const c_void);
            let uniform2f: unsafe extern "C" fn(i32, f32, f32) =
                transmute(syms.get_gl_uniform2f() as *const c_void);
            let bind_vao: unsafe extern "C" fn(u32) =
                transmute(syms.get_gl_bind_vertex_array() as *const c_void);
            let gl_scissor: unsafe extern "C" fn(i32, i32, i32, i32) =
                transmute(syms.get_gl_scissor() as *const c_void);
            let draw_instanced: unsafe extern "C" fn(u32, i32, i32, i32) =
                transmute(syms.get_gl_draw_arrays_instanced() as *const c_void);
            let ui_prog: u32 = surface.get_program();
            let ui_vao: u32 = surface.get_vao();
            let viewport_loc: i32 = surface.get_viewport_loc();
            let scroll_loc: i32 = surface.get_scroll_loc();
            let inst_vbo: u32 = surface.get_instance_vbo();
            let glyph_r8_tex: u32 = surface.get_glyph_r8_tex();
            gl_enable(LINUX_GL_BLEND);
            blend_sep(
                LINUX_GL_SRC_ALPHA,
                LINUX_GL_ONE_MINUS_SRC_ALPHA,
                LINUX_GL_ONE,
                LINUX_GL_ONE_MINUS_SRC_ALPHA,
            );
            gl_enable(LINUX_GL_SCISSOR_TEST);
            use_program(ui_prog);
            if viewport_loc >= 0 {
                uniform2f(viewport_loc, vw as f32, vh as f32);
            }
            active_tex(LINUX_GL_TEXTURE0);
            bind_tex(LINUX_GL_TEXTURE_2D, glyph_r8_tex);
            active_tex(LINUX_GL_TEXTURE1);
            bind_tex(LINUX_GL_TEXTURE_2D, surface.get_glyph_rgba8_tex());
            active_tex(LINUX_GL_TEXTURE2);
            bind_tex(LINUX_GL_TEXTURE_2D, surface.get_image_tex());
            active_tex(LINUX_GL_TEXTURE3);
            bind_tex(LINUX_GL_TEXTURE_2D, active_external_tex);
            bind_vao(ui_vao);
            let LinuxEglGlesSurface {
                blur,
                scratch_prims,
                scratch_ranges,
                ..
            } = surface;
            for &(base_inst_u32, count_u32, scissor, scroll, has_blur) in scratch_ranges.iter() {
                let base_inst: usize = base_inst_u32 as usize;
                let count: usize = count_u32 as usize;
                if count == 0 || base_inst >= total_prims {
                    continue;
                }
                if scissor.get_width() <= 0.0 || scissor.get_height() <= 0.0 {
                    continue;
                }
                let sx0: u32 = scissor.get_x().max(0.0).floor() as u32;
                let sy0: u32 = scissor.get_y().max(0.0).floor() as u32;
                let sx1: u32 = scissor.right().max(0.0).ceil() as u32;
                let sy1: u32 = scissor.bottom().max(0.0).ceil() as u32;
                if sx1 <= sx0 || sy1 <= sy0 {
                    continue;
                }
                let draw_count: usize = count.min(total_prims - base_inst);
                let did_blur: bool = if has_blur
                    && use_blur_fbo
                    && let Some(blur_pipe) = blur.as_ref()
                    && let Some(blur_prim) = scratch_prims
                        [base_inst..base_inst.saturating_add(draw_count)]
                        .iter()
                        .find(|prim_item: &&GpuPrimitiveInstance| {
                            prim_item.prim_kind() == PrimKind::BackdropBlur
                        }) {
                    linux_gles_run_blur_pass(syms, blur_pipe, blur_prim, ui_vao, vw, vh);
                    let bind_fbo: unsafe extern "C" fn(u32, u32) =
                        transmute(syms.get_gl_bind_framebuffer() as *const c_void);
                    bind_fbo(LINUX_GL_FRAMEBUFFER, blur_pipe.get_scene_fbo());
                    gl_viewport(0, 0, vw as i32, vh as i32);
                    gl_enable(LINUX_GL_BLEND);
                    gl_enable(LINUX_GL_SCISSOR_TEST);
                    active_tex(LINUX_GL_TEXTURE0);
                    bind_tex(LINUX_GL_TEXTURE_2D, glyph_r8_tex);
                    active_tex(LINUX_GL_TEXTURE3);
                    bind_tex(LINUX_GL_TEXTURE_2D, blur_pipe.get_full_tex());
                    use_program(ui_prog);
                    if viewport_loc >= 0 {
                        uniform2f(viewport_loc, vw as f32, vh as f32);
                    }
                    bind_vao(ui_vao);
                    true
                } else {
                    false
                };
                let sc: [i32; 4] = gles3_scissor_from_top_down(vh, sx0, sy0, sx1 - sx0, sy1 - sy0);
                if sc[2] <= 0 || sc[3] <= 0 {
                    if did_blur {
                        active_tex(LINUX_GL_TEXTURE3);
                        bind_tex(LINUX_GL_TEXTURE_2D, active_external_tex);
                    }
                    continue;
                }
                gl_scissor(sc[0], sc[1], sc[2], sc[3]);
                if scroll_loc >= 0 {
                    uniform2f(scroll_loc, scroll[0], scroll[1]);
                }
                let base_bytes: usize = base_inst.saturating_mul(GPU_PRIMITIVE_INSTANCE_BYTES);
                linux_gles_bind_instance_attribs(syms, inst_vbo, base_bytes);
                draw_instanced(LINUX_GL_TRIANGLES, 0, 6, draw_count as i32);
                if did_blur {
                    active_tex(LINUX_GL_TEXTURE3);
                    bind_tex(LINUX_GL_TEXTURE_2D, active_external_tex);
                }
            }
            gl_disable(LINUX_GL_SCISSOR_TEST);
        }
        if use_blur_fbo {
            let ui_vao: u32 = surface.get_vao();
            let LinuxEglGlesSurface { blur, .. } = surface;
            if let Some(blur_pipe) = blur.as_ref() {
                linux_gles_copy_blur_scene_to_default(syms, blur_pipe, ui_vao, vw, vh);
            }
        }
        if surface.get_is_wayland() && surface.get_vsync_enabled() && wl_surface != 0 {
            let LinuxEglGlesSurface { vsync_pending, .. } = surface;
            let _: bool = linux_wl_arm_frame_callback(wl_surface, vsync_pending.as_ref());
        }
        let swap_buffers: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32 =
            transmute(syms.get_egl_swap_buffers() as *const c_void);
        if swap_buffers(
            surface.get_egl_display() as *mut c_void,
            surface.get_egl_surface() as *mut c_void,
        ) == 0
        {
            return Err(linux_egl_failure_error(syms));
        }
        Ok((total_ranges.max(1), total_prims))
    }
}

/// Updates `eglSwapInterval` on an existing `LinuxEglGlesSurface` (`0` = uncapped non-blocking, `1` = VSync).
///
/// # Arguments
///
/// - `&LinuxEglGlesSurface` - Active EGL/GLES3 surface.
/// - `i32` - EGL swap interval (`0` for uncapped, `1` for VSync).
pub(crate) fn linux_egl_set_swap_interval(surface: &LinuxEglGlesSurface, interval: i32) {
    let syms: &LinuxEglGlesSyms = linux_egl_gles_syms();
    let dpy: *mut c_void = surface.get_egl_display() as *mut c_void;
    let ctx: *mut c_void = surface.get_egl_context() as *mut c_void;
    let surf: *mut c_void = surface.get_egl_surface() as *mut c_void;
    if dpy.is_null()
        || ctx.is_null()
        || surf.is_null()
        || syms.get_egl_make_current() == 0
        || syms.get_egl_swap_interval() == 0
    {
        return;
    }
    // SAFETY: Invokes validated dynamically loaded `eglMakeCurrent` and `eglSwapInterval` symbols.
    unsafe {
        let make_current: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut c_void,
        ) -> u32 = transmute(syms.get_egl_make_current() as *const c_void);
        if make_current(dpy, surf, surf, ctx) != 0 {
            let swap_interval: unsafe extern "C" fn(*mut c_void, i32) -> u32 =
                transmute(syms.get_egl_swap_interval() as *const c_void);
            let _: u32 = swap_interval(dpy, interval);
        }
    }
}

/// Releases all GLES3 textures/buffers/program, EGL surface/context/display, and `wl_egl_window` owned by `surface`.
///
/// # Arguments
///
/// - `&mut LinuxEglGlesSurface` - Surface being destroyed.
pub(crate) fn linux_egl_destroy_surface(surface: &mut LinuxEglGlesSurface) {
    let syms: &LinuxEglGlesSyms = linux_egl_gles_syms();
    let dpy: *mut c_void = surface.get_egl_display() as *mut c_void;
    let ctx: *mut c_void = surface.get_egl_context() as *mut c_void;
    let surf: *mut c_void = surface.get_egl_surface() as *mut c_void;
    // SAFETY: Releases owned GL and EGL handles through validated dynamically loaded function pointers.
    unsafe {
        if !dpy.is_null() && !ctx.is_null() && !surf.is_null() && syms.get_egl_make_current() != 0 {
            let make_current: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
            ) -> u32 = transmute(syms.get_egl_make_current() as *const c_void);
            if make_current(dpy, surf, surf, ctx) != 0 {
                let taken_scene: Option<LinuxEglScenePipeline> = {
                    let LinuxEglGlesSurface { scene, .. } = surface;
                    scene.take()
                };
                if let Some(scene_pipe) = taken_scene.as_ref() {
                    linux_gles_destroy_scene_pipeline(syms, scene_pipe);
                }
                let taken_blur: Option<LinuxEglBlurPipeline> = {
                    let LinuxEglGlesSurface { blur, .. } = surface;
                    blur.take()
                };
                if let Some(blur_pipe) = taken_blur.as_ref() {
                    linux_gles_destroy_blur_pipeline(syms, blur_pipe);
                }
                if syms.get_gl_delete_textures() != 0 {
                    let del_tex: unsafe extern "C" fn(i32, *const u32) =
                        transmute(syms.get_gl_delete_textures() as *const c_void);
                    let texs: [u32; 4] = [
                        surface.get_glyph_r8_tex(),
                        surface.get_glyph_rgba8_tex(),
                        surface.get_image_tex(),
                        surface.get_external_tex(),
                    ];
                    del_tex(4, texs.as_ptr());
                }
                if syms.get_gl_delete_buffers() != 0 {
                    let del_buf: unsafe extern "C" fn(i32, *const u32) =
                        transmute(syms.get_gl_delete_buffers() as *const c_void);
                    let bufs: [u32; 2] = [surface.get_quad_vbo(), surface.get_instance_vbo()];
                    del_buf(2, bufs.as_ptr());
                }
                if syms.get_gl_delete_vertex_arrays() != 0 && surface.get_vao() != 0 {
                    let del_vao: unsafe extern "C" fn(i32, *const u32) =
                        transmute(syms.get_gl_delete_vertex_arrays() as *const c_void);
                    let vao: u32 = surface.get_vao();
                    del_vao(1, &vao);
                }
                if syms.get_gl_delete_program() != 0 && surface.get_program() != 0 {
                    let del_prog: unsafe extern "C" fn(u32) =
                        transmute(syms.get_gl_delete_program() as *const c_void);
                    del_prog(surface.get_program());
                }
            }
            let _: u32 = make_current(dpy, null_mut(), null_mut(), null_mut());
        }
        if !dpy.is_null() && !surf.is_null() && syms.get_egl_destroy_surface() != 0 {
            let del_surf: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32 =
                transmute(syms.get_egl_destroy_surface() as *const c_void);
            let _: u32 = del_surf(dpy, surf);
        }
        if !dpy.is_null() && !ctx.is_null() && syms.get_egl_destroy_context() != 0 {
            let del_ctx: unsafe extern "C" fn(*mut c_void, *mut c_void) -> u32 =
                transmute(syms.get_egl_destroy_context() as *const c_void);
            let _: u32 = del_ctx(dpy, ctx);
        }
        if surface.get_wl_egl_window() != 0 && syms.get_wl_egl_window_destroy() != 0 {
            let del_wl_egl: unsafe extern "C" fn(*mut c_void) =
                transmute(syms.get_wl_egl_window_destroy() as *const c_void);
            del_wl_egl(surface.get_wl_egl_window() as *mut c_void);
        }
        if !dpy.is_null() && syms.get_egl_terminate() != 0 {
            let term: unsafe extern "C" fn(*mut c_void) -> u32 =
                transmute(syms.get_egl_terminate() as *const c_void);
            let _: u32 = term(dpy);
        }
    }
}

/// Allocates an anonymous shared-memory file descriptor (`memfd_create` with `/dev/shm` fallback) and `mmap`s `size` bytes.
///
/// # Arguments
///
/// - `usize` - Requested mapping size in bytes (`1..=i32::MAX`).
///
/// # Returns
///
/// - `Result<(i32, usize, usize), PlatformError>` - `(fd, mapped_ptr, mapped_len)` on success.
pub(crate) fn linux_alloc_shm_file(size: usize) -> Result<(i32, usize, usize), PlatformError> {
    if size == 0 || size > (i32::MAX as usize) {
        return Err(PlatformError::SurfaceError(
            ERR_LINUX_WL_SHM_ALLOC.to_string(),
        ));
    }
    // SAFETY: Uses standard Linux `memfd_create` / `/dev/shm` + `ftruncate` + `mmap` with validated sizes.
    unsafe {
        let mut fd: i32 = -1;
        let memfd_sym: *mut c_void = dlsym(null_mut(), SYM_MEMFD_CREATE.as_ptr().cast::<c_char>());
        if !memfd_sym.is_null() {
            let memfd_create: unsafe extern "C" fn(*const c_char, u32) -> i32 =
                transmute(memfd_sym as *const c_void);
            fd = memfd_create(WL_MEMFD_NAME.as_ptr().cast::<c_char>(), LINUX_MFD_CLOEXEC);
        }
        if fd < 0 {
            let pid: i32 = getpid();
            let seq: u64 = LINUX_SHM_SEQ.fetch_add(1, Ordering::Relaxed);
            let path_str: String = format!("{LINUX_DEV_SHM_PREFIX}-{pid}-{seq}");
            if let Ok(c_path) = CString::new(path_str) {
                fd = open(c_path.as_ptr(), LINUX_SHM_OPEN_FLAGS, LINUX_SHM_FILE_MODE);
                if fd >= 0 {
                    let _: i32 = unlink(c_path.as_ptr());
                }
            }
        }
        if fd < 0 {
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SHM_ALLOC.to_string(),
            ));
        }
        if ftruncate(fd, size as i64) != 0 {
            let _: i32 = close(fd);
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SHM_ALLOC.to_string(),
            ));
        }
        let ptr: *mut c_void = mmap(
            null_mut(),
            size,
            LINUX_MMAP_PROT_RW,
            LINUX_MMAP_SHARED,
            fd,
            0,
        );
        if ptr.is_null() || (ptr as isize) == -1 {
            let _: i32 = close(fd);
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SHM_ALLOC.to_string(),
            ));
        }
        Ok((fd, ptr as usize, size))
    }
}

/// Releases a previously `mmap`ped shared-memory region and closes its POSIX file descriptor.
///
/// # Arguments
///
/// - `i32` - Open shared-memory file descriptor (`-1` is ignored).
/// - `usize` - Mapped base pointer (`0` is ignored).
/// - `usize` - Mapped byte length (`0` is ignored).
pub(crate) fn linux_free_shm_file(fd: i32, ptr: usize, len: usize) {
    // SAFETY: Unmaps and closes only handles previously returned by `linux_alloc_shm_file`.
    unsafe {
        if ptr != 0 && len > 0 {
            let _: i32 = munmap(ptr as *mut c_void, len);
        }
        if fd >= 0 {
            let _: i32 = close(fd);
        }
    }
}

/// Wayland `wl_registry.global` callback binding `wl_compositor`, `wl_shm`, `xdg_wm_base`, `wl_seat`, and `zwp_text_input_manager_v3`.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `WlRegistryBindState`.
/// - `*mut c_void` - Active `wl_registry*` proxy.
/// - `u32` - Numeric global name announced by the compositor.
/// - `*const c_char` - Null-terminated Wayland interface name.
/// - `u32` - Compositor-advertised interface version.
pub(crate) unsafe extern "C" fn linux_wl_registry_global(
    d: *mut c_void,
    r: *mut c_void,
    n: u32,
    i: *const c_char,
    v: u32,
) {
    // SAFETY: Caller forwards valid Wayland registry callback arguments from `libwayland-client`.
    unsafe {
        linux_wl_registry_global_with_syms(d, r, n, i, v, linux_wayland_syms());
    }
}

/// Binds advertised Wayland globals into `WlRegistryBindState` using the supplied symbol table `wl`.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `WlRegistryBindState`.
/// - `*mut c_void` - Active `wl_registry*` proxy.
/// - `u32` - Numeric global name announced by the compositor.
/// - `*const c_char` - Null-terminated Wayland interface name.
/// - `u32` - Compositor-advertised interface version.
/// - `&LinuxWaylandSyms` - Dynamic or mock Wayland symbol table.
pub(crate) unsafe fn linux_wl_registry_global_with_syms(
    data: *mut c_void,
    registry: *mut c_void,
    name: u32,
    interface: *const c_char,
    version: u32,
    wl: &LinuxWaylandSyms,
) {
    if data.is_null() || registry.is_null() || interface.is_null() || wl.proxy_marshal_flags == 0 {
        return;
    }
    // SAFETY: `interface` is a valid C string supplied by `libwayland-client`; `data` points to `WlRegistryBindState`.
    unsafe {
        let Ok(iface_str) = CStr::from_ptr(interface).to_str() else {
            return;
        };
        let state: &mut WlRegistryBindState = &mut *data.cast::<WlRegistryBindState>();
        let marshal_bind: unsafe extern "C" fn(
            *mut c_void,
            u32,
            *const c_void,
            u32,
            u32,
            u32,
            *const c_char,
            u32,
            *mut c_void,
        ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
        if iface_str == WL_IFACE_COMPOSITOR && state.compositor == 0 && wl.compositor_interface != 0
        {
            let bind_ver: u32 = version.clamp(1, WL_COMPOSITOR_MAX_VERSION);
            let proxy: *mut c_void = marshal_bind(
                registry,
                WL_OPCODE_REGISTRY_BIND,
                wl.compositor_interface as *const c_void,
                bind_ver,
                0,
                name,
                interface,
                bind_ver,
                null_mut(),
            );
            state.compositor = proxy as usize;
            state.compositor_version = bind_ver;
        } else if iface_str == WL_IFACE_SHM && state.shm == 0 && wl.shm_interface != 0 {
            let bind_ver: u32 = version.clamp(1, WL_SHM_MAX_VERSION);
            let proxy: *mut c_void = marshal_bind(
                registry,
                WL_OPCODE_REGISTRY_BIND,
                wl.shm_interface as *const c_void,
                bind_ver,
                0,
                name,
                interface,
                bind_ver,
                null_mut(),
            );
            state.shm = proxy as usize;
        } else if iface_str == WL_IFACE_XDG_WM_BASE && state.xdg_wm_base == 0 {
            let proxy: *mut c_void = marshal_bind(
                registry,
                WL_OPCODE_REGISTRY_BIND,
                (&raw const XDG_WM_BASE_INTERFACE).cast::<c_void>(),
                1,
                0,
                name,
                interface,
                1,
                null_mut(),
            );
            state.xdg_wm_base = proxy as usize;
        } else if (iface_str == WL_IFACE_SEAT && state.seat == 0)
            || (iface_str == WL_IFACE_ZWP_TEXT_INPUT_MANAGER_V3 && state.text_input_manager == 0)
        {
            let is_seat: bool = iface_str == WL_IFACE_SEAT;
            let ver: u32 = if is_seat {
                version.clamp(1, WL_SEAT_MAX_VERSION)
            } else {
                1
            };
            let iface: *const c_void = if is_seat {
                WaylandImeWire::from_wayland_syms(wl).seat_interface_ptr()
            } else {
                (&raw const ZWP_TEXT_INPUT_MANAGER_V3_INTERFACE).cast::<c_void>()
            };
            let p: usize = marshal_bind(
                registry,
                WL_OPCODE_REGISTRY_BIND,
                iface,
                ver,
                0,
                name,
                interface,
                ver,
                null_mut(),
            ) as usize;
            if is_seat {
                (state.seat, state.seat_version) = (p, ver);
            } else {
                state.text_input_manager = p;
            }
        }
    }
}

/// Wayland `wl_registry.global_remove` callback (no-op for static globals).
///
/// # Arguments
///
/// - `*mut c_void` - Opaque listener userdata.
/// - `*mut c_void` - Active `wl_registry*` proxy.
/// - `u32` - Removed numeric global name.
pub(crate) unsafe extern "C" fn linux_wl_registry_global_remove(
    _data: *mut c_void,
    _registry: *mut c_void,
    _name: u32,
) {
}

/// Wayland `wl_buffer.release` callback clearing the double-buffer slot's atomic busy flag.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to the slot's pinned `AtomicBool` busy flag.
/// - `*mut c_void` - Released `wl_buffer*` proxy.
pub(crate) unsafe extern "C" fn linux_wl_buffer_release(data: *mut c_void, _buffer: *mut c_void) {
    if data.is_null() {
        return;
    }
    // SAFETY: `data` points to the heap-boxed `AtomicBool` owned by the live `WaylandShmBufferSlot`.
    unsafe {
        let busy_flag: &AtomicBool = &*data.cast::<AtomicBool>();
        busy_flag.store(false, Ordering::Release);
    }
}

/// Wayland `xdg_wm_base.ping` callback replying immediately with `pong(serial)` so compositors never flag the app as unresponsive.
///
/// # Arguments
///
/// - `*mut c_void` - Unused listener userdata.
/// - `*mut c_void` - Live `xdg_wm_base*` proxy.
/// - `u32` - Compositor ping serial number.
pub(crate) unsafe extern "C" fn linux_xdg_wm_base_ping(
    _data: *mut c_void,
    wm_base: *mut c_void,
    serial: u32,
) {
    if wm_base.is_null() {
        return;
    }
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl.proxy_marshal_flags == 0 {
        return;
    }
    // SAFETY: Standard `xdg_wm_base.pong(serial)` reply on live proxy.
    unsafe {
        let marshal_pong: unsafe extern "C" fn(
            *mut c_void,
            u32,
            *const c_void,
            u32,
            u32,
            u32,
        ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
        let _: *mut c_void = marshal_pong(wm_base, XDG_WM_BASE_OPCODE_PONG, null(), 1, 0, serial);
    }
}

/// Wayland `xdg_surface.configure` callback acknowledging the configure serial and signaling pending live resize.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `WaylandXdgState`.
/// - `*mut c_void` - Live `xdg_surface*` proxy.
/// - `u32` - Compositor configure serial number.
pub(crate) unsafe extern "C" fn linux_xdg_surface_configure(
    data: *mut c_void,
    xdg_surface: *mut c_void,
    serial: u32,
) {
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if !xdg_surface.is_null() && wl.proxy_marshal_flags != 0 {
        // SAFETY: Standard `xdg_surface.ack_configure(serial)` reply on live proxy.
        unsafe {
            let marshal_ack: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                u32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let _: *mut c_void = marshal_ack(
                xdg_surface,
                XDG_SURFACE_OPCODE_ACK_CONFIGURE,
                null(),
                1,
                0,
                serial,
            );
        }
    }
    if !data.is_null() {
        // SAFETY: `data` points to the heap-allocated `WaylandXdgState` kept alive by `LinuxWindowRecord`.
        let st: &WaylandXdgState = unsafe { &*data.cast::<WaylandXdgState>() };
        st.configure_ready.store(true, Ordering::Release);
    }
}

/// Wayland `xdg_toplevel.configure` callback recording compositor-requested live window dimensions.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `WaylandXdgState`.
/// - `*mut c_void` - Live `xdg_toplevel*` proxy.
/// - `i32` - Configured logical width (`0` when client chooses).
/// - `i32` - Configured logical height (`0` when client chooses).
/// - `*mut c_void` - Compositor state array (`wl_array*`).
pub(crate) unsafe extern "C" fn linux_xdg_toplevel_configure(
    data: *mut c_void,
    _toplevel: *mut c_void,
    width: i32,
    height: i32,
    _states: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    // SAFETY: `data` points to the heap-allocated `WaylandXdgState` kept alive by `LinuxWindowRecord`.
    let st: &WaylandXdgState = unsafe { &*data.cast::<WaylandXdgState>() };
    if width > 0 && height > 0 {
        st.pending_width.store(width as u32, Ordering::Release);
        st.pending_height.store(height as u32, Ordering::Release);
    }
}

/// Wayland `xdg_toplevel.close` callback signaling graceful window close.
///
/// # Arguments
///
/// - `*mut c_void` - Pointer to `WaylandXdgState`.
/// - `*mut c_void` - Live `xdg_toplevel*` proxy.
pub(crate) unsafe extern "C" fn linux_xdg_toplevel_close(
    data: *mut c_void,
    _toplevel: *mut c_void,
) {
    if data.is_null() {
        return;
    }
    // SAFETY: `data` points to the heap-allocated `WaylandXdgState` kept alive by `LinuxWindowRecord`.
    let st: &WaylandXdgState = unsafe { &*data.cast::<WaylandXdgState>() };
    st.close_requested.store(true, Ordering::Release);
}

/// Destroys Wayland `xdg_toplevel` and `xdg_surface` proxies cleanly prior to dropping `WaylandXdgState`.
///
/// # Arguments
///
/// - `usize` - `xdg_toplevel*` proxy (`0` ignored).
/// - `usize` - `xdg_surface*` proxy (`0` ignored).
pub(crate) fn linux_wayland_destroy_xdg_proxies(xdg_toplevel: usize, xdg_surface: usize) {
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl.proxy_marshal_flags == 0 {
        return;
    }
    // SAFETY: Destroys valid `xdg_toplevel` and `xdg_surface` proxies using `WL_MARSHAL_FLAG_DESTROY`.
    unsafe {
        let marshal_destroy: unsafe extern "C" fn(
            *mut c_void,
            u32,
            *const c_void,
            u32,
            u32,
        ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
        if xdg_toplevel != 0 {
            let _: *mut c_void = marshal_destroy(
                xdg_toplevel as *mut c_void,
                XDG_TOPLEVEL_OPCODE_DESTROY,
                null(),
                1,
                WL_MARSHAL_FLAG_DESTROY,
            );
        }
        if xdg_surface != 0 {
            let _: *mut c_void = marshal_destroy(
                xdg_surface as *mut c_void,
                XDG_SURFACE_OPCODE_DESTROY,
                null(),
                1,
                WL_MARSHAL_FLAG_DESTROY,
            );
        }
    }
}

/// Sets the Wayland `xdg_toplevel` title string when an `xdg_toplevel` proxy is active.
///
/// # Arguments
///
/// - `usize` - Live `xdg_toplevel*` proxy pointer.
/// - `&str` - Desired UTF-8 window title.
pub(crate) fn linux_wayland_set_title(xdg_toplevel: usize, title: &str) {
    if xdg_toplevel == 0 {
        return;
    }
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl.proxy_marshal_flags == 0 {
        return;
    }
    if let Ok(c_title) = CString::new(title) {
        // SAFETY: Standard `xdg_toplevel.set_title(title)` request on live proxy.
        unsafe {
            let marshal_title: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                *const c_char,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let _: *mut c_void = marshal_title(
                xdg_toplevel as *mut c_void,
                XDG_TOPLEVEL_OPCODE_SET_TITLE,
                null(),
                1,
                0,
                c_title.as_ptr(),
            );
        }
    }
}

/// Binds `wl_compositor`, `wl_shm`, and `xdg_wm_base` via `wl_display.get_registry`, creating a live `wl_surface` plus `xdg_surface` and `xdg_toplevel` configure listeners.
///
/// # Arguments
///
/// - `*mut c_void` - Live `wl_display*` connection pointer.
/// - `&str` - Initial window title string.
/// - `&mut [usize; 5]` - Output `(seat, seat_ver, mgr, ti, state_raw)`.
///
/// # Returns
///
/// - `(usize, usize, u64, u32, usize, usize, usize, usize)` - `(wl_compositor*, wl_shm*, wl_surface*, surface_version, xdg_wm_base*, xdg_surface*, xdg_toplevel*, xdg_state_raw)`.
fn linux_wayland_bind_globals(
    wl_display: *mut c_void,
    title: &str,
    ime: &mut [usize; 5],
) -> (usize, usize, u64, u32, usize, usize, usize, usize) {
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl_display.is_null()
        || wl.proxy_marshal_flags == 0
        || wl.proxy_add_listener == 0
        || wl.display_roundtrip == 0
        || wl.registry_interface == 0
    {
        return (0, 0, 0, 0, 0, 0, 0, 0);
    }
    // SAFETY: Invokes standard Wayland `wl_display.get_registry`, attaches `WL_REGISTRY_LISTENER`, roundtrips, and creates `wl_surface` + `xdg_toplevel`.
    unsafe {
        let marshal_get_reg: unsafe extern "C" fn(
            *mut c_void,
            u32,
            *const c_void,
            u32,
            u32,
            *mut c_void,
        ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
        let add_listener: unsafe extern "C" fn(*mut c_void, *const c_void, *mut c_void) -> i32 =
            transmute(wl.proxy_add_listener as *const c_void);
        let roundtrip: unsafe extern "C" fn(*mut c_void) -> i32 =
            transmute(wl.display_roundtrip as *const c_void);
        let registry: *mut c_void = marshal_get_reg(
            wl_display,
            WL_OPCODE_DISPLAY_GET_REGISTRY,
            wl.registry_interface as *const c_void,
            1,
            0,
            null_mut(),
        );
        if registry.is_null() {
            return (0, 0, 0, 0, 0, 0, 0, 0);
        }
        let mut bind_state: WlRegistryBindState = WlRegistryBindState::default();
        let _: i32 = add_listener(
            registry,
            (&raw const WL_REGISTRY_LISTENER).cast::<c_void>(),
            (&raw mut bind_state).cast::<c_void>(),
        );
        let _: i32 = roundtrip(wl_display);
        if wl.proxy_destroy != 0 {
            let proxy_destroy: unsafe extern "C" fn(*mut c_void) =
                transmute(wl.proxy_destroy as *const c_void);
            proxy_destroy(registry);
        }
        let w: WaylandImeWire = WaylandImeWire::from_wayland_syms(wl);
        let (ti, raw): (usize, usize) = w.setup_ime_raw(
            bind_state.seat,
            bind_state.seat_version,
            bind_state.text_input_manager,
        );
        *ime = [
            bind_state.seat,
            bind_state.seat_version as usize,
            bind_state.text_input_manager,
            ti,
            raw,
        ];
        let mut did_rt: bool = false;
        let mut surface: u64 = 0;
        let mut surface_version: u32 = bind_state.compositor_version;
        let mut xdg_surface_addr: usize = 0;
        let mut xdg_toplevel_addr: usize = 0;
        let mut xdg_state_raw: usize = 0;
        if bind_state.compositor != 0 && wl.surface_interface != 0 {
            let marshal_create_surface: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                *mut c_void,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let wl_surface: *mut c_void = marshal_create_surface(
                bind_state.compositor as *mut c_void,
                WL_OPCODE_COMPOSITOR_CREATE_SURFACE,
                wl.surface_interface as *const c_void,
                bind_state.compositor_version.max(1),
                0,
                null_mut(),
            );
            surface = wl_surface as u64;
            if !wl_surface.is_null() && wl.proxy_get_version != 0 {
                let get_ver: unsafe extern "C" fn(*mut c_void) -> u32 =
                    transmute(wl.proxy_get_version as *const c_void);
                surface_version = get_ver(wl_surface);
            }
            if !wl_surface.is_null() && bind_state.xdg_wm_base != 0 {
                let wm_base: *mut c_void = bind_state.xdg_wm_base as *mut c_void;
                let _: i32 = add_listener(
                    wm_base,
                    (&raw const XDG_WM_BASE_LISTENER).cast::<c_void>(),
                    null_mut(),
                );
                let marshal_get_xdg_surface: unsafe extern "C" fn(
                    *mut c_void,
                    u32,
                    *const c_void,
                    u32,
                    u32,
                    *mut c_void,
                    *mut c_void,
                ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
                let xdg_surf: *mut c_void = marshal_get_xdg_surface(
                    wm_base,
                    XDG_WM_BASE_OPCODE_GET_XDG_SURFACE,
                    (&raw const XDG_SURFACE_INTERFACE).cast::<c_void>(),
                    1,
                    0,
                    null_mut(),
                    wl_surface,
                );
                if !xdg_surf.is_null() {
                    let state_arc: Arc<WaylandXdgState> = Arc::new(WaylandXdgState::default());
                    let state_ptr: *mut c_void =
                        Arc::into_raw(state_arc).cast_mut().cast::<c_void>();
                    xdg_state_raw = state_ptr as usize;
                    xdg_surface_addr = xdg_surf as usize;
                    let _: i32 = add_listener(
                        xdg_surf,
                        (&raw const XDG_SURFACE_LISTENER).cast::<c_void>(),
                        state_ptr,
                    );
                    let marshal_get_toplevel: unsafe extern "C" fn(
                        *mut c_void,
                        u32,
                        *const c_void,
                        u32,
                        u32,
                        *mut c_void,
                    )
                        -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
                    let toplevel: *mut c_void = marshal_get_toplevel(
                        xdg_surf,
                        XDG_SURFACE_OPCODE_GET_TOPLEVEL,
                        (&raw const XDG_TOPLEVEL_INTERFACE).cast::<c_void>(),
                        1,
                        0,
                        null_mut(),
                    );
                    if !toplevel.is_null() {
                        xdg_toplevel_addr = toplevel as usize;
                        let _: i32 = add_listener(
                            toplevel,
                            (&raw const XDG_TOPLEVEL_LISTENER).cast::<c_void>(),
                            state_ptr,
                        );
                        linux_wayland_set_title(xdg_toplevel_addr, title);
                    }
                    let marshal_commit: unsafe extern "C" fn(
                        *mut c_void,
                        u32,
                        *const c_void,
                        u32,
                        u32,
                    ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
                    let _: *mut c_void = marshal_commit(
                        wl_surface,
                        WL_OPCODE_SURFACE_COMMIT,
                        null(),
                        surface_version.max(1),
                        0,
                    );
                    let _: i32 = roundtrip(wl_display);
                    did_rt = true;
                }
            }
        }
        if !did_rt && bind_state.seat != 0 {
            let _: i32 = roundtrip(wl_display);
        }
        (
            bind_state.compositor,
            bind_state.shm,
            surface,
            surface_version,
            bind_state.xdg_wm_base,
            xdg_surface_addr,
            xdg_toplevel_addr,
            xdg_state_raw,
        )
    }
}

/// Queries the native Linux display refresh rate via `EUV_REFRESH_RATE_HZ` or cached `libXrandr.so.2`.
///
/// # Arguments
///
/// - `*mut c_void` - Active X11 `Display*` pointer (or null when unavailable).
/// - `usize` - Target X11 window handle (`0` when unavailable).
///
/// # Returns
///
/// - `f32` - Active display refresh rate in Hertz (`60.0` fallback).
#[must_use]
pub(crate) fn linux_display_refresh_rate_hz(display: *mut c_void, window: usize) -> f32 {
    if let Ok(val) = env::var(LINUX_REFRESH_ENV_VAR)
        && let Ok(parsed) = val.trim().parse::<f32>()
        && parsed.is_finite()
        && parsed >= MIN_REFRESH_RATE_HZ
    {
        return parsed.max(MIN_REFRESH_RATE_HZ);
    }
    if display.is_null() || window == 0 {
        return FALLBACK_REFRESH_RATE_HZ;
    }
    let syms: &LinuxXRandrSyms = linux_xrandr_syms();
    if syms.get_screen_info == 0
        || syms.config_current_rate == 0
        || syms.free_screen_config_info == 0
    {
        return FALLBACK_REFRESH_RATE_HZ;
    }
    // SAFETY: Invokes cached `libXrandr.so.2` function pointers with exact C ABI.
    unsafe {
        let get_info: unsafe extern "C" fn(*mut c_void, usize) -> *mut c_void =
            transmute(syms.get_screen_info as *const c_void);
        let cur_rate: unsafe extern "C" fn(*mut c_void) -> i16 =
            transmute(syms.config_current_rate as *const c_void);
        let free_info: unsafe extern "C" fn(*mut c_void) =
            transmute(syms.free_screen_config_info as *const c_void);
        let config: *mut c_void = get_info(display, window);
        if config.is_null() {
            return FALLBACK_REFRESH_RATE_HZ;
        }
        let rate: i16 = cur_rate(config);
        free_info(config);
        if rate >= 24 {
            (rate as f32).max(MIN_REFRESH_RATE_HZ)
        } else {
            FALLBACK_REFRESH_RATE_HZ
        }
    }
}

/// Queries the Linux display DPI scale factor from environment variables or cached `XResourceManagerString` (`Xft.dpi`).
///
/// # Arguments
///
/// - `*mut c_void` - Active X11 `Display*` (or null on Wayland).
///
/// # Returns
///
/// - `f32` - Clamped DPI scale factor in `[VIEWPORT_SCALE_MIN, VIEWPORT_SCALE_MAX]`.
pub(crate) fn linux_x11_query_scale_factor(display: *mut c_void) -> f32 {
    for var_name in LINUX_DPI_ENV_VARS.iter() {
        if let Ok(val) = env::var(var_name)
            && let Ok(parsed) = val.trim().parse::<f32>()
            && parsed.is_finite()
            && parsed > 0.0
        {
            return clamp_viewport_scale(parsed);
        }
    }
    let syms: &LinuxX11Syms = linux_x11_syms();
    if syms.resource_manager_string != 0 && !display.is_null() {
        // SAFETY: Valid `XResourceManagerString` ABI call returning an owned Xlib string.
        unsafe {
            let x_rm: unsafe extern "C" fn(*mut c_void) -> *const c_char =
                transmute(syms.resource_manager_string as *const c_void);
            let raw_ptr: *const c_char = x_rm(display);
            if !raw_ptr.is_null()
                && let Ok(text) = CStr::from_ptr(raw_ptr).to_str()
            {
                for line in text.lines() {
                    let trimmed: &str = line.trim();
                    if let Some(rest) = trimmed.strip_prefix(XFT_DPI_PREFIX)
                        && let Ok(dpi) = rest.trim().parse::<f32>()
                        && dpi.is_finite()
                        && dpi > 24.0
                    {
                        return clamp_viewport_scale(dpi / X11_DEFAULT_DPI);
                    }
                }
            }
        }
    }
    1.0
}

/// Resolves the positive integer Wayland `wl_surface.set_buffer_scale` multiplier for a fractional or integer DPI scale.
///
/// # Arguments
///
/// - `f32` - Active display DPI scale factor.
///
/// # Returns
///
/// - `i32` - Wayland buffer scale integer (`>= 1`) matching ceiling physical pixel density.
pub(crate) fn linux_wayland_resolve_buffer_scale(scale_factor: f32) -> i32 {
    let safe_scale: f32 = clamp_viewport_scale(scale_factor);
    safe_scale.ceil().clamp(1.0, VIEWPORT_SCALE_MAX) as i32
}

/// Checks whether the X11 server supports MIT-SHM shared-memory image blitting via cached `XShmQueryExtension`.
///
/// # Arguments
///
/// - `*mut c_void` - Active X11 `Display*`.
///
/// # Returns
///
/// - `bool` - `true` when MIT-SHM is supported on `display`.
fn linux_x11_probe_mit_shm(display: *mut c_void) -> bool {
    let shm: &LinuxXShmSyms = linux_xshm_syms();
    if display.is_null()
        || shm.query_extension == 0
        || shm.create_image == 0
        || shm.attach == 0
        || shm.detach == 0
        || shm.put_image == 0
    {
        return false;
    }
    // SAFETY: Standard `XShmQueryExtension(Display*) -> Bool` ABI call.
    unsafe {
        let query_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
            transmute(shm.query_extension as *const c_void);
        query_fn(display) != 0
    }
}

/// Returns whether native Wayland should be attempted ahead of X11 (`WAYLAND_DISPLAY` set and `EUV_LINUX_FORCE_X11 != "1"`).
///
/// # Returns
///
/// - `bool` - `true` when Wayland is preferred.
#[must_use]
fn linux_should_prefer_wayland() -> bool {
    if let Ok(force_x11) = env::var(LINUX_FORCE_X11_ENV)
        && force_x11.trim() == "1"
    {
        return false;
    }
    env::var(LINUX_WAYLAND_DISPLAY_ENV)
        .map(|val: String| !val.trim().is_empty())
        .unwrap_or(false)
}

/// Checks whether dynamically loaded `libwayland-client` exports the required Wayland 1.20+ marshaling symbols before attempting a Wayland connection.
///
/// # Arguments
///
/// - `usize` - Opened `libwayland-client` handle address.
/// - `usize` - `wl_display_connect` symbol address.
/// - `usize` - `wl_proxy_marshal_flags` symbol address (Wayland 1.20+).
///
/// # Returns
///
/// - `bool` - `true` when Wayland globals can be marshaled safely without falling back to X11/XWayland.
#[must_use]
pub(crate) fn linux_wayland_syms_usable(
    lib: usize,
    display_connect: usize,
    proxy_marshal_flags: usize,
) -> bool {
    lib != 0 && display_connect != 0 && proxy_marshal_flags != 0
}

/// Verifies whether Wayland global binding produced a usable surface handle.
///
/// # Arguments
///
/// - `u64` - Bound `wl_surface` pointer address.
/// - `usize` - Bound `xdg_toplevel` pointer address.
///
/// # Returns
///
/// - `bool` - `true` when `wl_surface` and `xdg_toplevel` are both non-zero.
#[must_use]
pub(crate) fn linux_wayland_surface_ready(wl_surface: u64, xdg_toplevel: usize) -> bool {
    wl_surface != 0 && xdg_toplevel != 0
}

/// Attempts to open a native Linux display connection, preferring Wayland (with Vulkan WSI) before falling back to X11.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window config.
///
/// # Returns
///
/// - `Result<LinuxNativeWindowHandle, PlatformError>` - Resolved display, window, GC, visual, depth, and DPI scale.
pub(crate) fn linux_create_native_window(
    config: &WindowConfig,
) -> Result<LinuxNativeWindowHandle, PlatformError> {
    // SAFETY: Invokes cached dynamic Linux Wayland and X11 symbols with verified C ABI.
    unsafe {
        if linux_should_prefer_wayland() {
            let wl: &LinuxWaylandSyms = linux_wayland_syms();
            if linux_wayland_syms_usable(wl.lib, wl.display_connect, wl.proxy_marshal_flags) {
                let wl_connect: unsafe extern "C" fn(*const c_char) -> *mut c_void =
                    transmute(wl.display_connect as *const c_void);
                let wl_display: *mut c_void = wl_connect(null());
                if !wl_display.is_null() {
                    let mut ime: [usize; 5] = [0; 5];
                    let (
                        wl_compositor,
                        wl_shm,
                        wl_surface,
                        wl_surface_version,
                        xdg_wm_base,
                        xdg_surface,
                        xdg_toplevel,
                        xdg_state_raw,
                    ): (usize, usize, u64, u32, usize, usize, usize, usize) =
                        linux_wayland_bind_globals(wl_display, config.get_title(), &mut ime);
                    if linux_wayland_surface_ready(wl_surface, xdg_toplevel) {
                        let scale_factor: f32 = linux_x11_query_scale_factor(null_mut());
                        return Ok(LinuxNativeWindowHandle {
                            lib: wl.lib,
                            is_wayland: true,
                            display: wl_display as usize,
                            window: wl_surface,
                            gc: 0,
                            visual: 0,
                            depth: 32,
                            wm_delete_atom: 0,
                            scale_factor,
                            mit_shm_available: false,
                            wayland_vulkan_wsi: wl.vulkan_wsi_available,
                            xlib_vulkan_wsi: false,
                            wl_compositor,
                            wl_shm,
                            wl_surface_version,
                            xdg_wm_base,
                            xdg_surface,
                            xdg_toplevel,
                            xdg_state_raw,
                            wl_seat: ime[0],
                            wl_seat_version: ime[1] as u32,
                            wl_text_input_mgr: ime[2],
                            wl_text_input: ime[3],
                            wl_ime_state_raw: ime[4],
                            ..LinuxNativeWindowHandle::default()
                        });
                    }
                    linux_wayland_disconnect(wl_display as usize);
                }
            }
        }
        let x11: &LinuxX11Syms = linux_x11_syms();
        if x11.lib != 0
            && x11.open_display != 0
            && x11.default_screen != 0
            && x11.root_window != 0
            && x11.create_simple_window != 0
        {
            let x_open: unsafe extern "C" fn(*const c_char) -> *mut c_void =
                transmute(x11.open_display as *const c_void);
            let display: *mut c_void = x_open(null());
            if !display.is_null() {
                let x_screen: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(x11.default_screen as *const c_void);
                let x_root: unsafe extern "C" fn(*mut c_void, i32) -> u64 =
                    transmute(x11.root_window as *const c_void);
                let x_create: unsafe extern "C" fn(
                    *mut c_void,
                    u64,
                    i32,
                    i32,
                    u32,
                    u32,
                    u32,
                    u64,
                    u64,
                ) -> u64 = transmute(x11.create_simple_window as *const c_void);
                let screen: i32 = x_screen(display);
                let root: u64 = x_root(display, screen);
                let scale_factor: f32 = linux_x11_query_scale_factor(display);
                let phys_w: u32 = ((config.get_width() as f32) * scale_factor)
                    .round()
                    .max(1.0) as u32;
                let phys_h: u32 = ((config.get_height() as f32) * scale_factor)
                    .round()
                    .max(1.0) as u32;
                let (pos_x, pos_y): (i32, i32) = config.position_value().unwrap_or((0, 0));
                let depth: u32 = if x11.default_depth != 0 {
                    let x_dep: unsafe extern "C" fn(*mut c_void, i32) -> i32 =
                        transmute(x11.default_depth as *const c_void);
                    x_dep(display, screen).max(24) as u32
                } else {
                    24
                };
                let init_bg: Color =
                    linux_initial_window_bg_color(config, detect_linux_system_theme());
                let bg_pixel: u64 = linux_x11_color_to_pixel(init_bg, depth);
                let win: u64 = x_create(
                    display, root, pos_x, pos_y, phys_w, phys_h, 0, bg_pixel, bg_pixel,
                );
                let gc: usize = if x11.default_gc != 0 {
                    let x_gc: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void =
                        transmute(x11.default_gc as *const c_void);
                    x_gc(display, screen) as usize
                } else {
                    0
                };
                let visual: usize = if x11.default_visual != 0 {
                    let x_vis: unsafe extern "C" fn(*mut c_void, i32) -> *mut c_void =
                        transmute(x11.default_visual as *const c_void);
                    x_vis(display, screen) as usize
                } else {
                    0
                };
                if x11.select_input != 0 {
                    let x_select: unsafe extern "C" fn(*mut c_void, u64, isize) -> i32 =
                        transmute(x11.select_input as *const c_void);
                    let _: i32 = x_select(display, win, X11_EVENT_MASK);
                }
                let mut wm_delete_atom: u64 = 0;
                if x11.intern_atom != 0 && x11.set_wm_protocols != 0 {
                    let x_intern: unsafe extern "C" fn(*mut c_void, *const c_char, i32) -> u64 =
                        transmute(x11.intern_atom as *const c_void);
                    let x_proto: unsafe extern "C" fn(*mut c_void, u64, *mut u64, i32) -> i32 =
                        transmute(x11.set_wm_protocols as *const c_void);
                    wm_delete_atom =
                        x_intern(display, ATOM_WM_DELETE_WINDOW.as_ptr().cast::<c_char>(), 0);
                    if wm_delete_atom != 0 {
                        let _: i32 = x_proto(display, win, &mut wm_delete_atom, 1);
                    }
                }
                linux_x11_init_xdnd(x11, display, win);
                if x11.store_name != 0
                    && let Ok(c_title) = CString::new(config.get_title().as_str())
                {
                    let x_store: unsafe extern "C" fn(*mut c_void, u64, *const c_char) -> i32 =
                        transmute(x11.store_name as *const c_void);
                    let _: i32 = x_store(display, win, c_title.as_ptr());
                }
                let (xim, xic): (usize, usize) =
                    LinuxImeWindowState::x11_open_im_ic(x11, display as usize, win, true);
                if x11.flush != 0 {
                    let x_flush: unsafe extern "C" fn(*mut c_void) -> i32 =
                        transmute(x11.flush as *const c_void);
                    let _: i32 = x_flush(display);
                }
                let mit_shm_available: bool = linux_x11_probe_mit_shm(display);
                let wl_probe: &LinuxWaylandSyms = linux_wayland_syms();
                return Ok(LinuxNativeWindowHandle {
                    lib: x11.lib,
                    is_wayland: false,
                    display: display as usize,
                    window: win,
                    gc,
                    visual,
                    depth,
                    wm_delete_atom,
                    scale_factor,
                    mit_shm_available,
                    wayland_vulkan_wsi: false,
                    xlib_vulkan_wsi: wl_probe.xlib_vulkan_wsi_available,
                    wl_compositor: 0,
                    wl_shm: 0,
                    wl_surface_version: 0,
                    xdg_wm_base: 0,
                    xdg_surface: 0,
                    xdg_toplevel: 0,
                    xdg_state_raw: 0,
                    xim,
                    xic,
                    ..LinuxNativeWindowHandle::default()
                });
            }
        }
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if linux_wayland_syms_usable(wl.lib, wl.display_connect, wl.proxy_marshal_flags) {
            let wl_connect: unsafe extern "C" fn(*const c_char) -> *mut c_void =
                transmute(wl.display_connect as *const c_void);
            let wl_display: *mut c_void = wl_connect(null());
            if !wl_display.is_null() {
                let mut ime: [usize; 5] = [0; 5];
                let (
                    wl_compositor,
                    wl_shm,
                    wl_surface,
                    wl_surface_version,
                    xdg_wm_base,
                    xdg_surface,
                    xdg_toplevel,
                    xdg_state_raw,
                ): (usize, usize, u64, u32, usize, usize, usize, usize) =
                    linux_wayland_bind_globals(wl_display, config.get_title(), &mut ime);
                if linux_wayland_surface_ready(wl_surface, xdg_toplevel) {
                    return Ok(LinuxNativeWindowHandle {
                        lib: wl.lib,
                        is_wayland: true,
                        display: wl_display as usize,
                        window: wl_surface,
                        gc: 0,
                        visual: 0,
                        depth: 32,
                        wm_delete_atom: 0,
                        scale_factor: linux_x11_query_scale_factor(null_mut()),
                        mit_shm_available: false,
                        wayland_vulkan_wsi: wl.vulkan_wsi_available,
                        xlib_vulkan_wsi: false,
                        wl_compositor,
                        wl_shm,
                        wl_surface_version,
                        xdg_wm_base,
                        xdg_surface,
                        xdg_toplevel,
                        xdg_state_raw,
                        wl_seat: ime[0],
                        wl_seat_version: ime[1] as u32,
                        wl_text_input_mgr: ime[2],
                        wl_text_input: ime[3],
                        wl_ime_state_raw: ime[4],
                        ..LinuxNativeWindowHandle::default()
                    });
                }
                linux_wayland_disconnect(wl_display as usize);
            }
        }
    }
    Err(PlatformError::InitializationFailed(
        ERR_LINUX_NO_DISPLAY.to_string(),
    ))
}

/// Maps an X11 window via cached `XMapWindow` + `XFlush` after Frame 1 has been presented.
///
/// # Arguments
///
/// - `usize` - Active X11 `Display*`.
/// - `u64` - Target X11 `Window`.
pub(crate) fn linux_x11_map_window(display: usize, window: u64) {
    if display == 0 || window == 0 {
        return;
    }
    let syms: &LinuxX11Syms = linux_x11_syms();
    if syms.map_window == 0 {
        return;
    }
    // SAFETY: Invokes cached `XMapWindow` and optional `XFlush` on a live X11 connection.
    unsafe {
        let x_map: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
            transmute(syms.map_window as *const c_void);
        let _: i32 = x_map(display as *mut c_void, window);
        if syms.flush != 0 {
            let x_flush: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = x_flush(display as *mut c_void);
        }
    }
}

/// Normalizes a `DamageRegion` into clamped non-empty physical pixel rectangles `(x, y, width, height)` for Wayland/X11 submission.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 framebuffer providing physical bounds.
/// - `DamageRegion` - Frame damage region (empty, partial multi-rect, or full-frame).
///
/// # Returns
///
/// - `Vec<(u32, u32, u32, u32)>` - Empty when unchanged (`SkippedUnchanged`); otherwise non-empty clamped damage rectangles.
#[must_use]
pub(crate) fn linux_normalize_damage_rects(
    framebuffer: &Framebuffer,
    damage: DamageRegion,
) -> Vec<(u32, u32, u32, u32)> {
    let mut rects: Vec<(u32, u32, u32, u32)> = Vec::new();
    normalize_damage_rects_into(framebuffer, damage, &mut rects);
    rects
}

/// Copies RGBA8 dirty rectangles from `framebuffer` into an `mmap`ped Wayland `wl_shm` slice as little-endian `XRGB8888` or `ARGB8888`.
///
/// # Arguments
///
/// - `&Framebuffer` - Source RGBA8 pixel framebuffer.
/// - `&mut [u8]` - Destination mapped Wayland `wl_shm` byte slice.
/// - `usize` - Destination row stride in bytes (`fb_w * 4`).
/// - `&[(u32, u32, u32, u32)]` - Clamped `(x, y, width, height)` rectangles to copy.
/// - `u32` - Target Wayland shm format (`WL_SHM_FORMAT_ARGB8888` or `WL_SHM_FORMAT_XRGB8888`).
///
/// # Returns
///
/// - `u64` - Total pixel bytes written into the mapped shared-memory buffer.
pub(crate) fn linux_copy_rgba_to_wayland_shm(
    framebuffer: &Framebuffer,
    dst: &mut [u8],
    stride: usize,
    rects: &[(u32, u32, u32, u32)],
    format: u32,
) -> u64 {
    let fb_w: usize = framebuffer.get_width() as usize;
    let src: &[u8] = framebuffer.get_pixels().as_slice();
    let opaque_alpha: bool = format == WL_SHM_FORMAT_XRGB8888;
    let mut copied_bytes: u64 = 0;
    for &(x0, y0, rw, rh) in rects.iter() {
        let row_pixels: usize = rw as usize;
        let row_bytes: usize = row_pixels.saturating_mul(4);
        for row in y0..(y0 + rh) {
            let src_start: usize = ((row as usize) * fb_w + (x0 as usize)) * 4;
            let src_end: usize = src_start + row_bytes;
            let dst_start: usize = (row as usize) * stride + (x0 as usize) * 4;
            let dst_end: usize = dst_start + row_bytes;
            if src_end <= src.len() && dst_end <= dst.len() {
                let src_row: &[u8] = &src[src_start..src_end];
                let dst_row: &mut [u8] = &mut dst[dst_start..dst_end];
                for (src_px, dst_px) in src_row
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .zip(dst_row.as_chunks_mut::<4>().0.iter_mut())
                {
                    dst_px[0] = src_px[2];
                    dst_px[1] = src_px[1];
                    dst_px[2] = src_px[0];
                    dst_px[3] = if opaque_alpha { 0xFF } else { src_px[3] };
                }
                copied_bytes = copied_bytes.saturating_add(row_bytes as u64);
            }
        }
    }
    copied_bytes
}

/// Presents an RGBA8 `Framebuffer` onto a Linux Wayland (`wl_shm`) or X11 (`XPutImage` multi-rect) window and returns explicit presentation telemetry.
///
/// # Arguments
///
/// - `&mut LinuxWindowRecord` - Active Linux window record tracking Wayland shm swapchain and telemetry.
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
/// - `DamageRegion` - Frame damage region distinguishing unchanged skips from partial or full updates.
///
/// # Returns
///
/// - `Result<LinuxPresentTelemetry, PlatformError>` - Presentation telemetry on `Submitted`/`SkippedUnchanged`, or `Err` on failure.
pub(crate) fn linux_present_window_region(
    rec: &mut LinuxWindowRecord,
    framebuffer: &Framebuffer,
    damage: DamageRegion,
) -> Result<LinuxPresentTelemetry, PlatformError> {
    if rec.get_is_wayland() {
        let display: usize = rec.get_display();
        let surface: usize = rec.get_window() as usize;
        let wl_shm: usize = rec.get_wl_shm();
        let surface_version: u32 = rec.get_wl_surface_version();
        let buffer_scale: i32 =
            linux_wayland_resolve_buffer_scale(rec.get_state().get_scale_factor());
        let mut transport: NativeWaylandShmTransport =
            NativeWaylandShmTransport::new(display, surface, wl_shm, surface_version);
        transport.set_buffer_scale(buffer_scale);
        let shm_arc: Arc<RwLock<WaylandShmSwapchain>> = rec.wayland_shm_handle();
        let result: Result<LinuxPresentTelemetry, PlatformError> =
            if let Some(mut guard) = safe_rwlock_write(&shm_arc) {
                guard.present_framebuffer(framebuffer, damage, &mut transport)
            } else {
                Err(PlatformError::SurfaceError(
                    ERR_SURFACE_LOCK_CONTENDED.to_string(),
                ))
            };
        match result {
            Ok(telemetry) => {
                rec.set_presentation_mode(LinuxPresentationMode::WaylandShmSoftware);
                rec.set_cpu_mirror_active(telemetry.get_cpu_mirror_active());
                rec.set_last_telemetry(telemetry);
                Ok(telemetry)
            }
            Err(err) => {
                let mut failed: LinuxPresentTelemetry = rec.get_last_telemetry();
                failed.set_mode(LinuxPresentationMode::WaylandShmSoftware);
                failed.set_outcome(LinuxPresentOutcome::Failed);
                failed.set_cpu_mirror_active(true);
                failed.set_upload_bytes(0);
                failed.set_dirty_rect_count(0);
                failed.set_failed_frames(failed.get_failed_frames().saturating_add(1));
                rec.set_presentation_mode(LinuxPresentationMode::WaylandShmSoftware);
                rec.set_cpu_mirror_active(true);
                rec.set_last_telemetry(failed);
                Err(err)
            }
        }
    } else {
        linux_x11_present_framebuffer_region(rec, framebuffer, damage)
    }
}

/// Blits an RGBA8 `Framebuffer` (multi-rect dirty or full-frame) onto an X11 `Window` using cached symbols and explicit outcome telemetry.
///
/// # Arguments
///
/// - `&mut LinuxWindowRecord` - Active X11 window metadata.
/// - `&Framebuffer` - Rendered RGBA8 framebuffer.
/// - `DamageRegion` - Frame damage region.
///
/// # Returns
///
/// - `Result<LinuxPresentTelemetry, PlatformError>` - Presentation telemetry on `Submitted`/`SkippedUnchanged`, or `Err` on failure.
fn linux_x11_present_framebuffer_region(
    rec: &mut LinuxWindowRecord,
    framebuffer: &Framebuffer,
    damage: DamageRegion,
) -> Result<LinuxPresentTelemetry, PlatformError> {
    let mut telemetry: LinuxPresentTelemetry = rec.get_last_telemetry();
    telemetry.set_mode(LinuxPresentationMode::X11Software);
    telemetry.set_cpu_mirror_active(true);
    let fb_w: u32 = framebuffer.get_width();
    let fb_h: u32 = framebuffer.get_height();
    let required_bytes: usize = (fb_w as usize)
        .saturating_mul(fb_h as usize)
        .saturating_mul(4);
    if fb_w == 0 || fb_h == 0 || framebuffer.get_pixels().len() < required_bytes {
        telemetry.set_outcome(LinuxPresentOutcome::Failed);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_failed_frames(telemetry.get_failed_frames().saturating_add(1));
        rec.set_presentation_mode(LinuxPresentationMode::X11Software);
        rec.set_cpu_mirror_active(true);
        rec.set_last_telemetry(telemetry);
        return Err(PlatformError::SurfaceError(
            ERR_LINUX_INVALID_FRAMEBUFFER.to_string(),
        ));
    }
    let rects: Vec<(u32, u32, u32, u32)> = linux_normalize_damage_rects(framebuffer, damage);
    if rects.is_empty() {
        telemetry.set_outcome(LinuxPresentOutcome::SkippedUnchanged);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_skipped_unchanged_frames(
            telemetry.get_skipped_unchanged_frames().saturating_add(1),
        );
        rec.set_presentation_mode(LinuxPresentationMode::X11Software);
        rec.set_cpu_mirror_active(true);
        rec.set_last_telemetry(telemetry);
        return Ok(telemetry);
    }
    let syms: &LinuxX11Syms = linux_x11_syms();
    if rec.get_display() == 0
        || rec.get_window() == 0
        || rec.get_gc() == 0
        || rec.get_visual() == 0
        || syms.create_image == 0
        || syms.put_image == 0
    {
        telemetry.set_outcome(LinuxPresentOutcome::Failed);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_failed_frames(telemetry.get_failed_frames().saturating_add(1));
        rec.set_presentation_mode(LinuxPresentationMode::X11Software);
        rec.set_cpu_mirror_active(true);
        rec.set_last_telemetry(telemetry);
        return Err(PlatformError::SurfaceError(
            ERR_LINUX_X11_SURFACE_MISSING.to_string(),
        ));
    }
    let mut upload_bytes: u64 = 0;
    // SAFETY: `bgra` remains alive across each `XPutImage`; `XFree` frees only the XImage header without touching `bgra`.
    unsafe {
        let x_create_img: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            u32,
            i32,
            i32,
            *mut c_char,
            u32,
            u32,
            i32,
            i32,
        ) -> *mut c_void = transmute(syms.create_image as *const c_void);
        let x_put_img: unsafe extern "C" fn(
            *mut c_void,
            u64,
            *mut c_void,
            *mut c_void,
            i32,
            i32,
            i32,
            i32,
            u32,
            u32,
        ) -> i32 = transmute(syms.put_image as *const c_void);
        let display: *mut c_void = rec.get_display() as *mut c_void;
        let visual: *mut c_void = rec.get_visual() as *mut c_void;
        let gc: *mut c_void = rec.get_gc() as *mut c_void;
        for &(x0, y0, rw, rh) in rects.iter() {
            let mut bgra: Vec<u8> = if x0 == 0 && y0 == 0 && rw == fb_w && rh == fb_h {
                framebuffer.to_bgra_bytes()
            } else {
                pack_bgra_subrect(framebuffer, x0, y0, rw, rh)
            };
            let stride: i32 = (rw as i32) * 4;
            let img: *mut c_void = x_create_img(
                display,
                visual,
                rec.get_depth(),
                X11_Z_PIXMAP,
                0,
                bgra.as_mut_ptr().cast::<c_char>(),
                rw,
                rh,
                32,
                stride,
            );
            if img.is_null() {
                telemetry.set_outcome(LinuxPresentOutcome::Failed);
                telemetry.set_upload_bytes(upload_bytes);
                telemetry.set_dirty_rect_count(rects.len() as u32);
                telemetry.set_failed_frames(telemetry.get_failed_frames().saturating_add(1));
                rec.set_presentation_mode(LinuxPresentationMode::X11Software);
                rec.set_cpu_mirror_active(true);
                rec.set_last_telemetry(telemetry);
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_X11_SURFACE_MISSING.to_string(),
                ));
            }
            let _: i32 = x_put_img(
                display,
                rec.get_window(),
                gc,
                img,
                0,
                0,
                x0 as i32,
                y0 as i32,
                rw,
                rh,
            );
            upload_bytes = upload_bytes.saturating_add(bgra.len() as u64);
            if syms.free != 0 {
                let x_free: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(syms.free as *const c_void);
                let _: i32 = x_free(img);
            }
        }
        if syms.flush != 0 {
            let x_flush: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = x_flush(display);
        }
    }
    telemetry.set_outcome(LinuxPresentOutcome::Submitted);
    telemetry.set_upload_bytes(upload_bytes);
    telemetry.set_dirty_rect_count(rects.len() as u32);
    telemetry.set_submitted_frames(telemetry.get_submitted_frames().saturating_add(1));
    rec.set_presentation_mode(LinuxPresentationMode::X11Software);
    rec.set_cpu_mirror_active(true);
    rec.set_last_telemetry(telemetry);
    Ok(telemetry)
}

/// Converts an X11 modifier state bitmask into platform-neutral `Modifiers`.
///
/// # Arguments
///
/// - `u32` - X11 `state` bitmask.
///
/// # Returns
///
/// - `Modifiers` - Decoded keyboard modifiers.
#[must_use]
fn linux_x11_modifiers(state: u32) -> Modifiers {
    Modifiers::new(
        (state & X11_SHIFT_MASK) != 0,
        (state & X11_CTRL_MASK) != 0,
        (state & X11_ALT_MASK) != 0,
        (state & X11_META_MASK) != 0,
    )
}

/// Maps an X11 KeySym into a unified `KeyCode`.
///
/// # Arguments
///
/// - `u64` - X11 KeySym value returned by `XLookupString`.
/// - `Option<char>` - Printable character decoded by `XLookupString`.
///
/// # Returns
///
/// - `KeyCode` - Normalized key code.
#[must_use]
fn linux_x11_keysym_to_keycode(keysym: u64, ch: Option<char>) -> KeyCode {
    match keysym {
        0xFF08 => KeyCode::Backspace,
        0xFF09 => KeyCode::Tab,
        0xFF0D | 0xFF8D => KeyCode::Enter,
        0xFF1B => KeyCode::Escape,
        0xFF50 => KeyCode::Home,
        0xFF51 => KeyCode::ArrowLeft,
        0xFF52 => KeyCode::ArrowUp,
        0xFF53 => KeyCode::ArrowRight,
        0xFF54 => KeyCode::ArrowDown,
        0xFF55 => KeyCode::PageUp,
        0xFF56 => KeyCode::PageDown,
        0xFF57 => KeyCode::End,
        0xFFFF => KeyCode::Delete,
        0x0020 => KeyCode::Space,
        0x0021..=0x007E => KeyCode::Character((keysym as u8 as char).to_ascii_lowercase()),
        _ => match ch {
            Some(char_item) if !char_item.is_control() => KeyCode::Character(char_item),
            _ => KeyCode::Unknown,
        },
    }
}

/// Looks up the active `WindowId`, scale factor, and `WM_DELETE_WINDOW` atom matching an X11 window XID.
///
/// # Arguments
///
/// - `u64` - Native X11 window XID.
/// - `&HashMap<WindowId, LinuxWindowRecord>` - Active Linux window table.
///
/// # Returns
///
/// - `Option<(WindowId, f32, u64)>` - Matching window id, DPI scale, and delete atom.
#[must_use]
fn linux_find_window(
    xid: u64,
    map: &HashMap<WindowId, LinuxWindowRecord>,
) -> Option<(WindowId, f32, u64)> {
    for (wid, rec) in map.iter() {
        if !rec.get_is_wayland() && rec.get_window() == xid {
            return Some((
                *wid,
                rec.get_state().get_scale_factor(),
                rec.get_wm_delete_atom(),
            ));
        }
    }
    None
}

/// Flushes pending Xlib requests when `syms.flush` and `display` are non-null.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `*mut c_void` - Active X11 `Display*`.
pub(crate) fn linux_x11_flush_if_present(syms: &LinuxX11Syms, display: *mut c_void) {
    if !display.is_null() && syms.flush != 0 {
        // SAFETY: `display` is a live X11 connection and `syms.flush` resolves to `XFlush`.
        unsafe {
            let x_flush: IntPtrFn = transmute(syms.flush as *const c_void);
            let _: i32 = x_flush(display);
        }
    }
}

/// Reads an X11 window property via `XGetWindowProperty`, copies its bytes when `actual_format == expected_format`, and releases the Xlib buffer via `XFree`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `*mut c_void` - Active X11 `Display*`.
/// - `u64` - Source X11 `Window` XID.
/// - `u64` - Property atom to query.
/// - `bool` - Whether to delete the property after reading.
/// - `u64` - Requested property type atom (`X11_ATOM_TYPE` or `X11_ANY_PROPERTY_TYPE`).
/// - `i32` - Expected X11 property format (`8` or `32`).
///
/// # Returns
///
/// - `Option<Vec<u8>>` - Copied property payload bytes, or `None` when absent or mismatched.
pub(crate) fn linux_x11_read_property_bytes(
    syms: &LinuxX11Syms,
    display: *mut c_void,
    win: u64,
    property: u64,
    delete: bool,
    req_type: u64,
    expected_format: i32,
) -> Option<Vec<u8>> {
    if display.is_null() || win == 0 || property == 0 || syms.get_window_property == 0 {
        return None;
    }
    let (mut actual_type, mut actual_format, mut nitems, mut bytes_after): (
        u64,
        i32,
        usize,
        usize,
    ) = (0, 0, 0, 0);
    let mut data_ptr: *mut u8 = null_mut();
    // SAFETY: Queries X11 property bytes and always releases any non-null Xlib buffer via `XFree`.
    unsafe {
        let x_get_prop: X11GetPropFn = transmute(syms.get_window_property as *const c_void);
        let status: i32 = x_get_prop(
            display,
            win,
            property,
            0,
            X11_XDND_MAX_PROP_LONGS,
            i32::from(delete),
            req_type,
            &raw mut actual_type,
            &raw mut actual_format,
            &raw mut nitems,
            &raw mut bytes_after,
            &raw mut data_ptr,
        );
        let item_bytes: usize = if expected_format == 32 {
            size_of::<u64>()
        } else {
            1
        };
        let copied: Option<Vec<u8>> =
            (status == 0 && actual_format == expected_format && nitems > 0 && !data_ptr.is_null())
                .then(|| from_raw_parts(data_ptr, nitems.saturating_mul(item_bytes)).to_vec());
        if !data_ptr.is_null() && syms.free != 0 {
            let x_free: IntPtrFn = transmute(syms.free as *const c_void);
            let _: i32 = x_free(data_ptr.cast::<c_void>());
        }
        copied
    }
}

/// Interns X11 XDND v5 atoms, publishes `XdndAware` (version 5) on `win`, and initializes per-window XDND state.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `*mut c_void` - Active X11 `Display*`.
/// - `u64` - Newly created X11 `Window` XID.
pub(crate) unsafe fn linux_x11_init_xdnd(x11: &LinuxX11Syms, display: *mut c_void, win: u64) {
    if display.is_null() || win == 0 || x11.intern_atom == 0 {
        return;
    }
    // SAFETY: Caller supplies a live X11 `Display*` and `Window` XID with a valid `XInternAtom` pointer.
    let state: XdndState = unsafe {
        let x_intern: X11InternAtomFn = transmute(x11.intern_atom as *const c_void);
        let atoms: XdndAtoms = XdndAtoms::intern_with(|name: &str| {
            x_intern(display, name.as_ptr().cast::<c_char>(), 0)
        });
        let init: XdndState = XdndState::from_atoms(atoms);
        if init.is_aware() && x11.change_property != 0 {
            let x_change_prop: X11ChangePropFn = transmute(x11.change_property as *const c_void);
            let version: u64 = XDND_PROTOCOL_VERSION;
            let _: i32 = x_change_prop(
                display,
                win,
                atoms.aware,
                X11_ATOM_TYPE,
                32,
                X11_PROP_MODE_REPLACE,
                (&raw const version).cast::<u8>(),
                1,
            );
        }
        init
    };
    if let Some(mut guard) = safe_rwlock_write(&LINUX_X11_XDND_STATES) {
        let _: Option<XdndState> = guard.get_or_insert_with(HashMap::new).insert(win, state);
    }
}

/// Removes stored XDND state when an X11 window is destroyed.
///
/// # Arguments
///
/// - `u64` - Destroyed X11 `Window` XID.
fn linux_x11_remove_xdnd_state(win: u64) {
    if let Some(mut guard) = safe_rwlock_write(&LINUX_X11_XDND_STATES)
        && let Some(map) = guard.as_mut()
    {
        let _: Option<XdndState> = map.remove(&win);
    }
}

/// Forwards an incoming X11 `ClientMessage` into the window's pure-Rust `XdndState` via `LinuxX11XdndHost`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `X11ClientMessageEvent` - Incoming `ClientMessage` event.
/// - `WindowId` - Matching EUV window identifier.
/// - `*mut c_void` - Active X11 `Display*`.
/// - `f32` - Window HiDPI scale factor.
/// - `&mut Vec<WindowEvent>` - Output event queue.
fn linux_x11_handle_xdnd_client_message(
    syms: &LinuxX11Syms,
    cm: X11ClientMessageEvent,
    wid: WindowId,
    display: *mut c_void,
    scale: f32,
    out_events: &mut Vec<WindowEvent>,
) {
    if let Some(mut guard) = safe_rwlock_write(&LINUX_X11_XDND_STATES)
        && let Some(state) = guard
            .as_mut()
            .and_then(|map: &mut HashMap<u64, XdndState>| map.get_mut(&cm.window))
    {
        let mut host: LinuxX11XdndHost<'_> = LinuxX11XdndHost { syms, display };
        state.handle_client_message(
            &mut host,
            XdndClientMessage {
                wid,
                target_window: cm.window,
                message_type: cm.message_type,
                data: cm.data,
                scale,
            },
            out_events,
        );
    }
}

/// Forwards an incoming X11 `SelectionNotify` into the window's pure-Rust `XdndState` via `LinuxX11XdndHost`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `X11SelectionEvent` - Incoming `SelectionNotify` event.
/// - `WindowId` - Matching EUV window identifier.
/// - `*mut c_void` - Active X11 `Display*`.
/// - `&mut Vec<WindowEvent>` - Output event queue.
fn linux_x11_handle_xdnd_selection_notify(
    syms: &LinuxX11Syms,
    sel: X11SelectionEvent,
    wid: WindowId,
    display: *mut c_void,
    out_events: &mut Vec<WindowEvent>,
) {
    if let Some(mut guard) = safe_rwlock_write(&LINUX_X11_XDND_STATES)
        && let Some(state) = guard
            .as_mut()
            .and_then(|map: &mut HashMap<u64, XdndState>| map.get_mut(&sel.requestor))
    {
        let mut host: LinuxX11XdndHost<'_> = LinuxX11XdndHost { syms, display };
        state.handle_selection_notify(
            &mut host,
            XdndSelectionNotice {
                wid,
                requestor: sel.requestor,
                selection: sel.selection,
                target: sel.target,
                property: sel.property,
            },
            out_events,
        );
    }
}

/// Filters a raw X11 event through XIM (`XFilterEvent`) and translates non-filtered events into `WindowEvent`s.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `&mut X11EventRaw` - Raw X11 event read from `XNextEvent`.
/// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
/// - `&mut HashMap<WindowId, LinuxImeWindowState>` - Per-window Linux IME state map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
pub(crate) unsafe fn linux_x11_process_raw_event_with_syms(
    syms: &LinuxX11Syms,
    raw: &mut X11EventRaw,
    windows: &mut HashMap<WindowId, LinuxWindowRecord>,
    ime_windows: &mut HashMap<WindowId, LinuxImeWindowState>,
    out_events: &mut Vec<WindowEvent>,
) {
    if linux_x11_filter_event_with_syms(syms, raw) {
        return;
    }
    let ev_type: i32 = ((raw.pad[0] as u64) & 0xFFFF_FFFF) as i32;
    // SAFETY: Caller guarantees `raw` was initialized by Xlib `XNextEvent` with LP64 union alignment.
    unsafe {
        match ev_type {
            X11_CONFIGURE_NOTIFY => {
                let cfg_ev: X11ConfigureEvent =
                    *(raw as *const X11EventRaw).cast::<X11ConfigureEvent>();
                if let Some((wid, scale, _)) = linux_find_window(cfg_ev.window, windows) {
                    let phys_w: u32 = cfg_ev.width.max(1) as u32;
                    let phys_h: u32 = cfg_ev.height.max(1) as u32;
                    let exact_lw: f32 = ((phys_w as f32) / scale).max(1.0);
                    let exact_lh: f32 = ((phys_h as f32) / scale).max(1.0);
                    let log_w: u32 = exact_lw.round().max(1.0) as u32;
                    let log_h: u32 = exact_lh.round().max(1.0) as u32;
                    if let Some(rec) = windows.get_mut(&wid) {
                        let prev_w: u32 = rec.get_state().get_physical_width();
                        let prev_h: u32 = rec.get_state().get_physical_height();
                        if prev_w != phys_w || prev_h != phys_h {
                            rec.get_mut_config().set_width(log_w);
                            rec.get_mut_config().set_height(log_h);
                            rec.get_mut_state().set_logical_width(exact_lw);
                            rec.get_mut_state().set_logical_height(exact_lh);
                            rec.get_mut_state().set_physical_width(phys_w);
                            rec.get_mut_state().set_physical_height(phys_h);
                            out_events.push(WindowEvent::Resized(wid, log_w, log_h, scale));
                        }
                    }
                }
            }
            X11_EXPOSE => {
                let kb: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if let Some((wid, _, _)) = linux_find_window(kb.window, windows) {
                    out_events.push(WindowEvent::RedrawRequested(wid));
                }
            }
            X11_CLIENT_MESSAGE => {
                let cm: X11ClientMessageEvent =
                    *(raw as *const X11EventRaw).cast::<X11ClientMessageEvent>();
                if let Some((wid, scale, wm_del)) = linux_find_window(cm.window, windows) {
                    if wm_del != 0 && cm.data[0] == wm_del {
                        out_events.push(WindowEvent::CloseRequested(wid));
                    } else {
                        let dpy_ptr: *mut c_void = windows
                            .get(&wid)
                            .map(|rec: &LinuxWindowRecord| rec.get_display() as *mut c_void)
                            .unwrap_or(cm.display);
                        linux_x11_handle_xdnd_client_message(
                            syms, cm, wid, dpy_ptr, scale, out_events,
                        );
                    }
                }
            }
            X11_SELECTION_NOTIFY => {
                let sel: X11SelectionEvent =
                    *(raw as *const X11EventRaw).cast::<X11SelectionEvent>();
                if let Some((wid, _, _)) = linux_find_window(sel.requestor, windows) {
                    let dpy_ptr: *mut c_void = windows
                        .get(&wid)
                        .map(|rec: &LinuxWindowRecord| rec.get_display() as *mut c_void)
                        .unwrap_or(sel.display);
                    linux_x11_handle_xdnd_selection_notify(syms, sel, wid, dpy_ptr, out_events);
                }
            }
            X11_FOCUS_IN | X11_FOCUS_OUT => {
                let kb: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if let Some((wid, _, _)) = linux_find_window(kb.window, windows) {
                    let focused: bool = ev_type == X11_FOCUS_IN;
                    let mut released_lock: Option<usize> = None;
                    if let Some(rec) = windows.get_mut(&wid) {
                        rec.get_mut_state().set_focused(focused);
                        if !focused && rec.get_pointer_locked() {
                            rec.set_pointer_locked(false);
                            released_lock = Some(rec.get_display());
                        }
                    }
                    if let Some(dpy) = released_lock {
                        if dpy != 0 && syms.ungrab_pointer != 0 {
                            let ungrab_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
                                transmute(syms.ungrab_pointer as *const c_void);
                            let _: i32 = ungrab_fn(dpy as *mut c_void, X11_CURRENT_TIME);
                        }
                        out_events.push(WindowEvent::PointerLockChanged(wid, false));
                    }
                    if let Some(ime) = ime_windows.get(&wid)
                        && ime.xic != 0
                    {
                        if focused && syms.set_ic_focus != 0 {
                            let focus_fn: unsafe extern "C" fn(*mut c_void) =
                                transmute(syms.set_ic_focus as *const c_void);
                            focus_fn(ime.xic as *mut c_void);
                        } else if !focused && syms.unset_ic_focus != 0 {
                            let unfocus_fn: unsafe extern "C" fn(*mut c_void) =
                                transmute(syms.unset_ic_focus as *const c_void);
                            unfocus_fn(ime.xic as *mut c_void);
                        }
                    }
                    if !focused {
                        out_events.push(WindowEvent::PointerCancel(wid, 0));
                    }
                    out_events.push(WindowEvent::Focused(wid, focused));
                    let lc_ev: SystemEvent = if focused {
                        SystemEvent::Foreground
                    } else {
                        SystemEvent::Inactive
                    };
                    out_events.push(WindowEvent::System(lc_ev));
                }
            }
            X11_UNMAP_NOTIFY => {
                let kb: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if let Some((wid, _, _)) = linux_find_window(kb.window, windows) {
                    out_events.push(WindowEvent::PointerCancel(wid, 0));
                    out_events.push(WindowEvent::System(SystemEvent::Background));
                }
            }
            X11_MAP_NOTIFY => {
                let kb: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if linux_find_window(kb.window, windows).is_some() {
                    out_events.push(WindowEvent::System(SystemEvent::Foreground));
                }
            }
            X11_DESTROY_NOTIFY => {
                let kb: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                linux_x11_remove_xdnd_state(kb.window);
                if linux_find_window(kb.window, windows).is_some() {
                    out_events.push(WindowEvent::System(SystemEvent::Terminate));
                }
            }
            X11_MOTION_NOTIFY => {
                let mot: X11MotionEvent = *(raw as *const X11EventRaw).cast::<X11MotionEvent>();
                if let Some((wid, scale, _)) = linux_find_window(mot.window, windows) {
                    let lock_state: Option<(bool, (i32, i32), usize, u64)> =
                        windows.get(&wid).map(|rec: &LinuxWindowRecord| {
                            (
                                rec.get_pointer_locked(),
                                rec.get_pointer_lock_center(),
                                rec.get_display(),
                                rec.get_window(),
                            )
                        });
                    if let Some((true, (cx, cy), dpy, win_xid)) = lock_state {
                        if mot.x == cx && mot.y == cy {
                            return;
                        }
                        let raw_dx: f32 = ((mot.x - cx) as f32) / scale;
                        let raw_dy: f32 = ((mot.y - cy) as f32) / scale;
                        linux_x11_warp_pointer_with_syms(syms, dpy, win_xid, cx, cy);
                        let pos: Point = Point::new((cx as f32) / scale, (cy as f32) / scale);
                        let pressed_btn: f32 = if (mot.state & 0x0100) != 0 { 1.0 } else { 0.0 };
                        let mut point_coords: PointerEvent = PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            pos,
                            PointerButton::Primary,
                            pressed_btn,
                            linux_x11_modifiers(mot.state),
                        );
                        point_coords.set_raw_delta(Some(Point::new(raw_dx, raw_dy)));
                        out_events.push(WindowEvent::PointerMove(wid, point_coords));
                    } else {
                        let pos: Point = Point::new((mot.x as f32) / scale, (mot.y as f32) / scale);
                        let pressed_btn: f32 = if (mot.state & 0x0100) != 0 { 1.0 } else { 0.0 };
                        let point_coords: PointerEvent = PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            pos,
                            PointerButton::Primary,
                            pressed_btn,
                            linux_x11_modifiers(mot.state),
                        );
                        out_events.push(WindowEvent::PointerMove(wid, point_coords));
                    }
                }
            }
            X11_BUTTON_PRESS | X11_BUTTON_RELEASE => {
                let button_node: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if let Some((wid, scale, _)) = linux_find_window(button_node.window, windows) {
                    if ev_type == X11_BUTTON_PRESS
                        && (button_node.detail == 4 || button_node.detail == 5)
                    {
                        let step: f32 = if button_node.detail == 4 { -52.0 } else { 52.0 };
                        let delta: Point = if (button_node.state & X11_SHIFT_MASK) != 0 {
                            Point::new(step, 0.0)
                        } else {
                            Point::new(0.0, step)
                        };
                        out_events.push(WindowEvent::Scroll(wid, delta));
                    } else if ev_type == X11_BUTTON_PRESS
                        && (button_node.detail == 6 || button_node.detail == 7)
                    {
                        let dx: f32 = if button_node.detail == 6 { -52.0 } else { 52.0 };
                        out_events.push(WindowEvent::Scroll(wid, Point::new(dx, 0.0)));
                    } else if button_node.detail <= 3 {
                        let button: PointerButton = match button_node.detail {
                            2 => PointerButton::Auxiliary,
                            3 => PointerButton::Secondary,
                            _ => PointerButton::Primary,
                        };
                        let pos: Point = Point::new(
                            (button_node.x as f32) / scale,
                            (button_node.y as f32) / scale,
                        );
                        let pressed: bool = ev_type == X11_BUTTON_PRESS;
                        let pev: PointerEvent = PointerEvent::new(
                            1,
                            PointerDevice::Mouse,
                            pos,
                            button,
                            if pressed { 1.0 } else { 0.0 },
                            linux_x11_modifiers(button_node.state),
                        );
                        if pressed {
                            out_events.push(WindowEvent::PointerDown(wid, pev));
                        } else {
                            out_events.push(WindowEvent::PointerUp(wid, pev));
                        }
                    }
                }
            }
            X11_KEY_PRESS | X11_KEY_RELEASE => {
                let mut key_ev: X11KeyOrButtonEvent =
                    *(raw as *const X11EventRaw).cast::<X11KeyOrButtonEvent>();
                if let Some((wid, _, _)) = linux_find_window(key_ev.window, windows) {
                    let is_press: bool = ev_type == X11_KEY_PRESS;
                    let xic: usize = ime_windows
                        .get(&wid)
                        .map(|ime: &LinuxImeWindowState| ime.xic)
                        .unwrap_or(0);
                    let (keysym, decoded_str, status): (u64, Option<String>, i32) =
                        linux_x11_lookup_utf8_with_syms(syms, xic, &mut key_ev, is_press);
                    if is_press && status == X11_LOOKUP_CHARS {
                        if let Some(text) = decoded_str
                            && text
                                .chars()
                                .all(|char_value: char| !char_value.is_control())
                            && !text.is_empty()
                        {
                            out_events.push(WindowEvent::TextInput(wid, text));
                        }
                        return;
                    }
                    let first_ch: Option<char> = decoded_str
                        .as_deref()
                        .and_then(|text_value: &str| text_value.chars().next());
                    let code: KeyCode = linux_x11_keysym_to_keycode(keysym, first_ch);
                    let mut mods: Modifiers = linux_x11_modifiers(key_ev.state);
                    match keysym {
                        0xFFE1 | 0xFFE2 => {
                            let _: &mut Modifiers = mods.set_shift(is_press);
                        }
                        0xFFE3 | 0xFFE4 => {
                            let _: &mut Modifiers = mods.set_ctrl(is_press);
                        }
                        0xFFE9 | 0xFFEA => {
                            let _: &mut Modifiers = mods.set_alt(is_press);
                        }
                        0xFFEB | 0xFFEC => {
                            let _: &mut Modifiers = mods.set_meta(is_press);
                        }
                        _ => {}
                    }
                    let kev: KeyEvent = KeyEvent::new(code, mods, false);
                    if is_press {
                        if status != X11_LOOKUP_NONE || code != KeyCode::Unknown {
                            out_events.push(WindowEvent::KeyDown(wid, kev));
                        }
                        if !mods.get_ctrl()
                            && !mods.get_meta()
                            && let Some(text) = decoded_str
                            && text
                                .chars()
                                .all(|char_value: char| !char_value.is_control())
                            && !text.is_empty()
                        {
                            out_events.push(WindowEvent::TextInput(wid, text));
                        }
                    } else {
                        out_events.push(WindowEvent::KeyUp(wid, kev));
                    }
                }
            }
            _ => {}
        }
    }
}

/// Drains pending Wayland `xdg_surface.configure` and `xdg_toplevel.close` state transitions from `windows` into `out_events`.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux window records updated in place on resize.
/// - `&mut Vec<WindowEvent>` - Sink receiving translated `CloseRequested` and `Resized` window events.
pub(crate) fn linux_drain_wayland_xdg_events(
    windows: &mut HashMap<WindowId, LinuxWindowRecord>,
    out_events: &mut Vec<WindowEvent>,
) {
    for (&wid, rec) in windows.iter_mut() {
        if !rec.get_is_wayland() {
            continue;
        }
        let (close_now, configured_dims): (bool, Option<(u32, u32)>) = {
            let LinuxWindowRecord { xdg_state, .. } = rec;
            if let Some(st) = xdg_state.as_ref() {
                let closing: bool = st.close_requested.swap(false, Ordering::AcqRel);
                let dims: Option<(u32, u32)> = if st.configure_ready.swap(false, Ordering::AcqRel) {
                    let w: u32 = st.pending_width.load(Ordering::Acquire);
                    let h: u32 = st.pending_height.load(Ordering::Acquire);
                    if w > 0 && h > 0 { Some((w, h)) } else { None }
                } else {
                    None
                };
                (closing, dims)
            } else {
                (false, None)
            }
        };
        if close_now {
            out_events.push(WindowEvent::CloseRequested(wid));
        }
        if let Some((log_w, log_h)) = configured_dims {
            let scale: f32 = clamp_viewport_scale(rec.get_state().get_scale_factor());
            let prev_w: u32 = rec.get_state().get_logical_width().round().max(1.0) as u32;
            let prev_h: u32 = rec.get_state().get_logical_height().round().max(1.0) as u32;
            if log_w != prev_w || log_h != prev_h {
                let phys_w: u32 = compute_lossless_physical_dim(f64::from(log_w), scale);
                let phys_h: u32 = compute_lossless_physical_dim(f64::from(log_h), scale);
                rec.get_mut_config().set_width(log_w);
                rec.get_mut_config().set_height(log_h);
                rec.get_mut_state().set_logical_width(log_w as f32);
                rec.get_mut_state().set_logical_height(log_h as f32);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                out_events.push(WindowEvent::Resized(wid, log_w, log_h, scale));
            }
        }
    }
}

/// Pumps all queued X11 and Wayland events non-blockingly using cached symbols (zero per-frame `dlsym`).
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
/// - `&mut HashMap<WindowId, LinuxImeWindowState>` - Per-window Linux IME state map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
pub(crate) fn linux_x11_pump_events(
    windows: &mut HashMap<WindowId, LinuxWindowRecord>,
    ime_windows: &mut HashMap<WindowId, LinuxImeWindowState>,
    out_events: &mut Vec<WindowEvent>,
) {
    if windows.is_empty() {
        return;
    }
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl.display_dispatch_pending != 0 {
        let mut wl_displays: Vec<usize> = Vec::new();
        for rec in windows.values() {
            if rec.get_is_wayland()
                && rec.get_display() != 0
                && !wl_displays.contains(&rec.get_display())
            {
                wl_displays.push(rec.get_display());
            }
        }
        // SAFETY: Non-blocking `wl_display_dispatch_pending` on live Wayland displays.
        unsafe {
            let wl_dispatch_pending: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(wl.display_dispatch_pending as *const c_void);
            for disp in wl_displays.into_iter() {
                let _: i32 = wl_dispatch_pending(disp as *mut c_void);
            }
        }
    }
    linux_drain_wayland_xdg_events(windows, out_events);
    WaylandImeWire::from_wayland_syms(wl).drain_events(windows, ime_windows, out_events);
    let syms: &LinuxX11Syms = linux_x11_syms();
    if syms.pending == 0 || syms.next_event == 0 {
        return;
    }
    let displays: Vec<usize> = {
        let mut seen: Vec<usize> = Vec::new();
        for rec in windows.values() {
            if !rec.get_is_wayland() && rec.get_display() != 0 && !seen.contains(&rec.get_display())
            {
                seen.push(rec.get_display());
            }
        }
        seen
    };
    // SAFETY: Standard Xlib non-blocking event loop using cached function pointers.
    unsafe {
        let x_pending: unsafe extern "C" fn(*mut c_void) -> i32 =
            transmute(syms.pending as *const c_void);
        let x_next: unsafe extern "C" fn(*mut c_void, *mut X11EventRaw) -> i32 =
            transmute(syms.next_event as *const c_void);
        for disp_addr in displays.into_iter() {
            let disp: *mut c_void = disp_addr as *mut c_void;
            let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
            while x_pending(disp) > 0 {
                let _: i32 = x_next(disp, &mut raw);
                linux_x11_process_raw_event_with_syms(
                    syms,
                    &mut raw,
                    windows,
                    ime_windows,
                    out_events,
                );
            }
        }
    }
}

/// Blocks via POSIX `poll(display_fd, wakeup_pipe)` with zero CPU usage until a Wayland/X11 event or wakeup pipe signal arrives, then drains all pending events.
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
/// - `&mut HashMap<WindowId, LinuxImeWindowState>` - Per-window Linux IME state map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
/// - `i32` - Optional non-blocking wakeup pipe read descriptor (`-1` when unavailable).
pub(crate) fn linux_x11_wait_events(
    windows: &mut HashMap<WindowId, LinuxWindowRecord>,
    ime_windows: &mut HashMap<WindowId, LinuxImeWindowState>,
    out_events: &mut Vec<WindowEvent>,
    wake_read_fd: i32,
) {
    linux_x11_wait_events_timeout(windows, ime_windows, out_events, wake_read_fd, -1);
}

/// Blocks on Wayland/X11 socket and wakeup pipe until an event arrives or `timeout_ms` elapses (`-1` blocks indefinitely).
///
/// # Arguments
///
/// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
/// - `&mut HashMap<WindowId, LinuxImeWindowState>` - Per-window Linux IME state map.
/// - `&mut Vec<WindowEvent>` - Event sink receiving translated window events.
/// - `i32` - Optional non-blocking wakeup pipe read descriptor (`-1` when unavailable).
/// - `i32` - Maximum wait duration in milliseconds (`-1` for infinite wait).
pub(crate) fn linux_x11_wait_events_timeout(
    windows: &mut HashMap<WindowId, LinuxWindowRecord>,
    ime_windows: &mut HashMap<WindowId, LinuxImeWindowState>,
    out_events: &mut Vec<WindowEvent>,
    wake_read_fd: i32,
    timeout_ms: i32,
) {
    if windows.is_empty() {
        return;
    }
    if let Some(wl_disp) = windows
        .values()
        .find(|rec: &&LinuxWindowRecord| rec.get_is_wayland() && rec.get_display() != 0)
        .map(LinuxWindowRecord::get_display)
    {
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if wl.display_get_fd != 0
            && wl.display_prepare_read != 0
            && wl.display_read_events != 0
            && wl.display_cancel_read != 0
            && wl.display_dispatch_pending != 0
        {
            // SAFETY: Canonical race-free Wayland `wl_display_prepare_read` + `poll(wl_fd, wake_fd)` wait.
            unsafe {
                let get_fd: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_get_fd as *const c_void);
                let prepare_read: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_prepare_read as *const c_void);
                let read_events: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_read_events as *const c_void);
                let cancel_read: unsafe extern "C" fn(*mut c_void) =
                    transmute(wl.display_cancel_read as *const c_void);
                let dispatch_pending: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_dispatch_pending as *const c_void);
                let dpy_ptr: *mut c_void = wl_disp as *mut c_void;
                while prepare_read(dpy_ptr) != 0 {
                    let _: i32 = dispatch_pending(dpy_ptr);
                }
                if wl.display_flush != 0 {
                    let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                        transmute(wl.display_flush as *const c_void);
                    let _: i32 = flush_fn(dpy_ptr);
                }
                let wl_fd: i32 = get_fd(dpy_ptr);
                let mut fds: [LinuxPollFd; 2] = [
                    LinuxPollFd {
                        fd: wl_fd,
                        events: LINUX_POLLIN,
                        revents: 0,
                    },
                    LinuxPollFd {
                        fd: wake_read_fd,
                        events: LINUX_POLLIN,
                        revents: 0,
                    },
                ];
                let nfds: usize = if wake_read_fd >= 0 { 2 } else { 1 };
                let ready: i32 = poll(fds.as_mut_ptr().cast::<c_void>(), nfds, timeout_ms);
                if ready > 0 && (fds[0].revents & LINUX_POLLIN) != 0 {
                    let _: i32 = read_events(dpy_ptr);
                    let _: i32 = dispatch_pending(dpy_ptr);
                } else {
                    cancel_read(dpy_ptr);
                }
                if nfds == 2 && (fds[1].revents & LINUX_POLLIN) != 0 {
                    linux_drain_wake_pipe(wake_read_fd);
                }
            }
            linux_drain_wayland_xdg_events(windows, out_events);
            WaylandImeWire::from_wayland_syms(wl).drain_events(windows, ime_windows, out_events);
            return;
        }
        if wl.display_dispatch != 0 {
            // SAFETY: Fallback blocking Wayland `wl_display_dispatch` on live `wl_display*`.
            unsafe {
                let wl_dispatch: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_dispatch as *const c_void);
                let _: i32 = wl_dispatch(wl_disp as *mut c_void);
            }
            linux_drain_wayland_xdg_events(windows, out_events);
            WaylandImeWire::from_wayland_syms(wl).drain_events(windows, ime_windows, out_events);
        }
        return;
    }
    let first_disp: usize = windows
        .values()
        .find(|rec: &&LinuxWindowRecord| !rec.get_is_wayland() && rec.get_display() != 0)
        .map(LinuxWindowRecord::get_display)
        .unwrap_or(0);
    if first_disp == 0 {
        return;
    }
    let syms: &LinuxX11Syms = linux_x11_syms();
    if syms.connection_number != 0 && syms.pending != 0 {
        // SAFETY: Standard Xlib socket `poll(XConnectionNumber(disp), wake_read_fd)` blocking wait.
        unsafe {
            let x_pending: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.pending as *const c_void);
            let x_conn_fd: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.connection_number as *const c_void);
            let dpy_ptr: *mut c_void = first_disp as *mut c_void;
            if x_pending(dpy_ptr) == 0 {
                if syms.flush != 0 {
                    let x_flush: unsafe extern "C" fn(*mut c_void) -> i32 =
                        transmute(syms.flush as *const c_void);
                    let _: i32 = x_flush(dpy_ptr);
                }
                let x_fd: i32 = x_conn_fd(dpy_ptr);
                let mut fds: [LinuxPollFd; 2] = [
                    LinuxPollFd {
                        fd: x_fd,
                        events: LINUX_POLLIN,
                        revents: 0,
                    },
                    LinuxPollFd {
                        fd: wake_read_fd,
                        events: LINUX_POLLIN,
                        revents: 0,
                    },
                ];
                let nfds: usize = if wake_read_fd >= 0 { 2 } else { 1 };
                let _: i32 = poll(fds.as_mut_ptr().cast::<c_void>(), nfds, timeout_ms);
                if nfds == 2 && (fds[1].revents & LINUX_POLLIN) != 0 {
                    linux_drain_wake_pipe(wake_read_fd);
                }
            }
        }
        linux_x11_pump_events(windows, ime_windows, out_events);
        return;
    }
    if syms.next_event == 0 {
        return;
    }
    // SAFETY: Fallback blocking Xlib `XNextEvent` wait on active `Display*`.
    unsafe {
        let x_next: unsafe extern "C" fn(*mut c_void, *mut X11EventRaw) -> i32 =
            transmute(syms.next_event as *const c_void);
        let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
        let _: i32 = x_next(first_disp as *mut c_void, &mut raw);
        linux_x11_process_raw_event_with_syms(syms, &mut raw, windows, ime_windows, out_events);
    }
    linux_x11_pump_events(windows, ime_windows, out_events);
}

/// Disconnects a Wayland display handle cleanly via cached `wl_display_disconnect`.
///
/// # Arguments
///
/// - `usize` - Active `wl_display*`.
pub(crate) fn linux_wayland_disconnect(display: usize) {
    if display == 0 {
        return;
    }
    let wl: &LinuxWaylandSyms = linux_wayland_syms();
    if wl.display_disconnect == 0 {
        return;
    }
    // SAFETY: Disconnects a live `wl_display*` returned by `wl_display_connect`.
    unsafe {
        let disconnect: unsafe extern "C" fn(*mut c_void) =
            transmute(wl.display_disconnect as *const c_void);
        disconnect(display as *mut c_void);
    }
}

/// Updates an X11 window title via cached `XStoreName`.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `&str` - New title.
pub(crate) fn linux_x11_set_title(display: usize, window: u64, title: &str) {
    let syms: &LinuxX11Syms = linux_x11_syms();
    if display == 0 || window == 0 || syms.store_name == 0 {
        return;
    }
    if let Ok(c_title) = CString::new(title) {
        // SAFETY: Valid `XStoreName` ABI call with live `CString`.
        unsafe {
            let func: unsafe extern "C" fn(*mut c_void, u64, *const c_char) -> i32 =
                transmute(syms.store_name as *const c_void);
            let _: i32 = func(display as *mut c_void, window, c_title.as_ptr());
        }
    }
}

/// Resizes an X11 window via cached `XResizeWindow`.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `u32` - Width.
/// - `u32` - Height.
pub(crate) fn linux_x11_resize(display: usize, window: u64, width: u32, height: u32) {
    let syms: &LinuxX11Syms = linux_x11_syms();
    if display == 0 || window == 0 || syms.resize_window == 0 {
        return;
    }
    // SAFETY: Valid `XResizeWindow` ABI call.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, u64, u32, u32) -> i32 =
            transmute(syms.resize_window as *const c_void);
        let _: i32 = func(display as *mut c_void, window, width.max(1), height.max(1));
    }
}

/// Destroys an X11 window via cached `XDestroyWindow`.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
pub(crate) fn linux_x11_destroy(display: usize, window: u64) {
    let syms: &LinuxX11Syms = linux_x11_syms();
    if display == 0 || window == 0 || syms.destroy_window == 0 {
        return;
    }
    // SAFETY: Valid `XDestroyWindow` ABI call.
    unsafe {
        let func: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
            transmute(syms.destroy_window as *const c_void);
        let _: i32 = func(display as *mut c_void, window);
    }
}

/// Maps a [`CursorIcon`] to its standard X11 cursor font glyph ID (`None` resets via `XUndefineCursor`).
///
/// # Arguments
///
/// - `CursorIcon` - Requested EUV cursor icon.
///
/// # Returns
///
/// - `Option<u32>` - X11 `XC_*` glyph index, or `None` for the inherited default pointer.
#[must_use]
pub(crate) const fn linux_x11_cursor_shape(cursor: CursorIcon) -> Option<u32> {
    match cursor {
        CursorIcon::Default => None,
        CursorIcon::Pointer => Some(X11_XC_HAND2),
        CursorIcon::Text => Some(X11_XC_XTERM),
        CursorIcon::Crosshair => Some(X11_XC_CROSSHAIR),
        CursorIcon::Move | CursorIcon::Grabbing => Some(X11_XC_FLEUR),
        CursorIcon::Grab => Some(X11_XC_HAND1),
        CursorIcon::NotAllowed => Some(X11_XC_CIRCLE),
        CursorIcon::EwResize | CursorIcon::ColResize => Some(X11_XC_SB_H_DOUBLE_ARROW),
        CursorIcon::NsResize | CursorIcon::RowResize => Some(X11_XC_SB_V_DOUBLE_ARROW),
        CursorIcon::EResize => Some(X11_XC_RIGHT_SIDE),
        CursorIcon::WResize => Some(X11_XC_LEFT_SIDE),
    }
}

/// Warps the X11 pointer to window-relative coordinates `(dest_x, dest_y)` using a resolved `LinuxX11Syms` table.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `usize` - Raw X11 `Display*` pointer.
/// - `u64` - Target X11 `Window` XID.
/// - `i32` - Destination window-relative X pixel coordinate.
/// - `i32` - Destination window-relative Y pixel coordinate.
pub(crate) fn linux_x11_warp_pointer_with_syms(
    syms: &LinuxX11Syms,
    display: usize,
    window: u64,
    dest_x: i32,
    dest_y: i32,
) {
    if display == 0 || window == 0 || syms.warp_pointer == 0 {
        return;
    }
    // SAFETY: `syms.warp_pointer` and `syms.flush` are valid `libX11.so.6` function pointers for `display`.
    unsafe {
        let warp_fn: unsafe extern "C" fn(
            *mut c_void,
            u64,
            u64,
            i32,
            i32,
            u32,
            u32,
            i32,
            i32,
        ) -> i32 = transmute(syms.warp_pointer as *const c_void);
        let _: i32 = warp_fn(
            display as *mut c_void,
            0,
            window,
            0,
            0,
            0,
            0,
            dest_x,
            dest_y,
        );
        if syms.flush != 0 {
            let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = flush_fn(display as *mut c_void);
        }
    }
}

/// Acquires or releases an X11 pointer grab (`XGrabPointer` / `XUngrabPointer`) and warps the pointer to window center for relative mouse look.
///
/// # Arguments
///
/// - `usize` - Raw X11 `Display*` pointer.
/// - `u64` - Target X11 `Window` XID.
/// - `u32` - Current physical window width in pixels.
/// - `u32` - Current physical window height in pixels.
/// - `bool` - `true` to grab and center the pointer; `false` to ungrab.
///
/// # Returns
///
/// - `(bool, (i32, i32))` - Resulting pointer-lock status and window-relative warp center `(cx, cy)`.
pub(crate) fn linux_x11_set_pointer_lock(
    display: usize,
    window: u64,
    width: u32,
    height: u32,
    locked: bool,
) -> (bool, (i32, i32)) {
    let syms: &LinuxX11Syms = linux_x11_syms();
    let cx: i32 = (width.max(2) / 2) as i32;
    let cy: i32 = (height.max(2) / 2) as i32;
    if display == 0 || window == 0 {
        return (false, (cx, cy));
    }
    // SAFETY: Valid dynamically loaded `libX11.so.6` symbols called with live `Display*` and `Window`.
    unsafe {
        if locked {
            if syms.grab_pointer == 0 {
                return (false, (cx, cy));
            }
            let grab_fn: unsafe extern "C" fn(
                *mut c_void,
                u64,
                i32,
                u32,
                i32,
                i32,
                u64,
                u64,
                u64,
            ) -> i32 = transmute(syms.grab_pointer as *const c_void);
            let status: i32 = grab_fn(
                display as *mut c_void,
                window,
                1,
                X11_POINTER_GRAB_MASK,
                X11_GRAB_MODE_ASYNC,
                X11_GRAB_MODE_ASYNC,
                window,
                0,
                X11_CURRENT_TIME,
            );
            if status == 0 {
                linux_x11_warp_pointer_with_syms(syms, display, window, cx, cy);
                return (true, (cx, cy));
            }
            (false, (cx, cy))
        } else {
            if syms.ungrab_pointer != 0 {
                let ungrab_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
                    transmute(syms.ungrab_pointer as *const c_void);
                let _: i32 = ungrab_fn(display as *mut c_void, X11_CURRENT_TIME);
            }
            if syms.flush != 0 {
                let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(syms.flush as *const c_void);
                let _: i32 = flush_fn(display as *mut c_void);
            }
            (false, (cx, cy))
        }
    }
}

/// Converts an sRGB `Color` into a packed X11 TrueColor pixel value for visual `depth`.
///
/// # Arguments
///
/// - `Color` - Source sRGB color.
/// - `u32` - X11 visual depth in bits (`15`, `16`, `24`, or `32`).
///
/// # Returns
///
/// - `u64` - Packed X11 pixel word suitable for `XCreateSimpleWindow` and `XSetWindowBackground`.
#[must_use]
pub(crate) fn linux_x11_color_to_pixel(color: Color, depth: u32) -> u64 {
    let red: u64 = u64::from(color.get_red());
    let green: u64 = u64::from(color.get_green());
    let blue: u64 = u64::from(color.get_blue());
    let alpha: u64 = u64::from(color.get_alpha());
    if depth >= 32 {
        (alpha << 24) | (red << 16) | (green << 8) | blue
    } else if depth == 16 {
        ((red >> 3) << 11) | ((green >> 2) << 5) | (blue >> 3)
    } else if depth == 15 {
        ((red >> 3) << 10) | ((green >> 3) << 5) | (blue >> 3)
    } else {
        (red << 16) | (green << 8) | blue
    }
}

/// Resolves the initial X11 cold-start window background color from `config` and detected `system_theme`.
///
/// # Arguments
///
/// - `&WindowConfig` - Declarative window creation configuration.
/// - `ThemeMode` - Detected host Linux desktop appearance mode.
///
/// # Returns
///
/// - `Color` - Opaque initial dark or light backing color eliminating black/white creation flashes.
#[must_use]
pub(crate) fn linux_initial_window_bg_color(
    config: &WindowConfig,
    system_theme: ThemeMode,
) -> Color {
    let is_dark: bool = match config.preferred_theme_value() {
        Some(ThemeMode::Dark) => true,
        Some(ThemeMode::Light) => false,
        None => system_theme == ThemeMode::Dark,
    };
    if is_dark {
        LINUX_INIT_BG_DARK
    } else {
        LINUX_INIT_BG_LIGHT
    }
}

/// Synchronizes an X11 window's backing pixel color using supplied `syms`, clearing only when `clear_unrevealed` is true.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `Color` - Effective opaque theme or root background color.
/// - `u32` - X11 visual depth in bits (`24` or `32`).
/// - `bool` - When `true`, issues `XClearWindow` because the window has not yet presented a frame.
pub(crate) fn linux_x11_set_window_background_with_syms(
    syms: &LinuxX11Syms,
    display: usize,
    window: u64,
    color: Color,
    depth: u32,
    clear_unrevealed: bool,
) {
    if display == 0 || window == 0 || syms.set_window_background == 0 {
        return;
    }
    let dpy: *mut c_void = display as *mut c_void;
    let pixel: u64 = linux_x11_color_to_pixel(color, depth);
    // SAFETY: Valid `XSetWindowBackground(Display*, Window, unsigned long)` call on an open X11 display.
    unsafe {
        let set_bg_fn: unsafe extern "C" fn(*mut c_void, u64, u64) -> i32 =
            transmute(syms.set_window_background as *const c_void);
        let _: i32 = set_bg_fn(dpy, window, pixel);
    }
    if clear_unrevealed && syms.clear_window != 0 {
        // SAFETY: Valid `XClearWindow(Display*, Window)` call on an unrevealed X11 window.
        unsafe {
            let clear_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
                transmute(syms.clear_window as *const c_void);
            let _: i32 = clear_fn(dpy, window);
        }
    }
    if syms.flush != 0 {
        // SAFETY: Valid `XFlush(Display*)` call.
        unsafe {
            let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = flush_fn(dpy);
        }
    }
}

/// Synchronizes an X11 window's backing pixel color via the cached process-wide `libX11.so.6` symbol table.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `Color` - Effective opaque theme or root background color.
/// - `u32` - X11 visual depth in bits (`24` or `32`).
/// - `bool` - When `true`, issues `XClearWindow` because the window has not yet presented a frame.
pub(crate) fn linux_x11_set_window_background(
    display: usize,
    window: u64,
    color: Color,
    depth: u32,
    clear_unrevealed: bool,
) {
    linux_x11_set_window_background_with_syms(
        linux_x11_syms(),
        display,
        window,
        color,
        depth,
        clear_unrevealed,
    );
}

/// Raises an X11 window to the top of the window stack using supplied `syms`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
pub(crate) fn linux_x11_raise_window_with_syms(syms: &LinuxX11Syms, display: usize, window: u64) {
    if display == 0 || window == 0 || syms.raise_window == 0 {
        return;
    }
    let dpy: *mut c_void = display as *mut c_void;
    // SAFETY: Valid `XRaiseWindow(Display*, Window)` call on an open X11 display.
    unsafe {
        let raise_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
            transmute(syms.raise_window as *const c_void);
        let _: i32 = raise_fn(dpy, window);
    }
    if syms.flush != 0 {
        // SAFETY: Valid `XFlush(Display*)` call.
        unsafe {
            let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = flush_fn(dpy);
        }
    }
}

/// Raises an X11 window to the top of the window stack via the process-wide cached `libX11.so.6` symbol table.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
pub(crate) fn linux_x11_raise_window(display: usize, window: u64) {
    linux_x11_raise_window_with_syms(linux_x11_syms(), display, window);
}

/// Applies `cursor` to an X11 window via cached `XCreateFontCursor` / `XDefineCursor` / `XUndefineCursor`.
///
/// # Arguments
///
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `CursorIcon` - Target cursor icon.
pub(crate) fn linux_x11_set_cursor(display: usize, window: u64, cursor: CursorIcon) {
    linux_x11_set_cursor_with_syms(linux_x11_syms(), display, window, cursor);
}

/// Applies `cursor` to an X11 window using the supplied dynamic symbol table `syms`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `usize` - X11 `Display*`.
/// - `u64` - X11 `Window`.
/// - `CursorIcon` - Target cursor icon.
pub(crate) fn linux_x11_set_cursor_with_syms(
    syms: &LinuxX11Syms,
    display: usize,
    window: u64,
    cursor: CursorIcon,
) {
    if display == 0 || window == 0 {
        return;
    }
    let dpy: *mut c_void = display as *mut c_void;
    match linux_x11_cursor_shape(cursor) {
        None => {
            if syms.undefine_cursor != 0 {
                // SAFETY: Valid `XUndefineCursor(Display*, Window)` call on open X11 display.
                unsafe {
                    let undef_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
                        transmute(syms.undefine_cursor as *const c_void);
                    let _: i32 = undef_fn(dpy, window);
                }
            }
        }
        Some(shape) => {
            if syms.create_font_cursor != 0 && syms.define_cursor != 0 {
                // SAFETY: Valid X11 cursor lifecycle (`XCreateFontCursor` -> `XDefineCursor` -> `XFreeCursor`).
                unsafe {
                    let create_fn: unsafe extern "C" fn(*mut c_void, u32) -> u64 =
                        transmute(syms.create_font_cursor as *const c_void);
                    let define_fn: unsafe extern "C" fn(*mut c_void, u64, u64) -> i32 =
                        transmute(syms.define_cursor as *const c_void);
                    let xid: u64 = create_fn(dpy, shape);
                    if xid != 0 {
                        let _: i32 = define_fn(dpy, window, xid);
                        if syms.free_cursor != 0 {
                            let free_fn: unsafe extern "C" fn(*mut c_void, u64) -> i32 =
                                transmute(syms.free_cursor as *const c_void);
                            let _: i32 = free_fn(dpy, xid);
                        }
                    }
                }
            }
        }
    }
    if syms.flush != 0 {
        // SAFETY: Valid `XFlush(Display*)` call.
        unsafe {
            let flush_fn: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(syms.flush as *const c_void);
            let _: i32 = flush_fn(dpy);
        }
    }
}

/// Locks the pinned `RwLock<WaylandImeState>` behind `data` and invokes `func` when non-null.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `Func` - State mutation callback.
pub(crate) unsafe fn wl_ime_with_state<Func>(data: WlPtr, func: Func)
where
    Func: FnOnce(&mut WaylandImeState),
{
    if !data.is_null() {
        // SAFETY: `data` points to the pinned `Arc<RwLock<WaylandImeState>>`.
        let lock: &RwLock<WaylandImeState> = unsafe { &*data.cast::<RwLock<WaylandImeState>>() };
        if let Some(mut g) = safe_rwlock_write(lock) {
            func(&mut g);
        }
    }
}

/// Decodes a nullable UTF-8 Wayland C string pointer into `Option<String>`.
///
/// # Arguments
///
/// - `WlStr` - Nullable C string pointer from `libwayland-client`.
///
/// # Returns
///
/// - `Option<String>` - Owned UTF-8 string when non-null.
unsafe fn wl_cstr_opt(t: WlStr) -> Option<String> {
    // SAFETY: Caller guarantees non-null `t` is a valid null-terminated C string.
    (!t.is_null()).then(|| unsafe { CStr::from_ptr(t) }.to_string_lossy().into_owned())
}

/// Wayland `wl_seat.capabilities` callback binding or releasing `wl_keyboard`.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `wl_seat*` proxy.
/// - `u32` - Bitmask of advertised seat capabilities.
pub(crate) unsafe extern "C" fn wl_seat_caps(d: WlPtr, s: WlPtr, c: u32) {
    // SAFETY: Forwards live `wl_seat.capabilities` arguments with process Wayland symbols.
    unsafe {
        WaylandImeWire::from_wayland_syms(linux_wayland_syms()).seat_caps(d, s, c);
    }
}

/// Wayland `wl_seat.name` callback (informational no-op).
///
/// # Arguments
///
/// - `WlPtr` - Listener userdata.
/// - `WlPtr` - Active `wl_seat*` proxy.
/// - `WlStr` - Seat name string.
pub(crate) unsafe extern "C" fn wl_seat_name(_d: WlPtr, _s: WlPtr, _n: WlStr) {}

/// Wayland `wl_keyboard.keymap` callback closing the compositor-supplied keymap FD.
///
/// # Arguments
///
/// - `WlPtr` - Listener userdata.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `u32` - Keymap format.
/// - `i32` - Keymap shared-memory file descriptor.
/// - `u32` - Keymap size in bytes.
pub(crate) unsafe extern "C" fn wl_kbd_keymap(_d: WlPtr, _k: WlPtr, _f: u32, fd: i32, _sz: u32) {
    if fd >= 0 {
        // SAFETY: Compositor transfers ownership of `fd` to the client in `wl_keyboard.keymap`.
        unsafe {
            let _: i32 = close(fd);
        }
    }
}

/// Wayland `wl_keyboard.enter` callback recording active keyboard focus.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `u32` - Enter serial.
/// - `WlPtr` - Focused `wl_surface*`.
/// - `WlPtr` - Pressed keys `wl_array*`.
pub(crate) unsafe extern "C" fn wl_kbd_enter(d: WlPtr, _k: WlPtr, _s: u32, _f: WlPtr, _a: WlPtr) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| st.keyboard_focused = true);
    }
}

/// Wayland `wl_keyboard.leave` callback clearing active keyboard focus.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `u32` - Leave serial.
/// - `WlPtr` - Unfocused `wl_surface*`.
pub(crate) unsafe extern "C" fn wl_kbd_leave(d: WlPtr, _k: WlPtr, _s: u32, _f: WlPtr) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| st.keyboard_focused = false);
    }
}

/// Wayland `wl_keyboard.key` callback (text commits arrive via `zwp_text_input_v3`).
///
/// # Arguments
///
/// - `WlPtr` - Listener userdata.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `u32` - Event serial.
/// - `u32` - Timestamp in milliseconds.
/// - `u32` - Evdev keycode.
/// - `u32` - Key state.
pub(crate) unsafe extern "C" fn wl_kbd_key(
    _d: WlPtr,
    _k: WlPtr,
    _s: u32,
    _t: u32,
    _c: u32,
    _v: u32,
) {
}

/// Wayland `wl_keyboard.modifiers` callback recording depressed modifier state.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `u32` - Event serial.
/// - `u32` - Depressed modifier bitmask.
/// - `u32` - Latched modifier bitmask.
/// - `u32` - Locked modifier bitmask.
/// - `u32` - Active XKB layout group.
pub(crate) unsafe extern "C" fn wl_kbd_mods(
    d: WlPtr,
    _k: WlPtr,
    _s: u32,
    m: u32,
    _l: u32,
    _x: u32,
    _g: u32,
) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| st.keyboard_mods_depressed = m);
    }
}

/// Wayland `wl_keyboard.repeat_info` callback recording repeat rate and delay.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `wl_keyboard*` proxy.
/// - `i32` - Key repeat rate in characters per second.
/// - `i32` - Key repeat delay in milliseconds.
pub(crate) unsafe extern "C" fn wl_kbd_repeat(d: WlPtr, _k: WlPtr, r: i32, dl: i32) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| {
            (st.keyboard_repeat_rate, st.keyboard_repeat_delay) = (r, dl)
        });
    }
}

/// Wayland `zwp_text_input_v3.enter` callback marking the surface active for IME input.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `WlPtr` - Entered `wl_surface*`.
pub(crate) unsafe extern "C" fn wl_ti_enter(d: WlPtr, _t: WlPtr, _s: WlPtr) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, WaylandImeState::on_enter);
    }
}

/// Wayland `zwp_text_input_v3.leave` callback clearing active pre-edit and pending IME state.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `WlPtr` - Left `wl_surface*`.
pub(crate) unsafe extern "C" fn wl_ti_leave(d: WlPtr, _t: WlPtr, _s: WlPtr) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, WaylandImeState::on_leave);
    }
}

/// Wayland `zwp_text_input_v3.preedit_string` callback buffering composition text until `done(serial)`.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `WlStr` - Nullable UTF-8 pre-edit string.
/// - `i32` - UTF-8 byte start of cursor inside pre-edit (`-1` hides cursor).
/// - `i32` - UTF-8 byte end of cursor inside pre-edit (`-1` hides cursor).
pub(crate) unsafe extern "C" fn wl_ti_preedit(d: WlPtr, _t: WlPtr, s: WlStr, b: i32, e: i32) {
    // SAFETY: `d` and nullable `s` are supplied by `libwayland-client`.
    unsafe {
        let txt: Option<String> = wl_cstr_opt(s);
        wl_ime_with_state(d, |st: &mut WaylandImeState| {
            st.on_preedit_string(txt, b, e)
        });
    }
}

/// Wayland `zwp_text_input_v3.commit_string` callback buffering committed text until `done(serial)`.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `WlStr` - Nullable UTF-8 committed string.
pub(crate) unsafe extern "C" fn wl_ti_commit(d: WlPtr, _t: WlPtr, s: WlStr) {
    // SAFETY: `d` and nullable `s` are supplied by `libwayland-client`.
    unsafe {
        let txt: Option<String> = wl_cstr_opt(s);
        wl_ime_with_state(d, |st: &mut WaylandImeState| st.on_commit_string(txt));
    }
}

/// Wayland `zwp_text_input_v3.delete_surrounding_text` callback buffering byte deletion ranges.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `u32` - UTF-8 byte count before cursor to delete.
/// - `u32` - UTF-8 byte count after cursor to delete.
pub(crate) unsafe extern "C" fn wl_ti_delete(d: WlPtr, _t: WlPtr, b: u32, a: u32) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| {
            st.on_delete_surrounding_text(b, a)
        });
    }
}

/// Wayland `zwp_text_input_v3.done` callback atomically applying buffered IME events.
///
/// # Arguments
///
/// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
/// - `WlPtr` - Active `zwp_text_input_v3*` proxy.
/// - `u32` - Compositor commit serial echoed back to the client.
pub(crate) unsafe extern "C" fn wl_ti_done(d: WlPtr, _t: WlPtr, s: u32) {
    // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` when non-null.
    unsafe {
        wl_ime_with_state(d, |st: &mut WaylandImeState| st.on_done(s));
    }
}

/// Initializes POSIX `LC_CTYPE` from the user environment for X11 XIM without altering `LC_NUMERIC`.
pub(crate) fn linux_x11_init_locale() {
    // SAFETY: `LINUX_C_EMPTY` is a static null-terminated C string; `LINUX_LC_CTYPE` updates only `LC_CTYPE`.
    unsafe {
        let _: *const c_char = setlocale(LINUX_LC_CTYPE, LINUX_C_EMPTY.as_ptr().cast());
    }
}

/// Allocates an `XVaNestedList` holding `XNSpotLocation` when `XVaCreateNestedList` is available.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `&mut X11Point` - Target X11 caret spot coordinate.
///
/// # Returns
///
/// - `*mut c_void` - Allocated nested list pointer or null.
pub(crate) unsafe fn x11_va_spot(syms: &LinuxX11Syms, spot: &mut X11Point) -> *mut c_void {
    if syms.va_create_nested_list == 0 {
        return null_mut();
    }
    // SAFETY: Invokes `XVaCreateNestedList` with null-terminated attribute name and null sentinel.
    unsafe {
        let f: X11VaListFn = transmute(syms.va_create_nested_list as *const c_void);
        f(
            0,
            XIM_XN_SPOT_LOCATION.as_ptr().cast::<c_char>(),
            spot as *mut X11Point,
            null::<c_void>(),
        )
    }
}

/// Frees an Xlib heap allocation via `XFree` when non-null.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `*mut c_void` - Pointer returned by Xlib (`null` ignored).
pub(crate) unsafe fn x11_free_ptr(syms: &LinuxX11Syms, ptr: *mut c_void) {
    if !ptr.is_null() && syms.free != 0 {
        // SAFETY: Releases a live Xlib heap allocation via `XFree`.
        unsafe {
            let f: IntPtrFn = transmute(syms.free as *const c_void);
            let _: i32 = f(ptr);
        }
    }
}

/// Invokes `XFilterEvent(ev, 0)` so XIM/IBus/Fcitx5 can intercept dead keys and active compositions.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `&mut X11EventRaw` - Raw X11 event dequeued from `XNextEvent`.
///
/// # Returns
///
/// - `bool` - `true` when the input method consumed `raw` and dispatch must skip it.
#[must_use]
pub(crate) fn linux_x11_filter_event_with_syms(syms: &LinuxX11Syms, raw: &mut X11EventRaw) -> bool {
    if syms.filter_event == 0 {
        return false;
    }
    // SAFETY: Standard `XFilterEvent(XEvent*, Window)` call with `None` (`0`) target window.
    unsafe {
        let f: X11FilterFn = transmute(syms.filter_event as *const c_void);
        f(raw, 0) != 0
    }
}

/// Decodes a positive-length prefix of `buf` as UTF-8 when `allow` is true.
///
/// # Arguments
///
/// - `&[u8]` - Byte buffer populated by Xlib lookup.
/// - `i32` - Byte count returned by Xlib.
/// - `bool` - Whether the lookup status indicates character output.
///
/// # Returns
///
/// - `Option<String>` - Decoded UTF-8 string when valid.
fn decode_x11_utf8(buf: &[u8], len: i32, allow: bool) -> Option<String> {
    (allow && len > 0)
        .then(|| {
            from_utf8(&buf[..(len as usize).min(buf.len())])
                .ok()
                .map(str::to_string)
        })
        .flatten()
}

/// Decodes a key event using `Xutf8LookupString` (with `XBufferOverflow` resize retry) when `xic` is active, falling back to `XLookupString`.
///
/// # Arguments
///
/// - `&LinuxX11Syms` - Resolved `libX11.so.6` function-pointer table.
/// - `usize` - Active `XIC` handle (`0` triggers `XLookupString` fallback).
/// - `&mut X11KeyOrButtonEvent` - Mutable X11 key event.
/// - `bool` - `true` for `KeyPress`, `false` for `KeyRelease`.
///
/// # Returns
///
/// - `(u64, Option<String>, i32)` - `(keysym, utf8_text, lookup_status)`.
#[must_use]
pub(crate) fn linux_x11_lookup_utf8_with_syms(
    syms: &LinuxX11Syms,
    xic: usize,
    ev: &mut X11KeyOrButtonEvent,
    is_press: bool,
) -> (u64, Option<String>, i32) {
    let mut keysym: u64 = 0;
    if is_press && xic != 0 && syms.utf8_lookup_string != 0 {
        let (mut stack, mut st): ([u8; 64], i32) = ([0u8; 64], 0);
        // SAFETY: Standard `Xutf8LookupString` call on a `KeyPress` event with live `XIC`.
        unsafe {
            let f: X11Utf8LookupFn = transmute(syms.utf8_lookup_string as *const c_void);
            let n: i32 = f(
                xic as *mut c_void,
                ev,
                stack.as_mut_ptr().cast(),
                64,
                &mut keysym,
                &mut st,
            );
            if st == X11_BUFFER_OVERFLOW && n > 0 {
                let mut heap: Vec<u8> = vec![0u8; (n as usize).saturating_add(1)];
                let rn: i32 = f(
                    xic as *mut c_void,
                    ev,
                    heap.as_mut_ptr().cast(),
                    heap.len() as i32,
                    &mut keysym,
                    &mut st,
                );
                let ok: bool = st == X11_LOOKUP_CHARS || st == X11_LOOKUP_BOTH;
                return (keysym, decode_x11_utf8(&heap, rn, ok), st);
            }
            let ok: bool = st == X11_LOOKUP_CHARS || st == X11_LOOKUP_BOTH;
            return (keysym, decode_x11_utf8(&stack, n, ok), st);
        }
    }
    let (mut buf, mut len): ([u8; 16], i32) = ([0u8; 16], 0);
    if syms.lookup_string != 0 {
        // SAFETY: Standard `XLookupString` fallback call.
        unsafe {
            let f: X11LookupFn = transmute(syms.lookup_string as *const c_void);
            len = f(ev, buf.as_mut_ptr().cast(), 16, &mut keysym, null_mut());
        }
    }
    let dec: Option<String> = decode_x11_utf8(&buf, len, true);
    let st: i32 = match (dec.is_some(), keysym != 0) {
        (true, true) => X11_LOOKUP_BOTH,
        (true, false) => X11_LOOKUP_CHARS,
        (false, true) => X11_LOOKUP_KEYSYM,
        (false, false) => X11_LOOKUP_NONE,
    };
    (keysym, dec, st)
}
