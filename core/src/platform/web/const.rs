use super::*;

/// HTML tag name created when mounting a cross-platform canvas surface.
pub(crate) const WEB_CANVAS_TAG: &str = "canvas";

/// CSS custom property exposing `env(safe-area-inset-top)` without DOM mutation or layout reflow.
pub(crate) const WEB_CSS_SAFE_TOP: &str = "--euv-safe-top";

/// CSS custom property exposing `env(safe-area-inset-right)` without DOM mutation or layout reflow.
pub(crate) const WEB_CSS_SAFE_RIGHT: &str = "--euv-safe-right";

/// CSS custom property exposing `env(safe-area-inset-bottom)` without DOM mutation or layout reflow.
pub(crate) const WEB_CSS_SAFE_BOTTOM: &str = "--euv-safe-bottom";

/// CSS custom property exposing `env(safe-area-inset-left)` without DOM mutation or layout reflow.
pub(crate) const WEB_CSS_SAFE_LEFT: &str = "--euv-safe-left";

/// CSS custom property driving the initial Web document and splash loader background color.
pub(crate) const WEB_LAUNCH_BG_CSS_VAR: &str = "--euv-bg";

/// Browser `localStorage` key persisting the latest rendered root background hex color (`#RRGGBB`).
pub(crate) const WEB_LAUNCH_BG_STORAGE_KEY: &str = "euv_launch_bg";

/// Browser `localStorage` key persisting the dark-luminance flag (`"1"` or `"0"`) matching `euv_launch_bg`.
pub(crate) const WEB_LAUNCH_DARK_STORAGE_KEY: &str = "euv_launch_dark";

/// Inline CSS property name updated on `document.documentElement` to align overscroll with the root surface.
pub(crate) const WEB_LAUNCH_BG_BODY_PROP: &str = "background";

/// CSS `color-scheme` property name updated alongside `--euv-bg`.
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_PROP: &str = "color-scheme";

/// CSS `color-scheme` keyword for dark surfaces.
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_DARK: &str = "dark";

/// CSS `color-scheme` keyword for light surfaces.
pub(crate) const WEB_LAUNCH_COLOR_SCHEME_LIGHT: &str = "light";

/// `window.getComputedStyle` property name.
pub(crate) const WEB_METHOD_GET_COMPUTED_STYLE: &str = "getComputedStyle";

/// `CSSStyleDeclaration.getPropertyValue` property name.
pub(crate) const WEB_METHOD_GET_PROPERTY_VALUE: &str = "getPropertyValue";

/// `navigator.gpu` WebGPU capability property name.
pub(crate) const WEB_PROP_GPU: &str = "gpu";

/// WebGL2 rendering context identifier passed to `HTMLCanvasElement.getContext`.
pub(crate) const WEB_CONTEXT_WEBGL2: &str = "webgl2";

/// WebGL2 context option key disabling alpha compositing overhead.
pub(crate) const WEB_GL_OPT_ALPHA: &str = "alpha";

/// WebGL2 context option key disabling MSAA overhead.
pub(crate) const WEB_GL_OPT_ANTIALIAS: &str = "antialias";

/// WebGL2 context option key disabling depth buffer allocation.
pub(crate) const WEB_GL_OPT_DEPTH: &str = "depth";

/// WebGL2 context option key requesting low-latency desynchronized presentation.
pub(crate) const WEB_GL_OPT_DESYNCHRONIZED: &str = "desynchronized";

/// WebGL2 context option key requesting discrete/high-performance GPU adapter.
pub(crate) const WEB_GL_OPT_POWER_PREF: &str = "powerPreference";

/// WebGL2 `powerPreference` value selecting the highest-throughput GPU.
pub(crate) const WEB_GL_OPT_HIGH_PERFORMANCE: &str = "high-performance";

/// WebGL2 context option key avoiding redundant drawing buffer copies.
pub(crate) const WEB_GL_OPT_PRESERVE_DRAWING: &str = "preserveDrawingBuffer";

/// Canvas and WebGL2 context option key selecting the calibrated output color space.
pub(crate) const WEB_OPT_COLOR_SPACE: &str = "colorSpace";

/// Calibrated sRGB color-space identifier shared across Web Canvas2D and WebGL2 surfaces.
pub(crate) const WEB_COLOR_SPACE_SRGB: &str = "srgb";

/// WebGL2 property configuring the drawing buffer output color space (`drawingBufferColorSpace`).
pub(crate) const WEB_GL_PROP_DRAWING_BUFFER_COLOR_SPACE: &str = "drawingBufferColorSpace";

/// WebGL2 property configuring texture upload unpack color space (`unpackColorSpace`).
pub(crate) const WEB_GL_PROP_UNPACK_COLOR_SPACE: &str = "unpackColorSpace";

/// Global browser `ResizeObserver` constructor name.
pub(crate) const WEB_CTOR_RESIZE_OBSERVER: &str = "ResizeObserver";

/// `ResizeObserver.observe` method name.
pub(crate) const WEB_METHOD_OBSERVE: &str = "observe";

/// `ResizeObserver.disconnect` method name.
pub(crate) const WEB_METHOD_DISCONNECT: &str = "disconnect";

/// `window.visualViewport` property name.
pub(crate) const WEB_PROP_VISUAL_VIEWPORT: &str = "visualViewport";

/// `VisualViewport.width` property name.
pub(crate) const WEB_PROP_WIDTH: &str = "width";

/// `VisualViewport.height` property name.
pub(crate) const WEB_PROP_HEIGHT: &str = "height";

/// `VisualViewport.offsetLeft` property name tracking horizontal visual-viewport pan.
pub(crate) const WEB_PROP_OFFSET_LEFT: &str = "offsetLeft";

/// `VisualViewport.offsetTop` property name tracking vertical visual-viewport pan when a mobile soft keyboard opens.
pub(crate) const WEB_PROP_OFFSET_TOP: &str = "offsetTop";

/// `VisualViewport.scale` property name guarding pinch-zoom from shrinking the layout canvas backing store.
pub(crate) const WEB_PROP_SCALE: &str = "scale";

/// Minimum supported Web `devicePixelRatio` multiplier (supports `<100%` browser zoom cleanly).
pub(crate) const WEB_DPR_MIN: f32 = 0.25;

/// Maximum supported Web `devicePixelRatio` multiplier covering extreme Retina zoom factors losslessly.
pub(crate) const WEB_DPR_MAX: f32 = 16.0;

