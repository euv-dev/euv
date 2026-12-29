use super::*;

/// Cached `libX11.so.6` function pointer table resolved once per process.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxX11Syms {
    /// Handle returned by `dlopen("libX11.so.6")`.
    pub(crate) lib: usize,
    /// `XOpenDisplay` symbol address.
    pub(crate) open_display: usize,
    /// `XDefaultScreen` symbol address.
    pub(crate) default_screen: usize,
    /// `XRootWindow` symbol address.
    pub(crate) root_window: usize,
    /// `XCreateSimpleWindow` symbol address.
    pub(crate) create_simple_window: usize,
    /// `XStoreName` symbol address.
    pub(crate) store_name: usize,
    /// `XMapWindow` symbol address.
    pub(crate) map_window: usize,
    /// `XResizeWindow` symbol address.
    pub(crate) resize_window: usize,
    /// `XDestroyWindow` symbol address.
    pub(crate) destroy_window: usize,
    /// `XFlush` symbol address.
    pub(crate) flush: usize,
    /// `XDefaultGC` symbol address.
    pub(crate) default_gc: usize,
    /// `XDefaultVisual` symbol address.
    pub(crate) default_visual: usize,
    /// `XDefaultDepth` symbol address.
    pub(crate) default_depth: usize,
    /// `XCreateImage` symbol address.
    pub(crate) create_image: usize,
    /// `XPutImage` symbol address.
    pub(crate) put_image: usize,
    /// `XFree` symbol address.
    pub(crate) free: usize,
    /// `XSelectInput` symbol address.
    pub(crate) select_input: usize,
    /// `XInternAtom` symbol address.
    pub(crate) intern_atom: usize,
    /// `XSetWMProtocols` symbol address.
    pub(crate) set_wm_protocols: usize,
    /// `XPending` symbol address.
    pub(crate) pending: usize,
    /// `XNextEvent` symbol address.
    pub(crate) next_event: usize,
    /// `XLookupString` symbol address.
    pub(crate) lookup_string: usize,
    /// `XResourceManagerString` symbol address.
    pub(crate) resource_manager_string: usize,
    /// `XConnectionNumber` symbol address returning the display socket fd for `poll()`.
    pub(crate) connection_number: usize,
    /// `XSetErrorHandler` symbol address installing a non-fatal protocol error callback.
    pub(crate) set_error_handler: usize,
    /// `XCreateFontCursor` symbol address allocating a standard X11 font cursor.
    pub(crate) create_font_cursor: usize,
    /// `XDefineCursor` symbol address assigning a cursor to an X11 window.
    pub(crate) define_cursor: usize,
    /// `XUndefineCursor` symbol address restoring the default inherited X11 cursor.
    pub(crate) undefine_cursor: usize,
    /// `XFreeCursor` symbol address releasing an X11 cursor XID.
    pub(crate) free_cursor: usize,
    /// `XGrabPointer` symbol address confining the pointer to a window during pointer lock.
    pub(crate) grab_pointer: usize,
    /// `XUngrabPointer` symbol address releasing an active X11 pointer grab.
    pub(crate) ungrab_pointer: usize,
    /// `XWarpPointer` symbol address recentering the pointer for continuous relative mouse deltas.
    pub(crate) warp_pointer: usize,
    /// `XSetLocaleModifiers` symbol address configuring XIM locale modifiers.
    pub(crate) set_locale_modifiers: usize,
    /// `XOpenIM` symbol address opening the X11 input method connection.
    pub(crate) open_im: usize,
    /// `XCloseIM` symbol address closing the X11 input method connection.
    pub(crate) close_im: usize,
    /// `XCreateIC` symbol address creating a per-window X11 input context.
    pub(crate) create_ic: usize,
    /// `XDestroyIC` symbol address destroying a per-window X11 input context.
    pub(crate) destroy_ic: usize,
    /// `XSetICFocus` symbol address focusing a window's X11 input context.
    pub(crate) set_ic_focus: usize,
    /// `XUnsetICFocus` symbol address unfocusing a window's X11 input context.
    pub(crate) unset_ic_focus: usize,
    /// `XSetICValues` symbol address updating XIC pre-edit attributes (`XNSpotLocation`).
    pub(crate) set_ic_values: usize,
    /// `XVaCreateNestedList` symbol address constructing nested XIM attribute lists.
    pub(crate) va_create_nested_list: usize,
    /// `XFilterEvent` symbol address letting XIM/IBus/Fcitx5 intercept events prior to dispatch.
    pub(crate) filter_event: usize,
    /// `Xutf8LookupString` symbol address decoding UTF-8 text and keysyms through XIC.
    pub(crate) utf8_lookup_string: usize,
    /// `Xutf8ResetIC` symbol address resetting active XIC composition state.
    pub(crate) utf8_reset_ic: usize,
    /// `XSetWindowBackground` symbol address synchronizing X11 window backing pixel color.
    pub(crate) set_window_background: usize,
    /// `XClearWindow` symbol address clearing an unrevealed X11 window with its backing color.
    pub(crate) clear_window: usize,
    /// `XRaiseWindow` symbol address raising an X11 window to the top of the stack.
    pub(crate) raise_window: usize,
    /// `XChangeProperty` symbol address publishing window properties such as `XdndAware`.
    pub(crate) change_property: usize,
    /// `XGetWindowProperty` symbol address reading `XdndTypeList` and `XdndSelection` payloads.
    pub(crate) get_window_property: usize,
    /// `XConvertSelection` symbol address requesting `text/uri-list` selection data on drop.
    pub(crate) convert_selection: usize,
    /// `XSendEvent` symbol address sending `XdndStatus` and `XdndFinished` replies.
    pub(crate) send_event: usize,
    /// `XTranslateCoordinates` symbol address converting XDND root coordinates to window client space.
    pub(crate) translate_coordinates: usize,
}

/// Cached `libXrandr.so.2` function pointer table resolved once per process.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxXRandrSyms {
    /// `XRRGetScreenInfo` symbol address.
    pub(crate) get_screen_info: usize,
    /// `XRRConfigCurrentRate` symbol address.
    pub(crate) config_current_rate: usize,
    /// `XRRFreeScreenConfigInfo` symbol address.
    pub(crate) free_screen_config_info: usize,
}

/// Cached `libXext.so.6` MIT-SHM function pointer table resolved once per process.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxXShmSyms {
    /// `XShmQueryExtension` symbol address.
    pub(crate) query_extension: usize,
    /// `XShmCreateImage` symbol address.
    pub(crate) create_image: usize,
    /// `XShmAttach` symbol address.
    pub(crate) attach: usize,
    /// `XShmDetach` symbol address.
    pub(crate) detach: usize,
    /// `XShmPutImage` symbol address.
    pub(crate) put_image: usize,
}

/// Cached `libwayland-client.so.0` + Vulkan WSI symbol table resolved once per process.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxWaylandSyms {
    /// Handle returned by `dlopen("libwayland-client.so.0")`.
    pub(crate) lib: usize,
    /// `wl_display_connect` symbol address.
    pub(crate) display_connect: usize,
    /// `wl_display_disconnect` symbol address.
    pub(crate) display_disconnect: usize,
    /// `wl_display_dispatch_pending` symbol address.
    pub(crate) display_dispatch_pending: usize,
    /// `wl_display_dispatch` symbol address.
    pub(crate) display_dispatch: usize,
    /// `wl_display_flush` symbol address.
    pub(crate) display_flush: usize,
    /// `wl_display_roundtrip` symbol address.
    pub(crate) display_roundtrip: usize,
    /// `wl_display_get_error` symbol address.
    pub(crate) display_get_error: usize,
    /// `wl_display_get_fd` symbol address for blocking `poll()`.
    pub(crate) display_get_fd: usize,
    /// `wl_display_prepare_read` symbol address for race-free Wayland `poll()`.
    pub(crate) display_prepare_read: usize,
    /// `wl_display_read_events` symbol address for draining events after `poll()`.
    pub(crate) display_read_events: usize,
    /// `wl_display_cancel_read` symbol address canceling a prepared read on wakeup pipe signal.
    pub(crate) display_cancel_read: usize,
    /// `wl_proxy_marshal_flags` symbol address.
    pub(crate) proxy_marshal_flags: usize,
    /// `wl_proxy_add_listener` symbol address.
    pub(crate) proxy_add_listener: usize,
    /// `wl_proxy_destroy` symbol address.
    pub(crate) proxy_destroy: usize,
    /// `wl_proxy_get_version` symbol address.
    pub(crate) proxy_get_version: usize,
    /// Exported `wl_registry_interface` pointer address.
    pub(crate) registry_interface: usize,
    /// Exported `wl_compositor_interface` pointer address.
    pub(crate) compositor_interface: usize,
    /// Exported `wl_surface_interface` pointer address.
    pub(crate) surface_interface: usize,
    /// Exported `wl_shm_interface` pointer address.
    pub(crate) shm_interface: usize,
    /// Exported `wl_shm_pool_interface` pointer address.
    pub(crate) shm_pool_interface: usize,
    /// Exported `wl_buffer_interface` pointer address.
    pub(crate) buffer_interface: usize,
    /// Exported `wl_callback_interface` pointer address for `wl_surface.frame` VSync pacing.
    pub(crate) callback_interface: usize,
    /// Exported `wl_seat_interface` pointer address for seat binding.
    pub(crate) seat_interface: usize,
    /// Exported `wl_keyboard_interface` pointer address for seat keyboard binding.
    pub(crate) keyboard_interface: usize,
    /// True when `vkCreateWaylandSurfaceKHR` is available in `libvulkan.so.1`.
    pub(crate) vulkan_wsi_available: bool,
    /// True when `vkCreateXlibSurfaceKHR` is available in `libvulkan.so.1`.
    pub(crate) xlib_vulkan_wsi_available: bool,
}

