use super::*;

/// Lazily compiled WebGL2 Ocean + Origami Boat GPU shader and geometry resources.
#[derive(Clone)]
pub(crate) struct WebGl2OceanResources {
    /// Compiled fullscreen GPU ocean shader program.
    pub(crate) ocean_program: WebGlProgram,
    /// `u_time_agit_hor_aspect` uniform location.
    pub(crate) ocean_time_loc: Option<WebGlUniformLocation>,
    /// `u_roll_boat_uv` uniform location.
    pub(crate) ocean_roll_loc: Option<WebGlUniformLocation>,
    /// `u_sun_dir_wake` uniform location.
    pub(crate) ocean_sun_loc: Option<WebGlUniformLocation>,
    /// Compiled origami paper boat shader program.
    pub(crate) boat_program: WebGlProgram,
    /// VAO for 32-byte `GpuOceanBoatVertex` attributes.
    pub(crate) boat_vao: WebGlVertexArrayObject,
    /// Dynamic VBO holding projected origami boat vertices.
    pub(crate) boat_vbo: WebGlBuffer,
    /// Allocated byte capacity of `boat_vbo`.
    pub(crate) boat_vbo_cap: usize,
}

/// Lazily compiled WebGL2 Instanced 3D PBR Open-World GPU shader and geometry resources.
#[derive(Clone)]
pub(crate) struct WebGl2World3dResources {
    /// Compiled fullscreen 3D atmospheric sky gradient shader program.
    pub(crate) sky3d_program: WebGlProgram,
    /// `u_view_proj` location on `sky3d_program`.
    pub(crate) sky3d_vp_loc: Option<WebGlUniformLocation>,
    /// `u_camera_pos` location on `sky3d_program`.
    pub(crate) sky3d_cam_loc: Option<WebGlUniformLocation>,
    /// `u_sun_dir_fog` location on `sky3d_program`.
    pub(crate) sky3d_sun_dir_loc: Option<WebGlUniformLocation>,
    /// `u_sun_color_ambient` location on `sky3d_program`.
    pub(crate) sky3d_sun_loc: Option<WebGlUniformLocation>,
    /// `u_sky_horizon_tod` location on `sky3d_program`.
    pub(crate) sky3d_hor_loc: Option<WebGlUniformLocation>,
    /// `u_sky_zenith_aspect` location on `sky3d_program`.
    pub(crate) sky3d_zen_loc: Option<WebGlUniformLocation>,
    /// Compiled instanced 3D PBR open-world shader program.
    pub(crate) mesh3d_program: WebGlProgram,
    /// `u_view_proj` location on `mesh3d_program`.
    pub(crate) mesh3d_vp_loc: Option<WebGlUniformLocation>,
    /// `u_camera_pos` location on `mesh3d_program`.
    pub(crate) mesh3d_cam_loc: Option<WebGlUniformLocation>,
    /// `u_sun_dir_fog` location on `mesh3d_program`.
    pub(crate) mesh3d_sun_fog_loc: Option<WebGlUniformLocation>,
    /// `u_sun_color_ambient` location on `mesh3d_program`.
    pub(crate) mesh3d_sun_col_loc: Option<WebGlUniformLocation>,
    /// `u_sky_horizon_tod` location on `mesh3d_program`.
    pub(crate) mesh3d_hor_loc: Option<WebGlUniformLocation>,
    /// `u_sky_zenith_aspect` location on `mesh3d_program`.
    pub(crate) mesh3d_zen_loc: Option<WebGlUniformLocation>,
    /// VAO binding static 48-byte `GpuWorld3dVertex` + instanced 96-byte `GpuWorld3dInstance`.
    pub(crate) mesh3d_vao: WebGlVertexArrayObject,
    /// Static GPU vertex buffer uploaded once per `GpuWorld3dMeshBuffer::revision`.
    pub(crate) mesh3d_vert_vbo: WebGlBuffer,
    /// Uploaded mesh revision matching `mesh3d_vert_vbo`.
    pub(crate) mesh3d_vert_rev: u64,
    /// Allocated byte capacity of `mesh3d_vert_vbo`.
    pub(crate) mesh3d_vert_cap: usize,
    /// Per-frame instanced transform and material VBO.
    pub(crate) mesh3d_inst_vbo: WebGlBuffer,
    /// Allocated byte capacity of `mesh3d_inst_vbo`.
    pub(crate) mesh3d_inst_cap: usize,
    /// Cached byte offset bound on instanced attribute slots `3..9` of `mesh3d_vao`.
    pub(crate) mesh3d_inst_base_off: i32,
}

