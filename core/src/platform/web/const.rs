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

/// Global browser `ResizeObserver` constructor name.
pub(crate) const WEB_CTOR_RESIZE_OBSERVER: &str = "ResizeObserver";

/// `ResizeObserver.observe` method name.
pub(crate) const WEB_METHOD_OBSERVE: &str = "observe";

/// `ResizeObserver.disconnect` method name.
pub(crate) const WEB_METHOD_DISCONNECT: &str = "disconnect";

/// WebGL2 `createTexture` method name.
pub(crate) const WEB_GL_CREATE_TEXTURE: &str = "createTexture";

/// WebGL2 `bindTexture` method name cached once at pipeline initialization.
pub(crate) const WEB_GL_BIND_TEXTURE: &str = "bindTexture";

/// `window.visualViewport` property name.
pub(crate) const WEB_PROP_VISUAL_VIEWPORT: &str = "visualViewport";

/// `VisualViewport.width` property name.
pub(crate) const WEB_PROP_WIDTH: &str = "width";

/// `VisualViewport.height` property name.
pub(crate) const WEB_PROP_HEIGHT: &str = "height";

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

/// CSS rules suppressing full-canvas tap-highlight blue overlays, touch callouts, text selection, and focus outlines across Chrome, Safari, and Firefox.
pub(crate) const WEB_RESET_STYLE_CSS: &str = "html,body,canvas{-webkit-tap-highlight-color:transparent;-webkit-touch-callout:none;user-select:none;-webkit-user-select:none;outline:none;}canvas:focus,canvas:focus-visible{outline:none;}";

/// Tabindex HTML attribute name enabling keyboard focus on canvas.
pub(crate) const WEB_ATTR_TABINDEX: &str = "tabindex";

/// Default full-viewport body inline CSS eliminating scrollbars, tap highlights, and borders.
pub(crate) const WEB_BODY_STYLE: &str = "margin:0;padding:0;width:100vw;height:100vh;height:100dvh;overflow:hidden;background:#09090b;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;outline:none;";

/// Inline CSS prefix for the full-viewport 1:1 physical canvas surface.
pub(crate) const WEB_CANVAS_STYLE_PREFIX: &str =
    "position:fixed;inset:0;width:100%;height:100%;display:block;outline:none;cursor:";

/// Inline CSS suffix disabling browser touch panning, tap-highlight overlays, callouts, and text selection on the active foreground canvas surface.
pub(crate) const WEB_CANVAS_STYLE_SUFFIX: &str = ";margin:0;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;z-index:1;visibility:visible;opacity:1;pointer-events:auto;";

/// Inline CSS style keeping a pre-warming standby `<canvas>` hidden underneath the active canvas until atomic frame-boundary handoff.
pub(crate) const WEB_STANDBY_CANVAS_STYLE: &str = "position:fixed;inset:0;width:100%;height:100%;display:block;outline:none;margin:0;touch-action:none;user-select:none;-webkit-user-select:none;-webkit-touch-callout:none;-webkit-tap-highlight-color:transparent;z-index:0;visibility:hidden;opacity:0;pointer-events:none;";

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

/// Fullscreen triangle vertex shader outputting top-down `v_uv` (`0.0` at top, `1.0` at bottom) for WebGL2 GPU ocean and 3D sky passes.
pub(crate) const WEB_GL2_SCENE_FULLSCREEN_VERT: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
out highp vec2 v_uv;\n\
void main() {\n\
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(p, 1.0, 1.0);\n\
    v_uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);\n\
}\n";