/// POSIX `struct pollfd` ABI layout for blocking `poll(display_fd, wakeup_pipe)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxPollFd {
    /// Target file descriptor.
    pub(crate) fd: i32,
    /// Requested event bitmask (`LINUX_POLLIN`).
    pub(crate) events: i16,
    /// Returned event bitmask populated by kernel `poll()`.
    pub(crate) revents: i16,
}

/// Raw `wl_callback_listener` ABI table tracking `wl_surface.frame` VSync completion.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlCallbackListener {
    /// Callback invoked on compositor VBlank (`(data, callback, callback_data)`).
    pub(crate) done: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
}

/// Cached `libEGL.so.1`, `libGLESv2.so.2`, and `libwayland-egl.so.1` symbol table resolved once per process.
#[derive(Clone, Copy, Data, Debug, Default)]
pub(crate) struct LinuxEglGlesSyms {
    /// True when core EGL and GLES3 instanced symbols resolved cleanly.
    #[get(type(copy))]
    pub(crate) ready: bool,
    /// True when `libwayland-egl.so.1` resolved cleanly.
    #[get(type(copy))]
    pub(crate) wayland_egl_ready: bool,
    /// `eglGetDisplay` address.
    #[get(type(copy))]
    pub(crate) egl_get_display: usize,
    /// `eglInitialize` address.
    #[get(type(copy))]
    pub(crate) egl_initialize: usize,
    /// `eglBindAPI` address.
    #[get(type(copy))]
    pub(crate) egl_bind_api: usize,
    /// `eglChooseConfig` address.
    #[get(type(copy))]
    pub(crate) egl_choose_config: usize,
    /// `eglCreateContext` address.
    #[get(type(copy))]
    pub(crate) egl_create_context: usize,
    /// `eglCreateWindowSurface` address.
    #[get(type(copy))]
    pub(crate) egl_create_window_surface: usize,
    /// `eglMakeCurrent` address.
    #[get(type(copy))]
    pub(crate) egl_make_current: usize,
    /// `eglSwapInterval` address.
    #[get(type(copy))]
    pub(crate) egl_swap_interval: usize,
    /// `eglSwapBuffers` address.
    #[get(type(copy))]
    pub(crate) egl_swap_buffers: usize,
    /// `eglGetError` address.
    #[get(type(copy))]
    pub(crate) egl_get_error: usize,
    /// `eglDestroySurface` address.
    #[get(type(copy))]
    pub(crate) egl_destroy_surface: usize,
    /// `eglDestroyContext` address.
    #[get(type(copy))]
    pub(crate) egl_destroy_context: usize,
    /// `eglTerminate` address.
    #[get(type(copy))]
    pub(crate) egl_terminate: usize,
    /// `wl_egl_window_create` address.
    #[get(type(copy))]
    pub(crate) wl_egl_window_create: usize,
    /// `wl_egl_window_resize` address.
    #[get(type(copy))]
    pub(crate) wl_egl_window_resize: usize,
    /// `wl_egl_window_destroy` address.
    #[get(type(copy))]
    pub(crate) wl_egl_window_destroy: usize,
    /// `glCreateShader` address.
    #[get(type(copy))]
    pub(crate) gl_create_shader: usize,
    /// `glShaderSource` address.
    #[get(type(copy))]
    pub(crate) gl_shader_source: usize,
    /// `glCompileShader` address.
    #[get(type(copy))]
    pub(crate) gl_compile_shader: usize,
    /// `glGetShaderiv` address.
    #[get(type(copy))]
    pub(crate) gl_get_shaderiv: usize,
    /// `glDeleteShader` address.
    #[get(type(copy))]
    pub(crate) gl_delete_shader: usize,
    /// `glCreateProgram` address.
    #[get(type(copy))]
    pub(crate) gl_create_program: usize,
    /// `glAttachShader` address.
    #[get(type(copy))]
    pub(crate) gl_attach_shader: usize,
    /// `glLinkProgram` address.
    #[get(type(copy))]
    pub(crate) gl_link_program: usize,
    /// `glGetProgramiv` address.
    #[get(type(copy))]
    pub(crate) gl_get_programiv: usize,
    /// `glDeleteProgram` address.
    #[get(type(copy))]
    pub(crate) gl_delete_program: usize,
    /// `glUseProgram` address.
    #[get(type(copy))]
    pub(crate) gl_use_program: usize,
    /// `glGetUniformLocation` address.
    #[get(type(copy))]
    pub(crate) gl_get_uniform_location: usize,
    /// `glUniform1i` address.
    #[get(type(copy))]
    pub(crate) gl_uniform1i: usize,
    /// `glUniform1f` address.
    #[get(type(copy))]
    pub(crate) gl_uniform1f: usize,
    /// `glUniform2f` address.
    #[get(type(copy))]
    pub(crate) gl_uniform2f: usize,
    /// `glGenVertexArrays` address.
    #[get(type(copy))]
    pub(crate) gl_gen_vertex_arrays: usize,
    /// `glBindVertexArray` address.
    #[get(type(copy))]
    pub(crate) gl_bind_vertex_array: usize,
    /// `glDeleteVertexArrays` address.
    #[get(type(copy))]
    pub(crate) gl_delete_vertex_arrays: usize,
    /// `glGenBuffers` address.
    #[get(type(copy))]
    pub(crate) gl_gen_buffers: usize,
    /// `glBindBuffer` address.
    #[get(type(copy))]
    pub(crate) gl_bind_buffer: usize,
    /// `glBufferData` address.
    #[get(type(copy))]
    pub(crate) gl_buffer_data: usize,
    /// `glBufferSubData` address.
    #[get(type(copy))]
    pub(crate) gl_buffer_sub_data: usize,
    /// `glDeleteBuffers` address.
    #[get(type(copy))]
    pub(crate) gl_delete_buffers: usize,
    /// `glEnableVertexAttribArray` address.
    #[get(type(copy))]
    pub(crate) gl_enable_vertex_attrib_array: usize,
    /// `glVertexAttribPointer` address.
    #[get(type(copy))]
    pub(crate) gl_vertex_attrib_pointer: usize,
    /// `glVertexAttribIPointer` address.
    #[get(type(copy))]
    pub(crate) gl_vertex_attrib_ipointer: usize,
    /// `glVertexAttribDivisor` address.
    #[get(type(copy))]
    pub(crate) gl_vertex_attrib_divisor: usize,
    /// `glGenTextures` address.
    #[get(type(copy))]
    pub(crate) gl_gen_textures: usize,
    /// `glBindTexture` address.
    #[get(type(copy))]
    pub(crate) gl_bind_texture: usize,
    /// `glTexParameteri` address.
    #[get(type(copy))]
    pub(crate) gl_tex_parameteri: usize,
    /// `glTexStorage2D` address.
    #[get(type(copy))]
    pub(crate) gl_tex_storage_2d: usize,
    /// `glTexImage2D` address.
    #[get(type(copy))]
    pub(crate) gl_tex_image_2d: usize,
    /// `glTexSubImage2D` address.
    #[get(type(copy))]
    pub(crate) gl_tex_sub_image_2d: usize,
    /// `glDeleteTextures` address.
    #[get(type(copy))]
    pub(crate) gl_delete_textures: usize,
    /// `glActiveTexture` address.
    #[get(type(copy))]
    pub(crate) gl_active_texture: usize,
    /// `glPixelStorei` address.
    #[get(type(copy))]
    pub(crate) gl_pixel_storei: usize,
    /// `glViewport` address.
    #[get(type(copy))]
    pub(crate) gl_viewport: usize,
    /// `glEnable` address.
    #[get(type(copy))]
    pub(crate) gl_enable: usize,
    /// `glDisable` address.
    #[get(type(copy))]
    pub(crate) gl_disable: usize,
    /// `glBlendFuncSeparate` address.
    #[get(type(copy))]
    pub(crate) gl_blend_func_separate: usize,
    /// `glScissor` address.
    #[get(type(copy))]
    pub(crate) gl_scissor: usize,
    /// `glClearColor` address.
    #[get(type(copy))]
    pub(crate) gl_clear_color: usize,
    /// `glClear` address.
    #[get(type(copy))]
    pub(crate) gl_clear: usize,
    /// `glDrawArraysInstanced` address.
    #[get(type(copy))]
    pub(crate) gl_draw_arrays_instanced: usize,
    /// `glDrawArrays` address.
    #[get(type(copy))]
    pub(crate) gl_draw_arrays: usize,
    /// `glUniform4f` address.
    #[get(type(copy))]
    pub(crate) gl_uniform4f: usize,
    /// `glUniformMatrix4fv` address.
    #[get(type(copy))]
    pub(crate) gl_uniform_matrix4fv: usize,
    /// `glGetIntegerv` address.
    #[get(type(copy))]
    pub(crate) gl_get_integerv: usize,
    /// `glGenFramebuffers` address.
    #[get(type(copy))]
    pub(crate) gl_gen_framebuffers: usize,
    /// `glBindFramebuffer` address.
    #[get(type(copy))]
    pub(crate) gl_bind_framebuffer: usize,
    /// `glFramebufferTexture2D` address.
    #[get(type(copy))]
    pub(crate) gl_framebuffer_texture_2d: usize,
    /// `glDeleteFramebuffers` address.
    #[get(type(copy))]
    pub(crate) gl_delete_framebuffers: usize,
    /// `glGenRenderbuffers` address.
    #[get(type(copy))]
    pub(crate) gl_gen_renderbuffers: usize,
    /// `glBindRenderbuffer` address.
    #[get(type(copy))]
    pub(crate) gl_bind_renderbuffer: usize,
    /// `glRenderbufferStorage` address.
    #[get(type(copy))]
    pub(crate) gl_renderbuffer_storage: usize,
    /// `glFramebufferRenderbuffer` address.
    #[get(type(copy))]
    pub(crate) gl_framebuffer_renderbuffer: usize,
    /// `glDeleteRenderbuffers` address.
    #[get(type(copy))]
    pub(crate) gl_delete_renderbuffers: usize,
    /// `glDepthMask` address.
    #[get(type(copy))]
    pub(crate) gl_depth_mask: usize,
    /// `glDepthFunc` address.
    #[get(type(copy))]
    pub(crate) gl_depth_func: usize,
    /// `glClearDepthf` address.
    #[get(type(copy))]
    pub(crate) gl_clear_depthf: usize,
    /// `glDrawElementsInstanced` address.
    #[get(type(copy))]
    pub(crate) gl_draw_elements_instanced: usize,
    /// `glUniform4i` address.
    #[get(type(copy))]
    pub(crate) gl_uniform4i: usize,
    /// `glUniform4fv` address.
    #[get(type(copy))]
    pub(crate) gl_uniform4fv: usize,
    /// `glDisableVertexAttribArray` address.
    #[get(type(copy))]
    pub(crate) gl_disable_vertex_attrib_array: usize,
    /// `glVertexAttribI4ui` address.
    #[get(type(copy))]
    pub(crate) gl_vertex_attrib_i4ui: usize,
    /// `glVertexAttrib4f` address.
    #[get(type(copy))]
    pub(crate) gl_vertex_attrib_4f: usize,
    /// `glProgramParameteri` address.
    #[get(type(copy))]
    pub(crate) gl_program_parameteri: usize,
    /// `glGetProgramBinary` address.
    #[get(type(copy))]
    pub(crate) gl_get_program_binary: usize,
    /// `glProgramBinary` address.
    #[get(type(copy))]
    pub(crate) gl_program_binary: usize,
    /// `glGetString` address.
    #[get(type(copy))]
    pub(crate) gl_get_string: usize,
}

