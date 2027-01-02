/// Current Full-App Dynamic WASM Guest ABI version (`euv_app_abi_version() -> 2`).
pub const GUEST_APP_ABI_VERSION: u32 = 2;

/// Standard WebAssembly linear memory export symbol name.
pub const GUEST_EXPORT_MEMORY: &str = "memory";

/// Guest export returning the ABI version integer (`() -> u32`).
pub const GUEST_EXPORT_ABI_VERSION: &str = "euv_app_abi_version";

/// Guest export allocating linear memory (`(len: u32, align: u32) -> u32`).
pub const GUEST_EXPORT_ALLOC: &str = "euv_app_alloc";

/// Guest export deallocating linear memory (`(ptr: u32, len: u32, align: u32) -> ()`).
pub const GUEST_EXPORT_DEALLOC: &str = "euv_app_dealloc";

/// Guest export initializing the application (`(init_ptr: u32, init_len: u32) -> u32`).
pub const GUEST_EXPORT_INIT: &str = "euv_app_init";

/// Guest export handling an encoded `GuestHostEvent` (`(event_ptr: u32, event_len: u32) -> u32`).
pub const GUEST_EXPORT_HANDLE_EVENT: &str = "euv_app_handle_event";

/// Guest export advancing simulation/animations (`(now_ns: u64, dt_ns: u64) -> u64`).
pub const GUEST_EXPORT_TICK: &str = "euv_app_tick";

/// Guest export rendering a frame into a binary `DisplayList` (`(w: f32, h: f32, scale: f32, out_ptr: u32, out_len: u32) -> u32`).
pub const GUEST_EXPORT_RENDER: &str = "euv_app_render";

/// Guest export serializing hot-swap state (`(out_ptr: u32, out_len: u32) -> u32`).
pub const GUEST_EXPORT_SNAPSHOT_STATE: &str = "euv_app_snapshot_state";

/// Guest export restoring hot-swap state (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_EXPORT_RESTORE_STATE: &str = "euv_app_restore_state";

/// Guest export performing graceful shutdown cleanup (`() -> ()`).
pub const GUEST_EXPORT_SHUTDOWN: &str = "euv_app_shutdown";

/// WebAssembly host import namespace exposing platform services to guest apps.
pub const GUEST_HOST_IMPORT_MODULE: &str = "euv_host";

/// Host import returning current Unix epoch milliseconds (`() -> u64`).
pub const GUEST_IMPORT_NOW_UNIX_MS: &str = "now_unix_ms";

/// Host import returning monotonic nanoseconds (`() -> u64`).
pub const GUEST_IMPORT_NOW_MONOTONIC_NS: &str = "now_monotonic_ns";

/// Host import filling guest memory with random bytes (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_IMPORT_RANDOM_FILL: &str = "random_fill";

/// Host import emitting a structured log line (`(level: u32, ptr: u32, len: u32) -> ()`).
pub const GUEST_IMPORT_LOG: &str = "log";

/// Host import measuring text bounds (`(text_ptr: u32, text_len: u32, style_ptr: u32, style_len: u32, max_w: f32, out_w: u32, out_h: u32) -> u32`).
pub const GUEST_IMPORT_MEASURE_TEXT: &str = "measure_text";

/// Host import updating the active cursor icon (`(cursor_code: u32) -> ()`).
pub const GUEST_IMPORT_SET_CURSOR: &str = "set_cursor";

/// Host import positioning the active IME candidate rectangle (`(x: f32, y: f32, w: f32, h: f32) -> ()`).
pub const GUEST_IMPORT_SET_IME_RECT: &str = "set_ime_rect";

/// Host import forwarding a serialized window command (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_IMPORT_PUSH_WINDOW_COMMAND: &str = "push_window_command";

/// Host import requesting an immediate host frame wakeup (`() -> ()`).
pub const GUEST_IMPORT_REQUEST_FRAME_WAKEUP: &str = "request_frame_wakeup";

