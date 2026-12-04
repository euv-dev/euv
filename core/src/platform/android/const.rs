/// Byte size of one packed little-endian touch event inside the direct `ByteBuffer` JNI batch.
pub const ANDROID_TOUCH_BATCH_RECORD_BYTES: usize = 20;

/// Hardware GLSL ES 3.0 full-screen triangle vertex shader for offscreen Android GPU scene passes.
pub const ANDROID_GLSL_ES3_SCENE_FULLSCREEN_VERT: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
out highp vec2 v_uv;\n\
void main() {\n\
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(p, 0.0, 1.0);\n\
    v_uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);\n\
}\n";

/// Hardware GLSL ES 3.0 8-wave isotropic Nyquist-AA Gerstner ocean, sunlit coastal golden-day sky, Toksvig dual-lobe GGX sun glitter, PBF wake, and hull foam fragment shader.
pub const ANDROID_GLSL_ES3_SCENE_OCEAN_FRAG: &str = r#"#version 300 es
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
            float rip_nyq = px_span * 16.5 * 1.8;
            float rip_aa = (rip_nyq < 4.5) ? exp(-0.5 * rip_nyq * rip_nyq) : 0.0;
            float rip_ph = (fract(r_hull * 16.5 * INV_TAU) - fract(sim_time * 4.2 * INV_TAU)) * TAU;
            float rip_wave = cos(rip_ph) * 0.34 * rip_env * rip_aa;
            float inv_rh = 1.0 / max(r_hull, 0.1);
            grad += vec2(boat_local.x * inv_rh * rip_wave, boat_local.y * inv_rh * rip_wave * 1.38);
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
        vec3 spec = vec3(1.52, 1.38, 1.12) * (core_e * 0.76) + vec3(1.28, 0.96, 0.60) * (sheen_e * 0.20);
        float sss_dot = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float sss = clamp(h * 2.35 + 0.28, 0.0, 1.0) * exp(-dist * 0.045) * (0.48 + 0.52 * (sss_dot * sss_dot * sss_dot));
        vec3 deep_body = vec3(0.004, 0.145, 0.54) + vec3(0.018, 0.52, 0.98) * sss;
        float refl_weight = clamp(fresnel * 0.54 + 0.035, 0.035, 0.72);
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

/// Hardware GLSL ES 3.0 origami paper boat vertex shader.
pub const ANDROID_GLSL_ES3_SCENE_BOAT_VERT: &str = "#version 300 es\n\
precision highp float;\n\
layout(location = 0) in vec4 a_pos_ndc;\n\
layout(location = 1) in vec4 a_color;\n\
out vec4 v_color;\n\
void main() {\n\
    gl_Position = vec4(a_pos_ndc.xy, 0.0, 1.0);\n\
    v_color = a_color;\n\
}\n";

/// Hardware GLSL ES 3.0 origami paper boat fragment shader.
pub const ANDROID_GLSL_ES3_SCENE_BOAT_FRAG: &str = "#version 300 es\n\
precision highp float;\n\
in vec4 v_color;\n\
out vec4 out_color;\n\
void main() {\n\
    out_color = v_color;\n\
}\n";

/// Hardware GLSL ES 3.0 world-space 3D atmospheric sky gradient and sun fragment shader.
pub const ANDROID_GLSL_ES3_SCENE_3D_SKY_FRAG: &str = r#"#version 300 es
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
    float a = euv_sky_hash(i);
    float b = euv_sky_hash(i + vec2(1.0, 0.0));
    float c = euv_sky_hash(i + vec2(0.0, 1.0));
    float d = euv_sky_hash(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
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
    if (ry > 0.015) {
        vec2 dome_uv = world_ray.xz / (ry + 0.16);
        vec2 cloud_p = dome_uv * 0.85 + vec2(u_sky_horizon_tod.w * 0.04, -u_sky_horizon_tod.w * 0.02);
        float wisp_n = euv_sky_noise(cloud_p * 1.45) * 0.65 + euv_sky_noise(cloud_p * 3.10 + vec2(4.2, -2.7)) * 0.35;
        float wisp_mask = smoothstep(0.42, 0.78, wisp_n) * smoothstep(0.015, 0.16, ry) * (1.0 - smoothstep(0.55, 0.92, ry));
        vec3 wisp_col = u_sky_horizon_tod.rgb * 1.15 + u_sun_color_ambient.rgb * (0.14 + 0.34 * sp4);
        col = mix(col, wisp_col, wisp_mask * 0.28);
    }
    out_color = vec4(euv_aces(col * u_camera_pos.w), 1.0);
}
"#;