/// Retained Linux GLES 3.0 offscreen GPU scene pipeline executing `DirectGpuScenePass` (`OceanFluid` + `World3d`).
#[derive(Data, Debug, Default)]
pub(crate) struct LinuxEglScenePipeline {
    /// Offscreen scene framebuffer handle.
    #[get(type(copy))]
    pub(crate) scene_fbo: u32,
    /// Offscreen RGBA8 scene color texture bound to `GL_TEXTURE3` (`u_external_tex`).
    #[get(type(copy))]
    pub(crate) scene_color_tex: u32,
    /// Offscreen 24-bit depth renderbuffer handle for 3D Z-buffered rendering.
    #[get(type(copy))]
    pub(crate) scene_depth_rbo: u32,
    /// Active offscreen scene width in pixels.
    #[get(type(copy))]
    pub(crate) scene_w: u32,
    /// Active offscreen scene height in pixels.
    #[get(type(copy))]
    pub(crate) scene_h: u32,
    /// Resident PBF interactive wake RGBA8 texture handle.
    #[get(type(copy))]
    pub(crate) wake_tex: u32,
    /// Active wake texture width in texels.
    #[get(type(copy))]
    pub(crate) wake_w: u32,
    /// Active wake texture height in texels.
    #[get(type(copy))]
    pub(crate) wake_h: u32,
    /// Compiled Gerstner ocean + storm sky program ID.
    #[get(type(copy))]
    pub(crate) ocean_program: u32,
    /// Cached ocean uniform `u_time_agit_hor_aspect`.
    #[get(type(copy))]
    pub(crate) ocean_time_loc: i32,
    /// Cached ocean uniform `u_roll_boat_uv`.
    #[get(type(copy))]
    pub(crate) ocean_roll_loc: i32,
    /// Cached ocean uniform `u_sun_dir_wake`.
    #[get(type(copy))]
    pub(crate) ocean_sun_loc: i32,
    /// Compiled origami paper boat overlay program ID.
    #[get(type(copy))]
    pub(crate) boat_program: u32,
    /// Boat vertex array object handle.
    #[get(type(copy))]
    pub(crate) boat_vao: u32,
    /// Streaming boat vertex buffer handle.
    #[get(type(copy))]
    pub(crate) boat_vbo: u32,
    /// Allocated byte capacity of `boat_vbo`.
    #[get(type(copy))]
    pub(crate) boat_vbo_cap: usize,
    /// Compiled 3D atmospheric sky program ID.
    #[get(type(copy))]
    pub(crate) sky3d_program: u32,
    /// Cached 3D sky uniform `u_view_proj`.
    #[get(type(copy))]
    pub(crate) sky3d_vp_loc: i32,
    /// Cached 3D sky uniform `u_camera_pos`.
    #[get(type(copy))]
    pub(crate) sky3d_cam_loc: i32,
    /// Cached 3D sky uniform `u_sun_dir_fog`.
    #[get(type(copy))]
    pub(crate) sky3d_sun_dir_loc: i32,
    /// Cached 3D sky uniform `u_sun_color_ambient`.
    #[get(type(copy))]
    pub(crate) sky3d_sun_loc: i32,
    /// Cached 3D sky uniform `u_sky_horizon_tod`.
    #[get(type(copy))]
    pub(crate) sky3d_hor_loc: i32,
    /// Cached 3D sky uniform `u_sky_zenith_aspect`.
    #[get(type(copy))]
    pub(crate) sky3d_zen_loc: i32,
    /// Compiled instanced 3D PBR open-world program ID.
    #[get(type(copy))]
    pub(crate) mesh3d_program: u32,
    /// Instanced 3D mesh vertex array object handle.
    #[get(type(copy))]
    pub(crate) mesh3d_vao: u32,
    /// Static 3D mesh vertex buffer handle.
    #[get(type(copy))]
    pub(crate) mesh3d_vert_vbo: u32,
    /// Allocated byte capacity of `mesh3d_vert_vbo`.
    #[get(type(copy))]
    pub(crate) mesh3d_vert_cap: usize,
    /// Uploaded mesh vertex buffer revision.
    #[get(type(copy))]
    pub(crate) mesh3d_vert_rev: u64,
    /// Streaming 3D instance buffer handle.
    #[get(type(copy))]
    pub(crate) mesh3d_inst_vbo: u32,
    /// Allocated byte capacity of `mesh3d_inst_vbo`.
    #[get(type(copy))]
    pub(crate) mesh3d_inst_cap: usize,
    /// Cached 3D mesh uniform `u_view_proj`.
    #[get(type(copy))]
    pub(crate) mesh3d_vp_loc: i32,
    /// Cached 3D mesh uniform `u_camera_pos`.
    #[get(type(copy))]
    pub(crate) mesh3d_cam_loc: i32,
    /// Cached 3D mesh uniform `u_sun_dir_fog`.
    #[get(type(copy))]
    pub(crate) mesh3d_sun_fog_loc: i32,
    /// Cached 3D mesh uniform `u_sun_color_ambient`.
    #[get(type(copy))]
    pub(crate) mesh3d_sun_col_loc: i32,
    /// Cached 3D mesh uniform `u_sky_horizon_tod`.
    #[get(type(copy))]
    pub(crate) mesh3d_hor_loc: i32,
    /// Cached 3D mesh uniform `u_sky_zenith_aspect`.
    #[get(type(copy))]
    pub(crate) mesh3d_zen_loc: i32,
    /// Lazily initialized quantized PBR + GPU skinning + mipmap streaming pipeline (`DirectGpuScenePass::PbrScene`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pbr: Option<LinuxEglPbrResources>,
}

/// Resident Linux GLES3 mipmapped texture slot supporting incremental `glTexSubImage2D` and `GL_TEXTURE_BASE_LEVEL` streaming.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct LinuxResidentMipTexture {
    /// GLES3 texture handle.
    pub(crate) tex_id: u32,
    /// Base `LOD0` width in texels.
    pub(crate) base_width: u32,
    /// Base `LOD0` height in texels.
    pub(crate) base_height: u32,
    /// Total allocated mipmap levels.
    pub(crate) total_mips: u8,
    /// Active `GL_TEXTURE_BASE_LEVEL` clamp (`0 = FullRes`, higher = mip-tail).
    pub(crate) min_lod_clamp: u8,
}