/// Soft physical Web `<canvas>` axis ceiling (`65536px`) removing the legacy `8192px` clamp on ultrawide/5K/8K viewports.
pub(crate) const WEB_CANVAS_MAX_PHYS_DIM: f64 = 65536.0;

/// Maximum 1:1 tile edge length in physical pixels for tiled lossless Canvas2D presentation above WebGL2 texture limits.
pub(crate) const WEB_TILED_BLIT_CHUNK_DIM: u32 = 4096;

/// Safe hardware upper bound in physical pixels for single-canvas WebGL2 presentation (`min(GL_MAX_TEXTURE_SIZE, 16384)`).
pub(crate) const WEB_GL2_MAX_SINGLE_SURFACE_DIM: u32 = 16384;

/// HTML `data-euv-tiled` attribute recording active lossless multi-tile WebGL2 grid geometry on the primary `<canvas>`.
pub(crate) const WEB_ATTR_DATA_TILED: &str = "data-euv-tiled";

/// Linear-filter scissor margin in physical pixels applied around partial-tile GPU scene passes to prevent seam artifacts.
pub(crate) const WEB_GL2_SCENE_SCISSOR_PAD_PX: i32 = 2;

/// Threshold above `1.0` indicating browser pinch-zoom is active on `window.visualViewport`.
pub(crate) const WEB_PINCH_ZOOM_THRESHOLD: f64 = 1.01;

/// `window.open` target name opening external links in a new browser tab.
pub(crate) const WEB_OPEN_TARGET_BLANK: &str = "_blank";
pub(crate) const WEB_JS_NOTIFICATION: &str = "Notification";
pub(crate) const WEB_JS_PERMISSION: &str = "permission";
pub(crate) const WEB_JS_GRANTED: &str = "granted";
pub(crate) const WEB_JS_BODY: &str = "body";
pub(crate) const WEB_JS_TAG: &str = "tag";
pub(crate) const WEB_JS_SILENT: &str = "silent";
pub(crate) const WEB_JS_ONCLICK: &str = "onclick";

/// `window.open` feature flags preventing reverse tabnabbing on external links.
pub(crate) const WEB_OPEN_FEATURES_SAFE: &str = "noopener,noreferrer";

/// Uniform name binding sampler unit 0 in `WEB_GL2_BLIT_FRAG_SHADER`.
pub(crate) const WEB_GL2_UNIFORM_TEX: &str = "u_tex";

/// Uniform name carrying the physical drawing-buffer size (`vec2`) in `WEB_GL2_BLIT_FRAG_SHADER`.
pub(crate) const WEB_GL2_UNIFORM_VIEW: &str = "u_view";

/// Argument index key for single-argument `Reflect::construct` invocation.
pub(crate) const WEB_REFLECT_ARG0_KEY: &str = "0";

/// Inline style HTML attribute name.
pub(crate) const WEB_ATTR_STYLE: &str = "style";

/// DOM `id` attribute name used to deduplicate injected `<style>` elements.
pub(crate) const WEB_ATTR_ID: &str = "id";

/// HTML `<style>` tag name injected to suppress browser tap-highlight and focus-ring overlays.
pub(crate) const WEB_STYLE_TAG: &str = "style";

/// CSS selector locating the document `<head>` element without extra `web-sys` feature flags.
pub(crate) const WEB_HEAD_SELECTOR: &str = "head";

/// DOM id assigned to the injected zero-highlight browser reset stylesheet.
pub(crate) const WEB_RESET_STYLE_ID: &str = "euv-web-reset";

/// CSS rules suppressing full-canvas tap-highlight blue overlays, touch callouts, and text selection while providing an accessible screen-reader-only ARIA mirror class.
pub(crate) const WEB_RESET_STYLE_CSS: &str = "html,body,canvas{-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas:focus-visible{outline:2px solid #2563eb;outline-offset:-2px;}.euv-sr-only{position:fixed;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;pointer-events:none;}";

/// Media query detecting browser Reduce Motion accessibility preference.
pub(crate) const WEB_REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";

/// Media query detecting browser Increased Contrast accessibility preference.
pub(crate) const WEB_HIGH_CONTRAST_QUERY: &str = "(prefers-contrast: more)";

/// DOM identifier for the visually hidden ARIA accessibility tree mirror container.
pub(crate) const WEB_A11Y_ROOT_ID: &str = "euv-a11y-root";

/// DOM identifier for the visually hidden polite `aria-live` announcer region.
pub(crate) const WEB_A11Y_LIVE_POLITE_ID: &str = "euv-a11y-live-polite";

/// DOM identifier for the visually hidden assertive `aria-live` announcer region.
pub(crate) const WEB_A11Y_LIVE_ASSERTIVE_ID: &str = "euv-a11y-live-assertive";

/// CSS class name applied to visually hidden screen-reader-only ARIA DOM elements.
pub(crate) const WEB_A11Y_SR_ONLY_CLASS: &str = "euv-sr-only";

/// HTML tag names for semantic ARIA mirror nodes.
pub(crate) const WEB_A11Y_DIV_TAG: &str = "div";
pub(crate) const WEB_A11Y_BUTTON_TAG: &str = "button";
pub(crate) const WEB_A11Y_INPUT_TAG: &str = "input";
pub(crate) const WEB_A11Y_TYPE_BUTTON: &str = "button";
pub(crate) const WEB_ATTR_TYPE: &str = "type";
pub(crate) const WEB_ATTR_VALUE: &str = "value";
pub(crate) const WEB_ATTR_ARIA_VALUETEXT: &str = "aria-valuetext";
pub(crate) const WEB_ATTR_ARIA_DESCRIPTION: &str = "aria-description";
pub(crate) const WEB_ATTR_DATA_NODE_GEN: &str = "data-euv-gen";
pub(crate) const WEB_ATTR_DATA_FOCUSED: &str = "data-euv-focused";
pub(crate) const WEB_ATTR_TABINDEX_NEG_ONE: &str = "-1";
pub(crate) const WEB_A11Y_ROOT_LABEL: &str = "Application";
pub(crate) const WEB_EVENT_CLICK: &str = "click";
pub(crate) const WEB_EVENT_FOCUSIN: &str = "focusin";
pub(crate) const WEB_EVENT_KEYDOWN: &str = "keydown";
pub(crate) const WEB_KEY_ENTER: &str = "Enter";
pub(crate) const WEB_KEY_SPACE: &str = " ";
pub(crate) const WEB_A11Y_ROOT_STYLE: &str = "position:fixed;top:0;right:0;bottom:0;left:0;inset:0;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap;border:0;margin:0;padding:0;";