/// Host import starting an asynchronous HTTP request (`(req_ptr: u32, req_len: u32) -> u64`).
pub const GUEST_IMPORT_HTTP_START: &str = "http_start";

/// Host import cancelling an active HTTP request (`(req_id: u64) -> ()`).
pub const GUEST_IMPORT_HTTP_CANCEL: &str = "http_cancel";

/// Host import executing a persistent storage operation (`(op_ptr: u32, op_len: u32) -> u64`).
pub const GUEST_IMPORT_STORAGE_OP: &str = "storage_op";

/// Host import executing a sandboxed filesystem operation (`(op_ptr: u32, op_len: u32) -> u64`).
pub const GUEST_IMPORT_FS_OP: &str = "fs_op";

/// Host import starting a subprocess execution (`(cmd_ptr: u32, cmd_len: u32) -> u64`).
pub const GUEST_IMPORT_EXEC_START: &str = "exec_start";

/// Host import cancelling a running subprocess (`(proc_id: u64) -> ()`).
pub const GUEST_IMPORT_EXEC_CANCEL: &str = "exec_cancel";

/// Host import executing an audio playback operation (`(op_ptr: u32, op_len: u32) -> u64`).
pub const GUEST_IMPORT_AUDIO_OP: &str = "audio_op";

/// Host import writing UTF-8 text to the system clipboard (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_IMPORT_CLIPBOARD_WRITE: &str = "clipboard_write";

/// Host import requesting an asynchronous clipboard read (`() -> u64`).
pub const GUEST_IMPORT_CLIPBOARD_READ: &str = "clipboard_read";

/// Host import opening an external URL in the OS browser (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_IMPORT_OPEN_EXTERNAL_URL: &str = "open_external_url";

/// Host import posting an OS notification (`(ptr: u32, len: u32) -> u32`).
pub const GUEST_IMPORT_NOTIFY: &str = "notify";

/// Host import triggering a tactile haptic pattern (`(kind: u32) -> ()`).
pub const GUEST_IMPORT_HAPTIC: &str = "haptic";

/// Host import registering a persistent RGBA8 image texture (`(w: u32, h: u32, ptr: u32, len: u32) -> u64`).
pub const GUEST_IMPORT_REGISTER_IMAGE: &str = "register_image";

/// Host import releasing a previously registered image texture (`(image_id: u64) -> ()`).
pub const GUEST_IMPORT_RELEASE_IMAGE: &str = "release_image";

/// Binary magic header for encoded `DisplayList` wire frames.
pub const DISPLAY_LIST_WIRE_MAGIC: [u8; 4] = *b"EUVD";

/// Binary wire format version for encoded `DisplayList` frames.
pub const DISPLAY_LIST_WIRE_VERSION: u16 = 2;

/// Binary magic header for encoded `GuestHostEvent` envelopes.
pub const GUEST_EVENT_WIRE_MAGIC: [u8; 4] = *b"EUVE";

/// Binary wire format version for encoded `GuestHostEvent` envelopes.
pub const GUEST_EVENT_WIRE_VERSION: u16 = 2;

/// Binary magic header for encoded `GuestSwapEnvelope` state snapshots.
pub const GUEST_SWAP_ENVELOPE_MAGIC: [u8; 4] = *b"EUVS";

/// Binary wire format version for encoded `GuestSwapEnvelope` state snapshots.
pub const GUEST_SWAP_ENVELOPE_VERSION: u16 = 2;

/// Maximum `DrawCommand` count accepted in a single decoded `DisplayList` frame.
pub const DISPLAY_LIST_MAX_COMMANDS: u32 = 524_288;

/// Maximum encoded binary `DisplayList` wire frame size in bytes (64 MiB).
pub const DISPLAY_LIST_MAX_WIRE_BYTES: usize = 64 * 1024 * 1024;

/// Maximum nested clip stack depth permitted during `DisplayList` decoding.
pub const DISPLAY_LIST_MAX_CLIP_DEPTH: u32 = 256;

