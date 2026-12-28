/// Fallback device label when executing on headless or software-only hosts.
pub const GPU_DEVICE_FALLBACK: &str = "euv-software-fallback";
/// Device label for Web WebGL2 / WebGPU browsers.
pub const GPU_DEVICE_WEB: &str = "Browser WebGL2 / WebGPU";
/// Device label when Windows Direct3D 12 runtime is present.
pub const GPU_DEVICE_D3D12: &str = "Windows Direct3D 12";
/// Device label when Vulkan ICD runtime is present.
pub const GPU_DEVICE_VULKAN: &str = "Vulkan Physical GPU";
/// Number of hardware-fenced staging ring buffer slots used by `NativeGpuDriver` (triple-buffered).
pub const GPU_DRIVER_RING_SLOTS: usize = 3;
/// Maximum disjoint dirty rectangles emitted in a single `MultiRect` upload plan before merging.
pub const MOBILE_MAX_MULTI_UPLOAD_RECTS: usize = 12;
/// Equivalent byte cost per texture sub-rectangle upload driver call (`glTexSubImage2D` / `MTLTexture.replaceRegion`).
pub const MOBILE_UPLOAD_PER_RECT_OVERHEAD_BYTES: usize = 16_384;
/// Coverage ratio threshold (`0.70`) above which a full-frame upload beats sub-rectangle stride overhead.
pub const MOBILE_UPLOAD_FULL_FRAME_COVERAGE_THRESHOLD: f32 = 0.70;
/// Pixel gap tolerance (`4` px) used to coalesce nearly adjacent dirty rectangles before upload cost comparison.
pub const MOBILE_UPLOAD_COALESCE_PAD_PX: u32 = 4;
/// OpenGL ES 3.0 / WebGL 2 fullscreen triangle vertex shader paired with `GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER`.
pub const GLSL_ES3_BACKDROP_BLUR_VERTEX_SHADER: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
out highp vec2 v_uv;\n\
void main() {\n\
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(p, 0.0, 1.0);\n\
    v_uv = vec2(p.x * 0.5 + 0.5, p.y * 0.5 + 0.5);\n\
}\n";
/// Unobservable timing status label for simulator or headless hosts lacking compositor present timestamps.
pub const MOBILE_TIMING_UNOBSERVABLE_REASON_SIMULATOR: &str = "simulator_compositor_unobservable";
/// Unobservable timing status label when an OS driver does not expose presentation timestamps.
pub const MOBILE_TIMING_UNOBSERVABLE_REASON_UNSUPPORTED: &str = "presentation_time_unsupported";
/// Fullscreen triangle vertex shader for WebGL2 GPU-composited framebuffer/dirty-rect presentation (`highp` positions).
pub const WEB_GL2_BLIT_VERT_SHADER: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
void main() {\n\
    vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(pos, 0.0, 1.0);\n\
}\n";
/// Fullscreen triangle fragment shader presenting the uploaded RGBA8 WebGL2 texture bit-exactly.
///
/// Uses `highp` math and integer `texelFetch` keyed on `gl_FragCoord` when the drawing buffer matches the
/// texture 1:1, so FP16 `mediump` varyings on mobile GPUs can never quantize UVs into blocky mosaics. Falls back
/// to `highp` normalized `GL_LINEAR` sampling only when the drawing buffer and texture sizes differ.
pub const WEB_GL2_BLIT_FRAG_SHADER: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
precision highp sampler2D;\n\
uniform highp sampler2D u_tex;\n\
uniform highp vec2 u_view;\n\
out highp vec4 out_color;\n\
void main() {\n\
    ivec2 tex_size = textureSize(u_tex, 0);\n\
    highp vec2 view = max(u_view, vec2(1.0));\n\
    ivec2 view_size = ivec2(view + vec2(0.5));\n\
    if (tex_size == view_size) {\n\
        ivec2 texel = ivec2(int(gl_FragCoord.x), tex_size.y - 1 - int(gl_FragCoord.y));\n\
        out_color = texelFetch(u_tex, clamp(texel, ivec2(0), tex_size - ivec2(1)), 0);\n\
    } else {\n\
        highp vec2 uv = vec2(gl_FragCoord.x, view.y - gl_FragCoord.y) / view;\n\
        out_color = texture(u_tex, uv);\n\
    }\n\
}\n";

/// Photorealistic ocean optical WGSL shader (Gerstner swells, Schlick Fresnel, GGX sun glitter, ACES filmic) for WebGPU targets.
pub const WGSL_FLUID_OCEAN_SHADER: &str = r#"struct OceanUniforms {
    viewport_time_agitation: vec4<f32>,
    sun_dir_horizon: vec4<f32>,
    roll_cos_sin_pad: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u_ocean: OceanUniforms;
struct OceanVertOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@vertex
fn euv_ocean_vertex(@builtin(vertex_index) vid: u32) -> OceanVertOut {
    let px = select(-1.0, 3.0, vid == 1u);
    let py = select(-1.0, 3.0, vid == 2u);
    var out: OceanVertOut;
    out.pos = vec4<f32>(px, py, 0.0, 1.0);
    out.uv = vec2<f32>(px * 0.5 + 0.5, 0.5 - py * 0.5);
    return out;
}
fn euv_ocean_aces(hdr: vec3<f32>) -> vec3<f32> {
    let num = hdr * (2.51 * hdr + 0.03);
    let den = hdr * (2.43 * hdr + 0.59) + 0.14;
    return clamp(num / max(den, vec3<f32>(0.0001)), vec3<f32>(0.0), vec3<f32>(1.0));
}
fn euv_ocean_srgb(c: vec3<f32>) -> vec3<f32> {
    let cl = clamp(c, vec3<f32>(0.0), vec3<f32>(1.0));
    return mix(1.055 * pow(cl, vec3<f32>(1.0 / 2.4)) - 0.055, cl * 12.92, step(cl, vec3<f32>(0.0031308)));
}
@fragment
fn euv_ocean_fragment(in: OceanVertOut) -> @location(0) vec4<f32> {
    let sim_time = u_ocean.viewport_time_agitation.z;
    let agitation = max(u_ocean.viewport_time_agitation.w, 1.0);
    let sun_dir = normalize(u_ocean.sun_dir_horizon.xyz);
    let horizon_v = u_ocean.sun_dir_horizon.w;
    let ray = normalize(vec3<f32>((in.uv.x - 0.5) * 2.0, (horizon_v - in.uv.y) * 2.0, 1.62));
    var col = vec3<f32>(0.0);
    if (ray.y >= 0.0) {
        let sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
        let glow = pow(sdot, 16.0);
        let disk = smoothstep(0.9991, 0.9997, sdot);
        let sky_t = smoothstep(0.0, 0.62, ray.y);
        let horiz = vec3<f32>(0.76, 0.88, 0.98) + vec3<f32>(0.78, 0.54, 0.24) * glow;
        col = mix(horiz, vec3<f32>(0.09, 0.36, 0.96), sky_t) + vec3<f32>(4.2, 3.6, 2.7) * disk;
    } else {
        let dist = min(1.42 / max(-ray.y, 0.0024), 240.0);
        let wp = ray.xz * dist;
        let w0 = sin(wp.x * 0.05 + wp.y * 0.62 + sim_time * 0.88) * 0.22 * agitation;
        let w1 = sin(-wp.x * 0.19 + wp.y * 1.06 + sim_time * 1.18) * 0.15 * agitation;
        let norm = normalize(vec3<f32>(-(w0 * 0.12 - w1 * 0.20), 1.0, -(w0 * 0.62 + w1 * 1.06)));
        let vdir = -ray;
        let ndv = clamp(dot(norm, vdir), 0.002, 1.0);
        let fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.88);
        let hvec = normalize(vdir + sun_dir);
        let ndh = max(dot(norm, hvec), 0.0);
        let a2 = 0.0014;
        let den = ndh * ndh * (a2 - 1.0) + 1.0;
        let ggx = min(a2 / (3.14159265 * den * den), 14.0);
        let body = vec3<f32>(0.004, 0.095, 0.185) + vec3<f32>(0.018, 0.48, 0.58) * clamp(w0 + w1 + 0.18, 0.0, 1.0) * exp(-dist * 0.05);
        col = mix(body, vec3<f32>(0.24, 0.56, 0.94), fresnel * 0.54) + vec3<f32>(1.36, 1.24, 1.02) * ggx * 0.55;
    }
    return vec4<f32>(euv_ocean_srgb(euv_ocean_aces(col)), 1.0);
}
"#;
/// Photorealistic ocean optical Apple Metal (MSL) shader compiled into a resident `MTLRenderPipelineState` during precompilation.
#[cfg(target_arch = "wasm32")]
pub const MSL_FLUID_OCEAN_SHADER: &str = "";
/// Photorealistic ocean optical Apple Metal (MSL) shader compiled into a resident `MTLRenderPipelineState` during precompilation.
#[cfg(not(target_arch = "wasm32"))]
pub const MSL_FLUID_OCEAN_SHADER: &str = r#"#include <metal_stdlib>
using namespace metal;
struct OceanUniforms {
    float4 viewport_time_agitation;
    float4 sun_dir_horizon;
    float4 roll_cos_sin_pad;
};
struct OceanVertOut {
    float4 pos [[position]];
    float2 uv;
};
vertex OceanVertOut euv_ocean_vertex(uint vid [[vertex_id]]) {
    float2 pos = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    OceanVertOut out;
    out.pos = float4(pos, 0.0, 1.0);
    out.uv = float2(pos.x * 0.5 + 0.5, 0.5 - pos.y * 0.5);
    return out;
}
static inline float3 euv_ocean_aces(float3 hdr) {
    float3 num = hdr * (2.51 * hdr + 0.03);
    float3 den = hdr * (2.43 * hdr + 0.59) + 0.14;
    return clamp(num / max(den, float3(0.0001)), float3(0.0), float3(1.0));
}
static inline float3 euv_ocean_srgb(float3 c) {
    float3 cl = clamp(c, float3(0.0), float3(1.0));
    return select(1.055 * pow(cl, float3(1.0 / 2.4)) - 0.055, cl * 12.92, cl <= float3(0.0031308));
}
fragment float4 euv_ocean_fragment(
    OceanVertOut in [[stage_in]],
    constant OceanUniforms& u [[buffer(0)]]
) {
    float sim_time = u.viewport_time_agitation.z;
    float agitation = max(u.viewport_time_agitation.w, 1.0);
    float3 sun_dir = normalize(u.sun_dir_horizon.xyz);
    float horizon_v = u.sun_dir_horizon.w;
    float2 centered = float2((in.uv.x - 0.5) * 2.0, (horizon_v - in.uv.y) * 2.0);
    float3 ray = normalize(float3(centered.x, centered.y, 1.62));
    float3 color;
    if (ray.y >= 0.0) {
        float sun_dot = clamp(dot(ray, sun_dir), 0.0, 1.0);
        float glow = pow(sun_dot, 16.0);
        float disk = smoothstep(0.9991, 0.9997, sun_dot);
        float sky_t = smoothstep(0.0, 0.62, ray.y);
        float3 horiz = float3(0.76, 0.88, 0.98) + float3(0.78, 0.54, 0.24) * glow;
        float3 zenith = float3(0.09, 0.36, 0.96);
        color = mix(horiz, zenith, sky_t) + float3(4.2, 3.6, 2.7) * disk;
    } else {
        float dist = min(1.42 / max(-ray.y, 0.0024), 240.0);
        float2 wp = ray.xz * dist;
        float w0 = sin(wp.x * 0.05 + wp.y * 0.62 + sim_time * 0.88) * 0.22 * agitation;
        float w1 = sin(-wp.x * 0.19 + wp.y * 1.06 + sim_time * 1.18) * 0.15 * agitation;
        float3 norm = normalize(float3(-(w0 * 0.12 - w1 * 0.20), 1.0, -(w0 * 0.62 + w1 * 1.06)));
        float3 view_dir = -ray;
        float ndv = clamp(dot(norm, view_dir), 0.002, 1.0);
        float fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.88);
        float3 half_vec = normalize(view_dir + sun_dir);
        float ndh = max(dot(norm, half_vec), 0.0);
        float a2 = 0.0014;
        float denom = ndh * ndh * (a2 - 1.0) + 1.0;
        float ggx = min(a2 / (3.14159265 * denom * denom), 14.0);
        float3 body = float3(0.004, 0.095, 0.185) + float3(0.018, 0.48, 0.58) * clamp(w0 + w1 + 0.18, 0.0, 1.0) * exp(-dist * 0.05);
        float3 sky_refl = float3(0.24, 0.56, 0.94);
        color = mix(body, sky_refl, fresnel * 0.54) + float3(1.36, 1.24, 1.02) * ggx * 0.55;
    }
    float3 ldr = euv_ocean_srgb(euv_ocean_aces(color));
    return float4(ldr, 1.0);
}
"#;
/// Photorealistic ocean optical GLSL ES 3.0 fragment shader for WebGL2, Android, and HarmonyOS targets.
pub const GLSL_ES3_FLUID_OCEAN_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
in highp vec2 v_uv;
uniform highp vec4 u_viewport_time_agitation;
uniform highp vec4 u_sun_dir_horizon;
out vec4 out_color;
vec3 euv_ocean_aces(vec3 hdr) {
    vec3 num = hdr * (2.51 * hdr + 0.03);
    vec3 den = hdr * (2.43 * hdr + 0.59) + 0.14;
    return clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0));
}
vec3 euv_ocean_srgb(vec3 c) {
    vec3 cl = clamp(c, vec3(0.0), vec3(1.0));
    return mix(1.055 * pow(cl, vec3(1.0 / 2.4)) - 0.055, cl * 12.92, step(cl, vec3(0.0031308)));
}
void main() {
    float sim_time = u_viewport_time_agitation.z;
    float agitation = max(u_viewport_time_agitation.w, 1.0);
    vec3 sun_dir = normalize(u_sun_dir_horizon.xyz);
    vec3 ray = normalize(vec3((v_uv.x - 0.5) * 2.0, (u_sun_dir_horizon.w - v_uv.y) * 2.0, 1.62));
    vec3 color;
    if (ray.y >= 0.0) {
        float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
        color = mix(vec3(0.76, 0.88, 0.98) + vec3(0.78, 0.54, 0.24) * pow(sdot, 16.0), vec3(0.09, 0.36, 0.96), smoothstep(0.0, 0.62, ray.y));
    } else {
        float dist = min(1.42 / max(-ray.y, 0.0024), 240.0);
        vec2 wp = ray.xz * dist;
        float w0 = sin(wp.x * 0.05 + wp.y * 0.62 + sim_time * 0.88) * 0.22 * agitation;
        vec3 norm = normalize(vec3(-w0 * 0.12, 1.0, -w0 * 0.62));
        float ndv = clamp(dot(norm, -ray), 0.002, 1.0);
        float fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.88);
        color = mix(vec3(0.004, 0.095, 0.185), vec3(0.24, 0.56, 0.94), fresnel * 0.54);
    }
    out_color = vec4(euv_ocean_srgb(euv_ocean_aces(color)), 1.0);
}
"#;
/// Photorealistic ocean optical HLSL Shader Model 6.0 shader for Windows Direct3D 12 targets.
#[cfg(not(target_os = "windows"))]
pub const HLSL_FLUID_OCEAN_SHADER: &str = "";
/// Photorealistic ocean optical HLSL Shader Model 6.0 shader for Windows Direct3D 12 targets.
#[cfg(target_os = "windows")]
pub const HLSL_FLUID_OCEAN_SHADER: &str = r#"cbuffer OceanUniforms : register(b0) {
    float4 viewport_time_agitation;
    float4 sun_dir_horizon;
    float4 roll_cos_sin_pad;
};
struct OceanVertOut {
    float4 pos : SV_Position;
    float2 uv : TEXCOORD0;
};
OceanVertOut euv_ocean_vertex(uint vid : SV_VertexID) {
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    OceanVertOut o;
    o.pos = float4(p, 0.0, 1.0);
    o.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}