/// HTML attribute names used for ARIA mirror synchronization.
pub(crate) const WEB_ATTR_ROLE: &str = "role";
pub(crate) const WEB_ATTR_ARIA_LABEL: &str = "aria-label";
pub(crate) const WEB_ATTR_ARIA_DISABLED: &str = "aria-disabled";
pub(crate) const WEB_ATTR_ARIA_CHECKED: &str = "aria-checked";
pub(crate) const WEB_ATTR_ARIA_EXPANDED: &str = "aria-expanded";
pub(crate) const WEB_ATTR_ARIA_SELECTED: &str = "aria-selected";
pub(crate) const WEB_ATTR_ARIA_MODAL: &str = "aria-modal";
pub(crate) const WEB_ATTR_ARIA_LEVEL: &str = "aria-level";
pub(crate) const WEB_ATTR_ARIA_LIVE: &str = "aria-live";
pub(crate) const WEB_ATTR_ARIA_ATOMIC: &str = "aria-atomic";
pub(crate) const WEB_ATTR_DATA_NODE: &str = "data-euv-node";
pub(crate) const WEB_ATTR_CLASS: &str = "class";
pub(crate) const WEB_ATTR_TRUE: &str = "true";
pub(crate) const WEB_ATTR_FALSE: &str = "false";

/// Tabindex HTML attribute name enabling keyboard focus on canvas.
pub(crate) const WEB_ATTR_TABINDEX: &str = "tabindex";

/// Default full-viewport body inline CSS eliminating scrollbars, tap highlights, and borders.
pub(crate) const WEB_BODY_STYLE: &str = "margin:0;padding:0;width:100vw;height:100vh;height:100dvh;overflow:hidden;background:#09090b;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;outline:none;";

/// Inline CSS prefix for the full-viewport 1:1 physical canvas surface.
pub(crate) const WEB_CANVAS_STYLE_PREFIX: &str = "position:fixed;top:0;right:0;bottom:0;left:0;width:100%;height:100%;display:block;outline:none;cursor:";

/// Inline CSS fixed-position prefix for a visual-viewport-bound canvas surface when a mobile soft keyboard shrinks or offsets `visualViewport`.
pub(crate) const WEB_CANVAS_STYLE_FIXED_PREFIX: &str = "position:fixed;";

/// Inline CSS mid-section shared between visual-viewport geometry and the active CSS cursor keyword.
pub(crate) const WEB_CANVAS_STYLE_COMMON_MID: &str = "display:block;outline:none;cursor:";

/// Inline CSS suffix disabling browser touch panning, tap-highlight overlays, callouts, and text selection on the active foreground canvas surface.
pub(crate) const WEB_CANVAS_STYLE_SUFFIX: &str = ";margin:0;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;z-index:1;visibility:visible;opacity:1;pointer-events:auto;";

/// DOM `HTMLElement.style` property name for mutating individual CSS properties without clobbering geometry.
pub(crate) const WEB_PROP_STYLE: &str = "style";

/// CSS `cursor` property name mutated directly on `canvas.style` during `WindowCommand::SetCursor`.
pub(crate) const WEB_PROP_CURSOR: &str = "cursor";

/// Inline CSS style keeping a pre-warming standby `<canvas>` hidden underneath the active canvas until atomic frame-boundary handoff.
pub(crate) const WEB_STANDBY_CANVAS_STYLE: &str = "position:fixed;top:0;right:0;bottom:0;left:0;width:100%;height:100%;display:block;outline:none;margin:0;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;z-index:0;visibility:hidden;opacity:0;pointer-events:none;";

/// Legacy `MediaQueryList.addListener` method name used as Safari < 14 fallback.
pub(crate) const WEB_METHOD_ADD_LISTENER: &str = "addListener";

/// HTML `data-euv-canvas-role` attribute name marking active vs standby presentation canvases.
pub(crate) const WEB_ATTR_CANVAS_ROLE: &str = "data-euv-canvas-role";

/// Role attribute value applied to the visible foreground `<canvas>`.
pub(crate) const WEB_CANVAS_ROLE_ACTIVE: &str = "active";

/// Role attribute value applied to a hidden pre-warming standby `<canvas>`.
pub(crate) const WEB_CANVAS_ROLE_STANDBY: &str = "standby";

/// Role attribute value applied to sibling tiled WebGL2 canvases for surfaces exceeding `GL_MAX_TEXTURE_SIZE`.
pub(crate) const WEB_CANVAS_ROLE_TILE: &str = "tile";

/// Fixed-position non-interactive inline CSS prefix for sibling tiled WebGL2 `<canvas>` slices.
pub(crate) const WEB_TILE_CANVAS_STYLE_PREFIX: &str =
    "position:fixed;display:block;outline:none;margin:0;pointer-events:none;z-index:2;";

/// Uniform name carrying the tile physical pixel origin (`vec2`) in `GLSL_ES3_UI_VERTEX_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_TILE_ORIGIN: &str = "u_tile_origin";

/// Uniform name binding the Dual-Kawase blur source texture sampler in `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_BLUR_UNIFORM_TEX: &str = "u_blur_tex";

/// Uniform name carrying the reciprocal source texture dimensions in `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_BLUR_UNIFORM_TEXEL: &str = "u_texel_size";

/// Uniform name carrying the Dual-Kawase blur tap radius in `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_BLUR_UNIFORM_OFFSET: &str = "u_blur_offset";

/// Uniform name selecting Dual-Kawase downsample (`0`) or upsample (`1`) pass.
pub(crate) const WEB_GL2_BLUR_UNIFORM_MODE: &str = "u_blur_pass_mode";

/// Uniform name for packed ocean timing, agitation, horizon, and aspect ratio.
pub(crate) const WEB_GL2_SCENE_UNIFORM_OCEAN_TIME: &str = "u_time_agit_hor_aspect";

/// Uniform name for packed ocean roll cosines and boat waterline UV.
pub(crate) const WEB_GL2_SCENE_UNIFORM_OCEAN_ROLL: &str = "u_roll_boat_uv";

/// Uniform name for packed ocean sun direction and active wake flag.
pub(crate) const WEB_GL2_SCENE_UNIFORM_OCEAN_SUN: &str = "u_sun_dir_wake";