/// Maximum UTF-8 byte length permitted for a single text command payload.
pub const DISPLAY_LIST_MAX_TEXT_BYTES: usize = 4 * 1024 * 1024;

/// Maximum RGBA8 pixel byte length permitted for a single decoded image command.
pub const DISPLAY_LIST_MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Maximum payload byte length accepted in a single encoded `GuestHostEvent`.
pub const GUEST_EVENT_MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;

/// Maximum state snapshot byte length accepted inside a `GuestSwapEnvelope`.
pub const GUEST_SWAP_MAX_STATE_BYTES: usize = 64 * 1024 * 1024;

/// Maximum active stream handles permitted inside a `GuestSwapEnvelope`.
pub const GUEST_SWAP_MAX_STREAMS: usize = 4_096;

/// `GuestTickOutcome` flag bit indicating the guest requires a fresh frame render.
pub const GUEST_TICK_FLAG_NEEDS_RENDER: u32 = 1 << 0;

/// `GuestTickOutcome` flag bit indicating continuous animations are active.
pub const GUEST_TICK_FLAG_ANIMATING: u32 = 1 << 1;

/// `euv_app_render` return code indicating a fresh display list was produced.
pub const GUEST_RENDER_STATUS_OK: u32 = 0;

/// `euv_app_render` return code indicating the previous frame display list is unchanged.
pub const GUEST_RENDER_STATUS_UNCHANGED: u32 = 1;

/// Custom host-to-guest event channel carrying serialized `GuestUpdaterSyncState` snapshots.
pub const GUEST_CHANNEL_UPDATER_SYNC: &str = "euv_updater_sync";

/// Wire tag for guest-to-host updater control commands sent through `euv_host::push_window_command`.
pub const GUEST_WIN_CMD_UPDATER_ACTION: u8 = 0x10;

/// DisplayList wire header flag indicating direct-GPU scene pass enablement.
pub(crate) const DISPLAY_LIST_FLAG_DIRECT_GPU_SCENE: u16 = 1 << 0;

/// Wire tag indicating an image payload embeds inline RGBA8 pixel bytes.
pub(crate) const DRAW_IMAGE_MODE_INLINE: u8 = 0;

/// Wire tag indicating an image payload references a host-registered image handle.
pub(crate) const DRAW_IMAGE_MODE_HANDLE: u8 = 1;

/// Wire opcode for `DrawCommand::Clear`.
pub(crate) const DRAW_OP_CLEAR: u8 = 0;

/// Wire opcode for `DrawCommand::FillRoundedRect`.
pub(crate) const DRAW_OP_FILL_ROUNDED_RECT: u8 = 1;

/// Wire opcode for `DrawCommand::LinearGradientRect`.
pub(crate) const DRAW_OP_LINEAR_GRADIENT_RECT: u8 = 2;

/// Wire opcode for `DrawCommand::BoxShadow`.
pub(crate) const DRAW_OP_BOX_SHADOW: u8 = 3;

/// Wire opcode for `DrawCommand::BackdropBlur`.
pub(crate) const DRAW_OP_BACKDROP_BLUR: u8 = 4;

/// Wire opcode for `DrawCommand::TextRun`.
pub(crate) const DRAW_OP_TEXT_RUN: u8 = 5;

/// Wire opcode for `DrawCommand::TextCaret`.
pub(crate) const DRAW_OP_TEXT_CARET: u8 = 6;

/// Wire opcode for `DrawCommand::Image`.
pub(crate) const DRAW_OP_IMAGE: u8 = 7;

/// Wire opcode for `DrawCommand::SharedImage`.
pub(crate) const DRAW_OP_SHARED_IMAGE: u8 = 8;

/// Wire opcode for `DrawCommand::Line`.
pub(crate) const DRAW_OP_LINE: u8 = 9;

/// Wire opcode for `DrawCommand::Circle`.
pub(crate) const DRAW_OP_CIRCLE: u8 = 10;