/// Retained Linux EGL/GLES3 `DirectGpuScenePass::PbrScene` programs (backed by persistent `glProgramBinary` disk cache), VAO/VBO/EBO, RGBA32F data textures, and mipmap pool.
#[derive(Debug, Default)]
pub(crate) struct LinuxEglPbrResources {
    /// Compiled/cached sky backdrop GLES3 program ID.
    pub(crate) sky_program: u32,
    /// Compiled/cached unified quantized PBR + skinning + morph GLES3 program ID.
    pub(crate) scene_program: u32,
    /// `u_view_proj` location on `sky_program` for world-space sky ray unprojection.
    pub(crate) sky_vp_loc: i32,
    /// `u_camera_pos_exposure` location on `sky_program`.
    pub(crate) sky_cam_loc: i32,
    /// `u_sun_dir_fog` location on `sky_program`.
    pub(crate) sky_sun_fog_loc: i32,
    /// `u_sun_color_ambient` location on `sky_program`.
    pub(crate) sky_sun_col_loc: i32,
    /// `u_sky_horizon_tod` location on `sky_program`.
    pub(crate) sky_hor_loc: i32,
    /// `u_sky_zenith_agx` location on `sky_program`.
    pub(crate) sky_zen_agx_loc: i32,
    /// `u_view_proj` location on `scene_program`.
    pub(crate) vp_loc: i32,
    /// `u_camera_pos_exposure` location on `scene_program`.
    pub(crate) cam_exp_loc: i32,
    /// `u_sun_dir_fog` location on `scene_program`.
    pub(crate) sun_fog_loc: i32,
    /// `u_sun_color_ambient` location on `scene_program`.
    pub(crate) sun_col_loc: i32,
    /// `u_sky_horizon_tod` location on `scene_program`.
    pub(crate) hor_loc: i32,
    /// `u_sky_zenith_agx` location on `scene_program`.
    pub(crate) zen_agx_loc: i32,
    /// `u_ibl_sh[0]` location on `scene_program`.
    pub(crate) ibl_sh_loc: i32,
    /// `u_batch_params` location on `scene_program`.
    pub(crate) batch_params_loc: i32,
    /// `u_draw_offsets` location on `scene_program`.
    pub(crate) draw_offsets_loc: i32,
    /// `u_morph_weights[0]` location on `scene_program`.
    pub(crate) morph_weights_loc: i32,
    /// VAO binding quantized 24B verts, 16B skin verts, `u32` EBO, and 112B instanced transforms.
    pub(crate) vao: u32,
    /// Static 24-byte `QuantizedVertex3D` VBO.
    pub(crate) vert_vbo: u32,
    /// Allocated byte capacity of `vert_vbo`.
    pub(crate) vert_cap: usize,
    /// Cached per-vertex attribute byte offset (`base_vertex * 24`) on `vao`.
    pub(crate) vert_base_off: usize,
    /// Static `u32` index EBO.
    pub(crate) idx_ebo: u32,
    /// Allocated byte capacity of `idx_ebo`.
    pub(crate) idx_cap: usize,
    /// Static 16-byte `QuantizedSkinVertex3D` VBO.
    pub(crate) skin_vbo: u32,
    /// Allocated byte capacity of `skin_vbo`.
    pub(crate) skin_cap: usize,
    /// Cached skinning attribute byte offset (`base_vertex * 16`) on `vao`.
    pub(crate) skin_base_off: usize,
    /// True when the uploaded mesh buffer includes per-vertex skinning weights.
    pub(crate) has_skin_verts: bool,
    /// Uploaded `GpuPbrMeshBuffer::revision`.
    pub(crate) mesh_rev: u64,
    /// Dynamic 112-byte `GpuPbrInstance3D` VBO.
    pub(crate) inst_vbo: u32,
    /// Allocated byte capacity of `inst_vbo`.
    pub(crate) inst_cap: usize,
    /// `RGBA32F` skeletal bone palette texture (`GL_TEXTURE5`).
    pub(crate) bone_tex: u32,
    /// `RGBA32F` Principled BSDF material data texture (`GL_TEXTURE6`).
    pub(crate) mat_tex: u32,
    /// `RGBA32F` packed local light data texture (`GL_TEXTURE7`).
    pub(crate) light_tex: u32,
    /// `RGBA32F` morph target delta data texture (`GL_TEXTURE8`).
    pub(crate) morph_tex: u32,
    /// 1x1 fallback white RGBA8 texture for unbound material texture slots.
    pub(crate) dummy_white_tex: u32,
    /// Resident mipmapped PBR texture pool keyed by `texture_slot`.
    pub(crate) textures: HashMap<u32, LinuxResidentMipTexture>,
    /// Reusable flat `f32` packing buffer for `RGBA32F` data texture uploads.
    pub(crate) data_tex_scratch: Vec<f32>,
}

/// Retained Linux GLES 3.0 offscreen Dual-Kawase `BackdropBlur` pipeline and ping-pong framebuffer targets.
#[derive(Data, Debug, Default)]
pub(crate) struct LinuxEglBlurPipeline {
    /// Compiled `GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER` + `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER` program ID.
    #[get(type(copy))]
    pub(crate) program: u32,
    /// Cached `u_texel_size` uniform location.
    #[get(type(copy))]
    pub(crate) texel_loc: i32,
    /// Cached `u_blur_offset` uniform location.
    #[get(type(copy))]
    pub(crate) offset_loc: i32,
    /// Cached `u_blur_pass_mode` uniform location.
    #[get(type(copy))]
    pub(crate) mode_loc: i32,
    /// Cached `u_clip_uv` uniform location.
    #[get(type(copy))]
    pub(crate) clip_uv_loc: i32,
    /// Offscreen scene FBO capturing layers strictly below each `BackdropBlur`.
    #[get(type(copy))]
    pub(crate) scene_fbo: u32,
    /// Offscreen RGBA8 scene color texture bound to `scene_fbo`.
    #[get(type(copy))]
    pub(crate) scene_tex: u32,
    /// Offscreen half-resolution Dual-Kawase downsample FBO.
    #[get(type(copy))]
    pub(crate) half_fbo: u32,
    /// Offscreen half-resolution RGBA8 texture bound to `half_fbo`.
    #[get(type(copy))]
    pub(crate) half_tex: u32,
    /// Offscreen full-resolution Dual-Kawase upsample FBO.
    #[get(type(copy))]
    pub(crate) full_fbo: u32,
    /// Offscreen full-resolution RGBA8 blurred texture bound on `GL_TEXTURE3` during blur draws.
    #[get(type(copy))]
    pub(crate) full_tex: u32,
    /// Active allocated width in physical pixels for `scene_tex` and `full_tex`.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Active allocated height in physical pixels for `scene_tex` and `full_tex`.
    #[get(type(copy))]
    pub(crate) height: u32,
}

/// Live dynamic EGL + GLES3 instanced uber-shader presentation surface over Wayland (`wl_egl_window`) or X11 (`Window`).
#[derive(Data, Debug, Default)]
pub(crate) struct LinuxEglGlesSurface {
    /// Active `EGLDisplay` handle stored as `usize`.
    #[get(type(copy))]
    pub(crate) egl_display: usize,
    /// Active `EGLContext` handle stored as `usize`.
    #[get(type(copy))]
    pub(crate) egl_context: usize,
    /// Active `EGLSurface` handle stored as `usize`.
    #[get(type(copy))]
    pub(crate) egl_surface: usize,
    /// Active `wl_egl_window*` pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) wl_egl_window: usize,
    /// Compiled GLES3 instanced UI uber-shader program ID.
    #[get(type(copy))]
    pub(crate) program: u32,
    /// Vertex array object binding quad + instanced attribute descriptors.
    #[get(type(copy))]
    pub(crate) vao: u32,
    /// Static 6-vertex unit quad buffer bound at attribute location `0`.
    #[get(type(copy))]
    pub(crate) quad_vbo: u32,
    /// Streaming 64-byte `GpuPrimitiveInstance` VBO.
    #[get(type(copy))]
    pub(crate) instance_vbo: u32,
    /// Allocated byte capacity of `instance_vbo`.
    #[get(type(copy))]
    pub(crate) instance_vbo_cap: usize,
    /// Persistent `GL_R8` glyph atlas texture ID.
    #[get(type(copy))]
    pub(crate) glyph_r8_tex: u32,
    /// Width of `glyph_r8_tex` in texels.
    #[get(type(copy))]
    pub(crate) glyph_r8_w: u32,
    /// Height of `glyph_r8_tex` in texels.
    #[get(type(copy))]
    pub(crate) glyph_r8_h: u32,
    /// Uploaded revision of `glyph_r8_tex`.
    #[get(type(copy))]
    pub(crate) glyph_r8_rev: u64,
    /// Color `GL_RGBA8` glyph texture ID.
    #[get(type(copy))]
    pub(crate) glyph_rgba8_tex: u32,
    /// Persistent `GL_RGBA8` image atlas texture ID.
    #[get(type(copy))]
    pub(crate) image_tex: u32,
    /// Width of `image_tex` in texels.
    #[get(type(copy))]
    pub(crate) image_w: u32,
    /// Height of `image_tex` in texels.
    #[get(type(copy))]
    pub(crate) image_h: u32,
    /// Uploaded revision of `image_tex`.
    #[get(type(copy))]
    pub(crate) image_rev: u64,
    /// External/video `GL_RGBA8` texture ID.
    #[get(type(copy))]
    pub(crate) external_tex: u32,
    /// Cached uniform location for `u_viewport`.
    #[get(type(copy))]
    pub(crate) viewport_loc: i32,
    /// Cached uniform location for `u_scroll_offset`.
    #[get(type(copy))]
    pub(crate) scroll_loc: i32,
    /// Active surface width in physical pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Active surface height in physical pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// True when backed by `wl_egl_window`; false when backed by X11 `Window`.
    #[get(type(copy))]
    pub(crate) is_wayland: bool,
    /// True when `PresentMode::VSync` is active and Wayland `wl_surface.frame` pacing should be armed on swap.
    #[get(type(copy))]
    pub(crate) vsync_enabled: bool,
    /// Maximum supported GLES3 texture dimension queried via `GL_MAX_TEXTURE_SIZE`.
    #[get(type(copy))]
    pub(crate) max_tex_dim: u32,
    /// Lazily initialized offscreen GLES3 scene pass pipeline (`OceanFluid` + `World3d`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) scene: Option<LinuxEglScenePipeline>,
    /// Lazily initialized offscreen GLES3 Dual-Kawase `BackdropBlur` pipeline enforcing strict Z-order isolation.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) blur: Option<LinuxEglBlurPipeline>,
    /// Reusable flat primitive staging buffer avoiding per-frame allocations on direct submission.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) scratch_prims: Vec<GpuPrimitiveInstance>,
    /// Reusable draw-range metadata buffer paired with `scratch_prims` (`(base, count, scissor, scroll, has_blur)`).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) scratch_ranges: Vec<(u32, u32, Rect, [f32; 2], bool)>,
    /// Heap-stable atomic VSync latch cleared by `wl_surface.frame` callback on Wayland.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) vsync_pending: Box<AtomicBool>,
}

