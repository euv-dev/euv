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
        let disk = smoothstep(0.9992, 0.9997, sdot);
        let sky_t = smoothstep(0.0, 0.55, ray.y);
        let horiz = vec3<f32>(0.16, 0.17, 0.19) + vec3<f32>(0.68, 0.48, 0.22) * glow;
        col = mix(horiz, vec3<f32>(0.01, 0.015, 0.024), sky_t) + vec3<f32>(3.2, 2.7, 2.0) * disk;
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
        let den = ndh * ndh * (0.00018 - 1.0) + 1.0;
        let ggx = min(0.00018 / (3.14159265 * den * den), 24.0);
        let body = vec3<f32>(0.0004, 0.052, 0.086) + vec3<f32>(0.002, 0.34, 0.43) * clamp(w0 + w1 + 0.12, 0.0, 1.0) * exp(-dist * 0.05);
        col = mix(body, vec3<f32>(0.02, 0.09, 0.16), fresnel * 0.58) + vec3<f32>(1.16, 1.02, 0.82) * ggx * 0.55;
    }
    return vec4<f32>(pow(euv_ocean_aces(col), vec3<f32>(1.0 / 2.2)), 1.0);
}
"#;
/// Photorealistic ocean optical Apple Metal (MSL) shader compiled into a resident `MTLRenderPipelineState` during precompilation.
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
        float disk = smoothstep(0.9992, 0.9997, sun_dot);
        float sky_t = smoothstep(0.0, 0.55, ray.y);
        float3 horiz = float3(0.16, 0.17, 0.19) + float3(0.68, 0.48, 0.22) * glow;
        float3 zenith = float3(0.01, 0.015, 0.024);
        color = mix(horiz, zenith, sky_t) + float3(3.2, 2.7, 2.0) * disk;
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
        float denom = ndh * ndh * (0.00018 - 1.0) + 1.0;
        float ggx = min(0.00018 / (3.14159265 * denom * denom), 24.0);
        float3 body = float3(0.0004, 0.052, 0.086) + float3(0.002, 0.34, 0.43) * clamp(w0 + w1 + 0.12, 0.0, 1.0) * exp(-dist * 0.05);
        float3 sky_refl = float3(0.02, 0.09, 0.16);
        color = mix(body, sky_refl, fresnel * 0.58) + float3(1.16, 1.02, 0.82) * ggx * 0.55;
    }
    float3 ldr = pow(euv_ocean_aces(color), float3(1.0 / 2.2));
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
void main() {
    float sim_time = u_viewport_time_agitation.z;
    float agitation = max(u_viewport_time_agitation.w, 1.0);
    vec3 sun_dir = normalize(u_sun_dir_horizon.xyz);
    vec3 ray = normalize(vec3((v_uv.x - 0.5) * 2.0, (u_sun_dir_horizon.w - v_uv.y) * 2.0, 1.62));
    vec3 color;
    if (ray.y >= 0.0) {
        float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
        color = mix(vec3(0.16, 0.17, 0.19) + vec3(0.68, 0.48, 0.22) * pow(sdot, 16.0), vec3(0.01, 0.015, 0.024), smoothstep(0.0, 0.55, ray.y));
    } else {
        float dist = min(1.42 / max(-ray.y, 0.0024), 240.0);
        vec2 wp = ray.xz * dist;
        float w0 = sin(wp.x * 0.05 + wp.y * 0.62 + sim_time * 0.88) * 0.22 * agitation;
        vec3 norm = normalize(vec3(-w0 * 0.12, 1.0, -w0 * 0.62));
        float ndv = clamp(dot(norm, -ray), 0.002, 1.0);
        float fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.88);
        color = mix(vec3(0.0004, 0.052, 0.086), vec3(0.02, 0.09, 0.16), fresnel * 0.58);
    }
    out_color = vec4(pow(euv_ocean_aces(color), vec3(1.0 / 2.2)), 1.0);
}
"#;
/// Photorealistic ocean optical HLSL Shader Model 6.0 shader for Windows Direct3D 12 targets.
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
float4 euv_ocean_fragment(OceanVertOut i) : SV_Target {
    float3 sun_dir = normalize(sun_dir_horizon.xyz);
    float3 ray = normalize(float3((i.uv.x - 0.5) * 2.0, (sun_dir_horizon.w - i.uv.y) * 2.0, 1.62));
    float3 col = (ray.y >= 0.0) ? lerp(float3(0.16, 0.17, 0.19), float3(0.01, 0.015, 0.024), smoothstep(0.0, 0.55, ray.y)) : float3(0.002, 0.08, 0.12);
    return float4(pow(euv_ocean_aces(col), 1.0 / 2.2), 1.0);
}
"#;
/// Unified hardware GPU Ocean + Origami Boat and Instanced 3D PBR Open-World Apple Metal (MSL) shader suite.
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
};
static inline float3 euv_scene_aces(float3 hdr) {
    float3 x = max(hdr, float3(0.0));
    float3 num = x * (2.51 * x + 0.03);
    float3 den = x * (2.43 * x + 0.59) + 0.14;
    return pow(clamp(num / max(den, float3(0.0001)), float3(0.0), float3(1.0)), float3(1.0 / 2.2));
}
static inline float euv_scene_hash(float2 p) {
    return fract(sin(dot(p, float2(127.1, 311.7))) * 43758.5453);
}
static inline float euv_scene_noise(float2 p) {
    float2 i = floor(p);
    float2 f = fract(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = euv_scene_hash(i);
    float b = euv_scene_hash(i + float2(1.0, 0.0));
    float c = euv_scene_hash(i + float2(0.0, 1.0));
    float d = euv_scene_hash(i + float2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
static inline float3 euv_ocean_sky(float3 ray, float3 sun_dir, float sim_time) {
    float ry = max(ray.y, 0.0);
    float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
    float glow = pow(sdot, 14.0);
    float halo = pow(sdot, 96.0);
    float disk = smoothstep(0.9990, 0.99965, sdot);
    float sky_t = smoothstep(0.0, 0.52, ry);
    float3 horiz = float3(0.20, 0.18, 0.21) + float3(0.95, 0.54, 0.24) * glow + float3(1.6, 1.15, 0.65) * halo;
    float3 zenith = float3(0.015, 0.028, 0.055);
    float3 base_sky = mix(horiz, zenith, sky_t);
    float2 cloud_uv = ray.xz / max(ry + 0.14, 0.14) * 1.15 + float2(sim_time * 0.035, -sim_time * 0.018);
    float c0 = euv_scene_noise(cloud_uv);
    float c1 = euv_scene_noise(cloud_uv * 2.15 + float2(3.7, 1.9));
    float cloud = smoothstep(0.42, 0.78, c0 * 0.65 + c1 * 0.35) * smoothstep(0.01, 0.20, ry) * (1.0 - smoothstep(0.42, 0.85, ry));
    float3 cloud_col = mix(float3(0.07, 0.09, 0.14), float3(1.15, 0.68, 0.36), clamp(glow * 1.6 + 0.15, 0.0, 1.0));
    return mix(base_sky, cloud_col, cloud * 0.68) + float3(4.5, 3.6, 2.5) * disk;
}
vertex GpuOceanOut euv_scene_ocean_vert(uint vid [[vertex_id]]) {
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    GpuOceanOut out;
    out.pos = float4(p, 0.0, 1.0);
    out.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}
fragment float4 euv_scene_ocean_frag(
    GpuOceanOut in [[stage_in]],
    constant GpuOceanUniform& u [[buffer(0)]],
    texture2d<float> wake_tex [[texture(0)]]
) {
    constexpr sampler s_lin(address::clamp_to_edge, filter::linear);
    float sim_time = u.time_agit_hor_aspect.x;
    float agitation = max(u.time_agit_hor_aspect.y, 1.0);
    float horizon_v = u.time_agit_hor_aspect.z;
    float aspect = max(u.time_agit_hor_aspect.w, 0.25);
    float roll_cos = u.roll_boat_uv.x;
    float roll_sin = u.roll_boat_uv.y;
    float2 boat_uv = u.roll_boat_uv.zw;
    float3 sun_dir = normalize(u.sun_dir_wake.xyz);
    float wake_active = u.sun_dir_wake.w;
    float raw_dx = (in.uv.x - 0.5) * 2.0 * aspect;
    float raw_dy = (horizon_v - in.uv.y) * 2.0;
    float rx_u = raw_dx * roll_cos + raw_dy * roll_sin;
    float ry_u = -raw_dx * roll_sin + raw_dy * roll_cos;
    float3 ray = normalize(float3(rx_u, ry_u, 1.62));
    float3 hdr;
    if (ray.y >= 0.0) {
        hdr = euv_ocean_sky(ray, sun_dir, sim_time);
    } else {
        float neg_ry = max(-ray.y, 0.0024);
        float dist = min(1.42 / neg_ry, 240.0);
        float2 wp = ray.xz * dist;
        const float4 w0 = float4(0.18, 0.984, 0.62, 0.230);
        const float4 w1 = float4(-0.36, 0.933, 1.08, 0.160);
        const float4 w2 = float4(0.52, 0.854, 1.88, 0.098);
        const float4 w3 = float4(-0.60, 0.800, 3.10, 0.062);
        const float4 w4 = float4(0.46, 0.888, 5.15, 0.038);
        const float4 w5 = float4(-0.68, 0.733, 8.40, 0.024);
        const float4 w6 = float4(0.74, 0.673, 13.80, 0.015);
        const float4 w7 = float4(-0.76, 0.650, 22.40, 0.009);
        float atten = exp(-dist * 0.022);
        float h = 0.0;
        float2 grad = float2(0.0);
        float p0 = dot(wp, w0.xy) * w0.z + sim_time * 0.88;
        h += sin(p0) * w0.w * agitation;
        grad += w0.xy * (cos(p0) * w0.z * w0.w * agitation);
        float p1 = dot(wp, w1.xy) * w1.z + sim_time * 1.18;
        h += sin(p1) * w1.w * agitation;
        grad += w1.xy * (cos(p1) * w1.z * w1.w * agitation);
        float p2 = dot(wp, w2.xy) * w2.z + sim_time * 1.62;
        h += sin(p2) * w2.w * agitation * atten;
        grad += w2.xy * (cos(p2) * w2.z * w2.w * agitation * atten);
        float p3 = dot(wp, w3.xy) * w3.z + sim_time * 2.08;
        h += sin(p3) * w3.w * agitation * atten;
        grad += w3.xy * (cos(p3) * w3.z * w3.w * agitation * atten);
        float hi_att = exp(-dist * 0.055);
        float p4 = dot(wp, w4.xy) * w4.z + sim_time * 2.62;
        grad += w4.xy * (cos(p4) * w4.z * w4.w * agitation * hi_att);
        float p5 = dot(wp, w5.xy) * w5.z + sim_time * 3.18;
        grad += w5.xy * (cos(p5) * w5.z * w5.w * agitation * hi_att);
        float p6 = dot(wp, w6.xy) * w6.z + sim_time * 3.85;
        grad += w6.xy * (cos(p6) * w6.z * w6.w * agitation * hi_att);
        float p7 = dot(wp, w7.xy) * w7.z + sim_time * 4.65;
        grad += w7.xy * (cos(p7) * w7.z * w7.w * agitation * hi_att);
        float foam_acc = 0.0;
        if (wake_active > 0.5) {
            float4 wk = wake_tex.sample(s_lin, in.uv);
            float2 flow = (wk.rg - float2(0.5)) * 4.0;
            grad += flow * 0.22;
            foam_acc = wk.b * 0.72;
        }
        float3 norm = normalize(float3(-grad.x, 1.0, -grad.y));
        float3 view_dir = -ray;
        float ndv = clamp(dot(norm, view_dir), 0.002, 1.0);
        float fresnel = clamp(0.0204 + 0.9796 * pow(1.0 - ndv, 5.0), 0.022, 0.92);
        float3 refl_dir = reflect(ray, norm);
        refl_dir.y = max(refl_dir.y, 0.006);
        float3 sky_refl = euv_ocean_sky(normalize(refl_dir), sun_dir, sim_time) * 0.85;
        float3 half_vec = normalize(view_dir + sun_dir);
        float ndh = max(dot(norm, half_vec), 0.0);
        float d1 = ndh * ndh * (0.00018 - 1.0) + 1.0;
        float ggx_sharp = min(0.00018 / (3.14159265 * d1 * d1), 36.0);
        float d2 = ndh * ndh * (0.012 - 1.0) + 1.0;
        float ggx_broad = min(0.012 / (3.14159265 * d2 * d2), 8.0);
        float sss = clamp(h * 1.45 + 0.16, 0.0, 1.0) * exp(-dist * 0.048) * (0.35 + 0.65 * pow(clamp(dot(-view_dir, sun_dir), 0.0, 1.0), 3.0));
        float3 deep_body = float3(0.002, 0.048, 0.082) + float3(0.008, 0.34, 0.40) * sss;
        hdr = mix(deep_body, sky_refl, fresnel) + float3(1.35, 1.08, 0.78) * (ggx_sharp * 0.42 + ggx_broad * 0.14);
        float2 boat_d = float2((in.uv.x - boat_uv.x) * aspect, in.uv.y - boat_uv.y);
        float wl_shadow = exp(-dot(boat_d * float2(7.5, 42.0), boat_d * float2(7.5, 42.0)));
        hdr *= (1.0 - 0.52 * wl_shadow);
        if (boat_d.y > 0.0 && boat_d.y < 0.24 && abs(boat_d.x) < 0.22) {
            float ripple = sin(boat_d.y * 95.0 - sim_time * 4.5 + grad.x * 6.0) * 0.012;
            float rx_b = abs(boat_d.x + ripple);
            float tri_mask = smoothstep(0.14, 0.02, rx_b + boat_d.y * 0.55) * (1.0 - boat_d.y / 0.24);
            hdr = mix(hdr, float3(0.55, 0.52, 0.48), tri_mask * 0.34);
        }
        float crest_foam = smoothstep(0.28, 0.60, h * 0.9 + length(grad) * 0.35) * exp(-dist * 0.065);
        float total_foam = clamp(foam_acc + crest_foam * 0.42, 0.0, 0.85);
        hdr = mix(hdr, float3(0.76, 0.82, 0.86), total_foam);
        float horiz_fog = exp(-neg_ry * 38.0);
        float3 fog_col = euv_ocean_sky(normalize(float3(ray.x, 0.01, ray.z)), sun_dir, sim_time);
        hdr = mix(hdr, fog_col, clamp(horiz_fog * 0.82, 0.0, 0.88));
    }
    return float4(euv_scene_aces(hdr), 1.0);
}
vertex GpuBoatOut euv_scene_boat_vert(
    uint vid [[vertex_id]],
    device const GpuBoatVert* verts [[buffer(0)]]
) {
    GpuBoatVert v = verts[vid];
    GpuBoatOut out;
    out.pos = float4(v.pos_ndc.xy, 0.0, 1.0);
    out.color = v.color;
    return out;
}
fragment float4 euv_scene_boat_frag(GpuBoatOut in [[stage_in]]) {
    return in.color;
}
vertex GpuOceanOut euv_scene_3d_sky_vert(uint vid [[vertex_id]]) {
    float2 p = float2((vid == 1) ? 3.0 : -1.0, (vid == 2) ? 3.0 : -1.0);
    GpuOceanOut out;
    out.pos = float4(p, 0.9999, 1.0);
    out.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}
fragment float4 euv_scene_3d_sky_frag(
    GpuOceanOut in [[stage_in]],
    constant GpuWorld3dUniform& u [[buffer(0)]]
) {
    float sky_t = clamp(1.0 - in.uv.y * 1.15, 0.0, 1.0);
    float3 col = mix(u.sky_horizon_tod.rgb, u.sky_zenith_aspect.rgb, smoothstep(0.0, 0.85, sky_t));
    float sun_glow = pow(clamp(1.0 - abs(in.uv.x - 0.55) * 1.6, 0.0, 1.0) * clamp(1.0 - abs(in.uv.y - 0.34) * 2.2, 0.0, 1.0), 3.0);
    col += u.sun_color_ambient.rgb * sun_glow * 0.45;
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
    float4 world_p = inst.model * float4(v.position.xyz, 1.0);
    float4 clip_p = u.view_proj * world_p;
    clip_p.z = clip_p.z * 0.5 + clip_p.w * 0.5;
    float3 c0 = inst.model[0].xyz;
    float3 c1 = inst.model[1].xyz;
    float3 c2 = inst.model[2].xyz;
    float3x3 cof = float3x3(cross(c1, c2), cross(c2, c0), cross(c0, c1));
    float3 wn = normalize(cof * v.normal.xyz);
    GpuWorld3dOut out;
    out.pos = clip_p;
    out.world_pos = world_p.xyz;
    out.world_normal = wn;
    if (v.color_submat.w > 0.5) {
        out.base_metallic = float4(v.color_submat.rgb, inst.albedo_metallic.w);
    } else {
        out.base_metallic = float4(inst.albedo_metallic.rgb * v.color_submat.rgb, inst.albedo_metallic.w);
    }
    out.emissive_rough = inst.emissive_roughness;
    out.submat_mode = v.color_submat.w;
    return out;
}
fragment float4 euv_scene_3d_mesh_frag(
    GpuWorld3dOut in [[stage_in]],
    constant GpuWorld3dUniform& u [[buffer(0)]]
) {
    float3 norm = normalize(in.world_normal);
    float3 view_dir = normalize(u.camera_pos.xyz - in.world_pos);
    float3 sun_dir = normalize(u.sun_dir_fog.xyz);
    float3 half_vec = normalize(view_dir + sun_dir);
    float ndl = max(dot(norm, sun_dir), 0.0);
    float ndv = max(dot(norm, view_dir), 0.002);
    float ndh = max(dot(norm, half_vec), 0.0);
    float hdv = max(dot(half_vec, view_dir), 0.0);
    float3 base_col = in.base_metallic.rgb;
    float metallic = clamp(in.base_metallic.w, 0.0, 1.0);
    float roughness = clamp(in.emissive_rough.w, 0.05, 1.0);
    float a2 = roughness * roughness * roughness * roughness;
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = a2 / max(3.14159265 * d_den * d_den, 0.0001);
    float3 f0 = mix(float3(0.04), base_col, metallic);
    float3 fresnel = f0 + (float3(1.0) - f0) * pow(1.0 - hdv, 5.0);
    float k_g = (roughness + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    float3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    float3 kd = (float3(1.0) - fresnel) * (1.0 - metallic);
    float3 direct = (kd * base_col / 3.14159265 + spec) * u.sun_color_ambient.rgb * ndl * 1.45;
    float sky_w = norm.y * 0.5 + 0.5;
    float3 hemi = mix(u.sky_horizon_tod.rgb * 0.42, u.sky_zenith_aspect.rgb * 0.9 + u.sky_horizon_tod.rgb * 0.35, sky_w);
    float3 env_refl = mix(u.sky_horizon_tod.rgb, u.sky_zenith_aspect.rgb, clamp(reflect(-view_dir, norm).y * 0.5 + 0.5, 0.0, 1.0));
    float3 f_env = f0 + (max(float3(1.0 - roughness), f0) - f0) * pow(1.0 - ndv, 5.0);
    float3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi + env_refl * f_env * 0.85) * (0.45 + u.sun_color_ambient.w);
    float3 emissive = (in.submat_mode > 1.5) ? base_col * 1.15 : in.emissive_rough.rgb;
    float3 hdr = direct + ambient + emissive;
    float dist = length(u.camera_pos.xyz - in.world_pos);
    float fog_t = 1.0 - exp(-dist * u.sun_dir_fog.w);
    hdr = mix(hdr, u.sky_horizon_tod.rgb, clamp(fog_t, 0.0, 0.86));
    return float4(euv_scene_aces(hdr * u.camera_pos.w), 1.0);
}
"#;
/// Lowercase device-name token identifying Apple Metal simulator drivers where `MTLBinaryArchive` serialization aborts.
pub(crate) const MTL_SIMULATOR_TOKEN: &str = "simulator";

/// Lowercase device-name token identifying virtualized GPUs where `MTLBinaryArchive` serialization is unsafe.
pub(crate) const MTL_VIRTUAL_TOKEN: &str = "virtual";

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
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ADD_PRESENTED_HANDLER: &str = "addPresentedHandler:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_ADD_COMPLETED_HANDLER: &str = "addCompletedHandler:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_PRESENTED_TIME: &str = "presentedTime\0";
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
pub(crate) const MTL_SEL_DRAWABLE_SIZE: &str = "drawableSize\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_DRAWABLE_SIZE: &str = "setDrawableSize:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_RESPONDS_TO_SEL: &str = "respondsToSelector:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_FRAGMENT_BYTES: &str = "setFragmentBytes:length:atIndex:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_SET_VIEWPORT: &str = "setViewport:\0";
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_SEL_COMMIT: &str = "commit\0";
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
pub(crate) const MTL_PIXEL_FORMAT_R8_UNORM: usize = 10;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_RGBA8_UNORM: usize = 70;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_PIXEL_FORMAT_BGRA8_UNORM: usize = 80;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_LOAD_ACTION_LOAD: usize = 1;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_LOAD_ACTION_CLEAR: usize = 2;
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) const MTL_STORE_ACTION_STORE: usize = 1;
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