/// Wire opcode for `DrawCommand::Triangle`.
pub(crate) const DRAW_OP_TRIANGLE: u8 = 11;

/// Wire opcode for `DrawCommand::SpriteRegion`.
pub(crate) const DRAW_OP_SPRITE_REGION: u8 = 12;

/// Wire opcode for `DrawCommand::ExternalSurface`.
pub(crate) const DRAW_OP_EXTERNAL_SURFACE: u8 = 13;

/// Wire opcode for `DrawCommand::PushClip`.
pub(crate) const DRAW_OP_PUSH_CLIP: u8 = 14;

/// Wire opcode for `DrawCommand::PushRoundedClip`.
pub(crate) const DRAW_OP_PUSH_ROUNDED_CLIP: u8 = 15;

/// Wire opcode for `DrawCommand::PopClip`.
pub(crate) const DRAW_OP_POP_CLIP: u8 = 16;

/// Wire opcode for `DrawCommand::RadialGradientRect`.
pub(crate) const DRAW_OP_RADIAL_GRADIENT_RECT: u8 = 17;

/// Wire opcode for `DrawCommand::ConicGradientRect`.
pub(crate) const DRAW_OP_CONIC_GRADIENT_RECT: u8 = 18;

/// Wire opcode for `DrawCommand::DashedLine`.
pub(crate) const DRAW_OP_DASHED_LINE: u8 = 19;

/// Wire tag for `GuestHostEvent::Window`.
pub(crate) const EVENT_TAG_WINDOW: u8 = 0;

/// Wire tag for `GuestHostEvent::System`.
pub(crate) const EVENT_TAG_SYSTEM: u8 = 1;

/// Wire tag for `GuestHostEvent::HttpChunk`.
pub(crate) const EVENT_TAG_HTTP_CHUNK: u8 = 2;

/// Wire tag for `GuestHostEvent::HttpError`.
pub(crate) const EVENT_TAG_HTTP_ERROR: u8 = 3;

/// Wire tag for `GuestHostEvent::ExecOutput`.
pub(crate) const EVENT_TAG_EXEC_OUTPUT: u8 = 4;

/// Wire tag for `GuestHostEvent::ExecExit`.
pub(crate) const EVENT_TAG_EXEC_EXIT: u8 = 5;

/// Wire tag for `GuestHostEvent::StorageResult`.
pub(crate) const EVENT_TAG_STORAGE_RESULT: u8 = 6;

/// Wire tag for `GuestHostEvent::FsResult`.
pub(crate) const EVENT_TAG_FS_RESULT: u8 = 7;

/// Wire tag for `GuestHostEvent::AudioEvent`.
pub(crate) const EVENT_TAG_AUDIO_EVENT: u8 = 8;

/// Wire tag for `GuestHostEvent::ClipboardData`.
pub(crate) const EVENT_TAG_CLIPBOARD_DATA: u8 = 9;

/// Wire tag for `GuestHostEvent::Custom`.
pub(crate) const EVENT_TAG_CUSTOM: u8 = 10;

/// Diagnostic field/category label `ThemeMode` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_THEMEMODE: &str = "ThemeMode";

/// Diagnostic field/category label `blur_radius` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_BLUR_RADIUS: &str = "blur_radius";

/// Diagnostic field/category label `blur_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_BLUR_RECT: &str = "blur_rect";

/// Diagnostic field/category label `border_width` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_BORDER_WIDTH: &str = "border_width";

/// Diagnostic field/category label `caret_content_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CARET_CONTENT_RECT: &str = "caret_content_rect";

/// Diagnostic field/category label `caret_height` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CARET_HEIGHT: &str = "caret_height";

/// Diagnostic field/category label `caret_text_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CARET_TEXT_RECT: &str = "caret_text_rect";

/// Diagnostic field/category label `clip_depth` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CLIP_DEPTH: &str = "clip_depth";

/// Diagnostic field/category label `clip_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CLIP_RECT: &str = "clip_rect";