/// Raw `wl_registry_listener` ABI table registered during Wayland global discovery.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlRegistryListener {
    /// Callback invoked for each advertised Wayland global `(data, registry, name, interface, version)`.
    pub(crate) global: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *const c_char, u32),
    /// Callback invoked when a Wayland global is removed `(data, registry, name)`.
    pub(crate) global_remove: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
}

/// Raw `wl_buffer_listener` ABI table tracking compositor buffer release notifications.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlBufferListener {
    /// Callback invoked when the compositor finishes reading a `wl_buffer` (`(data, buffer)`).
    pub(crate) release: unsafe extern "C" fn(*mut c_void, *mut c_void),
}

/// Mutable state populated by `WL_REGISTRY_LISTENER` during initial `wl_display_roundtrip`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct WlRegistryBindState {
    /// Bound `wl_compositor*` proxy handle.
    pub(crate) compositor: usize,
    /// Negotiated `wl_compositor` protocol version.
    pub(crate) compositor_version: u32,
    /// Bound `wl_shm*` proxy handle.
    pub(crate) shm: usize,
    /// Bound `xdg_wm_base*` proxy handle.
    pub(crate) xdg_wm_base: usize,
    /// Bound `wl_seat*` proxy handle.
    pub(crate) seat: usize,
    /// Negotiated `wl_seat` protocol version.
    pub(crate) seat_version: u32,
    /// Bound `zwp_text_input_manager_v3*` proxy handle.
    pub(crate) text_input_manager: usize,
}

/// Thread-safe transparent wrapper around an immutable static `const struct wl_interface *`.
#[repr(transparent)]
#[derive(Clone, Copy)]
pub(crate) struct WlInterfacePtr(pub(crate) *const WlInterfaceRaw);

/// Raw C ABI layout matching `struct wl_message` from `wayland-util.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlMessageRaw {
    /// Null-terminated request/event name.
    pub(crate) name: *const c_char,
    /// Null-terminated Wayland argument signature string.
    pub(crate) signature: *const c_char,
    /// Null-terminated or fixed-length array of `const struct wl_interface *`.
    pub(crate) types: *const WlInterfacePtr,
}

/// Raw C ABI layout matching `struct wl_interface` from `wayland-util.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlInterfaceRaw {
    /// Null-terminated interface name.
    pub(crate) name: *const c_char,
    /// Interface protocol version.
    pub(crate) version: i32,
    /// Number of client requests in `methods`.
    pub(crate) method_count: i32,
    /// Pointer to request descriptors.
    pub(crate) methods: *const WlMessageRaw,
    /// Number of compositor events in `events`.
    pub(crate) event_count: i32,
    /// Pointer to event descriptors.
    pub(crate) events: *const WlMessageRaw,
}

/// Raw `xdg_wm_base_listener` ABI table answering compositor ping keepalives.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct XdgWmBaseListener {
    /// Callback invoked on `xdg_wm_base.ping(serial)`.
    pub(crate) ping: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
}

/// Raw `xdg_surface_listener` ABI table acknowledging compositor configure events.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct XdgSurfaceListener {
    /// Callback invoked on `xdg_surface.configure(serial)`.
    pub(crate) configure: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
}

/// Raw `xdg_toplevel_listener` ABI table receiving live compositor resize and close events.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct XdgToplevelListener {
    /// Callback invoked on `xdg_toplevel.configure(width, height, states)`.
    pub(crate) configure: unsafe extern "C" fn(*mut c_void, *mut c_void, i32, i32, *mut c_void),
    /// Callback invoked on `xdg_toplevel.close()`.
    pub(crate) close: unsafe extern "C" fn(*mut c_void, *mut c_void),
}

/// Shared atomic live-resize and close state populated by Wayland `xdg_surface` and `xdg_toplevel` callbacks.
#[derive(Debug, Default)]
pub(crate) struct WaylandXdgState {
    /// Latest compositor-configured logical width (`0` means client chooses).
    pub(crate) pending_width: AtomicU32,
    /// Latest compositor-configured logical height (`0` means client chooses).
    pub(crate) pending_height: AtomicU32,
    /// Set to `true` when `xdg_surface.configure` commits a resize transaction.
    pub(crate) configure_ready: AtomicBool,
    /// Set to `true` when `xdg_toplevel.close` is received.
    pub(crate) close_requested: AtomicBool,
}

/// Descriptor carrying POSIX shared-memory FD, geometry, format, and release flag pointer for `WaylandShmCommitOps`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct WaylandShmBufferDescriptor {
    /// Open shared-memory file descriptor (`memfd_create` or `/dev/shm`).
    #[get(type(copy))]
    pub(crate) fd: i32,
    /// Total mapped buffer byte size.
    #[get(type(copy))]
    pub(crate) size: i32,
    /// Physical buffer width in pixels.
    #[get(type(copy))]
    pub(crate) width: i32,
    /// Physical buffer height in pixels.
    #[get(type(copy))]
    pub(crate) height: i32,
    /// Row stride in bytes (`width * 4`).
    #[get(type(copy))]
    pub(crate) stride: i32,
    /// Wayland shm pixel format (`WL_SHM_FORMAT_ARGB8888` or `WL_SHM_FORMAT_XRGB8888`).
    #[get(type(copy))]
    pub(crate) format: u32,
    /// Raw pointer to the slot's release `AtomicBool` userdata registered on `wl_buffer.release`.
    #[get(type(copy))]
    pub(crate) release_flag_ptr: usize,
}

/// Single double-buffered Wayland `wl_shm` memory mapping and protocol buffer slot.
#[derive(Debug)]
pub struct WaylandShmBufferSlot {
    /// Open POSIX shared-memory file descriptor (`-1` when unallocated).
    pub(crate) fd: i32,
    /// Base pointer returned by `mmap(..., MAP_SHARED, fd, 0)` (`0` when unmapped).
    pub(crate) mapped_ptr: usize,
    /// Mapped byte capacity of this shared-memory region.
    pub(crate) mapped_len: usize,
    /// Current allocated buffer width in physical pixels.
    pub(crate) width: u32,
    /// Current allocated buffer height in physical pixels.
    pub(crate) height: u32,
    /// Row stride in bytes (`width * 4`).
    pub(crate) stride: u32,
    /// Bound Wayland shm pixel format (`WL_SHM_FORMAT_ARGB8888` or `WL_SHM_FORMAT_XRGB8888`).
    pub(crate) format: u32,
    /// Associated `wl_shm_pool*` proxy handle (`0` when detached).
    pub(crate) wl_pool: usize,
    /// Associated `wl_buffer*` proxy handle (`0` when detached).
    pub(crate) wl_buffer: usize,
    /// Atomic busy flag cleared asynchronously by `wl_buffer.release` (`true` while held by compositor).
    pub(crate) busy: Box<AtomicBool>,
    /// True once this slot has received a complete full-frame pixel copy for its current dimensions.
    pub(crate) has_full_copy: bool,
    /// Accumulated dirty rectangles committed to other swapchain slots since this slot was last updated.
    pub(crate) pending_dirty_rects: Vec<(u32, u32, u32, u32)>,
}