/// Lazily compiled WebGL2 offscreen hardware scene pipelines for Ocean + Origami Boat, Instanced 3D PBR Open-World, and Quantized PBR rendering.
#[derive(Clone)]
pub(crate) struct WebGl2ScenePipeline {
    /// Offscreen scene FBO rendering color + depth before UI compositing.
    pub(crate) scene_fbo: WebGlFramebuffer,
    /// Offscreen RGBA8 color texture attached to `scene_fbo` and bound on UI `TEXTURE3`.
    pub(crate) scene_color_tex: WebGlTexture,
    /// Offscreen `DEPTH_COMPONENT24` renderbuffer attached to `scene_fbo` for 3D occlusion.
    pub(crate) scene_depth_rbo: WebGlRenderbuffer,
    /// Physical `(width, height)` currently allocated for `scene_color_tex` and `scene_depth_rbo`.
    pub(crate) scene_dims: (u32, u32),
    /// Optional 4x MSAA offscreen scene FBO resolved into `scene_fbo` for anti-aliased `World3d` and `PbrScene` rendering.
    pub(crate) scene_msaa_fbo: Option<WebGlFramebuffer>,
    /// Optional multisampled `RGBA8` color renderbuffer attached to `scene_msaa_fbo`.
    pub(crate) scene_msaa_color_rbo: Option<WebGlRenderbuffer>,
    /// Optional multisampled `DEPTH_COMPONENT24` depth renderbuffer attached to `scene_msaa_fbo`.
    pub(crate) scene_msaa_depth_rbo: Option<WebGlRenderbuffer>,
    /// Negotiated WebGL2 MSAA sample count (`4`, `2`, or `0` when hardware MSAA is unavailable).
    pub(crate) scene_msaa_samples: i32,
    /// Physical `(width, height)` currently allocated for `scene_msaa_color_rbo` and `scene_msaa_depth_rbo`.
    pub(crate) scene_msaa_dims: (u32, u32),
    /// Interactive PBF wake RGBA8 texture bound on ocean `TEXTURE0`.
    pub(crate) wake_tex: WebGlTexture,
    /// Allocated `(width, height)` of `wake_tex`.
    pub(crate) wake_dims: (u32, u32),
    /// Lazily compiled Ocean + Origami Boat shader and VAO/VBO resources.
    pub(crate) ocean: Option<WebGl2OceanResources>,
    /// True if Ocean shader compilation failed and should not be retried each frame.
    pub(crate) ocean_init_failed: bool,
    /// Lazily compiled Instanced 3D PBR Open-World shader and VAO/VBO resources.
    pub(crate) world3d: Option<WebGl2World3dResources>,
    /// True if World3d shader compilation failed and should not be retried each frame.
    pub(crate) world3d_init_failed: bool,
    /// Lazily initialized quantized PBR + GPU skinning + mipmap streaming pipeline (`DirectGpuScenePass::PbrScene`).
    pub(crate) pbr: Option<WebGl2PbrResources>,
}

/// Resident WebGL2 mipmapped texture slot supporting incremental `texSubImage2D` and `TEXTURE_BASE_LEVEL` streaming.
#[derive(Clone)]
pub(crate) struct WebGl2ResidentMipTexture {
    /// Backing immutable-storage mipmapped `WebGlTexture`.
    pub(crate) tex: WebGlTexture,
    /// Base `LOD0` width in texels.
    pub(crate) base_width: u32,
    /// Base `LOD0` height in texels.
    pub(crate) base_height: u32,
    /// Total allocated mipmap levels.
    pub(crate) total_mips: u8,
    /// Active `TEXTURE_BASE_LEVEL` clamp (`0 = FullRes`, higher = mip-tail).
    pub(crate) min_lod_clamp: u8,
}