/// Diagnostic field/category label `corner_radius` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CORNER_RADIUS: &str = "corner_radius";

/// Diagnostic field/category label `custom_payload` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CUSTOM_PAYLOAD: &str = "custom_payload";

/// Diagnostic field/category label `deep_link_query` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DEEP_LINK_QUERY: &str = "deep_link_query";

/// Diagnostic field/category label `display_list_commands` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DISPLAY_LIST_COMMANDS: &str = "display_list_commands";

/// Diagnostic field/category label `exec_output` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_EXEC_OUTPUT: &str = "exec_output";

/// Diagnostic field/category label `external_surface_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_EXTERNAL_SURFACE_RECT: &str = "external_surface_rect";

/// Diagnostic field/category label `fs_result` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_FS_RESULT: &str = "fs_result";

/// Diagnostic field/category label `gradient_angle` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GRADIENT_ANGLE: &str = "gradient_angle";

/// Diagnostic field/category label `gradient_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GRADIENT_RECT: &str = "gradient_rect";

/// Diagnostic field/category label `http_chunk` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_HTTP_CHUNK: &str = "http_chunk";

/// Diagnostic field/category label `image_opacity` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_IMAGE_OPACITY: &str = "image_opacity";

/// Diagnostic field/category label `image_pixels` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_IMAGE_PIXELS: &str = "image_pixels";

/// Diagnostic field/category label `image_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_IMAGE_RECT: &str = "image_rect";

/// Diagnostic field/category label `keyboard_height` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_KEYBOARD_HEIGHT: &str = "keyboard_height";

/// Diagnostic field/category label `line_from` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_LINE_FROM: &str = "line_from";

/// Diagnostic field/category label `line_to` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_LINE_TO: &str = "line_to";

/// Diagnostic field/category label `line_width` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_LINE_WIDTH: &str = "line_width";

/// Diagnostic field/category label `motion` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_MOTION: &str = "motion";
pub(crate) const ABI_FIELD_A11Y: &str = "a11y";

/// Diagnostic field/category label `pointer_pos` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_POINTER_POS: &str = "pointer_pos";

/// Diagnostic field/category label `pointer_raw_delta` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_POINTER_RAW_DELTA: &str = "pointer_raw_delta";

/// Diagnostic field/category label `pointer_lock` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_POINTER_LOCK: &str = "pointer_lock";

/// Diagnostic field/category label `pointer_pressure` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_POINTER_PRESSURE: &str = "pointer_pressure";

/// Diagnostic field/category label `rounded_clip_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_ROUNDED_CLIP_RECT: &str = "rounded_clip_rect";

/// Diagnostic field/category label `safe_area` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SAFE_AREA: &str = "safe_area";

/// Diagnostic field/category label `scroll_delta` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SCROLL_DELTA: &str = "scroll_delta";

/// Diagnostic field/category label `shadow_offset_x` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHADOW_OFFSET_X: &str = "shadow_offset_x";

/// Diagnostic field/category label `shadow_offset_y` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHADOW_OFFSET_Y: &str = "shadow_offset_y";

/// Diagnostic field/category label `shadow_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHADOW_RECT: &str = "shadow_rect";

/// Diagnostic field/category label `shared_image_opacity` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHARED_IMAGE_OPACITY: &str = "shared_image_opacity";

/// Diagnostic field/category label `shared_image_pixels` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHARED_IMAGE_PIXELS: &str = "shared_image_pixels";

/// Diagnostic field/category label `shared_image_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SHARED_IMAGE_RECT: &str = "shared_image_rect";

/// Diagnostic field/category label `sprite_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SPRITE_RECT: &str = "sprite_rect";

/// Diagnostic field/category label `sprite_src_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SPRITE_SRC_RECT: &str = "sprite_src_rect";

/// Diagnostic field/category label `storage_result` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_STORAGE_RESULT: &str = "storage_result";