float3 euv_ocean_aces(float3 hdr) {
    float3 num = hdr * (2.51 * hdr + 0.03);
    float3 den = hdr * (2.43 * hdr + 0.59) + 0.14;
    return saturate(num / max(den, float3(0.0001, 0.0001, 0.0001)));
}
float3 euv_ocean_srgb(float3 c) {
    float3 cl = saturate(c);
    float3 lo = cl * 12.92;
    float3 hi = 1.055 * pow(cl, 1.0 / 2.4) - 0.055;
    return (cl <= 0.0031308) ? lo : hi;
}
float4 euv_ocean_fragment(OceanVertOut i) : SV_Target {
    float3 sun_dir = normalize(sun_dir_horizon.xyz);
    float3 ray = normalize(float3((i.uv.x - 0.5) * 2.0, (sun_dir_horizon.w - i.uv.y) * 2.0, 1.62));
    float3 col = (ray.y >= 0.0) ? lerp(float3(0.76, 0.88, 0.98), float3(0.09, 0.36, 0.96), smoothstep(0.0, 0.62, ray.y)) : float3(0.006, 0.12, 0.20);
    return float4(euv_ocean_srgb(euv_ocean_aces(col)), 1.0);
}
"#;
/// Unified hardware GPU Ocean + Origami Boat and Instanced 3D PBR Open-World Apple Metal (MSL) shader suite.
#[cfg(target_arch = "wasm32")]
pub const MSL_GPU_SCENE_SHADER: &str = "";
/// Unified hardware GPU Ocean + Origami Boat and Instanced 3D PBR Open-World Apple Metal (MSL) shader suite.
#[cfg(not(target_arch = "wasm32"))]
pub const MSL_GPU_SCENE_SHADER: &str = r#"#include <metal_stdlib>
using namespace metal;
struct GpuOceanUniform {
    float4 time_agit_hor_aspect;
    float4 roll_boat_uv;
    float4 sun_dir_wake;
    float4 view_dims;
};
struct GpuOceanOut {
    float4 pos [[position]];
    float2 uv;
};
struct GpuBoatVert {
    float4 pos_ndc;
    float4 color;
};
struct GpuBoatOut {
    float4 pos [[position]];
    float4 color;
};
struct GpuWorld3dUniform {
    float4x4 view_proj;
    float4 camera_pos;
    float4 sun_dir_fog;
    float4 sun_color_ambient;
    float4 sky_horizon_tod;
    float4 sky_zenith_aspect;
};
struct GpuWorld3dVert {
    float4 position;
    float4 normal;
    float4 color_submat;
};
struct GpuWorld3dInst {
    float4x4 model;
    float4 albedo_metallic;
    float4 emissive_roughness;
};
struct GpuWorld3dOut {
    float4 pos [[position]];
    float3 world_pos;
    float3 world_normal;
    float4 base_metallic;
    float4 emissive_rough;
    float submat_mode;
    float detail_mode;
};
static inline float3 euv_scene_aces(float3 hdr) {
    float3 safe_hdr = select(float3(0.0), hdr, isfinite(hdr));
    float3 x = clamp(safe_hdr, float3(0.0), float3(64.0));
    float3 num = x * (2.51 * x + 0.03);
    float3 den = x * (2.43 * x + 0.59) + 0.14;
    float3 cl = clamp(num / max(den, float3(0.0001)), float3(0.0), float3(1.0));
    return select(1.055 * pow(cl, float3(1.0 / 2.4)) - 0.055, cl * 12.92, cl <= float3(0.0031308));
}
static inline float euv_hash_i2(int2 cell) {
    uint n = as_type<uint>(cell.x) * 374761393u + as_type<uint>(cell.y) * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    return float(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
}
static inline float euv_scene_hash(float2 p) {
    return euv_hash_i2(int2(floor(p)));
}
static inline float euv_scene_noise(float2 p) {
    float2 fl = floor(p);
    float2 f = p - fl;
    float2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    int2 i = int2(fl);
    uint4 ux = uint4(as_type<uint>(i.x), as_type<uint>(i.x + 1), as_type<uint>(i.x), as_type<uint>(i.x + 1));
    uint4 uy = uint4(as_type<uint>(i.y), as_type<uint>(i.y), as_type<uint>(i.y + 1), as_type<uint>(i.y + 1));
    uint4 n = ux * 374761393u + uy * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    float4 h = float4(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
    float2 m = mix(h.xz, h.yw, u.x);
    return mix(m.x, m.y, u.y);
}
static inline float2 euv_scene_noise_grad(float2 p) {
    float2 fl = floor(p);
    float2 f = p - fl;
    float2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    float2 o = f - float2(1.0);
    float2 du = 30.0 * f * f * o * o;
    int2 i = int2(fl);
    uint4 ux = uint4(as_type<uint>(i.x), as_type<uint>(i.x + 1), as_type<uint>(i.x), as_type<uint>(i.x + 1));
    uint4 uy = uint4(as_type<uint>(i.y), as_type<uint>(i.y), as_type<uint>(i.y + 1), as_type<uint>(i.y + 1));
    uint4 n = ux * 374761393u + uy * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    float4 h = float4(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
    float dx = du.x * ((h.y - h.x) * (1.0 - u.y) + (h.w - h.z) * u.y);
    float dy = du.y * ((h.z - h.x) * (1.0 - u.x) + (h.w - h.y) * u.x);
    return float2(dx, dy);
}
static inline float euv_cloud_fbm(float2 p, int octs) {
    float val = 0.0;
    float amp = 0.52;
    float norm = 0.0;
    float2 q = p;
    for (int i = 0; i < octs; ++i) {
        val += euv_scene_noise(q) * amp;
        norm += amp;
        q = float2(q.x * 1.68 - q.y * 0.52 + 13.7, q.x * 0.52 + q.y * 1.68 + 7.3);
        amp *= 0.50;
    }
    return (norm > 0.0) ? clamp(val / norm, 0.0, 1.0) : 0.0;
}
static inline float2 euv_coastal_island_h(float ax) {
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
    return float2(far_h, near_h);
}
static inline float2 euv_coastal_island_h_filtered(float ax, float d_ax) {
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
        float nyq_46 = d_ax * 46.0 * 1.15;
        float aa_46 = exp(-0.5 * nyq_46 * nyq_46);
        float nyq_95 = d_ax * 95.0 * 1.15;
        float aa_95 = exp(-0.5 * nyq_95 * nyq_95);
        float near_r = max(
            0.048 * exp(-dr_n * dr_n) * (0.66 + 0.22 * sin(ax * 15.0 - 1.1) + 0.12 * cos(ax * 31.0 + 0.5)),
            0.0265 * exp(-db_n * db_n) * (0.90 + 0.10 * aa_46 * cos(ax * 46.0))
        );
        float islet = 0.013 * exp(-di_n * di_n) * (0.78 + 0.22 * aa_95 * cos(ax * 95.0));
        near_h = max(near_h, max(near_r, islet));
    }
    return float2(far_h, near_h);
}
static inline float euv_ocean_swell_h(float2 wp, float sim_time, float agitation) {
    const float INV_TAU = 0.15915494;
    const float TAU = 6.283185307;
    const float4 sw[2] = {
        float4( 0.2756,  0.9613, 0.18, 0.380),
        float4(-0.4067,  0.9135, 0.32, 0.250)
    };
    const float sp[2] = { 1.329, 1.772 };
    const float gq[2] = { 0.74, 0.68 };
    float q_scale = 1.0 / (1.0 + max(agitation - 1.0, 0.0) * 0.68);
    float2 u = wp;
    for (int i = 0; i < 2; ++i) {
        float ph = (fract(dot(wp, sw[i].xy) * sw[i].z * INV_TAU) + fract(sim_time * sp[i] * INV_TAU)) * TAU;
        u -= sw[i].xy * (gq[i] * q_scale * sw[i].w * agitation * cos(ph));
    }
    float set_ph = (fract(dot(wp, float2(0.2756, 0.9613)) * 0.095 * INV_TAU) + fract(sim_time * 0.186 * INV_TAU)) * TAU;
    float swell_set = 0.80 + 0.30 * sin(set_ph);
    float h = 0.0;
    for (int i = 0; i < 2; ++i) {
        float ph = (fract(dot(u, sw[i].xy) * sw[i].z * INV_TAU) + fract(sim_time * sp[i] * INV_TAU)) * TAU;
        float s = sin(ph);
        float amp = sw[i].w * agitation * swell_set;
        float ka = min(sw[i].z * amp, 0.40);
        h += amp * (s + 0.35 * ka * (s * s - 0.5));
    }
    return h;
}
static inline float euv_seabed_caustics(float2 p, float sim_time) {
    float2 u1 = p * 0.62 + float2(sim_time * 0.18, -sim_time * 0.12);
    float2 u2 = p * 0.86 + float2(-sim_time * 0.14, sim_time * 0.21);
    float w1 = abs(sin(u1.x * 2.1 + cos(u1.y * 1.9 + sim_time * 0.9)));
    float w2 = abs(sin(u2.y * 2.3 - cos(u2.x * 2.0 - sim_time * 0.8)));
    float c = pow(clamp(1.0 - min(w1, w2), 0.0, 1.0), 4.0);
    return c * 0.72 + (1.0 - abs(w1 - w2)) * 0.28;
}
static inline float4 euv_ocean_sky_dome_rgba(float3 ray, float3 sun_dir, float sim_time, bool high_detail) {
    float ry = max(ray.y, 0.0);
    float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
    float sp2 = sdot * sdot;
    float sp4 = sp2 * sp2;
    float sp16 = sp4 * sp4 * sp4 * sp4;
    float sp64 = sp16 * sp16 * sp16 * sp16;
    float rxz2 = dot(ray.xz, ray.xz);
    float2 ray_az = (rxz2 > 1.0e-6) ? (ray.xz * rsqrt(rxz2)) : float2(0.0, 1.0);
    float sxz2 = dot(sun_dir.xz, sun_dir.xz);
    float2 sun_az = (sxz2 > 1.0e-6) ? (sun_dir.xz * rsqrt(sxz2)) : float2(0.0, 1.0);
    float az = clamp(dot(ray_az, sun_az), 0.0, 1.0);
    float az2 = az * az;
    float sun_az_glow = az2 * az2;
    float horiz_band = exp(-ry * 7.5);
    float warm_scale = high_detail ? 1.0 : 0.16;
    float tight_scale = high_detail ? 1.0 : 0.0;
    float3 horiz_mist = (high_detail ? float3(0.50, 0.52, 0.53) : float3(0.07, 0.14, 0.56))
        + float3(0.36, 0.22, 0.07) * (sun_az_glow * (0.45 + 0.55 * horiz_band) * warm_scale)
        + float3(0.50, 0.38, 0.22) * (sp16 * tight_scale)
        + float3(1.10, 0.96, 0.72) * (sp64 * tight_scale);
    float3 mid_sky = high_detail ? float3(0.092, 0.142, 0.190) : float3(0.014, 0.068, 0.480);
    float3 zenith = high_detail ? float3(0.040, 0.082, 0.132) : float3(0.006, 0.036, 0.350);
    float sky_t1 = smoothstep(0.0, 0.10, ry);
    float sky_t2 = smoothstep(0.08, 0.34, ry);
    float3 base_sky = mix(mix(horiz_mist, mid_sky, sky_t1), zenith, sky_t2);
    base_sky += float3(0.24, 0.20, 0.14) * (sp4 * (0.30 + 0.70 * horiz_band) * warm_scale);
    if (high_detail) {
        float ray_ang = (ray.x - sun_dir.x) / (ry + 0.11);
        float fan_a = sin(ray_ang * 3.6 + sim_time * 0.04) * 0.5 + 0.5;
        float fan_b = sin(ray_ang * 7.8 - 1.1) * 0.5 + 0.5;
        float shafts = clamp(fan_a * 0.62 + fan_b * 0.38, 0.0, 1.0);
        float crepuscular = shafts * shafts * sun_az_glow * exp(-ry * 4.8) * 0.14;
        base_sky += float3(1.12, 0.92, 0.66) * crepuscular;
    }
    float horiz_clear = smoothstep(0.014, 0.115, ry);
    float cloud_alpha = 0.0;
    if (horiz_clear > 0.001) {
        float t_shell = (sqrt(ry * ry + 0.08) - ry) * 25.0;
        float2 base_c = ray.xz * (t_shell * 0.46) + float2(sim_time * 0.010, -sim_time * 0.006);
        float warp_a = euv_scene_noise(base_c * 0.48 + float2(3.1, -1.4));
        float warp_b = high_detail ? euv_scene_noise(base_c * 1.35 + float2(-2.3, 5.7)) : 0.5;
        float2 c_uv = base_c + float2((warp_a - 0.5) * 0.72 + (warp_b - 0.5) * 0.24, (warp_a - 0.5) * 0.72 - (warp_b - 0.5) * 0.24);
        float cloud_raw = euv_cloud_fbm(c_uv, high_detail ? 4 : 2);
        float puff_a = high_detail ? (euv_scene_noise(c_uv * 2.4 + float2(8.4, -3.9)) - 0.5) : 0.0;
        float puff_b = high_detail ? (euv_scene_noise(c_uv * 5.2 + float2(1.9, -2.6)) - 0.5) : 0.0;
        float puff_c = high_detail ? (euv_scene_noise(c_uv * 9.4 + float2(-4.1, 6.2)) - 0.5) : 0.0;
        float cloud_field = clamp(cloud_raw + puff_a * 0.22 + puff_b * 0.14 + puff_c * 0.06, 0.0, 1.0);
        float clearing = sun_az_glow * exp(-ry * 5.5) * 0.22;
        float cloud_cov = smoothstep(0.47, 0.78, cloud_field - clearing);
        float light_sample = high_detail ? euv_cloud_fbm(c_uv + float2(sun_dir.x * 0.24, sun_dir.z * 0.18), 4) : (cloud_raw * 0.96);
        float dir_lit = clamp((cloud_raw - light_sample) * 3.2 + 0.44, 0.0, 1.0);
        float sun_lit_top = clamp(dir_lit * (0.38 + 0.62 * cloud_cov) + 0.16 * smoothstep(0.10, 0.42, ry) * cloud_cov, 0.0, 1.0);
        float silver_gold = cloud_cov * (1.0 - cloud_cov * 0.65) * sp16 * (0.35 + 0.65 * dir_lit);
        float3 cloud_shadow = high_detail ? float3(0.15, 0.18, 0.24) : float3(0.036, 0.052, 0.082);
        float3 cloud_bright = high_detail ? float3(0.88, 0.86, 0.82) : float3(0.28, 0.30, 0.34);
        float3 cloud_col = mix(cloud_shadow, cloud_bright, sun_lit_top);
        cloud_col += float3(0.85, 0.72, 0.48) * (silver_gold * warm_scale);
        float dist_aerial = smoothstep(0.02, 0.22, ry);
        cloud_col = mix(horiz_mist, cloud_col, dist_aerial);
        float zenith_fade = 1.0 - 0.72 * smoothstep(0.16, 0.32, ry);
        cloud_alpha = clamp(cloud_cov * 0.82 * horiz_clear * zenith_fade, 0.0, 0.84);
        base_sky = mix(base_sky, cloud_col, cloud_alpha);
    }
    return float4(base_sky, cloud_alpha);
}
static inline float3 euv_ocean_sky(float3 ray, float3 sun_dir, float sim_time, bool high_detail) {
    float4 dome = euv_ocean_sky_dome_rgba(ray, sun_dir, sim_time, high_detail);
    float3 base_sky = dome.rgb;
    if (high_detail) {
        float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
        float disk = smoothstep(0.99910, 0.99968, sdot);
        float sun_trans = 1.0 - dome.a * 0.45;
        float corona_inner = exp(-(1.0 - sdot) * 420.0);
        float corona_outer = exp(-(1.0 - sdot) * 42.0);
        base_sky += (float3(4.6, 3.95, 2.95) * disk + float3(1.35, 1.02, 0.60) * corona_inner + float3(0.32, 0.24, 0.13) * corona_outer) * sun_trans;
    }
    return base_sky;
}
static inline float4 euv_sample_sky_lut(texture2d<float> sky_tex, float3 ray) {
    constexpr sampler s_sky(s_address::repeat, t_address::clamp_to_edge, filter::linear);
    float ry = clamp(ray.y, 0.0, 1.0);
    float rxz2 = dot(ray.xz, ray.xz);
    float phi = (rxz2 > 1.0e-6) ? atan2(ray.x, ray.z) : 0.0;
    float u = phi * 0.15915494 + 0.5;
    float v = clamp(sqrt(ry), 0.5 / 192.0, 1.0 - 0.5 / 192.0);
    float4 s = sky_tex.sample(s_sky, float2(u, v), level(0.0));
    return float4(s.rgb * s.rgb * 4.0, s.a);
}
static inline float3 euv_coastal_horizon(
    float3 base_sky,
    float3 ray,
    float3 sun_dir,
    float sim_time,
    float d_rx,
    float d_ry
) {
    float ry = ray.y;
    if (ry >= 0.095 || ray.z <= 0.15) {
        return base_sky;
    }
    float inv_rz = 1.0 / max(ray.z, 0.25);
    float ax = ray.x * inv_rz;
    float d_ax = d_rx * inv_rz;
    float2 ih = euv_coastal_island_h_filtered(ax, d_ax);
    float far_h = ih.x;
    float near_h = ih.y;
    float aa_y = max(d_ry * 1.50, 0.0014);
    float aa_x = max(d_ax * 1.50, 0.0014);
    float waterline_aa = smoothstep(0.0, max(d_ry * 4.2, 0.0036), ry);
    float3 horiz_mist = mix(float3(0.50, 0.52, 0.53), base_sky, 0.55);
    float3 col = base_sky;
    if (max(far_h, near_h) > 0.002 && ry < max(far_h, near_h) + aa_y * 6.0) {
        float eps = 0.004;
        float2 ih_p = euv_coastal_island_h_filtered(ax + eps, d_ax);
        float2 ih_m = euv_coastal_island_h_filtered(ax - eps, d_ax);
        float far_dh = (ih_p.x - ih_m.x) * (0.5 / eps);
        float near_dh = (ih_p.y - ih_m.y) * (0.5 / eps);
        float far_edge_aa = max(length(float2(d_ry, far_dh * d_ax)) * 1.55, aa_y);
        float near_edge_aa = max(length(float2(d_ry, near_dh * d_ax)) * 1.55, aa_y);
        if (far_h > 0.002 && ry < far_h + far_edge_aa * 2.0) {
            float far_mask = (1.0 - smoothstep(far_h - far_edge_aa, far_h + far_edge_aa, ry)) * waterline_aa;
            float far_slope = clamp(far_dh * 0.34, -1.0, 1.0);
            float far_sun = clamp(0.50 + far_slope * 0.45, 0.15, 1.0);
            float3 far_col = mix(float3(0.06, 0.09, 0.14), float3(0.14, 0.17, 0.22), far_sun);
            float far_haze = 0.62 - 0.16 * smoothstep(0.0, 0.07, ry);
            far_col = mix(far_col, horiz_mist, far_haze);
            col = mix(col, far_col, far_mask);
        }
        if (near_h > 0.002 && ry < near_h + near_edge_aa * 2.0) {
            float near_mask = (1.0 - smoothstep(near_h - near_edge_aa, near_h + near_edge_aa, ry)) * waterline_aa;
            float near_slope = clamp(near_dh * 0.38, -1.0, 1.0);
            float sun_side = clamp(0.50 + near_slope * 0.48, 0.12, 1.0);
            float cliff_band = smoothstep(0.003, 0.014, ry);
            float ridge_tex = 0.85 + 0.15 * sin(ax * 76.0 + ry * 155.0);
            float3 beach_sand = float3(0.14, 0.18, 0.23);
            float3 cliff_warm = float3(0.14, 0.16, 0.18) * ridge_tex;
            float3 cliff_cool = float3(0.05, 0.08, 0.11) * ridge_tex;
            float3 land_col = mix(beach_sand, mix(cliff_cool, cliff_warm, sun_side), cliff_band);
            float surf_line = (1.0 - smoothstep(0.0005, max(0.0040, d_ry * 3.0), ry)) * 0.18 * waterline_aa;
            land_col = mix(land_col, float3(0.34, 0.40, 0.46), surf_line);
            float near_haze = 0.42 - 0.12 * smoothstep(0.0, 0.048, ry);
            land_col = mix(land_col, horiz_mist, near_haze);
            col = mix(col, land_col, near_mask);
        }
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
            float3 lh_col = mix(float3(0.92, 0.93, 0.94), float3(0.76, 0.14, 0.11), clamp(red_band, 0.0, 1.0)) * sun_f;
            lh_col = mix(lh_col, horiz_mist, 0.14);
            col = mix(col, lh_col, tower_m);
        }
        float2 b_off = float2((ax - lh_ax) * 1.15, ry - 0.0495);
        float b_d2 = dot(b_off, b_off);
        float pulse = 0.80 + 0.25 * sin(sim_time * 2.2);
        float beacon_core = exp(-b_d2 * 48000.0);
        float beacon_halo = exp(-b_d2 * 8000.0);
        col += (float3(2.6, 2.05, 0.95) * beacon_core + float3(0.90, 0.66, 0.28) * beacon_halo) * pulse;
    }
    return col;
}
vertex GpuOceanOut euv_scene_ocean_vert(uint vid [[vertex_id]]) {
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    GpuOceanOut out;
    out.pos = float4(p, 0.0, 1.0);
    out.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}
fragment float4 euv_scene_ocean_sky_bake_frag(
    GpuOceanOut in [[stage_in]],
    constant GpuOceanUniform& u [[buffer(0)]]
) {
    const float TAU = 6.283185307;
    float sim_time = u.time_agit_hor_aspect.x;
    float3 sun_dir = normalize(u.sun_dir_wake.xyz);
    float phi = (in.uv.x - 0.5) * TAU;
    float v = clamp(in.uv.y, 0.0, 1.0);
    float ry = v * v;
    float cos_el = sqrt(max(1.0 - ry * ry, 0.0));
    float cp;
    float sp = sincos(phi, cp);
    float3 ray = float3(sp * cos_el, ry, cp * cos_el);
    float4 dome = euv_ocean_sky_dome_rgba(ray, sun_dir, sim_time, true);
    float3 enc = sqrt(clamp(dome.rgb * 0.25, float3(0.0), float3(1.0)));
    return float4(enc, clamp(dome.a, 0.0, 1.0));
}
fragment float4 euv_scene_ocean_frag(
    GpuOceanOut in [[stage_in]],
    constant GpuOceanUniform& u [[buffer(0)]],
    texture2d<float> wake_tex [[texture(0)]],
    texture2d<float> sky_tex [[texture(1)]]
) {
    constexpr sampler s_lin(address::clamp_to_edge, filter::linear);
    const float INV_TAU = 0.15915494;
    const float TAU = 6.283185307;
    float sim_time = u.time_agit_hor_aspect.x;
    float agitation = max(u.time_agit_hor_aspect.y, 1.0);
    float horizon_v = u.time_agit_hor_aspect.z;
    float aspect = max(u.time_agit_hor_aspect.w, 0.25);
    float roll_cos = u.roll_boat_uv.x;
    float roll_sin = u.roll_boat_uv.y;
    float2 boat_uv = u.roll_boat_uv.zw;
    float3 sun_dir = normalize(u.sun_dir_wake.xyz);
    float sxz2 = dot(sun_dir.xz, sun_dir.xz);
    float2 sun_az_dir = (sxz2 > 1.0e-6) ? (sun_dir.xz * rsqrt(sxz2)) : float2(0.0, 1.0);
    float wake_active = u.sun_dir_wake.w;
    bool use_sky_lut = (sky_tex.get_width() > 4u);
    float raw_dx = (in.uv.x - 0.5) * 2.0 * aspect;
    float raw_dy = (horizon_v - in.uv.y) * 2.0;
    float rx_u = raw_dx * roll_cos + raw_dy * roll_sin;
    float ry_u = -raw_dx * roll_sin + raw_dy * roll_cos;
    float3 ray_u = float3(rx_u, ry_u, 1.62);
    float inv_rlen = rsqrt(dot(ray_u, ray_u));
    float3 ray = ray_u * inv_rlen;
    float inv_res_y = (u.view_dims.y > 0.5) ? u.view_dims.w : max(abs(dfdy(in.uv.y)), 1.0 / 16384.0);
    float roll_span_mult = abs(roll_cos) + abs(roll_sin);
    float d_ry = (2.0 * inv_res_y) * inv_rlen * max(1.0 - ray.y * ray.y, 0.15) * roll_span_mult;
    float d_rx = (2.0 * inv_res_y) * inv_rlen * roll_span_mult;
    float3 hdr;
    if (ray.y >= 0.0) {
        float sm_sky = smoothstep(0.12, 0.88, clamp((agitation - 1.0) / 0.85, 0.0, 1.0));
        if (use_sky_lut) {
            float4 sky_s = euv_sample_sky_lut(sky_tex, ray);
            float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
            float disk = smoothstep(0.99910, 0.99968, sdot);
            float sun_trans = 1.0 - sky_s.a * 0.45;
            float corona_inner = exp(-(1.0 - sdot) * 420.0);
            float corona_outer = exp(-(1.0 - sdot) * 42.0);
            hdr = (sky_s.rgb + (float3(4.6, 3.95, 2.95) * disk + float3(1.35, 1.02, 0.60) * corona_inner + float3(0.32, 0.24, 0.13) * corona_outer) * sun_trans * (1.0 - 0.78 * sm_sky)) * float3(1.0 - 0.68 * sm_sky, 1.0 - 0.64 * sm_sky, 1.0 - 0.50 * sm_sky);
        } else {
            float4 dome_s = euv_ocean_sky_dome_rgba(ray, sun_dir, sim_time, true);
            float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
            float disk = smoothstep(0.99910, 0.99968, sdot);
            float sun_trans = 1.0 - dome_s.a * 0.45;
            float corona_inner = exp(-(1.0 - sdot) * 420.0);
            float corona_outer = exp(-(1.0 - sdot) * 42.0);
            hdr = (dome_s.rgb + (float3(4.6, 3.95, 2.95) * disk + float3(1.35, 1.02, 0.60) * corona_inner + float3(0.32, 0.24, 0.13) * corona_outer) * sun_trans * (1.0 - 0.78 * sm_sky)) * float3(1.0 - 0.68 * sm_sky, 1.0 - 0.64 * sm_sky, 1.0 - 0.50 * sm_sky);
        }
        hdr = euv_coastal_horizon(hdr, ray, sun_dir, sim_time, d_rx, d_ry);
    } else {
        float storm_t = clamp((agitation - 1.0) / 0.85, 0.0, 1.0);
        float storm_mood = smoothstep(0.12, 0.88, storm_t);
        float3 storm_sky_mul = float3(1.0 - 0.68 * storm_mood, 1.0 - 0.64 * storm_mood, 1.0 - 0.50 * storm_mood);
        float neg_ry_true = max(-ray.y, 1.0e-4);
        float dist_true = 1.95 / neg_ry_true;
        float dist = min(dist_true, 600.0);
        float horiz_blend = exp(-neg_ry_true * 42.0);
        float dist_haze = 1.0 - exp(-dist * 0.0028);
        float pixel_hor_aa = 1.0 - smoothstep(d_ry * 0.5, d_ry * 3.2, neg_ry_true);
        float atm_mix = clamp(max(max(horiz_blend, dist_haze), pixel_hor_aa), 0.0, 1.0);
        float atm_w = clamp((atm_mix - 0.002) * (1.0 / 0.998), 0.0, 1.0);
        if (atm_w >= 0.996) {
            float3 h_ray = normalize(float3(ray.x, max(0.0005, d_ry * 0.5), ray.z));
            if (use_sky_lut) {
                float4 h_sky = euv_sample_sky_lut(sky_tex, h_ray);
                float h_sdot = clamp(dot(h_ray, sun_dir), 0.0, 1.0);
                float h_disk = smoothstep(0.99910, 0.99968, h_sdot);
                float h_trans = 1.0 - h_sky.a * 0.45;
                float h_ci = exp(-(1.0 - h_sdot) * 420.0);
                float h_co = exp(-(1.0 - h_sdot) * 42.0);
                hdr = (h_sky.rgb + (float3(4.6, 3.95, 2.95) * h_disk + float3(1.35, 1.02, 0.60) * h_ci + float3(0.32, 0.24, 0.13) * h_co) * h_trans * (1.0 - 0.35 * storm_mood)) * storm_sky_mul;
            } else {
                hdr = euv_ocean_sky(h_ray, sun_dir, sim_time, true) * storm_sky_mul;
            }
        } else {
        float px_span_z = dist_true * (d_ry / neg_ry_true);
        float px_span_x = dist_true * d_rx;
        float px_span = max(px_span_z, px_span_x);
        float rip_span = max(px_span_x, px_span * 0.34);
        float2 wp0 = ray.xz * dist;
        if (dist_true < 24.0) {
            float p_fade2 = (1.0 - smoothstep(5.0, 24.0, dist_true)) * (0.12 + 0.56 * storm_t);
            float h_bound = min(0.72 * agitation, 1.60) * p_fade2;
            float t_base_lo = max((1.95 - h_bound) / neg_ry_true, 0.40);
            float t_base_hi = min((1.95 + h_bound) / neg_ry_true, 96.0);
            float t_lo = t_base_lo;
            float t_hi = t_base_hi;
            float f_lo = 0.0;
            float f_hi = 0.0;
            float t_prev = t_base_lo;
            float f_prev = (1.95 + ray.y * t_base_lo) - euv_ocean_swell_h(ray.xz * t_base_lo, sim_time, agitation) * p_fade2;
            bool rm_hit = (f_prev <= 0.0);
            if (rm_hit) {
                t_hi = t_base_lo;
                f_hi = f_prev;
            } else {
                for (int raymarch_step = 1; raymarch_step <= 8; ++raymarch_step) {
                    float frac_rm = float(raymarch_step) * 0.125;
                    float t_cur = mix(t_base_lo, t_base_hi, frac_rm);
                    float f_cur = (1.95 + ray.y * t_cur) - euv_ocean_swell_h(ray.xz * t_cur, sim_time, agitation) * p_fade2;
                    if (f_cur <= 0.0) {
                        t_lo = t_prev;
                        t_hi = t_cur;
                        f_lo = f_prev;
                        f_hi = f_cur;
                        rm_hit = true;
                        break;
                    }
                    t_prev = t_cur;
                    f_prev = f_cur;
                }
            }
            if (rm_hit) {
                for (int refine = 0; refine < 2; ++refine) {
                    float t_mid = 0.5 * (t_lo + t_hi);
                    float f_mid = (1.95 + ray.y * t_mid) - euv_ocean_swell_h(ray.xz * t_mid, sim_time, agitation) * p_fade2;
                    if (f_mid <= 0.0) {
                        t_hi = t_mid;
                        f_hi = f_mid;
                    } else {
                        t_lo = t_mid;
                        f_lo = f_mid;
                    }
                }
                float sec_w = clamp(f_lo / max(f_lo - f_hi, 1.0e-5), 0.0, 1.0);
                float t_hit = mix(t_lo, t_hi, sec_w);
                dist = clamp(mix(dist, t_hit, p_fade2), 0.45, 600.0);
                wp0 = ray.xz * dist;
            }
        }
        float set_ph = (fract(dot(wp0, float2(0.2756, 0.9613)) * 0.095 * INV_TAU) + fract(sim_time * 0.186 * INV_TAU)) * TAU;
        float swell_set = 0.80 + 0.30 * sin(set_ph);
        const float4 waves[8] = {
            float4( 0.2756,  0.9613, 0.18, 0.3800),
            float4(-0.4067,  0.9135, 0.32, 0.2500),
            float4( 0.6947,  0.7193, 0.56, 0.1550),
            float4(-0.7431,  0.6691, 0.96, 0.0880),
            float4( 0.9272,  0.3746, 1.64, 0.0420),
            float4(-0.9272,  0.3746, 2.80, 0.0190),
            float4( 0.9703, -0.2419, 4.78, 0.0085),
            float4(-0.9613, -0.2756, 8.15, 0.0038)
        };
        const float speeds[8] = { 1.329, 1.772, 2.344, 3.069, 4.011, 5.241, 6.848, 8.944 };
        const float gerstner_q[8] = { 0.74, 0.68, 0.60, 0.50, 0.40, 0.32, 0.24, 0.18 };
        const float tail_rms[8] = { 0.0035934, 0.0031256, 0.0024856, 0.0017322, 0.0010185, 0.0005440, 0.0002610, 0.0000959 };
        float frxz2 = dot(ray.xz, ray.xz);
        float2 fwd_xz = (frxz2 > 1.0e-6) ? (ray.xz * rsqrt(frxz2)) : float2(0.0, 1.0);
        float2 right_xz = float2(fwd_xz.y, -fwd_xz.x);
        float q_scale = 1.0 / (1.0 + max(agitation - 1.0, 0.0) * 0.68);
        float ag_cap = min(agitation, 1.45);
        float ag_cap_sq = ag_cap * ag_cap;
        float min_span = px_span_z * 0.52;
        float2 wp = wp0;
        for (int wi = 0; wi < 4; ++wi) {
            float freq = waves[wi].z;
            float nq = freq * min_span * 1.95;
            if (nq >= 4.5) {
                break;
            }
            float aa_inv = exp(-0.5 * nq * nq);
            float ph_i = (fract(dot(wp0, waves[wi].xy) * freq * INV_TAU) + fract(sim_time * speeds[wi] * INV_TAU)) * TAU;
            wp -= waves[wi].xy * (gerstner_q[wi] * q_scale * waves[wi].w * agitation * cos(ph_i) * aa_inv);
        }
        float h = 0.0;
        float2 grad_raw = float2(0.0);
        float j_xx = 1.0;
        float j_zz = 1.0;
        float j_xz = 0.0;
        float normal_var = 0.0007;
        for (int wi = 0; wi < 8; ++wi) {
            float freq = waves[wi].z;
            if (freq * min_span * 1.95 >= 4.5) {
                normal_var += tail_rms[wi] * ag_cap_sq;
                break;
            }
            float2 wdir = waves[wi].xy;
            float group_k = (wi < 3) ? swell_set : 1.0;
            float amp = waves[wi].w * agitation * group_k;
            float w_span = max(max(abs(dot(wdir, fwd_xz)) * px_span_z, abs(dot(wdir, right_xz)) * px_span_x), min_span);
            float nyq = freq * w_span * 1.95;
            float aa_w = (nyq < 4.5) ? exp(-0.5 * nyq * nyq) : 0.0;
            float rms_s = waves[wi].w * ag_cap * freq;
            normal_var += 0.10 * rms_s * rms_s * (1.0 - aa_w * aa_w);
            if (aa_w > 0.0005) {
                float t_ph = fract(sim_time * speeds[wi] * INV_TAU);
                float s_ph = fract(dot(wp, wdir) * freq * INV_TAU);
                float ph = (s_ph + t_ph) * TAU;
                float cp;
                float sp = sincos(ph, cp);
                float amp_aa = amp * aa_w;
                float ka = min(freq * amp_aa, 0.40);
                h += amp_aa * (sp + 0.35 * ka * (sp * sp - 0.5));
                float slope = amp_aa * freq * cp * (1.0 + 0.70 * ka * sp);
                grad_raw += wdir * slope;
                float qka_s = min(gerstner_q[wi] * q_scale * amp_aa * freq, 0.28) * sp;
                j_xx -= qka_s * wdir.x * wdir.x;
                j_zz -= qka_s * wdir.y * wdir.y;
                j_xz -= qka_s * wdir.x * wdir.y;
                float curv = amp_aa * freq * freq * w_span;
                normal_var += min(curv * curv * 0.16, 0.045);
            }
        }
        float jac_raw = j_xx * j_zz - j_xz * j_xz;
        float jac = max(jac_raw, 0.45);
        float inv_jac = 1.0 / jac;
        float2 grad = float2(grad_raw.x * j_zz - grad_raw.y * j_xz, grad_raw.y * j_xx - grad_raw.x * j_xz) * inv_jac;
        float break_j = clamp(1.0 - jac_raw, 0.0, 1.0);
        float cap_span = max(px_span_x, px_span_z * 0.85);
        float2 cap_drift = float2(sim_time * 0.2756, sim_time * 0.9613);
        float cap_nyq0 = cap_span * (1.35 * 1.45);
        float cap_aa0 = (cap_nyq0 < 4.5) ? exp(-0.5 * cap_nyq0 * cap_nyq0) : 0.0;
        normal_var += 0.0018 * (1.0 - cap_aa0 * cap_aa0) * ag_cap;
        if (cap_aa0 > 0.001) {
            float sc0 = cap_aa0 * (0.82 + 0.28 * ag_cap);
            float2 r0_uv = float2(wp.x * 0.82 - wp.y * 0.57, wp.x * 0.57 + wp.y * 0.82) * 1.35 + cap_drift * 0.18;
            float2 cg = euv_scene_noise_grad(r0_uv);
            grad += float2(cg.x * 0.82 + cg.y * 0.57, -cg.x * 0.57 + cg.y * 0.82) * (0.080 * sc0);
            float cap0_curv = 0.048 * 2.8 * cap_aa0 * ag_cap * cap_span;
            normal_var += min(cap0_curv * cap0_curv * 0.20, 0.022);
        }
        float cap_nyq1 = cap_span * (6.2 * 2.15);
        float cap_aa1 = (cap_nyq1 < 4.5) ? exp(-0.5 * cap_nyq1 * cap_nyq1) : 0.0;
        normal_var += 0.0022 * (1.0 - cap_aa1 * cap_aa1) * ag_cap;
        if (cap_aa1 > 0.001) {
            float wind_gust = 0.46 + 0.78 * smoothstep(0.24, 0.78, euv_scene_noise(wp * 0.14 + cap_drift * 0.22));
            float crest_exp = 0.62 + 0.55 * smoothstep(-0.38, 0.36, h);
            float sc = cap_aa1 * wind_gust * crest_exp * ag_cap;
            float2 w_cap = wp + grad * 0.04;
            float p1a = (fract(dot(w_cap, float2( 0.3420,  0.9397)) * 11.2 * INV_TAU) + fract(sim_time * 10.487 * INV_TAU)) * TAU;
            float p1b = (fract(dot(w_cap, float2(-0.4695,  0.8829)) * 16.4 * INV_TAU) + fract(sim_time * 12.697 * INV_TAU)) * TAU;
            float p1c = (fract(dot(w_cap, float2( 0.8192,  0.5736)) * 23.8 * INV_TAU) + fract(sim_time * 15.313 * INV_TAU)) * TAU;
            float g1a = cos(p1a) * 0.0028 * sc;
            float g1b = cos(p1b) * 0.0022 * sc;
            float g1c = cos(p1c) * 0.0016 * sc;
            float2 r1_uv = float2(wp.x * 0.64 + wp.y * 0.77, -wp.x * 0.77 + wp.y * 0.64) * 4.8 + cap_drift * 0.12;
            float2 ng = euv_scene_noise_grad(r1_uv);
            float2 n_grad = float2(ng.x * 0.64 - ng.y * 0.77, ng.x * 0.77 + ng.y * 0.64) * (0.040 * sc);
            grad += float2(0.3420, 0.9397) * g1a + float2(-0.4695, 0.8829) * g1b + float2(0.8192, 0.5736) * g1c + n_grad;
            float cap_curv = 0.030 * 9.5 * cap_aa1 * ag_cap * cap_span;
            normal_var += min(cap_curv * cap_curv * 0.20, 0.028);
        }
        float cap_nyq2 = cap_span * (15.5 * 2.35);
        float cap_aa2 = (cap_nyq2 < 4.5) ? exp(-0.5 * cap_nyq2 * cap_nyq2) : 0.0;
        normal_var += 0.0012 * (1.0 - cap_aa2 * cap_aa2) * ag_cap;
        if (cap_aa2 > 0.001) {
            float sc2 = cap_aa2 * ag_cap;
            float2 r2_uv = float2(wp.x * 0.91 - wp.y * 0.41, wp.x * 0.41 + wp.y * 0.91) * 10.8 + float2(-cap_drift.x * 0.20, cap_drift.y * 0.20);
            float2 mg = euv_scene_noise_grad(r2_uv);
            grad += float2(mg.x * 0.91 + mg.y * 0.41, -mg.x * 0.41 + mg.y * 0.91) * (0.022 * sc2);
            float cap2_curv = 0.020 * 18.0 * cap_aa2 * ag_cap * cap_span;
            normal_var += min(cap2_curv * cap2_curv * 0.20, 0.020);
        }
        float wake_foam = 0.0;
        if (wake_active > 0.001 && dist < 140.0) {
            float2 wake_uv = clamp(in.uv, float2(0.5 / 96.0, 0.5 / 72.0), float2(1.0 - 0.5 / 96.0, 1.0 - 0.5 / 72.0));
            float4 wk = wake_tex.sample(s_lin, wake_uv, level(0.0));
            float2 edge_d = min(in.uv, float2(1.0) - in.uv);
            float edge_win = smoothstep(0.0, 0.045, edge_d.x) * smoothstep(0.0, 0.045, edge_d.y);
            float wake_dist_fade = 1.0 - smoothstep(95.0, 140.0, dist);
            float w_gain = clamp(wake_active, 0.0, 1.0) * edge_win * wake_dist_fade;
            float2 flow = clamp((wk.rg - float2(128.0 / 255.0)) * 4.0 * 0.42, float2(-0.36), float2(0.36)) * w_gain;
            grad += flow;
            wake_foam = wk.b * w_gain;
        }
        float boat_raw_dx = (boat_uv.x - 0.5) * 2.0 * aspect;
        float boat_raw_dy = (horizon_v - boat_uv.y) * 2.0;
        float boat_wx = (boat_raw_dx * roll_cos + boat_raw_dy * roll_sin) * (7.40 / 1.62);
        float boat_wz = 7.40;
        float boat_yaw = -0.340339 + sin(sim_time * 0.24) * 0.020;
        float by_c;
        float by_s = sincos(boat_yaw, by_c);
        float2 rel_b = wp0 - float2(boat_wx, boat_wz);
        float hull_x = rel_b.x * by_c + rel_b.y * by_s;
        float hull_z = -rel_b.x * by_s + rel_b.y * by_c;
        float hull_ell_d2 = (hull_x * (1.0 / 1.85)) * (hull_x * (1.0 / 1.85)) + (hull_z * (1.0 / 0.82)) * (hull_z * (1.0 / 0.82));
        bool in_boat_wake = (hull_x > -4.2 && hull_x < 14.5 && abs(hull_z) < 7.5 && dist < 34.0);
        if (in_boat_wake) {
            float rip_nyq = rip_span * 4.5 * 1.65;
            float rip_aa = (rip_nyq < 4.5) ? exp(-0.5 * rip_nyq * rip_nyq) : 0.0;
            if (rip_aa > 0.001) {
                float2 loc_g = float2(0.0);
                if (hull_ell_d2 > 0.42 && hull_ell_d2 < 16.0) {
                    float r_ell = sqrt(hull_ell_d2);
                    float organic_mod = 0.56 + 0.58 * euv_scene_noise(float2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80) * 1.25 + float2(-sim_time * 0.12, sim_time * 0.09));
                    float rip_env = exp(-max(r_ell - 0.90, 0.0) * 0.74) * smoothstep(0.60, 1.00, r_ell) * organic_mod * rip_aa;
                    float disp_ph = (fract(r_ell * (4.2 + 0.42 * r_ell) * INV_TAU) - fract(sim_time * 1.05 * INV_TAU)) * TAU;
                    float rip_wave = cos(disp_ph) * 0.105 * rip_env;
                    float inv_re = 1.0 / max(r_ell, 0.2);
                    loc_g += float2(hull_x * (1.0 / 1.85), hull_z * (1.0 / 0.82)) * (inv_re * rip_wave);
                    float rip_curv = 0.105 * 4.8 * rip_env * rip_span;
                    normal_var += min(rip_curv * rip_curv * 0.18, 0.018);
                }
                float kx = hull_x + 1.15;
                if (kx > 0.0 && kx < 13.5) {
                    float arm_z = 0.34 + kx * 0.3535;
                    float d_arm = abs(abs(hull_z) - arm_z);
                    float k_decay = rsqrt(1.0 + kx * 0.42);
                    float k_env = exp(-d_arm * d_arm * 8.50) * smoothstep(0.0, 0.55, kx) * exp(-kx * 0.11) * k_decay * rip_aa;
                    float k_ph = (fract((d_arm * 6.4 - kx * 1.65) * INV_TAU) - fract(sim_time * 0.95 * INV_TAU)) * TAU;
                    float k_sl = cos(k_ph) * 0.215 * k_env;
                    loc_g += float2(-0.35, clamp(hull_z * 2.4, -1.0, 1.0)) * k_sl;
                    float t_env = exp(-(hull_z * hull_z) / max(arm_z * arm_z * 0.55, 0.20)) * smoothstep(0.60, 1.7, kx) * exp(-kx * 0.20) * k_decay * rip_aa;
                    float t_ph = (fract(kx * 2.8 * INV_TAU) - fract(sim_time * 1.05 * INV_TAU)) * TAU;
                    loc_g.x += cos(t_ph) * 0.068 * t_env;
                    float k_curv = 0.215 * 6.4 * k_env * rip_span;
                    normal_var += min(k_curv * k_curv * 0.18, 0.022);
                }
                grad += float2(loc_g.x * by_c - loc_g.y * by_s, loc_g.x * by_s + loc_g.y * by_c);
            }
        }
        float2 raw_bd = float2((in.uv.x - boat_uv.x) * aspect, in.uv.y - boat_uv.y);
        float2 rot_bd = float2(raw_bd.x * roll_cos - raw_bd.y * roll_sin, raw_bd.x * roll_sin + raw_bd.y * roll_cos);
        float eff_nvar = clamp(normal_var + min(px_span * 0.014, 0.032), 0.0012, 0.095);
        float3 norm = normalize(float3(-grad.x, 1.0, -grad.y));
        float3 view_dir = -ray;
        float raw_ndv = dot(norm, view_dir);
        if (raw_ndv < 0.08) {
            float bend = smoothstep(0.08, -0.15, raw_ndv) * 0.65;
            norm = normalize(mix(norm, float3(0.0, 1.0, 0.0), bend));
        }
        float ndv = clamp(dot(norm, view_dir), 0.015, 1.0);
        float om_nv = 1.0 - ndv;
        float om_nv2 = om_nv * om_nv;
        float fresnel = clamp(0.0204 + (0.94 - min(eff_nvar * 1.6, 0.30)) * (om_nv2 * om_nv2 * om_nv), 0.020, 0.88);
        float3 refl_dir = reflect(ray, norm);
        float raw_refl_y = refl_dir.y;
        refl_dir.y = max(abs(raw_refl_y), 0.015);
        float3 refl_n = normalize(refl_dir);
        float3 sky_refl;
        if (use_sky_lut) {
            float4 rs = euv_sample_sky_lut(sky_tex, refl_n);
            float refl_blue_t = smoothstep(0.05, 0.52, refl_n.y) * (1.0 - rs.a * 0.72);
            sky_refl = rs.rgb * mix(float3(1.0), float3(1.06, 1.32, 2.05), refl_blue_t);
        } else {
            sky_refl = euv_ocean_sky(refl_n, sun_dir, sim_time, false);
        }
        float sky_occ = smoothstep(-0.26, 0.12, raw_refl_y);
        sky_refl = mix(float3(0.002, 0.018, 0.068), sky_refl, sky_occ);
        sky_refl *= float3(1.0 - 0.42 * storm_mood, 1.0 - 0.34 * storm_mood, 1.0 - 0.24 * storm_mood);
        float ax_w = ray.x / max(ray.z, 0.25);
        float isl_ref_dist_w = smoothstep(22.0, 44.0, dist);
        if (isl_ref_dist_w > 0.001 && neg_ry_true < 0.098 && atm_w < 0.94) {
            float2 ih_w = euv_coastal_island_h_filtered(ax_w + grad.x * 0.045, d_rx / max(ray.z, 0.25));
            float isl_ref_h = max(ih_w.y, ih_w.x * 0.55);
            float ref_band = (1.0 - smoothstep(0.0, isl_ref_h * 1.25 + 0.008, neg_ry_true))
                * smoothstep(0.005, 0.026, isl_ref_h)
                * smoothstep(d_ry * 1.5, d_ry * 5.0, neg_ry_true)
                * isl_ref_dist_w;
            sky_refl = mix(sky_refl, float3(0.07, 0.14, 0.21), ref_band * 0.46);
        }
        float cloud_sun_vis = 1.0;
        if (dist > 4.0 && dist < 240.0 && atm_w < 0.92) {
            float2 cs_uv = (wp0 + sun_dir.xz * 22.0) * 0.026 + float2(sim_time * 0.016, -sim_time * 0.009);
            float cs_n1 = euv_scene_noise(cs_uv);
            float cs_n2 = 0.5 + 0.5 * sin(cs_uv.x * 4.3 + cs_uv.y * 2.9 + 1.4);
            float cs_cov = smoothstep(0.45, 0.74, cs_n1 * 0.74 + cs_n2 * 0.26);
            float cs_dist = smoothstep(4.0, 14.0, dist) * exp(-dist * 0.0038)
                * (1.0 - smoothstep(160.0, 240.0, dist))
                * (1.0 - smoothstep(0.75, 0.92, atm_w));
            cloud_sun_vis = mix(1.0, 0.42, cs_cov * cs_dist);
        }
        float ndl = max(dot(norm, sun_dir), 0.0);
        float grazing_mask = smoothstep(-0.02, 0.07, raw_ndv) * smoothstep(d_ry * 2.0, d_ry * 8.5, neg_ry_true);
        float3 spec = float3(0.0);
        if (grazing_mask > 0.001 && ndl > 0.001) {
            float3 hv_raw = view_dir + sun_dir;
            float hv2 = dot(hv_raw, hv_raw);
            float3 half_vec = (hv2 > 1.0e-6) ? (hv_raw * rsqrt(hv2)) : float3(0.0, 1.0, 0.0);
            float ndh = max(dot(norm, half_vec), 0.0);
            float vdh = clamp(dot(view_dir, half_vec), 0.0, 1.0);
            float om_vh = 1.0 - vdh;
            float om_vh2 = om_vh * om_vh;
            float fresnel_h = 0.0204 + 0.9796 * (om_vh2 * om_vh2 * om_vh);
            float a1_sq = 0.0028 + eff_nvar * 0.88;
            float d1 = ndh * ndh * (a1_sq - 1.0) + 1.0;
            float ndf1 = a1_sq / max(3.14159265 * d1 * d1, 1.0e-5);
            float k1 = sqrt(a1_sq) * 0.5;
            float vis1 = 0.25 / max((ndv * (1.0 - k1) + k1) * (ndl * (1.0 - k1) + k1), 0.020);
            float a2_sq = 0.0180 + eff_nvar * 1.00;
            float d2 = ndh * ndh * (a2_sq - 1.0) + 1.0;
            float ndf2 = a2_sq / max(3.14159265 * d2 * d2, 1.0e-5);
            float k2 = sqrt(a2_sq) * 0.5;
            float vis2 = 0.25 / max((ndv * (1.0 - k2) + k2) * (ndl * (1.0 - k2) + k2), 0.042);
            float core_e = min(ndf1 * vis1 * ndl * fresnel_h, 4.2);
            float sheen_e = min(ndf2 * vis2 * ndl * fresnel_h, 0.60);
            spec = (float3(1.18, 1.24, 1.28) * (core_e * 0.48) + float3(0.66, 0.80, 0.96) * (sheen_e * 0.030)) * (0.48 + 0.52 * cloud_sun_vis) * grazing_mask * (1.0 - 0.34 * storm_mood);
        }
        float crest_thin = smoothstep(0.10, 0.56, h) * (0.42 + 0.58 * smoothstep(0.18, 0.55, break_j));
        float trough_ao = 0.04 + 0.96 * smoothstep(-0.56, 0.44, h);
        float slope_lit = clamp(0.20 + 0.80 * ndl, 0.18, 1.0);
        float3 sss_raw = -sun_dir + norm * 0.48;
        float sss2 = dot(sss_raw, sss_raw);
        float3 sss_axis = (sss2 > 1.0e-6) ? (sss_raw * rsqrt(sss2)) : float3(0.0, 1.0, 0.0);
        float sss_v = max(dot(view_dir, sss_axis), 0.0);
        float sss_back = sss_v * sss_v * sss_v;
        float sss_side = ndl * 0.34 + 0.10;
        float sss = (sss_back * 0.96 + sss_side * 0.32) * crest_thin * crest_thin * (1.0 - fresnel * 0.84) * exp(-dist * 0.014) * cloud_sun_vis;
        float shoal_w = 0.0;
        if (dist < 68.0) {
            float shoal_n = euv_scene_noise(wp0 * 0.042 + float2(-1.8, 3.4));
            float flank_bias = smoothstep(0.24, 0.88, abs(ax_w));
            shoal_w = smoothstep(0.52, 0.84, shoal_n + flank_bias * 0.20) * exp(-dist * 0.020) * (1.0 - smoothstep(48.0, 68.0, dist)) * (1.0 - fresnel * 0.82);
        }
        float3 deep_trough = float3(0.00008, 0.0044, 0.125);
        float3 mid_sea = float3(0.0008, 0.032, 0.495);
        float3 shoal_col = float3(0.0020, 0.092, 0.520);
        float water_depth = mix(0.72, 5.4, clamp((1.0 - shoal_w * 0.78) * (1.0 - trough_ao * 0.30), 0.0, 1.0));
        float3 beer_trans = exp(-water_depth * float3(0.48, 0.15, 0.060));
        float3 refr_ray = refract(ray, norm, 0.75);
        float2 seabed_p = wp0 + refr_ray.xz * (water_depth / max(-refr_ray.y, 0.25));
        float caustics_v = (dist < 28.0) ? (euv_seabed_caustics(seabed_p, sim_time) * exp(-dist * 0.042) * cloud_sun_vis) : 0.0;
        float3 seabed_col = mix(float3(0.02, 0.06, 0.10), float3(0.12, 0.17, 0.19), shoal_w) * (0.34 + 0.84 * caustics_v);
        float3 base_water = mix(deep_trough, mid_sea, trough_ao);
        base_water = mix(base_water, shoal_col, shoal_w * 0.42);
        base_water = mix(base_water, seabed_col, beer_trans * (0.12 + 0.28 * shoal_w) * (1.0 - fresnel * 0.85));
        float3 sss_glow = float3(0.010, 0.30, 0.30) * sss + float3(0.004, 0.18, 0.26) * (crest_thin * exp(-dist * 0.030) * 0.15 * cloud_sun_vis);
        float3 deep_body = base_water * ((0.58 + 0.42 * cloud_sun_vis) * slope_lit) + sss_glow;
        float trough_refl_ao = 0.54 + 0.46 * trough_ao;
        float refl_weight = clamp(fresnel * 0.38 + 0.012, 0.012, 0.50);
        hdr = mix(deep_body, sky_refl * trough_refl_ao, refl_weight) + spec;
        if (rot_bd.y > -0.015 && rot_bd.y < 0.30 && abs(rot_bd.x) < 0.28) {
            float below_f = clamp(max(rot_bd.y, 0.0) / 0.30, 0.0, 1.0);
            float ripple = (sin(rot_bd.y * 86.0 - sim_time * 2.4 + grad.x * 11.0) * 0.022 + grad.x * (0.045 + 0.085 * below_f)) * (1.0 + 0.65 * storm_t);
            float rx_p = rot_bd.x + ripple;
            float arx = abs(rx_p);
            float y_fade = smoothstep(-0.015, 0.018, rot_bd.y) * (1.0 - smoothstep(0.14, 0.30, rot_bd.y));
            float hull_w = mix(0.165, 0.095, smoothstep(0.0, 0.085, rot_bd.y));
            float hull_part = (1.0 - smoothstep(hull_w * 0.72, hull_w, arx)) * (1.0 - smoothstep(0.055, 0.115, rot_bd.y));
            float sail_t = clamp((rot_bd.y - 0.035) / 0.22, 0.0, 1.0);
            float sail_w = (1.0 - sail_t) * 0.095;
            float sail_part = (1.0 - smoothstep(sail_w * 0.65, max(sail_w, 0.008), arx)) * smoothstep(0.035, 0.065, rot_bd.y) * (1.0 - smoothstep(0.20, 0.28, rot_bd.y));
            float paper_mask = clamp(max(hull_part, sail_part), 0.0, 1.0) * y_fade;
            float fold_lit = smoothstep(-0.025, 0.025, -rx_p);
            float3 paper_refl_col = mix(float3(0.56, 0.60, 0.66), float3(0.94, 0.90, 0.80), fold_lit);
            float wave_slice = smoothstep(-0.16, 0.24, norm.z + grad.y * 0.45);
            hdr = mix(hdr, paper_refl_col * (0.48 + 0.42 * fresnel), paper_mask * (0.10 + 0.42 * wave_slice) * (1.0 - 0.28 * storm_t));
        }
        float2 buoy_xz = float2(-0.39 * aspect * 17.5 * (1.0 - 0.50 * abs(roll_sin)), 17.5);
        float2 buoy_rel = wp0 - buoy_xz;
        float buoy_d2 = dot(buoy_rel, buoy_rel);
        float ref_dx = wp0.x - buoy_xz.x * (wp0.y * (1.0 / 17.5));
        if (abs(ref_dx) < 1.35 && buoy_rel.y < 0.25 && buoy_rel.y > -4.5) {
            float ref_t = clamp(-buoy_rel.y / 4.5, 0.0, 1.0);
            float ref_x = ref_dx + grad.x * (0.28 + 0.55 * ref_t);
            float ref_w = 0.36 + 0.14 * ref_t;
            float ref_band = (1.0 - smoothstep(ref_w * 0.32, ref_w, abs(ref_x))) * exp(-ref_t * 2.1) * smoothstep(-0.20, 0.22, norm.z + grad.y * 0.45);
            float lantern_tip = smoothstep(0.42, 0.80, ref_t) * (1.0 - smoothstep(0.84, 1.0, ref_t));
            float3 b_ref_col = float3(0.82 + 0.62 * lantern_tip, 0.14 + 0.74 * lantern_tip, 0.10 + 0.14 * lantern_tip);
            hdr = mix(hdr, b_ref_col, clamp(ref_band * 0.52 * (1.0 - 0.30 * storm_t), 0.0, 0.52));
        }
        if (buoy_d2 < 8.5) {
            float buoy_ao = (1.0 - smoothstep(0.14, 1.15, buoy_d2)) * 0.42;
            hdr *= (1.0 - buoy_ao);
            float buoy_aa = 1.0 - smoothstep(0.08, 0.55, px_span_x);
            float b_r = sqrt(buoy_d2);
            float bn1 = euv_scene_noise(float2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80) * 3.4 + float2(sim_time * 0.16, -sim_time * 0.12));
            float bn2 = euv_scene_noise(float2(wp0.x * 0.52 + wp0.y * 0.85, -wp0.x * 0.85 + wp0.y * 0.52) * 8.2 + float2(-sim_time * 0.22, sim_time * 0.18));
            float r_jagged = b_r + (bn1 - 0.5) * 0.36 + (bn2 - 0.5) * 0.18;
            float b_collar = smoothstep(0.32, 0.56, r_jagged) * (1.0 - smoothstep(0.68, 1.18, r_jagged));
            float b_ring = smoothstep(0.90, 1.35, r_jagged) * (1.0 - smoothstep(1.65, 2.55, r_jagged));
            float b_rip = 0.5 + 0.5 * cos(r_jagged * 5.6 - sim_time * 2.6);
            float b_web = 1.0 - abs(bn2 * 2.0 - 1.0);
            float b_lace = smoothstep(0.38, 0.78, bn1 * 0.45 + b_web * 0.55);
            hdr = mix(hdr, float3(0.88, 0.93, 0.96), clamp((b_collar * 0.68 + b_ring * b_rip * 0.38) * b_lace * buoy_aa, 0.0, 0.62));
        }
        float inv_ag_norm = 1.0 / max(agitation, 1.0);
        float h_norm = h * inv_ag_norm;
        float foam_dist_fade = exp(-dist * 0.022) * (1.0 - smoothstep(42.0, 76.0, dist)) * (1.0 - smoothstep(0.48, 1.40, px_span));
        float slope_mag = length(grad) * inv_ag_norm;
        float break_mask = smoothstep(0.20 - 0.11 * storm_t, 0.36 - 0.12 * storm_t, break_j);
        float crest_elev = smoothstep(0.56 - 0.27 * storm_t, 0.86 - 0.26 * storm_t, h_norm);
        float steep_k = smoothstep(0.35 - 0.15 * storm_t, 0.62 - 0.16 * storm_t, slope_mag);
        float cap_mask = clamp((crest_elev * (0.68 * break_mask + 0.64 * steep_k)) * (0.38 + 1.02 * storm_t) * foam_dist_fade, 0.0, 1.0);
        float apron_mask = clamp(smoothstep(0.24 - 0.08 * storm_t, 0.58 - 0.10 * storm_t, h_norm) * smoothstep(0.12 - 0.04 * storm_t, 0.28 - 0.05 * storm_t, break_j) * (0.06 + 0.64 * storm_t) * foam_dist_fade, 0.0, 0.60);
        float lang_aa = (1.0 - smoothstep(0.06, 0.35, px_span_x)) * (1.0 - smoothstep(0.48, 1.40, px_span)) * exp(-dist * 0.026);
        float lang_mask = 0.0;
        if (lang_aa > 0.01) {
            float2 l_uv = float2((wp0.x * 0.9613 - wp0.y * 0.2756) * 0.44 + h_norm * 0.45, (wp0.x * 0.2756 + wp0.y * 0.9613) * 0.055 - sim_time * 0.042);
            float l_n = euv_scene_noise(l_uv);
            lang_mask = smoothstep(0.80 - 0.06 * storm_t, 0.93 - 0.05 * storm_t, l_n) * lang_aa * (0.12 + 0.24 * storm_t);
        }
        float raw_foam = clamp(cap_mask + apron_mask * 0.62 + lang_mask + wake_foam * 0.65, 0.0, 1.0);
        if (raw_foam > 0.015) {
            float fw_x = euv_scene_noise(float2(wp0.x * 0.82 - wp0.y * 0.57, wp0.x * 0.57 + wp0.y * 0.82) * 1.45 + float2(-sim_time * 0.08, sim_time * 0.06)) - 0.5;
            float fw_z = euv_scene_noise(float2(wp0.x * 0.57 + wp0.y * 0.82, -wp0.x * 0.82 + wp0.y * 0.57) * 1.45 + float2(7.3 + sim_time * 0.06, -4.1 - sim_time * 0.08)) - 0.5;
            float2 dwp = wp0 + float2(fw_x, fw_z) * 0.68;
            float fn1 = 1.0 - abs(euv_scene_noise(float2(dwp.x * 0.80 - dwp.y * 0.60, dwp.x * 0.60 + dwp.y * 0.80) * 2.8 + float2(-sim_time * 0.12, sim_time * 0.09)) * 2.0 - 1.0);
            float fn2_aa = 1.0 - smoothstep(0.032, 0.20, rip_span);
            float fn2_raw = 1.0 - abs(euv_scene_noise(float2(dwp.x * 0.45 + dwp.y * 0.89, -dwp.x * 0.89 + dwp.y * 0.45) * 6.8 + float2(sim_time * 0.16, -sim_time * 0.12)) * 2.0 - 1.0);
            float fn2 = mix(0.5, fn2_raw, fn2_aa);
            float fn3_aa = 1.0 - smoothstep(0.018, 0.10, rip_span);
            float fn3 = mix(0.5, euv_scene_noise(float2(dwp.x * 0.92 - dwp.y * 0.39, dwp.x * 0.39 + dwp.y * 0.92) * 15.5 + float2(-sim_time * 0.20, sim_time * 0.16)), fn3_aa);
            float web_field = fn1 * 0.44 + fn2 * 0.38 + fn3 * 0.18;
            float lace = smoothstep(0.40, 0.74, web_field + cap_mask * 0.16);
            float apron_lace = smoothstep(0.54, 0.82, fn1 * 0.52 + fn2 * 0.48);
            float foam_cov = clamp((cap_mask * lace * 0.90 + apron_mask * apron_lace * 0.54 + lang_mask * (0.35 + 0.65 * fn2) + wake_foam * (0.45 + 0.55 * fn1) * 0.62) * (0.68 + 0.32 * cloud_sun_vis), 0.0, 0.88);
            float3 foam_col = mix(float3(0.26, 0.38, 0.50), float3(0.98, 0.99, 0.98), clamp(0.38 + 0.62 * ndl, 0.0, 1.0) * (0.62 + 0.38 * cloud_sun_vis));
            hdr = mix(hdr, foam_col, foam_cov);
            float spindrift_aa = 1.0 - smoothstep(0.014, 0.075, rip_span);
            if (cap_mask > 0.55 && spindrift_aa > 0.01) {
                float sp_n = euv_scene_noise(float2(dwp.x * 0.80 - dwp.y * 0.60, dwp.x * 0.60 + dwp.y * 0.80) * 24.0 + float2(-sim_time * 0.60, -sim_time * 1.05));
                float spindrift = smoothstep(0.76, 0.92, sp_n) * smoothstep(0.55, 0.90, cap_mask) * spindrift_aa * (0.18 + 0.34 * storm_t);
                hdr += float3(0.88 + 0.28 * cloud_sun_vis, 0.93 + 0.24 * cloud_sun_vis, 1.00 + 0.14 * cloud_sun_vis) * spindrift;
            }
        }
        if (in_boat_wake) {
            if (hull_ell_d2 < 1.25) {
                float contact_ao = (1.0 - smoothstep(0.20, 1.18, hull_ell_d2)) * 0.34;
                hdr *= float3(1.0 - contact_ao, 1.0 - contact_ao * 0.82, 1.0 - contact_ao * 0.72);
            }
            float rim_band = smoothstep(0.58, 0.90, hull_ell_d2) * (1.0 - smoothstep(0.98, 1.48, hull_ell_d2));
            float kx = max(hull_x + 1.15, 0.0);
            float arm_z = 0.34 + kx * 0.3535;
            float d_arm = abs(abs(hull_z) - arm_z);
            float k_decay = rsqrt(1.0 + kx * 0.42);
            float arm_crest = 0.45 + 0.55 * max(cos(d_arm * 7.5 - kx * 1.8 - sim_time * 1.05), 0.0);
            float kelvin_arms = exp(-d_arm * d_arm * 13.5) * smoothstep(0.0, 0.48, kx) * exp(-kx * 0.13) * k_decay * arm_crest * 0.96;
            float stern_trail = exp(-hull_z * hull_z * 4.20) * smoothstep(0.85, 1.75, kx) * exp(-max(kx - 0.85, 0.0) * 0.28) * 0.20;
            float bx_c = hull_x + 1.70;
            float bow_curl = exp(-(bx_c * bx_c * 2.40 + hull_z * hull_z * 3.10)) * 0.84;
            float collar_mask = clamp(rim_band * 0.72 + kelvin_arms + stern_trail + bow_curl, 0.0, 1.0);
            if (collar_mask > 0.02) {
                float collar_aa = 1.0 - smoothstep(0.040, 0.45, rip_span);
                float2 rwp = float2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80);
                float lacy_a = 1.0 - abs(euv_scene_noise(rwp * 5.6 + float2(2.3, -1.7)) * 2.0 - 1.0);
                float lacy_b = mix(0.5, 1.0 - abs(euv_scene_noise(rwp * 14.5 + float2(-sim_time * 0.14, 4.1)) * 2.0 - 1.0), collar_aa);
                float flecks = mix(0.5, euv_scene_noise(rwp * 28.0 + float2(7.1, -sim_time * 0.20)), collar_aa * collar_aa);
                float foam_pat = smoothstep(0.46, 0.78, lacy_a * 0.42 + lacy_b * 0.38 + flecks * 0.20);
                float spray_dots = smoothstep(0.68, 0.88, flecks) * (rim_band + bow_curl + kelvin_arms * 0.6) * 0.48 * (1.0 - smoothstep(0.022, 0.14, rip_span));
                float hull_foam = clamp(collar_mask * foam_pat * 0.64 + spray_dots, 0.0, 0.76);
                float3 bf_col = mix(float3(0.34, 0.46, 0.56), float3(1.00, 1.00, 1.00), clamp(0.44 + 0.56 * ndl, 0.0, 1.0) * (0.64 + 0.36 * cloud_sun_vis));
                hdr = mix(hdr, bf_col, hull_foam);
            }
        }
        if (atm_w > 0.0) {
            float3 h_ray = normalize(float3(ray.x, max(0.0005, d_ry * 0.5), ray.z));
            float3 fog_col;
            if (use_sky_lut) {
                float4 h_sky = euv_sample_sky_lut(sky_tex, h_ray);
                float h_sdot = clamp(dot(h_ray, sun_dir), 0.0, 1.0);
                float h_disk = smoothstep(0.99910, 0.99968, h_sdot);
                float h_trans = 1.0 - h_sky.a * 0.45;
                float h_ci = exp(-(1.0 - h_sdot) * 420.0);
                float h_co = exp(-(1.0 - h_sdot) * 42.0);
                fog_col = (h_sky.rgb + (float3(4.6, 3.95, 2.95) * h_disk + float3(1.35, 1.02, 0.60) * h_ci + float3(0.32, 0.24, 0.13) * h_co) * h_trans * (1.0 - 0.35 * storm_mood)) * storm_sky_mul;
            } else {
                fog_col = euv_ocean_sky(h_ray, sun_dir, sim_time, true) * storm_sky_mul;
            }
            hdr = mix(hdr, fog_col, atm_w);
        }
        }
    }
    float hdr_peak = max(hdr.r, max(hdr.g, hdr.b));
    float bloom_w = smoothstep(1.15, 2.85, hdr_peak);
    float3 ocean_bloom = max(hdr - float3(1.05), float3(0.0)) * (0.18 * bloom_w);
    float2 vig_uv = in.uv * 2.0 - float2(1.0);
    float vignette = 1.0 - clamp(dot(vig_uv, vig_uv) * 0.095, 0.0, 0.22);
    hdr = (hdr + ocean_bloom) * vignette;
    float ocean_dither = (fract(52.9829189 * fract(dot(in.pos.xy, float2(0.06711056, 0.00583715)))) - 0.5) * (1.0 / 255.0);
    return float4(clamp(euv_scene_aces(hdr) + float3(ocean_dither), float3(0.0), float3(1.0)), 1.0);
}
vertex GpuBoatOut euv_scene_boat_vert(
    uint vid [[vertex_id]],
    device const GpuBoatVert* verts [[buffer(0)]]
) {
    GpuBoatVert v = verts[vid];
    GpuBoatOut out;
    float w = max(v.pos_ndc.w, 1.0e-4);
    out.pos = float4(v.pos_ndc.xy * w, v.pos_ndc.z * w, w);
    out.color = v.color;
    return out;
}
fragment float4 euv_scene_boat_frag(GpuBoatOut in [[stage_in]]) {
    return in.color;
}
vertex GpuOceanOut euv_scene_3d_sky_vert(uint vid [[vertex_id]]) {
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    GpuOceanOut out;
    out.pos = float4(p, 1.0, 1.0);
    out.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}