/// Resident WebGL2 `DirectGpuScenePass::PbrScene` shaders (with `KHR_parallel_shader_compile`), VAO/VBO/EBO, RGBA32F data textures, and mipmap pool.
#[derive(Clone)]
pub(crate) struct WebGl2PbrResources {
    /// Compiled sky backdrop program for `PbrScene`.
    pub(crate) sky_program: WebGlProgram,
    /// Compiled unified quantized PBR + skinning + morph program.
    pub(crate) scene_program: WebGlProgram,
    /// True once both programs have finished async `KHR_parallel_shader_compile` linking and uniform lookup.
    pub(crate) programs_ready: bool,
    /// True when either PBR shader program permanently failed linking so frames do not spin retrying.
    pub(crate) programs_failed: bool,
    /// True when the active WebGL2 context exposes `KHR_parallel_shader_compile`.
    pub(crate) parallel_compile: bool,
    /// `u_view_proj` location on `sky_program` for world-space sky ray unprojection.
    pub(crate) sky_vp_loc: Option<WebGlUniformLocation>,
    /// `u_camera_pos_exposure` location on `sky_program`.
    pub(crate) sky_cam_loc: Option<WebGlUniformLocation>,
    /// `u_sun_dir_fog` location on `sky_program`.
    pub(crate) sky_sun_fog_loc: Option<WebGlUniformLocation>,
    /// `u_sun_color_ambient` location on `sky_program`.
    pub(crate) sky_sun_col_loc: Option<WebGlUniformLocation>,
    /// `u_sky_horizon_tod` location on `sky_program`.
    pub(crate) sky_hor_loc: Option<WebGlUniformLocation>,
    /// `u_sky_zenith_agx` location on `sky_program`.
    pub(crate) sky_zen_agx_loc: Option<WebGlUniformLocation>,
    /// `u_view_proj` location on `scene_program`.
    pub(crate) vp_loc: Option<WebGlUniformLocation>,
    /// `u_camera_pos_exposure` location on `scene_program`.
    pub(crate) cam_exp_loc: Option<WebGlUniformLocation>,
    /// `u_sun_dir_fog` location on `scene_program`.
    pub(crate) sun_fog_loc: Option<WebGlUniformLocation>,
    /// `u_sun_color_ambient` location on `scene_program`.
    pub(crate) sun_col_loc: Option<WebGlUniformLocation>,
    /// `u_sky_horizon_tod` location on `scene_program`.
    pub(crate) hor_loc: Option<WebGlUniformLocation>,
    /// `u_sky_zenith_agx` location on `scene_program`.
    pub(crate) zen_agx_loc: Option<WebGlUniformLocation>,
    /// `u_ibl_sh[0]` location on `scene_program`.
    pub(crate) ibl_sh_loc: Option<WebGlUniformLocation>,
    /// `u_batch_params` location on `scene_program`.
    pub(crate) batch_params_loc: Option<WebGlUniformLocation>,
    /// `u_draw_offsets` location on `scene_program`.
    pub(crate) draw_offsets_loc: Option<WebGlUniformLocation>,
    /// `u_morph_weights[0]` location on `scene_program`.
    pub(crate) morph_weights_loc: Option<WebGlUniformLocation>,
    /// VAO binding 24-byte `QuantizedVertex3D`, 16-byte `QuantizedSkinVertex3D`, `u32` EBO, and 112-byte instanced `GpuPbrInstance3D`.
    pub(crate) vao: WebGlVertexArrayObject,
    /// Static 24-byte `QuantizedVertex3D` VBO uploaded once per mesh revision.
    pub(crate) vert_vbo: WebGlBuffer,
    /// Allocated byte capacity of `vert_vbo`.
    pub(crate) vert_cap: usize,
    /// Cached per-vertex attribute byte offset (`base_vertex * 24`) on `vao`.
    pub(crate) vert_base_off: i32,
    /// Static `u32` triangle index EBO uploaded once per mesh revision.
    pub(crate) idx_ebo: WebGlBuffer,
    /// Allocated byte capacity of `idx_ebo`.
    pub(crate) idx_cap: usize,
    /// Static 16-byte `QuantizedSkinVertex3D` VBO uploaded once per mesh revision.
    pub(crate) skin_vbo: WebGlBuffer,
    /// Allocated byte capacity of `skin_vbo`.
    pub(crate) skin_cap: usize,
    /// Cached skinning attribute byte offset (`base_vertex * 16`) on `vao`.
    pub(crate) skin_base_off: i32,
    /// True when the uploaded mesh buffer includes per-vertex skinning weights.
    pub(crate) has_skin_verts: bool,
    /// Uploaded `GpuPbrMeshBuffer::revision`.
    pub(crate) mesh_rev: u64,
    /// Dynamic 112-byte `GpuPbrInstance3D` VBO.
    pub(crate) inst_vbo: WebGlBuffer,
    /// Allocated byte capacity of `inst_vbo`.
    pub(crate) inst_cap: usize,
    /// Cached instanced attribute byte offset on `vao`.
    pub(crate) inst_base_off: i32,
    /// Scratch `PIXEL_UNPACK_BUFFER` uploading raw `f32` bytes into `RGBA32F` data textures with zero JS `Float32Array` conversion.
    pub(crate) pbo: WebGlBuffer,
    /// `RGBA32F` skeletal bone palette texture (`TEXTURE5`).
    pub(crate) bone_tex: WebGlTexture,
    /// `RGBA32F` Principled BSDF material data texture (`TEXTURE6`).
    pub(crate) mat_tex: WebGlTexture,
    /// `RGBA32F` packed local light data texture (`TEXTURE7`).
    pub(crate) light_tex: WebGlTexture,
    /// `RGBA32F` morph target delta data texture (`TEXTURE8`).
    pub(crate) morph_tex: WebGlTexture,
    /// 1x1 fallback white RGBA8 texture for unbound PBR material texture slots.
    pub(crate) dummy_white_tex: WebGlTexture,
    /// Resident mipmapped PBR texture pool keyed by `texture_slot`.
    pub(crate) textures: HashMap<u32, WebGl2ResidentMipTexture>,
    /// Reusable flat `f32` packing buffer for `RGBA32F` data texture uploads (zero steady-state allocation).
    pub(crate) data_tex_scratch: Vec<f32>,
}

/// One sibling tiled WebGL2 `<canvas>` slice rendering a disjoint physical sub-rect of an oversized viewport (`> GL_MAX_TEXTURE_SIZE`).
#[derive(Clone)]
pub(crate) struct WebGl2TileCanvas {
    /// Mounted sibling `<canvas data-euv-canvas-role="tile">` element.
    pub(crate) canvas: HtmlCanvasElement,
    /// Independent WebGL2 context locked to this tile canvas.
    pub(crate) gl2: WebGl2RenderingContext,
    /// Compiled instanced uber-shader pipeline for this tile canvas.
    pub(crate) instanced: WebGl2InstancedPipeline,
    /// Last applied tile CSS geometry `(phys_x, phys_y, tile_w, tile_h, req_w, req_h)` avoiding per-frame DOM `style` attribute writes.
    pub(crate) last_style_geom: (u32, u32, u32, u32, u32, u32),
}