/// Hardware GLSL ES 3.0 instanced 3D PBR open-world vertex shader.
pub const ANDROID_GLSL_ES3_SCENE_3D_MESH_VERT: &str = r#"#version 300 es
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

/// Hardware GLSL ES 3.0 instanced 3D PBR open-world fragment shader.
pub const ANDROID_GLSL_ES3_SCENE_3D_MESH_FRAG: &str = r#"#version 300 es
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
    float a = euv_hash(i);
    float b = euv_hash(i + vec2(1.0, 0.0));
    float c = euv_hash(i + vec2(0.0, 1.0));
    float d = euv_hash(i + vec2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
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
                float hit_u = (abs(o_rad.x) >= abs(o_rad.y)) ? hit_z : hit_x;
                float rough_att = 1.0 / (1.0 + roughness * 8.5);
                float dist_att = exp(-t_wall * 0.016);
                vec3 facade_col = sky_hor * 0.24 + vec3(0.025, 0.030, 0.042);
                float refl_blur = clamp(roughness * 1.8 + t_wall * 0.012, 0.08, 1.25);
                if (hit_y < 3.45) {
                    float su_s = hit_u * 0.26;
                    float pane = euv_box_pulse(su_s, 0.10, 0.90, refl_blur);
                    float sh = euv_hash(vec2(floor(su_s), 7.0));
                    vec3 shop = (sh < 0.40) ? vec3(1.22, 0.80, 0.36) : ((sh < 0.62) ? vec3(0.30, 0.92, 1.24) : ((sh < 0.80) ? vec3(1.16, 0.34, 0.72) : vec3(0.0)));
                    float shop_coh = 1.0 - smoothstep(0.22, 0.80, refl_blur);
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
                    float win_coh = 1.0 - smoothstep(0.20, 0.75, refl_blur);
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
    vec3 norm = normalize(v_world_norm);
    vec3 view_dir = normalize(u_camera_pos.xyz - v_world_pos);
    vec3 sun_dir = normalize(u_sun_dir_fog.xyz);
    float dist = length(u_camera_pos.xyz - v_world_pos);
    vec3 fw_p = fwidth(v_world_pos);
    float fw_xz = length(fw_p.xz);
    vec3 base_col = v_base_met.rgb;
    float metallic = clamp(v_base_met.w, 0.0, 1.0);
    float roughness = clamp(v_emissive_rough.w, 0.05, 1.0);
    vec3 emissive = (v_submat_mode > 1.5) ? base_col * 1.15 : v_emissive_rough.rgb;
    float env_boost = 0.85;
    float contact_ao = 0.70 + 0.30 * smoothstep(0.0, 2.4, v_world_pos.y);
    float loop_spine_z = clamp(v_world_pos.z, -140.0, 140.0);
    vec2 loop_rel = vec2(v_world_pos.x - 64.0, v_world_pos.z - loop_spine_z);
    float loop_d_spine = length(loop_rel);
    float loop_road_u = loop_d_spine - 64.0;
    float loop_abs_u = abs(loop_road_u);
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
    if (v_detail_mode > 0.5 && v_detail_mode < 1.5 && norm.y > 0.82) {
        float wpx = v_world_pos.x;
        float wpz = v_world_pos.z;
        float w_time = u_sky_horizon_tod.w;
        float fw_x = max(fw_p.x, 0.015);
        float fw_z = max(fw_p.z, 0.015);
        float d_spine = loop_d_spine;
        float road_u = loop_road_u;
        float abs_u = loop_abs_u;
        vec2 rad_dir = (d_spine > 1.0e-4) ? (loop_rel / d_spine) : vec2(-1.0, 0.0);
        vec2 tan_dir = vec2(-rad_dir.y, rad_dir.x);
        float fw_u = max(abs(rad_dir.x) * fw_p.x + abs(rad_dir.y) * fw_p.z, 0.015);
        float arc_scale = (abs(wpz) > 140.0) ? (64.0 / max(d_spine, 16.0)) : 1.0;
        float fw_s = max((abs(tan_dir.x) * fw_p.x + abs(tan_dir.y) * fw_p.z) * arc_scale, 0.015);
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
            float seawall_shadow = mix(0.46, 1.0, smoothstep(0.0, 1.8, shore_d));
            water_sub_col = mix(vec3(0.005, 0.044, 0.118), vec3(0.018, 0.165, 0.205), shallow_t) * (cloud_var * seawall_shadow);
            float surf_n = euv_noise(vec2(wpx * 0.48 - w_time * 0.55, wpz * 0.34 + w_time * 0.18));
            float surf_n2 = euv_noise(vec2(wpx * 1.35 + 3.1, wpz * 1.15 - w_time * 0.40));
            float surf_wave = sin(shore_d * 1.65 - w_time * 1.95 + surf_n * 3.4) * 0.5 + 0.5;
            float shore_band = exp(-shore_d * 0.38);
            float foam_aa = 1.0 - smoothstep(0.25, 1.25, fw_xz);
            float lace = smoothstep(0.32, 0.72, surf_n * 0.62 + surf_n2 * 0.38 + shore_band * 0.42);
            water_foam = clamp((shore_band * (0.45 + 0.55 * surf_wave) * lace + exp(-shore_d * 2.2) * 0.65) * foam_aa, 0.0, 0.94);
            water_surface = bay_w;
            water_is_ocean = bay_w;
            water_rough = 0.042;
            contact_ao = mix(0.62, 1.0, smoothstep(0.0, 2.2, shore_d));
        }
        if (bay_w < 0.999) {
            float agg_a = (micro_fade > 0.005) ? euv_noise(vec2(wpx * 8.5, wpz * 8.5)) : 0.5;
            float agg_b = (micro_fade > 0.005) ? euv_noise(vec2(wpx * 24.0 + 7.3, wpz * 24.0 - 4.1)) : 0.5;
            float agg_h = agg_a * 0.48 + agg_b * 0.52;
            float grain_n = agg_h - 0.5;
            float seam_u = euv_box_pulse(wpx * 0.45, 0.0, 0.045, fw_x * 0.45);
            float seam_v = euv_box_pulse(wpz * 0.45, 0.0, 0.045, fw_z * 0.45);
            float tile_seam = mix(1.0, 0.74, clamp(seam_u + seam_v - seam_u * seam_v, 0.0, 1.0));
            if (abs_u > 14.2) {
                float is_inner = step(d_spine, 64.0);
                vec3 plaza_base = mix(vec3(0.26, 0.28, 0.32), vec3(0.32, 0.34, 0.37), is_inner);
                float seawall_coping = euv_box_band(wpx, 142.4, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine);
                float seawall_lip = euv_box_band(wpx, 143.65, 144.0, fw_x) * smoothstep(77.8, 78.4, d_spine);
                float sea_spray = exp(-max(144.0 - wpx, 0.0) * 0.65) * smoothstep(77.8, 78.4, d_spine);
                vec3 coping_col = mix(vec3(0.42, 0.44, 0.46), vec3(0.22, 0.24, 0.27), seawall_lip) * (1.0 - 0.28 * sea_spray);
                base_col = mix(plaza_base * tile_seam, coping_col, seawall_coping) * (1.0 + grain_n * 0.10 * micro_fade);
                metallic = 0.0;
                roughness = mix(0.84, 0.52, sea_spray);
                env_boost = 0.82;
                contact_ao = mix(0.86, 0.96, seawall_coping) * (1.0 - 0.28 * seawall_lip);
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
                vec3 curb_col = vec3(0.38, 0.40, 0.44) * (1.0 + grain_n * 0.10 * micro_fade);
                vec3 walk_col = vec3(0.25, 0.27, 0.31) * tile_seam * (1.0 + grain_n * 0.10 * micro_fade);
                base_col = mix(mix(surf_road_col, curb_col, curb_w), walk_col, walk_w);
                metallic = 0.0;
                float dry_rough = mix(0.88, 0.76, tire_wear);
                float damp_rough = mix(dry_rough, 0.38, wet_porosity);
                roughness = mix(mix(damp_rough, 0.78, curb_w), 0.82, walk_w);
                env_boost = 0.88;
                contact_ao = 0.76 + 0.24 * (1.0 - smoothstep(9.8, 14.2, abs_u) * 0.45);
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
    } else if (v_detail_mode > 1.5 && v_detail_mode < 2.5 && abs(norm.y) < 0.35 && v_submat_mode < 0.5) {
        float u_coord = (abs(norm.x) > abs(norm.z)) ? v_world_pos.z : v_world_pos.x;
        float fw_u_w = (abs(norm.x) > abs(norm.z)) ? fw_p.z : fw_p.x;
        float world_y = v_world_pos.y;
        float fw_y_w = fw_p.y;
        float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
        if (world_y < 3.45) {
            float su_s = u_coord * 0.26;
            float fw_su_s = max(fw_u_w * 0.26, 0.005);
            float fy_s = clamp(world_y / 3.45, 0.0, 1.0);
            float fw_fy_s = max(fw_y_w / 3.45, 0.005);
            float pane_w = euv_box_pulse(su_s, 0.11, 0.89, fw_su_s) * euv_box_band(fy_s, 0.18, 0.89, fw_fy_s) * dist_fade;
            float sh = euv_hash(vec2(floor(su_s), 7.0));
            vec3 shop_glow = (sh < 0.40) ? vec3(1.18, 0.78, 0.36) : ((sh < 0.62) ? vec3(0.28, 0.88, 1.18) : ((sh < 0.80) ? vec3(1.12, 0.32, 0.68) : vec3(0.0)));
            float shop_coh = 1.0 - smoothstep(0.28, 0.78, fw_su_s);
            vec3 shop_eff = mix(vec3(0.74, 0.56, 0.52), shop_glow, shop_coh);
            base_col = mix(base_col * 0.64, base_col * 0.40, pane_w);
            emissive += shop_eff * (pane_w * (0.55 + 0.55 * (1.0 - fy_s)) * 0.92);
            roughness = mix(roughness, 0.12, pane_w);
        } else {
            float su = u_coord * 0.48;
            float sy = world_y * 0.33;
            float fw_su = max(fw_u_w * 0.48, 0.005);
            float fw_sy = max(fw_y_w * 0.33, 0.005);
            float fy_win = fract(sy);
            float pane_u = euv_box_pulse(su, 0.14, 0.86, fw_su);
            float pane_v = euv_box_pulse(sy, 0.18, 0.84, fw_sy);
            float pane_w = clamp(pane_u * pane_v * dist_fade, 0.0, 1.0);
            float spandrel = mix(0.70, 0.84, euv_box_pulse(sy, 0.14, 0.88, fw_sy));
            vec3 wall_base = base_col * spandrel;
            float ch = euv_hash(vec2(floor(su), floor(sy)));
            float room_lvl = 0.68 + fract(ch * 17.3) * 0.45;
            float blind_grad = clamp(0.48 + 0.66 * (1.0 - fy_win), 0.38, 1.14);
            float cell_detail = 1.0 - smoothstep(0.22, 0.72, max(fw_su, fw_sy));
            vec3 cell_em = vec3(0.0);
            float cell_glass_mul = clamp(0.36 + 0.22 * fy_win, 0.32, 0.62);
            if (ch < 0.22) {
                cell_glass_mul = 0.86;
                cell_em = vec3(1.24, 0.86, 0.42) * (room_lvl * blind_grad);
            } else if (ch < 0.33) {
                cell_glass_mul = 0.84;
                cell_em = vec3(0.28, 0.86, 1.24) * (room_lvl * blind_grad);
            } else if (ch < 0.42) {
                cell_glass_mul = 0.88;
                cell_em = vec3(0.96, 0.94, 0.88) * (room_lvl * blind_grad * 0.82);
            } else if (ch < 0.50) {
                cell_glass_mul = 0.84;
                cell_em = vec3(1.06, 0.34, 0.72) * (room_lvl * blind_grad * 0.86);
            }
            vec3 mean_em = vec3(0.35, 0.28, 0.25);
            base_col = mix(wall_base, base_col * mix(0.65, cell_glass_mul, cell_detail), pane_w);
            emissive += mix(mean_em, cell_em, cell_detail) * pane_w;
            roughness = mix(roughness, mix(0.24, 0.10, cell_detail), pane_w);
            env_boost = mix(0.85, 1.45, pane_w);
        }
    } else if (v_detail_mode > 2.5 && norm.y > 0.80) {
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
    float om_hdv = 1.0 - hdv;
    float om_hdv2 = om_hdv * om_hdv;
    float f_pow5 = om_hdv2 * om_hdv2 * om_hdv;
    float r2 = rough_aa * rough_aa;
    float a2 = max(r2 * r2, 0.0004);
    float d_den = ndh * ndh * (a2 - 1.0) + 1.0;
    float ndf = a2 / max(3.14159265 * d_den * d_den, 0.0001);
    vec3 f0 = mix(vec3(0.04), base_col, metallic);
    vec3 fresnel = f0 + (vec3(1.0) - f0) * f_pow5;
    float k_g = (rough_aa + 1.0);
    k_g = (k_g * k_g) * 0.125;
    float g_v = ndv / (ndv * (1.0 - k_g) + k_g);
    float g_l = ndl / (ndl * (1.0 - k_g) + k_g);
    vec3 spec = (ndf * g_v * g_l * fresnel) / max(4.0 * ndv * ndl, 0.001);
    float clearcoat = (v_detail_mode < 0.5 && (metallic > 0.30 || roughness < 0.22)) ? 0.55 : 0.0;
    if (clearcoat > 0.0) {
        float cc_a2 = clamp(0.0045 + norm_var * 0.45, 0.0045, 0.25);
        float cc_den = ndh * ndh * (cc_a2 - 1.0) + 1.0;
        float cc_ndf = min(cc_a2 / max(3.14159265 * cc_den * cc_den, 0.0001), 24.0);
        float cc_f = 0.04 + 0.96 * f_pow5;
        spec += vec3(cc_ndf * cc_f * clearcoat * 0.32);
    }
    float canyon_shadow = 1.0 - smoothstep(10.8, 22.0, loop_abs_u) * (1.0 - smoothstep(0.0, 14.0, v_world_pos.y)) * (1.0 - smoothstep(138.0, 144.0, v_world_pos.x)) * 0.38;
    vec3 kd = (vec3(1.0) - fresnel) * (1.0 - metallic);
    vec3 direct = (kd * base_col / 3.14159265 + spec) * u_sun_color_ambient.rgb * (ndl * 1.48 * canyon_shadow);
    vec3 refl_dir = reflect(-view_dir, norm);
    float refl_y = clamp(refl_dir.y * 0.5 + 0.5, 0.0, 1.0);
    vec3 env_refl = mix(u_sky_horizon_tod.rgb, u_sky_zenith_aspect.rgb, refl_y);
    float sun_refl = pow(max(dot(refl_dir, sun_dir), 1.0e-5), mix(96.0, 12.0, rough_aa));
    env_refl += u_sun_color_ambient.rgb * sun_refl * (1.35 - rough_aa * 0.9);
    float facade_refl_band = smoothstep(0.18, 0.85, abs(refl_dir.x)) * (1.0 - smoothstep(0.05, 0.58, abs(refl_dir.y)));
    if (facade_refl_band > 0.01 && (env_boost > 1.05 || metallic > 0.30 || roughness < 0.28)) {
        float win_u = v_world_pos.z * 0.22 + refl_dir.z * 6.0;
        float win_v = refl_dir.y * 9.0 + v_world_pos.y * 0.18;
        float refl_blur = clamp(rough_aa * 2.0 + 0.12, 0.12, 1.25);
        float win_h = euv_hash(floor(vec2(win_u, win_v)));
        vec3 win_col = (win_h < 0.35) ? vec3(1.15, 0.78, 0.38) : ((win_h < 0.62) ? vec3(0.28, 0.86, 1.20) : ((win_h < 0.80) ? vec3(1.05, 0.32, 0.70) : vec3(0.12, 0.16, 0.24)));
        float win_coh = 1.0 - smoothstep(0.22, 0.80, refl_blur);
        float win_grid = euv_box_pulse(win_u, 0.14, 0.86, refl_blur);
        env_refl += mix(vec3(0.68, 0.58, 0.56), win_col, win_coh) * (facade_refl_band * win_grid * (0.42 + 0.55 * (1.0 - rough_aa)));
    }
    vec3 upper_gi = u_sky_zenith_aspect.rgb * 0.92 + u_sky_horizon_tod.rgb * 0.36;
    float sky_w = norm.y * 0.5 + 0.5;
    vec3 hemi = mix(u_sky_horizon_tod.rgb * 0.44 + vec3(0.05, 0.06, 0.09), upper_gi, sky_w);
    float om_ndv = 1.0 - ndv;
    float om_ndv2 = om_ndv * om_ndv;
    vec3 f_env = f0 + (max(vec3(1.0 - rough_aa), f0) - f0) * (om_ndv2 * om_ndv2 * om_ndv);
    vec3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi + env_refl * f_env * env_boost) * (0.46 + u_sun_color_ambient.w) * contact_ao;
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
        vec3 w_sun_spec = u_sun_color_ambient.rgb * ((w_ndf * w_gv * w_gl * f_water_h) / max(4.0 * w_ndv * w_ndl, 0.001) * w_ndl * 1.48 * canyon_shadow);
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
        vec3 sub_direct = (water_sub_col / 3.14159265) * u_sun_color_ambient.rgb * (max(sun_dir.y, 0.0) * 1.48 * canyon_shadow);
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
    float sun_scatter = pow(max(dot(-view_dir, sun_dir), 1.0e-5), 6.0);
    vec3 fog_color = u_sky_horizon_tod.rgb + u_sun_color_ambient.rgb * (sun_scatter * 0.36);
    hdr = mix(hdr, fog_color, clamp(fog_t, 0.0, 0.86));
    out_color = vec4(euv_aces(hdr * u_camera_pos.w), 1.0);
}
"#;

/// Android `AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM` pixel format constant (`1`).
pub(crate) const ANDROID_WINDOW_FORMAT_RGBA_8888: i32 = 1;

/// Android `ANATIVEWINDOW_FRAME_RATE_COMPATIBILITY_FIXED_SOURCE` constant (`1`).
pub(crate) const ANDROID_FRAME_RATE_COMPAT_FIXED_SOURCE: i8 = 1;

/// Android `ANATIVEWINDOW_CHANGE_FRAME_RATE_ALWAYS` constant (`1`) unlocking non-seamless 90/120/144/240Hz display mode switches.
pub(crate) const ANDROID_CHANGE_FRAME_RATE_ALWAYS: i8 = 1;

/// POSIX `RTLD_LAZY` flag for dynamically resolving Android API 30+/31+ NDK symbols.
pub(crate) const ANDROID_RTLD_LAZY: i32 = 1;

/// Null-terminated shared library name for Android NDK `libandroid.so`.
pub(crate) const ANDROID_LIB_NAME: &str = "libandroid.so\0";

/// Null-terminated Android API 31+ symbol `ANativeWindow_setFrameRateWithChangeStrategy`.
pub(crate) const SYM_ANDROID_SET_FRAME_RATE_STRATEGY: &str =
    "ANativeWindow_setFrameRateWithChangeStrategy\0";

/// Null-terminated Android API 30+ symbol `ANativeWindow_setFrameRate`.
pub(crate) const SYM_ANDROID_SET_FRAME_RATE: &str = "ANativeWindow_setFrameRate\0";

/// Default Android status-bar top safe-area inset in logical dp.
pub(crate) const ANDROID_DEFAULT_SAFE_TOP: f32 = 28.0;

/// Default Android gesture-navigation bottom safe-area inset in logical dp.
pub(crate) const ANDROID_DEFAULT_SAFE_BOTTOM: f32 = 24.0;

/// Error message when `ANativeWindow_lock` fails to lock the hardware surface buffer.
pub(crate) const ERR_ANDROID_LOCK_SURFACE: &str = "ANativeWindow_lock returned non-zero status";