/// Multi-buffered Wayland `wl_shm` software swapchain owning POSIX shm mappings and dirty-rect tracking.
#[derive(Debug)]
pub struct WaylandShmSwapchain {
    /// Ring of shared-memory slots (`2..=4`) enabling uncapped multi-buffered Wayland commits without stalls.
    pub(crate) slots: Vec<WaylandShmBufferSlot>,
    /// Wayland shm pixel format (`WL_SHM_FORMAT_XRGB8888` or `WL_SHM_FORMAT_ARGB8888`).
    pub(crate) pixel_format: u32,
    /// Index (`0` or `1`) of the most recently committed buffer slot.
    pub(crate) last_committed_slot: u8,
    /// Cumulative count of successfully committed Wayland shm frames.
    pub(crate) submitted_frames: u64,
    /// Cumulative count of unchanged frames skipped without commit.
    pub(crate) skipped_unchanged_frames: u64,
    /// Cumulative count of failed presentation attempts.
    pub(crate) failed_frames: u64,
}

/// Native `libwayland-client.so.0` transport invoking `wl_shm_pool`, `wl_buffer`, `wl_surface`, and `wl_display_flush`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, New, PartialEq)]
pub struct NativeWaylandShmTransport {
    /// Live `wl_display*` connection pointer.
    #[get(type(copy))]
    pub(crate) display: usize,
    /// Live `wl_surface*` proxy pointer.
    #[get(type(copy))]
    pub(crate) surface: usize,
    /// Live `wl_shm*` global proxy pointer.
    #[get(type(copy))]
    pub(crate) wl_shm: usize,
    /// Negotiated `wl_surface` interface version (`>= 4` uses `damage_buffer`, `< 4` uses `damage`).
    #[get(type(copy))]
    pub(crate) surface_version: u32,
    /// Integer `wl_surface.set_buffer_scale` divisor applied prior to commit (`<= 0` defaults to `1`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) buffer_scale: i32,
}

/// Explicit per-frame Linux presentation telemetry separating direct GPU vs Wayland shm vs X11 software blits.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct LinuxPresentTelemetry {
    /// Active presentation transport (`GpuDirect`, `WaylandShmSoftware`, or `X11Software`).
    #[get(type(copy))]
    pub(crate) mode: LinuxPresentationMode,
    /// Explicit frame outcome (`Submitted`, `SkippedUnchanged`, or `Failed`).
    #[get(type(copy))]
    pub(crate) outcome: LinuxPresentOutcome,
    /// True whenever a CPU software framebuffer mirror is active (`false` for `GpuDirect`).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Exact pixel bytes copied into Wayland shm or uploaded via X11 `XPutImage` (`0` for `GpuDirect` or skip).
    #[get(type(copy))]
    pub(crate) upload_bytes: u64,
    /// Number of dirty rectangles damaged or uploaded during this frame.
    #[get(type(copy))]
    pub(crate) dirty_rect_count: u32,
    /// Double-buffered Wayland shm slot index (`0` or `1`) committed on this frame.
    #[get(type(copy))]
    pub(crate) committed_buffer_slot: u8,
    /// Cumulative submitted frames recorded on this window.
    #[get(type(copy))]
    pub(crate) submitted_frames: u64,
    /// Cumulative unchanged frames skipped on this window.
    #[get(type(copy))]
    pub(crate) skipped_unchanged_frames: u64,
    /// Cumulative failed frames recorded on this window.
    #[get(type(copy))]
    pub(crate) failed_frames: u64,
}

/// Raw 192-byte X11 `XEvent` union storage aligned for 64-bit Linux LP64 ABI.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11EventRaw {
    /// Raw union payload words.
    pub(crate) pad: [isize; 24],
}

/// X11 `XKeyEvent` / `XButtonEvent` ABI layout on LP64 Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11KeyOrButtonEvent {
    /// Event discriminant (`KeyPress`, `KeyRelease`, `ButtonPress`, `ButtonRelease`).
    pub(crate) event_type: i32,
    /// X server serial number.
    pub(crate) serial: usize,
    /// Non-zero when generated by `SendEvent`.
    pub(crate) send_event: i32,
    /// Connection `Display*`.
    pub(crate) display: *mut c_void,
    /// Target `Window` XID.
    pub(crate) window: u64,
    /// Root window XID.
    pub(crate) root: u64,
    /// Subwindow XID.
    pub(crate) subwindow: u64,
    /// Event timestamp in milliseconds.
    pub(crate) time: u64,
    /// Pointer X coordinate relative to window.
    pub(crate) x: i32,
    /// Pointer Y coordinate relative to window.
    pub(crate) y: i32,
    /// Pointer X relative to root window.
    pub(crate) x_root: i32,
    /// Pointer Y relative to root window.
    pub(crate) y_root: i32,
    /// Modifier key / button mask.
    pub(crate) state: u32,
    /// Hardware keycode or mouse button number.
    pub(crate) detail: u32,
    /// Same-screen flag.
    pub(crate) same_screen: i32,
}

/// X11 `XMotionEvent` ABI layout on LP64 Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11MotionEvent {
    /// Event discriminant (`MotionNotify`).
    pub(crate) event_type: i32,
    /// X server serial number.
    pub(crate) serial: usize,
    /// Send-event flag.
    pub(crate) send_event: i32,
    /// Connection `Display*`.
    pub(crate) display: *mut c_void,
    /// Target `Window` XID.
    pub(crate) window: u64,
    /// Root window XID.
    pub(crate) root: u64,
    /// Subwindow XID.
    pub(crate) subwindow: u64,
    /// Timestamp in milliseconds.
    pub(crate) time: u64,
    /// Pointer X coordinate relative to window.
    pub(crate) x: i32,
    /// Pointer Y coordinate relative to window.
    pub(crate) y: i32,
    /// Pointer X relative to root window.
    pub(crate) x_root: i32,
    /// Pointer Y relative to root window.
    pub(crate) y_root: i32,
    /// Active modifier mask.
    pub(crate) state: u32,
    /// Motion hint byte.
    pub(crate) is_hint: c_char,
    /// Same-screen flag.
    pub(crate) same_screen: i32,
}

/// X11 `XConfigureEvent` ABI layout on LP64 Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11ConfigureEvent {
    /// Event discriminant (`ConfigureNotify`).
    pub(crate) event_type: i32,
    /// X server serial number.
    pub(crate) serial: usize,
    /// Send-event flag.
    pub(crate) send_event: i32,
    /// Connection `Display*`.
    pub(crate) display: *mut c_void,
    /// Event-delivery window XID.
    pub(crate) event_window: u64,
    /// Reconfigured target window XID.
    pub(crate) window: u64,
    /// New window X position.
    pub(crate) x: i32,
    /// New window Y position.
    pub(crate) y: i32,
    /// New window client width in physical pixels.
    pub(crate) width: i32,
    /// New window client height in physical pixels.
    pub(crate) height: i32,
}

/// X11 `XClientMessageEvent` ABI layout on LP64 Linux.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11ClientMessageEvent {
    /// Event discriminant (`ClientMessage`).
    pub(crate) event_type: i32,
    /// X server serial number.
    pub(crate) serial: usize,
    /// Send-event flag.
    pub(crate) send_event: i32,
    /// Connection `Display*`.
    pub(crate) display: *mut c_void,
    /// Target `Window` XID.
    pub(crate) window: u64,
    /// Message type atom (`WM_PROTOCOLS`).
    pub(crate) message_type: u64,
    /// Data format (`8`, `16`, or `32`).
    pub(crate) format: i32,
    /// 32-bit protocol data payload (`l[0]` holds `WM_DELETE_WINDOW`).
    pub(crate) data: [u64; 5],
}

/// X11 `XSelectionEvent` ABI layout on LP64 Linux for `SelectionNotify` delivery.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct X11SelectionEvent {
    /// Event discriminant (`SelectionNotify`).
    pub(crate) event_type: i32,
    /// X server serial number.
    pub(crate) serial: usize,
    /// Send-event flag.
    pub(crate) send_event: i32,
    /// Connection `Display*`.
    pub(crate) display: *mut c_void,
    /// Requesting `Window` XID.
    pub(crate) requestor: u64,
    /// Selection atom (`XdndSelection`).
    pub(crate) selection: u64,
    /// Requested MIME target atom (`text/uri-list`).
    pub(crate) target: u64,
    /// Property atom storing converted data (`0` on failure).
    pub(crate) property: u64,
    /// X11 server timestamp.
    pub(crate) time: u64,
}

/// Thin Xlib `XdndHost` adapter binding a resolved `LinuxX11Syms` table and active `Display*`.
pub(crate) struct LinuxX11XdndHost<'a> {
    /// Resolved `libX11.so.6` function-pointer table.
    pub(crate) syms: &'a LinuxX11Syms,
    /// Active X11 `Display*`.
    pub(crate) display: *mut c_void,
}