/// Uniform name for ocean PBF interactive wake RGBA8 sampler.
pub(crate) const WEB_GL2_SCENE_UNIFORM_WAKE_TEX: &str = "u_wake_tex";

/// Uniform name for 3D column-major `projection * view` matrix.
pub(crate) const WEB_GL2_SCENE_UNIFORM_VIEW_PROJ: &str = "u_view_proj";

/// Uniform name for 3D camera world position and exposure.
pub(crate) const WEB_GL2_SCENE_UNIFORM_CAM_POS: &str = "u_camera_pos";

/// Uniform name for 3D sun direction and exponential fog density.
pub(crate) const WEB_GL2_SCENE_UNIFORM_SUN_FOG: &str = "u_sun_dir_fog";

/// Uniform name for 3D sun linear radiance and ambient strength.
pub(crate) const WEB_GL2_SCENE_UNIFORM_SUN_COL: &str = "u_sun_color_ambient";

/// Uniform name for 3D atmospheric horizon RGB and time-of-day.
pub(crate) const WEB_GL2_SCENE_UNIFORM_SKY_HOR: &str = "u_sky_horizon_tod";

/// Uniform name for 3D atmospheric zenith RGB and aspect ratio.
pub(crate) const WEB_GL2_SCENE_UNIFORM_SKY_ZEN: &str = "u_sky_zenith_aspect";

/// WebGL2 extension enabling non-blocking asynchronous background shader compilation.
pub(crate) const WEB_GL2_EXT_PARALLEL_SHADER_COMPILE: &str = "KHR_parallel_shader_compile";

/// `COMPLETION_STATUS_KHR` enum constant (`0x91B1`) queried via `getProgramParameter`.
pub(crate) const WEB_GL2_COMPLETION_STATUS_KHR: u32 = 0x91B1;

/// `u_camera_pos_exposure` uniform name for `DirectGpuScenePass::PbrScene`.
pub(crate) const WEB_GL2_PBR_UNIFORM_CAM_EXP: &str = "u_camera_pos_exposure";

/// `u_sky_zenith_agx` uniform name for `DirectGpuScenePass::PbrScene`.
pub(crate) const WEB_GL2_PBR_UNIFORM_SKY_ZEN_AGX: &str = "u_sky_zenith_agx";

/// `u_ibl_sh[0]` uniform array name for L2 9-band SH irradiance.
pub(crate) const WEB_GL2_PBR_UNIFORM_IBL_SH: &str = "u_ibl_sh[0]";

/// `u_batch_params` uniform name for PBR debug mode, LOD, light count, and material index.
pub(crate) const WEB_GL2_PBR_UNIFORM_BATCH_PARAMS: &str = "u_batch_params";

/// `u_draw_offsets` uniform name for base vertex, instance start, and morph stride.
pub(crate) const WEB_GL2_PBR_UNIFORM_DRAW_OFFSETS: &str = "u_draw_offsets";

/// `u_morph_weights[0]` uniform array name for per-instance morph target weights.
pub(crate) const WEB_GL2_PBR_UNIFORM_MORPH_WEIGHTS: &str = "u_morph_weights[0]";

/// `u_tex_base` sampler uniform name (`TEXTURE0`).
pub(crate) const WEB_GL2_PBR_UNIFORM_TEX_BASE: &str = "u_tex_base";

/// `u_tex_mr` sampler uniform name (`TEXTURE1`).
pub(crate) const WEB_GL2_PBR_UNIFORM_TEX_MR: &str = "u_tex_mr";

/// `u_tex_normal` sampler uniform name (`TEXTURE2`).
pub(crate) const WEB_GL2_PBR_UNIFORM_TEX_NORMAL: &str = "u_tex_normal";

/// `u_tex_occ` sampler uniform name (`TEXTURE3`).
pub(crate) const WEB_GL2_PBR_UNIFORM_TEX_OCC: &str = "u_tex_occ";

/// `u_tex_emissive` sampler uniform name (`TEXTURE4`).
pub(crate) const WEB_GL2_PBR_UNIFORM_TEX_EMISSIVE: &str = "u_tex_emissive";

/// `u_bone_tex` RGBA32F skeletal bone matrix data texture sampler uniform name (`TEXTURE5`).
pub(crate) const WEB_GL2_PBR_UNIFORM_BONE_TEX: &str = "u_bone_tex";

/// `u_mat_tex` RGBA32F Principled BSDF material data texture sampler uniform name (`TEXTURE6`).
pub(crate) const WEB_GL2_PBR_UNIFORM_MAT_TEX: &str = "u_mat_tex";

/// `u_light_tex` RGBA32F packed local light data texture sampler uniform name (`TEXTURE7`).
pub(crate) const WEB_GL2_PBR_UNIFORM_LIGHT_TEX: &str = "u_light_tex";

/// `u_morph_tex` RGBA32F morph delta data texture sampler uniform name (`TEXTURE8`).
pub(crate) const WEB_GL2_PBR_UNIFORM_MORPH_TEX: &str = "u_morph_tex";

/// Error message when WebGL2 direct GPU presentation is requested without a live WebGL2 direct pipeline.
pub(crate) const ERR_WEB_GL2_DIRECT_MISSING: &str =
    "WebGL2 direct GPU primitive pipeline unavailable on active canvas";

/// Error message when a WebGL2 context cannot be acquired on a fresh independent canvas.
pub(crate) const ERR_WEB_GL2_CONTEXT_MISSING: &str =
    "failed to acquire independent webgl2 canvas rendering context";

/// WebGL2 direct GPU primitive vertex shader (`#version 300 es`, `precision highp float`) drawing screen-space rectangles without CPU framebuffer upload.
pub(crate) const WEB_GL2_DIRECT_VERT_SHADER: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
uniform highp vec2 u_view;\n\
uniform highp vec4 u_rect;\n\
void main() {\n\
    vec2 corner = vec2((gl_VertexID == 1 || gl_VertexID == 4 || gl_VertexID == 5) ? 1.0 : 0.0,\n\
                       (gl_VertexID == 2 || gl_VertexID == 3 || gl_VertexID == 5) ? 1.0 : 0.0);\n\
    vec2 px = u_rect.xy + corner * u_rect.zw;\n\
    vec2 ndc = vec2((px.x / max(u_view.x, 1.0)) * 2.0 - 1.0, 1.0 - (px.y / max(u_view.y, 1.0)) * 2.0);\n\
    gl_Position = vec4(ndc, 0.0, 1.0);\n\
}\n";