/// Hardware WebGL2 photorealistic 8-wave isotropic Nyquist-AA Gerstner ocean, sunlit coastal golden-day sky, Toksvig dual-lobe GGX sun glitter, PBF wake, and hull foam fragment shader.
pub(crate) const WEB_GL2_SCENE_OCEAN_FRAG: &str = r#"#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
in highp vec2 v_uv;
uniform highp vec4 u_time_agit_hor_aspect;
uniform highp vec4 u_roll_boat_uv;
uniform highp vec4 u_sun_dir_wake;
uniform highp sampler2D u_wake_tex;
out vec4 out_color;
const vec4 EUV_OCEAN_WAVES[8] = vec4[8](
    vec4( 0.2419,  0.9703,  0.56, 0.245),
    vec4(-0.5592,  0.8290,  0.94, 0.172),
    vec4( 0.7986,  0.6018,  1.58, 0.114),
    vec4(-0.9455,  0.3256,  2.63, 0.072),
    vec4( 0.5299,  0.8480,  4.38, 0.045),
    vec4(-0.7880, -0.6157,  7.21, 0.028),
    vec4( 0.7314, -0.6820, 11.85, 0.018),
    vec4(-0.3746,  0.9272, 19.30, 0.0105)
);
const float EUV_OCEAN_SPEEDS[8] = float[8](0.84, 1.12, 1.48, 1.92, 2.46, 3.08, 3.82, 4.68);
vec3 euv_aces(vec3 hdr) {
    vec3 x = max(hdr, vec3(0.0));
    float luma = dot(x, vec3(0.2126, 0.7152, 0.0722));
    float sat_roll = 1.0 / (1.0 + luma * 0.14);
    vec3 agx_in = mix(vec3(luma), x, 0.78 + 0.22 * sat_roll);
    vec3 num = agx_in * (2.51 * agx_in + 0.03);
    vec3 den = agx_in * (2.43 * agx_in + 0.59) + 0.14;
    return pow(clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0)), vec3(1.0 / 2.2));
}
float euv_hash_i2(ivec2 cell) {
    uint n = uint(cell.x) * 374761393u + uint(cell.y) * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    return float(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
}
float euv_noise(vec2 p) {
    vec2 fl = floor(p);
    vec2 f = p - fl;
    vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    ivec2 i = ivec2(fl);
    uvec4 ux = uvec4(uint(i.x), uint(i.x + 1), uint(i.x), uint(i.x + 1));
    uvec4 uy = uvec4(uint(i.y), uint(i.y), uint(i.y + 1), uint(i.y + 1));
    uvec4 n = ux * 374761393u + uy * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    vec4 h = vec4(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
    vec2 m = mix(h.xz, h.yw, u.x);
    return mix(m.x, m.y, u.y);
}
float euv_cloud_fbm(vec2 p, int octs) {
    float val = 0.0;
    float amp = 0.54;
    vec2 q = p;
    for (int i = 0; i < 4; ++i) {
        if (i >= octs) {
            break;
        }
        val += euv_noise(q) * amp;
        q = vec2(q.x * 1.92 - q.y * 0.58 + 3.1, q.x * 0.58 + q.y * 1.92 - 1.7);
        amp *= 0.50;
    }
    return clamp(val, 0.0, 1.0);
}
vec3 euv_sky(vec3 ray, vec3 sun_dir, vec2 sun_az_dir, float sim_time, bool high_detail) {
    float ry = max(ray.y, 0.0);
    float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
    float sp2 = sdot * sdot;
    float sp4 = sp2 * sp2;
    float sp16 = sp4 * sp4 * sp4 * sp4;
    float sp64 = sp16 * sp16 * sp16 * sp16;
    float az_d = clamp(dot(normalize(vec2(ray.x, ray.z)), sun_az_dir), 0.0, 1.0);
    float az2 = az_d * az_d;
    float sun_az_glow = az2 * az2;
    float disk = smoothstep(0.99910, 0.99968, sdot);
    float horiz_band = exp(-ry * 7.5);
    vec3 horiz_mist = vec3(0.56, 0.70, 0.76)
        + vec3(0.62, 0.34, 0.08) * (sun_az_glow * (0.45 + 0.55 * horiz_band))
        + vec3(0.85, 0.58, 0.24) * sp16
        + vec3(1.25, 0.96, 0.58) * sp64;
    vec3 mid_sky = high_detail ? vec3(0.11, 0.30, 0.42) : vec3(0.12, 0.32, 0.70);
    vec3 zenith = high_detail ? vec3(0.042, 0.165, 0.275) : vec3(0.050, 0.175, 0.52);
    float sky_t1 = smoothstep(0.0, 0.22, ry);
    float sky_t2 = smoothstep(0.14, 0.68, ry);
    vec3 base_sky = mix(mix(horiz_mist, mid_sky, sky_t1), zenith, sky_t2);
    base_sky += vec3(0.32, 0.22, 0.11) * (sp4 * (0.30 + 0.70 * horiz_band));
    float horiz_clear = smoothstep(0.014, 0.115, ry);
    float cloud_alpha = 0.0;
    if (horiz_clear > 0.001) {
        float t_shell = (sqrt(ry * ry + 0.08) - ry) * 25.0;
        vec2 base_c = ray.xz * (t_shell * 0.46) + vec2(sim_time * 0.016, -sim_time * 0.009);
        float warp_a = euv_noise(base_c * 0.48 + vec2(3.1, -1.4));
        float warp_b = high_detail ? euv_noise(base_c * 1.35 + vec2(-2.3, 5.7)) : 0.5;
        vec2 c_uv = base_c + vec2((warp_a - 0.5) * 0.72 + (warp_b - 0.5) * 0.24, (warp_a - 0.5) * 0.72 - (warp_b - 0.5) * 0.24);
        float cloud_raw = euv_cloud_fbm(c_uv, high_detail ? 4 : 2);
        float puff_a = high_detail ? (1.0 - abs(euv_noise(c_uv * 2.4 + vec2(8.4, -3.9)) * 2.0 - 1.0)) : 0.0;
        float puff_b = high_detail ? (1.0 - abs(euv_noise(c_uv * 5.2 + vec2(1.9, -2.6)) * 2.0 - 1.0)) : 0.0;
        float cloud_field = clamp(cloud_raw * 0.76 + puff_a * 0.16 + puff_b * 0.08, 0.0, 1.0);
        float clearing = sun_az_glow * exp(-ry * 5.5) * 0.20;
        float cloud_cov = smoothstep(0.50, 0.76, cloud_field - clearing);
        float light_sample = high_detail ? euv_cloud_fbm(c_uv + sun_dir.xz * 0.22, 3) : (cloud_field * 0.92);
        float sun_lit = clamp((cloud_field - light_sample) * 3.1 + 0.54, 0.0, 1.0);
        float puff_top = smoothstep(0.48, 0.84, cloud_field);
        float edge_thin = (1.0 - cloud_cov * 0.55) * smoothstep(0.04, 0.42, cloud_cov);
        float silver_gold = (edge_thin * (0.34 + 0.90 * sp4) + (1.0 - cloud_cov) * sp16 * 0.35) * (0.40 + 0.60 * sun_lit);
        vec3 cloud_shadow = vec3(0.32, 0.44, 0.58);
        vec3 cloud_bright = vec3(1.22, 1.18, 1.08);
        vec3 cloud_col = mix(cloud_shadow, cloud_bright, clamp(sun_lit * 0.72 + puff_top * 0.28, 0.0, 1.0));
        cloud_col += vec3(1.18, 0.94, 0.62) * (silver_gold * 0.56);
        float dist_aerial = smoothstep(0.015, 0.17, ry);
        cloud_col = mix(horiz_mist, cloud_col, dist_aerial);
        cloud_alpha = clamp(cloud_cov * 0.90 * horiz_clear, 0.0, 0.92);
        base_sky = mix(base_sky, cloud_col, cloud_alpha);
    }
    if (high_detail) {
        float sun_trans = 1.0 - cloud_alpha * 0.45;
        float corona_inner = exp(-(1.0 - sdot) * 420.0);
        float corona_outer = exp(-(1.0 - sdot) * 42.0);
        base_sky += (vec3(4.6, 3.95, 2.95) * disk + vec3(1.35, 1.02, 0.60) * corona_inner + vec3(0.32, 0.24, 0.13) * corona_outer) * sun_trans;
    }
    return base_sky;
}
vec2 euv_coastal_island_h(float ax) {
    float far_h = 0.0;
    if (ax < 0.08) {
        float dl_f = (ax + 0.62) * (1.0 / 0.34);
        far_h = 0.072 * exp(-dl_f * dl_f) * (0.68 + 0.22 * sin(ax * 11.5 + 1.2) + 0.10 * cos(ax * 23.0 - 0.7));
    }
    if (ax > -0.10) {
        float dr_f = (ax - 0.50) * (1.0 / 0.34);
        far_h = max(far_h, 0.070 * exp(-dr_f * dr_f) * (0.66 + 0.24 * sin(ax * 10.2 - 0.8) + 0.10 * cos(ax * 21.5 + 1.4)));
    }
    float near_h = 0.0;
    if (ax < -0.04) {
        float dl_n = (ax + 0.48) * (1.0 / 0.22);
        near_h = 0.042 * exp(-dl_n * dl_n) * (0.65 + 0.23 * sin(ax * 14.5 + 0.9) + 0.12 * cos(ax * 29.0 - 0.4));
    }
    if (ax > -0.05) {
        float dr_n = (ax - 0.34) * (1.0 / 0.24);
        float db_n = (ax - 0.165) * (1.0 / 0.052);
        float di_n = (ax - 0.025) * (1.0 / 0.022);
        float near_r = max(
            0.048 * exp(-dr_n * dr_n) * (0.66 + 0.22 * sin(ax * 15.0 - 1.1) + 0.12 * cos(ax * 31.0 + 0.5)),
            0.0265 * exp(-db_n * db_n) * (0.90 + 0.10 * cos(ax * 46.0))
        );
        float islet = 0.013 * exp(-di_n * di_n) * (0.78 + 0.22 * cos(ax * 95.0));
        near_h = max(near_h, max(near_r, islet));
    }
    return vec2(far_h, near_h);
}
float euv_ocean_swell_h(vec2 wp, float sim_time, float agitation) {
    const float INV_TAU = 0.15915494;
    const float TAU = 6.283185307;
    float t0 = fract(sim_time * 0.84 * INV_TAU);
    float ph0 = (fract(dot(wp, vec2(0.2419, 0.9703)) * 0.56 * INV_TAU) + t0) * TAU;
    float h0 = 0.245 * (exp(-(1.0 - sin(ph0)) * 0.85) - 0.42);
    float t1 = fract(sim_time * 1.12 * INV_TAU);
    float ph1 = (fract(dot(wp, vec2(-0.5592, 0.8290)) * 0.94 * INV_TAU) + t1) * TAU;
    float h1 = 0.172 * (exp(-(1.0 - sin(ph1)) * 0.85) - 0.42);
    return (h0 + h1) * agitation;
}
vec3 euv_coastal_horizon(vec3 base_sky, vec3 ray, float sim_time, float d_rx, float d_ry) {
    float ry = ray.y;
    if (ry >= 0.095 || ray.z <= 0.15) {
        return base_sky;
    }
    float ax = ray.x / max(ray.z, 0.25);
    vec2 ih = euv_coastal_island_h(ax);
    vec2 ih_p = euv_coastal_island_h(ax + 0.008);
    float far_h = ih.x;
    float near_h = ih.y;
    float aa_y = max(d_ry * 1.25, 0.0012);
    float aa_x = max(d_rx * 1.25, 0.0012);
    vec3 horiz_mist = vec3(0.58, 0.72, 0.78);
    vec3 col = base_sky;
    if (far_h > 0.002 && ry < far_h + aa_y * 2.0) {
        float far_mask = 1.0 - smoothstep(far_h - aa_y, far_h + aa_y, ry);
        float far_slope = clamp((ih_p.x - far_h) * 42.0, -1.0, 1.0);
        float far_sun = clamp(0.50 + far_slope * 0.45, 0.15, 1.0);
        vec3 far_col = mix(vec3(0.18, 0.30, 0.48), vec3(0.44, 0.52, 0.62), far_sun);
        float far_haze = 0.46 - 0.14 * smoothstep(0.0, 0.07, ry);
        far_col = mix(far_col, horiz_mist, far_haze);
        col = mix(col, far_col, far_mask);
    }
    if (near_h > 0.002 && ry < near_h + aa_y * 2.0) {
        float near_mask = 1.0 - smoothstep(near_h - aa_y, near_h + aa_y, ry);
        float near_slope = clamp((ih_p.y - near_h) * 48.0, -1.0, 1.0);
        float sun_side = clamp(0.50 + near_slope * 0.48, 0.12, 1.0);
        float cliff_band = smoothstep(0.003, 0.014, ry);
        float ridge_tex = 0.85 + 0.15 * sin(ax * 76.0 + ry * 155.0);
        vec3 beach_sand = vec3(0.74, 0.66, 0.50);
        vec3 cliff_warm = vec3(0.32, 0.42, 0.28) * ridge_tex;
        vec3 cliff_cool = vec3(0.15, 0.27, 0.34) * ridge_tex;
        vec3 land_col = mix(beach_sand, mix(cliff_cool, cliff_warm, sun_side), cliff_band);
        float surf_line = (1.0 - smoothstep(0.0005, 0.0028, ry)) * 0.55;
        land_col = mix(land_col, vec3(0.95, 0.97, 1.0), surf_line);
        float near_haze = 0.26 - 0.08 * smoothstep(0.0, 0.048, ry);
        land_col = mix(land_col, horiz_mist, near_haze);
        col = mix(col, land_col, near_mask);
    }
    float lh_ax = 0.165;
    float lh_dx = abs(ax - lh_ax);
    if (lh_dx < 0.032 && ry > 0.016 && ry < 0.072) {
        float lh_base = 0.0235;
        float lh_top = 0.049;
        float lh_t = clamp((ry - lh_base) / (lh_top - lh_base), 0.0, 1.0);
        float tw = mix(0.0046, 0.0026, lh_t);
        float tower_x = 1.0 - smoothstep(max(tw - aa_x, 0.0), tw + aa_x, lh_dx);
        float tower_y = smoothstep(lh_base - aa_y, lh_base + aa_y, ry) * (1.0 - smoothstep(lh_top - aa_y, lh_top + aa_y, ry));
        float tower_m = tower_x * tower_y;
        if (tower_m > 0.001) {
            float red_band = smoothstep(0.30, 0.36, lh_t) * (1.0 - smoothstep(0.46, 0.52, lh_t))
                + smoothstep(0.68, 0.74, lh_t) * (1.0 - smoothstep(0.84, 0.90, lh_t));
            float sun_f = clamp(0.72 - (ax - lh_ax) * 90.0, 0.44, 1.0);
            vec3 lh_col = mix(vec3(0.92, 0.93, 0.94), vec3(0.76, 0.14, 0.11), clamp(red_band, 0.0, 1.0)) * sun_f;
            lh_col = mix(lh_col, horiz_mist, 0.14);
            col = mix(col, lh_col, tower_m);
        }
        vec2 b_off = vec2((ax - lh_ax) * 1.15, ry - 0.0495);
        float b_d2 = dot(b_off, b_off);
        float pulse = 0.80 + 0.25 * sin(sim_time * 2.2);
        float beacon_core = exp(-b_d2 * 48000.0);
        float beacon_halo = exp(-b_d2 * 8000.0);
        col += (vec3(2.6, 2.05, 0.95) * beacon_core + vec3(0.90, 0.66, 0.28) * beacon_halo) * pulse;
    }
    float sb_ax = -0.052 + 0.003 * sin(sim_time * 0.16);
    float sb_dx = ax - sb_ax;
    if (abs(sb_dx) < 0.020 && ry < 0.030) {
        float bob = 0.00035 * sin(sim_time * 1.45);
        float sy = ry - bob;
        float hull_m = (1.0 - smoothstep(max(0.0082 - aa_x, 0.0), 0.0082 + aa_x, abs(sb_dx)))
            * smoothstep(0.0002, 0.0012, sy)
            * (1.0 - smoothstep(0.0042 - aa_y, 0.0042 + aa_y, sy));
        float sail_t = clamp((sy - 0.0038) / 0.0175, 0.0, 1.0);
        float sail_l = -0.0012 - (1.0 - sail_t) * 0.0052;
        float sail_r = 0.0012 + (1.0 - sail_t) * 0.0072;
        float sail_m = smoothstep(sail_l - aa_x, sail_l + aa_x, sb_dx)
            * (1.0 - smoothstep(sail_r - aa_x, sail_r + aa_x, sb_dx))
            * smoothstep(0.0038 - aa_y, 0.0038 + aa_y, sy)
            * (1.0 - smoothstep(0.0212 - aa_y, 0.0212 + aa_y, sy));
        vec3 hull_col = mix(vec3(0.16, 0.22, 0.30), horiz_mist, 0.22);
        vec3 sail_col = mix(vec3(1.08, 1.03, 0.95), horiz_mist, 0.18);
        col = mix(col, hull_col, hull_m);
        col = mix(col, sail_col, sail_m);
    }
    return col;
}
void main() {
    const float INV_TAU = 0.15915494;
    const float TAU = 6.283185307;
    float sim_time = u_time_agit_hor_aspect.x;
    float agitation = max(u_time_agit_hor_aspect.y, 1.0);
    float horizon_v = u_time_agit_hor_aspect.z;
    float aspect = max(u_time_agit_hor_aspect.w, 0.25);
    float roll_cos = u_roll_boat_uv.x;
    float roll_sin = u_roll_boat_uv.y;
    vec2 boat_uv = u_roll_boat_uv.zw;
    vec3 sun_dir = normalize(u_sun_dir_wake.xyz);
    vec2 sun_az_dir = normalize(vec2(sun_dir.x, sun_dir.z));
    float wake_active = u_sun_dir_wake.w;
    float raw_dx = (v_uv.x - 0.5) * 2.0 * aspect;
    float raw_dy = (horizon_v - v_uv.y) * 2.0;
    float rx_u = raw_dx * roll_cos + raw_dy * roll_sin;
    float ry_u = -raw_dx * roll_sin + raw_dy * roll_cos;
    vec3 ray_u = vec3(rx_u, ry_u, 1.62);
    float inv_rlen = inversesqrt(dot(ray_u, ray_u));
    vec3 ray = ray_u * inv_rlen;
    float inv_res_y = max(abs(dFdy(v_uv.y)), 1.0 / 16384.0);
    float d_ry = (2.0 * inv_res_y) * inv_rlen * max(1.0 - ray.y * ray.y, 0.15);
    float d_rx = (2.0 * inv_res_y) * inv_rlen;
    vec3 hdr;
    if (ray.y >= 0.0) {
        hdr = euv_sky(ray, sun_dir, sun_az_dir, sim_time, true);
        hdr = euv_coastal_horizon(hdr, ray, sim_time, d_rx, d_ry);
    } else {
        float neg_ry_true = max(-ray.y, 1.0e-4);
        float dist_true = 1.42 / neg_ry_true;
        float dist = min(dist_true, 600.0);
        float px_span_z = dist_true * (d_ry / neg_ry_true);
        float px_span_x = dist_true * d_rx;
        float px_span = max(px_span_z, px_span_x);
        vec2 wp0 = ray.xz * dist;
        if (dist_true < 44.0) {
            float p_fade = 1.0 - smoothstep(16.0, 44.0, dist_true);
            float h_p1 = euv_ocean_swell_h(wp0, sim_time, agitation) * p_fade;
            dist = clamp((1.42 - h_p1) / neg_ry_true, 0.45, 600.0);
            wp0 = ray.xz * dist;
            if (dist_true < 26.0) {
                float h_p2 = euv_ocean_swell_h(wp0, sim_time, agitation) * p_fade;
                dist = clamp((1.42 - mix(h_p1, h_p2, 0.62)) / neg_ry_true, 0.45, 600.0);
                wp0 = ray.xz * dist;
            }
        }
        float set_ph = (fract(dot(wp0, vec2(0.32, 0.947)) * 0.115 * INV_TAU) + fract(sim_time * 0.28 * INV_TAU)) * TAU;
        float swell_set = 0.80 + 0.30 * sin(set_ph);
        vec2 fwd_xz = normalize(ray.xz);
        vec2 right_xz = vec2(fwd_xz.y, -fwd_xz.x);
        vec2 wp = wp0;
        float h = 0.0;
        vec2 grad = vec2(0.0);
        float crest_acc = 0.0;
        float normal_var = 0.0009;
        for (int wi = 0; wi < 8; ++wi) {
            vec4 wave = EUV_OCEAN_WAVES[wi];
            vec2 wdir = wave.xy;
            float freq = wave.z;
            float group_k = (wi < 3) ? swell_set : 1.0;
            float amp = wave.w * agitation * group_k;
            float w_span = max(max(abs(dot(wdir, fwd_xz)) * px_span_z, abs(dot(wdir, right_xz)) * px_span_x), px_span_z * 0.55);
            float nyq = freq * w_span * 2.25;
            float aa_w = (nyq < 4.5) ? exp(-0.5 * nyq * nyq) : 0.0;
            float rms_s = wave.w * min(agitation, 1.45) * freq;
            normal_var += 0.10 * rms_s * rms_s * (1.0 - aa_w * aa_w);
            if (aa_w > 0.0005) {
                float t_ph = fract(sim_time * EUV_OCEAN_SPEEDS[wi] * INV_TAU);
                float s_ph = fract(dot(wp, wdir) * freq * INV_TAU);
                float ph = (s_ph + t_ph) * TAU;
                float sp = sin(ph);
                float cp = cos(ph);
                float steep_k = 0.52 + 0.68 * aa_w;
                float sharp_e = exp(-(1.0 - sp) * steep_k);
                h += amp * (sharp_e - 0.42) * aa_w;
                float slope = amp * freq * steep_k * sharp_e * cp * aa_w;
                grad += wdir * slope;
                crest_acc += sharp_e * amp * aa_w;
                wp += wdir * (cp * amp * 0.92 * aa_w);
            }
        }
        float near_steep = 1.0 + 0.46 * exp(-dist * 0.068);
        grad *= near_steep;
        float cap_nyq1 = px_span * 14.5 * 2.25;
        float cap_aa1 = (cap_nyq1 < 4.5) ? exp(-0.5 * cap_nyq1 * cap_nyq1) : 0.0;
        normal_var += 0.0014 * (1.0 - cap_aa1 * cap_aa1) * min(agitation, 1.45);
        if (cap_aa1 > 0.001) {
            float p1a = (fract(dot(wp0, vec2( 0.8572,  0.5150)) * 14.2 * INV_TAU) + fract(sim_time * 3.7 * INV_TAU)) * TAU;
            float p1b = (fract(dot(wp0, vec2(-0.4226,  0.9063)) * 18.7 * INV_TAU) + fract(sim_time * 4.4 * INV_TAU)) * TAU;
            float p1c = (fract(dot(wp0, vec2( 0.9613, -0.2756)) * 23.4 * INV_TAU) + fract(sim_time * 5.1 * INV_TAU)) * TAU;
            float g1a = cos(p1a) * 0.064 * cap_aa1 * agitation;
            float g1b = cos(p1b) * 0.052 * cap_aa1 * agitation;
            float g1c = cos(p1c) * 0.042 * cap_aa1 * agitation;
            grad += vec2(0.8572, 0.5150) * g1a + vec2(-0.4226, 0.9063) * g1b + vec2(0.9613, -0.2756) * g1c;
        }
        float cap_nyq2 = px_span * 34.0 * 2.25;
        float cap_aa2 = (cap_nyq2 < 4.5) ? exp(-0.5 * cap_nyq2 * cap_nyq2) : 0.0;
        normal_var += 0.0008 * (1.0 - cap_aa2 * cap_aa2) * min(agitation, 1.45);
        if (cap_aa2 > 0.001) {
            float p2a = (fract(dot(wp0, vec2(-0.7547, -0.6561)) * 31.8 * INV_TAU) + fract(sim_time * 6.2 * INV_TAU)) * TAU;
            float p2b = (fract(dot(wp0, vec2( 0.2924, -0.9563)) * 41.3 * INV_TAU) + fract(sim_time * 7.3 * INV_TAU)) * TAU;
            float g2a = cos(p2a) * 0.036 * cap_aa2 * agitation;
            float g2b = cos(p2b) * 0.026 * cap_aa2 * agitation;
            grad += vec2(-0.7547, -0.6561) * g2a + vec2(0.2924, -0.9563) * g2b;
        }
        normal_var = clamp(normal_var + min(px_span * 0.006, 0.016), 0.0005, 0.036);
        float wake_foam = 0.0;
        if (wake_active > 0.001) {
            vec2 wake_uv = clamp(v_uv, vec2(0.5 / 96.0, 0.5 / 72.0), vec2(1.0 - 0.5 / 96.0, 1.0 - 0.5 / 72.0));
            vec4 wk = texture(u_wake_tex, wake_uv);
            vec2 edge_d = min(v_uv, vec2(1.0) - v_uv);
            float edge_win = smoothstep(0.0, 0.045, edge_d.x) * smoothstep(0.0, 0.045, edge_d.y);
            float w_gain = clamp(wake_active, 0.0, 1.0) * edge_win;
            vec2 flow = clamp((wk.rg - vec2(128.0 / 255.0)) * 4.0 * 0.22, vec2(-0.20), vec2(0.20)) * w_gain;
            grad += flow;
            wake_foam = wk.b * w_gain;
        }
        vec2 raw_bd = vec2((v_uv.x - boat_uv.x) * aspect, v_uv.y - boat_uv.y);
        vec2 rot_bd = vec2(raw_bd.x * roll_cos - raw_bd.y * roll_sin, raw_bd.x * roll_sin + raw_bd.y * roll_cos);
        vec2 boat_local = vec2(rot_bd.x / 0.145, rot_bd.y / 0.036);
        float boat_ring_d2 = dot(boat_local, boat_local);
        float rip_nyq = px_span * 16.5 * 1.8;
        float rip_aa = (rip_nyq < 4.5) ? exp(-0.5 * rip_nyq * rip_nyq) : 0.0;
        if (boat_ring_d2 > 0.30 && boat_ring_d2 < 12.8) {
            float r_hull = sqrt(boat_ring_d2);
            float rip_env = exp(-max(r_hull - 0.85, 0.0) * 1.08) * smoothstep(0.55, 0.92, r_hull);
            float rip_ph = (fract(r_hull * 16.5 * INV_TAU) - fract(sim_time * 4.2 * INV_TAU)) * TAU;
            float rip_wave = cos(rip_ph) * 0.36 * rip_env * rip_aa;
            float inv_rh = 1.0 / max(r_hull, 0.1);
            grad += vec2(boat_local.x * inv_rh * rip_wave, boat_local.y * inv_rh * rip_wave * 1.38);
        }
        if (boat_local.x > 0.32 && boat_local.x < 5.6 && abs(boat_local.y - 0.22) < 3.4) {
            float kx = boat_local.x - 0.32;
            float ky = boat_local.y - 0.22;
            float arm_y = 0.42 + kx * 0.36;
            float d_arm = abs(abs(ky) - arm_y);
            float k_env = exp(-d_arm * d_arm * 3.8) * smoothstep(0.0, 0.45, kx) * exp(-kx * 0.42) * rip_aa;
            float k_ph = (fract((d_arm * 6.5 - kx * 1.9) * INV_TAU) - fract(sim_time * 3.4 * INV_TAU)) * TAU;
            float k_sl = cos(k_ph) * 0.26 * k_env;
            grad += vec2(-0.34, sign(ky)) * k_sl;
        }
        vec3 norm = normalize(vec3(-grad.x, 1.0, -grad.y));
        vec3 dndx = dFdx(norm);
        vec3 dndy = dFdy(norm);
        float dn_sq = dot(dndx, dndx) + dot(dndy, dndy);
        float screen_nvar = (neg_ry_true > d_ry * 2.5 && dn_sq < 64.0)
            ? min(dn_sq * 0.48, 0.16) * smoothstep(d_ry * 2.5, d_ry * 5.0, neg_ry_true)
            : 0.0;
        float eff_nvar = clamp(normal_var + screen_nvar, 0.0012, 0.18);
        vec3 view_dir = -ray;
        float ndv = clamp(dot(norm, view_dir), 0.005, 1.0);
        float om_nv = 1.0 - ndv;
        float om_nv2 = om_nv * om_nv;
        float fresnel = clamp(0.0204 + (0.94 - min(eff_nvar * 1.6, 0.34)) * (om_nv2 * om_nv2 * om_nv), 0.022, 0.90);
        vec3 refl_dir = reflect(ray, norm);
        refl_dir.y = max(refl_dir.y, 0.008);
        vec3 sky_refl = euv_sky(normalize(refl_dir), sun_dir, sun_az_dir, sim_time, false);
        float ax_w = ray.x / max(ray.z, 0.25);
        if (dist > 34.0) {
            vec2 ih_w = euv_coastal_island_h(ax_w + grad.x * 0.045);
            float isl_ref_h = max(ih_w.y, ih_w.x * 0.55);
            float ref_band = (1.0 - smoothstep(0.0, isl_ref_h * 1.25 + 0.008, neg_ry_true)) * smoothstep(0.005, 0.026, isl_ref_h);
            sky_refl = mix(sky_refl, vec3(0.14, 0.26, 0.36), ref_band * 0.46);
        }
        vec2 cs_uv = (wp0 + sun_dir.xz * 22.0) * 0.026 + vec2(sim_time * 0.016, -sim_time * 0.009);
        float cs_n1 = euv_noise(cs_uv);
        float cs_n2 = 0.5 + 0.5 * sin(cs_uv.x * 4.3 + cs_uv.y * 2.9 + 1.4);
        float cs_cov = smoothstep(0.45, 0.74, cs_n1 * 0.74 + cs_n2 * 0.26);
        float cs_dist = smoothstep(4.0, 14.0, dist) * exp(-dist * 0.0038);
        float cloud_sun_vis = mix(1.0, 0.42, cs_cov * cs_dist);
        vec3 half_vec = normalize(view_dir + sun_dir);
        float ndl = max(dot(norm, sun_dir), 0.0);
        float ndh = max(dot(norm, half_vec), 0.0);
        float vdh = clamp(dot(view_dir, half_vec), 0.0, 1.0);
        float om_vh = 1.0 - vdh;
        float om_vh2 = om_vh * om_vh;
        float fresnel_h = 0.0204 + 0.9796 * (om_vh2 * om_vh2 * om_vh);
        float a1_sq = 0.0012 + eff_nvar * 0.56;
        float d1 = ndh * ndh * (a1_sq - 1.0) + 1.0;
        float ndf1 = a1_sq / max(3.14159265 * d1 * d1, 1.0e-5);
        float k1 = sqrt(a1_sq) * 0.5;
        float vis1 = 0.25 / max((ndv * (1.0 - k1) + k1) * (ndl * (1.0 - k1) + k1), 0.014);
        float a2_sq = 0.0068 + eff_nvar * 0.72;
        float d2 = ndh * ndh * (a2_sq - 1.0) + 1.0;
        float ndf2 = a2_sq / max(3.14159265 * d2 * d2, 1.0e-5);
        float k2 = sqrt(a2_sq) * 0.5;
        float vis2 = 0.25 / max((ndv * (1.0 - k2) + k2) * (ndl * (1.0 - k2) + k2), 0.034);
        float core_e = min(ndf1 * vis1 * ndl * fresnel_h, 11.0);
        float sheen_e = min(ndf2 * vis2 * ndl * fresnel_h, 2.0);
        vec3 spec = (vec3(1.62, 1.44, 1.16) * (core_e * 0.80) + vec3(1.32, 0.98, 0.62) * (sheen_e * 0.22)) * (0.50 + 0.50 * cloud_sun_vis);
        float crest_h = clamp((h + 0.12) * 1.95, 0.0, 1.0);
        float crest_thin = smoothstep(0.22, 0.88, crest_h);
        float trough_ao = 0.34 + 0.66 * smoothstep(-0.28, 0.22, h);
        vec3 sss_axis = normalize(-sun_dir + norm * 0.45);
        float sss_v = max(dot(view_dir, sss_axis), 0.0);
        float sss_back = sss_v * sss_v * sss_v;
        float sss_side = ndl * 0.36 + 0.14;
        float sss = (sss_back * 1.55 + sss_side * 0.42) * crest_thin * crest_thin * (1.0 - fresnel * 0.85) * exp(-dist * 0.026) * cloud_sun_vis;
        float shoal_w = 0.0;
        if (dist < 68.0) {
            float shoal_n = euv_noise(wp0 * 0.042 + vec2(-1.8, 3.4));
            float flank_bias = smoothstep(0.24, 0.88, abs(ax_w));
            shoal_w = smoothstep(0.52, 0.84, shoal_n + flank_bias * 0.20) * exp(-dist * 0.020) * (1.0 - fresnel * 0.82);
        }
        vec3 deep_trough = vec3(0.002, 0.038, 0.185);
        vec3 mid_sea = vec3(0.005, 0.138, 0.395);
        vec3 shoal_col = vec3(0.014, 0.335, 0.465);
        vec3 base_water = mix(deep_trough, mid_sea, trough_ao);
        base_water = mix(base_water, shoal_col, shoal_w * 0.48);
        vec3 sss_glow = vec3(0.018, 0.54, 0.50) * (sss * 1.25) + vec3(0.010, 0.28, 0.52) * (crest_thin * exp(-dist * 0.035) * 0.22 * cloud_sun_vis);
        vec3 deep_body = base_water * (0.62 + 0.38 * cloud_sun_vis) + sss_glow;
        float refl_weight = clamp(fresnel * 0.62 + 0.022, 0.022, 0.72);
        hdr = mix(deep_body, sky_refl, refl_weight) + spec;
        if (rot_bd.y > -0.01 && rot_bd.y < 0.24 && abs(rot_bd.x) < 0.22) {
            float ripple = sin(rot_bd.y * 95.0 - sim_time * 4.5 + grad.x * 6.0) * 0.012;
            float rx_b = abs(rot_bd.x + ripple);
            float y_fade = smoothstep(-0.01, 0.032, rot_bd.y) * (1.0 - smoothstep(0.10, 0.24, rot_bd.y));
            float tri_mask = (1.0 - smoothstep(0.02, 0.14, rx_b + max(rot_bd.y, 0.0) * 0.55)) * y_fade;
            hdr = mix(hdr, vec3(0.55, 0.52, 0.48), tri_mask * 0.32);
        }
        vec2 buoy_xz = vec2(-0.39 * aspect * 15.8 * (1.0 - 0.50 * abs(roll_sin)), 15.8);
        vec2 buoy_rel = wp0 - buoy_xz;
        float buoy_d2 = dot(buoy_rel, buoy_rel);
        if (buoy_d2 < 3.6) {
            float buoy_ao = (1.0 - smoothstep(0.08, 0.62, buoy_d2)) * 0.40;
            hdr *= (1.0 - buoy_ao);
            float b_ring = smoothstep(0.14, 0.45, buoy_d2) * (1.0 - smoothstep(0.55, 1.85, buoy_d2));
            float b_rip = 0.5 + 0.5 * cos(sqrt(buoy_d2) * 8.5 - sim_time * 3.8);
            hdr = mix(hdr, vec3(0.92, 0.96, 1.0), b_ring * b_rip * 0.48);
        }
        float foam_aa = 1.0 - smoothstep(0.045, 0.42, px_span);
        float crest_norm = crest_acc / max(agitation, 1.0);
        float crest_steep = smoothstep(0.20, 0.44, crest_norm) * smoothstep(0.03, 0.18, h);
        float agit_boost = 0.88 + 0.50 * clamp(agitation - 1.0, 0.0, 1.2);
        float cap_mask = crest_steep * agit_boost * foam_aa;
        float lang_aa = (1.0 - smoothstep(0.055, 0.44, px_span)) * exp(-dist * 0.020);
        float lang_mask = 0.0;
        if (lang_aa > 0.01) {
            vec2 l_uv = vec2((wp0.x * 0.92 - wp0.y * 0.39) * 0.46 + h * 0.50, (wp0.x * 0.39 + wp0.y * 0.92) * 0.060 - sim_time * 0.034);
            float l_n = euv_noise(l_uv);
            lang_mask = smoothstep(0.67, 0.85, l_n) * lang_aa * 0.28;
        }
        float raw_foam = clamp(cap_mask + lang_mask + wake_foam * 0.44, 0.0, 1.0);
        if (raw_foam > 0.015) {
            float fn1 = euv_noise(wp0 * 2.6 + vec2(-sim_time * 0.14, sim_time * 0.09));
            float fn2 = euv_noise(wp0 * 8.4 + vec2(sim_time * 0.24, -sim_time * 0.18));
            float lace = smoothstep(0.32, 0.70, fn1 * 0.54 + fn2 * 0.46 + cap_mask * 0.34);
            float foam_cov = clamp((cap_mask * lace * 0.86 + lang_mask * (0.48 + 0.52 * fn2) + wake_foam * 0.42) * (0.66 + 0.34 * cloud_sun_vis), 0.0, 0.88);
            vec3 foam_col = mix(vec3(0.46, 0.66, 0.78), vec3(0.98, 0.99, 1.0), clamp(0.46 + 0.54 * ndl, 0.0, 1.0) * (0.60 + 0.40 * cloud_sun_vis));
            hdr = mix(hdr, foam_col, foam_cov);
        }
        if (boat_local.x > -2.4 && boat_local.x < 5.6 && abs(boat_local.y) < 3.4) {
            if (boat_ring_d2 < 1.12) {
                float contact_ao = (1.0 - smoothstep(0.18, 1.06, boat_ring_d2)) * 0.46;
                hdr *= vec3(1.0 - contact_ao, 1.0 - contact_ao * 0.82, 1.0 - contact_ao * 0.72);
            }
            float foam_ny = boat_local.y - 0.16;
            float foam_d2 = boat_local.x * boat_local.x * 1.16 + foam_ny * foam_ny * 1.08;
            float rim_band = smoothstep(0.40, 0.80, foam_d2) * (1.0 - smoothstep(0.88, 1.56, foam_d2)) * smoothstep(-0.45, 0.24, boat_local.y);
            float aft_wake = smoothstep(0.20, 0.82, boat_local.x) * (1.0 - smoothstep(0.88, 1.68, boat_local.x)) * (1.0 - smoothstep(0.18, 1.24, abs(boat_local.y - 0.26))) * 0.54;
            float kx = max(boat_local.x - 0.28, 0.0);
            float ky = boat_local.y - 0.22;
            float arm_y = 0.44 + kx * 0.36;
            float d_arm = abs(abs(ky) - arm_y);
            float kelvin_arms = exp(-d_arm * d_arm * 4.6) * smoothstep(0.0, 0.45, kx) * exp(-kx * 0.42) * 0.84;
            float stern_trail = exp(-ky * ky * 3.4) * smoothstep(0.10, 0.58, kx) * exp(-kx * 0.50) * 0.70;
            float bx_c = boat_local.x + 0.98;
            float by_c = boat_local.y - 0.14;
            float bow_curl = exp(-(bx_c * bx_c * 4.2 + by_c * by_c * 3.0)) * 0.92;
            float collar_mask = clamp(rim_band + aft_wake + kelvin_arms + stern_trail + bow_curl, 0.0, 1.0);
            if (collar_mask > 0.02) {
                float lacy_a = euv_noise(wp0 * 8.2 + vec2(2.3, -1.7));
                float lacy_b = euv_noise(wp0 * 21.0 + vec2(-sim_time * 0.85, 4.1));
                float flecks = euv_noise(wp0 * 42.0 + vec2(7.1, -sim_time * 1.35));
                float foam_pat = smoothstep(0.38, 0.72, lacy_a * 0.42 + lacy_b * 0.36 + flecks * 0.22);
                float spray_dots = smoothstep(0.70, 0.86, flecks) * (rim_band + bow_curl) * 0.78 * (1.0 - smoothstep(0.015, 0.08, px_span));
                float hull_foam = clamp(collar_mask * foam_pat * 0.88 + spray_dots, 0.0, 0.92);
                hdr = mix(hdr, vec3(0.96, 0.98, 1.0), hull_foam);
            }
        }
        float horiz_blend = exp(-neg_ry_true * 115.0);
        float dist_haze = 1.0 - exp(-dist * 0.0018);
        float pixel_hor_aa = 1.0 - smoothstep(0.0, d_ry * 1.75, neg_ry_true);
        float atm_mix = clamp(max(max(horiz_blend, dist_haze), pixel_hor_aa), 0.0, 1.0);
        float atm_w = clamp((atm_mix - 0.002) * (1.0 / 0.998), 0.0, 1.0);
        if (atm_w > 0.0) {
            vec3 fog_col = euv_sky(normalize(vec3(ray.x, max(0.0005, d_ry * 0.5), ray.z)), sun_dir, sun_az_dir, sim_time, false);
            hdr = mix(hdr, fog_col, atm_w);
        }
    }
    out_color = vec4(euv_aces(hdr), 1.0);
}
"#;

/// Hardware WebGL2 origami paper boat vertex shader.
pub(crate) const WEB_GL2_SCENE_BOAT_VERT: &str = "#version 300 es\n\
precision highp float;\n\
layout(location = 0) in vec4 a_pos_ndc;\n\
layout(location = 1) in vec4 a_color;\n\
out vec4 v_color;\n\
void main() {\n\
    float w = max(a_pos_ndc.w, 1.0e-4);\n\
    gl_Position = vec4(a_pos_ndc.xy * w, (a_pos_ndc.z * 2.0 - 1.0) * w, w);\n\
    v_color = a_color;\n\
}\n";

/// Hardware WebGL2 origami paper boat fragment shader.
pub(crate) const WEB_GL2_SCENE_BOAT_FRAG: &str = "#version 300 es\n\
precision highp float;\n\
in vec4 v_color;\n\
out vec4 out_color;\n\
void main() {\n\
    out_color = v_color;\n\
}\n";

/// Hardware WebGL2 world-space 3D atmospheric sky gradient and sun fragment shader.
pub(crate) const WEB_GL2_SCENE_3D_SKY_FRAG: &str = r#"#version 300 es
precision highp float;
in highp vec2 v_uv;
uniform highp mat4 u_view_proj;
uniform highp vec4 u_camera_pos;
uniform highp vec4 u_sun_dir_fog;
uniform highp vec4 u_sun_color_ambient;
uniform highp vec4 u_sky_horizon_tod;
uniform highp vec4 u_sky_zenith_aspect;
out vec4 out_color;
vec3 euv_aces(vec3 hdr) {
    vec3 x = max(hdr, vec3(0.0));
    vec3 num = x * (2.51 * x + 0.03);
    vec3 den = x * (2.43 * x + 0.59) + 0.14;
    return pow(clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0)), vec3(1.0 / 2.2));
}
float euv_sky_hash(vec2 cell) {
    vec2 p = fract(cell * vec2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}
float euv_sky_noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    vec4 px = fract(vec4(i.x, i.x + 1.0, i.x, i.x + 1.0) * 0.1031);
    vec4 py = fract(vec4(i.y, i.y, i.y + 1.0, i.y + 1.0) * 0.1030);
    vec4 d = px * (py + 33.33) + py * (px + 33.33);
    px += d;
    py += d;
    vec4 h = fract((px + py) * px);
    vec2 m = mix(h.xz, h.yw, u.x);
    return mix(m.x, m.y, u.y);
}
void main() {
    vec2 ndc = vec2(v_uv.x * 2.0 - 1.0, 1.0 - v_uv.y * 2.0);
    vec3 r0 = vec3(u_view_proj[0].x, u_view_proj[1].x, u_view_proj[2].x);
    vec3 r1 = vec3(u_view_proj[0].y, u_view_proj[1].y, u_view_proj[2].y);
    vec3 r3 = vec3(u_view_proj[0].w, u_view_proj[1].w, u_view_proj[2].w);
    vec3 c0 = cross(r1, r3);
    vec3 c1 = cross(r3, r0);
    vec3 c2 = cross(r0, r1);
    float det = dot(r0, c0);
    float sgn = (det < 0.0) ? -1.0 : 1.0;
    vec3 world_ray = normalize((c0 * ndc.x + c1 * ndc.y + c2) * sgn);
    vec3 sun_dir = normalize(u_sun_dir_fog.xyz);
    float ry = max(world_ray.y, 0.0);
    float sky_t = smoothstep(0.0, 0.62, pow(ry, 0.72));
    vec3 col = mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, sky_t);
    if (world_ray.y < 0.0) {
        col = mix(u_sky_horizon_tod.rgb, u_sky_horizon_tod.rgb * 0.52, smoothstep(0.0, 0.35, -world_ray.y));
    }
    float sdot = clamp(dot(world_ray, sun_dir), 0.0, 1.0);
    float sp2 = sdot * sdot;
    float sp4 = sp2 * sp2;
    float sp8 = sp4 * sp4;
    float horiz_band = exp(-ry * 6.5);
    float sun_aureole = exp(-(1.0 - sdot) * 28.0);
    float sun_corona = exp(-(1.0 - sdot) * 420.0);
    float sun_disk = smoothstep(0.99925, 0.99975, sdot);
    float above_hor = smoothstep(-0.02, 0.03, world_ray.y);
    col += u_sun_color_ambient.rgb * (sp8 * 0.36 * horiz_band + sun_aureole * 0.42 + (sun_corona * 0.95 + sun_disk * 3.4) * above_hor);
    if (ry > 0.010) {
        vec2 dome_uv = world_ray.xz / (ry + 0.13);
        float drift_t = u_sky_horizon_tod.w;
        vec2 cloud_p = dome_uv * 0.58 + vec2(drift_t * 0.015, -drift_t * 0.008);
        float w1 = euv_sky_noise(cloud_p * 0.72 + vec2(2.3, -1.9)) - 0.5;
        float w2 = euv_sky_noise(cloud_p * 0.72 + vec2(-4.1, 3.6)) - 0.5;
        vec2 wp = cloud_p + vec2(w1 * 0.68, w2 * 0.58);
        float n1 = euv_sky_noise(wp * 1.05);
        float n2 = euv_sky_noise(wp * 2.25 + vec2(5.1, -3.4));
        float n3 = euv_sky_noise(wp * 4.70 - vec2(2.7, 6.3));
        float n4 = euv_sky_noise(wp * 9.60 + vec2(7.4, 2.8));
        float n5 = euv_sky_noise(wp * 19.2 - vec2(3.9, 8.1));
        float fbm_base = n1 * 0.45 + n2 * 0.26 + n3 * 0.15 + n4 * 0.09 + n5 * 0.05;
        float billow = (1.0 - abs(n2 * 2.0 - 1.0)) * 0.55 + (1.0 - abs(n3 * 2.0 - 1.0)) * 0.30 + (1.0 - abs(n4 * 2.0 - 1.0)) * 0.15;
        float cloud_shape = fbm_base * 0.76 + billow * 0.24;
        float hor_fade = smoothstep(0.012, 0.16, ry) * (1.0 - smoothstep(0.74, 0.98, ry));
        float density = smoothstep(0.46, 0.78, cloud_shape);
        float wispy_edge = smoothstep(0.38, 0.66, cloud_shape - (1.0 - n4) * 0.12);
        float cum_cov = (density * 0.78 + wispy_edge * 0.22) * hor_fade;
        float sun_luma = clamp(dot(u_sun_color_ambient.rgb, vec3(0.30, 0.55, 0.15)), 0.18, 1.45);
        if (cum_cov > 0.002) {
            vec2 sun_off1 = sun_dir.xz * 0.14;
            vec2 sun_off2 = sun_dir.xz * 0.34;
            float fbm_s1 = euv_sky_noise((wp + sun_off1) * 1.05) * 0.50
                + euv_sky_noise((wp + sun_off1) * 2.25 + vec2(5.1, -3.4)) * 0.30
                + euv_sky_noise((wp + sun_off1) * 4.70 - vec2(2.7, 6.3)) * 0.20;
            float fbm_s2 = euv_sky_noise((wp + sun_off2) * 1.05) * 0.60
                + euv_sky_noise((wp + sun_off2) * 2.25 + vec2(5.1, -3.4)) * 0.40;
            float od_sun = max(fbm_s1 - 0.44, 0.0) * 1.65 + max(fbm_s2 - 0.44, 0.0) * 1.15;
            float beer = exp(-od_sun * 2.2);
            float powder = 1.0 - exp(-density * 3.6);
            float hg_g = 0.68;
            float hg_den = max(1.0 + hg_g * hg_g - 2.0 * hg_g * sdot, 0.04);
            float silver_hg = clamp((1.0 - hg_g * hg_g) / (4.0 * 3.14159265 * pow(hg_den, 1.5)), 0.0, 2.2);
            float lit_grad = clamp(beer * (0.62 + 0.58 * powder) + (cloud_shape - fbm_s1) * 1.45 + 0.18 + sp4 * 0.28, 0.0, 1.0);
            vec3 cloud_shadow = mix(u_sky_zenith_aspect.rgb * 0.50 + u_sky_horizon_tod.rgb * 0.44, vec3(0.36, 0.44, 0.58) * sun_luma, 0.48);
            vec3 cloud_top = vec3(1.16, 1.14, 1.12) * sun_luma + u_sun_color_ambient.rgb * (0.28 + 0.38 * silver_hg * (1.0 - density * 0.55));
            vec3 cum_col = mix(cloud_shadow, cloud_top, lit_grad);
            float atmos_t = exp(-ry * 4.2);
            cum_col = mix(cum_col, u_sky_horizon_tod.rgb * 1.04, atmos_t * 0.42);
            col = mix(col, cum_col, cum_cov * 0.84);
        }
        if (ry > 0.08 && ry < 0.96) {
            vec2 cir_p = dome_uv * vec2(1.85, 0.54) + vec2(drift_t * 0.024, drift_t * 0.007);
            float cir_w = euv_sky_noise(cir_p * 0.9) - 0.5;
            vec2 cir_wp = cir_p + vec2(cir_w * 0.85, cir_w * 0.22);
            float cir_n = euv_sky_noise(cir_wp * 1.6) * 0.52 + euv_sky_noise(cir_wp * 3.8 + vec2(3.7, -1.5)) * 0.30 + euv_sky_noise(cir_wp * 8.2 - vec2(1.4, 4.2)) * 0.18;
            float cir_mask = smoothstep(0.55, 0.86, cir_n) * smoothstep(0.08, 0.26, ry) * (1.0 - smoothstep(0.66, 0.96, ry));
            vec3 cir_col = u_sky_horizon_tod.rgb * 0.72 + vec3(0.92, 0.94, 0.98) * (0.48 * sun_luma) + u_sun_color_ambient.rgb * (0.20 * sp4);
            col = mix(col, cir_col, cir_mask * 0.28);
        }
    }
    out_color = vec4(euv_aces(col * u_camera_pos.w), 1.0);
}
"#;