/// Compiled WebGL2 64-byte instanced uber-shader pipeline drawing all `PrimKind` variants via `draw_arrays_instanced` with persistent glyph and image atlases.
#[derive(Clone)]
pub(crate) struct WebGl2InstancedPipeline {
    /// Compiled `GLSL_ES3_UI_VERTEX_SHADER` + `GLSL_ES3_UI_FRAGMENT_SHADER` program.
    pub(crate) program: WebGlProgram,
    /// Persistent VAO binding `a_corner` (`location 0`) and 64-byte instanced `GpuPrimitiveInstance` attributes (`locations 1..=5`).
    pub(crate) vao: WebGlVertexArrayObject,
    /// Dynamic `GL_STREAM_DRAW` instance buffer receiving 64-byte `GpuPrimitiveInstance` slices directly from WASM linear memory.
    pub(crate) instance_vbo: WebGlBuffer,
    /// Currently allocated GPU byte capacity of `instance_vbo`.
    pub(crate) instance_vbo_cap_bytes: usize,
    /// Cached byte offset bound on instanced attribute slots `1..=5` of `vao` for single-upload batch draws.
    pub(crate) instance_vbo_base_off: i32,
    /// Reusable contiguous CPU staging buffer packing all visible batches for a single per-frame VBO upload.
    pub(crate) instance_scratch: Vec<GpuPrimitiveInstance>,
    /// Reusable per-frame `(batch_idx, prim_start, prim_count, scissor_rect)` slices referencing `instance_scratch`.
    pub(crate) batch_ranges_scratch: Vec<(usize, usize, usize, [i32; 4])>,
    /// Cached `u_viewport` uniform location.
    pub(crate) viewport_loc: Option<WebGlUniformLocation>,
    /// Cached `u_scroll_offset` uniform location.
    pub(crate) scroll_loc: Option<WebGlUniformLocation>,
    /// Cached `u_tile_origin` uniform location for multi-canvas tiled WebGL2 presentation.
    pub(crate) tile_origin_loc: Option<WebGlUniformLocation>,
    /// Resident R8 glyph coverage atlas texture bound on `TEXTURE0`.
    pub(crate) glyph_r8_tex: Option<WebGlTexture>,
    /// Allocated R8 glyph atlas width in pixels.
    pub(crate) glyph_r8_w: u32,
    /// Allocated R8 glyph atlas height in pixels.
    pub(crate) glyph_r8_h: u32,
    /// Resident RGBA8 color glyph atlas texture bound on `TEXTURE1`.
    pub(crate) glyph_rgba8_tex: Option<WebGlTexture>,
    /// Resident RGBA8 image atlas texture bound on `TEXTURE2`.
    pub(crate) image_atlas_tex: Option<WebGlTexture>,
    /// Allocated RGBA8 image atlas width in pixels.
    pub(crate) image_atlas_w: u32,
    /// Allocated RGBA8 image atlas height in pixels.
    pub(crate) image_atlas_h: u32,
    /// Resident external/3D/fluid render target texture bound on `TEXTURE3`.
    pub(crate) external_tex: Option<WebGlTexture>,
    /// Cached `GL_MAX_TEXTURE_SIZE` queried once at initialization (avoids per-frame GPU sync stall).
    pub(crate) max_tex_dim: u32,
    /// Compiled Dual-Kawase `BackdropBlur` program (`GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER` + `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER`).
    pub(crate) blur_program: Option<WebGlProgram>,
    /// `u_texel_size` uniform location on `blur_program`.
    pub(crate) blur_texel_loc: Option<WebGlUniformLocation>,
    /// `u_blur_offset` uniform location on `blur_program`.
    pub(crate) blur_offset_loc: Option<WebGlUniformLocation>,
    /// `u_blur_pass_mode` uniform location on `blur_program`.
    pub(crate) blur_mode_loc: Option<WebGlUniformLocation>,
    /// `u_clip_uv` uniform location on `blur_program` clamping Dual-Kawase taps inside the active clip region.
    pub(crate) blur_clip_uv_loc: Option<WebGlUniformLocation>,
    /// Offscreen scene FBO capturing pre-blur UI layers.
    pub(crate) blur_scene_fbo: Option<WebGlFramebuffer>,
    /// Offscreen scene RGBA8 color texture bound to `blur_scene_fbo`.
    pub(crate) blur_scene_tex: Option<WebGlTexture>,
    /// Offscreen half-resolution Dual-Kawase downsample FBO.
    pub(crate) blur_half_fbo: Option<WebGlFramebuffer>,
    /// Offscreen half-resolution RGBA8 texture bound to `blur_half_fbo`.
    pub(crate) blur_half_tex: Option<WebGlTexture>,
    /// Offscreen full-resolution Dual-Kawase upsample FBO.
    pub(crate) blur_full_fbo: Option<WebGlFramebuffer>,
    /// Offscreen full-resolution RGBA8 blurred texture bound on `TEXTURE3` during blur batch draw.
    pub(crate) blur_full_tex: Option<WebGlTexture>,
    /// Physical `(width, height)` currently allocated for the Dual-Kawase blur FBOs.
    pub(crate) blur_dims: (u32, u32),
    /// Lazily compiled hardware GPU Ocean and 3D PBR offscreen scene pipeline.
    pub(crate) scene_gl: Option<WebGl2ScenePipeline>,
    /// Latest window-level R8 glyph atlas revision synchronized into this context's `TEXTURE0`.
    pub(crate) synced_glyph_r8_rev: u64,
    /// Latest window-level RGBA8 image atlas revision synchronized into this context's `TEXTURE2`.
    pub(crate) synced_image_rgba8_rev: u64,
}

/// Borrowed uniform location bundle passed to `web_draw_gl2_direct_batches`.
pub(crate) struct WebGl2DirectUniforms<'a> {
    /// `u_view` physical viewport uniform location.
    pub(crate) view_loc: Option<&'a WebGlUniformLocation>,
    /// `u_rect` primitive bounds uniform location.
    pub(crate) rect_loc: Option<&'a WebGlUniformLocation>,
    /// `u_color` primitive RGBA color uniform location.
    pub(crate) color_loc: Option<&'a WebGlUniformLocation>,
}