/// WebGL2 direct GPU primitive fragment shader (`#version 300 es`, `precision highp float`).
pub(crate) const WEB_GL2_DIRECT_FRAG_SHADER: &str = "#version 300 es\n\
precision highp float;\n\
uniform highp vec4 u_color;\n\
out highp vec4 out_color;\n\
void main() {\n\
    out_color = u_color;\n\
}\n";

/// Uniform name carrying the primitive bounds `[x, y, w, h]` in `WEB_GL2_DIRECT_VERT_SHADER`.
pub(crate) const WEB_GL2_DIRECT_UNIFORM_RECT: &str = "u_rect";

/// Uniform name carrying the normalized RGBA primitive color in `WEB_GL2_DIRECT_FRAG_SHADER`.
pub(crate) const WEB_GL2_DIRECT_UNIFORM_COLOR: &str = "u_color";

/// Uniform name carrying physical viewport size in `GLSL_ES3_UI_VERTEX_SHADER` and `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_VIEWPORT: &str = "u_viewport";

/// Uniform name carrying GPU scroll offset in `GLSL_ES3_UI_VERTEX_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_SCROLL: &str = "u_scroll_offset";

/// Uniform name binding R8 glyph coverage atlas sampler unit `0` in `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_GLYPH_R8: &str = "u_glyph_r8";

/// Uniform name binding RGBA8 color emoji glyph atlas sampler unit `1` in `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_GLYPH_RGBA8: &str = "u_glyph_rgba8";

/// Uniform name binding RGBA8 image atlas sampler unit `2` in `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_IMAGE_TEX: &str = "u_image_tex";

/// Uniform name binding external/3D/fluid render target sampler unit `3` in `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub(crate) const WEB_GL2_UBER_UNIFORM_EXTERNAL_TEX: &str = "u_external_tex";

/// Static 6-vertex unit quad corner coordinates (`a_corner` at location `0`) shared across all instanced WebGL2 UI draws.
pub(crate) const WEB_GL2_UNIT_QUAD_VERTS: [f32; 12] =
    [0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 1.0];

/// Fallback initial instance VBO capacity in bytes (`256 KiB` = 4096 primitives) before dynamic growth.
pub(crate) const WEB_GL2_INITIAL_INSTANCE_VBO_BYTES: usize = 256 * 1024;

/// Default canvas tabindex value enabling keyboard focus.
pub(crate) const WEB_ATTR_TABINDEX_ZERO: &str = "0";

/// 2D rendering context identifier passed to `HTMLCanvasElement.getContext`.
pub(crate) const WEB_CONTEXT_2D: &str = "2d";

/// Media query string used to detect browser dark mode preference.
pub(crate) const WEB_DARK_MEDIA_QUERY: &str = "(prefers-color-scheme: dark)";

/// DOM `MediaQueryList` event name fired when OS/browser color scheme changes.
pub(crate) const WEB_EVENT_CHANGE: &str = "change";

/// DOM `window` event name fired when mobile browser orientation rotates between portrait and landscape.
pub(crate) const WEB_EVENT_ORIENTATION_CHANGE: &str = "orientationchange";

/// DOM `window` and `visualViewport` event name fired when viewport dimensions change.
pub(crate) const WEB_EVENT_RESIZE: &str = "resize";

/// DOM `visualViewport` event name fired when iOS/Android pans the visual viewport under a soft keyboard.
pub(crate) const WEB_EVENT_SCROLL: &str = "scroll";

/// DOM `document` event name fired when tab visibility changes between foreground and background.
pub(crate) const WEB_EVENT_VISIBILITY_CHANGE: &str = "visibilitychange";

/// DOM `window` event name fired when browser network connectivity becomes online.
pub(crate) const WEB_EVENT_ONLINE: &str = "online";

/// DOM `window` event name fired when browser network connectivity becomes offline.
pub(crate) const WEB_EVENT_OFFLINE: &str = "offline";

/// DOM `window` event name fired when the user's preferred browser locale changes.
pub(crate) const WEB_EVENT_LANGUAGE_CHANGE: &str = "languagechange";

/// DOM `window` capture event name fired when a pointer gesture begins (mouse, touch, or pen).
pub(crate) const WEB_EVENT_POINTER_DOWN: &str = "pointerdown";

/// DOM `window` capture event name fired when a mouse button is pressed.
pub(crate) const WEB_EVENT_MOUSE_DOWN: &str = "mousedown";

/// DOM `window` capture event name fired when a touch gesture begins on iOS/Android browsers.
pub(crate) const WEB_EVENT_TOUCH_START: &str = "touchstart";

/// DOM `window` capture event name fired when a keyboard key is pressed.
pub(crate) const WEB_EVENT_KEY_DOWN: &str = "keydown";

/// DOM `EventTarget.addEventListener` method name used for `window.visualViewport` resize notifications.
pub(crate) const WEB_METHOD_ADD_EVENT_LISTENER: &str = "addEventListener";

/// Browser `window.localStorage` property name.
pub(crate) const WEB_PROP_LOCAL_STORAGE: &str = "localStorage";

/// Browser `window.navigator` property name.
pub(crate) const WEB_PROP_NAVIGATOR: &str = "navigator";

/// Browser `navigator.storage` property name.
pub(crate) const WEB_PROP_STORAGE: &str = "storage";

/// Browser `StorageManager.persist` method name.
pub(crate) const WEB_METHOD_PERSIST: &str = "persist";

/// Browser `Storage.getItem` method name.
pub(crate) const WEB_METHOD_GET_ITEM: &str = "getItem";

/// Browser `Storage.setItem` method name.
pub(crate) const WEB_METHOD_SET_ITEM: &str = "setItem";

/// Browser `Storage.removeItem` method name.
pub(crate) const WEB_METHOD_REMOVE_ITEM: &str = "removeItem";

/// Browser `Storage.clear` method name.
pub(crate) const WEB_METHOD_CLEAR: &str = "clear";

/// Error message when browser `window` or `document` is unavailable.
pub(crate) const ERR_WEB_WINDOW_MISSING: &str = "browser window or document unavailable";

/// Error message when `HTMLCanvasElement` creation or casting fails.
pub(crate) const ERR_WEB_CANVAS_CREATE: &str = "failed to create HTMLCanvasElement";

/// Error message when `CanvasRenderingContext2d` cannot be acquired.
pub(crate) const ERR_WEB_CONTEXT_2D_MISSING: &str = "failed to acquire 2d canvas rendering context";