/// Hardware WebGL2 instanced 3D PBR open-world vertex shader.
pub(crate) const WEB_GL2_SCENE_3D_MESH_VERT: &str = r#"#version 300 es
precision highp float;
layout(location = 0) in vec4 a_pos;
layout(location = 1) in vec4 a_norm;
layout(location = 2) in vec4 a_submat;
layout(location = 3) in vec4 a_m0;
layout(location = 4) in vec4 a_m1;
layout(location = 5) in vec4 a_m2;
layout(location = 6) in vec4 a_m3;
layout(location = 7) in vec4 a_albedo_met;
layout(location = 8) in vec4 a_emissive_rough;
uniform highp mat4 u_view_proj;
uniform highp vec4 u_sky_horizon_tod;
out highp vec3 v_world_pos;
out highp vec3 v_world_norm;
out highp vec4 v_base_met;
out highp vec4 v_emissive_rough;
out highp float v_submat_mode;
out highp float v_detail_mode;
void main() {
    float detail_mode = a_m3.w;
    vec4 wp;
    vec3 wn;
    if (detail_mode > 8.5) {
        vec3 center = a_m3.xyz;
        vec3 cam_r = normalize(vec3(u_view_proj[0].x, u_view_proj[1].x, u_view_proj[2].x));
        vec3 cam_u = normalize(vec3(u_view_proj[0].y, u_view_proj[1].y, u_view_proj[2].y));
        float life_r = a_m0.z;
        if (detail_mode > 9.5) {
            float cross_r = a_m0.x;
            float stretch_l = a_m0.y;
            vec3 vel_dir = normalize(a_m2.xyz + vec3(0.0, 1.0e-4, 0.0));
            vec3 cam_f = normalize(cross(cam_r, cam_u));
            vec3 side_raw = cross(vel_dir, cam_f);
            vec3 side_dir = (length(side_raw) > 1.0e-3) ? normalize(side_raw) : cam_r;
            wp = vec4(center + side_dir * (a_pos.x * cross_r) + vel_dir * (a_pos.y * stretch_l), 1.0);
        } else {
            float rad = a_m0.x;
            float spin = a_m0.y;
            float cs = cos(spin);
            float sn = sin(spin);
            float rx = a_pos.x * cs - a_pos.y * sn;
            float ry = a_pos.x * sn + a_pos.y * cs;
            wp = vec4(center + (cam_r * rx + cam_u * ry) * rad, 1.0);
        }
        wn = vec3(a_pos.x, a_pos.y, life_r);
    } else {
        vec4 m3_fixed = vec4(a_m3.xyz, 1.0);
        mat4 model = mat4(a_m0, a_m1, a_m2, m3_fixed);
        wp = model * vec4(a_pos.xyz, 1.0);
        float w_time = u_sky_horizon_tod.w;
        if (detail_mode > 5.5 && detail_mode < 6.5) {
            float bend_w = clamp((a_pos.y - 0.50) / 5.4, 0.0, 1.45);
            float sway_amp = bend_w * (0.28 + 0.72 * bend_w);
            float flutter_w = clamp(length(a_pos.xz) * 0.45, 0.0, 1.0) * clamp(a_pos.y * 0.35, 0.0, 1.0);
            float gust_ph = wp.x * 0.065 + wp.z * 0.048 - w_time * 1.45;
            float gust_x = sin(gust_ph) * 0.22 + sin(gust_ph * 2.17 + 1.3) * 0.07;
            float gust_z = cos(gust_ph * 0.87 + 0.7) * 0.16 + sin(gust_ph * 2.41) * 0.05;
            float leaf_fl = sin(w_time * 5.2 + wp.x * 2.9 + wp.y * 2.3 + wp.z * 2.7) * 0.055 * flutter_w;
            wp.x += gust_x * sway_amp + leaf_fl;
            wp.z += gust_z * sway_amp + leaf_fl * 0.75;
            wp.y += abs(gust_x) * (-0.035) * sway_amp + cos(w_time * 4.4 + wp.x * 2.1 + wp.z * 2.5) * 0.028 * flutter_w;
        } else if (detail_mode > 7.5 && detail_mode < 8.5) {
            float r_wave = sin(wp.x * 0.48 + wp.z * 0.34 - w_time * 1.95) * 0.026
                + sin(-wp.x * 0.17 + wp.z * 0.31 - w_time * 1.78) * 0.020;
            wp.y += r_wave;
        } else if (detail_mode > 2.5 && detail_mode < 3.5) {
            float o_wave = sin(wp.x * 0.23 + wp.z * 0.11 - w_time * 1.35) * 0.058
                + sin(-wp.x * 0.17 + wp.z * 0.31 - w_time * 1.78) * 0.042;
            wp.y += o_wave;
        }
        vec3 c0 = a_m0.xyz;
        vec3 c1 = a_m1.xyz;
        vec3 c2 = a_m2.xyz;
        mat3 cof = mat3(cross(c1, c2), cross(c2, c0), cross(c0, c1));
        wn = normalize(cof * a_norm.xyz);
    }
    gl_Position = u_view_proj * wp;
    v_world_pos = wp.xyz;
    v_world_norm = wn;
    v_base_met = (a_submat.w > 0.5)
        ? vec4(a_submat.rgb, a_albedo_met.w)
        : vec4(a_albedo_met.rgb * a_submat.rgb, a_albedo_met.w);
    v_emissive_rough = a_emissive_rough;
    v_submat_mode = a_submat.w;
    v_detail_mode = detail_mode;
}
"#;