/// Compiled WebGL2 direct GPU primitive pipeline handles returned by `web_init_gl2_direct_pipeline`.
pub(crate) struct WebGl2DirectPipeline {
    /// Compiled direct primitive `WebGlProgram`.
    pub(crate) program: WebGlProgram,
    /// `u_view` physical viewport uniform location.
    pub(crate) view_loc: Option<WebGlUniformLocation>,
    /// `u_rect` primitive bounds uniform location.
    pub(crate) rect_loc: Option<WebGlUniformLocation>,
    /// `u_color` primitive RGBA color uniform location.
    pub(crate) color_loc: Option<WebGlUniformLocation>,
}

/// Shared WebGL2 context loss/restore flags and retained DOM listener handles for a `<canvas>`.
pub(crate) struct WebGl2ContextListeners {
    /// Shared flag set to `true` while WebGL2 context is lost.
    pub(crate) lost: Rc<Cell<bool>>,
    /// Shared flag set to `true` after `webglcontextrestored` fires until pipelines are rebuilt.
    pub(crate) restored: Rc<Cell<bool>>,
    /// Retained `webglcontextlost` DOM listener handle.
    pub(crate) lost_listener: Option<WebDomEventListener>,
    /// Retained `webglcontextrestored` DOM listener handle.
    pub(crate) restored_listener: Option<WebDomEventListener>,
}

/// Compiled WebGL2 fullscreen blit pipeline handles returned by `web_init_gl2_blit_pipeline`.
pub(crate) struct WebGl2BlitPipeline {
    /// Compiled fullscreen blit `WebGlProgram`.
    pub(crate) program: WebGlProgram,
    /// Resident WebGL2 texture object.
    pub(crate) texture: Option<WebGlTexture>,
    /// Optional `u_view` drawing-buffer size uniform location.
    pub(crate) view_loc: Option<WebGlUniformLocation>,
    /// Cached `GL_MAX_TEXTURE_SIZE` queried once at pipeline creation.
    pub(crate) max_tex_dim: u32,
}

/// Initialized DOM canvas surface bundle returned by `web_create_canvas` or `web_create_independent_canvas`.
pub(crate) struct WebCanvasSurface {
    /// Mounted `<canvas>` element.
    pub(crate) canvas: HtmlCanvasElement,
    /// Selected graphics context tier (`WebGpu`, `WebGl2`, or fallback `Canvas2d`).
    pub(crate) context_kind: WebCanvasContextKind,
    /// Active presentation mode (`GpuDirect`, `GpuUpload`, or `Software`).
    pub(crate) presentation_mode: WebPresentationMode,
    /// Whether browser `navigator.gpu` WebGPU capability was detected.
    pub(crate) webgpu_available: bool,
    /// Optional hardware-composited `WebGl2RenderingContext`.
    pub(crate) gl2: Option<WebGl2RenderingContext>,
    /// Optional compiled WebGL2 64-byte instanced uber-shader pipeline (`draw_arrays_instanced`, zero CPU raster).
    pub(crate) gl2_instanced: Option<WebGl2InstancedPipeline>,
    /// Optional compiled WebGL2 direct GPU primitive program (`cpu_mirror_active = false`).
    pub(crate) gl2_direct_program: Option<WebGlProgram>,
    /// Optional `u_view` uniform location for direct GPU primitive rendering.
    pub(crate) gl2_direct_view_loc: Option<WebGlUniformLocation>,
    /// Optional `u_rect` uniform location for direct GPU primitive rendering.
    pub(crate) gl2_direct_rect_loc: Option<WebGlUniformLocation>,
    /// Optional `u_color` uniform location for direct GPU primitive rendering.
    pub(crate) gl2_direct_color_loc: Option<WebGlUniformLocation>,
    /// Optional compiled WebGL2 fullscreen blit program (`GpuUpload`).
    pub(crate) gl2_program: Option<WebGlProgram>,
    /// Optional resident WebGL2 texture object.
    pub(crate) gl2_texture: Option<WebGlTexture>,
    /// Optional `u_view` drawing-buffer size uniform location of the blit program.
    pub(crate) gl2_view_loc: Option<WebGlUniformLocation>,
    /// Cached `GL_MAX_TEXTURE_SIZE` for the active WebGL2 context.
    pub(crate) gl2_max_tex_dim: u32,
    /// Shared flag set on `webglcontextlost` and cleared on `webglcontextrestored`.
    pub(crate) gl2_context_lost: Rc<Cell<bool>>,
    /// Shared flag raised on `webglcontextrestored` so the next frame rebuilds all GPU pipelines and atlases.
    pub(crate) gl2_context_restored: Rc<Cell<bool>>,
    /// Retained `webglcontextlost` DOM listener handle detached cleanly on canvas teardown.
    pub(crate) gl2_lost_listener: Option<WebDomEventListener>,
    /// Retained `webglcontextrestored` DOM listener handle detached cleanly on canvas teardown.
    pub(crate) gl2_restored_listener: Option<WebDomEventListener>,
    /// Optional last-resort `CanvasRenderingContext2d`.
    pub(crate) ctx2d: Option<CanvasRenderingContext2d>,
}