/// Error message when `ImageData` creation or `putImageData` fails.
pub(crate) const ERR_WEB_PRESENT_FAILED: &str = "failed to blit ImageData to canvas";

/// CSS cursor keyword for default arrow.
pub(crate) const WEB_CURSOR_DEFAULT: &str = "default";

/// CSS cursor keyword for clickable hand pointer.
pub(crate) const WEB_CURSOR_POINTER: &str = "pointer";

/// CSS cursor keyword for text selection I-beam.
pub(crate) const WEB_CURSOR_TEXT: &str = "text";

/// CSS cursor keyword for precision crosshair.
pub(crate) const WEB_CURSOR_CROSSHAIR: &str = "crosshair";

/// CSS cursor keyword for disabled control.
pub(crate) const WEB_CURSOR_NOT_ALLOWED: &str = "not-allowed";

/// CSS cursor keyword for open grab hand.
pub(crate) const WEB_CURSOR_GRAB: &str = "grab";

/// CSS cursor keyword for active grabbing hand.
pub(crate) const WEB_CURSOR_GRABBING: &str = "grabbing";

/// CSS cursor keyword for omnidirectional move.
pub(crate) const WEB_CURSOR_MOVE: &str = "move";

/// CSS cursor keyword for horizontal resize.
pub(crate) const WEB_CURSOR_EW_RESIZE: &str = "ew-resize";

/// CSS cursor keyword for vertical resize.
pub(crate) const WEB_CURSOR_NS_RESIZE: &str = "ns-resize";

/// CSS cursor keyword for split-column horizontal resize.
pub(crate) const WEB_CURSOR_COL_RESIZE: &str = "col-resize";

/// CSS cursor keyword for split-row vertical resize.
pub(crate) const WEB_CURSOR_ROW_RESIZE: &str = "row-resize";

/// CSS cursor keyword for east-edge horizontal resize.
pub(crate) const WEB_CURSOR_E_RESIZE: &str = "e-resize";

/// CSS cursor keyword for west-edge horizontal resize.
pub(crate) const WEB_CURSOR_W_RESIZE: &str = "w-resize";

/// DOM Element method name entering browser fullscreen.
pub(crate) const WEB_METHOD_REQUEST_FULLSCREEN: &str = "requestFullscreen";

/// WebKit-prefixed DOM Element method name entering browser fullscreen on Safari.
pub(crate) const WEB_METHOD_WEBKIT_REQUEST_FULLSCREEN: &str = "webkitRequestFullscreen";

/// DOM Document method name exiting browser fullscreen.
pub(crate) const WEB_METHOD_EXIT_FULLSCREEN: &str = "exitFullscreen";

/// WebKit-prefixed DOM Document method name exiting browser fullscreen on Safari.
pub(crate) const WEB_METHOD_WEBKIT_EXIT_FULLSCREEN: &str = "webkitExitFullscreen";

/// WebKit-prefixed DOM Document property reporting the active fullscreen element on Safari.
pub(crate) const WEB_PROP_WEBKIT_FULLSCREEN_ELEMENT: &str = "webkitFullscreenElement";

/// DOM `devicemotion` window event name.
pub(crate) const WEB_EVENT_DEVICE_MOTION: &str = "devicemotion";

/// DOM `deviceorientation` window event name.
pub(crate) const WEB_EVENT_DEVICE_ORIENTATION: &str = "deviceorientation";

/// Global `DeviceMotionEvent` constructor property name on `window`.
pub(crate) const WEB_CTOR_DEVICE_MOTION_EVENT: &str = "DeviceMotionEvent";

/// Global `DeviceOrientationEvent` constructor property name on `window`.
pub(crate) const WEB_CTOR_DEVICE_ORIENTATION_EVENT: &str = "DeviceOrientationEvent";

/// iOS Safari sensor permission static method name on `DeviceMotionEvent` / `DeviceOrientationEvent`.
pub(crate) const WEB_METHOD_REQUEST_PERMISSION: &str = "requestPermission";

/// iOS Safari granted permission string value.
pub(crate) const WEB_PERMISSION_GRANTED: &str = "granted";

/// `window.screen` property name.
pub(crate) const WEB_PROP_SCREEN: &str = "screen";

/// `screen.orientation` / legacy `window.orientation` property name.
pub(crate) const WEB_PROP_ORIENTATION: &str = "orientation";

/// `screen.orientation.angle` property name.
pub(crate) const WEB_PROP_ANGLE: &str = "angle";

/// `DeviceMotionEvent.accelerationIncludingGravity` property name.
pub(crate) const WEB_PROP_ACCEL_INCLUDING_GRAVITY: &str = "accelerationIncludingGravity";

/// `DeviceMotionEvent.acceleration` property name.
pub(crate) const WEB_PROP_ACCELERATION: &str = "acceleration";

/// `DeviceMotionEvent.rotationRate` property name.
pub(crate) const WEB_PROP_ROTATION_RATE: &str = "rotationRate";

/// `DeviceOrientationEvent` / `rotationRate` alpha axis property name.
pub(crate) const WEB_PROP_ALPHA: &str = "alpha";

/// `DeviceOrientationEvent` / `rotationRate` beta axis property name.
pub(crate) const WEB_PROP_BETA: &str = "beta";

/// `DeviceOrientationEvent` / `rotationRate` gamma axis property name.
pub(crate) const WEB_PROP_GAMMA: &str = "gamma";

/// Cartesian `x` component property name.
pub(crate) const WEB_PROP_AXIS_X: &str = "x";

/// Cartesian `y` component property name.
pub(crate) const WEB_PROP_AXIS_Y: &str = "y";

/// Cartesian `z` component property name.
pub(crate) const WEB_PROP_AXIS_Z: &str = "z";

/// Degree-to-radian conversion constant (`PI / 180`).
pub(crate) const WEB_DEG_TO_RAD: f32 = PI / 180.0;

/// Exponential low-pass filter factor used to separate gravity when `DeviceMotionEvent.acceleration` is null.
pub(crate) const WEB_GRAVITY_LPF_ALPHA: f32 = 0.22;

/// Stationary linear acceleration noise deadzone in `m/s²` suppressing MEMS bias/jitter on untouched devices.
pub(crate) const WEB_LINEAR_ACCEL_DEADZONE_MPS2: f32 = 0.30;