/// Diagnostic field/category label `swap_active_streams` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SWAP_ACTIVE_STREAMS: &str = "swap_active_streams";

/// Diagnostic field/category label `swap_state_bytes` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SWAP_STATE_BYTES: &str = "swap_state_bytes";

/// Diagnostic field/category label `system_resize_height` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SYSTEM_RESIZE_HEIGHT: &str = "system_resize_height";

/// Diagnostic field/category label `system_resize_scale` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SYSTEM_RESIZE_SCALE: &str = "system_resize_scale";

/// Diagnostic field/category label `system_resize_width` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_SYSTEM_RESIZE_WIDTH: &str = "system_resize_width";

/// Diagnostic field/category label `text_font_size` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TEXT_FONT_SIZE: &str = "text_font_size";

/// Diagnostic field/category label `text_letter_spacing` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TEXT_LETTER_SPACING: &str = "text_letter_spacing";

/// Diagnostic field/category label `text_line_height` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TEXT_LINE_HEIGHT: &str = "text_line_height";

/// Diagnostic field/category label `text_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TEXT_RECT: &str = "text_rect";

/// Diagnostic field/category label `triangle_p0` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TRIANGLE_P0: &str = "triangle_p0";

/// Diagnostic field/category label `triangle_p1` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TRIANGLE_P1: &str = "triangle_p1";

/// Diagnostic field/category label `triangle_p2` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TRIANGLE_P2: &str = "triangle_p2";

/// Diagnostic field/category label `viewport_height` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_VIEWPORT_HEIGHT: &str = "viewport_height";

/// Diagnostic field/category label `window_resize_scale` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_WINDOW_RESIZE_SCALE: &str = "window_resize_scale";

/// Diagnostic field/category label `display_list_wire` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DISPLAY_LIST_WIRE: &str = "display_list_wire";

/// Diagnostic field/category label `file_drop_path` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_FILE_DROP_PATH: &str = "file_drop_path";

/// Diagnostic field/category label `FileDropEvent` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_FILE_DROP_EVENT: &str = "FileDropEvent";

/// Diagnostic field/category label `gamepad_name` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GAMEPAD_NAME: &str = "gamepad_name";

/// Diagnostic field/category label `GamepadEvent` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GAMEPAD_EVENT: &str = "GamepadEvent";

/// Diagnostic field/category label `radial_gradient_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_RADIAL_GRADIENT_RECT: &str = "radial_gradient_rect";

/// Diagnostic field/category label `conic_gradient_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CONIC_GRADIENT_RECT: &str = "conic_gradient_rect";

/// Diagnostic field/category label `gradient_center_x` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GRADIENT_CENTER_X: &str = "gradient_center_x";

/// Diagnostic field/category label `gradient_center_y` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GRADIENT_CENTER_Y: &str = "gradient_center_y";

/// Diagnostic field/category label `gradient_radius` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_GRADIENT_RADIUS: &str = "gradient_radius";

/// Diagnostic field/category label `dash_len` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DASH_LEN: &str = "dash_len";

/// Diagnostic field/category label `dash_gap` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DASH_GAP: &str = "dash_gap";

/// Diagnostic field/category label `dash_phase` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DASH_PHASE: &str = "dash_phase";

/// Diagnostic field/category label `text` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_TEXT_RUN: &str = "text";

/// Diagnostic field/category label `caret_text` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CARET_TEXT: &str = "caret_text";

/// Diagnostic field/category label `fill_rect` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_FILL_RECT: &str = "fill_rect";

/// Diagnostic field/category label `caret_multiline` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CARET_MULTILINE: &str = "caret_multiline";

/// Diagnostic field/category label `circle_center` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CIRCLE_CENTER: &str = "circle_center";

/// Diagnostic field/category label `circle_radius` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_CIRCLE_RADIUS: &str = "circle_radius";

/// Diagnostic field/category label `DrawCommand` for Guest ABI v2 validation.
pub(crate) const ABI_FIELD_DRAW_COMMAND: &str = "DrawCommand";