/// Truthful browser presentation telemetry separating `GpuDirect`, `GpuUpload`, and `Software` and always tagging rAF as `SubmissionProxy`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct WebPresentTelemetry {
    /// Active Web presentation mode (`GpuDirect`, `GpuUpload`, or `Software`).
    #[get(type(copy))]
    pub(crate) mode: WebPresentationMode,
    /// Explicit CPU-mirror telemetry flag (`false` for `GpuDirect`; `true` for `GpuUpload` and `Software`).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Exact framebuffer bytes uploaded via WebGL2 `texSubImage2D`/`texImage2D` or Canvas2D `putImageData` (`0` for `GpuDirect`).
    #[get(type(copy))]
    pub(crate) upload_bytes: u64,
    /// Number of GPU primitives drawn directly on WebGL2 in the latest `GpuDirect` frame (`0` on upload/2D).
    #[get(type(copy))]
    pub(crate) primitive_count: u32,
    /// Truthful timing source (`SubmissionProxy` for browser rAF without compositor proof).
    #[get(type(copy))]
    pub(crate) present_timing_source: WebPresentTimingSource,
    /// Monotonic generation ID of the currently visible foreground `<canvas>`.
    #[get(type(copy))]
    pub(crate) active_canvas_generation: u64,
    /// Total atomic independent-canvas handoff swaps completed.
    #[get(type(copy))]
    pub(crate) handoff_swaps_completed: u64,
    /// Total aborted candidate handoffs where the previous active `<canvas>` remained untouched.
    #[get(type(copy))]
    pub(crate) handoff_aborts: u64,
    /// Count of browser rAF ticks recorded strictly as submission proxies.
    #[get(type(copy))]
    pub(crate) raf_callback_count: u64,
}

/// Hidden independent sibling `<canvas>` pre-warming a candidate context before atomic frame-boundary visibility swap.
#[derive(Clone, CustomDebug, Data)]
pub(crate) struct WebStandbyCanvasTarget {
    /// Monotonic generation identifier assigned to this independent `<canvas>`.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Target presentation mode (`GpuDirect`, `GpuUpload`, or `Software`).
    #[get(type(copy))]
    pub(crate) target_mode: WebPresentationMode,
    /// Locked browser context family (`WebGpu`, `WebGl2`, or `Canvas2d`).
    #[get(type(copy))]
    pub(crate) context_kind: WebCanvasContextKind,
    /// Backing DOM `<canvas>` element mounted hidden behind the active canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) canvas: HtmlCanvasElement,
    /// Optional WebGL2 context on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2: Option<WebGl2RenderingContext>,
    /// Optional compiled WebGL2 64-byte instanced uber-shader pipeline on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_instanced: Option<WebGl2InstancedPipeline>,
    /// Optional direct primitive WebGL2 program on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_program: Option<WebGlProgram>,
    /// Optional `u_view` location for standby direct primitive program.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_view_loc: Option<WebGlUniformLocation>,
    /// Optional `u_rect` location for standby direct primitive program.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_rect_loc: Option<WebGlUniformLocation>,
    /// Optional `u_color` location for standby direct primitive program.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_color_loc: Option<WebGlUniformLocation>,
    /// Optional blit WebGL2 program on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_program: Option<WebGlProgram>,
    /// Optional resident WebGL2 texture on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_texture: Option<WebGlTexture>,
    /// Optional `u_view` uniform location on standby blit program.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_view_loc: Option<WebGlUniformLocation>,
    /// Cached `GL_MAX_TEXTURE_SIZE` for standby WebGL2 context.
    #[get(type(copy))]
    pub(crate) gl2_max_tex_dim: u32,
    /// Allocated standby texture width in pixels.
    #[get(type(copy))]
    pub(crate) gl2_tex_width: u32,
    /// Allocated standby texture height in pixels.
    #[get(type(copy))]
    pub(crate) gl2_tex_height: u32,
    /// Shared flag set on standby `webglcontextlost`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_context_lost: Rc<Cell<bool>>,
    /// Shared flag raised on standby `webglcontextrestored`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_context_restored: Rc<Cell<bool>>,
    /// Retained standby `webglcontextlost` listener handle.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_lost_listener: Option<WebDomEventListener>,
    /// Retained standby `webglcontextrestored` listener handle.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_restored_listener: Option<WebDomEventListener>,
    /// Optional 2D context on this standby canvas.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) ctx2d: Option<CanvasRenderingContext2d>,
    /// True once a candidate first frame rendered cleanly onto this hidden canvas.
    #[get(type(copy))]
    pub(crate) ready: bool,
    /// Physical width of the pre-warmed candidate frame.
    #[get(type(copy))]
    pub(crate) ready_width: u32,
    /// Physical height of the pre-warmed candidate frame.
    #[get(type(copy))]
    pub(crate) ready_height: u32,
    /// Scene revision matching the pre-warmed candidate frame.
    #[get(type(copy))]
    pub(crate) ready_scene_version: u64,
}

