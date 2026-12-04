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

/// Fullscreen triangle vertex shader outputting top-down `v_uv` (`0.0` at top, `1.0` at bottom) for WebGL2 GPU ocean and 3D sky passes.
pub(crate) const WEB_GL2_SCENE_FULLSCREEN_VERT: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
out highp vec2 v_uv;\n\
void main() {\n\
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(p, 0.0, 1.0);\n\
    v_uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);\n\
}\n";

/// Hardware WebGL2 photorealistic 8-wave isotropic Nyquist-AA Gerstner ocean, C2 quintic storm sky, Toksvig dual-lobe GGX sun glitter, PBF wake, and hull foam fragment shader.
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
    vec4( 0.2419,  0.9703,  0.56, 0.205),
    vec4(-0.5592,  0.8290,  0.94, 0.145),
    vec4( 0.7986,  0.6018,  1.58, 0.092),
    vec4(-0.9455,  0.3256,  2.63, 0.056),
    vec4( 0.5299,  0.8480,  4.38, 0.034),
    vec4(-0.7880, -0.6157,  7.21, 0.021),
    vec4( 0.7314, -0.6820, 11.85, 0.013),
    vec4(-0.3746,  0.9272, 19.30, 0.0078)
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
    float a = euv_hash_i2(i);
    float b = euv_hash_i2(i + ivec2(1, 0));
    float c = euv_hash_i2(i + ivec2(0, 1));
    float d = euv_hash_i2(i + ivec2(1, 1));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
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
    float disk = smoothstep(0.99905, 0.99968, sdot);
    float corona = exp(-(1.0 - sdot) * 460.0);
    float sky_t = smoothstep(0.0, 0.56, ry);
    vec3 horiz = vec3(0.14, 0.13, 0.17) + vec3(0.76, 0.40, 0.17) * sp16 + vec3(1.18, 0.82, 0.44) * sp64;
    vec3 zenith = vec3(0.010, 0.022, 0.048);
    vec3 base_sky = mix(horiz, zenith, sky_t);
    float horiz_clear = smoothstep(0.002, 0.035, ry);
    if (horiz_clear > 0.001) {
        float strat_y = pow(ry, 0.62) * 3.95;
        vec2 base_c = vec2(ray.x * (1.68 + 0.42 * (1.0 - min(ry, 1.0))) + sim_time * 0.015, strat_y * 2.28 + sim_time * 0.007);
        float warp_a = euv_noise(base_c * vec2(0.62, 0.72) + vec2(3.1, -1.4));
        float warp_b = high_detail ? euv_noise(base_c * vec2(1.60, 1.85) + vec2(-2.3, 5.7)) : 0.5;
        vec2 c_uv = base_c + vec2((warp_a - 0.5) * 1.10 + (warp_b - 0.5) * 0.36, (warp_a - 0.5) * 0.62 - (warp_b - 0.5) * 0.20);
        float cloud_raw = euv_cloud_fbm(c_uv, high_detail ? 4 : 2);
        float billow = 0.0;
        float wisp_ridge = 0.0;
        if (high_detail) {
            float g1 = euv_noise(c_uv * vec2(3.10, 4.40) + vec2(8.4, -3.9));
            float r_raw = 1.0 - abs(euv_noise(c_uv * vec2(5.2, 8.4) + vec2(1.9, -2.6)) * 2.0 - 1.0);
            billow = g1 * 0.14;
            wisp_ridge = r_raw * r_raw * 0.09;
        }
        float cloud_field = clamp(cloud_raw * 0.78 + billow + wisp_ridge, 0.0, 1.0);
        float overhead = smoothstep(0.04, 0.26, ry);
        float clearing = sun_az_glow * exp(-ry * 7.0) * 0.56;
        float cloud_cov = smoothstep(0.25, 0.68, cloud_field + overhead * 0.34 - clearing);
        float cloud_dark = (0.52 + 0.40 * overhead) * cloud_cov;
        float rim_sample = high_detail ? euv_cloud_fbm(c_uv + vec2(sun_dir.x * 0.32, 0.18), 2) : (cloud_field * 0.90);
        float edge_lacy = 1.0 - abs(cloud_cov * 2.0 - 1.0);
        float sun_lit_edge = (clamp((cloud_field - rim_sample) * 3.0 + 0.12, 0.0, 1.0) + edge_lacy * edge_lacy * 0.36) * (0.16 + 0.84 * sun_az_glow) * (1.0 - overhead * 0.58);
        float wisp_tex = high_detail ? ((cloud_field - 0.5) * 0.042 + wisp_ridge * 0.12) : 0.0;
        vec3 cloud_col = high_detail
            ? max(vec3(0.006, 0.010, 0.018), vec3(0.012, 0.018, 0.028) + vec3(0.046, 0.056, 0.076) * (1.0 - cloud_dark) + vec3(0.82, 0.94, 1.08) * wisp_tex + vec3(0.84 + 0.54 * sp4, 0.58 + 0.36 * sp4, 0.30 + 0.16 * sp4) * sun_lit_edge)
            : (vec3(0.004, 0.018, 0.036) + vec3(0.016, 0.056, 0.094) * (1.0 - cloud_dark) + vec3(0.42 + 0.26 * sp4, 0.34 + 0.20 * sp4, 0.24 + 0.14 * sp4) * sun_lit_edge);
        float cloud_alpha = clamp(cloud_cov * (0.72 + 0.24 * overhead) * horiz_clear, 0.0, 0.96);
        base_sky = mix(base_sky, cloud_col, cloud_alpha);
    }
    if (high_detail) {
        base_sky += vec3(4.2, 3.35, 2.30) * disk + vec3(1.15, 0.78, 0.42) * (corona * 0.95);
    }
    return base_sky;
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
    } else {
        float neg_ry_true = max(-ray.y, 1.0e-4);
        float dist_true = 1.42 / neg_ry_true;
        float dist = min(dist_true, 600.0);
        float px_span_z = dist_true * (d_ry / neg_ry_true);
        float px_span_x = dist_true * d_rx;
        float px_span = max(px_span_z, px_span_x);
        vec2 wp0 = ray.xz * dist;
        if (dist < 18.0) {
            float p_fade = 1.0 - smoothstep(10.0, 18.0, dist);
            float t0 = fract(sim_time * 0.84 * INV_TAU);
            float ph0 = (fract(dot(wp0, vec2(0.2419, 0.9703)) * 0.56 * INV_TAU) + t0) * TAU;
            float h_p = 0.205 * agitation * (exp(sin(ph0) - 1.0) - 0.42) * p_fade;
            dist = clamp((1.42 - h_p) / neg_ry_true, 0.5, 600.0);
            wp0 = ray.xz * dist;
        }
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
            float amp = wave.w * agitation;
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
                float steep_k = 0.42 + 0.58 * aa_w;
                float sharp_e = exp(-(1.0 - sp) * steep_k);
                h += amp * (sharp_e - 0.42) * aa_w;
                float slope = amp * freq * steep_k * sharp_e * cp * aa_w;
                grad += wdir * slope;
                crest_acc += sharp_e * amp * aa_w;
                wp += wdir * (cp * amp * 0.78 * aa_w);
            }
        }
        float near_steep = 1.0 + 0.36 * exp(-dist * 0.082);
        grad *= near_steep;
        float cap_nyq1 = px_span * 14.5 * 2.25;
        float cap_aa1 = (cap_nyq1 < 4.5) ? exp(-0.5 * cap_nyq1 * cap_nyq1) : 0.0;
        normal_var += 0.0012 * (1.0 - cap_aa1 * cap_aa1) * min(agitation, 1.45);
        if (cap_aa1 > 0.001) {
            float p1a = (fract(dot(wp0, vec2( 0.8572,  0.5150)) * 14.2 * INV_TAU) + fract(sim_time * 3.7 * INV_TAU)) * TAU;
            float p1b = (fract(dot(wp0, vec2(-0.4226,  0.9063)) * 18.7 * INV_TAU) + fract(sim_time * 4.4 * INV_TAU)) * TAU;
            float p1c = (fract(dot(wp0, vec2( 0.9613, -0.2756)) * 23.4 * INV_TAU) + fract(sim_time * 5.1 * INV_TAU)) * TAU;
            float g1a = cos(p1a) * 0.044 * cap_aa1 * agitation;
            float g1b = cos(p1b) * 0.036 * cap_aa1 * agitation;
            float g1c = cos(p1c) * 0.028 * cap_aa1 * agitation;
            grad += vec2(0.8572, 0.5150) * g1a + vec2(-0.4226, 0.9063) * g1b + vec2(0.9613, -0.2756) * g1c;
        }
        float cap_nyq2 = px_span * 34.0 * 2.25;
        float cap_aa2 = (cap_nyq2 < 4.5) ? exp(-0.5 * cap_nyq2 * cap_nyq2) : 0.0;
        normal_var += 0.0006 * (1.0 - cap_aa2 * cap_aa2) * min(agitation, 1.45);
        if (cap_aa2 > 0.001) {
            float p2a = (fract(dot(wp0, vec2(-0.7547, -0.6561)) * 31.8 * INV_TAU) + fract(sim_time * 6.2 * INV_TAU)) * TAU;
            float p2b = (fract(dot(wp0, vec2( 0.2924, -0.9563)) * 41.3 * INV_TAU) + fract(sim_time * 7.3 * INV_TAU)) * TAU;
            float g2a = cos(p2a) * 0.022 * cap_aa2 * agitation;
            float g2b = cos(p2b) * 0.016 * cap_aa2 * agitation;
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
        if (boat_ring_d2 > 0.30 && boat_ring_d2 < 12.8) {
            float r_hull = sqrt(boat_ring_d2);
            float rip_env = exp(-max(r_hull - 0.85, 0.0) * 1.08) * smoothstep(0.55, 0.92, r_hull);
            float rip_ph = (fract(r_hull * 16.5 * INV_TAU) - fract(sim_time * 4.2 * INV_TAU)) * TAU;
            float rip_wave = cos(rip_ph) * 0.34 * rip_env;
            float inv_rh = 1.0 / max(r_hull, 0.1);
            grad += vec2(boat_local.x * inv_rh * rip_wave, boat_local.y * inv_rh * rip_wave * 1.38);
        }
        vec3 norm = normalize(vec3(-grad.x, 1.0, -grad.y));
        vec3 view_dir = -ray;
        float ndv = clamp(dot(norm, view_dir), 0.005, 1.0);
        float om_nv = 1.0 - ndv;
        float om_nv2 = om_nv * om_nv;
        float fresnel = clamp(0.0204 + (0.94 - min(normal_var * 1.8, 0.32)) * (om_nv2 * om_nv2 * om_nv), 0.022, 0.90);
        vec3 refl_dir = reflect(ray, norm);
        refl_dir.y = max(refl_dir.y, 0.008);
        vec3 sky_refl = euv_sky(normalize(refl_dir), sun_dir, sun_az_dir, sim_time, false);
        vec3 half_vec = normalize(view_dir + sun_dir);
        float ndl = max(dot(norm, sun_dir), 0.0);
        float ndh = max(dot(norm, half_vec), 0.0);
        float vdh = clamp(dot(view_dir, half_vec), 0.0, 1.0);
        float om_vh = 1.0 - vdh;
        float om_vh2 = om_vh * om_vh;
        float fresnel_h = 0.0204 + 0.9796 * (om_vh2 * om_vh2 * om_vh);
        float a1_sq = 0.00045 + normal_var * 0.22;
        float d1 = ndh * ndh * (a1_sq - 1.0) + 1.0;
        float ndf1 = a1_sq / max(3.14159265 * d1 * d1, 1.0e-5);
        float k1 = sqrt(a1_sq) * 0.5;
        float vis1 = 0.25 / max((ndv * (1.0 - k1) + k1) * (ndl * (1.0 - k1) + k1), 0.012);
        float a2_sq = 0.0040 + normal_var * 0.34;
        float d2 = ndh * ndh * (a2_sq - 1.0) + 1.0;
        float ndf2 = a2_sq / max(3.14159265 * d2 * d2, 1.0e-5);
        float k2 = sqrt(a2_sq) * 0.5;
        float vis2 = 0.25 / max((ndv * (1.0 - k2) + k2) * (ndl * (1.0 - k2) + k2), 0.032);
        float core_e = min(ndf1 * vis1 * ndl * fresnel_h, 14.0);
        float sheen_e = min(ndf2 * vis2 * ndl * fresnel_h, 2.2);
        vec3 spec = vec3(1.48, 1.32, 1.06) * (core_e * 0.78) + vec3(1.24, 0.86, 0.48) * (sheen_e * 0.18);
        float sss_dot = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float sss = clamp(h * 2.35 + 0.26, 0.0, 1.0) * exp(-dist * 0.048) * (0.45 + 0.55 * (sss_dot * sss_dot * sss_dot));
        vec3 deep_body = vec3(0.0002, 0.056, 0.116) + vec3(0.0010, 0.40, 0.54) * sss;
        float refl_weight = clamp(fresnel * 0.52 + 0.020, 0.020, 0.68);
        hdr = mix(deep_body, sky_refl, refl_weight) + spec;
        if (rot_bd.y > -0.01 && rot_bd.y < 0.24 && abs(rot_bd.x) < 0.22) {
            float ripple = sin(rot_bd.y * 95.0 - sim_time * 4.5 + grad.x * 6.0) * 0.012;
            float rx_b = abs(rot_bd.x + ripple);
            float y_fade = smoothstep(-0.01, 0.032, rot_bd.y) * smoothstep(0.24, 0.10, rot_bd.y);
            float tri_mask = smoothstep(0.14, 0.02, rx_b + max(rot_bd.y, 0.0) * 0.55) * y_fade;
            hdr = mix(hdr, vec3(0.55, 0.52, 0.48), tri_mask * 0.32);
        }
        float crest_norm = crest_acc / max(agitation, 1.0);
        float steep_foam = smoothstep(0.54, 0.74, crest_norm) * clamp(agitation - 1.08, 0.0, 1.0);
        float total_foam = clamp(steep_foam * 0.45 + wake_foam * 0.28, 0.0, 0.54);
        hdr = mix(hdr, vec3(0.78, 0.90, 0.96), total_foam);
        if (boat_ring_d2 < 4.5) {
            if (boat_ring_d2 < 1.12) {
                float contact_ao = (1.0 - smoothstep(0.18, 1.06, boat_ring_d2)) * 0.44;
                hdr *= vec3(1.0 - contact_ao, 1.0 - contact_ao * 0.82, 1.0 - contact_ao * 0.72);
            }
            float foam_ny = boat_local.y - 0.16;
            float foam_d2 = boat_local.x * boat_local.x * 1.16 + foam_ny * foam_ny * 1.08;
            float rim_band = smoothstep(0.42, 0.82, foam_d2) * (1.0 - smoothstep(0.88, 1.54, foam_d2)) * smoothstep(-0.45, 0.24, boat_local.y);
            float aft_wake = smoothstep(0.22, 0.82, boat_local.x) * (1.0 - smoothstep(0.88, 1.62, boat_local.x)) * (1.0 - smoothstep(0.18, 1.20, abs(boat_local.y - 0.26))) * 0.46;
            float collar_mask = clamp(rim_band + aft_wake, 0.0, 1.0);
            if (collar_mask > 0.02) {
                float lacy_a = euv_noise(wp0 * 8.2 + vec2(2.3, -1.7));
                float lacy_b = euv_noise(wp0 * 21.0 + vec2(-sim_time * 0.85, 4.1));
                float flecks = euv_noise(wp0 * 42.0 + vec2(7.1, -sim_time * 1.35));
                float foam_pat = smoothstep(0.46, 0.78, lacy_a * 0.42 + lacy_b * 0.36 + flecks * 0.22);
                float spray_dots = smoothstep(0.74, 0.88, flecks) * rim_band * 0.72 * smoothstep(0.08, 0.015, px_span);
                float hull_foam = clamp(collar_mask * foam_pat * 0.78 + spray_dots, 0.0, 0.86);
                hdr = mix(hdr, vec3(0.92, 0.97, 1.0), hull_foam);
            }
        }
        float horiz_blend = exp(-neg_ry_true * 56.0);
        float dist_haze = 1.0 - exp(-dist * 0.0020);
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
    gl_Position = vec4(a_pos_ndc.xy, 0.0, 1.0);\n\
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

/// Hardware WebGL2 3D atmospheric sky gradient fragment shader.
pub(crate) const WEB_GL2_SCENE_3D_SKY_FRAG: &str = r#"#version 300 es
precision highp float;
in highp vec2 v_uv;
uniform highp vec4 u_camera_pos;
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
void main() {
    float sky_t = clamp(1.0 - v_uv.y * 1.15, 0.0, 1.0);
    vec3 col = mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, smoothstep(0.0, 0.85, sky_t));
    float sg = clamp(1.0 - abs(v_uv.x - 0.55) * 1.6, 0.0, 1.0) * clamp(1.0 - abs(v_uv.y - 0.34) * 2.2, 0.0, 1.0);
    float sun_glow = sg * sg * sg;
    col += u_sun_color_ambient.rgb * sun_glow * 0.45;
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
out highp vec3 v_world_pos;
out highp vec3 v_world_norm;
out highp vec4 v_base_met;
out highp vec4 v_emissive_rough;
out highp float v_submat_mode;
out highp float v_detail_mode;
void main() {
    float detail_mode = a_m3.w;
    vec4 m3_fixed = vec4(a_m3.xyz, 1.0);
    mat4 model = mat4(a_m0, a_m1, a_m2, m3_fixed);
    vec4 wp = model * vec4(a_pos.xyz, 1.0);
    gl_Position = u_view_proj * wp;
    vec3 c0 = a_m0.xyz;
    vec3 c1 = a_m1.xyz;
    vec3 c2 = a_m2.xyz;
    mat3 cof = mat3(cross(c1, c2), cross(c2, c0), cross(c0, c1));
    v_world_pos = wp.xyz;
    v_world_norm = normalize(cof * a_norm.xyz);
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
vec3 euv_trace_city_reflection(
    vec3 pos,
    vec3 refl_dir,
    vec3 sun_dir,
    vec3 sky_hor,
    vec3 sky_zen,
    vec3 sun_col
) {
    vec3 env_col = mix(sky_hor, sky_zen, clamp(refl_dir.y * 0.5 + 0.5, 0.0, 1.0));
    float s_dot = max(dot(refl_dir, sun_dir), 0.0);
    float s2 = s_dot * s_dot;
    float s4 = s2 * s2;
    float s16 = s4 * s4 * s4 * s4;
    env_col += sun_col * (s4 * 0.22 + s16 * s16 * 1.45);
    if (abs(refl_dir.x) > 0.04 && abs(pos.x) < 13.5) {
        float wall_x = (refl_dir.x > 0.0) ? 12.6 : -12.6;
        float t_wall = (wall_x - pos.x) / refl_dir.x;
        if (t_wall > 0.25 && t_wall < 95.0) {
            float hit_y = pos.y + refl_dir.y * t_wall;
            if (hit_y > 0.0 && hit_y < 44.0) {
                float hit_z = pos.z + refl_dir.z * t_wall;
                float atten = exp(-t_wall * 0.022) * (1.0 - smoothstep(32.0, 44.0, hit_y));
                vec3 facade_col = sky_hor * 0.24;
                if (hit_y < 3.45) {
                    float su_s = hit_z * 0.26;
                    float fx_s = fract(su_s);
                    float pane = smoothstep(0.10, 0.16, fx_s) * (1.0 - smoothstep(0.84, 0.90, fx_s));
                    float sh = euv_hash(vec2(floor(su_s), 7.0));
                    vec3 shop = (sh < 0.40) ? vec3(1.25, 0.80, 0.36) : ((sh < 0.62) ? vec3(0.28, 0.92, 1.24) : ((sh < 0.80) ? vec3(1.18, 0.34, 0.72) : vec3(0.05)));
                    facade_col += shop * (pane * 0.95);
                } else {
                    float su = hit_z * 0.48;
                    float sy = hit_y * 0.33;
                    float fx_w = fract(su);
                    float fy_w = fract(sy);
                    float pane = smoothstep(0.14, 0.20, fx_w) * (1.0 - smoothstep(0.80, 0.86, fx_w))
                        * smoothstep(0.18, 0.24, fy_w) * (1.0 - smoothstep(0.78, 0.84, fy_w));
                    float ch = euv_hash(vec2(floor(su), floor(sy)));
                    vec3 win_glow = (ch < 0.22) ? vec3(1.24, 0.86, 0.42)
                        : ((ch < 0.33) ? vec3(0.28, 0.86, 1.24)
                        : ((ch < 0.42) ? vec3(0.96, 0.94, 0.88)
                        : ((ch < 0.50) ? vec3(1.06, 0.34, 0.72) : vec3(0.04, 0.06, 0.10))));
                    facade_col += win_glow * (pane * 0.92);
                }
                float lamp_z = abs(fract((hit_z + 12.0) / 24.0) - 0.5) * 24.0;
                float lamp_dy = abs(hit_y - 6.4);
                float lamp_glow = exp(-(lamp_z * lamp_z * 0.28 + lamp_dy * lamp_dy * 0.65));
                facade_col += vec3(1.65, 1.22, 0.68) * lamp_glow;
                env_col = mix(env_col, facade_col, clamp(atten * 0.86, 0.0, 0.88));
            }
        }
    }
    return env_col;
}
void main() {
    vec3 norm = normalize(v_world_norm);
    vec3 to_cam = u_camera_pos.xyz - v_world_pos;
    float dist = max(length(to_cam), 0.0001);
    vec3 view_dir = to_cam / dist;
    vec3 sun_dir = normalize(u_sun_dir_fog.xyz);
    vec3 fw_p = fwidth(v_world_pos);
    vec3 base_col = v_base_met.rgb;
    float metallic = clamp(v_base_met.w, 0.0, 1.0);
    float roughness = clamp(v_emissive_rough.w, 0.05, 1.0);
    vec3 emissive = (v_submat_mode > 1.5) ? base_col * 1.55 : v_emissive_rough.rgb;
    float env_boost = 0.92;
    float clearcoat = 0.0;
    float contact_ao = 1.0;
    vec3 lamp_gi = vec3(0.0);
    if (v_detail_mode > 0.5 && v_detail_mode < 1.5 && norm.y > 0.82) {
        float fw_xz = length(fw_p.xz);
        float wpx = v_world_pos.x;
        float wpz = v_world_pos.z;
        float abs_x = abs(wpx);
        float edge_aa = clamp(fw_xz * 0.9, 0.035, 0.36);
        float curb_w = smoothstep(9.9 - edge_aa, 9.9 + edge_aa, abs_x);
        float walk_w = smoothstep(10.6 - edge_aa, 10.6 + edge_aa, abs_x);
        float micro_fade = 1.0 - smoothstep(22.0, 70.0, dist);
        float grain_n = (micro_fade > 0.005) ? (euv_hash(floor(vec2(wpx * 4.3, wpz * 4.3))) - 0.5) : 0.0;
        float om_curb = 1.0 - curb_w;
        float inner_lin = 1.0 - clamp(abs(abs_x - 3.65) * 0.85, 0.0, 1.0);
        float outer_lin = 1.0 - clamp(abs(abs_x - 6.85) * 0.95, 0.0, 1.0);
        float tire_wear = clamp(inner_lin * inner_lin + outer_lin * outer_lin, 0.0, 1.0) * om_curb;
        float gutter_band = (1.0 - clamp(abs(abs_x - 9.75) * 2.8, 0.0, 1.0)) * om_curb;
        float puddle_fade = 1.0 - smoothstep(48.0, 120.0, dist);
        float puddle = 0.0;
        if (puddle_fade > 0.01 && om_curb > 0.01) {
            float p_coarse = euv_noise(vec2(wpx * 0.14 + 3.1, wpz * 0.08 - 1.7));
            float p_fine = euv_noise(vec2(wpx * 0.38 - 5.4, wpz * 0.24 + 2.9));
            float center_crown = (1.0 - clamp(abs_x * 0.65, 0.0, 1.0)) * om_curb;
            float puddle_raw = p_coarse * 0.66 + p_fine * 0.34 + tire_wear * 0.14 + gutter_band * 0.16 - center_crown * 0.24;
            puddle = smoothstep(0.44, 0.90, puddle_raw) * om_curb * puddle_fade;
        }
        float tarmac_scale = (1.0 + grain_n * 0.24 * micro_fade * (1.0 - puddle)) * (1.0 - 0.14 * tire_wear) * (1.0 - 0.38 * puddle) * (1.0 - 0.30 * gutter_band);
        vec3 road_col = base_col * tarmac_scale;
        float yellow_w = (1.0 - smoothstep(0.085 - edge_aa, 0.085 + edge_aa, abs(abs_x - 0.22))) * om_curb;
        if (yellow_w > 0.01) {
            float pv = (1.0 - 0.14 * puddle) * (0.92 + grain_n * 0.14 * micro_fade);
            road_col = mix(road_col, vec3(0.88, 0.62, 0.10) * pv, yellow_w * 0.94);
        }
        float dash_on = (fract(wpz * 0.125) < 0.42) ? 1.0 : 0.0;
        float lane_w = (1.0 - smoothstep(0.085 - edge_aa, 0.085 + edge_aa, abs(abs_x - 4.65))) * dash_on * om_curb;
        float shoulder_w = (1.0 - smoothstep(0.10 - edge_aa, 0.10 + edge_aa, abs(abs_x - 8.95))) * om_curb;
        float cross_cell = (wpz + 18.0) - 40.0 * floor((wpz + 18.0) / 40.0) - 20.0;
        float cross_w = (abs(cross_cell) < 1.80 && abs_x < 8.40 && abs_x > 0.55 && fract(wpx * 0.85) < 0.50) ? (0.85 * om_curb) : 0.0;
        float white_w = max(max(shoulder_w, lane_w), cross_w);
        if (white_w > 0.01) {
            float pv = (1.0 - 0.16 * puddle) * (0.90 + grain_n * 0.12 * micro_fade);
            road_col = mix(road_col, vec3(0.78, 0.81, 0.86) * pv, white_w * 0.90);
        }
        vec3 curb_col = vec3(0.36, 0.38, 0.42) * (1.0 + grain_n * 0.10 * micro_fade);
        float tile_seam = (fract(wpx * 0.45) < 0.045 || fract(wpz * 0.45) < 0.045) ? 0.72 : 1.0;
        vec3 walk_col = vec3(0.24, 0.26, 0.30) * tile_seam * (1.0 + grain_n * 0.10 * micro_fade);
        base_col = mix(mix(road_col, curb_col, curb_w), walk_col, walk_w);
        roughness = mix(mix(roughness, 0.055, puddle), 0.78, walk_w);
        env_boost = mix(0.92, 2.05, puddle);
        clearcoat = puddle * 0.85;
        float curb_crevice = exp(-abs(abs_x - 10.15) * 4.5);
        float wall_ao = smoothstep(12.8, 10.8, abs_x);
        contact_ao = (1.0 - curb_crevice * 0.28) * mix(0.72, 1.0, wall_ao);
        float lamp_dz = abs(fract((wpz + 12.0) / 24.0) - 0.5) * 24.0;
        float lamp_dx = abs(abs_x - 9.0);
        float lamp_pool = exp(-(lamp_dz * lamp_dz * 0.032 + lamp_dx * lamp_dx * 0.048));
        lamp_gi = vec3(0.92, 0.64, 0.32) * (lamp_pool * (0.34 + 0.36 * puddle));
    } else if (v_detail_mode > 1.5 && v_detail_mode < 2.5 && abs(norm.y) < 0.35 && v_submat_mode < 0.5) {
        float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
        contact_ao = mix(0.68, 1.0, smoothstep(0.0, 2.4, v_world_pos.y));
        if (dist_fade > 0.001) {
            float fw_pos = length(fw_p);
            float u_coord = (abs(norm.x) > abs(norm.z)) ? v_world_pos.z : v_world_pos.x;
            float world_y = v_world_pos.y;
            float px_sz = max(fw_pos * 0.75, dist * 0.0022);
            if (world_y < 3.45) {
                float su_s = u_coord * 0.26;
                float fx_s = fract(su_s);
                float fy_s = clamp(world_y / 3.45, 0.0, 1.0);
                float pane_w = smoothstep(0.08, 0.14, fx_s) * (1.0 - smoothstep(0.86, 0.92, fx_s)) * smoothstep(0.14, 0.22, fy_s) * (1.0 - smoothstep(0.86, 0.92, fy_s)) * dist_fade;
                float sh = euv_hash(vec2(floor(su_s), 7.0));
                vec3 shop_glow = (sh < 0.40) ? vec3(1.18, 0.78, 0.36) : ((sh < 0.62) ? vec3(0.28, 0.88, 1.18) : ((sh < 0.80) ? vec3(1.12, 0.32, 0.68) : vec3(0.0)));
                base_col = mix(base_col * 0.64, base_col * 0.40, pane_w);
                emissive += shop_glow * (pane_w * (0.55 + 0.55 * (1.0 - fy_s)) * 0.96);
                roughness = mix(roughness, 0.10, pane_w);
                env_boost = mix(0.92, 1.55, pane_w);
            } else {
                float su = u_coord * 0.48;
                float sy = world_y * 0.33;
                float fx_win = fract(su);
                float fy_win = fract(sy);
                float aa_u = clamp(px_sz * 0.48, 0.018, 0.32);
                float aa_v = clamp(px_sz * 0.33, 0.018, 0.32);
                float pane_u = smoothstep(0.14 - aa_u, 0.14 + aa_u, fx_win) * (1.0 - smoothstep(0.86 - aa_u, 0.86 + aa_u, fx_win));
                float pane_v = smoothstep(0.18 - aa_v, 0.18 + aa_v, fy_win) * (1.0 - smoothstep(0.84 - aa_v, 0.84 + aa_v, fy_win));
                float pane_w = clamp(pane_u * pane_v * dist_fade, 0.0, 1.0);
                float spandrel = (fy_win < 0.14 || fy_win > 0.88) ? 0.70 : 0.84;
                vec3 wall_base = base_col * spandrel;
                float ch = euv_hash(vec2(floor(su), floor(sy)));
                float room_lvl = 0.68 + fract(ch * 17.3) * 0.45;
                float blind_grad = clamp(0.48 + 0.66 * (1.0 - fy_win), 0.38, 1.14);
                float r_scale = pane_w * room_lvl * blind_grad;
                if (ch < 0.22) {
                    base_col = mix(wall_base, base_col * 0.86, pane_w);
                    emissive += vec3(1.24, 0.86, 0.42) * r_scale;
                } else if (ch < 0.33) {
                    base_col = mix(wall_base, base_col * 0.84, pane_w);
                    emissive += vec3(0.28, 0.86, 1.24) * r_scale;
                } else if (ch < 0.42) {
                    base_col = mix(wall_base, base_col * 0.88, pane_w);
                    emissive += vec3(0.96, 0.94, 0.88) * (r_scale * 0.82);
                } else if (ch < 0.50) {
                    base_col = mix(wall_base, base_col * 0.84, pane_w);
                    emissive += vec3(1.06, 0.34, 0.72) * (r_scale * 0.86);
                } else {
                    float dark_g = clamp(0.36 + 0.22 * fy_win, 0.32, 0.62);
                    base_col = mix(wall_base, base_col * dark_g, pane_w);
                }
                roughness = mix(roughness, 0.09, pane_w);
                env_boost = mix(0.92, 1.55, pane_w);
            }
        }
    } else if (v_detail_mode > 2.5 && norm.y > 0.80) {
        float fw_xz = length(fw_p.xz);
        vec2 wp = v_world_pos.xz;
        float aa_w = 1.0 / (1.0 + fw_xz * 0.85);
        float w_a = cos(wp.x * 0.42 + wp.y * 0.64 + u_sky_horizon_tod.w * 2.4) * 0.08 * aa_w;
        float w_b = cos(-wp.x * 0.78 + wp.y * 0.52 + u_sky_horizon_tod.w * 3.1) * 0.06 * aa_w;
        norm = normalize(vec3(w_a - w_b, 1.0, w_a + w_b));
        base_col = vec3(0.015, 0.095, 0.145);
        roughness = 0.07;
        metallic = 0.02;
        env_boost = 1.85;
        clearcoat = 0.65;
    } else if (v_detail_mode < 0.5 && v_submat_mode < 1.5) {
        contact_ao = mix(0.62, 1.0, smoothstep(0.05, 0.72, v_world_pos.y));
        if (metallic > 0.20 || roughness < 0.38) {
            clearcoat = 0.88;
            env_boost = 1.65;
        }
    }
    vec3 half_vec = normalize(view_dir + sun_dir);
    float ndl = max(dot(norm, sun_dir), 0.0);
    float ndv = max(dot(norm, view_dir), 0.002);
    float ndh = max(dot(norm, half_vec), 0.0);
    float hdv = max(dot(half_vec, view_dir), 0.0);
    float r2 = roughness * roughness;
    float a2 = r2 * r2;
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = a2 / max(3.14159265 * d_den * d_den, 0.0001);
    vec3 f0 = mix(vec3(0.04), base_col, metallic);
    float om_hdv = 1.0 - hdv;
    float om_hdv2 = om_hdv * om_hdv;
    float f_pow5 = om_hdv2 * om_hdv2 * om_hdv;
    vec3 fresnel = f0 + (vec3(1.0) - f0) * f_pow5;
    float k_g = (roughness + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    vec3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    if (clearcoat > 0.01) {
        float cc_a2 = 0.0042;
        float cc_den = ndh * ndh * (cc_a2 - 1.0) + 1.0;
        float cc_ndf = min(cc_a2 / max(3.14159265 * cc_den * cc_den, 0.0001), 24.0);
        float cc_f = 0.04 + 0.96 * f_pow5;
        spec += vec3(cc_ndf * cc_f * clearcoat * 0.28);
    }
    vec3 kd = (vec3(1.0) - fresnel) * (1.0 - metallic);
    vec3 direct = (kd * base_col / 3.14159265 + spec) * u_sun_color_ambient.rgb * ndl * 1.48;
    float sky_w = norm.y * 0.5 + 0.5;
    vec3 ground_bounce = u_sky_horizon_tod.rgb * 0.36 + vec3(0.05, 0.045, 0.065);
    vec3 hemi = mix(ground_bounce, u_sky_zenith_aspect.rgb * 0.92 + u_sky_horizon_tod.rgb * 0.38, sky_w);
    vec3 refl_dir = reflect(-view_dir, norm);
    vec3 env_refl = (env_boost > 1.10 || clearcoat > 0.10)
        ? euv_trace_city_reflection(
            v_world_pos,
            refl_dir,
            sun_dir,
            u_sky_horizon_tod.rgb,
            u_sky_zenith_aspect.rgb,
            u_sun_color_ambient.rgb
        )
        : mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, clamp(refl_dir.y * 0.5 + 0.5, 0.0, 1.0));
    float om_ndv = 1.0 - ndv;
    float om_ndv2 = om_ndv * om_ndv;
    float ndv_pow5 = om_ndv2 * om_ndv2 * om_ndv;
    vec3 f_env = f0 + (max(vec3(1.0 - roughness), f0) - f0) * ndv_pow5;
    vec3 cc_env = env_refl * (0.04 + 0.96 * ndv_pow5) * (clearcoat * 0.72);
    vec3 ambient = (base_col * (1.0 - metallic * 0.65) * (hemi + lamp_gi) + (env_refl * f_env * env_boost + cc_env)) * (0.46 + u_sun_color_ambient.w) * contact_ao;
    vec3 hdr = direct + ambient + emissive;
    float fog_t = 1.0 - exp(-dist * u_sun_dir_fog.w);
    float sun_scatter = max(dot(-view_dir, sun_dir), 0.0);
    float ss2 = sun_scatter * sun_scatter;
    vec3 fog_col = mix(u_sky_horizon_tod.rgb, u_sun_color_ambient.rgb * 0.85, ss2 * ss2 * 0.38);
    hdr = mix(hdr, fog_col, clamp(fog_t, 0.0, 0.86));
    out_color = vec4(euv_aces(hdr * u_camera_pos.w), 1.0);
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
pub(crate) const WEB_WEBVIEW_HIDDEN_STYLE: &str = "position:fixed;left:0;top:0;width:0;height:0;border:0;z-index:20;background:#ffffff;display:none;pointer-events:none;opacity:0;";