/// Stationary gyroscope angular rate deadzone in `rad/s` suppressing zero-rate drift on untouched devices.
pub(crate) const WEB_GYRO_DEADZONE_RAD_S: f32 = 0.04;

/// Minimum dot-product magnitude between orientation gravity and accelerometer gravity to auto-detect Safari vs W3C sign convention.
pub(crate) const WEB_GRAVITY_SIGN_DOT_THRESHOLD: f32 = 12.0;

/// DOM element ID for the reusable hidden CSS `env(safe-area-inset-*)` length probe.
pub(crate) const WEB_SAFE_PROBE_ID: &str = "euv-safe-area-probe";

/// HTML `div` tag name used for the hidden safe-area CSS probe element.
pub(crate) const WEB_TAG_DIV: &str = "div";

/// HTML `img` tag name used for browser-native async image decoding.
pub(crate) const WEB_TAG_IMG: &str = "img";

/// Inline CSS rule mapping `env(safe-area-inset-*)` onto real box `padding-*` lengths and `100lvh` onto `max-height` so every browser resolves exact pixel values without layout reflow.
pub(crate) const WEB_SAFE_PROBE_STYLE: &str = "position:fixed;top:0;left:0;width:0;height:0;max-height:100lvh;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) env(safe-area-inset-bottom,0px) env(safe-area-inset-left,0px);";

/// CSS computed property name for `max-height` resolving `100lvh` on the hidden safe-area probe.
pub(crate) const WEB_CSS_MAX_HEIGHT: &str = "max-height";

/// Media query detecting installed PWA standalone display mode.
pub(crate) const WEB_MEDIA_DISPLAY_STANDALONE: &str = "(display-mode: standalone)";

/// Media query detecting PWA fullscreen display mode.
pub(crate) const WEB_MEDIA_DISPLAY_FULLSCREEN: &str = "(display-mode: fullscreen)";

/// Media query detecting PWA minimal-ui display mode.
pub(crate) const WEB_MEDIA_DISPLAY_MINIMAL_UI: &str = "(display-mode: minimal-ui)";

/// Legacy iOS Safari `navigator.standalone` property name.
pub(crate) const WEB_PROP_STANDALONE: &str = "standalone";

/// DOM `document` event name fired on standard Fullscreen API transitions.
pub(crate) const WEB_EVENT_FULLSCREEN_CHANGE: &str = "fullscreenchange";

/// WebKit-prefixed DOM `document` event name fired on Safari Fullscreen API transitions.
pub(crate) const WEB_EVENT_WEBKIT_FULLSCREEN_CHANGE: &str = "webkitfullscreenchange";

/// CSS computed property name for top padding on the hidden safe-area probe.
pub(crate) const WEB_CSS_PADDING_TOP: &str = "padding-top";

/// CSS computed property name for right padding on the hidden safe-area probe.
pub(crate) const WEB_CSS_PADDING_RIGHT: &str = "padding-right";

/// CSS computed property name for bottom padding on the hidden safe-area probe.
pub(crate) const WEB_CSS_PADDING_BOTTOM: &str = "padding-bottom";

/// CSS computed property name for left padding on the hidden safe-area probe.
pub(crate) const WEB_CSS_PADDING_LEFT: &str = "padding-left";

/// DOM `HTMLImageElement.crossOrigin` property name.
pub(crate) const WEB_PROP_CROSS_ORIGIN: &str = "crossOrigin";

/// CORS anonymous attribute value enabling `<canvas>` pixel readback on cross-origin images.
pub(crate) const WEB_CORS_ANONYMOUS: &str = "anonymous";

/// DOM `HTMLImageElement.src` property name.
pub(crate) const WEB_PROP_SRC: &str = "src";

/// DOM `HTMLImageElement.naturalWidth` property name.
pub(crate) const WEB_PROP_NATURAL_WIDTH: &str = "naturalWidth";

/// DOM `HTMLImageElement.naturalHeight` property name.
pub(crate) const WEB_PROP_NATURAL_HEIGHT: &str = "naturalHeight";

/// DOM `CanvasRenderingContext2D.drawImage` method name.
pub(crate) const WEB_METHOD_DRAW_IMAGE: &str = "drawImage";

/// DOM `load` event name for image elements.
pub(crate) const WEB_EVENT_LOAD: &str = "load";

/// DOM `error` event name for image elements.
pub(crate) const WEB_EVENT_ERROR: &str = "error";

/// HTTP scheme prefix used to detect cross-origin image fetches.
pub(crate) const WEB_SCHEME_HTTP: &str = "http://";

/// HTTPS scheme prefix used to detect cross-origin image fetches.
pub(crate) const WEB_SCHEME_HTTPS: &str = "https://";

/// Maximum rasterized image dimension in pixels when decoding network images onto a 2D canvas.
pub(crate) const WEB_IMAGE_MAX_DIM: u32 = 2048;

/// Default fallback width in CSS pixels for vector SVG images reporting zero intrinsic width.
pub(crate) const WEB_SVG_FALLBACK_WIDTH: u32 = 240;

/// Default fallback height in CSS pixels for vector SVG images reporting zero intrinsic height.
pub(crate) const WEB_SVG_FALLBACK_HEIGHT: u32 = 48;

/// Maximum DPR multiplier applied when rasterizing vector SVG sources onto an offscreen 2D canvas.
pub(crate) const WEB_SVG_RASTER_MAX_DPR: f32 = 4.0;

/// `CanvasRenderingContext2D.imageSmoothingQuality` property name for crisp HiDPI image decoding.
pub(crate) const WEB_PROP_IMAGE_SMOOTHING_QUALITY: &str = "imageSmoothingQuality";

/// High-quality resampling mode for browser offscreen 2D canvas image rasterization.
pub(crate) const WEB_IMG_SMOOTHING_HIGH: &str = "high";

/// File extension marker identifying vector SVG image URLs.
pub(crate) const WEB_EXT_SVG: &str = ".svg";

/// Data URI prefix identifying inline vector SVG images.
pub(crate) const WEB_DATA_SVG_PREFIX: &str = "data:image/svg+xml";

/// HTML `<textarea>` tag name used for synchronous clipboard copy fallback.
pub(crate) const WEB_TAG_TEXTAREA: &str = "textarea";

/// HTML attribute tagging the temporary offscreen clipboard copy `<textarea>` so document `copy` listeners pass it through.
pub(crate) const WEB_ATTR_COPY_PROXY: &str = "data-euv-copy-proxy";