/// Bundle returned when opening a native Linux X11 or Wayland window.
#[derive(Clone, Copy, Data, Debug, Default)]
pub(crate) struct LinuxNativeWindowHandle {
    /// Dynamically loaded `libX11` or `libwayland-client` handle.
    #[get(type(copy))]
    pub(crate) lib: usize,
    /// True when backed by Wayland; false when backed by X11.
    #[get(type(copy))]
    pub(crate) is_wayland: bool,
    /// Raw `Display*` or `wl_display*`.
    #[get(type(copy))]
    pub(crate) display: usize,
    /// Native X11 `Window` XID or Wayland surface pointer.
    #[get(type(copy))]
    pub(crate) window: u64,
    /// Cached X11 `GC` handle for `XPutImage`.
    #[get(type(copy))]
    pub(crate) gc: usize,
    /// Cached X11 `Visual*` pointer for `XCreateImage`.
    #[get(type(copy))]
    pub(crate) visual: usize,
    /// X11 default visual color depth (e.g., `24` or `32`).
    #[get(type(copy))]
    pub(crate) depth: u32,
    /// Interned `WM_DELETE_WINDOW` atom for graceful window closing.
    #[get(type(copy))]
    pub(crate) wm_delete_atom: u64,
    /// Probed display DPI scale factor (`1.0..=4.0`).
    #[get(type(copy))]
    pub(crate) scale_factor: f32,
    /// True when X11 MIT-SHM (`XShmQueryExtension`) is supported on this display.
    #[get(type(copy))]
    pub(crate) mit_shm_available: bool,
    /// True when Wayland Vulkan WSI (`VK_KHR_wayland_surface`) is available.
    #[get(type(copy))]
    pub(crate) wayland_vulkan_wsi: bool,
    /// True when X11 Vulkan WSI (`VK_KHR_xlib_surface`) is available.
    #[get(type(copy))]
    pub(crate) xlib_vulkan_wsi: bool,
    /// Bound Wayland `wl_compositor*` proxy pointer (`0` on X11 or unavailable).
    #[get(type(copy))]
    pub(crate) wl_compositor: usize,
    /// Bound Wayland `wl_shm*` proxy pointer (`0` on X11 or unavailable).
    #[get(type(copy))]
    pub(crate) wl_shm: usize,
    /// Negotiated Wayland `wl_surface` interface version (`0` on X11).
    #[get(type(copy))]
    pub(crate) wl_surface_version: u32,
    /// Bound Wayland `xdg_wm_base*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) xdg_wm_base: usize,
    /// Created Wayland `xdg_surface*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) xdg_surface: usize,
    /// Created Wayland `xdg_toplevel*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) xdg_toplevel: usize,
    /// Heap-pinned `Arc<WaylandXdgState>` pointer registered with `xdg_surface` / `xdg_toplevel` listeners (`0` when absent).
    #[get(type(copy))]
    pub(crate) xdg_state_raw: usize,
    /// Opened X11 `XIM` handle (`0` on Wayland or when XIM is unavailable).
    #[get(type(copy))]
    pub(crate) xim: usize,
    /// Created X11 `XIC` handle (`0` on Wayland or when XIM is unavailable).
    #[get(type(copy))]
    pub(crate) xic: usize,
    /// Bound Wayland `wl_seat*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_seat: usize,
    /// Negotiated Wayland `wl_seat` protocol version (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_seat_version: u32,
    /// Bound Wayland `zwp_text_input_manager_v3*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_text_input_mgr: usize,
    /// Created Wayland `zwp_text_input_v3*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_text_input: usize,
    /// Heap-pinned `Arc<RwLock<WaylandImeState>>` raw pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_ime_state_raw: usize,
}

/// Native Linux X11 / Wayland window record.
#[derive(Clone, Data, Debug)]
pub struct LinuxWindowRecord {
    /// Window configuration.
    pub(crate) config: WindowConfig,
    /// Live window state.
    #[get(type(copy))]
    pub(crate) state: WindowState,
    /// True when backed by Wayland; false when backed by X11 Xlib.
    #[get(type(copy))]
    pub(crate) is_wayland: bool,
    /// Raw display handle (`Display*` or `wl_display*`).
    #[get(type(copy))]
    pub(crate) display: usize,
    /// Raw window or surface identifier (`Window` or `wl_surface*`).
    #[get(type(copy))]
    pub(crate) window: u64,
    /// Cached X11 `GC` handle used by `XPutImage`.
    #[get(type(copy))]
    pub(crate) gc: usize,
    /// Cached X11 `Visual*` pointer used by `XCreateImage`.
    #[get(type(copy))]
    pub(crate) visual: usize,
    /// X11 visual depth in bits (`24` or `32`).
    #[get(type(copy))]
    pub(crate) depth: u32,
    /// Interned `WM_DELETE_WINDOW` protocol atom.
    #[get(type(copy))]
    pub(crate) wm_delete_atom: u64,
    /// Whether `XMapWindow` has been issued after Frame 1 presentation (eliminates unmapped flash).
    #[get(type(copy))]
    pub(crate) revealed: bool,
    /// Whether X11 MIT-SHM shared-memory image transport is supported by the X server.
    #[get(type(copy))]
    pub(crate) mit_shm_available: bool,
    /// Whether Wayland Vulkan WSI (`VK_KHR_wayland_surface`) is ready on this display.
    #[get(type(copy))]
    pub(crate) wayland_vulkan_wsi: bool,
    /// Whether X11 Vulkan WSI (`VK_KHR_xlib_surface`) is ready on this display.
    #[get(type(copy))]
    pub(crate) xlib_vulkan_wsi: bool,
    /// Bound Wayland `wl_compositor*` proxy pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) wl_compositor: usize,
    /// Bound Wayland `wl_shm*` proxy pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) wl_shm: usize,
    /// Negotiated Wayland `wl_surface` interface version (`>= 4` supports `damage_buffer`).
    #[get(type(copy))]
    pub(crate) wl_surface_version: u32,
    /// Reported `wl_output.mode` refresh rate in millihertz (e.g. `240000` for `240Hz`, `0` if unset).
    #[get(type(copy))]
    pub(crate) wayland_output_refresh_milli_hz: u32,
    /// Latest `wp_presentation` feedback timestamp in nanoseconds (`0` before first presentation).
    #[get(type(copy))]
    pub(crate) wayland_presentation_time_ns: u64,
    /// Whether a `wl_surface::frame` callback is currently armed awaiting compositor VSync.
    #[get(type(copy))]
    pub(crate) wayland_frame_callback_pending: bool,
    /// Active Linux presentation mode (`GpuDirect`, `WaylandShmSoftware`, or `X11Software`).
    #[get(type(copy))]
    pub(crate) presentation_mode: LinuxPresentationMode,
    /// Explicit CPU-mirror telemetry flag (`true` on Wayland shm / X11 software; `false` on direct GPU).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Most recent per-frame Linux presentation telemetry snapshot.
    #[get(type(copy))]
    pub(crate) last_telemetry: LinuxPresentTelemetry,
    /// Double-buffered Wayland `wl_shm` software swapchain attached to this window when Wayland is active.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) wayland_shm: Option<Arc<RwLock<WaylandShmSwapchain>>>,
    /// Optional dynamically loaded EGL + GLES3 instanced direct-GPU surface over Wayland or X11.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) egl_gles: Option<Arc<RwLock<LinuxEglGlesSurface>>>,
    /// Bound Wayland `xdg_wm_base*` proxy pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) xdg_wm_base: usize,
    /// Bound Wayland `xdg_surface*` proxy pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) xdg_surface: usize,
    /// Bound Wayland `xdg_toplevel*` proxy pointer (`0` on X11).
    #[get(type(copy))]
    pub(crate) xdg_toplevel: usize,
    /// Shared live-resize and close state populated by Wayland `xdg-shell` listeners.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) xdg_state: Option<Arc<WaylandXdgState>>,
    /// Whether X11 pointer lock (grab + center warp) is currently active on this window.
    #[get(type(copy))]
    pub(crate) pointer_locked: bool,
    /// Window-relative pixel center `(cx, cy)` used for X11 pointer-lock relative delta calculation and re-centering.
    #[get(type(copy))]
    pub(crate) pointer_lock_center: (i32, i32),
}

/// Direct Linux X11 / Wayland (`dlopen`-loaded) + Vulkan platform backend.
#[derive(Data, Debug)]
pub struct LinuxPlatform {
    /// Monotonic window handle generator.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_id: u64,
    /// Dynamically loaded `libX11` handle if present.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) x11_lib: usize,
    /// Active native Linux windows.
    pub(crate) windows: HashMap<WindowId, LinuxWindowRecord>,
    /// Queued window and input events.
    pub(crate) pending_events: Vec<WindowEvent>,
    /// Clipboard text cache.
    #[get(skip)]
    pub(crate) clipboard_cache: Option<String>,
    /// Whether the Linux X11/Wayland frame pump is paused for background freeze.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pump_paused: bool,
    /// Non-blocking wakeup pipe read end passed to `poll(display_fd, wakeup_pipe)` (`-1` when unavailable).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) wake_read_fd: i32,
    /// Non-blocking wakeup pipe write end signaled by `wake_event_loop()` (`-1` when unavailable).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) wake_write_fd: i32,
    /// Active Linux EGL/Wayland presentation synchronization policy (`PresentMode::VSync` device-max-refresh default).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) active_present_mode: PresentMode,
    /// Last observed Linux desktop appearance mode for live `ThemeChanged` delta detection.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_theme: ThemeMode,
    /// Timestamp of the last throttled Linux system appearance poll.
    pub(crate) last_system_poll: Instant,
    /// Per-window X11 XIM and Wayland `zwp_text_input_v3` IME runtime state keyed by `WindowId`.
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(skip)]
    pub(crate) ime_windows: HashMap<WindowId, LinuxImeWindowState>,
}