/// Hardware WebGL2 instanced 3D PBR open-world fragment shader (analytical ray-traced canyon & clearcoat reflections, soft contact AO, multi-bounce GI, glowing skyscraper facades, wet boulevard puddles, streetlights, and volumetric haze + ACES).
pub(crate) const WEB_GL2_SCENE_3D_MESH_FRAG: &str = r#"#version 300 es
precision highp float;
in highp vec3 v_world_pos;
in highp vec3 v_world_norm;
in highp vec4 v_base_met;
in highp vec4 v_emissive_rough;
in highp float v_submat_mode;
in highp float v_detail_mode;
uniform highp vec4 u_camera_pos;
uniform highp vec4 u_sun_dir_fog;
uniform highp vec4 u_sun_color_ambient;
uniform highp vec4 u_sky_horizon_tod;
uniform highp vec4 u_sky_zenith_aspect;
out vec4 out_color;
vec3 euv_aces(vec3 hdr) {
    vec3 x = max(hdr, vec3(0.0));
    vec3 num = x * (2.51 * x + 0.03);
    vec3 den = x * (2.43 * x + 0.59) + 0.14;
    return pow(clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0)), vec3(1.0 / 2.2));
}
float euv_hash(vec2 cell) {
    vec2 p = fract(cell * vec2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x);
}
float euv_noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    vec4 px = fract(vec4(i.x, i.x + 1.0, i.x, i.x + 1.0) * 0.1031);
    vec4 py = fract(vec4(i.y, i.y, i.y + 1.0, i.y + 1.0) * 0.1030);
    vec4 d = px * (py + 33.33) + py * (px + 33.33);
    px += d;
    py += d;
    vec4 h = fract((px + py) * px);
    vec2 m = mix(h.xz, h.yw, u.x);
    return mix(m.x, m.y, u.y);
}
float euv_box_pulse(float x, float a, float b, float fw) {
    float w = b - a;
    float f = max(fw, 1.0e-4);
    float x0 = x - 0.5 * f;
    float x1 = x + 0.5 * f;
    float i0 = floor(x0) * w + clamp(fract(x0) - a, 0.0, w);
    float i1 = floor(x1) * w + clamp(fract(x1) - a, 0.0, w);
    return clamp((i1 - i0) / f, 0.0, 1.0);
}
float euv_box_band(float x, float lo, float hi, float fw) {
    float f = max(fw, 1.0e-4);
    float x0 = x - 0.5 * f;
    float x1 = x + 0.5 * f;
    return clamp((min(x1, hi) - max(x0, lo)) / f, 0.0, 1.0);
}
float euv_box_step(float x, float edge, float fw) {
    float f = max(fw, 1.0e-4);
    return clamp((x - edge) / f + 0.5, 0.0, 1.0);
}
float euv_loop_arc_s(float wpx, float wpz) {
    if (wpz < -140.0) {
        float ry = -(wpz + 140.0);
        float rx = -(wpx - 64.0);
        float rx_safe = (abs(rx) < 1.0e-5 && abs(ry) < 1.0e-5) ? 1.0 : rx;
        return 140.0 + 64.0 * atan(ry, rx_safe);
    }
    if (wpz > 140.0) {
        float ry = wpz - 140.0;
        float rx = wpx - 64.0;
        float rx_safe = (abs(rx) < 1.0e-5 && abs(ry) < 1.0e-5) ? 1.0 : rx;
        return 621.06193 + 64.0 * atan(ry, rx_safe);
    }
    return (wpx <= 64.0) ? -wpz : (481.06193 + wpz);
}
vec3 euv_trace_city_reflection(
    vec3 pos,
    vec3 refl_dir,
    vec3 sun_dir,
    vec3 sky_hor,
    vec3 sky_zen,
    vec3 sun_col,
    float roughness
) {
    vec3 env_col = mix(sky_hor, sky_zen, smoothstep(0.0, 0.72, clamp(refl_dir.y, 0.0, 1.0)));
    float s_dot = max(dot(refl_dir, sun_dir), 0.0);
    float s2 = s_dot * s_dot;
    float s4 = s2 * s2;
    float s16 = s4 * s4 * s4 * s4;
    float sun_lobe = mix(s16 * s16 * s16, s4, clamp(roughness * 1.4, 0.0, 1.0));
    env_col += sun_col * (sun_lobe * (1.85 - roughness * 1.25));
    float o_spine_z = clamp(pos.z, -140.0, 140.0);
    vec2 o_rel = vec2(pos.x - 64.0, pos.z - o_spine_z);
    float o_d = length(o_rel);
    float o_u = o_d - 64.0;
    vec2 o_rad = (o_d > 1.0e-4) ? (o_rel / o_d) : vec2(-1.0, 0.0);
    float r_rad = dot(refl_dir.xz, o_rad);
    if (abs(r_rad) > 0.05 && refl_dir.y > -0.25 && abs(o_u) < 16.5) {
        float wall_u = (r_rad >= 0.0) ? 16.2 : -16.2;
        float t_wall = (wall_u - o_u) / r_rad;
        if (t_wall > 0.5 && t_wall < 110.0) {
            float hit_x = pos.x + refl_dir.x * t_wall;
            float hit_y = pos.y + refl_dir.y * t_wall;
            float hit_z = pos.z + refl_dir.z * t_wall;
            if (hit_y > 0.15 && hit_y < 46.0 && hit_x < 142.5) {
                vec2 o_tan = vec2(-o_rad.y, o_rad.x);
                float hit_u = dot(vec2(hit_x, hit_z), o_tan);
                float rough_att = 1.0 / (1.0 + roughness * 8.5);
                float dist_att = exp(-t_wall * 0.016);
                vec3 facade_col = sky_hor * 0.24 + vec3(0.025, 0.030, 0.042);
                float refl_blur = clamp(roughness * 1.8 + t_wall * 0.012, 0.08, 1.25);
                if (hit_y < 3.45) {
                    float su_s = hit_u * 0.26;
                    float pane = euv_box_pulse(su_s, 0.10, 0.90, refl_blur);
                    float sh = euv_hash(vec2(floor(su_s), 7.0));
                    vec3 shop = (sh < 0.40) ? vec3(1.22, 0.80, 0.36) : ((sh < 0.62) ? vec3(0.30, 0.92, 1.24) : ((sh < 0.80) ? vec3(1.16, 0.34, 0.72) : vec3(0.0)));
                    float shop_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(vec3(0.76, 0.58, 0.54), shop, shop_coh) * (pane * 0.72 * rough_att);
                } else {
                    float su = hit_u * 0.48;
                    float sy = hit_y * 0.33;
                    float pane = euv_box_pulse(su, 0.14, 0.86, refl_blur) * euv_box_pulse(sy, 0.18, 0.84, refl_blur);
                    float ch = euv_hash(vec2(floor(su), floor(sy)));
                    vec3 win_glow = (ch < 0.22) ? vec3(1.28, 0.88, 0.44)
                        : ((ch < 0.33) ? vec3(0.30, 0.90, 1.28)
                        : ((ch < 0.42) ? vec3(0.98, 0.96, 0.90)
                        : ((ch < 0.50) ? vec3(1.10, 0.36, 0.74) : vec3(0.0))));
                    float win_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(vec3(0.49, 0.40, 0.36), win_glow, win_coh) * (pane * (0.38 + 0.56 * rough_att));
                }
                env_col = mix(env_col, facade_col, clamp((0.42 + 0.48 * rough_att) * dist_att, 0.0, 0.90));
            }
        }
    }
    if (refl_dir.y > 0.02 && pos.y < 6.6) {
        float t_lamp = (6.8 - pos.y) / refl_dir.y;
        if (t_lamp > 0.5 && t_lamp < 95.0) {
            float lx = pos.x + refl_dir.x * t_lamp;
            float lz = pos.z + refl_dir.z * t_lamp;
            float l_sz = clamp(lz, -140.0, 140.0);
            float l_u = length(vec2(lx - 64.0, lz - l_sz)) - 64.0;
            float du_l = abs(abs(l_u) - 10.6);
            if (du_l < 14.0) {
                float l_s = euv_loop_arc_s(lx, lz);
                float l_phase = l_s * (40.0 / 962.12386);
                float l_idx = floor(l_phase + 0.5);
                float ds_l = abs(l_phase - l_idx) * 24.0531;
                float spread = 0.72 + roughness * 4.4;
                float lamp_glow = exp(-(du_l * du_l + ds_l * ds_l * 0.32) / (spread * spread)) * exp(-t_lamp * 0.020);
                float lp_h = fract(abs(l_idx) * 0.25);
                vec3 lamp_c = (lp_h < 0.25) ? vec3(1.48, 0.96, 0.42) : ((lp_h < 0.50) ? vec3(0.45, 1.15, 1.50) : ((lp_h < 0.75) ? vec3(1.40, 0.58, 0.90) : vec3(1.44, 1.06, 0.58)));
                env_col += lamp_c * (lamp_glow * (1.28 - roughness * 0.72));
            }
        }
    }
    return env_col;
}
void main() {
    vec3 to_cam = u_camera_pos.xyz - v_world_pos;
    float dist = max(length(to_cam), 0.0001);
    vec3 view_dir = to_cam / dist;
    vec3 sun_dir = normalize(u_sun_dir_fog.xyz);
    if (v_detail_mode > 8.5) {
        vec2 p = v_world_norm.xy;
        float life_r = clamp(v_world_norm.z, 0.0, 1.0);
        if (v_detail_mode > 9.5) {
            float r2 = p.x * p.x * 2.2 + p.y * p.y;
            if (r2 >= 1.0) {
                discard;
            }
            float core = exp(-r2 * 5.2);
            float halo = exp(-r2 * 2.0) * 0.55;
            float spark_a = clamp((core + halo) * v_base_met.w, 0.0, 1.0);
            if (spark_a < 0.005) {
                discard;
            }
            vec3 spark_hdr = (v_base_met.rgb * 0.60 + v_emissive_rough.rgb) * (1.25 + core * 2.4);
            out_color = vec4(euv_aces(spark_hdr * u_camera_pos.w), spark_a);
            return;
        }
        float r2 = dot(p, p);
        if (r2 >= 1.0) {
            discard;
        }
        float seed = v_emissive_rough.w;
        float w_time = u_sky_horizon_tod.w;
        vec2 q = p * (1.80 + life_r * 0.90) + vec2(seed * 13.7, -seed * 9.3) + vec2(w_time * 0.20, -w_time * 0.36);
        float w1 = euv_noise(q * 1.15) - 0.5;
        float w2 = euv_noise(q * 1.15 + vec2(3.7, -2.9)) - 0.5;
        vec2 qw = q + vec2(w1, w2) * 0.72;
        float fbm = euv_noise(qw) * 0.50
            + euv_noise(qw * 2.15 + vec2(4.3, -1.7)) * 0.30
            + euv_noise(qw * 4.40 - vec2(2.1, 5.2)) * 0.14
            + euv_noise(qw * 8.60 + vec2(1.4, 3.1)) * 0.06;
        float rad_env = smoothstep(1.0, 0.08, sqrt(r2));
        float bot_soft = smoothstep(-1.0, -0.35, p.y);
        float density = smoothstep(0.14, 0.76, rad_env * (0.58 + 0.76 * fbm)) * (0.45 + 0.55 * bot_soft);
        float smoke_a = clamp(density * v_base_met.w * 0.78, 0.0, 0.86);
        if (smoke_a < 0.005) {
            discard;
        }
        float top_lit = clamp(p.y * 0.42 + 0.54 + (fbm - 0.48) * 0.55, 0.0, 1.0);
        float sun_fwd = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float sf4 = (sun_fwd * sun_fwd) * (sun_fwd * sun_fwd);
        float sun_luma = clamp(dot(u_sun_color_ambient.rgb, vec3(0.30, 0.55, 0.15)), 0.16, 1.45);
        vec3 sh_col = v_base_met.rgb * (u_sky_zenith_aspect.rgb * 0.44 + u_sky_horizon_tod.rgb * 0.36 + vec3(0.24, 0.28, 0.36) * sun_luma);
        vec3 hi_col = v_base_met.rgb * (vec3(1.08, 1.06, 1.04) * sun_luma + u_sun_color_ambient.rgb * (0.34 + 0.42 * sf4));
        vec3 smoke_hdr = mix(sh_col, hi_col, top_lit) + v_emissive_rough.rgb;
        float fog_t = 1.0 - exp(-dist * u_sun_dir_fog.w * 0.85);
        smoke_hdr = mix(smoke_hdr, u_sky_horizon_tod.rgb, clamp(fog_t, 0.0, 0.82));
        out_color = vec4(euv_aces(smoke_hdr * u_camera_pos.w), smoke_a);
        return;
    }
    vec3 norm = normalize(v_world_norm);
    float out_alpha = 1.0;
    vec3 dpdx = dFdx(v_world_pos);
    vec3 dpdy = dFdy(v_world_pos);
    vec3 fw_p = abs(dpdx) + abs(dpdy);
    float fw_xz = length(fw_p.xz);
    float fw_p_len = length(fw_p);
    float fw_n_len = length(fwidth(norm));
    vec3 base_col = v_base_met.rgb;
    float metallic = clamp(v_base_met.w, 0.0, 1.0);
    float roughness = clamp(v_emissive_rough.w, 0.05, 1.0);
    vec3 emissive = (v_submat_mode > 1.5) ? base_col * 1.55 : v_emissive_rough.rgb;
    float env_boost = 0.92;
    float clearcoat = 0.0;
    float contact_ao = 1.0;
    vec3 local_lamp_light = vec3(0.0);
    float water_surface = 0.0;
    float water_is_ocean = 0.0;
    float water_rough = 0.032;
    float water_foam = 0.0;
    float water_crest = 0.0;
    vec3 water_norm = norm;
    vec3 water_sub_col = base_col;
    vec3 water_lamp_diff = vec3(0.0);
    vec3 water_lamp_spec = vec3(0.0);
    if (v_detail_mode > 0.5 && v_detail_mode < 1.5 && norm.y > 0.45) {
        float wpx = v_world_pos.x;
        float wpz = v_world_pos.z;
        float w_time = u_sky_horizon_tod.w;
        float fw_x = max(fw_p.x, 0.015);
        float fw_z = max(fw_p.z, 0.015);
        float spine_z = clamp(wpz, -140.0, 140.0);
        vec2 rel_loop = vec2(wpx - 64.0, wpz - spine_z);
        float d_spine = length(rel_loop);
        float road_u = d_spine - 64.0;
        float abs_u = abs(road_u);
        vec2 rad_dir = (d_spine > 1.0e-4) ? (rel_loop / d_spine) : vec2(-1.0, 0.0);
        vec2 tan_dir = vec2(-rad_dir.y, rad_dir.x);
        float fw_u = max(abs(rad_dir.x) * fw_p.x + abs(rad_dir.y) * fw_p.z, 0.015);
        float arc_scale = (abs(wpz) > 140.0) ? (64.0 / max(d_spine, 16.0)) : 1.0;
        float fw_s = max((abs(tan_dir.x) * fw_p.x + abs(tan_dir.y) * fw_p.z) * arc_scale, 0.015);
        float est_off_bay = 4.5 * sin(wpx * 0.032);
        float est_mouth_d = min(abs(wpz - (-266.0 + est_off_bay)), abs(wpz - (266.0 + est_off_bay)));
        float estuary_open = smoothstep(8.2, 16.5, est_mouth_d);
        float bay_w = euv_box_step(wpx, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine);
        float micro_fade = (1.0 - smoothstep(14.0, 48.0, dist)) * (1.0 - smoothstep(0.05, 0.22, fw_xz));
        if (bay_w > 0.001) {
            float shore_d = max(wpx - 144.0, 0.0);
            float warp_a = euv_noise(vec2(wpx * 0.075 - w_time * 0.14, wpz * 0.065 + w_time * 0.09)) * 2.4;
            float warp_b = euv_noise(vec2(wpx * 0.19 + 4.2, wpz * 0.17 - w_time * 0.22)) * 1.4;
            float aa1 = 1.0 / (1.0 + fw_xz * 0.42);
            float aa2 = 1.0 / (1.0 + fw_xz * 0.68);
            float aa3 = 1.0 / (1.0 + fw_xz * 1.25);
            float aa4 = 1.0 / (1.0 + fw_xz * 2.35);
            float p1 = wpx * 0.23 + wpz * 0.11 + warp_a - w_time * 1.35;
            float p2 = -wpx * 0.17 + wpz * 0.31 + warp_b - w_time * 1.78;
            float p3 = wpx * 0.57 - wpz * 0.49 + warp_b * 0.7 - w_time * 2.45;
            float p4 = wpx * 1.32 + wpz * 1.08 - w_time * 3.15;
            float gx = cos(p1) * 0.23 * 0.12 * aa1 - cos(p2) * 0.17 * 0.095 * aa2 + cos(p3) * 0.57 * 0.048 * aa3 + cos(p4) * 1.32 * 0.018 * aa4;
            float gz = cos(p1) * 0.11 * 0.12 * aa1 + cos(p2) * 0.31 * 0.095 * aa2 - cos(p3) * 0.49 * 0.048 * aa3 + cos(p4) * 1.08 * 0.018 * aa4;
            float dist_damp = 1.0 - smoothstep(65.0, 260.0, dist) * 0.65;
            water_norm = normalize(vec3(-gx * dist_damp, 1.0, -gz * dist_damp));
            water_crest = clamp((sin(p1) * 0.45 + sin(p2) * 0.35 + sin(p3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
            float shallow_t = exp(-shore_d * 0.055);
            float cloud_var = 0.84 + 0.24 * euv_noise(vec2(wpx * 0.018 - w_time * 0.025, wpz * 0.018 + w_time * 0.015));
            float seawall_shadow = mix(1.0, mix(0.46, 1.0, smoothstep(0.0, 1.8, shore_d)), estuary_open);
            vec3 bay_col = mix(vec3(0.005, 0.044, 0.118), vec3(0.018, 0.165, 0.205), shallow_t);
            float est_plume = (1.0 - estuary_open) * exp(-shore_d * 0.075);
            water_sub_col = mix(bay_col, vec3(0.014, 0.135, 0.165), est_plume * 0.55) * (cloud_var * seawall_shadow);
            float surf_n = euv_noise(vec2(wpx * 0.48 - w_time * 0.55, wpz * 0.34 + w_time * 0.18));
            float surf_n2 = euv_noise(vec2(wpx * 1.35 + 3.1, wpz * 1.15 - w_time * 0.40));
            float surf_wave = sin(shore_d * 1.65 - w_time * 1.95 + surf_n * 3.4) * 0.5 + 0.5;
            float shore_band = exp(-shore_d * 0.38) * estuary_open;
            float foam_aa = 1.0 - smoothstep(0.25, 1.25, fw_xz);
            float lace = smoothstep(0.32, 0.72, surf_n * 0.62 + surf_n2 * 0.38 + shore_band * 0.42);
            water_foam = clamp((shore_band * (0.45 + 0.55 * surf_wave) * lace + exp(-shore_d * 2.2) * 0.65 * estuary_open) * foam_aa, 0.0, 0.94);
            water_surface = bay_w;
            water_is_ocean = bay_w;
            water_rough = 0.042;
            contact_ao = mix(1.0, mix(0.62, 1.0, smoothstep(0.0, 2.2, shore_d)), estuary_open);
        }
        if (bay_w < 0.999) {
            float agg_a = (micro_fade > 0.005) ? euv_noise(vec2(wpx * 8.5, wpz * 8.5)) : 0.5;
            float agg_b = (micro_fade > 0.005) ? euv_noise(vec2(wpx * 24.0 + 7.3, wpz * 24.0 - 4.1)) : 0.5;
            float agg_h = agg_a * 0.48 + agg_b * 0.52;
            float grain_n = agg_h - 0.5;
            if (abs_u > 14.2) {
                float is_inner = step(d_spine, 64.0);
                float r_cx = -92.0 + 9.0 * sin(wpz * 0.022) + 3.5 * cos(wpz * 0.048);
                float d_ns = (abs(wpz) < 274.0) ? abs(wpx - r_cx) : 999.0;
                float r_est_off = 4.5 * sin(wpx * 0.032);
                float d_en = (wpx >= r_cx - 6.0 && wpx <= 146.0) ? abs(wpz - (-266.0 + r_est_off)) : 999.0;
                float d_es = (wpx >= r_cx - 6.0 && wpx <= 146.0) ? abs(wpz - (266.0 + r_est_off)) : 999.0;
                float d_river = min(d_ns, min(d_en, d_es));
                float bridge_deck = (d_ns < 11.4)
                    ? max(
                        max(
                            euv_box_band(wpz, -122.4, -113.6, fw_z),
                            euv_box_band(wpz, -4.4, 4.4, fw_z)
                        ),
                        euv_box_band(wpz, 113.6, 122.4, fw_z)
                    )
                    : 0.0;
                float riv_water_w = (1.0 - euv_box_step(d_river, 8.6, fw_xz)) * (1.0 - bridge_deck);
                float is_carved_bed = step(v_world_pos.y, -0.025) * (1.0 - bridge_deck);
                float cob_row = floor(wpz * 1.65);
                float cob_u = wpx * 1.25 + 0.5 * fract(cob_row * 0.5);
                float cob_v = wpz * 1.65;
                float cob_su = euv_box_pulse(cob_u, 0.0, 0.075, fw_x * 1.25);
                float cob_sv = euv_box_pulse(cob_v, 0.0, 0.085, fw_z * 1.65);
                float cob_joint = clamp(cob_su + cob_sv - cob_su * cob_sv, 0.0, 1.0);
                float cob_h = euv_hash(vec2(floor(cob_u), cob_row));
                float cob_var = 0.90 + 0.20 * mix(0.5, cob_h, 1.0 - smoothstep(0.08, 0.26, fw_xz));
                vec3 plaza_tone = mix(vec3(0.30, 0.31, 0.33), vec3(0.37, 0.36, 0.34), is_inner);
                vec3 cobble_col = plaza_tone * cob_var * mix(1.0, 0.66, cob_joint) * (1.0 + grain_n * 0.14 * micro_fade);
                float west_park = smoothstep(-53.0, -59.0, wpx) * smoothstep(-132.0, -124.0, wpx) * smoothstep(286.0, 276.0, abs(wpz));
                float est_park = smoothstep(24.0, 17.0, min(abs(wpz + 266.0), abs(wpz - 266.0))) * smoothstep(-130.0, -120.0, wpx) * smoothstep(144.0, 138.0, wpx);
                float rim_green = max(smoothstep(-136.0, -145.0, wpx), smoothstep(286.0, 296.0, abs(wpz)));
                float inner_meadow = smoothstep(49.0, 44.0, d_spine)
                    * smoothstep(4.0, 7.5, abs(wpx - 38.0))
                    * smoothstep(4.0, 7.5, abs(wpx - 91.0))
                    * smoothstep(126.0, 118.0, abs(wpz))
                    * smoothstep(0.36, 0.54, euv_noise(vec2(wpx * 0.045 + 1.2, wpz * 0.045 - 2.8)));
                float park_w = clamp(max(max(west_park, est_park), max(rim_green * 0.68, inner_meadow)), 0.0, 1.0) * (1.0 - bridge_deck);
                float grass_n1 = euv_noise(vec2(wpx * 0.085 + 3.4, wpz * 0.085 - 1.9));
                float grass_n2 = euv_noise(vec2(wpx * 0.42 - 7.1, wpz * 0.42 + 4.8));
                float clover_n = (micro_fade > 0.005) ? euv_noise(vec2(wpx * 3.8 + 1.5, wpz * 3.8 - 2.3)) : 0.5;
                vec3 grass_col = mix(vec3(0.068, 0.165, 0.056), vec3(0.145, 0.255, 0.082), grass_n1 * 0.62 + grass_n2 * 0.38);
                grass_col = mix(grass_col, vec3(0.195, 0.285, 0.098), smoothstep(0.58, 0.85, clover_n) * 0.42 * micro_fade);
                grass_col *= (0.92 + 0.16 * grain_n * micro_fade);
                vec3 land_col = mix(cobble_col, grass_col, park_w);
                float shore_sand_w = smoothstep(10.8, 7.6, d_river) * (1.0 - bridge_deck);
                float emb_stone_w = euv_box_band(d_river, 9.6, 11.4, fw_xz) * (1.0 - bridge_deck);
                float wet_depth = clamp(-0.34 - v_world_pos.y, 0.0, 2.5);
                float wet_shore = smoothstep(0.12, -0.45, v_world_pos.y) * (1.0 - bridge_deck);
                float bed_pebble = euv_noise(vec2(wpx * 2.4, wpz * 2.4)) * 0.6 + euv_noise(vec2(wpx * 7.2 + 3.1, wpz * 7.2 - 1.9)) * 0.4;
                vec3 dry_pebble = vec3(0.36, 0.33, 0.27) * (0.76 + 0.44 * bed_pebble);
                vec3 sub_bed = mix(vec3(0.16, 0.18, 0.14), vec3(0.06, 0.10, 0.09), smoothstep(0.0, 1.8, wet_depth)) * (0.72 + 0.52 * bed_pebble);
                float caust_b1 = sin(wpx * 1.45 + wpz * 1.05 - w_time * 2.15 + bed_pebble * 2.2);
                float caust_b2 = cos(-wpx * 1.25 + wpz * 1.55 + w_time * 1.85);
                float bed_caust = pow(abs(caust_b1 * 0.55 + caust_b2 * 0.45), 2.4) * smoothstep(0.02, 0.35, wet_depth) * exp(-wet_depth * 0.55) * (1.0 - smoothstep(45.0, 145.0, dist));
                vec3 pebble_col = mix(dry_pebble, sub_bed + vec3(0.12, 0.24, 0.20) * bed_caust, max(wet_shore, is_carved_bed * riv_water_w));
                vec3 emb_col = mix(vec3(0.32, 0.33, 0.31), vec3(0.14, 0.22, 0.12), 0.35 * cob_joint + 0.25 * grass_n2) * mix(1.0, 0.68, cob_joint);
                land_col = mix(land_col, pebble_col, max(shore_sand_w, is_carved_bed));
                land_col = mix(land_col, emb_col, emb_stone_w * 0.72);
                if (is_carved_bed > 0.5) {
                    contact_ao = mix(0.68, 0.96, smoothstep(-2.2, 0.0, v_world_pos.y));
                }
                if (bridge_deck > 0.005) {
                    float br_edge = max(
                        max(euv_box_band(abs(wpz + 118.0), 3.7, 4.4, fw_z), euv_box_band(abs(wpz), 3.7, 4.4, fw_z)),
                        euv_box_band(abs(wpz - 118.0), 3.7, 4.4, fw_z)
                    );
                    vec3 br_col = mix(vec3(0.35, 0.34, 0.32) * cob_var * mix(1.0, 0.72, cob_joint), vec3(0.48, 0.46, 0.42), br_edge);
                    land_col = mix(land_col, br_col, bridge_deck);
                }
                float seawall_coping = euv_box_band(wpx, 142.4, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                float seawall_lip = euv_box_band(wpx, 143.65, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                float sea_spray = exp(-max(144.0 - wpx, 0.0) * 0.65) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                vec3 coping_col = mix(vec3(0.42, 0.44, 0.46), vec3(0.22, 0.24, 0.27), seawall_lip) * (1.0 - 0.28 * sea_spray);
                base_col = mix(land_col, coping_col, seawall_coping);
                metallic = 0.0;
                float plaza_damp = smoothstep(0.56, 0.78, euv_noise(vec2(wpx * 0.14 + 2.1, wpz * 0.14 - 3.7))) * (1.0 - park_w);
                roughness = mix(mix(0.82, 0.50, plaza_damp), 0.90, park_w);
                roughness = mix(roughness, 0.54, max(sea_spray, shore_sand_w * 0.7));
                env_boost = mix(0.84, 0.52, park_w);
                if (riv_water_w <= 0.005) {
                    contact_ao = mix(mix(0.86, 0.96, seawall_coping) * (1.0 - 0.28 * seawall_lip), 0.92, park_w);
                }
            } else {
                float road_s = euv_loop_arc_s(wpx, wpz);
                float curb_w = euv_box_step(abs_u, 10.2, fw_u);
                float walk_w = euv_box_step(abs_u, 10.8, fw_u);
                float om_curb = 1.0 - curb_w;
                float inner_lin = 1.0 - clamp(abs(abs_u - 3.65) * 0.85, 0.0, 1.0);
                float outer_lin = 1.0 - clamp(abs(abs_u - 6.85) * 0.95, 0.0, 1.0);
                float tire_wear = clamp(inner_lin * inner_lin + outer_lin * outer_lin, 0.0, 1.0) * om_curb;
                float gutter_band = (1.0 - clamp(abs(abs_u - 9.55) * 2.2, 0.0, 1.0)) * om_curb;
                float curb_pool_guard = smoothstep(10.18, 9.72, abs_u);
                float center_crown = (1.0 - clamp(abs_u * 0.65, 0.0, 1.0)) * om_curb;
                float puddle_fade = 1.0 - smoothstep(54.0, 140.0, dist);
                float wet_field = 0.0;
                float wet_porosity = 0.0;
                float water_mask = 0.0;
                float w_depth = 0.0;
                if (puddle_fade > 0.005 && om_curb > 0.005) {
                    float n0 = euv_noise(vec2(wpx * 0.13 + 3.1, wpz * 0.075 - 1.7));
                    float n1 = euv_noise(vec2(wpx * 0.38 - 5.4, wpz * 0.22 + 2.9));
                    float n2 = euv_noise(vec2(wpx * 1.45 + 8.7, wpz * 1.05 - 4.3));
                    wet_field = n0 * 0.56 + n1 * 0.28 + n2 * 0.16 + tire_wear * 0.13 + gutter_band * 0.17 - center_crown * 0.22;
                    wet_porosity = smoothstep(0.45, 0.60, wet_field) * om_curb * puddle_fade;
                    float shore_micro = (agg_h - 0.5) * 0.058 * (0.28 + 0.72 * micro_fade) + (n2 - 0.5) * 0.045;
                    float puddle_h = wet_field + shore_micro;
                    float shore_w = clamp(0.020 + fw_xz * 0.042, 0.020, 0.095);
                    water_mask = smoothstep(0.60 - shore_w, 0.60 + shore_w, puddle_h) * om_curb * curb_pool_guard * puddle_fade;
                    w_depth = clamp((wet_field - 0.58) * 3.8, 0.0, 1.0) * water_mask;
                }
                float agg_bump_w = (1.0 - smoothstep(8.0, 36.0, dist)) * (1.0 - smoothstep(0.025, 0.13, fw_xz)) * om_curb;
                if (agg_bump_w > 0.01) {
                    float agg_bx = euv_noise(vec2((wpx + 0.022) * 24.0 + 7.3, wpz * 24.0 - 4.1));
                    float agg_bz = euv_noise(vec2(wpx * 24.0 + 7.3, (wpz + 0.022) * 24.0 - 4.1));
                    float bump_amp = 0.22 * agg_bump_w * mix(1.0, 0.52, wet_porosity);
                    norm = normalize(vec3((agg_b - agg_bx) * bump_amp, 1.0, (agg_b - agg_bz) * bump_amp));
                }
                vec2 total_ripple = vec2(0.0);
                float ripple_fade = (1.0 - smoothstep(24.0, 72.0, dist)) * (1.0 - smoothstep(0.05, 0.22, fw_xz)) * smoothstep(0.03, 0.26, w_depth);
                if (water_mask > 0.005) {
                    if (ripple_fade > 0.005) {
                        float rw1 = wpx * 2.4 + wpz * 1.5 - w_time * 1.85;
                        float rw2 = -wpx * 1.8 + wpz * 3.1 - w_time * 2.35;
                        vec2 wind_g = vec2(cos(rw1) * 2.4 - cos(rw2) * 1.8, cos(rw1) * 1.5 + cos(rw2) * 3.1) * 0.0028;
                        vec2 r_uv = vec2(wpx, wpz) * 0.62;
                        vec2 r_cell = floor(r_uv);
                        vec2 r_f = fract(r_uv) - 0.5;
                        float r_seed = euv_hash(r_cell);
                        float r_cyc = fract(w_time * 0.45 + r_seed * 6.2831);
                        vec2 r_ctr = (vec2(fract(r_seed * 17.3), fract(r_seed * 31.7)) - 0.5) * 0.42;
                        vec2 r_d = r_f - r_ctr;
                        float r_dist = length(r_d);
                        float r_rad = r_cyc * 0.44;
                        float r_dr = (r_dist - r_rad) * 20.0;
                        float r_env = exp(-(r_dr * r_dr)) * (1.0 - r_cyc) * smoothstep(0.0, 0.08, r_cyc) * smoothstep(0.45, 0.24, r_dist);
                        float r_w = sin((r_dist - r_rad) * 46.0) * r_env * step(0.42, r_seed);
                        vec2 drop_g = (r_d / max(r_dist, 0.015)) * (r_w * 0.012);
                        total_ripple = clamp((wind_g + drop_g) * ripple_fade, vec2(-0.018), vec2(0.018));
                    }
                    water_norm = normalize(vec3(-total_ripple.x, 1.0, -total_ripple.y));
                }
                vec3 dry_road = (base_col * 1.38 + vec3(0.036, 0.038, 0.042))
                    * (1.0 + grain_n * 0.34 * micro_fade)
                    * (1.0 - 0.14 * tire_wear)
                    * (1.0 - 0.22 * gutter_band);
                vec3 road_col = dry_road;
                float yellow_w = euv_box_band(abs_u, 0.135, 0.305, fw_u) * om_curb;
                if (yellow_w > 0.005) {
                    float pv = 0.94 + grain_n * 0.16 * micro_fade;
                    road_col = mix(road_col, vec3(0.92, 0.65, 0.10) * pv, yellow_w * 0.95);
                }
                float dash_on = euv_box_pulse(road_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                float lane_w = euv_box_band(abs_u, 4.565, 4.735, fw_u) * dash_on * om_curb;
                float shoulder_w = euv_box_band(abs_u, 9.15, 9.35, fw_u) * om_curb;
                float straight_w = smoothstep(134.0, 126.0, abs(wpz));
                float cross_z = euv_box_pulse((road_s + 18.0) * 0.02494481, 0.455, 0.545, fw_s * 0.02494481) * straight_w;
                float cross_x_mask = euv_box_band(abs_u, 0.55, 8.65, fw_u);
                float cross_bars = euv_box_pulse(road_u * 0.85, 0.0, 0.50, fw_u * 0.85);
                float cross_w = cross_z * cross_x_mask * cross_bars * 0.88 * om_curb;
                float white_w = max(max(shoulder_w, lane_w), cross_w);
                if (white_w > 0.005) {
                    float pv = 0.92 + grain_n * 0.14 * micro_fade;
                    road_col = mix(road_col, vec3(0.82, 0.85, 0.90) * pv, white_w * 0.92);
                }
                vec3 damp_col = pow(max(road_col, vec3(1.0e-4)), vec3(1.35)) * 0.60;
                vec3 surf_road_col = mix(road_col, damp_col, wet_porosity);
                vec3 sub_col = damp_col;
                if (water_mask > 0.005) {
                    vec2 ref_shift = (-view_dir.xz / max(view_dir.y + 0.35, 0.35)) * (w_depth * 0.032) + total_ripple * (w_depth * 1.65);
                    float sub_u = road_u + dot(ref_shift, rad_dir);
                    float sub_abs_u = abs(sub_u);
                    float sub_s = road_s + dot(ref_shift, tan_dir);
                    float sub_agg = (micro_fade > 0.005) ? (euv_noise(vec2((wpx + ref_shift.x) * 24.0 + 7.3, (wpz + ref_shift.y) * 24.0 - 4.1)) - 0.5) : 0.0;
                    vec3 sub_base = (base_col * 1.38 + vec3(0.036, 0.038, 0.042))
                        * (1.0 + sub_agg * 0.30 * micro_fade)
                        * (1.0 - 0.14 * tire_wear)
                        * (1.0 - 0.22 * gutter_band);
                    float sy_w = euv_box_band(sub_abs_u, 0.135, 0.305, fw_u) * om_curb;
                    if (sy_w > 0.005) {
                        sub_base = mix(sub_base, vec3(0.92, 0.65, 0.10) * (0.92 + sub_agg * 0.14 * micro_fade), sy_w * 0.95);
                    }
                    float sd_on = euv_box_pulse(sub_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                    float sl_w = euv_box_band(sub_abs_u, 4.565, 4.735, fw_u) * sd_on * om_curb;
                    float ss_w = euv_box_band(sub_abs_u, 9.15, 9.35, fw_u) * om_curb;
                    float sc_z = euv_box_pulse((sub_s + 18.0) * 0.02494481, 0.455, 0.545, fw_s * 0.02494481) * straight_w;
                    float sc_w = sc_z * euv_box_band(sub_abs_u, 0.55, 8.65, fw_u) * euv_box_pulse(sub_u * 0.85, 0.0, 0.50, fw_u * 0.85) * 0.88 * om_curb;
                    float sw_w = max(max(ss_w, sl_w), sc_w);
                    if (sw_w > 0.005) {
                        sub_base = mix(sub_base, vec3(0.82, 0.85, 0.90) * (0.90 + sub_agg * 0.12 * micro_fade), sw_w * 0.92);
                    }
                    vec3 sub_damp = pow(max(sub_base, vec3(1.0e-4)), vec3(1.35)) * 0.58;
                    vec3 beer_atten = exp(-w_depth * vec3(1.15, 0.88, 0.72));
                    float meniscus_rim = 1.0 - 0.18 * (1.0 - smoothstep(0.0, 0.22, w_depth));
                    sub_col = sub_damp * beer_atten * meniscus_rim;
                }
                float curb_joint = euv_box_pulse(road_s * 0.833, 0.0, 0.045, fw_s * 0.833);
                float curb_bevel = euv_box_band(abs_u, 10.22, 10.42, fw_u);
                vec3 curb_col = mix(vec3(0.42, 0.43, 0.45), vec3(0.50, 0.51, 0.52), curb_bevel)
                    * mix(1.0, 0.72, curb_joint)
                    * (1.0 + grain_n * 0.14 * micro_fade);
                float slab_s = road_s * 0.50;
                float slab_u = (abs_u - 10.8) * 0.625;
                float slab_js = euv_box_pulse(slab_s, 0.0, 0.036, fw_s * 0.50);
                float slab_ju = euv_box_pulse(slab_u, 0.0, 0.045, fw_u * 0.625);
                float slab_joint = clamp(slab_js + slab_ju - slab_js * slab_ju, 0.0, 1.0);
                float slab_h = euv_hash(vec2(floor(slab_s), floor(slab_u)));
                float slab_var = 0.92 + 0.16 * mix(0.5, slab_h, 1.0 - smoothstep(0.08, 0.28, fw_xz));
                float tactile_w = euv_box_band(abs_u, 10.84, 11.16, fw_u);
                float walk_damp = smoothstep(0.52, 0.74, euv_noise(vec2(wpx * 0.18 - 1.4, wpz * 0.18 + 3.2))) * walk_w;
                vec3 walk_slab = vec3(0.32, 0.33, 0.35) * slab_var * mix(1.0, 0.66, slab_joint) * (1.0 + grain_n * 0.16 * micro_fade);
                walk_slab = mix(walk_slab, vec3(0.56, 0.46, 0.24) * (0.90 + 0.18 * grain_n * micro_fade), tactile_w * 0.58);
                vec3 walk_col = mix(walk_slab, walk_slab * 0.68, walk_damp * 0.65);
                base_col = mix(mix(surf_road_col, curb_col, curb_w), walk_col, walk_w);
                metallic = 0.0;
                float dry_rough = mix(0.88, 0.76, tire_wear);
                float damp_rough = mix(dry_rough, 0.38, wet_porosity);
                roughness = mix(mix(damp_rough, 0.74, curb_w), mix(0.82, 0.44, walk_damp), walk_w);
                env_boost = 0.88;
                clearcoat = 0.0;
                float curb_crevice = exp(-abs(abs_u - 10.35) * 4.5);
                float wall_ao = smoothstep(13.8, 11.2, abs_u);
                contact_ao = (1.0 - curb_crevice * 0.24) * mix(0.74, 1.0, wall_ao);
                water_surface = water_mask;
                water_rough = 0.026;
                water_sub_col = sub_col;
                float l_phase = road_s * (40.0 / 962.12386);
                float l_idx = floor(l_phase + 0.5);
                float ds_lamp = (l_idx - l_phase) * 24.0531;
                float du_lamp = ((road_u >= 0.0) ? 10.6 : -10.6) - road_u;
                vec3 to_lamp = vec3(rad_dir.x * du_lamp + tan_dir.x * ds_lamp, 6.8, rad_dir.y * du_lamp + tan_dir.y * ds_lamp);
                float d2_lamp = dot(to_lamp, to_lamp);
                float lamp_att = 1.0 / (1.0 + d2_lamp * 0.026);
                vec3 lamp_dir = to_lamp * inversesqrt(max(d2_lamp, 0.1));
                float l_ndl = max(dot(norm, lamp_dir), 0.0);
                vec3 lamp_h = normalize(view_dir + lamp_dir);
                float l_ndh = max(dot(norm, lamp_h), 0.0);
                float l_a2 = max(roughness * roughness * roughness * roughness, 0.018);
                float l_den = l_ndh * l_ndh * (l_a2 - 1.0) + 1.0;
                float l_spec = min(l_a2 / max(3.14159265 * l_den * l_den, 0.0005), 6.0);
                float lp_h = fract(abs(l_idx) * 0.25);
                vec3 lamp_col = (lp_h < 0.25) ? vec3(1.15, 0.78, 0.34) : ((lp_h < 0.50) ? vec3(0.36, 0.88, 1.18) : ((lp_h < 0.75) ? vec3(1.10, 0.44, 0.72) : vec3(1.12, 0.84, 0.46)));
                local_lamp_light = lamp_col * (lamp_att * l_ndl) * (base_col * 0.48 + vec3(0.02 + 0.06 * wet_porosity) * l_spec);
                if (water_mask > 0.005) {
                    float wl_ndl = max(dot(water_norm, lamp_dir), 0.0);
                    float wl_ndh = max(dot(water_norm, lamp_h), 0.0);
                    float wl_hdv = max(dot(lamp_h, view_dir), 0.0);
                    float wl_om = 1.0 - wl_hdv;
                    float wl_f = 0.02 + 0.98 * (wl_om * wl_om * wl_om * wl_om * wl_om);
                    float wl_a2 = clamp(0.00075 + dist * 0.00004, 0.00075, 0.006);
                    float wl_den = wl_ndh * wl_ndh * (wl_a2 - 1.0) + 1.0;
                    float wl_spec = min(wl_a2 / max(3.14159265 * wl_den * wl_den, 0.0004), 18.0);
                    water_lamp_diff = lamp_col * (lamp_att * wl_ndl) * (sub_col * 0.46);
                    water_lamp_spec = lamp_col * (lamp_att * wl_ndl * wl_f * wl_spec * 0.55);
                }
            }
        }
    } else if (v_detail_mode > 1.5 && v_detail_mode < 2.5) {
        float world_y = v_world_pos.y;
        contact_ao = mix(0.68, 1.0, smoothstep(0.0, 2.4, max(world_y, 0.0)));
        if (norm.y > 0.70 && v_submat_mode < 0.5) {
            float roof_u = euv_box_pulse(v_world_pos.x * 0.35, 0.0, 0.04, max(fw_p.x, 0.01) * 0.35);
            float roof_v = euv_box_pulse(v_world_pos.z * 0.35, 0.0, 0.04, max(fw_p.z, 0.01) * 0.35);
            float roof_seam = clamp(roof_u + roof_v - roof_u * roof_v, 0.0, 1.0);
            float roof_gr = euv_noise(v_world_pos.xz * 4.5) - 0.5;
            base_col = (base_col * 0.42 + vec3(0.16, 0.17, 0.19)) * mix(1.0, 0.72, roof_seam) * (1.0 + roof_gr * 0.14);
            metallic = 0.08;
            roughness = 0.84;
            env_boost = 0.65;
        } else if (abs(norm.y) < 0.35 && v_submat_mode < 0.5) {
            float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
            if (dist_fade > 0.001) {
                vec2 horiz_n = norm.xz;
                float horiz_len = max(length(horiz_n), 1.0e-4);
                vec2 wall_tan = vec2(-horiz_n.y, horiz_n.x) / horiz_len;
                float u_coord = dot(v_world_pos.xz, wall_tan);
                float fw_u_w = max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), 0.0005);
                float fw_y_w = max(fw_p.y, 0.0005);
                float mat_fade = 1.0 - smoothstep(45.0, 165.0, dist);
                float is_glass_tower = step(0.55, metallic);
                float is_brick_wall = (1.0 - is_glass_tower) * step(base_col.g * 1.20, base_col.r);
                float is_stone_wall = (1.0 - is_glass_tower) * (1.0 - is_brick_wall) * step(base_col.b * 1.04, base_col.r);
                vec3 arch_wall_col = base_col;
                float arch_wall_rough = roughness;
                if (is_brick_wall > 0.5 && mat_fade > 0.01) {
                    float b_row = floor(world_y * 6.2);
                    float b_u = u_coord * 2.1 + 0.5 * fract(b_row * 0.5);
                    float b_v = world_y * 6.2;
                    float m_u = euv_box_pulse(b_u, 0.0, 0.085, fw_u_w * 2.1);
                    float m_v = euv_box_pulse(b_v, 0.0, 0.14, fw_y_w * 6.2);
                    float mortar = clamp(m_u + m_v - m_u * m_v, 0.0, 1.0) * mat_fade;
                    float b_h = euv_hash(vec2(floor(b_u), b_row));
                    float b_coh = 1.0 - smoothstep(0.14, 0.36, max(fw_u_w * 2.1, fw_y_w * 6.2));
                    vec3 brick_t = base_col * (0.84 + 0.32 * mix(0.5, b_h, b_coh));
                    arch_wall_col = mix(brick_t, vec3(0.46, 0.43, 0.39), mortar * 0.72);
                    arch_wall_rough = mix(0.76, 0.90, mortar);
                } else if (is_stone_wall > 0.5 && mat_fade > 0.01) {
                    float s_row = floor(world_y * 1.35);
                    float s_u = u_coord * 0.72 + 0.5 * fract(s_row * 0.5);
                    float s_v = world_y * 1.35;
                    float j_u = euv_box_pulse(s_u, 0.0, 0.045, fw_u_w * 0.72);
                    float j_v = euv_box_pulse(s_v, 0.0, 0.060, fw_y_w * 1.35);
                    float joint = clamp(j_u + j_v - j_u * j_v, 0.0, 1.0) * mat_fade;
                    float s_h = euv_hash(vec2(floor(s_u), s_row));
                    float s_coh = 1.0 - smoothstep(0.12, 0.34, max(fw_u_w * 0.72, fw_y_w * 1.35));
                    float vein = euv_noise(vec2(u_coord * 1.4, world_y * 2.8)) - 0.5;
                    float cornice = euv_box_pulse(world_y * 0.33, 0.0, 0.09, fw_y_w * 0.33) * mat_fade;
                    arch_wall_col = base_col * (0.88 + 0.22 * mix(0.5, s_h, s_coh) + vein * 0.10 * mat_fade) * mix(1.0, 0.68, joint);
                    arch_wall_col = mix(arch_wall_col, arch_wall_col * 1.18, cornice * 0.65);
                    arch_wall_rough = mix(0.64, 0.84, joint);
                } else if (is_glass_tower < 0.5 && mat_fade > 0.01) {
                    float flute = euv_box_pulse(u_coord * 2.4, 0.0, 0.32, fw_u_w * 2.4) * mat_fade;
                    float panel_v = euv_box_pulse(world_y * 0.33, 0.0, 0.05, fw_y_w * 0.33) * mat_fade;
                    float conc_n = (euv_noise(vec2(u_coord * 2.2, world_y * 2.2)) - 0.5) * 0.12 * mat_fade;
                    arch_wall_col = base_col * (0.88 + 0.18 * flute + conc_n) * mix(1.0, 0.70, panel_v);
                    arch_wall_rough = mix(0.70, 0.86, panel_v);
                }
                if (world_y < 3.45) {
                    float su_s = u_coord * 0.26;
                    float fw_su_s = max(fw_u_w * 0.26, 0.0005);
                    float fy_s = clamp(world_y / 3.45, 0.0, 1.0);
                    float fw_fy_s = max(fw_y_w / 3.45, 0.0005);
                    float pane_w = euv_box_pulse(su_s, 0.11, 0.89, fw_su_s) * euv_box_band(fy_s, 0.18, 0.89, fw_fy_s) * dist_fade;
                    float sh = euv_hash(vec2(floor(su_s), 7.0));
                    vec3 shop_glow = (sh < 0.40) ? vec3(1.18, 0.78, 0.36) : ((sh < 0.62) ? vec3(0.28, 0.88, 1.18) : ((sh < 0.80) ? vec3(1.12, 0.32, 0.68) : vec3(0.0)));
                    float shop_coh = 1.0 - smoothstep(0.08, 0.22, max(fw_su_s, fw_fy_s));
                    vec3 shop_eff = mix(vec3(0.74, 0.56, 0.52), shop_glow, shop_coh);
                    base_col = mix(arch_wall_col * 0.72, base_col * 0.40, pane_w);
                    emissive += shop_eff * (pane_w * mix(0.82, 0.55 + 0.55 * (1.0 - fy_s), shop_coh) * 0.96);
                    roughness = mix(arch_wall_rough, mix(0.24, 0.12, shop_coh), pane_w);
                    env_boost = mix(0.92, 1.50, pane_w);
                } else {
                    float su = u_coord * 0.48;
                    float sy = world_y * 0.33;
                    float fw_su = max(fw_u_w * 0.48, 0.0005);
                    float fw_sy = max(fw_y_w * 0.33, 0.0005);
                    float fy_win = fract(sy);
                    float win_lo_u = mix(0.22, 0.11, is_glass_tower);
                    float win_hi_u = mix(0.78, 0.89, is_glass_tower);
                    float win_lo_v = mix(0.24, 0.15, is_glass_tower);
                    float win_hi_v = mix(0.82, 0.87, is_glass_tower);
                    float pane_u = euv_box_pulse(su, win_lo_u, win_hi_u, fw_su);
                    float pane_v = euv_box_pulse(sy, win_lo_v, win_hi_v, fw_sy);
                    float pane_w = clamp(pane_u * pane_v * dist_fade, 0.0, 1.0);
                    float mullion_u = euv_box_pulse(su, 0.48, 0.52, fw_su) * is_glass_tower * mat_fade;
                    pane_w *= (1.0 - mullion_u * 0.75);
                    float spandrel = mix(0.70, 0.88, euv_box_pulse(sy, 0.14, 0.88, fw_sy));
                    vec3 wall_base = mix(arch_wall_col, base_col * spandrel, is_glass_tower);
                    float ch = euv_hash(vec2(floor(su), floor(sy)));
                    float room_lvl = 0.68 + fract(ch * 17.3) * 0.45;
                    float blind_grad = clamp(0.48 + 0.66 * (1.0 - fy_win), 0.38, 1.14);
                    float cell_detail = 1.0 - smoothstep(0.10, 0.28, max(fw_su, fw_sy));
                    float eff_blind = mix(0.81, blind_grad, cell_detail);
                    vec3 cell_em = vec3(0.0);
                    float cell_glass_mul = clamp(0.36 + 0.22 * fy_win, 0.32, 0.62);
                    if (ch < 0.22) {
                        cell_glass_mul = 0.86;
                        cell_em = vec3(1.24, 0.86, 0.42) * (room_lvl * eff_blind);
                    } else if (ch < 0.33) {
                        cell_glass_mul = 0.84;
                        cell_em = vec3(0.28, 0.86, 1.24) * (room_lvl * eff_blind);
                    } else if (ch < 0.42) {
                        cell_glass_mul = 0.88;
                        cell_em = vec3(0.96, 0.94, 0.88) * (room_lvl * eff_blind * 0.82);
                    } else if (ch < 0.50) {
                        cell_glass_mul = 0.84;
                        cell_em = vec3(1.06, 0.34, 0.72) * (room_lvl * eff_blind * 0.86);
                    }
                    vec3 mean_em = vec3(0.35, 0.28, 0.25);
                    base_col = mix(wall_base, base_col * mix(0.65, cell_glass_mul, cell_detail), pane_w);
                    emissive += mix(mean_em, cell_em, cell_detail) * pane_w;
                    roughness = mix(arch_wall_rough, mix(0.26, 0.10, cell_detail), pane_w);
                    env_boost = mix(mix(0.72, 1.05, is_glass_tower), 1.60, pane_w);
                }
            }
        }
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (v_detail_mode > 2.5 && v_detail_mode < 3.5 && norm.y > 0.80) {
        vec2 wp = v_world_pos.xz;
        float w_time = u_sky_horizon_tod.w;
        float warp_a = euv_noise(vec2(wp.x * 0.075 - w_time * 0.14, wp.y * 0.065 + w_time * 0.09)) * 2.4;
        float warp_b = euv_noise(vec2(wp.x * 0.19 + 4.2, wp.y * 0.17 - w_time * 0.22)) * 1.4;
        float aa1 = 1.0 / (1.0 + fw_xz * 0.42);
        float aa2 = 1.0 / (1.0 + fw_xz * 0.68);
        float aa3 = 1.0 / (1.0 + fw_xz * 1.25);
        float p1 = wp.x * 0.23 + wp.y * 0.11 + warp_a - w_time * 1.35;
        float p2 = -wp.x * 0.17 + wp.y * 0.31 + warp_b - w_time * 1.78;
        float p3 = wp.x * 0.57 - wp.y * 0.49 + warp_b * 0.7 - w_time * 2.45;
        float gx = cos(p1) * 0.23 * 0.12 * aa1 - cos(p2) * 0.17 * 0.095 * aa2 + cos(p3) * 0.57 * 0.048 * aa3;
        float gz = cos(p1) * 0.11 * 0.12 * aa1 + cos(p2) * 0.31 * 0.095 * aa2 - cos(p3) * 0.49 * 0.048 * aa3;
        float dist_damp = 1.0 - smoothstep(65.0, 260.0, dist) * 0.65;
        water_norm = normalize(vec3(-gx * dist_damp, 1.0, -gz * dist_damp));
        norm = water_norm;
        water_crest = clamp((sin(p1) * 0.45 + sin(p2) * 0.35 + sin(p3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
        float cloud_var = 0.84 + 0.24 * euv_noise(vec2(wp.x * 0.018 - w_time * 0.025, wp.y * 0.018 + w_time * 0.015));
        water_sub_col = vec3(0.005, 0.044, 0.118) * cloud_var;
        water_surface = 1.0;
        water_is_ocean = 1.0;
        water_rough = 0.042;
        contact_ao = 1.0;
    } else if (v_detail_mode > 3.5 && v_detail_mode < 4.5 && v_submat_mode < 0.5) {
        vec2 horiz_n = norm.xz;
        float horiz_len = max(length(horiz_n), 1.0e-4);
        vec2 wall_tan = vec2(-horiz_n.y, horiz_n.x) / horiz_len;
        float u_coord = (abs(norm.y) < 0.65) ? dot(v_world_pos.xz, wall_tan) : v_world_pos.x;
        float v_coord = (abs(norm.y) < 0.65) ? v_world_pos.y : v_world_pos.z;
        float fw_u_m = max((abs(norm.y) < 0.65) ? (abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan))) : fw_p.x, 0.001);
        float fw_v_m = max((abs(norm.y) < 0.65) ? fw_p.y : fw_p.z, 0.001);
        float m_fade = 1.0 - smoothstep(45.0, 175.0, dist);
        float row = floor(v_coord * 6.0);
        float bu = u_coord * 2.2 + 0.5 * fract(row * 0.5);
        float bv = v_coord * 6.0;
        float mu = euv_box_pulse(bu, 0.0, 0.09, fw_u_m * 2.2);
        float mv = euv_box_pulse(bv, 0.0, 0.15, fw_v_m * 6.0);
        float mortar = clamp(mu + mv - mu * mv, 0.0, 1.0) * m_fade;
        float bh = euv_hash(vec2(floor(bu), row));
        float bcoh = 1.0 - smoothstep(0.14, 0.38, max(fw_u_m * 2.2, fw_v_m * 6.0));
        float gr = (euv_noise(vec2(u_coord * 8.0, v_coord * 8.0)) - 0.5) * 0.14 * m_fade;
        base_col = mix(base_col * (0.82 + 0.34 * mix(0.5, bh, bcoh) + gr), vec3(0.48, 0.45, 0.40), mortar * 0.75);
        metallic = 0.0;
        roughness = mix(0.78, 0.92, mortar);
        env_boost = 0.55;
        if (abs(norm.y) < 0.35 && v_world_pos.y > 2.4 && m_fade > 0.02) {
            float wu = euv_box_pulse(u_coord * 0.38, 0.24, 0.76, fw_u_m * 0.38);
            float wv = euv_box_pulse(v_world_pos.y * 0.31, 0.24, 0.80, fw_v_m * 0.31);
            float win_w = wu * wv * m_fade;
            float wh = euv_hash(vec2(floor(u_coord * 0.38), floor(v_world_pos.y * 0.31)));
            vec3 apt_em = (wh < 0.38) ? vec3(1.12, 0.78, 0.38) : ((wh < 0.52) ? vec3(0.82, 0.86, 0.92) : vec3(0.0));
            base_col = mix(base_col, vec3(0.08, 0.12, 0.18), win_w);
            emissive += apt_em * (win_w * 0.65);
            roughness = mix(roughness, 0.16, win_w);
            env_boost = mix(env_boost, 1.35, win_w);
        }
    } else if (v_detail_mode > 4.5 && v_detail_mode < 5.5 && v_submat_mode < 0.5) {
        vec2 horiz_n = norm.xz;
        float horiz_len = max(length(horiz_n), 1.0e-4);
        vec2 wall_tan = vec2(-horiz_n.y, horiz_n.x) / horiz_len;
        float u_coord = (abs(norm.y) < 0.65) ? dot(v_world_pos.xz, wall_tan) : v_world_pos.x;
        float v_coord = (abs(norm.y) < 0.65) ? v_world_pos.y : v_world_pos.z;
        float fw_u_s = max((abs(norm.y) < 0.65) ? (abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan))) : fw_p.x, 0.001);
        float fw_v_s = max((abs(norm.y) < 0.65) ? fw_p.y : fw_p.z, 0.001);
        float s_fade = 1.0 - smoothstep(50.0, 190.0, dist);
        float row = floor(v_coord * 1.65);
        float su = u_coord * 0.95 + 0.5 * fract(row * 0.5);
        float sv = v_coord * 1.65;
        float ju = euv_box_pulse(su, 0.0, 0.06, fw_u_s * 0.95);
        float jv = euv_box_pulse(sv, 0.0, 0.08, fw_v_s * 1.65);
        float joint = clamp(ju + jv - ju * jv, 0.0, 1.0) * s_fade;
        float sh = euv_hash(vec2(floor(su), row));
        float scoh = 1.0 - smoothstep(0.12, 0.34, max(fw_u_s * 0.95, fw_v_s * 1.65));
        float sn = euv_noise(vec2(u_coord * 3.6, v_coord * 3.6));
        float moss = smoothstep(1.35, 0.10, v_world_pos.y) * smoothstep(0.38, 0.72, sn) * s_fade;
        base_col = base_col * (0.86 + 0.26 * mix(0.5, sh, scoh) + (sn - 0.5) * 0.14 * s_fade) * mix(1.0, 0.64, joint);
        base_col = mix(base_col, vec3(0.11, 0.21, 0.08), moss * 0.45);
        metallic = 0.02;
        roughness = mix(0.76, 0.92, max(joint, moss));
        env_boost = 0.62;
    } else if (v_detail_mode > 5.5 && v_detail_mode < 6.5) {
        float leaf_n1 = euv_noise(vec2(v_world_pos.x * 2.2 + v_world_pos.y * 1.7, v_world_pos.z * 2.2 - v_world_pos.y * 1.3));
        float leaf_n2 = euv_noise(vec2(v_world_pos.x * 6.8 - 2.1, v_world_pos.z * 6.8 + v_world_pos.y * 4.5));
        float crown_lift = smoothstep(0.0, 6.5, v_world_pos.y) * 0.16;
        float var_l = 0.78 + 0.34 * (leaf_n1 * 0.62 + leaf_n2 * 0.38) + crown_lift;
        base_col = base_col * var_l;
        metallic = 0.0;
        roughness = 0.84;
        env_boost = 0.42;
        float back_dot = max(dot(view_dir, normalize(-sun_dir + norm * 0.35)), 0.0);
        float sss_fol = back_dot * back_dot * back_dot * (0.35 + 0.65 * max(sun_dir.y, 0.0));
        emissive += base_col * u_sun_color_ambient.rgb * (sss_fol * 0.36);
        contact_ao = mix(0.66, 1.0, smoothstep(-0.35, 0.75, norm.y));
    } else if (v_detail_mode > 6.5 && v_detail_mode < 7.5) {
        float w_time = u_sky_horizon_tod.w;
        vec3 cp = v_world_pos * 0.085 + vec3(-w_time * 0.018, 0.0, w_time * 0.010);
        float p1 = euv_noise(cp.xz + vec2(cp.y * 0.9, -cp.y * 0.7));
        float p2 = euv_noise(cp.xz * 2.35 + vec2(4.2 - cp.y * 1.4, -3.1 + cp.y * 1.1));
        float p3 = euv_noise(cp.xz * 5.10 + vec2(-2.6, 5.8 + cp.y * 2.2));
        float puff = p1 * 0.52 + p2 * 0.32 + p3 * 0.16;
        float view_edge = abs(dot(norm, view_dir));
        float edge_soft = smoothstep(0.06, 0.68, view_edge);
        float wisp_alpha = clamp(edge_soft * smoothstep(0.18, 0.76, puff * 0.65 + edge_soft * 0.58), 0.0, 0.88);
        if (wisp_alpha < 0.01) {
            discard;
        }
        float top_lit = clamp(norm.y * 0.52 + 0.52 + (puff - 0.48) * 0.38, 0.0, 1.0);
        float sun_fwd = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float silver = sun_fwd * sun_fwd * sun_fwd * sun_fwd;
        float sun_luma = clamp(dot(u_sun_color_ambient.rgb, vec3(0.30, 0.55, 0.15)), 0.16, 1.45);
        vec3 under_c = mix(u_sky_zenith_aspect.rgb * 0.52 + u_sky_horizon_tod.rgb * 0.46, vec3(0.44, 0.52, 0.66) * sun_luma, 0.48);
        vec3 crown_c = vec3(1.12, 1.10, 1.08) * sun_luma + u_sun_color_ambient.rgb * (0.22 + 0.42 * silver * (1.0 - edge_soft * 0.45));
        base_col = mix(under_c, crown_c, top_lit);
        emissive = base_col * 0.56;
        metallic = 0.0;
        roughness = 0.98;
        env_boost = 0.16;
        contact_ao = mix(0.82, 1.0, top_lit);
        out_alpha = wisp_alpha;
    } else if (v_detail_mode > 7.5 && v_detail_mode < 8.5 && norm.y > 0.75) {
        vec2 wp = v_world_pos.xz;
        float w_time = u_sky_horizon_tod.w;
        float r_cx = -92.0 + 9.0 * sin(wp.y * 0.022) + 3.5 * cos(wp.y * 0.048);
        float d_ns = (abs(wp.y) < 274.0) ? abs(wp.x - r_cx) : 999.0;
        float r_est_off = 4.5 * sin(wp.x * 0.032);
        float est_flare = smoothstep(130.0, 160.0, wp.x) * 7.2;
        float d_en = (wp.x >= r_cx - 6.0 && wp.x <= 162.0) ? max(abs(wp.y - (-266.0 + r_est_off)) - est_flare, 0.0) : 999.0;
        float d_es = (wp.x >= r_cx - 6.0 && wp.x <= 162.0) ? max(abs(wp.y - (266.0 + r_est_off)) - est_flare, 0.0) : 999.0;
        float d_riv_w = min(d_ns, min(d_en, d_es));
        float bed_y = -2.20 * (1.0 - smoothstep(3.2, 10.6, d_riv_w));
        float riv_depth = max(v_world_pos.y - bed_y, 0.0);
        if (riv_depth < 0.015) {
            discard;
        }
        float ocean_mix = smoothstep(126.0, 152.0, wp.x);
        float mouth_fade = 1.0 - smoothstep(145.5, 159.0, wp.x);
        if (mouth_fade < 0.01) {
            discard;
        }
        float rw_a = euv_noise(vec2(wp.x * 0.35 + w_time * 0.22, wp.y * 0.28 - w_time * 0.95)) * 2.2;
        float rw_b = euv_noise(vec2(wp.x * 0.92 - w_time * 0.38, wp.y * 0.85 - w_time * 1.18)) * 1.3;
        float rp1 = wp.x * 0.48 + wp.y * 0.34 + rw_a - w_time * 1.95;
        float rp2 = -wp.x * 0.75 + wp.y * 0.86 + rw_b - w_time * 2.65;
        float rp3 = wp.x * 1.65 - wp.y * 1.40 - w_time * 3.10;
        float aa_r = 1.0 / (1.0 + fw_xz * 0.60);
        float gx = (cos(rp1) * 0.48 * 0.085 - cos(rp2) * 0.75 * 0.048 + cos(rp3) * 1.65 * 0.016) * aa_r;
        float gz = (cos(rp1) * 0.34 * 0.085 + cos(rp2) * 0.86 * 0.048 - cos(rp3) * 1.40 * 0.016) * aa_r;
        vec3 riv_norm = normalize(vec3(-gx, 1.0, -gz));
        float riv_crest = clamp((sin(rp1) * 0.50 + sin(rp2) * 0.35 + sin(rp3) * 0.15) * 0.5 + 0.5, 0.0, 1.0);
        float depth_t = 1.0 - exp(-riv_depth * 0.92);
        float caust = pow(abs(sin(wp.x * 1.25 + wp.y * 0.95 + rw_a - w_time * 2.0)), 2.0) * (1.0 - depth_t * 0.65);
        vec3 shallow_c = vec3(0.065, 0.310, 0.275);
        vec3 deep_c = vec3(0.010, 0.095, 0.135);
        vec3 riv_sub = mix(shallow_c, deep_c, depth_t) + vec3(0.042, 0.145, 0.130) * caust;
        if (ocean_mix > 0.001) {
            float ow_a = euv_noise(vec2(wp.x * 0.075 - w_time * 0.14, wp.y * 0.065 + w_time * 0.09)) * 2.4;
            float ow_b = euv_noise(vec2(wp.x * 0.19 + 4.2, wp.y * 0.17 - w_time * 0.22)) * 1.4;
            float op1 = wp.x * 0.23 + wp.y * 0.11 + ow_a - w_time * 1.35;
            float op2 = -wp.x * 0.17 + wp.y * 0.31 + ow_b - w_time * 1.78;
            float op3 = wp.x * 0.57 - wp.y * 0.49 + ow_b * 0.7 - w_time * 2.45;
            float ogx = cos(op1) * 0.23 * 0.12 - cos(op2) * 0.17 * 0.095 + cos(op3) * 0.57 * 0.048;
            float ogz = cos(op1) * 0.11 * 0.12 + cos(op2) * 0.31 * 0.095 - cos(op3) * 0.49 * 0.048;
            vec3 oc_norm = normalize(vec3(-ogx, 1.0, -ogz));
            float oc_crest = clamp((sin(op1) * 0.45 + sin(op2) * 0.35 + sin(op3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
            float shore_d_est = max(wp.x - 144.0, 0.0);
            float shallow_est = exp(-shore_d_est * 0.055);
            float cloud_est = 0.84 + 0.24 * euv_noise(vec2(wp.x * 0.018 - w_time * 0.025, wp.y * 0.018 + w_time * 0.015));
            vec3 oc_sub = mix(vec3(0.005, 0.044, 0.118), vec3(0.018, 0.165, 0.205), shallow_est) * cloud_est;
            water_norm = normalize(mix(riv_norm, oc_norm, ocean_mix));
            water_crest = mix(riv_crest, oc_crest, ocean_mix);
            water_sub_col = mix(riv_sub, oc_sub, ocean_mix);
        } else {
            water_norm = riv_norm;
            water_crest = riv_crest;
            water_sub_col = riv_sub;
        }
        norm = water_norm;
        float shore_foam = smoothstep(0.32, 0.03, riv_depth) * (0.45 + 0.55 * euv_noise(vec2(wp.x * 1.6, wp.y * 1.6 - w_time * 1.05))) * (1.0 - ocean_mix * 0.85);
        water_foam = clamp(shore_foam * 0.68, 0.0, 0.76);
        water_surface = 1.0;
        water_is_ocean = mix(0.85, 1.0, ocean_mix);
        water_rough = mix(0.032, 0.042, ocean_mix);
        contact_ao = 1.0;
        float ndv_r = max(dot(water_norm, view_dir), 0.002);
        float om_r = 1.0 - ndv_r;
        float fres_r = 0.02 + 0.98 * (om_r * om_r * om_r * om_r * om_r);
        out_alpha = clamp(max(depth_t * 0.88 + 0.14, fres_r * 0.92 + water_foam * 0.90), 0.16, 0.95) * mouth_fade;
    } else if (v_detail_mode < 0.5 && v_submat_mode < 1.5) {
        contact_ao = mix(0.62, 1.0, smoothstep(0.05, 0.72, v_world_pos.y));
        if (metallic > 0.20 || roughness < 0.38) {
            clearcoat = 0.88;
            env_boost = 1.65;
        }
    }
    vec3 dndx = dFdx(norm);
    vec3 dndy = dFdy(norm);
    float norm_var = clamp(dot(dndx, dndx) + dot(dndy, dndy), 0.0, 0.50);
    vec3 dwnx = dFdx(water_norm);
    vec3 dwny = dFdy(water_norm);
    float wn_var = clamp(dot(dwnx, dwnx) + dot(dwny, dwny), 0.0, 0.35);
    float rough_aa = sqrt(clamp(roughness * roughness + min(norm_var * 0.50, 0.18), 0.0025, 1.0));
    vec3 half_vec = normalize(view_dir + sun_dir);
    float ndl = max(dot(norm, sun_dir), 0.0);
    float ndv = max(dot(norm, view_dir), 0.002);
    float ndh = max(dot(norm, half_vec), 0.0);
    float hdv = max(dot(half_vec, view_dir), 0.0);
    float r2 = rough_aa * rough_aa;
    float a2 = max(r2 * r2, 0.0004);
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = min(a2 / max(3.14159265 * d_den * d_den, 0.0001), 48.0);
    vec3 f0 = mix(vec3(0.04), base_col, metallic);
    float om_hdv = 1.0 - hdv;
    float om_hdv2 = om_hdv * om_hdv;
    float f_pow5 = om_hdv2 * om_hdv2 * om_hdv;
    vec3 fresnel = f0 + (vec3(1.0) - f0) * f_pow5;
    float k_g = (rough_aa + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    vec3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    if (clearcoat > 0.01) {
        float cc_a2 = clamp(0.0045 + norm_var * 0.45, 0.0045, 0.25);
        float cc_den = ndh * ndh * (cc_a2 - 1.0) + 1.0;
        float cc_ndf = min(cc_a2 / max(3.14159265 * cc_den * cc_den, 0.0001), 24.0);
        float cc_f = 0.04 + 0.96 * f_pow5;
        spec += vec3(cc_ndf * cc_f * clearcoat * 0.28);
    }
    vec3 kd = (vec3(1.0) - fresnel) * (1.0 - metallic);
    float contact_shadow = mix(0.68, 1.0, contact_ao);
    vec3 direct = (kd * base_col / 3.14159265 + spec) * u_sun_color_ambient.rgb * (ndl * 1.48 * contact_shadow);
    float sky_w = norm.y * 0.5 + 0.5;
    vec3 upper_gi = u_sky_zenith_aspect.rgb * 0.92 + u_sky_horizon_tod.rgb * 0.38;
    vec3 ground_bounce = u_sky_horizon_tod.rgb * 0.36 + vec3(0.05, 0.045, 0.065);
    vec3 hemi = mix(ground_bounce, upper_gi, sky_w);
    vec3 refl_dir = reflect(-view_dir, norm);
    vec3 env_refl = (env_boost > 1.10 || clearcoat > 0.10)
        ? euv_trace_city_reflection(
            v_world_pos,
            refl_dir,
            sun_dir,
            u_sky_horizon_tod.rgb,
            u_sky_zenith_aspect.rgb,
            u_sun_color_ambient.rgb,
            rough_aa
        )
        : mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, clamp(refl_dir.y * 0.5 + 0.5, 0.0, 1.0));
    float om_ndv = 1.0 - ndv;
    float om_ndv2 = om_ndv * om_ndv;
    float ndv_pow5 = om_ndv2 * om_ndv2 * om_ndv;
    vec3 f_env = f0 + (max(vec3(1.0 - rough_aa), f0) - f0) * ndv_pow5;
    vec3 cc_env = env_refl * (0.04 + 0.96 * ndv_pow5) * (clearcoat * 0.72);
    vec3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi + (env_refl * f_env * env_boost + cc_env)) * (0.46 + u_sun_color_ambient.w) * contact_ao;
    vec3 hdr = direct + ambient + local_lamp_light + emissive;
    if (water_surface > 0.001) {
        float w_rough_aa = sqrt(clamp(water_rough * water_rough + min(wn_var * 0.65, 0.14) + clamp(dist * 0.00035, 0.0, 0.045), 0.0009, 0.55));
        float w_ndv = max(dot(water_norm, view_dir), 0.002);
        float w_ndl = max(dot(water_norm, sun_dir), 0.0);
        float w_ndh = max(dot(water_norm, half_vec), 0.0);
        float w_om = 1.0 - w_ndv;
        float w_om2 = w_om * w_om;
        float f_water_v = 0.02 + 0.98 * (w_om2 * w_om2 * w_om);
        float f_water_h = 0.02 + 0.98 * f_pow5;
        float w_r2 = w_rough_aa * w_rough_aa;
        float w_a2 = max(w_r2 * w_r2, 0.00018);
        float w_den = w_ndh * w_ndh * (w_a2 - 1.0) + 1.0;
        float w_ndf = min(w_a2 / max(3.14159265 * w_den * w_den, 0.0001), 42.0);
        float w_kg = (w_rough_aa + 1.0);
        w_kg = (w_kg * w_kg) * 0.125;
        float w_gv = w_ndv / (w_ndv * (1.0 - w_kg) + w_kg);
        float w_gl = w_ndl / (w_ndl * (1.0 - w_kg) + w_kg);
        vec3 w_sun_spec = u_sun_color_ambient.rgb * ((w_ndf * w_gv * w_gl * f_water_h) / max(4.0 * w_ndv * w_ndl, 0.001) * w_ndl * 1.48 * contact_shadow);
        vec3 w_refl_dir = reflect(-view_dir, water_norm);
        vec3 w_env_refl = (water_is_ocean > 0.5)
            ? mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, smoothstep(0.0, 0.72, clamp(w_refl_dir.y, 0.0, 1.0)))
                + u_sun_color_ambient.rgb * (pow(max(dot(w_refl_dir, sun_dir), 1.0e-5), mix(96.0, 12.0, w_rough_aa)) * (1.45 - w_rough_aa * 0.9))
            : euv_trace_city_reflection(
                v_world_pos,
                w_refl_dir,
                sun_dir,
                u_sky_horizon_tod.rgb,
                u_sky_zenith_aspect.rgb,
                u_sun_color_ambient.rgb,
                w_rough_aa
            );
        vec3 sub_direct = (water_sub_col / 3.14159265) * u_sun_color_ambient.rgb * (max(sun_dir.y, 0.0) * 1.48 * contact_shadow);
        vec3 sub_amb = water_sub_col * upper_gi * contact_ao * (0.46 + u_sun_color_ambient.w);
        vec3 ocean_sss = vec3(0.0);
        if (water_is_ocean > 0.001) {
            float sss_dot = max(dot(view_dir, normalize(-sun_dir + water_norm * 0.45)), 0.0);
            float sss_pow = sss_dot * sss_dot * sss_dot;
            ocean_sss = vec3(0.04, 0.36, 0.34) * (sss_pow * smoothstep(0.20, 0.85, water_crest) * (0.55 + 0.45 * max(sun_dir.y, 0.0)) * water_is_ocean);
        }
        vec3 sub_lit = sub_direct + sub_amb + water_lamp_diff + ocean_sss;
        vec3 water_col = (1.0 - f_water_v) * sub_lit + f_water_v * w_env_refl * mix(0.76, 0.96, contact_ao) + w_sun_spec + water_lamp_spec;
        if (water_foam > 0.001) {
            vec3 foam_lit = vec3(0.84, 0.90, 0.94) * (u_sun_color_ambient.rgb * (max(sun_dir.y, 0.0) * 0.55) + upper_gi * 0.65);
            water_col = mix(water_col, foam_lit, water_foam);
        }
        hdr = mix(hdr, water_col + emissive, water_surface);
    }
    float fog_t = 1.0 - exp(-dist * u_sun_dir_fog.w);
    float sun_scatter = max(dot(-view_dir, sun_dir), 0.0);
    float ss2 = sun_scatter * sun_scatter;
    vec3 fog_col = mix(u_sky_horizon_tod.rgb, u_sun_color_ambient.rgb * 0.85, ss2 * ss2 * 0.38);
    hdr = mix(hdr, fog_col, clamp(fog_t, 0.0, 0.86));
    out_color = vec4(euv_aces(hdr * u_camera_pos.w), out_alpha);
}
"#;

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

/// Inline CSS rule mapping `env(safe-area-inset-*)` onto real box `padding-*` lengths so every browser resolves exact pixel values.
pub(crate) const WEB_SAFE_PROBE_STYLE: &str = "position:fixed;top:0;left:0;width:0;height:0;visibility:hidden;pointer-events:none;padding:env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) env(safe-area-inset-bottom,0px) env(safe-area-inset-left,0px);";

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

/// Empty JS no-op function body used as a `Promise.catch` handler.
pub(crate) const WEB_JS_NOOP_BODY: &str = "";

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