/// Browser canvas window record storing live DOM `HtmlCanvasElement`, GPU/WebGL2/2D context, independent standby canvas, and telemetry.
#[derive(Clone, CustomDebug, Data)]
pub struct WebWindowRecord {
    /// Declarative window configuration.
    pub(crate) config: WindowConfig,
    /// Live window state and DPR metrics.
    #[get(type(copy))]
    pub(crate) state: WindowState,
    /// Assigned canvas registration identifier.
    #[get(type(copy))]
    pub(crate) canvas_id: u32,
    /// Active graphics context tier (`WebGpu`, `WebGl2`, or last-resort `Canvas2d`).
    #[get(type(copy))]
    pub(crate) context_kind: WebCanvasContextKind,
    /// Active presentation mode (`GpuDirect`, `GpuUpload`, or `Software`).
    #[get(type(copy))]
    pub(crate) presentation_mode: WebPresentationMode,
    /// Explicit CPU-mirror flag (`false` for `GpuDirect`; `true` for `GpuUpload` and `Software`).
    #[get(type(copy))]
    pub(crate) cpu_mirror_active: bool,
    /// Monotonic generation ID of the active foreground `<canvas>`.
    #[get(type(copy))]
    pub(crate) active_canvas_generation: u64,
    /// Backing DOM canvas element.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) canvas: Option<HtmlCanvasElement>,
    /// Whether browser `navigator.gpu` WebGPU capability was detected on this window.
    #[get(type(copy))]
    pub(crate) webgpu_available: bool,
    /// Active hardware-composited `WebGl2RenderingContext` when WebGL2 is bound.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2: Option<WebGl2RenderingContext>,
    /// Compiled WebGL2 64-byte instanced uber-shader pipeline (`draw_arrays_instanced`, zero CPU pixel raster).
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_instanced: Option<WebGl2InstancedPipeline>,
    /// Compiled WebGL2 direct GPU primitive program (`GpuDirect`, zero CPU pixel mirror).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_program: Option<WebGlProgram>,
    /// `u_view` uniform location for direct WebGL2 primitive rendering.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_view_loc: Option<WebGlUniformLocation>,
    /// `u_rect` uniform location for direct WebGL2 primitive rendering.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_rect_loc: Option<WebGlUniformLocation>,
    /// `u_color` uniform location for direct WebGL2 primitive rendering.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_direct_color_loc: Option<WebGlUniformLocation>,
    /// Compiled fullscreen blit `WebGlProgram` for WebGL2 dirty-rect texture presentation.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_program: Option<WebGlProgram>,
    /// Resident WebGL2 texture object backing dirty-rect `texSubImage2D` uploads.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_texture: Option<WebGlTexture>,
    /// `u_view` drawing-buffer size uniform location enabling 1:1 `texelFetch` presentation.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) gl2_view_loc: Option<WebGlUniformLocation>,
    /// Cached `GL_MAX_TEXTURE_SIZE` queried once at WebGL2 initialization.
    #[get(type(copy))]
    pub(crate) gl2_max_tex_dim: u32,
    /// Allocated WebGL2 texture width in pixels.
    #[get(type(copy))]
    pub(crate) gl2_tex_width: u32,
    /// Allocated WebGL2 texture height in pixels.
    #[get(type(copy))]
    pub(crate) gl2_tex_height: u32,
    /// Shared flag set on `webglcontextlost` and cleared on `webglcontextrestored`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_context_lost: Rc<Cell<bool>>,
    /// Shared flag raised on `webglcontextrestored` so the next frame rebuilds all GPU pipelines and atlases.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_context_restored: Rc<Cell<bool>>,
    /// Retained `webglcontextlost` DOM listener handle detached cleanly on window close or canvas swap.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_lost_listener: Option<WebDomEventListener>,
    /// Retained `webglcontextrestored` DOM listener handle detached cleanly on window close or canvas swap.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) gl2_restored_listener: Option<WebDomEventListener>,
    /// Last-resort 2D software blit context (only acquired when WebGPU & WebGL2 are unavailable).
    #[debug(skip)]
    #[get(skip)]
    pub(crate) ctx2d: Option<CanvasRenderingContext2d>,
    /// Optional hidden independent sibling `<canvas>` pre-warming a candidate backend before atomic frame-boundary handoff.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) standby_canvas: Option<WebStandbyCanvasTarget>,
    /// Latest browser presentation telemetry snapshot.
    #[get(type(copy))]
    pub(crate) last_telemetry: WebPresentTelemetry,
    /// Attached browser `ResizeObserver` watching canvas layout changes without polling reflows.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) resize_observer: Option<Object>,
    /// Active sibling tiled WebGL2 canvases for lossless physical surfaces exceeding `GL_MAX_TEXTURE_SIZE`.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) tiled_canvases: Vec<WebGl2TileCanvas>,
    /// Last applied DOM `data-euv-tiled` grid `(columns, rows)` (`(0, 0)` unset, `(1, 1)` single-canvas untiled).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) active_tile_grid: (u32, u32),
    /// Latest full R8 glyph atlas snapshot cached for seeding newly created tiled or returning main WebGL2 contexts.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cached_glyph_r8_atlas: Option<DirectGpuAtlasUpload>,
    /// Monotonic revision counter incremented whenever `cached_glyph_r8_atlas` updates.
    #[get(type(copy))]
    pub(crate) cached_glyph_r8_rev: u64,
    /// Latest full RGBA8 image atlas snapshot cached for seeding newly created tiled or returning main WebGL2 contexts.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) cached_image_rgba8_atlas: Option<DirectGpuAtlasUpload>,
    /// Monotonic revision counter incremented whenever `cached_image_rgba8_atlas` updates.
    #[get(type(copy))]
    pub(crate) cached_image_rgba8_rev: u64,
    /// Active CSS cursor keyword preserved across `WindowCommand::SetSize` and canvas handoffs.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) active_cursor: &'static str,
    /// Whether IME composition is currently enabled for this browser canvas window.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) ime_enabled: bool,
    /// Logical-pixel IME anchor rectangle supplied by the most recent `WindowCommand::SetIme`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) ime_rect: Rect,
    /// Last inline CSS `style` string written to the active `<canvas>` for deduplicating live viewport resyncs.
    #[get(pub(crate))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) last_canvas_css_style: String,
}