/// X11 `XPoint` ABI layout (`short x, short y`) passed to `XNSpotLocation`.
#[repr(C)]
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct X11Point {
    /// Physical X coordinate relative to the X11 client window.
    #[get(type(copy))]
    pub(crate) x: i16,
    /// Physical Y coordinate (caret bottom baseline) relative to the X11 client window.
    #[get(type(copy))]
    pub(crate) y: i16,
}

/// Raw `wl_seat_listener` ABI table tracking seat capabilities and name announcements.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlSeatListener {
    /// Callback invoked on `wl_seat.capabilities(capabilities)`.
    pub(crate) capabilities: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
    /// Callback invoked on `wl_seat.name(name)`.
    pub(crate) name: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char),
}

/// Raw `wl_keyboard_listener` ABI table tracking keyboard focus, modifiers, and keymap FDs.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct WlKeyboardListener {
    /// Callback invoked on `wl_keyboard.keymap(format, fd, size)`.
    pub(crate) keymap: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, i32, u32),
    /// Callback invoked on `wl_keyboard.enter(serial, surface, keys)`.
    pub(crate) enter: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void, *mut c_void),
    /// Callback invoked on `wl_keyboard.leave(serial, surface)`.
    pub(crate) leave: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, *mut c_void),
    /// Callback invoked on `wl_keyboard.key(serial, time, key, state)`.
    pub(crate) key: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, u32, u32, u32),
    /// Callback invoked on `wl_keyboard.modifiers(serial, mods_depressed, mods_latched, mods_locked, group)`.
    pub(crate) modifiers: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, u32, u32, u32, u32),
    /// Callback invoked on `wl_keyboard.repeat_info(rate, delay)`.
    pub(crate) repeat_info: unsafe extern "C" fn(*mut c_void, *mut c_void, i32, i32),
}

/// Raw `zwp_text_input_v3_listener` ABI table receiving Wayland double-buffered IME events.
#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct ZwpTextInputV3Listener {
    /// Callback invoked on `zwp_text_input_v3.enter(surface)`.
    pub(crate) enter: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void),
    /// Callback invoked on `zwp_text_input_v3.leave(surface)`.
    pub(crate) leave: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void),
    /// Callback invoked on `zwp_text_input_v3.preedit_string(text, cursor_begin, cursor_end)`.
    pub(crate) preedit_string:
        unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char, i32, i32),
    /// Callback invoked on `zwp_text_input_v3.commit_string(text)`.
    pub(crate) commit_string: unsafe extern "C" fn(*mut c_void, *mut c_void, *const c_char),
    /// Callback invoked on `zwp_text_input_v3.delete_surrounding_text(before_length, after_length)`.
    pub(crate) delete_surrounding_text: unsafe extern "C" fn(*mut c_void, *mut c_void, u32, u32),
    /// Callback invoked on `zwp_text_input_v3.done(serial)`.
    pub(crate) done: unsafe extern "C" fn(*mut c_void, *mut c_void, u32),
}

/// Minimal Wayland client function-pointer table driving `wl_seat`, `wl_keyboard`, and `zwp_text_input_v3` (injectable for headless tests).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct WaylandImeWire {
    /// `wl_proxy_marshal_flags` symbol address.
    pub(crate) proxy_marshal_flags: usize,
    /// `wl_proxy_add_listener` symbol address.
    pub(crate) proxy_add_listener: usize,
    /// `wl_proxy_destroy` symbol address.
    pub(crate) proxy_destroy: usize,
    /// `wl_display_flush` symbol address.
    pub(crate) display_flush: usize,
    /// Exported `wl_seat_interface` pointer address (`0` falls back to static descriptor).
    pub(crate) seat_interface: usize,
    /// Exported `wl_keyboard_interface` pointer address (`0` falls back to static descriptor).
    pub(crate) keyboard_interface: usize,
}

/// Double-buffered pending payload accumulated between Wayland `zwp_text_input_v3` events until `done(serial)`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WaylandImePendingState {
    /// Pending pre-edit composition string (`None` clears pre-edit on `done`).
    pub(crate) preedit_text: Option<String>,
    /// Pending UTF-8 byte start of cursor inside `preedit_text` (`-1` hides cursor).
    pub(crate) preedit_cursor_begin: i32,
    /// Pending UTF-8 byte end of cursor inside `preedit_text` (`-1` hides cursor).
    pub(crate) preedit_cursor_end: i32,
    /// Whether `preedit_string` was received in the current batch.
    pub(crate) has_preedit: bool,
    /// Pending committed UTF-8 string to insert on `done`.
    pub(crate) commit_text: Option<String>,
    /// Pending UTF-8 byte length to delete immediately before the cursor on `done`.
    pub(crate) delete_before_bytes: u32,
    /// Pending UTF-8 byte length to delete immediately after the cursor on `done`.
    pub(crate) delete_after_bytes: u32,
}

/// Shared Wayland `wl_seat` + `wl_keyboard` + `zwp_text_input_v3` state machine kept alive behind `Arc<RwLock<_>>`.
#[derive(Clone, Data, Debug, Default)]
pub struct WaylandImeState {
    /// Bound `wl_seat*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_seat: usize,
    /// Negotiated `wl_seat` protocol version (`1..=7`).
    #[get(type(copy))]
    pub(crate) wl_seat_version: u32,
    /// Dynamically bound `wl_keyboard*` proxy pointer (`0` when absent).
    #[get(type(copy))]
    pub(crate) wl_keyboard: usize,
    /// Whether the seat keyboard currently holds focus on this surface.
    #[get(type(copy))]
    pub(crate) keyboard_focused: bool,
    /// Last depressed keyboard modifier mask reported by `wl_keyboard.modifiers`.
    #[get(type(copy))]
    pub(crate) keyboard_mods_depressed: u32,
    /// Last key repeat rate in characters per second reported by `wl_keyboard.repeat_info`.
    #[get(type(copy))]
    pub(crate) keyboard_repeat_rate: i32,
    /// Last key repeat delay in milliseconds reported by `wl_keyboard.repeat_info`.
    #[get(type(copy))]
    pub(crate) keyboard_repeat_delay: i32,
    /// Whether `zwp_text_input_v3.enter` is currently active on this surface.
    #[get(type(copy))]
    pub(crate) entered: bool,
    /// Whether the application requested IME enabled via `WindowCommand::SetIme(true, rect)`.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Whether a non-empty pre-edit composition string is currently displayed.
    #[get(type(copy))]
    pub(crate) preedit_active: bool,
    /// Whether `enter` arrived while `enabled == true` and requires re-committing cursor rect + enable state.
    #[get(type(copy))]
    pub(crate) needs_recommit: bool,
    /// Most recent logical compositor cursor rectangle supplied by `WindowCommand::SetIme`.
    #[get(type(copy))]
    pub(crate) last_cursor_rect: Rect,
    /// Client-side commit counter incremented on every `zwp_text_input_v3.commit()` call and matched against `done(serial)`.
    #[get(type(copy))]
    pub(crate) commit_serial: u32,
    /// Latest surrounding text window (UTF-8, `<= 4000` bytes) synced from `PlatformBackend::sync_ime_context`.
    pub(crate) surrounding_text: String,
    /// UTF-8 byte offset of cursor inside `surrounding_text`.
    #[get(type(copy))]
    pub(crate) surrounding_cursor_byte: usize,
    /// UTF-8 byte offset of selection anchor inside `surrounding_text`.
    #[get(type(copy))]
    pub(crate) surrounding_anchor_byte: usize,
    /// Double-buffered events accumulated until the next `zwp_text_input_v3.done(serial)`.
    pub(crate) pending: WaylandImePendingState,
    /// Committed IME and synthetic editing key events waiting to be drained into `WindowEvent`.
    pub(crate) queued_events: Vec<WaylandImeEmittedEvent>,
}

/// Per-window Linux IME handle table stored on `LinuxPlatform` alongside `LinuxWindowRecord`.
#[derive(Clone, Debug, Default)]
pub struct LinuxImeWindowState {
    /// Opened X11 `XIM` handle (`0` on Wayland or when XIM is unavailable).
    pub(crate) xim: usize,
    /// Created X11 `XIC` handle (`0` on Wayland or when XIM is unavailable).
    pub(crate) xic: usize,
    /// Whether `WindowCommand::SetIme` currently has X11 IME enabled.
    pub(crate) x11_ime_enabled: bool,
    /// Bound Wayland `wl_seat*` proxy handle (`0` on X11 or when absent).
    pub(crate) wl_seat: usize,
    /// Negotiated Wayland `wl_seat` protocol version (`0` on X11).
    pub(crate) wl_seat_version: u32,
    /// Bound Wayland `zwp_text_input_manager_v3*` proxy handle (`0` when absent).
    pub(crate) wl_text_input_mgr: usize,
    /// Created Wayland `zwp_text_input_v3*` proxy handle (`0` when absent).
    pub(crate) wl_text_input: usize,
    /// Shared Wayland seat/keyboard/text-input state machine populated by Wayland listeners.
    pub(crate) wl_ime_state: Option<Arc<RwLock<WaylandImeState>>>,
}