/// Attribute value identifying the temporary offscreen clipboard copy proxy.
pub(crate) const WEB_COPY_PROXY_FLAG: &str = "1";

/// HTML `readonly` attribute preventing mobile soft keyboards from flashing during offscreen clipboard copy.
pub(crate) const WEB_ATTR_READONLY: &str = "readonly";

/// Inline style positioning the offscreen clipboard copy proxy outside the viewport without shifting scroll.
pub(crate) const WEB_COPY_PROXY_STYLE: &str =
    "position:fixed;left:-9999px;top:0;width:1px;height:1px;opacity:0;pointer-events:none;";

/// `navigator.clipboard` property name.
pub(crate) const WEB_PROP_CLIPBOARD: &str = "clipboard";

/// `Clipboard.writeText` method name.
pub(crate) const WEB_METHOD_WRITE_TEXT: &str = "writeText";

/// `Clipboard.readText` method name.
pub(crate) const WEB_METHOD_READ_TEXT: &str = "readText";

/// `Promise.then` method name for asynchronous browser clipboard reads.
pub(crate) const WEB_METHOD_THEN: &str = "then";

/// `HTMLTextAreaElement.value` property name.
pub(crate) const WEB_PROP_VALUE: &str = "value";

/// `HTMLTextAreaElement.select` method name.
pub(crate) const WEB_METHOD_SELECT: &str = "select";

/// `HTMLTextAreaElement.setSelectionRange` method name.
pub(crate) const WEB_METHOD_SET_SELECTION_RANGE: &str = "setSelectionRange";

/// `Document.execCommand` method name for synchronous clipboard copy fallback.
pub(crate) const WEB_METHOD_EXEC_COMMAND: &str = "execCommand";

/// `Document.execCommand` copy command name.
pub(crate) const WEB_CMD_COPY: &str = "copy";

/// `Promise.catch` method name suppressing unhandled clipboard permission rejection logs.
pub(crate) const WEB_METHOD_CATCH: &str = "catch";

/// DOM WebGL2 context loss event name fired on `<canvas>` when the GPU or browser reclaims the context.
pub(crate) const WEB_EVENT_GL_CONTEXT_LOST: &str = "webglcontextlost";

/// DOM WebGL2 context restore event name fired on `<canvas>` once the browser recreates the GPU context.
pub(crate) const WEB_EVENT_GL_CONTEXT_RESTORED: &str = "webglcontextrestored";

/// Surface error message reported while a WebGL2 context is temporarily lost pending browser restoration.
pub(crate) const ERR_WEB_GL2_CONTEXT_LOST: &str = "WebGL2 rendering context lost";

/// HTML `<iframe>` tag name used for embedded bottom-sheet WebView hosting on WebAssembly.
pub(crate) const WEB_TAG_IFRAME: &str = "iframe";

/// DOM id assigned to the active embedded WebView sheet `<iframe>` overlay.
pub(crate) const WEB_WEBVIEW_IFRAME_ID: &str = "euv-webview-sheet-frame";

/// HTML `src` attribute name for embedded WebView navigation.
pub(crate) const WEB_ATTR_SRC: &str = "src";

/// HTML `title` attribute name for accessible embedded WebView labeling.
pub(crate) const WEB_ATTR_TITLE: &str = "title";

/// HTML `referrerpolicy` attribute name applied to embedded WebView iframes.
pub(crate) const WEB_ATTR_REFERRER_POLICY: &str = "referrerpolicy";

/// Referrer policy value limiting cross-origin leakage from embedded WebView iframes.
pub(crate) const WEB_REFERRER_POLICY_STRICT: &str = "strict-origin-when-cross-origin";

/// Initial hidden inline style applied to an embedded WebView `<iframe>` before its first layout frame sync.
pub(crate) const WEB_WEBVIEW_HIDDEN_STYLE: &str = "position:fixed;left:0;top:0;width:0;height:0;transform:translate3d(0px,0px,0);border:0;z-index:20;background:#ffffff;display:none;pointer-events:none;opacity:0;";

/// Blank page URL assigned when hiding the pooled WebAssembly embedded WebView `<iframe>`.
pub(crate) const WEB_WEBVIEW_BLANK_URL: &str = "about:blank";

/// CSS `pointer-events` value enabling interaction once the embedded WebView `<iframe>` settles.
pub(crate) const WEB_POINTER_EVENTS_AUTO: &str = "auto";

/// CSS `pointer-events` value disabling interaction while the embedded WebView `<iframe>` transitions.
pub(crate) const WEB_POINTER_EVENTS_NONE: &str = "none";

/// Logical pixel tolerance for deduplicating WebAssembly embedded WebView `<iframe>` style updates.
pub(crate) const WEB_WEBVIEW_POS_EPSILON: f32 = 0.25;

/// Opacity tolerance for deduplicating WebAssembly embedded WebView `<iframe>` style updates.
pub(crate) const WEB_WEBVIEW_ALPHA_EPSILON: f32 = 0.005;

/// Console diagnostic warning emitted when all WebGL2 shader pipelines fail to link and the canvas falls back to Canvas2D.
pub(crate) const WARN_WEB_GL2_FALLBACK_2D: &str =
    "euv WebGL2 shader pipelines failed to link; falling back to Canvas2D";

/// DOM `Element.requestPointerLock` method name.
pub(crate) const WEB_METHOD_REQUEST_POINTER_LOCK: &str = "requestPointerLock";

/// DOM `Document.exitPointerLock` method name.
pub(crate) const WEB_METHOD_EXIT_POINTER_LOCK: &str = "exitPointerLock";

/// DOM `Document.pointerLockElement` property name.
pub(crate) const WEB_PROP_POINTER_LOCK_ELEMENT: &str = "pointerLockElement";

/// DOM `pointerlockchange` event name dispatched on `document`.
pub(crate) const WEB_EVENT_POINTER_LOCK_CHANGE: &str = "pointerlockchange";

/// DOM `pointerlockerror` event name dispatched on `document`.
pub(crate) const WEB_EVENT_POINTER_LOCK_ERROR: &str = "pointerlockerror";

/// DOM `MouseEvent.movementX` property name carrying raw relative horizontal pointer motion.
pub(crate) const WEB_PROP_MOVEMENT_X: &str = "movementX";

/// DOM `MouseEvent.movementY` property name carrying raw relative vertical pointer motion.
pub(crate) const WEB_PROP_MOVEMENT_Y: &str = "movementY";