static inline float euv_box_pulse(float x, float a, float b, float fw) {
    float w = b - a;
    float f = max(fw, 1.0e-4);
    float x0 = x - 0.5 * f;
    float x1 = x + 0.5 * f;
    float i0 = floor(x0) * w + clamp(fract(x0) - a, 0.0, w);
    float i1 = floor(x1) * w + clamp(fract(x1) - a, 0.0, w);
    return clamp((i1 - i0) / f, 0.0, 1.0);
}
static inline float euv_box_band(float x, float lo, float hi, float fw) {
    float f = max(fw, 1.0e-4);
    float x0 = x - 0.5 * f;
    float x1 = x + 0.5 * f;
    return clamp((min(x1, hi) - max(x0, lo)) / f, 0.0, 1.0);
}
static inline float euv_box_step(float x, float edge, float fw) {
    float f = max(fw, 1.0e-4);
    return clamp((x - edge) / f + 0.5, 0.0, 1.0);
}
static inline float euv_loop_arc_s(float wpx, float wpz) {
    if (wpz < -140.0) {
        float ry = -(wpz + 140.0);
        float rx = -(wpx - 64.0);
        float rx_safe = (abs(rx) < 1.0e-5 && abs(ry) < 1.0e-5) ? 1.0 : rx;
        return 140.0 + 64.0 * atan2(ry, rx_safe);
    }
    if (wpz > 140.0) {
        float ry = wpz - 140.0;
        float rx = wpx - 64.0;
        float rx_safe = (abs(rx) < 1.0e-5 && abs(ry) < 1.0e-5) ? 1.0 : rx;
        return 621.06193 + 64.0 * atan2(ry, rx_safe);
    }
    return (wpx <= 64.0) ? -wpz : (481.06193 + wpz);
}
static inline float3 euv_city_env_radiance(
    float3 origin,
    float3 refl_dir,
    float3 sun_dir,
    float3 sky_hor,
    float3 sky_zen,
    float3 sun_col,
    float roughness
) {
    float ry = clamp(refl_dir.y, 0.0, 1.0);
    float3 env = mix(sky_hor, sky_zen, smoothstep(0.0, 0.72, ry));
    float r_sun = clamp(dot(refl_dir, sun_dir), 0.0, 1.0);
    float rs2 = r_sun * r_sun;
    float rs4 = rs2 * rs2;
    float rs16 = rs4 * rs4 * rs4 * rs4;
    float sun_lobe = mix(rs16 * rs16 * rs16, rs4, clamp(roughness * 1.4, 0.0, 1.0));
    env += sun_col * (sun_lobe * (1.85 - roughness * 1.25));
    float o_spine_z = clamp(origin.z, -140.0, 140.0);
    float2 o_rel = float2(origin.x - 64.0, origin.z - o_spine_z);
    float o_d = length(o_rel);
    float o_u = o_d - 64.0;
    float2 o_rad = (o_d > 1.0e-4) ? (o_rel / o_d) : float2(-1.0, 0.0);
    float r_rad = dot(refl_dir.xz, o_rad);
    if (abs(r_rad) > 0.05 && refl_dir.y > -0.25 && abs(o_u) < 16.5) {
        float wall_u = (r_rad >= 0.0) ? 16.2 : -16.2;
        float t_hit = (wall_u - o_u) / r_rad;
        if (t_hit > 0.5 && t_hit < 110.0) {
            float hit_x = origin.x + refl_dir.x * t_hit;
            float hit_y = origin.y + refl_dir.y * t_hit;
            float hit_z = origin.z + refl_dir.z * t_hit;
            if (hit_y > 0.15 && hit_y < 46.0 && hit_x < 142.5) {
                float2 o_tan = float2(-o_rad.y, o_rad.x);
                float hit_u = dot(float2(hit_x, hit_z), o_tan);
                float rough_att = 1.0 / (1.0 + roughness * 8.5);
                float dist_att = exp(-t_hit * 0.016);
                float3 facade_col = sky_hor * 0.24 + float3(0.025, 0.030, 0.042);
                float refl_blur = clamp(roughness * 1.8 + t_hit * 0.012, 0.08, 1.25);
                if (hit_y < 3.45) {
                    float su_s = hit_u * 0.26;
                    float sh = euv_scene_hash(float2(floor(su_s), 7.0));
                    float3 shop_glow = (sh < 0.42) ? float3(1.26, 0.88, 0.44) : ((sh < 0.68) ? float3(1.06, 0.72, 0.34) : ((sh < 0.84) ? float3(0.96, 0.98, 1.04) : float3(0.0)));
                    float3 mean_shop = float3(0.76, 0.62, 0.44);
                    float shop_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(mean_shop, shop_glow, shop_coh) * (0.72 * rough_att);
                } else {
                    float su = hit_u * 0.48;
                    float sy = hit_y * 0.33;
                    float pane = euv_box_pulse(su, 0.14, 0.86, refl_blur) * euv_box_pulse(sy, 0.18, 0.84, refl_blur);
                    float ch = euv_scene_hash(float2(floor(su), floor(sy)));
                    float3 win_glow = (ch < 0.24) ? float3(1.30, 0.90, 0.44) : ((ch < 0.36) ? float3(1.08, 0.72, 0.34) : ((ch < 0.45) ? float3(0.96, 0.98, 1.04) : ((ch < 0.50) ? float3(0.52, 0.68, 0.90) : float3(0.0))));
                    float3 mean_win = float3(0.46, 0.38, 0.28);
                    float win_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(mean_win, win_glow, win_coh) * (pane * (0.38 + 0.56 * rough_att));
                }
                env = mix(env, facade_col, clamp((0.42 + 0.48 * rough_att) * dist_att, 0.0, 0.90));
            }
        }
    }
    if (refl_dir.y > 0.02 && origin.y < 6.6) {
        float t_lamp = (6.8 - origin.y) / refl_dir.y;
        if (t_lamp > 0.5 && t_lamp < 95.0) {
            float lx = origin.x + refl_dir.x * t_lamp;
            float lz = origin.z + refl_dir.z * t_lamp;
            float l_sz = clamp(lz, -140.0, 140.0);
            float l_u = length(float2(lx - 64.0, lz - l_sz)) - 64.0;
            float du_l = abs(abs(l_u) - 10.6);
            if (du_l < 14.0) {
                float l_s = euv_loop_arc_s(lx, lz);
                float l_phase = l_s * (40.0 / 962.12386);
                float l_idx = floor(l_phase + 0.5);
                float ds_l = abs(l_phase - l_idx) * 24.0531;
                float spread = 0.72 + roughness * 4.4;
                float lamp_glow = exp(-(du_l * du_l + ds_l * ds_l * 0.32) / (spread * spread)) * exp(-t_lamp * 0.020);
                float lp_h = fract(abs(l_idx) * 0.25);
                float3 lamp_c = (lp_h < 0.50) ? float3(1.48, 1.04, 0.52) : float3(1.42, 1.38, 1.32);
                env += lamp_c * (lamp_glow * (1.35 - roughness * 0.72));
            }
            if (abs(lx) < 11.4 && lz < -40.0 && lz > -76.0) {
                float dx_bar = abs(abs(lx) - 4.2);
                float tz_phase = fract((lz + 46.0) / 12.0);
                float dz_bar = min(abs(tz_phase - 0.5), 0.5) * 12.0;
                float bar_w = 0.28 + roughness * 2.2;
                float bar_l = 2.4 + roughness * 3.0;
                float bar_glow = exp(-(dx_bar * dx_bar) / (bar_w * bar_w) - max(dz_bar - 2.3, 0.0) * max(dz_bar - 2.3, 0.0) / (bar_l * bar_l)) * exp(-t_lamp * 0.014);
                env += float3(3.6, 3.7, 3.85) * (bar_glow * (1.25 - roughness * 0.75));
            }
        }
    }
    return env;
}
fragment float4 euv_scene_3d_sky_frag(
    GpuOceanOut in [[stage_in]],
    constant GpuWorld3dUniform& u [[buffer(0)]]
) {
    float2 ndc = float2(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0);
    float3 r0 = float3(u.view_proj[0].x, u.view_proj[1].x, u.view_proj[2].x);
    float3 r1 = float3(u.view_proj[0].y, u.view_proj[1].y, u.view_proj[2].y);
    float3 r3 = float3(u.view_proj[0].w, u.view_proj[1].w, u.view_proj[2].w);
    float3 c0 = cross(r1, r3);
    float3 c1 = cross(r3, r0);
    float3 c2 = cross(r0, r1);
    float det = dot(r0, c0);
    float sgn = (det < 0.0) ? -1.0 : 1.0;
    float3 world_ray = normalize((c0 * ndc.x + c1 * ndc.y + c2) * sgn);
    float3 sun_dir = normalize(u.sun_dir_fog.xyz);
    float ry = max(world_ray.y, 0.0);
    float sky_t = smoothstep(0.0, 0.62, pow(ry, 0.72));
    float3 col = mix(u.sky_horizon_tod.rgb, u.sky_zenith_aspect.rgb, sky_t);
    if (world_ray.y < 0.0) {
        col = mix(u.sky_horizon_tod.rgb, u.sky_horizon_tod.rgb * 0.52, smoothstep(0.0, 0.35, -world_ray.y));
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
    col += u.sun_color_ambient.rgb * (sp8 * 0.36 * horiz_band + sun_aureole * 0.42 + (sun_corona * 0.95 + sun_disk * 3.4) * above_hor);
    if (ry > 0.010) {
        float2 dome_uv = world_ray.xz / (ry + 0.13);
        float drift_t = u.sky_horizon_tod.w;
        float2 cloud_p = dome_uv * 0.58 + float2(drift_t * 0.015, -drift_t * 0.008);
        float w1 = euv_scene_noise(cloud_p * 0.72 + float2(2.3, -1.9)) - 0.5;
        float w2 = euv_scene_noise(cloud_p * 0.72 + float2(-4.1, 3.6)) - 0.5;
        float2 wp = cloud_p + float2(w1 * 0.68, w2 * 0.58);
        float n1 = euv_scene_noise(wp * 1.05);
        float n2 = euv_scene_noise(wp * 2.25 + float2(5.1, -3.4));
        float n3 = euv_scene_noise(wp * 4.70 - float2(2.7, 6.3));
        float n4 = euv_scene_noise(wp * 9.60 + float2(7.4, 2.8));
        float n5 = euv_scene_noise(wp * 19.2 - float2(3.9, 8.1));
        float fbm_base = n1 * 0.45 + n2 * 0.26 + n3 * 0.15 + n4 * 0.09 + n5 * 0.05;
        float billow = (1.0 - abs(n2 * 2.0 - 1.0)) * 0.55 + (1.0 - abs(n3 * 2.0 - 1.0)) * 0.30 + (1.0 - abs(n4 * 2.0 - 1.0)) * 0.15;
        float cloud_shape = fbm_base * 0.76 + billow * 0.24;
        float hor_fade = smoothstep(0.012, 0.16, ry) * (1.0 - smoothstep(0.92, 0.998, ry) * 0.45);
        float density = smoothstep(0.46, 0.78, cloud_shape);
        float wispy_edge = smoothstep(0.38, 0.66, cloud_shape - (1.0 - n4) * 0.12);
        float cum_cov = (density * 0.78 + wispy_edge * 0.22) * hor_fade;
        float sun_luma = clamp(dot(u.sun_color_ambient.rgb, float3(0.30, 0.55, 0.15)), 0.18, 1.45);
        if (cum_cov > 0.002) {
            float2 sun_off1 = sun_dir.xz * 0.14;
            float2 sun_off2 = sun_dir.xz * 0.34;
            float fbm_s1 = euv_scene_noise((wp + sun_off1) * 1.05) * 0.50
                + euv_scene_noise((wp + sun_off1) * 2.25 + float2(5.1, -3.4)) * 0.30
                + euv_scene_noise((wp + sun_off1) * 4.70 - float2(2.7, 6.3)) * 0.20;
            float fbm_s2 = euv_scene_noise((wp + sun_off2) * 1.05) * 0.60
                + euv_scene_noise((wp + sun_off2) * 2.25 + float2(5.1, -3.4)) * 0.40;
            float od_sun = max(fbm_s1 - 0.44, 0.0) * 1.65 + max(fbm_s2 - 0.44, 0.0) * 1.15;
            float beer = exp(-od_sun * 2.2);
            float powder = 1.0 - exp(-density * 3.6);
            float hg_g = 0.68;
            float hg_den = max(1.0 + hg_g * hg_g - 2.0 * hg_g * sdot, 0.04);
            float silver_hg = clamp((1.0 - hg_g * hg_g) / (4.0 * 3.14159265 * pow(hg_den, 1.5)), 0.0, 2.2);
            float lit_grad = clamp(beer * (0.62 + 0.58 * powder) + (cloud_shape - fbm_s1) * 1.45 + 0.18 + sp4 * 0.28, 0.0, 1.0);
            float3 cloud_shadow = mix(u.sky_zenith_aspect.rgb * 0.50 + u.sky_horizon_tod.rgb * 0.44, float3(0.36, 0.44, 0.58) * sun_luma, 0.48);
            float3 cloud_top = float3(1.16, 1.14, 1.12) * sun_luma + u.sun_color_ambient.rgb * (0.28 + 0.38 * silver_hg * (1.0 - density * 0.55));
            float3 cum_col = mix(cloud_shadow, cloud_top, lit_grad);
            float atmos_t = exp(-ry * 4.2);
            cum_col = mix(cum_col, u.sky_horizon_tod.rgb * 1.04, atmos_t * 0.42);
            col = mix(col, cum_col, cum_cov * 0.84);
        }
        if (ry > 0.08 && ry < 0.96) {
            float2 cir_p = dome_uv * float2(1.85, 0.54) + float2(drift_t * 0.024, drift_t * 0.007);
            float cir_w = euv_scene_noise(cir_p * 0.9) - 0.5;
            float2 cir_wp = cir_p + float2(cir_w * 0.85, cir_w * 0.22);
            float cir_n = euv_scene_noise(cir_wp * 1.6) * 0.52 + euv_scene_noise(cir_wp * 3.8 + float2(3.7, -1.5)) * 0.30 + euv_scene_noise(cir_wp * 8.2 - float2(1.4, 4.2)) * 0.18;
            float cir_mask = smoothstep(0.55, 0.86, cir_n) * smoothstep(0.08, 0.26, ry) * (1.0 - smoothstep(0.66, 0.96, ry));
            float3 cir_col = u.sky_horizon_tod.rgb * 0.72 + float3(0.92, 0.94, 0.98) * (0.48 * sun_luma) + u.sun_color_ambient.rgb * (0.20 * sp4);
            col = mix(col, cir_col, cir_mask * 0.28);
        }
    }
    return float4(euv_scene_aces(col * u.camera_pos.w), 1.0);
}
vertex GpuWorld3dOut euv_scene_3d_mesh_vert(
    uint vid [[vertex_id]],
    uint iid [[instance_id]],
    constant GpuWorld3dUniform& u [[buffer(0)]],
    device const GpuWorld3dVert* verts [[buffer(1)]],
    device const GpuWorld3dInst* insts [[buffer(2)]]
) {
    GpuWorld3dVert v = verts[vid];
    GpuWorld3dInst inst = insts[iid];
    float detail_mode = inst.model[3].w;
    float4 world_p;
    float3 wn;
    if (detail_mode > 8.5) {
        float3 center = inst.model[3].xyz;
        float3 cam_r = normalize(float3(u.view_proj[0].x, u.view_proj[1].x, u.view_proj[2].x));
        float3 cam_u = normalize(float3(u.view_proj[0].y, u.view_proj[1].y, u.view_proj[2].y));
        float life_r = inst.model[0].z;
        if (detail_mode > 9.5) {
            float cross_r = inst.model[0].x;
            float stretch_l = inst.model[0].y;
            float3 vel_dir = normalize(inst.model[2].xyz + float3(0.0, 1.0e-4, 0.0));
            float3 cam_f = normalize(cross(cam_r, cam_u));
            float3 side_raw = cross(vel_dir, cam_f);
            float3 side_dir = (length(side_raw) > 1.0e-3) ? normalize(side_raw) : cam_r;
            world_p = float4(center + side_dir * (v.position.x * cross_r) + vel_dir * (v.position.y * stretch_l), 1.0);
        } else {
            float rad = inst.model[0].x;
            float spin = inst.model[0].y;
            float cs = cos(spin);
            float sn = sin(spin);
            float rx = v.position.x * cs - v.position.y * sn;
            float ry = v.position.x * sn + v.position.y * cs;
            world_p = float4(center + (cam_r * rx + cam_u * ry) * rad, 1.0);
        }
        wn = float3(v.position.x, v.position.y, life_r);
    } else {
        float4x4 m = inst.model;
        m[3].w = 1.0;
        world_p = m * float4(v.position.xyz, 1.0);
        float w_time = u.sky_horizon_tod.w;
        if (detail_mode > 5.5 && detail_mode < 6.5) {
            bool is_leaf = (v.color_submat.w < 0.5) || (v.color_submat.w > 2.5);
            float bend_w = clamp((v.position.y - 0.50) / 5.8, 0.0, 1.35);
            float sway_amp = bend_w * (0.20 + 0.58 * bend_w);
            float gust_ph = world_p.x * 0.065 + world_p.z * 0.048 - w_time * 1.25;
            float gust_x = sin(gust_ph) * 0.18 + sin(gust_ph * 2.17 + 1.3) * 0.05;
            float gust_z = cos(gust_ph * 0.87 + 0.7) * 0.13 + sin(gust_ph * 2.41) * 0.04;
            world_p.x += gust_x * sway_amp;
            world_p.z += gust_z * sway_amp;
            world_p.y += abs(gust_x) * (-0.025) * sway_amp;
            if (is_leaf) {
                float flutter_w = clamp(length(v.position.xz) * 0.42, 0.0, 1.0) * clamp(v.position.y * 0.30, 0.0, 1.0);
                float leaf_fl = sin(w_time * 4.6 + world_p.x * 2.7 + world_p.y * 2.1 + world_p.z * 2.5) * 0.042 * flutter_w;
                world_p.x += leaf_fl;
                world_p.z += leaf_fl * 0.72;
                world_p.y += cos(w_time * 3.9 + world_p.x * 2.1 + world_p.z * 2.5) * 0.020 * flutter_w;
            }
        } else if (detail_mode > 7.5 && detail_mode < 8.5) {
            float r_wave = sin(world_p.x * 0.48 + world_p.z * 0.34 - w_time * 1.95) * 0.026
                + sin(-world_p.x * 0.17 + world_p.z * 0.31 - w_time * 1.78) * 0.020;
            world_p.y += r_wave;
        } else if (detail_mode > 2.5 && detail_mode < 3.5) {
            float o_wave = sin(world_p.x * 0.23 + world_p.z * 0.11 - w_time * 1.35) * 0.058
                + sin(-world_p.x * 0.17 + world_p.z * 0.31 - w_time * 1.78) * 0.042;
            world_p.y += o_wave;
        }
        float3 c0 = m[0].xyz;
        float3 c1 = m[1].xyz;
        float3 c2 = m[2].xyz;
        float3x3 cof = float3x3(cross(c1, c2), cross(c2, c0), cross(c0, c1));
        float3 wn_raw = cof * v.normal.xyz;
        float wn_len = length(wn_raw);
        wn = (wn_len > 1.0e-5) ? (wn_raw / wn_len) : float3(0.0, 1.0, 0.0);
    }
    float4 clip_p = u.view_proj * world_p;
    clip_p.z = clip_p.z * 0.5 + clip_p.w * 0.5;
    GpuWorld3dOut out;
    out.pos = clip_p;
    out.world_pos = world_p.xyz;
    out.world_normal = wn;
    if (v.color_submat.w > 0.5) {
        float sub_met = (v.position.w >= 0.0) ? clamp(v.position.w, 0.0, 1.0) : inst.albedo_metallic.w;
        float sub_rough = (v.normal.w >= 0.0) ? clamp(v.normal.w, 0.05, 1.0) : inst.emissive_roughness.w;
        out.base_metallic = float4(clamp(v.color_submat.rgb, 0.0, 1.0), sub_met);
        out.emissive_rough = float4(0.0, 0.0, 0.0, sub_rough);
    } else {
        out.base_metallic = float4(inst.albedo_metallic.rgb * v.color_submat.rgb, inst.albedo_metallic.w);
        out.emissive_rough = inst.emissive_roughness;
    }
    out.submat_mode = v.color_submat.w;
    out.detail_mode = detail_mode;
    return out;
}
fragment float4 euv_scene_3d_mesh_frag(
    GpuWorld3dOut in [[stage_in]],
    constant GpuWorld3dUniform& u [[buffer(0)]],
    bool is_front [[front_facing]]
) {
    float3 to_cam = u.camera_pos.xyz - in.world_pos;
    float dist = length(to_cam);
    float3 view_dir = (dist > 1.0e-5) ? (to_cam / dist) : float3(0.0, 0.0, 1.0);
    float sun_len = length(u.sun_dir_fog.xyz);
    float3 sun_dir = (sun_len > 1.0e-5) ? (u.sun_dir_fog.xyz / sun_len) : float3(0.0, 1.0, 0.0);
    if (in.detail_mode > 8.5) {
        float2 p = in.world_normal.xy;
        float life_r = clamp(in.world_normal.z, 0.0, 1.0);
        if (in.detail_mode > 9.5) {
            float r2 = p.x * p.x * 2.2 + p.y * p.y;
            if (r2 >= 1.0) {
                discard_fragment();
            }
            float core = exp(-r2 * 5.2);
            float halo = exp(-r2 * 2.0) * 0.55;
            float spark_a = clamp((core + halo) * in.base_metallic.w, 0.0, 1.0);
            if (spark_a < 0.005) {
                discard_fragment();
            }
            float3 spark_hdr = (in.base_metallic.rgb * 0.60 + in.emissive_rough.rgb) * (1.25 + core * 2.4);
            return float4(euv_scene_aces(spark_hdr * u.camera_pos.w), spark_a);
        }
        float r2 = dot(p, p);
        if (r2 >= 1.0) {
            discard_fragment();
        }
        float seed = in.emissive_rough.w;
        float w_time = u.sky_horizon_tod.w;
        float2 q = p * (1.80 + life_r * 0.90) + float2(seed * 13.7, -seed * 9.3) + float2(w_time * 0.20, -w_time * 0.36);
        float w1 = euv_scene_noise(q * 1.15) - 0.5;
        float w2 = euv_scene_noise(q * 1.15 + float2(3.7, -2.9)) - 0.5;
        float2 qw = q + float2(w1, w2) * 0.72;
        float fbm = euv_scene_noise(qw) * 0.50
            + euv_scene_noise(qw * 2.15 + float2(4.3, -1.7)) * 0.30
            + euv_scene_noise(qw * 4.40 - float2(2.1, 5.2)) * 0.14
            + euv_scene_noise(qw * 8.60 + float2(1.4, 3.1)) * 0.06;
        float rad_env = smoothstep(1.0, 0.08, sqrt(r2));
        float bot_soft = smoothstep(-1.0, -0.35, p.y);
        float density = smoothstep(0.14, 0.76, rad_env * (0.58 + 0.76 * fbm)) * (0.45 + 0.55 * bot_soft);
        float smoke_a = clamp(density * in.base_metallic.w * 0.78, 0.0, 0.86);
        if (smoke_a < 0.005) {
            discard_fragment();
        }
        float top_lit = clamp(p.y * 0.42 + 0.54 + (fbm - 0.48) * 0.55, 0.0, 1.0);
        float sun_fwd = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float sf4 = (sun_fwd * sun_fwd) * (sun_fwd * sun_fwd);
        float sun_luma = clamp(dot(u.sun_color_ambient.rgb, float3(0.30, 0.55, 0.15)), 0.16, 1.45);
        float3 sh_col = in.base_metallic.rgb * (u.sky_zenith_aspect.rgb * 0.44 + u.sky_horizon_tod.rgb * 0.36 + float3(0.24, 0.28, 0.36) * sun_luma);
        float3 hi_col = in.base_metallic.rgb * (float3(1.08, 1.06, 1.04) * sun_luma + u.sun_color_ambient.rgb * (0.34 + 0.42 * sf4));
        float3 smoke_hdr = mix(sh_col, hi_col, top_lit) + in.emissive_rough.rgb;
        float fog_t = 1.0 - exp(-dist * u.sun_dir_fog.w * 0.85);
        smoke_hdr = mix(smoke_hdr, u.sky_horizon_tod.rgb, clamp(fog_t, 0.0, 0.82));
        return float4(euv_scene_aces(smoke_hdr * u.camera_pos.w), smoke_a);
    }
    if (in.detail_mode > 6.5 && in.detail_mode < 7.5 && !is_front) {
        discard_fragment();
    }
    float n_len = length(in.world_normal);
    float3 norm = (n_len > 1.0e-5) ? (in.world_normal / n_len) : float3(0.0, 1.0, 0.0);
    if (!is_front) {
        norm = -norm;
    }
    float out_alpha = 1.0;
    float3 dpdx = dfdx(in.world_pos);
    float3 dpdy = dfdy(in.world_pos);
    float3 fw_p = abs(dpdx) + abs(dpdy);
    float fw_xz = length(fw_p.xz);
    float fw_p_len = length(fw_p);
    float fw_n_len = length(fwidth(norm));
    float3 base_col = clamp(in.base_metallic.rgb, 0.0, 1.0);
    float metallic = clamp(in.base_metallic.w, 0.0, 1.0);
    float roughness = clamp(in.emissive_rough.w, 0.05, 1.0);
    float emit_scale = (in.submat_mode > 2.01 && in.submat_mode < 2.5) ? ((in.submat_mode - 2.0) * 20.0) : 1.65;
    float3 emissive = (in.submat_mode > 1.5 && in.submat_mode < 2.5) ? base_col * emit_scale : in.emissive_rough.rgb;
    float env_boost = 0.92;
    float clearcoat = 0.0;
    float surface_ao = 1.0;
    float3 local_lamp_light = float3(0.0);
    float water_surface = 0.0;
    float water_is_ocean = 0.0;
    float water_rough = 0.032;
    float water_foam = 0.0;
    float water_crest = 0.0;
    float3 water_norm = norm;
    float3 water_sub_col = base_col;
    float3 water_lamp_diff = float3(0.0);
    float3 water_lamp_spec = float3(0.0);
    if (in.detail_mode > 0.5 && in.detail_mode < 1.5 && norm.y > 0.25) {
        float wpx = in.world_pos.x;
        float wpz = in.world_pos.z;
        float w_time = u.sky_horizon_tod.w;
        float fw_x = max(fw_p.x, 0.015);
        float fw_z = max(fw_p.z, 0.015);
        float spine_z = clamp(wpz, -140.0, 140.0);
        float2 rel_loop = float2(wpx - 64.0, wpz - spine_z);
        float d_spine = length(rel_loop);
        float road_u = d_spine - 64.0;
        float abs_u = abs(road_u);
        float2 rad_dir = (d_spine > 1.0e-4) ? (rel_loop / d_spine) : float2(-1.0, 0.0);
        float2 tan_dir = float2(-rad_dir.y, rad_dir.x);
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
            float warp_a = euv_scene_noise(float2(wpx * 0.075 - w_time * 0.14, wpz * 0.065 + w_time * 0.09)) * 2.4;
            float warp_b = euv_scene_noise(float2(wpx * 0.19 + 4.2, wpz * 0.17 - w_time * 0.22)) * 1.4;
            float aa1 = 1.0 / (1.0 + fw_xz * 0.42);
            float aa2 = 1.0 / (1.0 + fw_xz * 0.68);
            float aa3 = 1.0 / (1.0 + fw_xz * 1.25);
            float aa4 = 1.0 / (1.0 + fw_xz * 2.35);
            float p1 = wpx * 0.23 + wpz * 0.11 + warp_a - w_time * 1.35;
            float p2 = -wpx * 0.17 + wpz * 0.31 + warp_b - w_time * 1.78;
            float p3 = wpx * 0.57 - wpz * 0.49 + warp_b * 0.7 - w_time * 2.45;
            float p4 = wpx * 1.32 + wpz * 1.08 - w_time * 3.15;
            float gx = (cos(p1) * 0.23 * 0.12 * aa1 - cos(p2) * 0.17 * 0.095 * aa2 + cos(p3) * 0.57 * 0.048 * aa3 + cos(p4) * 1.32 * 0.018 * aa4);
            float gz = (cos(p1) * 0.11 * 0.12 * aa1 + cos(p2) * 0.31 * 0.095 * aa2 - cos(p3) * 0.49 * 0.048 * aa3 + cos(p4) * 1.08 * 0.018 * aa4);
            float dist_damp = 1.0 - smoothstep(65.0, 260.0, dist) * 0.65;
            water_norm = normalize(float3(-gx * dist_damp, 1.0, -gz * dist_damp));
            water_crest = clamp((sin(p1) * 0.45 + sin(p2) * 0.35 + sin(p3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
            float shallow_t = exp(-shore_d * 0.055);
            float cloud_var = 0.84 + 0.24 * euv_scene_noise(float2(wpx * 0.018 - w_time * 0.025, wpz * 0.018 + w_time * 0.015));
            float seawall_shadow = mix(1.0, mix(0.46, 1.0, smoothstep(0.0, 1.8, shore_d)), estuary_open);
            float3 bay_col = mix(float3(0.005, 0.044, 0.118), float3(0.018, 0.165, 0.205), shallow_t);
            float est_plume = (1.0 - estuary_open) * exp(-shore_d * 0.075);
            water_sub_col = mix(bay_col, float3(0.014, 0.135, 0.165), est_plume * 0.55) * (cloud_var * seawall_shadow);
            float surf_n = euv_scene_noise(float2(wpx * 0.48 - w_time * 0.55, wpz * 0.34 + w_time * 0.18));
            float surf_n2 = euv_scene_noise(float2(wpx * 1.35 + 3.1, wpz * 1.15 - w_time * 0.40));
            float surf_wave = sin(shore_d * 1.65 - w_time * 1.95 + surf_n * 3.4) * 0.5 + 0.5;
            float shore_band = exp(-shore_d * 0.38) * estuary_open;
            float foam_aa = 1.0 - smoothstep(0.25, 1.25, fw_xz);
            float lace = smoothstep(0.32, 0.72, surf_n * 0.62 + surf_n2 * 0.38 + shore_band * 0.42);
            water_foam = clamp((shore_band * (0.45 + 0.55 * surf_wave) * lace + exp(-shore_d * 2.2) * 0.65 * estuary_open) * foam_aa, 0.0, 0.94);
            water_surface = bay_w;
            water_is_ocean = bay_w;
            water_rough = 0.042;
            surface_ao = mix(1.0, mix(0.62, 1.0, smoothstep(0.0, 2.2, shore_d)), estuary_open);
        }
        if (bay_w < 0.999) {
            float agg_a = (micro_fade > 0.005) ? euv_scene_noise(float2(wpx * 8.5, wpz * 8.5)) : 0.5;
            float agg_b = (micro_fade > 0.005) ? euv_scene_noise(float2(wpx * 24.0 + 7.3, wpz * 24.0 - 4.1)) : 0.5;
            float agg_h = agg_a * 0.48 + agg_b * 0.52;
            float grain_n = agg_h - 0.5;
            if (abs_u > 14.2) {
                float is_inner = step(d_spine, 64.0);
                float r_mz = clamp(wpz, -267.81, 265.18);
                float r_cx = -92.0 + 9.0 * sin(r_mz * 0.022) + 3.5 * cos(r_mz * 0.048);
                float d_ns = length(float2(wpx - r_cx, wpz - r_mz));
                float r_enx = clamp(wpx, -85.21, 162.0);
                float r_enz = -266.0 + 4.5 * sin(r_enx * 0.032);
                float fl_en = smoothstep(130.0, 160.0, r_enx) * 7.2;
                float d_en = max(length(float2(wpx - r_enx, wpz - r_enz)) - fl_en, 0.0);
                float r_esx = clamp(wpx, -92.45, 162.0);
                float r_esz = 266.0 + 4.5 * sin(r_esx * 0.032);
                float fl_es = smoothstep(130.0, 160.0, r_esx) * 7.2;
                float d_es = max(length(float2(wpx - r_esx, wpz - r_esz)) - fl_es, 0.0);
                float d_est = min(d_en, d_es);
                float h_fil = clamp(0.5 + 0.5 * (d_est - d_ns) / 2.4, 0.0, 1.0);
                float d_river = max(mix(d_est, d_ns, h_fil) - 2.4 * h_fil * (1.0 - h_fil), 0.0);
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
                float is_carved_bed = step(in.world_pos.y, -0.025) * (1.0 - bridge_deck);
                float cob_row = floor(wpz * 1.65);
                float cob_u = wpx * 1.25 + 0.5 * fract(cob_row * 0.5);
                float cob_v = wpz * 1.65;
                float cob_su = euv_box_pulse(cob_u, 0.0, 0.075, fw_x * 1.25);
                float cob_sv = euv_box_pulse(cob_v, 0.0, 0.085, fw_z * 1.65);
                float cob_joint = clamp(cob_su + cob_sv - cob_su * cob_sv, 0.0, 1.0);
                float cob_h = euv_scene_hash(float2(floor(cob_u), cob_row));
                float cob_var = 0.90 + 0.20 * mix(0.5, cob_h, 1.0 - smoothstep(0.08, 0.26, fw_xz));
                float3 plaza_tone = mix(float3(0.30, 0.31, 0.33), float3(0.37, 0.36, 0.34), is_inner);
                float3 cobble_col = plaza_tone * cob_var * mix(1.0, 0.66, cob_joint) * (1.0 + grain_n * 0.14 * micro_fade);
                float west_park = smoothstep(-53.0, -59.0, wpx) * smoothstep(-132.0, -124.0, wpx) * smoothstep(286.0, 276.0, abs(wpz));
                float est_park = smoothstep(24.0, 17.0, min(abs(wpz + 266.0), abs(wpz - 266.0))) * smoothstep(-130.0, -120.0, wpx) * smoothstep(144.0, 138.0, wpx);
                float rim_green = max(smoothstep(-136.0, -145.0, wpx), smoothstep(286.0, 296.0, abs(wpz)));
                float inner_meadow = smoothstep(49.0, 44.0, d_spine)
                    * smoothstep(4.0, 7.5, abs(wpx - 38.0))
                    * smoothstep(4.0, 7.5, abs(wpx - 91.0))
                    * smoothstep(126.0, 118.0, abs(wpz))
                    * smoothstep(0.36, 0.54, euv_scene_noise(float2(wpx * 0.045 + 1.2, wpz * 0.045 - 2.8)));
                float park_w = clamp(max(max(west_park, est_park), max(rim_green * 0.68, inner_meadow)), 0.0, 1.0) * (1.0 - bridge_deck);
                float grass_n1 = euv_scene_noise(float2(wpx * 0.085 + 3.4, wpz * 0.085 - 1.9));
                float grass_n2 = euv_scene_noise(float2(wpx * 0.42 - 7.1, wpz * 0.42 + 4.8));
                float clover_n = (micro_fade > 0.005) ? euv_scene_noise(float2(wpx * 3.8 + 1.5, wpz * 3.8 - 2.3)) : 0.5;
                float3 grass_col = mix(float3(0.068, 0.165, 0.056), float3(0.145, 0.255, 0.082), grass_n1 * 0.62 + grass_n2 * 0.38);
                grass_col = mix(grass_col, float3(0.195, 0.285, 0.098), smoothstep(0.58, 0.85, clover_n) * 0.42 * micro_fade);
                grass_col *= (0.92 + 0.16 * grain_n * micro_fade);
                float3 land_col = mix(cobble_col, grass_col, park_w);
                float shore_sand_w = smoothstep(10.8, 7.6, d_river) * (1.0 - bridge_deck);
                float emb_stone_w = euv_box_band(d_river, 9.6, 11.4, fw_xz) * (1.0 - bridge_deck);
                float wet_depth = clamp(-0.34 - in.world_pos.y, 0.0, 2.5);
                float wet_shore = smoothstep(0.12, -0.45, in.world_pos.y) * (1.0 - bridge_deck);
                float bed_pebble = euv_scene_noise(float2(wpx * 2.4, wpz * 2.4)) * 0.6 + euv_scene_noise(float2(wpx * 7.2 + 3.1, wpz * 7.2 - 1.9)) * 0.4;
                float3 dry_pebble = float3(0.36, 0.33, 0.27) * (0.76 + 0.44 * bed_pebble);
                float3 sub_bed = mix(float3(0.16, 0.18, 0.14), float3(0.06, 0.10, 0.09), smoothstep(0.0, 1.8, wet_depth)) * (0.72 + 0.52 * bed_pebble);
                float caust_b1 = sin(wpx * 1.45 + wpz * 1.05 - w_time * 2.15 + bed_pebble * 2.2);
                float caust_b2 = cos(-wpx * 1.25 + wpz * 1.55 + w_time * 1.85);
                float bed_caust = pow(abs(caust_b1 * 0.55 + caust_b2 * 0.45), 2.4) * smoothstep(0.02, 0.35, wet_depth) * exp(-wet_depth * 0.55) * (1.0 - smoothstep(45.0, 145.0, dist));
                float3 pebble_col = mix(dry_pebble, sub_bed + float3(0.12, 0.24, 0.20) * bed_caust, max(wet_shore, is_carved_bed * riv_water_w));
                float3 emb_col = mix(float3(0.32, 0.33, 0.31), float3(0.14, 0.22, 0.12), 0.35 * cob_joint + 0.25 * grass_n2) * mix(1.0, 0.68, cob_joint);
                land_col = mix(land_col, pebble_col, max(shore_sand_w, is_carved_bed));
                land_col = mix(land_col, emb_col, emb_stone_w * 0.72);
                if (is_carved_bed > 0.5) {
                    surface_ao = mix(0.68, 0.96, smoothstep(-2.2, 0.0, in.world_pos.y));
                }
                if (bridge_deck > 0.005) {
                    float br_edge = max(
                        max(euv_box_band(abs(wpz + 118.0), 3.7, 4.4, fw_z), euv_box_band(abs(wpz), 3.7, 4.4, fw_z)),
                        euv_box_band(abs(wpz - 118.0), 3.7, 4.4, fw_z)
                    );
                    float3 br_col = mix(float3(0.35, 0.34, 0.32) * cob_var * mix(1.0, 0.72, cob_joint), float3(0.48, 0.46, 0.42), br_edge);
                    land_col = mix(land_col, br_col, bridge_deck);
                }
                float seawall_coping = euv_box_band(wpx, 142.4, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                float seawall_lip = euv_box_band(wpx, 143.65, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                float sea_spray = exp(-max(144.0 - wpx, 0.0) * 0.65) * smoothstep(77.8, 78.4, d_spine) * estuary_open;
                float3 coping_col = mix(float3(0.42, 0.44, 0.46), float3(0.22, 0.24, 0.27), seawall_lip) * (1.0 - 0.28 * sea_spray);
                base_col = mix(land_col, coping_col, seawall_coping);
                metallic = 0.0;
                float plaza_damp = smoothstep(0.56, 0.78, euv_scene_noise(float2(wpx * 0.14 + 2.1, wpz * 0.14 - 3.7))) * (1.0 - park_w);
                roughness = mix(mix(0.82, 0.50, plaza_damp), 0.90, park_w);
                roughness = mix(roughness, 0.54, max(sea_spray, shore_sand_w * 0.7));
                env_boost = mix(0.84, 0.52, park_w);
                if (in.world_pos.y > 0.12) {
                    float mtn_h = in.world_pos.y;
                    float mtn_w = smoothstep(0.12, 3.2, mtn_h);
                    float rock_n1 = euv_scene_noise(float2(wpx * 0.045 + mtn_h * 0.12, wpz * 0.045 - mtn_h * 0.09));
                    float rock_n2 = euv_scene_noise(float2(wpx * 0.22 - 4.1, wpz * 0.22 + mtn_h * 0.48));
                    float strata = 0.5 + 0.5 * sin(mtn_h * 1.15 + rock_n1 * 3.8);
                    float3 foothill_col = mix(float3(0.085, 0.195, 0.068), float3(0.135, 0.225, 0.082), grass_n1);
                    float3 alpine_pine = mix(float3(0.062, 0.138, 0.062), float3(0.115, 0.165, 0.075), grass_n2);
                    float3 granite_col = mix(float3(0.22, 0.23, 0.25), float3(0.42, 0.41, 0.39), rock_n1 * 0.55 + strata * 0.45) * (0.85 + 0.28 * rock_n2);
                    float3 veg_col = mix(foothill_col, alpine_pine, smoothstep(10.0, 28.0, mtn_h));
                    float slope_rock = smoothstep(0.965, 0.855, norm.y);
                    float elev_rock = smoothstep(24.0, 46.0, mtn_h + (rock_n1 - 0.5) * 8.0);
                    float rock_w = clamp(max(slope_rock, elev_rock), 0.0, 1.0);
                    float3 mtn_col = mix(veg_col, granite_col, rock_w);
                    float high_scree = smoothstep(46.0, 60.0, mtn_h + (rock_n2 - 0.5) * 6.0) * smoothstep(0.84, 0.96, norm.y);
                    mtn_col = mix(mtn_col, float3(0.68, 0.70, 0.72), high_scree * 0.52);
                    base_col = mix(base_col, mtn_col, mtn_w);
                    roughness = mix(roughness, mix(0.88, 0.94, rock_w), mtn_w);
                    env_boost = mix(env_boost, 0.44, mtn_w);
                    surface_ao = mix(surface_ao, mix(0.76, 1.0, smoothstep(0.70, 0.98, norm.y)), mtn_w);
                }
                if (riv_water_w <= 0.005) {
                    surface_ao = mix(mix(0.86, 0.96, seawall_coping) * (1.0 - 0.28 * seawall_lip), 0.92, park_w);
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
                float road_wet_ctrl = smoothstep(0.22, 0.09, roughness);
                float puddle_fade = 1.0 - smoothstep(64.0, 165.0, dist);
                float wet_field = 0.0;
                float wet_porosity = 0.0;
                float water_mask = 0.0;
                float w_depth = 0.0;
                if (puddle_fade > 0.005 && om_curb > 0.005) {
                    float n0 = euv_scene_noise(float2(wpx * 0.13 + 3.1, wpz * 0.075 - 1.7));
                    float n1 = euv_scene_noise(float2(wpx * 0.38 - 5.4, wpz * 0.22 + 2.9));
                    float n2 = euv_scene_noise(float2(wpx * 1.45 + 8.7, wpz * 1.05 - 4.3));
                    wet_field = n0 * 0.56 + n1 * 0.28 + n2 * 0.16 + tire_wear * 0.13 + gutter_band * 0.17 - center_crown * 0.22;
                    wet_porosity = max(smoothstep(0.45, 0.60, wet_field) * om_curb * puddle_fade, road_wet_ctrl * 0.92 * om_curb);
                    float shore_micro = (agg_h - 0.5) * 0.058 * (0.28 + 0.72 * micro_fade) + (n2 - 0.5) * 0.045;
                    float puddle_h = wet_field + shore_micro;
                    float shore_w = clamp(0.020 + fw_xz * 0.042, 0.020, 0.095);
                    water_mask = max(
                        smoothstep(0.60 - shore_w, 0.60 + shore_w, puddle_h) * om_curb * curb_pool_guard * puddle_fade,
                        road_wet_ctrl * (0.78 + 0.16 * n0) * om_curb * curb_pool_guard * puddle_fade
                    );
                    w_depth = max(clamp((wet_field - 0.58) * 3.8, 0.0, 1.0), road_wet_ctrl * 0.26) * water_mask;
                }
                float agg_bump_w = (1.0 - smoothstep(8.0, 36.0, dist)) * (1.0 - smoothstep(0.025, 0.13, fw_xz)) * om_curb;
                if (agg_bump_w > 0.01) {
                    float agg_bx = euv_scene_noise(float2((wpx + 0.022) * 24.0 + 7.3, wpz * 24.0 - 4.1));
                    float agg_bz = euv_scene_noise(float2(wpx * 24.0 + 7.3, (wpz + 0.022) * 24.0 - 4.1));
                    float bump_amp = 0.22 * agg_bump_w * mix(1.0, 0.52, wet_porosity);
                    norm = normalize(float3((agg_b - agg_bx) * bump_amp, 1.0, (agg_b - agg_bz) * bump_amp));
                }
                float2 total_ripple = float2(0.0);
                float ripple_fade = (1.0 - smoothstep(24.0, 72.0, dist)) * (1.0 - smoothstep(0.05, 0.22, fw_xz)) * smoothstep(0.03, 0.26, w_depth);
                if (water_mask > 0.005) {
                    if (ripple_fade > 0.005) {
                        float rw1 = wpx * 2.4 + wpz * 1.5 - w_time * 1.85;
                        float rw2 = -wpx * 1.8 + wpz * 3.1 - w_time * 2.35;
                        float2 wind_g = float2(cos(rw1) * 2.4 - cos(rw2) * 1.8, cos(rw1) * 1.5 + cos(rw2) * 3.1) * 0.0028;
                        float2 r_uv = float2(wpx, wpz) * 0.62;
                        float2 r_cell = floor(r_uv);
                        float2 r_f = fract(r_uv) - 0.5;
                        float r_seed = euv_scene_hash(r_cell);
                        float r_cyc = fract(w_time * 0.45 + r_seed * 6.2831);
                        float2 r_ctr = (float2(fract(r_seed * 17.3), fract(r_seed * 31.7)) - 0.5) * 0.42;
                        float2 r_d = r_f - r_ctr;
                        float r_dist = length(r_d);
                        float r_rad = r_cyc * 0.44;
                        float r_dr = (r_dist - r_rad) * 20.0;
                        float r_env = exp(-(r_dr * r_dr)) * (1.0 - r_cyc) * smoothstep(0.0, 0.08, r_cyc) * smoothstep(0.45, 0.24, r_dist);
                        float r_w = sin((r_dist - r_rad) * 46.0) * r_env * step(0.42, r_seed);
                        float2 drop_g = (r_d / max(r_dist, 0.015)) * (r_w * 0.012);
                        total_ripple = clamp((wind_g + drop_g) * ripple_fade, float2(-0.018), float2(0.018));
                    }
                    water_norm = normalize(float3(-total_ripple.x, 1.0, -total_ripple.y));
                }
                float3 dry_road = (base_col * 0.94 + float3(0.012, 0.014, 0.018))
                    * (1.0 + grain_n * 0.28 * micro_fade)
                    * (1.0 - 0.14 * tire_wear)
                    * (1.0 - 0.22 * gutter_band);
                float3 road_col = dry_road;
                float dash_on = euv_box_pulse(road_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                float lane_w = euv_box_band(abs_u, 3.30, 3.46, fw_u) * dash_on * om_curb;
                float shoulder_w = euv_box_band(abs_u, 9.15, 9.35, fw_u) * om_curb;
                float white_w = max(shoulder_w, lane_w);
                if (white_w > 0.005) {
                    float pv = 0.92 + grain_n * 0.14 * micro_fade;
                    road_col = mix(road_col, float3(0.84, 0.87, 0.92) * pv, white_w * 0.92);
                }
                float3 damp_col = pow(max(road_col, float3(1.0e-4)), float3(1.35)) * 0.56;
                float3 surf_road_col = mix(road_col, damp_col, wet_porosity);
                float3 sub_col = damp_col;
                if (water_mask > 0.005) {
                    float2 ref_shift = (-view_dir.xz / max(view_dir.y + 0.35, 0.35)) * (w_depth * 0.032) + total_ripple * (w_depth * 1.65);
                    float sub_u = road_u + dot(ref_shift, rad_dir);
                    float sub_abs_u = abs(sub_u);
                    float sub_s = road_s + dot(ref_shift, tan_dir);
                    float sub_agg = (micro_fade > 0.005) ? (euv_scene_noise(float2((wpx + ref_shift.x) * 24.0 + 7.3, (wpz + ref_shift.y) * 24.0 - 4.1)) - 0.5) : 0.0;
                    float3 sub_base = (base_col * 0.94 + float3(0.012, 0.014, 0.018))
                        * (1.0 + sub_agg * 0.24 * micro_fade)
                        * (1.0 - 0.14 * tire_wear)
                        * (1.0 - 0.22 * gutter_band);
                    float sd_on = euv_box_pulse(sub_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                    float sl_w = euv_box_band(sub_abs_u, 3.30, 3.46, fw_u) * sd_on * om_curb;
                    float ss_w = euv_box_band(sub_abs_u, 9.15, 9.35, fw_u) * om_curb;
                    float sw_w = max(ss_w, sl_w);
                    if (sw_w > 0.005) {
                        sub_base = mix(sub_base, float3(0.84, 0.87, 0.92) * (0.90 + sub_agg * 0.12 * micro_fade), sw_w * 0.92);
                    }
                    float3 sub_damp = pow(max(sub_base, float3(1.0e-4)), float3(1.35)) * 0.58;
                    float3 beer_atten = exp(-w_depth * float3(1.15, 0.88, 0.72));
                    float meniscus_rim = 1.0 - 0.18 * (1.0 - smoothstep(0.0, 0.22, w_depth));
                    sub_col = sub_damp * beer_atten * meniscus_rim;
                }
                float curb_joint = euv_box_pulse(road_s * 0.833, 0.0, 0.045, fw_s * 0.833);
                float curb_bevel = euv_box_band(abs_u, 10.22, 10.42, fw_u);
                float3 curb_col = mix(float3(0.42, 0.43, 0.45), float3(0.50, 0.51, 0.52), curb_bevel)
                    * mix(1.0, 0.72, curb_joint)
                    * (1.0 + grain_n * 0.14 * micro_fade);
                float slab_s = road_s * 0.50;
                float slab_u = (abs_u - 10.8) * 0.625;
                float slab_js = euv_box_pulse(slab_s, 0.0, 0.036, fw_s * 0.50);
                float slab_ju = euv_box_pulse(slab_u, 0.0, 0.045, fw_u * 0.625);
                float slab_joint = clamp(slab_js + slab_ju - slab_js * slab_ju, 0.0, 1.0);
                float slab_h = euv_scene_hash(float2(floor(slab_s), floor(slab_u)));
                float slab_var = 0.92 + 0.16 * mix(0.5, slab_h, 1.0 - smoothstep(0.08, 0.28, fw_xz));
                float tactile_w = euv_box_band(abs_u, 10.84, 11.16, fw_u);
                float walk_damp = smoothstep(0.52, 0.74, euv_scene_noise(float2(wpx * 0.18 - 1.4, wpz * 0.18 + 3.2))) * walk_w;
                float3 walk_slab = float3(0.32, 0.33, 0.35) * slab_var * mix(1.0, 0.66, slab_joint) * (1.0 + grain_n * 0.16 * micro_fade);
                walk_slab = mix(walk_slab, float3(0.56, 0.46, 0.24) * (0.90 + 0.18 * grain_n * micro_fade), tactile_w * 0.58);
                float3 walk_col = mix(walk_slab, walk_slab * 0.68, walk_damp * 0.65);
                base_col = mix(mix(surf_road_col, curb_col, curb_w), walk_col, walk_w);
                metallic = 0.0;
                float dry_rough = mix(0.88, 0.76, tire_wear);
                float damp_rough = mix(dry_rough, 0.38, wet_porosity);
                roughness = mix(mix(damp_rough, 0.74, curb_w), mix(0.82, 0.44, walk_damp), walk_w);
                env_boost = 0.88;
                clearcoat = 0.0;
                surface_ao = mix(1.0, 0.68, smoothstep(9.8, 14.2, abs_u));
                water_surface = water_mask;
                water_rough = 0.026;
                water_sub_col = sub_col;
                float l_phase = road_s * (40.0 / 962.12386);
                float l_idx = floor(l_phase + 0.5);
                float ds_lamp = (l_idx - l_phase) * 24.0531;
                float du_lamp = ((road_u >= 0.0) ? 10.6 : -10.6) - road_u;
                float3 to_lamp = float3(rad_dir.x * du_lamp + tan_dir.x * ds_lamp, 6.8, rad_dir.y * du_lamp + tan_dir.y * ds_lamp);
                float d2_lamp = dot(to_lamp, to_lamp);
                float lamp_att = 1.0 / (1.0 + d2_lamp * 0.026);
                float3 lamp_dir = to_lamp * rsqrt(max(d2_lamp, 0.1));
                float l_ndl = max(dot(norm, lamp_dir), 0.0);
                float3 lamp_h = normalize(view_dir + lamp_dir);
                float l_ndh = max(dot(norm, lamp_h), 0.0);
                float l_a2 = max(roughness * roughness * roughness * roughness, 0.018);
                float l_den = l_ndh * l_ndh * (l_a2 - 1.0) + 1.0;
                float l_spec = min(l_a2 / max(3.14159265 * l_den * l_den, 0.0005), 6.0);
                float lp_h = fract(abs(l_idx) * 0.25);
                float3 lamp_col = (lp_h < 0.50) ? float3(1.22, 0.84, 0.38) : float3(1.16, 1.14, 1.10);
                local_lamp_light = lamp_col * (lamp_att * l_ndl) * (base_col * 0.48 + float3(0.02 + 0.06 * wet_porosity) * l_spec);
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
    } else if (in.detail_mode > 1.5 && in.detail_mode < 2.5) {
        float world_y = in.world_pos.y;
        surface_ao = mix(0.54, 1.0, smoothstep(0.0, 4.2, max(world_y, 0.0)));
        if (norm.y > 0.70 && in.submat_mode < 0.5) {
            float roof_u = euv_box_pulse(in.world_pos.x * 0.35, 0.0, 0.04, max(fw_p.x, 0.01) * 0.35);
            float roof_v = euv_box_pulse(in.world_pos.z * 0.35, 0.0, 0.04, max(fw_p.z, 0.01) * 0.35);
            float roof_seam = clamp(roof_u + roof_v - roof_u * roof_v, 0.0, 1.0);
            float roof_gr = euv_scene_noise(in.world_pos.xz * 4.5) - 0.5;
            base_col = (base_col * 0.42 + float3(0.16, 0.17, 0.19)) * mix(1.0, 0.72, roof_seam) * (1.0 + roof_gr * 0.14);
            metallic = 0.08;
            roughness = 0.84;
            env_boost = 0.65;
        } else if (abs(norm.y) < 0.55 && in.submat_mode < 0.5) {
            float2 horiz_n = norm.xz;
            float horiz_len = max(length(horiz_n), 1.0e-4);
            float2 wall_tan = float2(-horiz_n.y, horiz_n.x) / horiz_len;
            float u_coord = dot(in.world_pos.xz, wall_tan);
            float fw_u_w = max(max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dfdx(u_coord)) + abs(dfdy(u_coord))), 0.0005);
            float fw_y_w = max(fw_p.y, 0.0005);
            float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
            float mat_fade = 1.0 - smoothstep(45.0, 165.0, dist);
            float is_glass_tower = step(0.55, metallic);
            float is_brick_wall = (1.0 - is_glass_tower) * step(base_col.g * 1.20, base_col.r);
            float is_stone_wall = (1.0 - is_glass_tower) * (1.0 - is_brick_wall) * step(base_col.b * 1.04, base_col.r);
            float3 arch_wall_col = base_col;
            float arch_wall_rough = roughness;
            if (is_brick_wall > 0.5 && mat_fade > 0.01) {
                float b_row = floor(world_y * 6.2);
                float b_u = u_coord * 2.1 + 0.5 * fract(b_row * 0.5);
                float b_v = world_y * 6.2;
                float m_u = euv_box_pulse(b_u, 0.0, 0.085, fw_u_w * 2.1);
                float m_v = euv_box_pulse(b_v, 0.0, 0.14, fw_y_w * 6.2);
                float mortar = clamp(m_u + m_v - m_u * m_v, 0.0, 1.0) * mat_fade;
                float b_h = euv_scene_hash(float2(floor(b_u), b_row));
                float b_coh = 1.0 - smoothstep(0.14, 0.36, max(fw_u_w * 2.1, fw_y_w * 6.2));
                float3 brick_t = base_col * (0.84 + 0.32 * mix(0.5, b_h, b_coh));
                arch_wall_col = mix(brick_t, float3(0.46, 0.43, 0.39), mortar * 0.72);
                arch_wall_rough = mix(0.76, 0.90, mortar);
            } else if (is_stone_wall > 0.5 && mat_fade > 0.01) {
                float s_row = floor(world_y * 1.35);
                float s_u = u_coord * 0.72 + 0.5 * fract(s_row * 0.5);
                float s_v = world_y * 1.35;
                float j_u = euv_box_pulse(s_u, 0.0, 0.045, fw_u_w * 0.72);
                float j_v = euv_box_pulse(s_v, 0.0, 0.060, fw_y_w * 1.35);
                float joint = clamp(j_u + j_v - j_u * j_v, 0.0, 1.0) * mat_fade;
                float s_h = euv_scene_hash(float2(floor(s_u), s_row));
                float s_coh = 1.0 - smoothstep(0.12, 0.34, max(fw_u_w * 0.72, fw_y_w * 1.35));
                float vein = euv_scene_noise(float2(u_coord * 1.4, world_y * 2.8)) - 0.5;
                float cornice = euv_box_pulse(world_y * 0.33, 0.0, 0.09, fw_y_w * 0.33) * mat_fade;
                arch_wall_col = base_col * (0.88 + 0.22 * mix(0.5, s_h, s_coh) + vein * 0.10 * mat_fade) * mix(1.0, 0.68, joint);
                arch_wall_col = mix(arch_wall_col, arch_wall_col * 1.18, cornice * 0.65);
                arch_wall_rough = mix(0.64, 0.84, joint);
            } else if (is_glass_tower < 0.5 && mat_fade > 0.01) {
                float flute = euv_box_pulse(u_coord * 2.4, 0.0, 0.32, fw_u_w * 2.4) * mat_fade;
                float panel_v = euv_box_pulse(world_y * 0.33, 0.0, 0.05, fw_y_w * 0.33) * mat_fade;
                float conc_n = (euv_scene_noise(float2(u_coord * 2.2, world_y * 2.2)) - 0.5) * 0.12 * mat_fade;
                arch_wall_col = base_col * (0.88 + 0.18 * flute + conc_n) * mix(1.0, 0.70, panel_v);
                arch_wall_rough = mix(0.70, 0.86, panel_v);
            }
            if (world_y < 3.45) {
                float su_s = u_coord * 0.26;
                float fw_su_s = max(fw_u_w * 0.26, 0.0005);
                float fy_s = clamp(world_y / 3.45, 0.0, 1.0);
                float fw_fy_s = max(fw_y_w / 3.45, 0.0005);
                float pane_w = euv_box_pulse(su_s, 0.11, 0.89, fw_su_s) * euv_box_band(fy_s, 0.18, 0.89, fw_fy_s) * dist_fade;
                float sh = euv_scene_hash(float2(floor(su_s), 7.0));
                float3 shop_glow = (sh < 0.42) ? float3(1.22, 0.84, 0.40) : ((sh < 0.68) ? float3(1.04, 0.70, 0.32) : ((sh < 0.84) ? float3(0.96, 0.98, 1.04) : float3(0.0)));
                float shop_coh = 1.0 - smoothstep(0.08, 0.22, max(fw_su_s, fw_fy_s));
                float3 shop_eff = mix(float3(0.74, 0.60, 0.42), shop_glow, shop_coh);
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
                float3 wall_base = mix(arch_wall_col, base_col * spandrel, is_glass_tower);
                float ch = euv_scene_hash(float2(floor(su), floor(sy)));
                float room_lvl = 0.68 + fract(ch * 17.3) * 0.45;
                float blind_grad = clamp(0.48 + 0.66 * (1.0 - fy_win), 0.38, 1.14);
                float cell_detail = 1.0 - smoothstep(0.10, 0.28, max(fw_su, fw_sy));
                float eff_blind = mix(0.81, blind_grad, cell_detail);
                float3 cell_em = float3(0.0);
                float cell_glass_mul = clamp(0.36 + 0.22 * fy_win, 0.32, 0.62);
                if (ch < 0.24) {
                    cell_glass_mul = 0.86;
                    cell_em = float3(1.28, 0.88, 0.42) * (room_lvl * eff_blind);
                } else if (ch < 0.36) {
                    cell_glass_mul = 0.84;
                    cell_em = float3(1.06, 0.70, 0.32) * (room_lvl * eff_blind);
                } else if (ch < 0.45) {
                    cell_glass_mul = 0.88;
                    cell_em = float3(0.96, 0.98, 1.04) * (room_lvl * eff_blind * 0.82);
                } else if (ch < 0.50) {
                    cell_glass_mul = 0.84;
                    cell_em = float3(0.50, 0.66, 0.88) * (room_lvl * eff_blind * 0.72);
                }
                float3 mean_em = float3(0.36, 0.28, 0.18);
                base_col = mix(wall_base, base_col * mix(0.65, cell_glass_mul, cell_detail), pane_w);
                emissive += mix(mean_em, cell_em, cell_detail) * pane_w;
                roughness = mix(arch_wall_rough, mix(0.26, 0.10, cell_detail), pane_w);
                env_boost = mix(mix(0.72, 1.05, is_glass_tower), 1.60, pane_w);
            }
        }
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (in.detail_mode > 2.5 && in.detail_mode < 3.5 && norm.y > 0.80) {
        float2 wp = in.world_pos.xz;
        float w_time = u.sky_horizon_tod.w;
        float warp_a = euv_scene_noise(float2(wp.x * 0.075 - w_time * 0.14, wp.y * 0.065 + w_time * 0.09)) * 2.4;
        float warp_b = euv_scene_noise(float2(wp.x * 0.19 + 4.2, wp.y * 0.17 - w_time * 0.22)) * 1.4;
        float aa1 = 1.0 / (1.0 + fw_xz * 0.42);
        float aa2 = 1.0 / (1.0 + fw_xz * 0.68);
        float aa3 = 1.0 / (1.0 + fw_xz * 1.25);
        float p1 = wp.x * 0.23 + wp.y * 0.11 + warp_a - w_time * 1.35;
        float p2 = -wp.x * 0.17 + wp.y * 0.31 + warp_b - w_time * 1.78;
        float p3 = wp.x * 0.57 - wp.y * 0.49 + warp_b * 0.7 - w_time * 2.45;
        float gx = cos(p1) * 0.23 * 0.12 * aa1 - cos(p2) * 0.17 * 0.095 * aa2 + cos(p3) * 0.57 * 0.048 * aa3;
        float gz = cos(p1) * 0.11 * 0.12 * aa1 + cos(p2) * 0.31 * 0.095 * aa2 - cos(p3) * 0.49 * 0.048 * aa3;
        float dist_damp = 1.0 - smoothstep(65.0, 260.0, dist) * 0.65;
        water_norm = normalize(float3(-gx * dist_damp, 1.0, -gz * dist_damp));
        norm = water_norm;
        water_crest = clamp((sin(p1) * 0.45 + sin(p2) * 0.35 + sin(p3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
        float cloud_var = 0.84 + 0.24 * euv_scene_noise(float2(wp.x * 0.018 - w_time * 0.025, wp.y * 0.018 + w_time * 0.015));
        water_sub_col = float3(0.005, 0.044, 0.118) * cloud_var;
        water_surface = 1.0;
        water_is_ocean = 1.0;
        water_rough = 0.042;
        surface_ao = 1.0;
    } else if (in.detail_mode > 3.5 && in.detail_mode < 4.5 && in.submat_mode < 0.5) {
        float2 horiz_n = norm.xz;
        float horiz_len = max(length(horiz_n), 1.0e-4);
        float2 wall_tan = float2(-horiz_n.y, horiz_n.x) / horiz_len;
        float u_coord = (abs(norm.y) < 0.65) ? dot(in.world_pos.xz, wall_tan) : in.world_pos.x;
        float v_coord = (abs(norm.y) < 0.65) ? in.world_pos.y : in.world_pos.z;
        float fw_u_m = max((abs(norm.y) < 0.65) ? max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dfdx(u_coord)) + abs(dfdy(u_coord))) : fw_p.x, 0.001);
        float fw_v_m = max((abs(norm.y) < 0.65) ? fw_p.y : fw_p.z, 0.001);
        float m_fade = 1.0 - smoothstep(45.0, 175.0, dist);
        float row = floor(v_coord * 6.0);
        float bu = u_coord * 2.2 + 0.5 * fract(row * 0.5);
        float bv = v_coord * 6.0;
        float mu = euv_box_pulse(bu, 0.0, 0.09, fw_u_m * 2.2);
        float mv = euv_box_pulse(bv, 0.0, 0.15, fw_v_m * 6.0);
        float mortar = clamp(mu + mv - mu * mv, 0.0, 1.0) * m_fade;
        float bh = euv_scene_hash(float2(floor(bu), row));
        float bcoh = 1.0 - smoothstep(0.14, 0.38, max(fw_u_m * 2.2, fw_v_m * 6.0));
        float gr = (euv_scene_noise(float2(u_coord * 8.0, v_coord * 8.0)) - 0.5) * 0.14 * m_fade;
        base_col = mix(base_col * (0.82 + 0.34 * mix(0.5, bh, bcoh) + gr), float3(0.48, 0.45, 0.40), mortar * 0.75);
        metallic = 0.0;
        roughness = mix(0.78, 0.92, mortar);
        env_boost = 0.55;
        if (abs(norm.y) < 0.35 && in.world_pos.y > 2.4 && m_fade > 0.02) {
            float fw_wu = max(fw_u_m * 0.38, 0.0005);
            float fw_wv = max(fw_v_m * 0.31, 0.0005);
            float wu = euv_box_pulse(u_coord * 0.38, 0.24, 0.76, fw_wu);
            float wv = euv_box_pulse(in.world_pos.y * 0.31, 0.24, 0.80, fw_wv);
            float win_w = wu * wv * m_fade;
            float wh = euv_scene_hash(float2(floor(u_coord * 0.38), floor(in.world_pos.y * 0.31)));
            float apt_coh = 1.0 - smoothstep(0.10, 0.28, max(fw_wu, fw_wv));
            float3 apt_em = (wh < 0.38) ? float3(1.12, 0.78, 0.38) : ((wh < 0.52) ? float3(0.82, 0.86, 0.92) : float3(0.0));
            float3 apt_mean_em = float3(0.54, 0.42, 0.27);
            base_col = mix(base_col, float3(0.08, 0.12, 0.18), win_w);
            emissive += mix(apt_mean_em, apt_em, apt_coh) * (win_w * 0.65);
            roughness = mix(roughness, mix(0.28, 0.16, apt_coh), win_w);
            env_boost = mix(env_boost, 1.35, win_w);
        }
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (in.detail_mode > 4.5 && in.detail_mode < 5.5 && in.submat_mode < 0.5) {
        float2 horiz_n = norm.xz;
        float horiz_len = max(length(horiz_n), 1.0e-4);
        float2 wall_tan = float2(-horiz_n.y, horiz_n.x) / horiz_len;
        float u_coord = (abs(norm.y) < 0.65) ? dot(in.world_pos.xz, wall_tan) : in.world_pos.x;
        float v_coord = (abs(norm.y) < 0.65) ? in.world_pos.y : in.world_pos.z;
        float fw_u_s = max((abs(norm.y) < 0.65) ? max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dfdx(u_coord)) + abs(dfdy(u_coord))) : fw_p.x, 0.001);
        float fw_v_s = max((abs(norm.y) < 0.65) ? fw_p.y : fw_p.z, 0.001);
        float s_fade = 1.0 - smoothstep(50.0, 190.0, dist);
        float row = floor(v_coord * 1.65);
        float su = u_coord * 0.95 + 0.5 * fract(row * 0.5);
        float sv = v_coord * 1.65;
        float ju = euv_box_pulse(su, 0.0, 0.06, fw_u_s * 0.95);
        float jv = euv_box_pulse(sv, 0.0, 0.08, fw_v_s * 1.65);
        float joint = clamp(ju + jv - ju * jv, 0.0, 1.0) * s_fade;
        float sh = euv_scene_hash(float2(floor(su), row));
        float scoh = 1.0 - smoothstep(0.12, 0.34, max(fw_u_s * 0.95, fw_v_s * 1.65));
        float sn = euv_scene_noise(float2(u_coord * 3.6, v_coord * 3.6));
        float moss = smoothstep(1.35, 0.10, in.world_pos.y) * smoothstep(0.38, 0.72, sn) * s_fade;
        base_col = base_col * (0.86 + 0.26 * mix(0.5, sh, scoh) + (sn - 0.5) * 0.14 * s_fade) * mix(1.0, 0.64, joint);
        base_col = mix(base_col, float3(0.11, 0.21, 0.08), moss * 0.45);
        metallic = 0.02;
        roughness = mix(0.76, 0.92, max(joint, moss));
        env_boost = 0.62;
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (in.detail_mode > 5.5 && in.detail_mode < 6.5) {
        bool is_leaf = (in.submat_mode < 0.5) || (in.submat_mode > 2.5);
        if (is_leaf) {
            float leaf_n1 = euv_scene_noise(float2(in.world_pos.x * 2.2 + in.world_pos.y * 1.7, in.world_pos.z * 2.2 - in.world_pos.y * 1.3));
            float leaf_n2 = euv_scene_noise(float2(in.world_pos.x * 6.8 - 2.1, in.world_pos.z * 6.8 + in.world_pos.y * 4.5));
            float crown_lift = smoothstep(0.0, 6.5, in.world_pos.y) * 0.16;
            float var_l = 0.78 + 0.34 * (leaf_n1 * 0.62 + leaf_n2 * 0.38) + crown_lift;
            base_col = base_col * var_l;
            metallic = 0.0;
            roughness = 0.84;
            clearcoat = 0.0;
            env_boost = 0.42;
            float back_dot = max(dot(view_dir, normalize(-sun_dir + norm * 0.35)), 0.0);
            float sss_fol = back_dot * back_dot * back_dot * (0.35 + 0.65 * max(sun_dir.y, 0.0));
            emissive += base_col * u.sun_color_ambient.rgb * (sss_fol * 0.36);
            surface_ao = mix(0.66, 1.0, smoothstep(-0.35, 0.75, norm.y));
        } else {
            float bark_grain = euv_scene_noise(float2((in.world_pos.x + in.world_pos.z) * 7.5, in.world_pos.y * 1.8));
            float bark_furrow = euv_scene_noise(float2((in.world_pos.x - in.world_pos.z) * 14.0, in.world_pos.y * 3.2));
            base_col = base_col * (0.80 + 0.32 * (bark_grain * 0.65 + bark_furrow * 0.35));
            metallic = 0.0;
            roughness = 0.90;
            clearcoat = 0.0;
            env_boost = 0.30;
            surface_ao = mix(0.72, 1.0, smoothstep(0.0, 2.2, in.world_pos.y));
        }
    } else if (in.detail_mode > 6.5 && in.detail_mode < 7.5) {
        float w_time = u.sky_horizon_tod.w;
        float3 cp = in.world_pos * 0.032 + float3(-w_time * 0.008, 0.0, w_time * 0.004);
        float p1 = euv_scene_noise(cp.xz + float2(cp.y * 0.8, -cp.y * 0.6));
        float p2 = euv_scene_noise(cp.xz * 2.35 + float2(4.2 - cp.y * 1.3, -3.1 + cp.y * 1.1));
        float p3 = euv_scene_noise(cp.xz * 4.90 + float2(-2.6, 5.8 + cp.y * 2.0));
        float puff = p1 * 0.54 + p2 * 0.30 + p3 * 0.16;
        float view_edge = clamp(dot(norm, view_dir), 0.0, 1.0);
        float edge_soft = smoothstep(0.08, 0.74, view_edge);
        float wrap_fade = smoothstep(388.0, 315.0, abs(in.world_pos.x)) * smoothstep(432.0, 355.0, abs(in.world_pos.z));
        float wisp_alpha = clamp(edge_soft * smoothstep(0.16, 0.74, puff * 0.58 + edge_soft * 0.62) * wrap_fade, 0.0, 0.84);
        if (wisp_alpha < 0.01) {
            discard_fragment();
        }
        float sun_lit = clamp(dot(norm, sun_dir) * 0.45 + 0.55, 0.0, 1.0);
        float top_lit = clamp(norm.y * 0.48 + 0.54 + (puff - 0.48) * 0.32, 0.0, 1.0);
        float lit_mix = clamp(top_lit * 0.68 + sun_lit * 0.32, 0.0, 1.0);
        float sun_fwd = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float silver = sun_fwd * sun_fwd * sun_fwd * sun_fwd * (1.0 - edge_soft * 0.55);
        float sun_luma = clamp(dot(u.sun_color_ambient.rgb, float3(0.30, 0.55, 0.15)), 0.16, 1.45);
        float3 under_c = mix(u.sky_zenith_aspect.rgb * 0.44 + u.sky_horizon_tod.rgb * 0.52, float3(0.46, 0.54, 0.66) * sun_luma, 0.46);
        float3 crown_c = float3(1.16, 1.14, 1.10) * sun_luma + u.sun_color_ambient.rgb * (0.20 + 0.48 * silver);
        base_col = mix(under_c, crown_c, lit_mix);
        emissive = base_col * 0.62;
        metallic = 0.0;
        roughness = 0.98;
        clearcoat = 0.0;
        env_boost = 0.14;
        surface_ao = mix(0.84, 1.0, lit_mix);
        out_alpha = wisp_alpha;
    } else if (in.detail_mode > 7.5 && in.detail_mode < 8.5 && norm.y > 0.75) {
        float2 wp = in.world_pos.xz;
        float w_time = u.sky_horizon_tod.w;
        float r_mz = clamp(wp.y, -267.81, 265.18);
        float r_cx = -92.0 + 9.0 * sin(r_mz * 0.022) + 3.5 * cos(r_mz * 0.048);
        float d_ns = length(float2(wp.x - r_cx, wp.y - r_mz));
        float r_enx = clamp(wp.x, -85.21, 162.0);
        float r_enz = -266.0 + 4.5 * sin(r_enx * 0.032);
        float fl_en = smoothstep(130.0, 160.0, r_enx) * 7.2;
        float d_en = max(length(float2(wp.x - r_enx, wp.y - r_enz)) - fl_en, 0.0);
        float r_esx = clamp(wp.x, -92.45, 162.0);
        float r_esz = 266.0 + 4.5 * sin(r_esx * 0.032);
        float fl_es = smoothstep(130.0, 160.0, r_esx) * 7.2;
        float d_es = max(length(float2(wp.x - r_esx, wp.y - r_esz)) - fl_es, 0.0);
        float d_est = min(d_en, d_es);
        float h_fil = clamp(0.5 + 0.5 * (d_est - d_ns) / 2.4, 0.0, 1.0);
        float d_riv_w = max(mix(d_est, d_ns, h_fil) - 2.4 * h_fil * (1.0 - h_fil), 0.0);
        float bed_y = -2.20 * (1.0 - smoothstep(3.2, 10.6, d_riv_w));
        float riv_depth = max(in.world_pos.y - bed_y, 0.0);
        if (riv_depth < 0.015) {
            discard_fragment();
        }
        float ocean_mix = smoothstep(126.0, 152.0, wp.x);
        float mouth_fade = 1.0 - smoothstep(145.5, 159.0, wp.x);
        if (mouth_fade < 0.01) {
            discard_fragment();
        }
        float rw_a = euv_scene_noise(float2(wp.x * 0.35 + w_time * 0.22, wp.y * 0.28 - w_time * 0.95)) * 2.2;
        float rw_b = euv_scene_noise(float2(wp.x * 0.92 - w_time * 0.38, wp.y * 0.85 - w_time * 1.18)) * 1.3;
        float rp1 = wp.x * 0.48 + wp.y * 0.34 + rw_a - w_time * 1.95;
        float rp2 = -wp.x * 0.75 + wp.y * 0.86 + rw_b - w_time * 2.65;
        float rp3 = wp.x * 1.65 - wp.y * 1.40 - w_time * 3.10;
        float aa_r = 1.0 / (1.0 + fw_xz * 0.60);
        float gx = (cos(rp1) * 0.48 * 0.085 - cos(rp2) * 0.75 * 0.048 + cos(rp3) * 1.65 * 0.016) * aa_r;
        float gz = (cos(rp1) * 0.34 * 0.085 + cos(rp2) * 0.86 * 0.048 - cos(rp3) * 1.40 * 0.016) * aa_r;
        float3 riv_norm = normalize(float3(-gx, 1.0, -gz));
        float riv_crest = clamp((sin(rp1) * 0.50 + sin(rp2) * 0.35 + sin(rp3) * 0.15) * 0.5 + 0.5, 0.0, 1.0);
        float depth_t = 1.0 - exp(-riv_depth * 0.92);
        float caust = pow(abs(sin(wp.x * 1.25 + wp.y * 0.95 + rw_a - w_time * 2.0)), 2.0) * (1.0 - depth_t * 0.65);
        float3 shallow_c = float3(0.065, 0.310, 0.275);
        float3 deep_c = float3(0.010, 0.095, 0.135);
        float3 riv_sub = mix(shallow_c, deep_c, depth_t) + float3(0.042, 0.145, 0.130) * caust;
        if (ocean_mix > 0.001) {
            float ow_a = euv_scene_noise(float2(wp.x * 0.075 - w_time * 0.14, wp.y * 0.065 + w_time * 0.09)) * 2.4;
            float ow_b = euv_scene_noise(float2(wp.x * 0.19 + 4.2, wp.y * 0.17 - w_time * 0.22)) * 1.4;
            float op1 = wp.x * 0.23 + wp.y * 0.11 + ow_a - w_time * 1.35;
            float op2 = -wp.x * 0.17 + wp.y * 0.31 + ow_b - w_time * 1.78;
            float op3 = wp.x * 0.57 - wp.y * 0.49 + ow_b * 0.7 - w_time * 2.45;
            float ogx = cos(op1) * 0.23 * 0.12 - cos(op2) * 0.17 * 0.095 + cos(op3) * 0.57 * 0.048;
            float ogz = cos(op1) * 0.11 * 0.12 + cos(op2) * 0.31 * 0.095 - cos(op3) * 0.49 * 0.048;
            float3 oc_norm = normalize(float3(-ogx, 1.0, -ogz));
            float oc_crest = clamp((sin(op1) * 0.45 + sin(op2) * 0.35 + sin(op3) * 0.20) * 0.5 + 0.5, 0.0, 1.0);
            float shore_d_est = max(wp.x - 144.0, 0.0);
            float shallow_est = exp(-shore_d_est * 0.055);
            float cloud_est = 0.84 + 0.24 * euv_scene_noise(float2(wp.x * 0.018 - w_time * 0.025, wp.y * 0.018 + w_time * 0.015));
            float3 oc_sub = mix(float3(0.005, 0.044, 0.118), float3(0.018, 0.165, 0.205), shallow_est) * cloud_est;
            water_norm = normalize(mix(riv_norm, oc_norm, ocean_mix));
            water_crest = mix(riv_crest, oc_crest, ocean_mix);
            water_sub_col = mix(riv_sub, oc_sub, ocean_mix);
        } else {
            water_norm = riv_norm;
            water_crest = riv_crest;
            water_sub_col = riv_sub;
        }
        norm = water_norm;
        float shore_foam = smoothstep(0.32, 0.03, riv_depth) * (0.45 + 0.55 * euv_scene_noise(float2(wp.x * 1.6, wp.y * 1.6 - w_time * 1.05))) * (1.0 - ocean_mix * 0.85);
        water_foam = clamp(shore_foam * 0.68, 0.0, 0.76);
        water_surface = 1.0;
        water_is_ocean = mix(0.85, 1.0, ocean_mix);
        water_rough = mix(0.032, 0.042, ocean_mix);
        surface_ao = 1.0;
        float ndv_r = max(dot(water_norm, view_dir), 0.002);
        float om_r = 1.0 - ndv_r;
        float fres_r = 0.02 + 0.98 * (om_r * om_r * om_r * om_r * om_r);
        out_alpha = clamp(max(depth_t * 0.88 + 0.14, fres_r * 0.92 + water_foam * 0.90), 0.16, 0.95) * mouth_fade;
    } else if (in.detail_mode < 0.5 && in.submat_mode < 1.5) {
        surface_ao = mix(0.62, 1.0, smoothstep(0.05, 0.72, in.world_pos.y));
        if (in.submat_mode < 0.5 && (metallic > 0.22 || roughness < 0.36)) {
            clearcoat = 1.0;
            env_boost = 1.24;
        }
    }
    float3 dndx = dfdx(norm);
    float3 dndy = dfdy(norm);
    float norm_var = clamp(dot(dndx, dndx) + dot(dndy, dndy), 0.0, 0.50);
    float3 dwnx = dfdx(water_norm);
    float3 dwny = dfdy(water_norm);
    float wn_var = clamp(dot(dwnx, dwnx) + dot(dwny, dwny), 0.0, 0.35);
    float rough_aa = sqrt(clamp(roughness * roughness + min(norm_var * 0.50, 0.18), 0.0025, 1.0));
    float3 hv_raw = view_dir + sun_dir;
    float hv_len = length(hv_raw);
    float3 half_vec = (hv_len > 1.0e-4) ? (hv_raw / hv_len) : norm;
    float ndl = max(dot(norm, sun_dir), 0.0);
    float ndv = max(dot(norm, view_dir), 0.002);
    float ndh = max(dot(norm, half_vec), 0.0);
    float hdv = max(dot(half_vec, view_dir), 0.0);
    float om_hdv = 1.0 - hdv;
    float om_hdv2 = om_hdv * om_hdv;
    float fresnel_h = om_hdv2 * om_hdv2 * om_hdv;
    float om_ndv = 1.0 - ndv;
    float om_ndv2 = om_ndv * om_ndv;
    float fresnel_v = om_ndv2 * om_ndv2 * om_ndv;
    float r2 = rough_aa * rough_aa;
    float a2 = max(r2 * r2, 0.0004);
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = min(a2 / max(3.14159265 * d_den * d_den, 0.0001), 48.0);
    float3 f0 = mix(float3(0.04), base_col, metallic);
    float3 fresnel = f0 + (float3(1.0) - f0) * fresnel_h;
    float k_g = (rough_aa + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    float3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    if (clearcoat > 0.01) {
        float cc_a2 = clamp(0.0018 + norm_var * 0.35, 0.0018, 0.20);
        float cc_den = ndh * ndh * (cc_a2 - 1.0) + 1.0;
        float cc_ndf = min(cc_a2 / max(3.14159265 * cc_den * cc_den, 0.0001), 32.0);
        float cc_f = 0.04 + 0.96 * fresnel_h;
        spec += float3(cc_ndf * cc_f * 0.32 * clearcoat);
    }
    float3 kd = (float3(1.0) - fresnel) * (1.0 - metallic);
    float contact_shadow = mix(0.68, 1.0, surface_ao);
    float3 direct = (kd * base_col / 3.14159265 + spec) * u.sun_color_ambient.rgb * (ndl * 1.48 * contact_shadow);
    float sky_w = norm.y * 0.5 + 0.5;
    float side_w = 1.0 - abs(norm.y);
    float3 upper_gi = u.sky_zenith_aspect.rgb * 0.92 + u.sky_horizon_tod.rgb * 0.38;
    float3 lower_gi = u.sky_horizon_tod.rgb * 0.28 + float3(0.07, 0.06, 0.08);
    float3 city_bounce = (float3(0.20, 0.15, 0.14) + u.sky_horizon_tod.rgb * 0.22) * side_w;
    float3 hemi = mix(lower_gi, upper_gi, sky_w) + city_bounce * 0.45;
    float3 refl_dir = reflect(-view_dir, norm);
    float3 env_refl = euv_city_env_radiance(
        in.world_pos,
        refl_dir,
        sun_dir,
        u.sky_horizon_tod.rgb,
        u.sky_zenith_aspect.rgb,
        u.sun_color_ambient.rgb,
        rough_aa
    );
    float3 f_env = f0 + (max(float3(1.0 - rough_aa), f0) - f0) * fresnel_v;
    float3 cc_refl = (clearcoat > 0.01) ? (env_refl * ((0.04 + 0.96 * fresnel_v) * clearcoat * 0.94)) : float3(0.0);
    float3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi * surface_ao + (env_refl * f_env * env_boost + cc_refl) * (0.65 + 0.35 * surface_ao)) * (0.46 + u.sun_color_ambient.w);
    float3 hdr = direct + ambient + local_lamp_light + emissive;
    if (water_surface > 0.001) {
        float w_rough_aa = sqrt(clamp(water_rough * water_rough + min(wn_var * 0.65, 0.14) + clamp(dist * 0.00035, 0.0, 0.045), 0.0009, 0.55));
        float w_ndv = max(dot(water_norm, view_dir), 0.002);
        float w_ndl = max(dot(water_norm, sun_dir), 0.0);
        float w_ndh = max(dot(water_norm, half_vec), 0.0);
        float w_om = 1.0 - w_ndv;
        float w_om2 = w_om * w_om;
        float f_water_v = 0.02 + 0.98 * (w_om2 * w_om2 * w_om);
        float f_water_h = 0.02 + 0.98 * fresnel_h;
        float w_r2 = w_rough_aa * w_rough_aa;
        float w_a2 = max(w_r2 * w_r2, 0.00018);
        float w_den = w_ndh * w_ndh * (w_a2 - 1.0) + 1.0;
        float w_ndf = min(w_a2 / max(3.14159265 * w_den * w_den, 0.0001), 42.0);
        float w_kg = (w_rough_aa + 1.0);
        w_kg = (w_kg * w_kg) * 0.125;
        float w_gv = w_ndv / (w_ndv * (1.0 - w_kg) + w_kg);
        float w_gl = w_ndl / (w_ndl * (1.0 - w_kg) + w_kg);
        float3 w_sun_spec = u.sun_color_ambient.rgb * ((w_ndf * w_gv * w_gl * f_water_h) / max(4.0 * w_ndv * w_ndl, 0.001) * w_ndl * 1.48 * contact_shadow);
        float3 w_refl_dir = reflect(-view_dir, water_norm);
        float3 w_env_refl = (water_is_ocean > 0.5)
            ? mix(u.sky_horizon_tod.rgb, u.sky_zenith_aspect.rgb, smoothstep(0.0, 0.72, clamp(w_refl_dir.y, 0.0, 1.0)))
                + u.sun_color_ambient.rgb * (pow(max(dot(w_refl_dir, sun_dir), 1.0e-5), mix(96.0, 12.0, w_rough_aa)) * (1.45 - w_rough_aa * 0.9))
            : euv_city_env_radiance(
                in.world_pos,
                w_refl_dir,
                sun_dir,
                u.sky_horizon_tod.rgb,
                u.sky_zenith_aspect.rgb,
                u.sun_color_ambient.rgb,
                w_rough_aa
            );
        float3 sub_direct = (water_sub_col / 3.14159265) * u.sun_color_ambient.rgb * (max(sun_dir.y, 0.0) * 1.48 * contact_shadow);
        float3 sub_amb = water_sub_col * upper_gi * surface_ao * (0.46 + u.sun_color_ambient.w);
        float3 ocean_sss = float3(0.0);
        if (water_is_ocean > 0.001) {
            float sss_dot = max(dot(view_dir, normalize(-sun_dir + water_norm * 0.45)), 0.0);
            float sss_pow = sss_dot * sss_dot * sss_dot;
            ocean_sss = float3(0.04, 0.36, 0.34) * (sss_pow * smoothstep(0.20, 0.85, water_crest) * (0.55 + 0.45 * max(sun_dir.y, 0.0)) * water_is_ocean);
        }
        float3 sub_lit = sub_direct + sub_amb + water_lamp_diff + ocean_sss;
        float3 water_col = (1.0 - f_water_v) * sub_lit + f_water_v * w_env_refl * mix(0.76, 0.96, surface_ao) + w_sun_spec + water_lamp_spec;
        if (water_foam > 0.001) {
            float3 foam_lit = float3(0.84, 0.90, 0.94) * (u.sun_color_ambient.rgb * (max(sun_dir.y, 0.0) * 0.55) + upper_gi * 0.65);
            water_col = mix(water_col, foam_lit, water_foam);
        }
        hdr = mix(hdr, water_col + emissive, water_surface);
    }
    float v_sun = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
    float vs2 = v_sun * v_sun;
    float vs8 = (vs2 * vs2) * (vs2 * vs2);
    float3 haze_col = u.sky_horizon_tod.rgb + u.sun_color_ambient.rgb * (vs8 * 0.36);
    float height_fog = exp(-max(in.world_pos.y, 0.0) * 0.022);
    float fog_t = 1.0 - exp(-dist * u.sun_dir_fog.w * (0.72 + 0.45 * height_fog));
    hdr = mix(hdr, haze_col, clamp(fog_t, 0.0, 0.88));
    return float4(euv_scene_aces(hdr * u.camera_pos.w), out_alpha);
}
"#;
/// Lowercase device-name token identifying Apple Metal simulator drivers where `MTLBinaryArchive` serialization aborts.
#[cfg(any(target_os = "macos", target_os = "ios", test))]
pub(crate) const MTL_SIMULATOR_TOKEN: &str = "simulator";

/// Transient Metal surface failure returned when no drawable is available for presentation.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const ERR_METAL_DRAWABLE_UNAVAILABLE: &str =
    "Metal drawable unavailable; frame was not presented";

/// Lowercase device-name token identifying virtualized GPUs where `MTLBinaryArchive` serialization is unsafe.
#[cfg(any(target_os = "macos", target_os = "ios", test))]
pub(crate) const MTL_VIRTUAL_TOKEN: &str = "virtual";

/// Maximum safe single-axis dimension for DirectGPU image atlas uploads (`8192 px`, compatible across Metal, GLES3, Vulkan, and WebGL2).
pub(crate) const DIRECT_GPU_ATLAS_MAX_DIM: u32 = 8_192;

/// Maximum safe RGBA8 byte budget for a single DirectGPU image atlas (`64 MiB`).
pub(crate) const DIRECT_GPU_ATLAS_MAX_BYTES: usize = 67_108_864;

#[cfg(target_os = "macos")]
pub(crate) const MTL_MAX_TEXTURE_DIM: u32 = 16_384;
#[cfg(target_os = "ios")]
pub(crate) const MTL_MAX_TEXTURE_DIM: u32 = 8_192;

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_NS_STRING: &str = "NSString\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_NS_URL: &str = "NSURL\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_NS_ARRAY: &str = "NSArray\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_PIPELINE_DESC: &str = "MTLRenderPipelineDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_PASS_DESC: &str = "MTLRenderPassDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_TEX_DESC: &str = "MTLTextureDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_BINARY_ARCHIVE_DESC: &str = "MTLBinaryArchiveDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ALLOC: &str = "alloc\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_INIT: &str = "init\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RETAIN: &str = "retain\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_STRING_UTF8: &str = "stringWithUTF8String:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_FILE_URL_WITH_PATH: &str = "fileURLWithPath:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ARRAY_WITH_OBJECT: &str = "arrayWithObject:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_UTF8_STRING: &str = "UTF8String\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NAME: &str = "name\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_CMD_QUEUE: &str = "newCommandQueue\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_LIBRARY: &str = "newLibraryWithSource:options:error:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_FUNCTION: &str = "newFunctionWithName:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_PIPELINE_STATE: &str = "newRenderPipelineStateWithDescriptor:error:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_BINARY_ARCHIVE: &str = "newBinaryArchiveWithDescriptor:error:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ADD_PIPELINE_TO_ARCHIVE: &str =
    "addRenderPipelineFunctionsWithDescriptor:error:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SERIALIZE_TO_URL: &str = "serializeToURL:error:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_URL: &str = "setUrl:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_BINARY_ARCHIVES: &str = "setBinaryArchives:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VERTEX_FUNCTION: &str = "setVertexFunction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAGMENT_FUNCTION: &str = "setFragmentFunction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_COLOR_ATTACHMENTS: &str = "colorAttachments\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_OBJECT_AT_INDEX: &str = "objectAtIndexedSubscript:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_PIXEL_FORMAT: &str = "setPixelFormat:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_BLENDING_ENABLED: &str = "setBlendingEnabled:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_RGB_BLEND_OP: &str = "setRgbBlendOperation:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_ALPHA_BLEND_OP: &str = "setAlphaBlendOperation:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_SRC_RGB_BLEND: &str = "setSourceRGBBlendFactor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DST_RGB_BLEND: &str = "setDestinationRGBBlendFactor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_SRC_ALPHA_BLEND: &str = "setSourceAlphaBlendFactor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DST_ALPHA_BLEND: &str = "setDestinationAlphaBlendFactor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_TEX_2D_DESC: &str =
    "texture2DDescriptorWithPixelFormat:width:height:mipmapped:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_USAGE: &str = "setUsage:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_TEXTURE: &str = "newTextureWithDescriptor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_REPLACE_REGION: &str =
    "replaceRegion:mipmapLevel:withBytes:bytesPerRow:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_BUFFER: &str = "newBufferWithBytes:length:options:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_BUFFER_LENGTH: &str = "newBufferWithLength:options:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_CONTENTS: &str = "contents\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_CMD_BUFFER: &str = "commandBuffer\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RENDER_ENCODER: &str = "renderCommandEncoderWithDescriptor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_PIPELINE_STATE: &str = "setRenderPipelineState:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VERTEX_BUFFER: &str = "setVertexBuffer:offset:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VERTEX_BYTES: &str = "setVertexBytes:length:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAGMENT_TEXTURE: &str = "setFragmentTexture:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_SCISSOR_RECT: &str = "setScissorRect:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_DRAW_PRIMITIVES_INSTANCED: &str =
    "drawPrimitives:vertexStart:vertexCount:instanceCount:baseInstance:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_END_ENCODING: &str = "endEncoding\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_PRESENT_DRAWABLE: &str = "presentDrawable:\0";
#[cfg(all(any(target_os = "macos", target_os = "ios"), not(target_abi = "sim")))]
pub(crate) const MTL_SEL_ADD_PRESENTED_HANDLER: &str = "addPresentedHandler:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ADD_COMPLETED_HANDLER: &str = "addCompletedHandler:\0";
#[cfg(all(any(target_os = "macos", target_os = "ios"), not(target_abi = "sim")))]
pub(crate) const MTL_SEL_PRESENTED_TIME: &str = "presentedTime\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_STORAGE_MODE: &str = "storageMode\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_COPY_FROM_TEX_TO_BUF: &str = "copyFromTexture:sourceSlice:sourceLevel:sourceOrigin:sourceSize:toBuffer:destinationOffset:destinationBytesPerRow:destinationBytesPerImage:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const ENV_METAL_DISPLAY_SYNC: &str = "EUV_METAL_DISPLAY_SYNC";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const ENV_UNCAPPED_PRESENT: &str = "EUV_UNCAPPED_PRESENT";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ENV_VALUE_OFF: &str = "0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ENV_VALUE_FALSE: &str = "false";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ENV_VALUE_ON: &str = "1";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ENV_VALUE_TRUE: &str = "true";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_STATUS: &str = "status\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_WAIT_UNTIL_COMPLETED: &str = "waitUntilCompleted\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_GPU_START_TIME: &str = "GPUStartTime\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_GPU_END_TIME: &str = "GPUEndTime\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEXT_DRAWABLE: &str = "nextDrawable\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_TEXTURE: &str = "texture\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_WIDTH: &str = "width\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_HEIGHT: &str = "height\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RENDER_PASS_DESC: &str = "renderPassDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_TEXTURE: &str = "setTexture:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_LOAD_ACTION: &str = "setLoadAction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_STORE_ACTION: &str = "setStoreAction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_CLEAR_COLOR: &str = "setClearColor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DEVICE: &str = "setDevice:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAMEBUFFER_ONLY: &str = "setFramebufferOnly:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_MAX_DRAWABLE_COUNT: &str = "setMaximumDrawableCount:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DISPLAY_SYNC: &str = "setDisplaySyncEnabled:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DRAWABLE_SIZE: &str = "setDrawableSize:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RESPONDS_TO_SEL: &str = "respondsToSelector:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAGMENT_BYTES: &str = "setFragmentBytes:length:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAGMENT_BUFFER: &str = "setFragmentBuffer:offset:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_DRAW_INDEXED_INSTANCED: &str = "drawIndexedPrimitives:indexCount:indexType:indexBuffer:indexBufferOffset:instanceCount:baseVertex:baseInstance:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_TEXTURE_VIEW: &str =
    "newTextureViewWithPixelFormat:textureType:levels:slices:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_INDEX_TYPE_UINT32: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_TEXTURE_TYPE_2D: usize = 2;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VIEWPORT: &str = "setViewport:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRONT_FACING_WINDING: &str = "setFrontFacingWinding:\0";
/// Metal `MTLWindingCounterClockwise` (`1`) aligning `[[front_facing]]` with OpenGL/WebGL2 `GL_CCW`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_WINDING_COUNTER_CLOCKWISE: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_COMMIT: &str = "commit\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_WAIT_UNTIL_SCHEDULED: &str = "waitUntilScheduled\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_PRESENT: &str = "present\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_PRESENTS_WITH_TRANSACTION: &str = "setPresentsWithTransaction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RELEASE: &str = "release\0";
/// Display label for validated fallback shader precompilation state (CPU LUT + source hash warm).
pub(crate) const SHADER_STATE_LABEL_VALIDATED_FALLBACK: &str = "LUT + Hash Warm";

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_VERTEX: &str = "euv_ui_vertex";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_FRAGMENT: &str = "euv_ui_fragment";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_BLUR_VERTEX: &str = "euv_blur_vertex";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_BLUR_DOWN: &str = "euv_blur_downsample";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_BLUR_UP: &str = "euv_blur_upsample";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_3D_VERTEX: &str = "euv_3d_vertex";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_3D_FRAGMENT: &str = "euv_3d_fragment";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_OCEAN_VERTEX: &str = "euv_ocean_vertex";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_OCEAN_FRAGMENT: &str = "euv_ocean_fragment";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_OCEAN_VERT: &str = "euv_scene_ocean_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_OCEAN_FRAG: &str = "euv_scene_ocean_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_OCEAN_SKY_BAKE_FRAG: &str = "euv_scene_ocean_sky_bake_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_OCEAN_SKY_LUT_W: u32 = 512;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_OCEAN_SKY_LUT_H: u32 = 192;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_BOAT_VERT: &str = "euv_scene_boat_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_BOAT_FRAG: &str = "euv_scene_boat_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_3D_SKY_VERT: &str = "euv_scene_3d_sky_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_3D_SKY_FRAG: &str = "euv_scene_3d_sky_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_3D_MESH_VERT: &str = "euv_scene_3d_mesh_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_3D_MESH_FRAG: &str = "euv_scene_3d_mesh_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_PBR_SKY_VERT: &str = "euv_pbr_sky_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_PBR_SKY_FRAG: &str = "euv_pbr_sky_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_PBR_VERT: &str = "euv_pbr_scene_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_PBR_SKINNED_VERT: &str = "euv_pbr_scene_skinned_vert";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_FN_SCENE_PBR_FRAG: &str = "euv_pbr_scene_frag";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_DEPTH_STENCIL_DESC: &str = "MTLDepthStencilDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DEPTH_COMPARE_FN: &str = "setDepthCompareFunction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DEPTH_WRITE_ENABLED: &str = "setDepthWriteEnabled:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_NEW_DEPTH_STENCIL_STATE: &str = "newDepthStencilStateWithDescriptor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DEPTH_STENCIL_STATE: &str = "setDepthStencilState:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DEPTH_ATTACHMENT_PIXEL_FORMAT: &str =
    "setDepthAttachmentPixelFormat:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_DEPTH_ATTACHMENT: &str = "depthAttachment\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_CLEAR_DEPTH: &str = "setClearDepth:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_DEPTH32_FLOAT: usize = 252;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_COMPARE_FUNC_LESS: usize = 1;
/// Metal `MTLCompareFunctionLessEqual` (`3`) for Early-Z far-plane sky dome and read-only translucent passes.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_COMPARE_FUNC_LESS_EQUAL: usize = 3;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORE_ACTION_DONT_CARE: usize = 0;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_STORAGE_MODE_GPU: &str = "setStorageMode:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORAGE_MODE_PRIVATE_GPU: usize = 2;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_TEX_USAGE_RENDER_TARGET_GPU: usize = 4;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CLS_VERTEX_DESC: &str = "MTLVertexDescriptor\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ATTRIBUTES: &str = "attributes\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_LAYOUTS: &str = "layouts\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FORMAT: &str = "setFormat:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_OFFSET: &str = "setOffset:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_BUFFER_INDEX: &str = "setBufferIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_STRIDE: &str = "setStride:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_STEP_FUNCTION: &str = "setStepFunction:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_STEP_RATE: &str = "setStepRate:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VERTEX_DESC: &str = "setVertexDescriptor:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_VERTEX_FORMAT_FLOAT3: usize = 30;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_VERTEX_STEP_PER_VERTEX: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const GPU_DEVICE_APPLE_METAL: &str = "Apple Metal GPU";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ARCHIVE_FILE_PREFIX: &str = "euv-mtl-pipeline-";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ARCHIVE_FILE_SUFFIX: &str = ".metallib.archive";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ARCHIVE_TAG_UI: &str = "ui-v2";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_ARCHIVE_TAG_SCENE3D: &str = "scene3d-v2";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_R8_UNORM: usize = 10;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_RGBA8_UNORM: usize = 70;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_BGRA8_UNORM: usize = 80;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_LOAD_ACTION_DONT_CARE: usize = 0;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_LOAD_ACTION_LOAD: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_LOAD_ACTION_CLEAR: usize = 2;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORE_ACTION_STORE: usize = 1;
/// Metal `MTLStoreActionMultisampleResolve` (`2`) resolving MSAA tile buffers straight into the 1x output texture.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORE_ACTION_MULTISAMPLE_RESOLVE: usize = 2;
/// Metal `MTLTextureType2DMultisample` (`4`) for 4x MSAA scene render targets.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_TEXTURE_TYPE_2D_MULTISAMPLE: usize = 4;
/// Metal `MTLStorageModeMemoryless` (`3`) for zero-RAM Apple Silicon on-chip tile MSAA buffers.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORAGE_MODE_MEMORYLESS_GPU: usize = 3;
/// Preferred Metal MSAA sample count (`4x`) for `World3d` and `PbrScene` offscreen geometry passes.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SCENE_MSAA_SAMPLES: usize = 4;
/// Objective-C selector querying `MTLDevice.supportsTextureSampleCount:`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SUPPORTS_TEXTURE_SAMPLE_COUNT: &str = "supportsTextureSampleCount:\0";
/// Objective-C selector setting `MTLRenderPipelineDescriptor.rasterSampleCount` on modern Apple OSes.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_RASTER_SAMPLE_COUNT: &str = "setRasterSampleCount:\0";
/// Objective-C selector setting `MTLTextureDescriptor.sampleCount` / `MTLRenderPipelineDescriptor.sampleCount`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_SAMPLE_COUNT: &str = "setSampleCount:\0";
/// Objective-C selector setting `MTLTextureDescriptor.textureType`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_TEXTURE_TYPE: &str = "setTextureType:\0";
/// Objective-C selector setting `MTLRenderPassColorAttachmentDescriptor.resolveTexture`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_RESOLVE_TEXTURE: &str = "setResolveTexture:\0";
/// Binary archive hash salt differentiating 4x MSAA scene pipelines from legacy 1x disk caches.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIPELINE_CACHE_MSAA_SALT: &[u8] = b"scene-msaa4-v1";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PRIMITIVE_TYPE_TRIANGLE: usize = 3;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_CMD_BUFFER_STATUS_COMPLETED: usize = 4;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_BLEND_FACTOR_ONE: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_BLEND_FACTOR_SRC_ALPHA: usize = 4;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: usize = 5;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const OBJC_BLOCK_IS_GLOBAL: i32 = 1 << 28;

#[cfg(target_os = "windows")]
pub(crate) const DLL_D3D12: &[u8] = b"d3d12.dll\0";
#[cfg(target_os = "windows")]
pub(crate) const DLL_D3DCOMPILER: &[u8] = b"d3dcompiler_47.dll\0";
#[cfg(target_os = "windows")]
pub(crate) const SYM_D3D12_CREATE_DEVICE: &[u8] = b"D3D12CreateDevice\0";
#[cfg(target_os = "windows")]
pub(crate) const SYM_D3D_COMPILE: &[u8] = b"D3DCompile\0";

#[cfg(target_os = "linux")]
pub(crate) const LIB_VULKAN_SONAME: &str = "libvulkan.so.1";
#[cfg(target_os = "android")]
pub(crate) const LIB_VULKAN_SONAME: &str = "libvulkan.so";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_VK_CREATE_INSTANCE: &str = "vkCreateInstance";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const SYM_VK_ENUM_DEVICES: &str = "vkEnumeratePhysicalDevices";
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) const RTLD_LAZY_GPU: i32 = 1;