/// Direct Browser WebAssembly (`web-sys` WebGPU / WebGL2 / Canvas2D / DOM Events) platform backend.
#[derive(Data, Debug)]
pub struct WebPlatform {
    /// Monotonic window handle allocator.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) next_id: u64,
    /// Active web canvas windows.
    pub(crate) windows: HashMap<WindowId, WebWindowRecord>,
    /// Queued browser pointer, keyboard, wheel, and resize events.
    pub(crate) pending_events: Vec<WindowEvent>,
    /// Clipboard cache.
    #[get(skip)]
    pub(crate) clipboard_cache: Option<String>,
    /// Last observed `document.hidden` visibility state.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_hidden: bool,
    /// Last observed `navigator.onLine` connectivity state.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_online: bool,
    /// Last observed browser dark/light appearance mode.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_theme: ThemeMode,
    /// Last observed browser BCP-47 locale tag.
    #[get(pub(crate))]
    #[set(pub(crate))]
    pub(crate) last_locale: String,
    /// Last measured CSS `env(safe-area-inset-*)` insets in logical CSS pixels.
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) last_safe_area: SafeAreaInsets,
    /// Measured browser display refresh rate in Hertz (`60.0` default, updated from `requestAnimationFrame` cadence).
    #[get(pub(crate), type(copy))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) refresh_rate_hz: f32,
    /// Whether the browser `requestAnimationFrame` loop is paused while hidden/backgrounded.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pump_paused: bool,
    /// Demand-driven `rAF` dirty flag (`true` when input, signal, or animation requires a frame; `false` sleeps at 0 Hz).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) needs_frame: bool,
    /// Whether a browser `requestAnimationFrame` callback is currently scheduled.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) raf_scheduled: bool,
    /// Active `requestAnimationFrame` handle (`0` when no frame callback is armed).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) raf_handle: i32,
    /// Persistent `window.localStorage` storage handle with graceful in-memory fallback.
    pub(crate) storage: PlatformStorageHandle,
    /// Last observed browser `document.pointerLockElement` state for deduplicating `WindowEvent::PointerLockChanged`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_pointer_locked: bool,
}

/// Thread-local sensor fusion state bridging browser `devicemotion` and `deviceorientation` events into `DeviceMotionSample`.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct WebDeviceMotionState {
    /// Whether `devicemotion` and `deviceorientation` DOM listeners have already been attached.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) listeners_attached: bool,
    /// Whether at least one `devicemotion` callback has delivered live inertial readings.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) has_motion_event: bool,
    /// Latest device-frame gravity vector derived from `deviceorientation` (`+X_right, +Y_up, +Z_out`, `m/s²`).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) orient_gravity_dev: Option<[f32; 3]>,
    /// Latest azimuth/yaw angle in radians from `deviceorientation.alpha`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) last_yaw_rad: f32,
    /// Low-pass filtered device-frame gravity fallback used when `event.acceleration` is null.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) filtered_gravity_dev: Option<[f32; 3]>,
    /// Auto-detected sign multiplier converting raw `accelerationIncludingGravity` to downward gravity (`-1.0` W3C / `+1.0` Safari).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) gravity_sign: f32,
    /// Whether `pending_sample` holds an unread sensor update for `WebPlatform::poll_events`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) has_pending_sample: bool,
    /// Most recently fused screen-aligned `DeviceMotionSample` pending delivery into `WebPlatform::poll_events`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    pub(crate) pending_sample: DeviceMotionSample,
}

/// Cached CSS geometry, opacity, and visibility snapshot deduplicating DOM style writes for the pooled WebView `<iframe>`.
#[derive(Clone, Copy, Debug, Getter, PartialEq)]
pub(crate) struct WebWebViewFrameCache {
    /// Last applied horizontal translation in logical CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) left_px: f32,
    /// Last applied vertical translation in logical CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) top_px: f32,
    /// Last applied CSS width in logical pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) width_px: f32,
    /// Last applied CSS height in logical pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) height_px: f32,
    /// Last applied opacity in `0.0..=1.0`.
    #[get(pub(crate), type(copy))]
    pub(crate) alpha_val: f32,
    /// Whether the pooled `<iframe>` is currently displayed.
    #[get(pub(crate), type(copy))]
    pub(crate) visible: bool,
}

/// Live browser visual-viewport CSS bounds and layout-viewport match flag for mobile soft-keyboard alignment.
#[derive(Clone, Copy, Debug, Getter, New, PartialEq)]
pub(crate) struct WebViewportCssGeometry {
    /// Active CSS viewport width in CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) width: f64,
    /// Active CSS viewport height in CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) height: f64,
    /// Visual-viewport horizontal scroll offset from the layout viewport origin in CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) offset_left: f64,
    /// Visual-viewport vertical scroll offset from the layout viewport origin in CSS pixels.
    #[get(pub(crate), type(copy))]
    pub(crate) offset_top: f64,
    /// `true` when the visual viewport matches the full layout viewport (`inset:0;width:100%;height:100%`).
    #[get(pub(crate), type(copy))]
    pub(crate) matches_layout_viewport: bool,
}
