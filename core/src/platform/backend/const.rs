pub const GLSL_ES3_SCENE_BOAT_FRAG: &str = "#version 300 es\n\
precision highp float;\n\
in vec4 v_color;\n\
out vec4 out_color;\n\
void main() {\n\
    out_color = v_color;\n\
}\n";

pub const GLSL_ES3_SCENE_BOAT_VERT: &str = "#version 300 es\n\
precision highp float;\n\
layout(location = 0) in vec4 a_pos_ndc;\n\
layout(location = 1) in vec4 a_color;\n\
out vec4 v_color;\n\
void main() {\n\
    float w = max(a_pos_ndc.w, 1.0e-4);\n\
    gl_Position = vec4(a_pos_ndc.xy * w, (a_pos_ndc.z * 2.0 - 1.0) * w, w);\n\
    v_color = a_color;\n\
}\n";

pub const GLSL_ES3_SCENE_OCEAN_FRAG: &str = r#"#version 300 es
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
    vec4( 0.2756,  0.9613, 0.18, 0.3800),
    vec4(-0.4067,  0.9135, 0.32, 0.2500),
    vec4( 0.6947,  0.7193, 0.56, 0.1550),
    vec4(-0.7431,  0.6691, 0.96, 0.0880),
    vec4( 0.9272,  0.3746, 1.64, 0.0420),
    vec4(-0.9272,  0.3746, 2.80, 0.0190),
    vec4( 0.9703, -0.2419, 4.78, 0.0085),
    vec4(-0.9613, -0.2756, 8.15, 0.0038)
);
const float EUV_OCEAN_SPEEDS[8] = float[8](1.329, 1.772, 2.344, 3.069, 4.011, 5.241, 6.848, 8.944);
const float EUV_OCEAN_GERSTNER_Q[8] = float[8](0.74, 0.68, 0.60, 0.50, 0.40, 0.32, 0.24, 0.18);
const float EUV_OCEAN_TAIL_RMS[8] = float[8](0.0035934, 0.0031256, 0.0024856, 0.0017322, 0.0010185, 0.0005440, 0.0002610, 0.0000959);
vec3 euv_aces(vec3 hdr) {
    vec3 safe_hdr = mix(hdr, vec3(0.0), bvec3(isnan(hdr.x) || isinf(hdr.x), isnan(hdr.y) || isinf(hdr.y), isnan(hdr.z) || isinf(hdr.z)));
    vec3 x = clamp(safe_hdr, vec3(0.0), vec3(64.0));
    vec3 num = x * (2.51 * x + 0.03);
    vec3 den = x * (2.43 * x + 0.59) + 0.14;
    vec3 cl = clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0));
    return mix(1.055 * pow(cl, vec3(1.0 / 2.4)) - 0.055, cl * 12.92, step(cl, vec3(0.0031308)));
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
vec2 euv_noise_grad(vec2 p) {
    vec2 fl = floor(p);
    vec2 f = p - fl;
    vec2 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    vec2 o = f - vec2(1.0);
    vec2 du = 30.0 * f * f * o * o;
    ivec2 i = ivec2(fl);
    uvec4 ux = uvec4(uint(i.x), uint(i.x + 1), uint(i.x), uint(i.x + 1));
    uvec4 uy = uvec4(uint(i.y), uint(i.y), uint(i.y + 1), uint(i.y + 1));
    uvec4 n = ux * 374761393u + uy * 668265263u;
    n = (n ^ (n >> 13u)) * 1274126177u;
    n ^= n >> 16u;
    vec4 h = vec4(n & 0x00FFFFFFu) * (1.0 / 16777215.0);
    float dx = du.x * ((h.y - h.x) * (1.0 - u.y) + (h.w - h.z) * u.y);
    float dy = du.y * ((h.z - h.x) * (1.0 - u.x) + (h.w - h.y) * u.x);
    return vec2(dx, dy);
}
float euv_cloud_fbm(vec2 p, int octs) {
    float val = 0.0;
    float amp = 0.52;
    float norm = 0.0;
    vec2 q = p;
    for (int i = 0; i < 4; ++i) {
        if (i >= octs) {
            break;
        }
        val += euv_noise(q) * amp;
        norm += amp;
        q = vec2(q.x * 1.68 - q.y * 0.52 + 13.7, q.x * 0.52 + q.y * 1.68 + 7.3);
        amp *= 0.50;
    }
    return (norm > 0.0) ? clamp(val / norm, 0.0, 1.0) : 0.0;
}
vec3 euv_horizon_sky_col(vec3 ray, vec3 sun_dir, vec2 sun_az_dir) {
    float rxz2 = dot(ray.xz, ray.xz);
    vec2 ray_az = (rxz2 > 1.0e-6) ? (ray.xz * inversesqrt(rxz2)) : vec2(0.0, 1.0);
    vec3 h_ray = vec3(ray_az.x, 0.0, ray_az.y);
    float h_sdot = clamp(dot(h_ray, sun_dir), 0.0, 1.0);
    float h_sp2 = h_sdot * h_sdot;
    float h_sp4 = h_sp2 * h_sp2;
    float h_sp16 = h_sp4 * h_sp4 * h_sp4 * h_sp4;
    float h_sp64 = h_sp16 * h_sp16 * h_sp16 * h_sp16;
    float h_az = clamp(dot(ray_az, sun_az_dir), 0.0, 1.0);
    float h_az2 = h_az * h_az;
    float h_az4 = h_az2 * h_az2;
    float h_disk = smoothstep(0.99910, 0.99968, h_sdot);
    float h_corona_inner = exp(-(1.0 - h_sdot) * 420.0);
    float h_corona_outer = exp(-(1.0 - h_sdot) * 42.0);
    return vec3(0.50, 0.52, 0.53)
        + vec3(0.36, 0.22, 0.07) * h_az4
        + vec3(0.50, 0.38, 0.22) * h_sp16
        + vec3(1.10, 0.96, 0.72) * h_sp64
        + vec3(0.24, 0.20, 0.14) * h_sp4
        + vec3(4.6, 3.95, 2.95) * h_disk
        + vec3(1.35, 1.02, 0.60) * h_corona_inner
        + vec3(0.32, 0.24, 0.13) * h_corona_outer;
}
vec3 euv_sky(vec3 ray, vec3 sun_dir, vec2 sun_az_dir, float sim_time, bool high_detail, float cloud_w, float sun_dim) {
    float ry = max(ray.y, 0.0);
    float sdot = clamp(dot(ray, sun_dir), 0.0, 1.0);
    float sp2 = sdot * sdot;
    float sp4 = sp2 * sp2;
    float sp16 = sp4 * sp4 * sp4 * sp4;
    float sp64 = sp16 * sp16 * sp16 * sp16;
    float rxz2 = dot(ray.xz, ray.xz);
    vec2 ray_az = (rxz2 > 1.0e-6) ? (ray.xz * inversesqrt(rxz2)) : vec2(0.0, 1.0);
    float az_d = clamp(dot(ray_az, sun_az_dir), 0.0, 1.0);
    float az2 = az_d * az_d;
    float sun_az_glow = az2 * az2;
    float disk = smoothstep(0.99910, 0.99968, sdot);
    float horiz_band = exp(-ry * 7.5);
    float warm_scale = high_detail ? 1.0 : 0.16;
    float tight_scale = high_detail ? 1.0 : 0.0;
    vec3 horiz_mist = (high_detail ? vec3(0.50, 0.52, 0.53) : vec3(0.07, 0.14, 0.56))
        + vec3(0.36, 0.22, 0.07) * (sun_az_glow * (0.45 + 0.55 * horiz_band) * warm_scale)
        + vec3(0.50, 0.38, 0.22) * (sp16 * tight_scale)
        + vec3(1.10, 0.96, 0.72) * (sp64 * tight_scale);
    vec3 mid_sky = high_detail ? vec3(0.092, 0.142, 0.190) : vec3(0.014, 0.068, 0.480);
    vec3 zenith = high_detail ? vec3(0.040, 0.082, 0.132) : vec3(0.006, 0.036, 0.350);
    float sky_t1 = smoothstep(0.0, 0.10, ry);
    float sky_t2 = smoothstep(0.08, 0.34, ry);
    vec3 base_sky = mix(mix(horiz_mist, mid_sky, sky_t1), zenith, sky_t2);
    base_sky += vec3(0.24, 0.20, 0.14) * (sp4 * (0.30 + 0.70 * horiz_band) * warm_scale);
    if (high_detail) {
        float ray_ang = (ray.x - sun_dir.x) / (ry + 0.11);
        float fan_a = sin(ray_ang * 3.6 + sim_time * 0.04) * 0.5 + 0.5;
        float fan_b = sin(ray_ang * 7.8 - 1.1) * 0.5 + 0.5;
        float shafts = clamp(fan_a * 0.62 + fan_b * 0.38, 0.0, 1.0);
        float crepuscular = shafts * shafts * sun_az_glow * exp(-ry * 4.8) * 0.14;
        base_sky += vec3(1.12, 0.92, 0.66) * crepuscular;
    }
    float horiz_clear = smoothstep(0.014, 0.115, ry);
    float cloud_alpha = 0.0;
    if (cloud_w > 0.001 && horiz_clear > 0.001) {
        bool full_cloud_detail = high_detail && horiz_clear > 0.14;
        float t_shell = (sqrt(ry * ry + 0.08) - ry) * 25.0;
        vec2 base_c = ray.xz * (t_shell * 0.46) + vec2(sim_time * 0.010, -sim_time * 0.006);
        float warp_a = euv_noise(base_c * 0.48 + vec2(3.1, -1.4));
        float warp_b = full_cloud_detail ? euv_noise(base_c * 1.35 + vec2(-2.3, 5.7)) : 0.5;
        vec2 c_uv = base_c + vec2((warp_a - 0.5) * 0.72 + (warp_b - 0.5) * 0.24, (warp_a - 0.5) * 0.72 - (warp_b - 0.5) * 0.24);
        float cloud_raw = euv_cloud_fbm(c_uv, high_detail ? 4 : 2);
        float puff_a = high_detail ? (euv_noise(c_uv * 2.4 + vec2(8.4, -3.9)) - 0.5) : 0.0;
        float puff_b = full_cloud_detail ? (euv_noise(c_uv * 5.2 + vec2(1.9, -2.6)) - 0.5) : 0.0;
        float puff_c = full_cloud_detail ? (euv_noise(c_uv * 9.4 + vec2(-4.1, 6.2)) - 0.5) : 0.0;
        float cloud_field = clamp(cloud_raw + puff_a * 0.22 + puff_b * 0.14 + puff_c * 0.06, 0.0, 1.0);
        float clearing = sun_az_glow * exp(-ry * 5.5) * 0.22;
        float cloud_cov = smoothstep(0.47, 0.78, cloud_field - clearing);
        float light_sample = high_detail ? euv_cloud_fbm(c_uv + vec2(sun_dir.x * 0.24, sun_dir.z * 0.18), 4) : (cloud_raw * 0.96);
        float dir_lit = clamp((cloud_raw - light_sample) * 3.2 + 0.44, 0.0, 1.0);
        float sun_lit_top = clamp(dir_lit * (0.38 + 0.62 * cloud_cov) + 0.16 * smoothstep(0.10, 0.42, ry) * cloud_cov, 0.0, 1.0);
        float silver_gold = cloud_cov * (1.0 - cloud_cov * 0.65) * sp16 * (0.35 + 0.65 * dir_lit);
        vec3 cloud_shadow = high_detail ? vec3(0.15, 0.18, 0.24) : vec3(0.036, 0.052, 0.082);
        vec3 cloud_bright = high_detail ? vec3(0.88, 0.86, 0.82) : vec3(0.28, 0.30, 0.34);
        vec3 cloud_col = mix(cloud_shadow, cloud_bright, sun_lit_top);
        cloud_col += vec3(0.85, 0.72, 0.48) * (silver_gold * warm_scale);
        float dist_aerial = smoothstep(0.02, 0.22, ry);
        cloud_col = mix(horiz_mist, cloud_col, dist_aerial);
        float zenith_fade = 1.0 - 0.72 * smoothstep(0.16, 0.32, ry);
        cloud_alpha = clamp(cloud_cov * 0.82 * horiz_clear * zenith_fade * cloud_w, 0.0, 0.84);
        base_sky = mix(base_sky, cloud_col, cloud_alpha);
    }
    if (high_detail) {
        float sun_trans = (1.0 - cloud_alpha * 0.45) * sun_dim;
        float corona_inner = exp(-(1.0 - sdot) * 420.0);
        float corona_outer = exp(-(1.0 - sdot) * 42.0);
        base_sky += (vec3(4.6, 3.95, 2.95) * disk + vec3(1.35, 1.02, 0.60) * corona_inner + vec3(0.32, 0.24, 0.13) * corona_outer) * sun_trans;
    }
    return base_sky;
}
vec2 euv_coastal_island_h(float ax, float d_ax) {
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
        float bluff_nyq = 46.0 * d_ax * 1.5;
        float bluff_aa = (bluff_nyq < 4.5) ? exp(-0.5 * bluff_nyq * bluff_nyq) : 0.0;
        float islet_nyq = 95.0 * d_ax * 1.5;
        float islet_aa = (islet_nyq < 4.5) ? exp(-0.5 * islet_nyq * islet_nyq) : 0.0;
        float near_r = max(
            0.048 * exp(-dr_n * dr_n) * (0.66 + 0.22 * sin(ax * 15.0 - 1.1) + 0.12 * cos(ax * 31.0 + 0.5)),
            0.0265 * exp(-db_n * db_n) * (0.90 + 0.10 * bluff_aa * cos(ax * 46.0))
        );
        float islet = 0.013 * exp(-di_n * di_n) * (0.78 + 0.22 * islet_aa * cos(ax * 95.0));
        near_h = max(near_h, max(near_r, islet));
    }
    return vec2(far_h, near_h);
}
float euv_ocean_swell_h(vec2 wp, float sim_time, float agitation) {
    const float INV_TAU = 0.15915494;
    const float TAU = 6.283185307;
    float q_scale = 1.0 / (1.0 + max(agitation - 1.0, 0.0) * 0.68);
    vec2 u = wp;
    for (int i = 0; i < 2; ++i) {
        vec4 sw = EUV_OCEAN_WAVES[i];
        float ph = (fract(dot(wp, sw.xy) * sw.z * INV_TAU) + fract(sim_time * EUV_OCEAN_SPEEDS[i] * INV_TAU)) * TAU;
        u -= sw.xy * (EUV_OCEAN_GERSTNER_Q[i] * q_scale * sw.w * agitation * cos(ph));
    }
    float set_ph = (fract(dot(wp, vec2(0.2756, 0.9613)) * 0.095 * INV_TAU) + fract(sim_time * 0.186 * INV_TAU)) * TAU;
    float swell_set = 0.80 + 0.30 * sin(set_ph);
    float h = 0.0;
    for (int i = 0; i < 2; ++i) {
        vec4 sw = EUV_OCEAN_WAVES[i];
        float ph = (fract(dot(u, sw.xy) * sw.z * INV_TAU) + fract(sim_time * EUV_OCEAN_SPEEDS[i] * INV_TAU)) * TAU;
        float s = sin(ph);
        float amp = sw.w * agitation * swell_set;
        float ka = min(sw.z * amp, 0.40);
        h += amp * (s + 0.35 * ka * (s * s - 0.5));
    }
    return h;
}
float euv_seabed_caustics(vec2 p, float sim_time) {
    vec2 u1 = p * 0.62 + vec2(sim_time * 0.18, -sim_time * 0.12);
    vec2 u2 = p * 0.86 + vec2(-sim_time * 0.14, sim_time * 0.21);
    float w1 = abs(sin(u1.x * 2.1 + cos(u1.y * 1.9 + sim_time * 0.9)));
    float w2 = abs(sin(u2.y * 2.3 - cos(u2.x * 2.0 - sim_time * 0.8)));
    float c = pow(clamp(1.0 - min(w1, w2), 0.0, 1.0), 4.0);
    return c * 0.72 + (1.0 - abs(w1 - w2)) * 0.28;
}
vec3 euv_coastal_horizon(vec3 base_sky, vec3 sun_dir, vec2 sun_az_dir, vec3 ray, float sim_time, float d_rx, float d_ry) {
    float ry = ray.y;
    if (ry >= 0.095 || ray.z <= 0.15) {
        return base_sky;
    }
    vec3 horiz_mist = euv_horizon_sky_col(ray, sun_dir, sun_az_dir);
    float inv_rz = 1.0 / max(ray.z, 0.25);
    float ax = ray.x * inv_rz;
    float d_ax = d_rx * inv_rz;
    float eps_ax = 0.004;
    vec2 ih = euv_coastal_island_h(ax, d_ax);
    float far_h = ih.x;
    float near_h = ih.y;
    float far_dh = 0.0;
    float near_dh = 0.0;
    if ((far_h > 0.002 && ry < far_h + 0.018) || (near_h > 0.002 && ry < near_h + 0.018)) {
        vec2 ih_p = euv_coastal_island_h(ax + eps_ax, d_ax);
        vec2 ih_m = euv_coastal_island_h(ax - eps_ax, d_ax);
        far_dh = (ih_p.x - ih_m.x) * (0.5 / eps_ax);
        near_dh = (ih_p.y - ih_m.y) * (0.5 / eps_ax);
    }
    float aa_y = max(d_ry * 1.25, 0.0009);
    float aa_x = max(d_ax * 1.25, 0.0009);
    float far_aa = max(length(vec2(d_ry, far_dh * d_ax)) * 1.25, 0.0009);
    float near_aa = max(length(vec2(d_ry, near_dh * d_ax)) * 1.25, 0.0009);
    float waterline_aa = max(d_ry * 4.2, 0.0036);
    float waterline_fade = smoothstep(0.0, waterline_aa, ry);
    vec3 col = base_sky;
    if (far_h > 0.002 && ry < far_h + far_aa * 2.0) {
        float far_mask = (1.0 - smoothstep(far_h - far_aa, far_h + far_aa, ry)) * waterline_fade;
        float far_slope = clamp(far_dh * 0.34, -1.0, 1.0);
        float far_sun = clamp(0.50 + far_slope * 0.45, 0.15, 1.0);
        vec3 far_col = mix(vec3(0.06, 0.09, 0.14), vec3(0.14, 0.17, 0.22), far_sun);
        float far_haze = 0.62 - 0.16 * smoothstep(0.0, 0.07, ry);
        far_col = mix(far_col, horiz_mist, far_haze);
        col = mix(col, far_col, far_mask);
    }
    if (near_h > 0.002 && ry < near_h + near_aa * 2.0) {
        float near_mask = (1.0 - smoothstep(near_h - near_aa, near_h + near_aa, ry)) * waterline_fade;
        float near_slope = clamp(near_dh * 0.38, -1.0, 1.0);
        float sun_side = clamp(0.50 + near_slope * 0.48, 0.12, 1.0);
        float cliff_band = smoothstep(0.003, 0.014, ry);
        float ridge_nyq = 76.0 * d_ax * 1.5;
        float ridge_aa = (ridge_nyq < 4.5) ? exp(-0.5 * ridge_nyq * ridge_nyq) : 0.0;
        float ridge_tex = 0.85 + 0.15 * ridge_aa * sin(ax * 76.0 + ry * 155.0);
        vec3 beach_sand = vec3(0.14, 0.18, 0.23);
        vec3 cliff_warm = vec3(0.14, 0.16, 0.18) * ridge_tex;
        vec3 cliff_cool = vec3(0.05, 0.08, 0.11) * ridge_tex;
        vec3 land_col = mix(beach_sand, mix(cliff_cool, cliff_warm, sun_side), cliff_band);
        float surf_fade = smoothstep(0.0, waterline_aa * 1.15, ry);
        float surf_line = (1.0 - smoothstep(waterline_aa * 0.6, max(0.0042, waterline_aa * 2.4), ry)) * 0.18 * surf_fade;
        land_col = mix(land_col, vec3(0.34, 0.40, 0.46), surf_line);
        float near_haze = 0.42 - 0.12 * smoothstep(0.0, 0.048, ry);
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
    float sxz2 = dot(sun_dir.xz, sun_dir.xz);
    vec2 sun_az_dir = (sxz2 > 1.0e-6) ? (sun_dir.xz * inversesqrt(sxz2)) : vec2(0.0, 1.0);
    float wake_active = u_sun_dir_wake.w;
    float raw_dx = (v_uv.x - 0.5) * 2.0 * aspect;
    float raw_dy = (horizon_v - v_uv.y) * 2.0;
    float rx_u = raw_dx * roll_cos + raw_dy * roll_sin;
    float ry_u = -raw_dx * roll_sin + raw_dy * roll_cos;
    vec3 ray_u = vec3(rx_u, ry_u, 1.62);
    float inv_rlen = inversesqrt(dot(ray_u, ray_u));
    vec3 ray = ray_u * inv_rlen;
    float inv_res_y = max(abs(dFdy(v_uv.y)), 1.0 / 16384.0);
    float base_d_ry = (2.0 * inv_res_y) * inv_rlen * max(1.0 - ray.y * ray.y, 0.15);
    float base_d_rx = (2.0 * inv_res_y) * inv_rlen;
    float d_ry = max(length(vec2(dFdx(ray.y), dFdy(ray.y))), base_d_ry);
    float d_rx = max(length(vec2(dFdx(ray.x), dFdy(ray.x))), base_d_rx);
    float storm_t = clamp((agitation - 1.0) / 0.85, 0.0, 1.0);
    float storm_mood = smoothstep(0.12, 0.88, storm_t);
    vec3 storm_sky_mul = vec3(1.0 - 0.68 * storm_mood, 1.0 - 0.64 * storm_mood, 1.0 - 0.50 * storm_mood);
    vec3 hdr;
    if (ray.y >= 0.0) {
        hdr = euv_sky(ray, sun_dir, sun_az_dir, sim_time, true, 1.0, 1.0 - 0.78 * storm_mood) * storm_sky_mul;
        hdr = euv_coastal_horizon(hdr, sun_dir, sun_az_dir, ray, sim_time, d_rx, d_ry);
    } else {
        float neg_ry_true = max(-ray.y, 1.0e-4);
        float dist_true = 1.95 / neg_ry_true;
        float dist = min(dist_true, 600.0);
        float horiz_blend = exp(-neg_ry_true * 42.0);
        float dist_haze = 1.0 - exp(-dist * 0.0028);
        float pixel_hor_aa = 1.0 - smoothstep(d_ry * 1.0, d_ry * 2.65, neg_ry_true);
        float atm_mix = clamp(max(max(horiz_blend, dist_haze), pixel_hor_aa), 0.0, 1.0);
        float atm_w = clamp((atm_mix - 0.002) * (1.0 / 0.998), 0.0, 1.0);
        if (atm_w >= 0.995) {
            hdr = euv_horizon_sky_col(ray, sun_dir, sun_az_dir) * storm_sky_mul;
        } else {
        float px_span_z = dist_true * (d_ry / neg_ry_true);
        float px_span_x = dist_true * d_rx;
        float px_span = max(px_span_z, px_span_x);
        float rip_span = max(px_span_x, px_span * 0.34);
        vec2 wp0 = ray.xz * dist;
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
        float set_ph = (fract(dot(wp0, vec2(0.2756, 0.9613)) * 0.095 * INV_TAU) + fract(sim_time * 0.186 * INV_TAU)) * TAU;
        float swell_set = 0.80 + 0.30 * sin(set_ph);
        float frxz2 = dot(ray.xz, ray.xz);
        vec2 fwd_xz = (frxz2 > 1.0e-6) ? (ray.xz * inversesqrt(frxz2)) : vec2(0.0, 1.0);
        vec2 right_xz = vec2(fwd_xz.y, -fwd_xz.x);
        float q_scale = 1.0 / (1.0 + max(agitation - 1.0, 0.0) * 0.68);
        float ag_cap = min(agitation, 1.45);
        float ag_cap_sq = ag_cap * ag_cap;
        float min_span = px_span_z * 0.52;
        vec2 wp = wp0;
        for (int wi = 0; wi < 4; ++wi) {
            vec4 sw = EUV_OCEAN_WAVES[wi];
            float nq = sw.z * min_span * 1.95;
            if (nq >= 4.5) {
                break;
            }
            float aa_inv = exp(-0.5 * nq * nq);
            float ph_i = (fract(dot(wp0, sw.xy) * sw.z * INV_TAU) + fract(sim_time * EUV_OCEAN_SPEEDS[wi] * INV_TAU)) * TAU;
            wp -= sw.xy * (EUV_OCEAN_GERSTNER_Q[wi] * q_scale * sw.w * agitation * cos(ph_i) * aa_inv);
        }
        float h = 0.0;
        vec2 grad_raw = vec2(0.0);
        float j_xx = 1.0;
        float j_zz = 1.0;
        float j_xz = 0.0;
        float normal_var = 0.0007;
        for (int wi = 0; wi < 8; ++wi) {
            vec4 wave = EUV_OCEAN_WAVES[wi];
            float freq = wave.z;
            if (freq * min_span * 1.95 >= 4.5) {
                normal_var += EUV_OCEAN_TAIL_RMS[wi] * ag_cap_sq;
                break;
            }
            vec2 wdir = wave.xy;
            float group_k = (wi < 3) ? swell_set : 1.0;
            float amp = wave.w * agitation * group_k;
            float w_span = max(max(abs(dot(wdir, fwd_xz)) * px_span_z, abs(dot(wdir, right_xz)) * px_span_x), min_span);
            float nyq = freq * w_span * 1.95;
            float aa_w = (nyq < 4.5) ? exp(-0.5 * nyq * nyq) : 0.0;
            float rms_s = wave.w * ag_cap * freq;
            normal_var += 0.10 * rms_s * rms_s * (1.0 - aa_w * aa_w);
            if (aa_w > 0.0005) {
                float t_ph = fract(sim_time * EUV_OCEAN_SPEEDS[wi] * INV_TAU);
                float s_ph = fract(dot(wp, wdir) * freq * INV_TAU);
                float ph = (s_ph + t_ph) * TAU;
                float sp = sin(ph);
                float cp = cos(ph);
                float amp_aa = amp * aa_w;
                float ka = min(freq * amp_aa, 0.40);
                h += amp_aa * (sp + 0.35 * ka * (sp * sp - 0.5));
                float slope = amp_aa * freq * cp * (1.0 + 0.70 * ka * sp);
                grad_raw += wdir * slope;
                float qka_s = min(EUV_OCEAN_GERSTNER_Q[wi] * q_scale * amp_aa * freq, 0.28) * sp;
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
        vec2 grad = vec2(grad_raw.x * j_zz - grad_raw.y * j_xz, grad_raw.y * j_xx - grad_raw.x * j_xz) * inv_jac;
        float break_j = clamp(1.0 - jac_raw, 0.0, 1.0);
        float cap_span = max(px_span_x, px_span_z * 0.85);
        vec2 cap_drift = vec2(sim_time * 0.2756, sim_time * 0.9613);
        float cap_nyq0 = cap_span * (1.35 * 1.45);
        float cap_aa0 = (cap_nyq0 < 4.5) ? exp(-0.5 * cap_nyq0 * cap_nyq0) : 0.0;
        normal_var += 0.0018 * (1.0 - cap_aa0 * cap_aa0) * ag_cap;
        if (cap_aa0 > 0.001) {
            float sc0 = cap_aa0 * (0.82 + 0.28 * ag_cap);
            vec2 r0_uv = vec2(wp.x * 0.82 - wp.y * 0.57, wp.x * 0.57 + wp.y * 0.82) * 1.35 + cap_drift * 0.18;
            vec2 cg = euv_noise_grad(r0_uv);
            grad += vec2(cg.x * 0.82 + cg.y * 0.57, -cg.x * 0.57 + cg.y * 0.82) * (0.080 * sc0);
            float cap0_curv = 0.048 * 2.8 * cap_aa0 * ag_cap * cap_span;
            normal_var += min(cap0_curv * cap0_curv * 0.20, 0.022);
        }
        float cap_nyq1 = cap_span * (6.2 * 2.15);
        float cap_aa1 = (cap_nyq1 < 4.5) ? exp(-0.5 * cap_nyq1 * cap_nyq1) : 0.0;
        normal_var += 0.0022 * (1.0 - cap_aa1 * cap_aa1) * ag_cap;
        if (cap_aa1 > 0.001) {
            float wind_gust = 0.46 + 0.78 * smoothstep(0.24, 0.78, euv_noise(wp * 0.14 + cap_drift * 0.22));
            float crest_exp = 0.62 + 0.55 * smoothstep(-0.38, 0.36, h);
            float sc = cap_aa1 * wind_gust * crest_exp * ag_cap;
            vec2 w_cap = wp + grad * 0.04;
            float p1a = (fract(dot(w_cap, vec2( 0.3420,  0.9397)) * 11.2 * INV_TAU) + fract(sim_time * 10.487 * INV_TAU)) * TAU;
            float p1b = (fract(dot(w_cap, vec2(-0.4695,  0.8829)) * 16.4 * INV_TAU) + fract(sim_time * 12.697 * INV_TAU)) * TAU;
            float p1c = (fract(dot(w_cap, vec2( 0.8192,  0.5736)) * 23.8 * INV_TAU) + fract(sim_time * 15.313 * INV_TAU)) * TAU;
            float g1a = cos(p1a) * 0.0028 * sc;
            float g1b = cos(p1b) * 0.0022 * sc;
            float g1c = cos(p1c) * 0.0016 * sc;
            vec2 r1_uv = vec2(wp.x * 0.64 + wp.y * 0.77, -wp.x * 0.77 + wp.y * 0.64) * 4.8 + cap_drift * 0.12;
            vec2 ng = euv_noise_grad(r1_uv);
            vec2 n_grad = vec2(ng.x * 0.64 - ng.y * 0.77, ng.x * 0.77 + ng.y * 0.64) * (0.040 * sc);
            grad += vec2(0.3420, 0.9397) * g1a + vec2(-0.4695, 0.8829) * g1b + vec2(0.8192, 0.5736) * g1c + n_grad;
            float cap_curv = 0.030 * 9.5 * cap_aa1 * ag_cap * cap_span;
            normal_var += min(cap_curv * cap_curv * 0.20, 0.028);
        }
        float cap_nyq2 = cap_span * (15.5 * 2.35);
        float cap_aa2 = (cap_nyq2 < 4.5) ? exp(-0.5 * cap_nyq2 * cap_nyq2) : 0.0;
        normal_var += 0.0012 * (1.0 - cap_aa2 * cap_aa2) * ag_cap;
        if (cap_aa2 > 0.001) {
            float sc2 = cap_aa2 * ag_cap;
            vec2 r2_uv = vec2(wp.x * 0.91 - wp.y * 0.41, wp.x * 0.41 + wp.y * 0.91) * 10.8 + vec2(-cap_drift.x * 0.20, cap_drift.y * 0.20);
            vec2 mg = euv_noise_grad(r2_uv);
            grad += vec2(mg.x * 0.91 + mg.y * 0.41, -mg.x * 0.41 + mg.y * 0.91) * (0.022 * sc2);
            float cap2_curv = 0.020 * 18.0 * cap_aa2 * ag_cap * cap_span;
            normal_var += min(cap2_curv * cap2_curv * 0.20, 0.020);
        }
        float eff_nvar = clamp(normal_var + min(px_span * 0.014, 0.032), 0.0012, 0.095);
        float wake_foam = 0.0;
        if (wake_active > 0.001 && dist < 140.0) {
            vec2 wake_uv = clamp(v_uv, vec2(0.5 / 96.0, 0.5 / 72.0), vec2(1.0 - 0.5 / 96.0, 1.0 - 0.5 / 72.0));
            vec4 wk = textureLod(u_wake_tex, wake_uv, 0.0);
            vec2 edge_d = min(v_uv, vec2(1.0) - v_uv);
            float edge_win = smoothstep(0.0, 0.045, edge_d.x) * smoothstep(0.0, 0.045, edge_d.y);
            float wake_dist_fade = 1.0 - smoothstep(95.0, 140.0, dist);
            float w_gain = clamp(wake_active, 0.0, 1.0) * edge_win * wake_dist_fade;
            vec2 flow = clamp((wk.rg - vec2(128.0 / 255.0)) * 4.0 * 0.42, vec2(-0.36), vec2(0.36)) * w_gain;
            grad += flow;
            wake_foam = wk.b * w_gain;
        }
        float boat_raw_dx = (boat_uv.x - 0.5) * 2.0 * aspect;
        float boat_raw_dy = (horizon_v - boat_uv.y) * 2.0;
        float boat_wx = (boat_raw_dx * roll_cos + boat_raw_dy * roll_sin) * (7.40 / 1.62);
        float boat_wz = 7.40;
        float boat_yaw = -0.340339 + sin(sim_time * 0.24) * 0.020;
        float by_c = cos(boat_yaw);
        float by_s = sin(boat_yaw);
        vec2 rel_b = wp0 - vec2(boat_wx, boat_wz);
        float hull_x = rel_b.x * by_c + rel_b.y * by_s;
        float hull_z = -rel_b.x * by_s + rel_b.y * by_c;
        float hull_ell_d2 = (hull_x * (1.0 / 1.85)) * (hull_x * (1.0 / 1.85)) + (hull_z * (1.0 / 0.82)) * (hull_z * (1.0 / 0.82));
        bool in_boat_wake = (hull_x > -4.2 && hull_x < 14.5 && abs(hull_z) < 7.5 && dist < 34.0);
        if (in_boat_wake) {
            float rip_nyq = rip_span * 4.5 * 1.65;
            float rip_aa = (rip_nyq < 4.5) ? exp(-0.5 * rip_nyq * rip_nyq) : 0.0;
            if (rip_aa > 0.001) {
                vec2 loc_g = vec2(0.0);
                if (hull_ell_d2 > 0.42 && hull_ell_d2 < 16.0) {
                    float r_ell = sqrt(hull_ell_d2);
                    float organic_mod = 0.56 + 0.58 * euv_noise(vec2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80) * 1.25 + vec2(-sim_time * 0.12, sim_time * 0.09));
                    float rip_env = exp(-max(r_ell - 0.90, 0.0) * 0.74) * smoothstep(0.60, 1.00, r_ell) * organic_mod * rip_aa;
                    float disp_ph = (fract(r_ell * (4.2 + 0.42 * r_ell) * INV_TAU) - fract(sim_time * 1.05 * INV_TAU)) * TAU;
                    float rip_wave = cos(disp_ph) * 0.105 * rip_env;
                    float inv_re = 1.0 / max(r_ell, 0.2);
                    loc_g += vec2(hull_x * (1.0 / 1.85), hull_z * (1.0 / 0.82)) * (inv_re * rip_wave);
                    float rip_curv = 0.105 * 4.8 * rip_env * rip_span;
                    eff_nvar = clamp(eff_nvar + min(rip_curv * rip_curv * 0.18, 0.018), 0.0012, 0.095);
                }
                float kx = hull_x + 1.15;
                if (kx > 0.0 && kx < 13.5) {
                    float arm_z = 0.34 + kx * 0.3535;
                    float d_arm = abs(abs(hull_z) - arm_z);
                    float k_decay = inversesqrt(1.0 + kx * 0.42);
                    float k_env = exp(-d_arm * d_arm * 8.50) * smoothstep(0.0, 0.55, kx) * exp(-kx * 0.11) * k_decay * rip_aa;
                    float k_ph = (fract((d_arm * 6.4 - kx * 1.65) * INV_TAU) - fract(sim_time * 0.95 * INV_TAU)) * TAU;
                    float k_sl = cos(k_ph) * 0.215 * k_env;
                    loc_g += vec2(-0.35, clamp(hull_z * 2.4, -1.0, 1.0)) * k_sl;
                    float t_env = exp(-(hull_z * hull_z) / max(arm_z * arm_z * 0.55, 0.20)) * smoothstep(0.60, 1.7, kx) * exp(-kx * 0.20) * k_decay * rip_aa;
                    float t_ph = (fract(kx * 2.8 * INV_TAU) - fract(sim_time * 1.05 * INV_TAU)) * TAU;
                    loc_g.x += cos(t_ph) * 0.068 * t_env;
                    float k_curv = 0.215 * 6.4 * k_env * rip_span;
                    eff_nvar = clamp(eff_nvar + min(k_curv * k_curv * 0.18, 0.022), 0.0012, 0.095);
                }
                grad += vec2(loc_g.x * by_c - loc_g.y * by_s, loc_g.x * by_s + loc_g.y * by_c);
            }
        }
        vec2 raw_bd = vec2((v_uv.x - boat_uv.x) * aspect, v_uv.y - boat_uv.y);
        vec2 rot_bd = vec2(raw_bd.x * roll_cos - raw_bd.y * roll_sin, raw_bd.x * roll_sin + raw_bd.y * roll_cos);
        vec3 norm = normalize(vec3(-grad.x, 1.0, -grad.y));
        vec3 view_dir = -ray;
        float raw_ndv = dot(norm, view_dir);
        if (raw_ndv < 0.08) {
            float bend = smoothstep(0.08, -0.15, raw_ndv) * 0.65;
            norm = normalize(mix(norm, vec3(0.0, 1.0, 0.0), bend));
        }
        float ndv = clamp(dot(norm, view_dir), 0.015, 1.0);
        float om_nv = 1.0 - ndv;
        float om_nv2 = om_nv * om_nv;
        float fresnel = clamp(0.0204 + (0.94 - min(eff_nvar * 1.6, 0.30)) * (om_nv2 * om_nv2 * om_nv), 0.020, 0.88);
        vec3 refl_dir = reflect(ray, norm);
        float raw_refl_y = refl_dir.y;
        refl_dir.y = max(abs(raw_refl_y), 0.015);
        float refl_cloud_w = 1.0 - smoothstep(0.54, 0.78, atm_w);
        vec3 sky_refl = euv_sky(normalize(refl_dir), sun_dir, sun_az_dir, sim_time, false, refl_cloud_w, 1.0);
        float sky_occ = smoothstep(-0.26, 0.12, raw_refl_y);
        sky_refl = mix(vec3(0.002, 0.018, 0.068), sky_refl, sky_occ) * vec3(1.0 - 0.42 * storm_mood, 1.0 - 0.34 * storm_mood, 1.0 - 0.24 * storm_mood);
        float inv_rz_w = 1.0 / max(ray.z, 0.25);
        float ax_w = ray.x * inv_rz_w;
        if (dist > 22.0 && neg_ry_true < 0.098 && atm_w < 0.94) {
            float d_ax_w = d_rx * inv_rz_w;
            vec2 ih_w = euv_coastal_island_h(ax_w + grad.x * 0.045, d_ax_w);
            float isl_ref_h = max(ih_w.y, ih_w.x * 0.55);
            float ref_dist_fade = smoothstep(22.0, 44.0, dist);
            float ref_hor_fade = smoothstep(d_ry * 0.8, d_ry * 3.5, neg_ry_true);
            float ref_band = (1.0 - smoothstep(0.0, isl_ref_h * 1.25 + 0.008, neg_ry_true)) * smoothstep(0.005, 0.026, isl_ref_h) * ref_dist_fade * ref_hor_fade;
            sky_refl = mix(sky_refl, vec3(0.07, 0.14, 0.21), ref_band * 0.44);
        }
        float cloud_sun_vis = 1.0;
        if (dist > 4.0 && dist < 240.0 && atm_w < 0.92) {
            vec2 cs_uv = (wp0 + sun_dir.xz * 22.0) * 0.026 + vec2(sim_time * 0.016, -sim_time * 0.009);
            float cs_n1 = euv_noise(cs_uv);
            float cs_n2 = 0.5 + 0.5 * sin(cs_uv.x * 4.3 + cs_uv.y * 2.9 + 1.4);
            float cs_cov = smoothstep(0.45, 0.74, cs_n1 * 0.74 + cs_n2 * 0.26);
            float cs_fade = (1.0 - smoothstep(0.75, 0.92, atm_w)) * (1.0 - smoothstep(160.0, 240.0, dist));
            float cs_dist = smoothstep(4.0, 14.0, dist) * exp(-dist * 0.0038) * cs_fade;
            cloud_sun_vis = mix(1.0, 0.42, cs_cov * cs_dist);
        }
        float ndl = max(dot(norm, sun_dir), 0.0);
        float grazing_mask = smoothstep(-0.02, 0.07, raw_ndv) * smoothstep(d_ry * 1.0, d_ry * 7.0, neg_ry_true);
        vec3 spec = vec3(0.0);
        if (grazing_mask > 0.001 && ndl > 0.001) {
            vec3 hv_raw = view_dir + sun_dir;
            float hv2 = dot(hv_raw, hv_raw);
            vec3 half_vec = (hv2 > 1.0e-6) ? (hv_raw * inversesqrt(hv2)) : vec3(0.0, 1.0, 0.0);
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
            spec = (vec3(1.18, 1.24, 1.28) * (core_e * 0.48) + vec3(0.66, 0.80, 0.96) * (sheen_e * 0.030)) * (0.48 + 0.52 * cloud_sun_vis) * grazing_mask * (1.0 - 0.34 * storm_mood);
        }
        float crest_thin = smoothstep(0.10, 0.56, h) * (0.42 + 0.58 * smoothstep(0.18, 0.55, break_j));
        float trough_ao = 0.04 + 0.96 * smoothstep(-0.56, 0.44, h);
        float slope_lit = clamp(0.20 + 0.80 * ndl, 0.18, 1.0);
        vec3 sss_raw = -sun_dir + norm * 0.48;
        float sss2 = dot(sss_raw, sss_raw);
        vec3 sss_axis = (sss2 > 1.0e-6) ? (sss_raw * inversesqrt(sss2)) : vec3(0.0, 1.0, 0.0);
        float sss_v = max(dot(view_dir, sss_axis), 0.0);
        float sss_back = sss_v * sss_v * sss_v;
        float sss_side = ndl * 0.34 + 0.10;
        float sss = (sss_back * 0.96 + sss_side * 0.32) * crest_thin * crest_thin * (1.0 - fresnel * 0.84) * exp(-dist * 0.014) * cloud_sun_vis;
        float shoal_w = 0.0;
        if (dist < 68.0) {
            float shoal_n = euv_noise(wp0 * 0.042 + vec2(-1.8, 3.4));
            float flank_bias = smoothstep(0.24, 0.88, abs(ax_w));
            float shoal_fade = 1.0 - smoothstep(48.0, 68.0, dist);
            shoal_w = smoothstep(0.52, 0.84, shoal_n + flank_bias * 0.20) * exp(-dist * 0.020) * shoal_fade * (1.0 - fresnel * 0.82);
        }
        vec3 deep_trough = vec3(0.00008, 0.0044, 0.125);
        vec3 mid_sea = vec3(0.0008, 0.032, 0.495);
        vec3 shoal_col = vec3(0.0020, 0.092, 0.520);
        float water_depth = mix(0.72, 5.4, clamp((1.0 - shoal_w * 0.78) * (1.0 - trough_ao * 0.30), 0.0, 1.0));
        vec3 beer_trans = exp(-water_depth * vec3(0.48, 0.15, 0.060));
        vec3 refr_ray = refract(ray, norm, 0.75);
        vec2 seabed_p = wp0 + refr_ray.xz * (water_depth / max(-refr_ray.y, 0.25));
        float caustics_v = (dist < 28.0) ? (euv_seabed_caustics(seabed_p, sim_time) * exp(-dist * 0.042) * cloud_sun_vis) : 0.0;
        vec3 seabed_col = mix(vec3(0.02, 0.06, 0.10), vec3(0.12, 0.17, 0.19), shoal_w) * (0.34 + 0.84 * caustics_v);
        vec3 base_water = mix(deep_trough, mid_sea, trough_ao);
        base_water = mix(base_water, shoal_col, shoal_w * 0.42);
        base_water = mix(base_water, seabed_col, beer_trans * (0.12 + 0.28 * shoal_w) * (1.0 - fresnel * 0.85));
        vec3 sss_glow = vec3(0.010, 0.30, 0.30) * sss + vec3(0.004, 0.18, 0.26) * (crest_thin * exp(-dist * 0.030) * 0.15 * cloud_sun_vis);
        vec3 deep_body = base_water * ((0.58 + 0.42 * cloud_sun_vis) * slope_lit) + sss_glow;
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
            vec3 paper_refl_col = mix(vec3(0.56, 0.60, 0.66), vec3(0.94, 0.90, 0.80), fold_lit);
            float wave_slice = smoothstep(-0.16, 0.24, norm.z + grad.y * 0.45);
            hdr = mix(hdr, paper_refl_col * (0.48 + 0.42 * fresnel), paper_mask * (0.10 + 0.42 * wave_slice) * (1.0 - 0.28 * storm_t));
        }
        vec2 buoy_xz = vec2(-0.39 * aspect * 17.5 * (1.0 - 0.50 * abs(roll_sin)), 17.5);
        vec2 buoy_rel = wp0 - buoy_xz;
        float buoy_d2 = dot(buoy_rel, buoy_rel);
        float ref_dx = wp0.x - buoy_xz.x * (wp0.y * (1.0 / 17.5));
        if (abs(ref_dx) < 1.35 && buoy_rel.y < 0.25 && buoy_rel.y > -4.5) {
            float ref_t = clamp(-buoy_rel.y / 4.5, 0.0, 1.0);
            float ref_x = ref_dx + grad.x * (0.28 + 0.55 * ref_t);
            float ref_w = 0.36 + 0.14 * ref_t;
            float ref_band = (1.0 - smoothstep(ref_w * 0.32, ref_w, abs(ref_x))) * exp(-ref_t * 2.1) * smoothstep(-0.20, 0.22, norm.z + grad.y * 0.45);
            float lantern_tip = smoothstep(0.42, 0.80, ref_t) * (1.0 - smoothstep(0.84, 1.0, ref_t));
            vec3 b_ref_col = vec3(0.82 + 0.62 * lantern_tip, 0.14 + 0.74 * lantern_tip, 0.10 + 0.14 * lantern_tip);
            hdr = mix(hdr, b_ref_col, clamp(ref_band * 0.52 * (1.0 - 0.30 * storm_t), 0.0, 0.52));
        }
        if (buoy_d2 < 8.5) {
            float buoy_ao = (1.0 - smoothstep(0.14, 1.15, buoy_d2)) * 0.42;
            hdr *= (1.0 - buoy_ao);
            float buoy_aa = 1.0 - smoothstep(0.08, 0.55, px_span_x);
            float b_r = sqrt(buoy_d2);
            float bn1 = euv_noise(vec2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80) * 3.4 + vec2(sim_time * 0.16, -sim_time * 0.12));
            float bn2 = euv_noise(vec2(wp0.x * 0.52 + wp0.y * 0.85, -wp0.x * 0.85 + wp0.y * 0.52) * 8.2 + vec2(-sim_time * 0.22, sim_time * 0.18));
            float r_jagged = b_r + (bn1 - 0.5) * 0.36 + (bn2 - 0.5) * 0.18;
            float b_collar = smoothstep(0.32, 0.56, r_jagged) * (1.0 - smoothstep(0.68, 1.18, r_jagged));
            float b_ring = smoothstep(0.90, 1.35, r_jagged) * (1.0 - smoothstep(1.65, 2.55, r_jagged));
            float b_rip = 0.5 + 0.5 * cos(r_jagged * 5.6 - sim_time * 2.6);
            float b_web = 1.0 - abs(bn2 * 2.0 - 1.0);
            float b_lace = smoothstep(0.38, 0.78, bn1 * 0.45 + b_web * 0.55);
            hdr = mix(hdr, vec3(0.88, 0.93, 0.96), clamp((b_collar * 0.68 + b_ring * b_rip * 0.38) * b_lace * buoy_aa, 0.0, 0.62));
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
            vec2 l_uv = vec2((wp0.x * 0.9613 - wp0.y * 0.2756) * 0.44 + h_norm * 0.45, (wp0.x * 0.2756 + wp0.y * 0.9613) * 0.055 - sim_time * 0.042);
            float l_n = euv_noise(l_uv);
            lang_mask = smoothstep(0.80 - 0.06 * storm_t, 0.93 - 0.05 * storm_t, l_n) * lang_aa * (0.12 + 0.24 * storm_t);
        }
        float raw_foam = clamp(cap_mask + apron_mask * 0.62 + lang_mask + wake_foam * 0.65, 0.0, 1.0);
        if (raw_foam > 0.015) {
            float fw_x = euv_noise(vec2(wp0.x * 0.82 - wp0.y * 0.57, wp0.x * 0.57 + wp0.y * 0.82) * 1.45 + vec2(-sim_time * 0.08, sim_time * 0.06)) - 0.5;
            float fw_z = euv_noise(vec2(wp0.x * 0.57 + wp0.y * 0.82, -wp0.x * 0.82 + wp0.y * 0.57) * 1.45 + vec2(7.3 + sim_time * 0.06, -4.1 - sim_time * 0.08)) - 0.5;
            vec2 dwp = wp0 + vec2(fw_x, fw_z) * 0.68;
            float fn1 = 1.0 - abs(euv_noise(vec2(dwp.x * 0.80 - dwp.y * 0.60, dwp.x * 0.60 + dwp.y * 0.80) * 2.8 + vec2(-sim_time * 0.12, sim_time * 0.09)) * 2.0 - 1.0);
            float fn2_aa = 1.0 - smoothstep(0.032, 0.20, rip_span);
            float fn2_raw = 1.0 - abs(euv_noise(vec2(dwp.x * 0.45 + dwp.y * 0.89, -dwp.x * 0.89 + dwp.y * 0.45) * 6.8 + vec2(sim_time * 0.16, -sim_time * 0.12)) * 2.0 - 1.0);
            float fn2 = mix(0.5, fn2_raw, fn2_aa);
            float fn3_aa = 1.0 - smoothstep(0.018, 0.10, rip_span);
            float fn3 = mix(0.5, euv_noise(vec2(dwp.x * 0.92 - dwp.y * 0.39, dwp.x * 0.39 + dwp.y * 0.92) * 15.5 + vec2(-sim_time * 0.20, sim_time * 0.16)), fn3_aa);
            float web_field = fn1 * 0.44 + fn2 * 0.38 + fn3 * 0.18;
            float lace = smoothstep(0.40, 0.74, web_field + cap_mask * 0.16);
            float apron_lace = smoothstep(0.54, 0.82, fn1 * 0.52 + fn2 * 0.48);
            float foam_cov = clamp((cap_mask * lace * 0.90 + apron_mask * apron_lace * 0.54 + lang_mask * (0.35 + 0.65 * fn2) + wake_foam * (0.45 + 0.55 * fn1) * 0.62) * (0.68 + 0.32 * cloud_sun_vis), 0.0, 0.88);
            vec3 foam_col = mix(vec3(0.26, 0.38, 0.50), vec3(0.98, 0.99, 0.98), clamp(0.38 + 0.62 * ndl, 0.0, 1.0) * (0.62 + 0.38 * cloud_sun_vis));
            hdr = mix(hdr, foam_col, foam_cov);
            float spindrift_aa = 1.0 - smoothstep(0.014, 0.075, rip_span);
            if (cap_mask > 0.55 && spindrift_aa > 0.01) {
                float sp_n = euv_noise(vec2(dwp.x * 0.80 - dwp.y * 0.60, dwp.x * 0.60 + dwp.y * 0.80) * 24.0 + vec2(-sim_time * 0.60, -sim_time * 1.05));
                float spindrift = smoothstep(0.76, 0.92, sp_n) * smoothstep(0.55, 0.90, cap_mask) * spindrift_aa * (0.18 + 0.34 * storm_t);
                hdr += vec3(0.88 + 0.28 * cloud_sun_vis, 0.93 + 0.24 * cloud_sun_vis, 1.00 + 0.14 * cloud_sun_vis) * spindrift;
            }
        }
        if (in_boat_wake) {
            if (hull_ell_d2 < 1.25) {
                float contact_ao = (1.0 - smoothstep(0.20, 1.18, hull_ell_d2)) * 0.34;
                hdr *= vec3(1.0 - contact_ao, 1.0 - contact_ao * 0.82, 1.0 - contact_ao * 0.72);
            }
            float rim_band = smoothstep(0.58, 0.90, hull_ell_d2) * (1.0 - smoothstep(0.98, 1.48, hull_ell_d2));
            float kx = max(hull_x + 1.15, 0.0);
            float arm_z = 0.34 + kx * 0.3535;
            float d_arm = abs(abs(hull_z) - arm_z);
            float k_decay = inversesqrt(1.0 + kx * 0.42);
            float arm_crest = 0.45 + 0.55 * max(cos(d_arm * 7.5 - kx * 1.8 - sim_time * 1.05), 0.0);
            float kelvin_arms = exp(-d_arm * d_arm * 13.5) * smoothstep(0.0, 0.48, kx) * exp(-kx * 0.13) * k_decay * arm_crest * 0.96;
            float stern_trail = exp(-hull_z * hull_z * 4.20) * smoothstep(0.85, 1.75, kx) * exp(-max(kx - 0.85, 0.0) * 0.28) * 0.20;
            float bx_c = hull_x + 1.70;
            float bow_curl = exp(-(bx_c * bx_c * 2.40 + hull_z * hull_z * 3.10)) * 0.84;
            float collar_mask = clamp(rim_band * 0.72 + kelvin_arms + stern_trail + bow_curl, 0.0, 1.0);
            if (collar_mask > 0.02) {
                float collar_aa = 1.0 - smoothstep(0.040, 0.45, rip_span);
                vec2 rwp = vec2(wp0.x * 0.80 - wp0.y * 0.60, wp0.x * 0.60 + wp0.y * 0.80);
                float lacy_a = 1.0 - abs(euv_noise(rwp * 5.6 + vec2(2.3, -1.7)) * 2.0 - 1.0);
                float lacy_b = mix(0.5, 1.0 - abs(euv_noise(rwp * 14.5 + vec2(-sim_time * 0.14, 4.1)) * 2.0 - 1.0), collar_aa);
                float flecks = mix(0.5, euv_noise(rwp * 28.0 + vec2(7.1, -sim_time * 0.20)), collar_aa * collar_aa);
                float foam_pat = smoothstep(0.46, 0.78, lacy_a * 0.42 + lacy_b * 0.38 + flecks * 0.20);
                float spray_dots = smoothstep(0.68, 0.88, flecks) * (rim_band + bow_curl + kelvin_arms * 0.6) * 0.48 * (1.0 - smoothstep(0.022, 0.14, rip_span));
                float hull_foam = clamp(collar_mask * foam_pat * 0.64 + spray_dots, 0.0, 0.76);
                vec3 bf_col = mix(vec3(0.34, 0.46, 0.56), vec3(1.00, 1.00, 1.00), clamp(0.44 + 0.56 * ndl, 0.0, 1.0) * (0.64 + 0.36 * cloud_sun_vis));
                hdr = mix(hdr, bf_col, hull_foam);
            }
        }
        if (atm_w > 0.0) {
            vec3 fog_col = euv_horizon_sky_col(ray, sun_dir, sun_az_dir) * storm_sky_mul;
            hdr = mix(hdr, fog_col, atm_w);
        }
        }
    }
    float hdr_peak = max(hdr.r, max(hdr.g, hdr.b));
    float bloom_w = smoothstep(1.15, 2.85, hdr_peak);
    vec3 ocean_bloom = max(hdr - vec3(1.05), vec3(0.0)) * (0.18 * bloom_w);
    vec2 vig_uv = v_uv * 2.0 - vec2(1.0);
    float vignette = 1.0 - clamp(dot(vig_uv, vig_uv) * 0.095, 0.0, 0.22);
    hdr = (hdr + ocean_bloom) * vignette;
    float ign = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    out_color = vec4(clamp(euv_aces(hdr) + (ign - 0.5) * (1.0 / 255.0), vec3(0.0), vec3(1.0)), 1.0);
}
"#;

pub const GLSL_ES3_SCENE_3D_SKY_FRAG: &str = r#"#version 300 es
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
    vec3 x = clamp(max(hdr, vec3(0.0)), vec3(0.0), vec3(64.0));
    vec3 num = x * (2.51 * x + 0.03);
    vec3 den = x * (2.43 * x + 0.59) + 0.14;
    vec3 cl = clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0));
    return mix(1.055 * pow(cl, vec3(1.0 / 2.4)) - 0.055, cl * 12.92, step(cl, vec3(0.0031308)));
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
        float hor_fade = smoothstep(0.012, 0.16, ry) * (1.0 - smoothstep(0.92, 0.998, ry) * 0.45);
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

pub const GLSL_ES3_SCENE_3D_MESH_FRAG: &str = r#"#version 300 es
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
    vec3 x = clamp(max(hdr, vec3(0.0)), vec3(0.0), vec3(64.0));
    vec3 num = x * (2.51 * x + 0.03);
    vec3 den = x * (2.43 * x + 0.59) + 0.14;
    vec3 cl = clamp(num / max(den, vec3(0.0001)), vec3(0.0), vec3(1.0));
    return mix(1.055 * pow(cl, vec3(1.0 / 2.4)) - 0.055, cl * 12.92, step(cl, vec3(0.0031308)));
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
                    vec3 shop = (sh < 0.42) ? vec3(1.26, 0.88, 0.44) : ((sh < 0.68) ? vec3(1.06, 0.72, 0.34) : ((sh < 0.84) ? vec3(0.96, 0.98, 1.04) : vec3(0.0)));
                    float shop_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(vec3(0.76, 0.62, 0.44), shop, shop_coh) * (pane * 0.72 * rough_att);
                } else {
                    float su = hit_u * 0.48;
                    float sy = hit_y * 0.33;
                    float pane = euv_box_pulse(su, 0.14, 0.86, refl_blur) * euv_box_pulse(sy, 0.18, 0.84, refl_blur);
                    float ch = euv_hash(vec2(floor(su), floor(sy)));
                    vec3 win_glow = (ch < 0.24) ? vec3(1.30, 0.90, 0.44)
                        : ((ch < 0.36) ? vec3(1.08, 0.72, 0.34)
                        : ((ch < 0.45) ? vec3(0.96, 0.98, 1.04)
                        : ((ch < 0.50) ? vec3(0.52, 0.68, 0.90) : vec3(0.0))));
                    float win_coh = 1.0 - smoothstep(0.10, 0.28, refl_blur);
                    facade_col += mix(vec3(0.46, 0.38, 0.28), win_glow, win_coh) * (pane * (0.38 + 0.56 * rough_att));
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
                vec3 lamp_c = (lp_h < 0.50) ? vec3(1.48, 1.04, 0.52) : vec3(1.42, 1.38, 1.32);
                env_col += lamp_c * (lamp_glow * (1.35 - roughness * 0.72));
            }
            if (abs(lx) < 11.4 && lz < -40.0 && lz > -76.0) {
                float dx_bar = abs(abs(lx) - 4.2);
                float tz_phase = fract((lz + 46.0) / 12.0);
                float dz_bar = min(abs(tz_phase - 0.5), 0.5) * 12.0;
                float bar_w = 0.28 + roughness * 2.2;
                float bar_l = 2.4 + roughness * 3.0;
                float bar_glow = exp(-(dx_bar * dx_bar) / (bar_w * bar_w) - max(dz_bar - 2.3, 0.0) * max(dz_bar - 2.3, 0.0) / (bar_l * bar_l)) * exp(-t_lamp * 0.014);
                env_col += vec3(3.6, 3.7, 3.85) * (bar_glow * (1.25 - roughness * 0.75));
            }
        }
    }
    return env_col;
}
void main() {
    vec3 to_cam = u_camera_pos.xyz - v_world_pos;
    float dist = max(length(to_cam), 0.0001);
    vec3 view_dir = to_cam / dist;
    float sun_len = length(u_sun_dir_fog.xyz);
    vec3 sun_dir = (sun_len > 1.0e-5) ? (u_sun_dir_fog.xyz / sun_len) : vec3(0.0, 1.0, 0.0);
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
    if (v_detail_mode > 6.5 && v_detail_mode < 7.5 && !gl_FrontFacing) {
        discard;
    }
    float n_len = length(v_world_norm);
    vec3 norm = (n_len > 1.0e-5) ? (v_world_norm / n_len) : vec3(0.0, 1.0, 0.0);
    if (!gl_FrontFacing) {
        norm = -norm;
    }
    float out_alpha = 1.0;
    vec3 dpdx = dFdx(v_world_pos);
    vec3 dpdy = dFdy(v_world_pos);
    vec3 fw_p = abs(dpdx) + abs(dpdy);
    float fw_xz = length(fw_p.xz);
    float fw_p_len = length(fw_p);
    float fw_n_len = length(fwidth(norm));
    vec3 base_col = clamp(v_base_met.rgb, 0.0, 1.0);
    float metallic = clamp(v_base_met.w, 0.0, 1.0);
    float roughness = clamp(v_emissive_rough.w, 0.05, 1.0);
    float emit_scale = (v_submat_mode > 2.01 && v_submat_mode < 2.5) ? ((v_submat_mode - 2.0) * 20.0) : 1.65;
    vec3 emissive = (v_submat_mode > 1.5 && v_submat_mode < 2.5) ? base_col * emit_scale : v_emissive_rough.rgb;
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
    if (v_detail_mode > 0.5 && v_detail_mode < 1.5 && norm.y > 0.25) {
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
                float r_mz = clamp(wpz, -267.81, 265.18);
                float r_cx = -92.0 + 9.0 * sin(r_mz * 0.022) + 3.5 * cos(r_mz * 0.048);
                float d_ns = length(vec2(wpx - r_cx, wpz - r_mz));
                float r_enx = clamp(wpx, -85.21, 162.0);
                float r_enz = -266.0 + 4.5 * sin(r_enx * 0.032);
                float fl_en = smoothstep(130.0, 160.0, r_enx) * 7.2;
                float d_en = max(length(vec2(wpx - r_enx, wpz - r_enz)) - fl_en, 0.0);
                float r_esx = clamp(wpx, -92.45, 162.0);
                float r_esz = 266.0 + 4.5 * sin(r_esx * 0.032);
                float fl_es = smoothstep(130.0, 160.0, r_esx) * 7.2;
                float d_es = max(length(vec2(wpx - r_esx, wpz - r_esz)) - fl_es, 0.0);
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
                if (v_world_pos.y > 0.12) {
                    float mtn_h = v_world_pos.y;
                    float mtn_w = smoothstep(0.12, 3.2, mtn_h);
                    float rock_n1 = euv_noise(vec2(wpx * 0.045 + mtn_h * 0.12, wpz * 0.045 - mtn_h * 0.09));
                    float rock_n2 = euv_noise(vec2(wpx * 0.22 - 4.1, wpz * 0.22 + mtn_h * 0.48));
                    float strata = 0.5 + 0.5 * sin(mtn_h * 1.15 + rock_n1 * 3.8);
                    vec3 foothill_col = mix(vec3(0.085, 0.195, 0.068), vec3(0.135, 0.225, 0.082), grass_n1);
                    vec3 alpine_pine = mix(vec3(0.062, 0.138, 0.062), vec3(0.115, 0.165, 0.075), grass_n2);
                    vec3 granite_col = mix(vec3(0.22, 0.23, 0.25), vec3(0.42, 0.41, 0.39), rock_n1 * 0.55 + strata * 0.45) * (0.85 + 0.28 * rock_n2);
                    vec3 veg_col = mix(foothill_col, alpine_pine, smoothstep(10.0, 28.0, mtn_h));
                    float slope_rock = smoothstep(0.965, 0.855, norm.y);
                    float elev_rock = smoothstep(24.0, 46.0, mtn_h + (rock_n1 - 0.5) * 8.0);
                    float rock_w = clamp(max(slope_rock, elev_rock), 0.0, 1.0);
                    vec3 mtn_col = mix(veg_col, granite_col, rock_w);
                    float high_scree = smoothstep(46.0, 60.0, mtn_h + (rock_n2 - 0.5) * 6.0) * smoothstep(0.84, 0.96, norm.y);
                    mtn_col = mix(mtn_col, vec3(0.68, 0.70, 0.72), high_scree * 0.52);
                    base_col = mix(base_col, mtn_col, mtn_w);
                    roughness = mix(roughness, mix(0.88, 0.94, rock_w), mtn_w);
                    env_boost = mix(env_boost, 0.44, mtn_w);
                    contact_ao = mix(contact_ao, mix(0.76, 1.0, smoothstep(0.70, 0.98, norm.y)), mtn_w);
                }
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
                vec3 dry_road = (base_col * 0.94 + vec3(0.012, 0.014, 0.018))
                    * (1.0 + grain_n * 0.28 * micro_fade)
                    * (1.0 - 0.14 * tire_wear)
                    * (1.0 - 0.22 * gutter_band);
                vec3 road_col = dry_road;
                float dash_on = euv_box_pulse(road_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                float lane_w = euv_box_band(abs_u, 3.30, 3.46, fw_u) * dash_on * om_curb;
                float shoulder_w = euv_box_band(abs_u, 9.15, 9.35, fw_u) * om_curb;
                float white_w = max(shoulder_w, lane_w);
                if (white_w > 0.005) {
                    float pv = 0.92 + grain_n * 0.14 * micro_fade;
                    road_col = mix(road_col, vec3(0.84, 0.87, 0.92) * pv, white_w * 0.92);
                }
                float road_wet_ctrl = smoothstep(0.22, 0.09, roughness);
                wet_porosity = max(wet_porosity, road_wet_ctrl * 0.92 * om_curb);
                water_mask = max(water_mask, road_wet_ctrl * 0.84 * om_curb * curb_pool_guard * puddle_fade);
                w_depth = max(w_depth, road_wet_ctrl * 0.26 * water_mask);
                vec3 damp_col = pow(max(road_col, vec3(1.0e-4)), vec3(1.35)) * 0.56;
                vec3 surf_road_col = mix(road_col, damp_col, wet_porosity);
                vec3 sub_col = damp_col;
                if (water_mask > 0.005) {
                    vec2 ref_shift = (-view_dir.xz / max(view_dir.y + 0.35, 0.35)) * (w_depth * 0.032) + total_ripple * (w_depth * 1.65);
                    float sub_u = road_u + dot(ref_shift, rad_dir);
                    float sub_abs_u = abs(sub_u);
                    float sub_s = road_s + dot(ref_shift, tan_dir);
                    float sub_agg = (micro_fade > 0.005) ? (euv_noise(vec2((wpx + ref_shift.x) * 24.0 + 7.3, (wpz + ref_shift.y) * 24.0 - 4.1)) - 0.5) : 0.0;
                    vec3 sub_base = (base_col * 0.94 + vec3(0.012, 0.014, 0.018))
                        * (1.0 + sub_agg * 0.24 * micro_fade)
                        * (1.0 - 0.14 * tire_wear)
                        * (1.0 - 0.22 * gutter_band);
                    float sd_on = euv_box_pulse(sub_s * 0.12472407, 0.0, 0.42, fw_s * 0.12472407);
                    float sl_w = euv_box_band(sub_abs_u, 3.30, 3.46, fw_u) * sd_on * om_curb;
                    float ss_w = euv_box_band(sub_abs_u, 9.15, 9.35, fw_u) * om_curb;
                    float sw_w = max(ss_w, sl_w);
                    if (sw_w > 0.005) {
                        sub_base = mix(sub_base, vec3(0.84, 0.87, 0.92) * (0.90 + sub_agg * 0.12 * micro_fade), sw_w * 0.92);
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
                vec3 lamp_col = (lp_h < 0.50) ? vec3(1.22, 0.84, 0.38) : vec3(1.16, 1.14, 1.10);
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
        } else if (abs(norm.y) < 0.55 && v_submat_mode < 0.5) {
            float dist_fade = 1.0 - smoothstep(130.0, 320.0, dist);
            vec2 horiz_n = norm.xz;
            float horiz_len = max(length(horiz_n), 1.0e-4);
            vec2 wall_tan = vec2(-horiz_n.y, horiz_n.x) / horiz_len;
            float u_coord = dot(v_world_pos.xz, wall_tan);
            float fw_u_w = max(max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dFdx(u_coord)) + abs(dFdy(u_coord))), 0.0005);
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
                vec3 shop_glow = (sh < 0.42) ? vec3(1.22, 0.84, 0.40) : ((sh < 0.68) ? vec3(1.04, 0.70, 0.32) : ((sh < 0.84) ? vec3(0.96, 0.98, 1.04) : vec3(0.0)));
                float shop_coh = 1.0 - smoothstep(0.08, 0.22, max(fw_su_s, fw_fy_s));
                vec3 shop_eff = mix(vec3(0.74, 0.60, 0.42), shop_glow, shop_coh);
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
                if (ch < 0.24) {
                    cell_glass_mul = 0.86;
                    cell_em = vec3(1.28, 0.88, 0.42) * (room_lvl * eff_blind);
                } else if (ch < 0.36) {
                    cell_glass_mul = 0.84;
                    cell_em = vec3(1.06, 0.70, 0.32) * (room_lvl * eff_blind);
                } else if (ch < 0.45) {
                    cell_glass_mul = 0.88;
                    cell_em = vec3(0.96, 0.98, 1.04) * (room_lvl * eff_blind * 0.82);
                } else if (ch < 0.50) {
                    cell_glass_mul = 0.84;
                    cell_em = vec3(0.50, 0.66, 0.88) * (room_lvl * eff_blind * 0.72);
                }
                vec3 mean_em = vec3(0.36, 0.28, 0.18);
                base_col = mix(wall_base, base_col * mix(0.65, cell_glass_mul, cell_detail), pane_w);
                emissive += mix(mean_em, cell_em, cell_detail) * pane_w;
                roughness = mix(arch_wall_rough, mix(0.26, 0.10, cell_detail), pane_w);
                env_boost = mix(mix(0.72, 1.05, is_glass_tower), 1.60, pane_w);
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
        float fw_u_m = max((abs(norm.y) < 0.65) ? max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dFdx(u_coord)) + abs(dFdy(u_coord))) : fw_p.x, 0.001);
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
            float fw_wu = max(fw_u_m * 0.38, 0.0005);
            float fw_wv = max(fw_v_m * 0.31, 0.0005);
            float wu = euv_box_pulse(u_coord * 0.38, 0.24, 0.76, fw_wu);
            float wv = euv_box_pulse(v_world_pos.y * 0.31, 0.24, 0.80, fw_wv);
            float win_w = wu * wv * m_fade;
            float wh = euv_hash(vec2(floor(u_coord * 0.38), floor(v_world_pos.y * 0.31)));
            float apt_coh = 1.0 - smoothstep(0.10, 0.28, max(fw_wu, fw_wv));
            vec3 apt_em = (wh < 0.38) ? vec3(1.12, 0.78, 0.38) : ((wh < 0.52) ? vec3(0.82, 0.86, 0.92) : vec3(0.0));
            vec3 apt_mean_em = vec3(0.54, 0.42, 0.27);
            base_col = mix(base_col, vec3(0.08, 0.12, 0.18), win_w);
            emissive += mix(apt_mean_em, apt_em, apt_coh) * (win_w * 0.65);
            roughness = mix(roughness, mix(0.28, 0.16, apt_coh), win_w);
            env_boost = mix(env_boost, 1.35, win_w);
        }
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (v_detail_mode > 4.5 && v_detail_mode < 5.5 && v_submat_mode < 0.5) {
        vec2 horiz_n = norm.xz;
        float horiz_len = max(length(horiz_n), 1.0e-4);
        vec2 wall_tan = vec2(-horiz_n.y, horiz_n.x) / horiz_len;
        float u_coord = (abs(norm.y) < 0.65) ? dot(v_world_pos.xz, wall_tan) : v_world_pos.x;
        float v_coord = (abs(norm.y) < 0.65) ? v_world_pos.y : v_world_pos.z;
        float fw_u_s = max((abs(norm.y) < 0.65) ? max(abs(dot(dpdx.xz, wall_tan)) + abs(dot(dpdy.xz, wall_tan)), abs(dFdx(u_coord)) + abs(dFdy(u_coord))) : fw_p.x, 0.001);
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
        float toksvig_r = sqrt(clamp(fw_n_len * 0.5, 0.0, 0.35));
        float footprint_r = clamp(fw_p_len * 0.14, 0.0, 0.26);
        roughness = max(roughness, max(toksvig_r, footprint_r));
    } else if (v_detail_mode > 5.5 && v_detail_mode < 6.5) {
        bool is_leaf = (v_submat_mode < 0.5) || (v_submat_mode > 2.5);
        if (is_leaf) {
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
        } else {
            float bark_grain = euv_noise(vec2((v_world_pos.x + v_world_pos.z) * 7.5, v_world_pos.y * 1.8));
            float bark_furrow = euv_noise(vec2((v_world_pos.x - v_world_pos.z) * 14.0, v_world_pos.y * 3.2));
            base_col = base_col * (0.80 + 0.32 * (bark_grain * 0.65 + bark_furrow * 0.35));
            metallic = 0.0;
            roughness = 0.90;
            env_boost = 0.30;
            contact_ao = mix(0.72, 1.0, smoothstep(0.0, 2.2, v_world_pos.y));
        }
    } else if (v_detail_mode > 6.5 && v_detail_mode < 7.5) {
        float w_time = u_sky_horizon_tod.w;
        vec3 cp = v_world_pos * 0.032 + vec3(-w_time * 0.008, 0.0, w_time * 0.004);
        float p1 = euv_noise(cp.xz + vec2(cp.y * 0.8, -cp.y * 0.6));
        float p2 = euv_noise(cp.xz * 2.35 + vec2(4.2 - cp.y * 1.3, -3.1 + cp.y * 1.1));
        float p3 = euv_noise(cp.xz * 4.90 + vec2(-2.6, 5.8 + cp.y * 2.0));
        float puff = p1 * 0.54 + p2 * 0.30 + p3 * 0.16;
        float view_edge = clamp(dot(norm, view_dir), 0.0, 1.0);
        float edge_soft = smoothstep(0.08, 0.74, view_edge);
        float wrap_fade = smoothstep(388.0, 315.0, abs(v_world_pos.x)) * smoothstep(432.0, 355.0, abs(v_world_pos.z));
        float wisp_alpha = clamp(edge_soft * smoothstep(0.16, 0.74, puff * 0.58 + edge_soft * 0.62) * wrap_fade, 0.0, 0.84);
        if (wisp_alpha < 0.01) {
            discard;
        }
        float sun_lit = clamp(dot(norm, sun_dir) * 0.45 + 0.55, 0.0, 1.0);
        float top_lit = clamp(norm.y * 0.48 + 0.54 + (puff - 0.48) * 0.32, 0.0, 1.0);
        float lit_mix = clamp(top_lit * 0.68 + sun_lit * 0.32, 0.0, 1.0);
        float sun_fwd = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
        float silver = sun_fwd * sun_fwd * sun_fwd * sun_fwd * (1.0 - edge_soft * 0.55);
        float sun_luma = clamp(dot(u_sun_color_ambient.rgb, vec3(0.30, 0.55, 0.15)), 0.16, 1.45);
        vec3 under_c = mix(u_sky_zenith_aspect.rgb * 0.44 + u_sky_horizon_tod.rgb * 0.52, vec3(0.46, 0.54, 0.66) * sun_luma, 0.46);
        vec3 crown_c = vec3(1.16, 1.14, 1.10) * sun_luma + u_sun_color_ambient.rgb * (0.20 + 0.48 * silver);
        base_col = mix(under_c, crown_c, lit_mix);
        emissive = base_col * 0.62;
        metallic = 0.0;
        roughness = 0.98;
        env_boost = 0.14;
        contact_ao = mix(0.84, 1.0, lit_mix);
        out_alpha = wisp_alpha;
    } else if (v_detail_mode > 7.5 && v_detail_mode < 8.5 && norm.y > 0.75) {
        vec2 wp = v_world_pos.xz;
        float w_time = u_sky_horizon_tod.w;
        float r_mz = clamp(wp.y, -267.81, 265.18);
        float r_cx = -92.0 + 9.0 * sin(r_mz * 0.022) + 3.5 * cos(r_mz * 0.048);
        float d_ns = length(vec2(wp.x - r_cx, wp.y - r_mz));
        float r_enx = clamp(wp.x, -85.21, 162.0);
        float r_enz = -266.0 + 4.5 * sin(r_enx * 0.032);
        float fl_en = smoothstep(130.0, 160.0, r_enx) * 7.2;
        float d_en = max(length(vec2(wp.x - r_enx, wp.y - r_enz)) - fl_en, 0.0);
        float r_esx = clamp(wp.x, -92.45, 162.0);
        float r_esz = 266.0 + 4.5 * sin(r_esx * 0.032);
        float fl_es = smoothstep(130.0, 160.0, r_esx) * 7.2;
        float d_es = max(length(vec2(wp.x - r_esx, wp.y - r_esz)) - fl_es, 0.0);
        float d_est = min(d_en, d_es);
        float h_fil = clamp(0.5 + 0.5 * (d_est - d_ns) / 2.4, 0.0, 1.0);
        float d_riv_w = max(mix(d_est, d_ns, h_fil) - 2.4 * h_fil * (1.0 - h_fil), 0.0);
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
        if (v_submat_mode < 0.5 && (metallic > 0.22 || roughness < 0.36)) {
            clearcoat = 1.0;
            env_boost = 1.24;
        }
    }
    vec3 dndx = dFdx(norm);
    vec3 dndy = dFdy(norm);
    float norm_var = clamp(dot(dndx, dndx) + dot(dndy, dndy), 0.0, 0.50);
    vec3 dwnx = dFdx(water_norm);
    vec3 dwny = dFdy(water_norm);
    float wn_var = clamp(dot(dwnx, dwnx) + dot(dwny, dwny), 0.0, 0.35);
    float rough_aa = sqrt(clamp(roughness * roughness + min(norm_var * 0.50, 0.18), 0.0025, 1.0));
    vec3 hv_raw = view_dir + sun_dir;
    float hv_len = length(hv_raw);
    vec3 half_vec = (hv_len > 1.0e-4) ? (hv_raw / hv_len) : norm;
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
        float cc_a2 = clamp(0.0018 + norm_var * 0.35, 0.0018, 0.20);
        float cc_den = ndh * ndh * (cc_a2 - 1.0) + 1.0;
        float cc_ndf = min(cc_a2 / max(3.14159265 * cc_den * cc_den, 0.0001), 32.0);
        float cc_f = 0.04 + 0.96 * f_pow5;
        spec += vec3(cc_ndf * cc_f * clearcoat * 0.32);
    }
    vec3 kd = (vec3(1.0) - fresnel) * (1.0 - metallic);
    float contact_shadow = mix(0.68, 1.0, contact_ao);
    vec3 direct = (kd * base_col / 3.14159265 + spec) * u_sun_color_ambient.rgb * (ndl * 1.48 * contact_shadow);
    float sky_w = norm.y * 0.5 + 0.5;
    float side_w = 1.0 - abs(norm.y);
    vec3 upper_gi = u_sky_zenith_aspect.rgb * 0.92 + u_sky_horizon_tod.rgb * 0.38;
    vec3 lower_gi = u_sky_horizon_tod.rgb * 0.28 + vec3(0.07, 0.06, 0.08);
    vec3 city_bounce = (vec3(0.20, 0.15, 0.14) + u_sky_horizon_tod.rgb * 0.22) * side_w;
    vec3 hemi = mix(lower_gi, upper_gi, sky_w) + city_bounce * 0.45;
    vec3 refl_dir = reflect(-view_dir, norm);
    vec3 env_refl = euv_trace_city_reflection(
        v_world_pos,
        refl_dir,
        sun_dir,
        u_sky_horizon_tod.rgb,
        u_sky_zenith_aspect.rgb,
        u_sun_color_ambient.rgb,
        rough_aa
    );
    float om_ndv = 1.0 - ndv;
    float om_ndv2 = om_ndv * om_ndv;
    float ndv_pow5 = om_ndv2 * om_ndv2 * om_ndv;
    vec3 f_env = f0 + (max(vec3(1.0 - rough_aa), f0) - f0) * ndv_pow5;
    vec3 cc_env = (clearcoat > 0.01) ? (env_refl * ((0.04 + 0.96 * ndv_pow5) * clearcoat * 0.94)) : vec3(0.0);
    vec3 ambient = (base_col * (1.0 - metallic * 0.65) * hemi * contact_ao + (env_refl * f_env * env_boost + cc_env) * (0.65 + 0.35 * contact_ao)) * (0.46 + u_sun_color_ambient.w);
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
    float v_sun = clamp(dot(-view_dir, sun_dir), 0.0, 1.0);
    float vs2 = v_sun * v_sun;
    float vs8 = (vs2 * vs2) * (vs2 * vs2);
    vec3 haze_col = u_sky_horizon_tod.rgb + u_sun_color_ambient.rgb * (vs8 * 0.36);
    float height_fog = exp(-max(v_world_pos.y, 0.0) * 0.022);
    float fog_t = 1.0 - exp(-dist * u_sun_dir_fog.w * (0.72 + 0.45 * height_fog));
    hdr = mix(hdr, haze_col, clamp(fog_t, 0.0, 0.88));
    out_color = vec4(euv_aces(hdr * u_camera_pos.w), out_alpha);
}
"#;

pub const GLSL_ES3_SCENE_3D_MESH_VERT: &str = r#"#version 300 es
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
            bool is_leaf = (a_submat.w < 0.5) || (a_submat.w > 2.5);
            float bend_w = clamp((a_pos.y - 0.50) / 5.8, 0.0, 1.35);
            float sway_amp = bend_w * (0.20 + 0.58 * bend_w);
            float gust_ph = wp.x * 0.065 + wp.z * 0.048 - w_time * 1.25;
            float gust_x = sin(gust_ph) * 0.18 + sin(gust_ph * 2.17 + 1.3) * 0.05;
            float gust_z = cos(gust_ph * 0.87 + 0.7) * 0.13 + sin(gust_ph * 2.41) * 0.04;
            wp.x += gust_x * sway_amp;
            wp.z += gust_z * sway_amp;
            wp.y += abs(gust_x) * (-0.025) * sway_amp;
            if (is_leaf) {
                float flutter_w = clamp(length(a_pos.xz) * 0.42, 0.0, 1.0) * clamp(a_pos.y * 0.30, 0.0, 1.0);
                float leaf_fl = sin(w_time * 4.6 + wp.x * 2.7 + wp.y * 2.1 + wp.z * 2.5) * 0.042 * flutter_w;
                wp.x += leaf_fl;
                wp.z += leaf_fl * 0.72;
                wp.y += cos(w_time * 3.9 + wp.x * 2.1 + wp.z * 2.5) * 0.020 * flutter_w;
            }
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
        vec3 wn_raw = cof * a_norm.xyz;
        float wn_len = length(wn_raw);
        wn = (wn_len > 1.0e-5) ? (wn_raw / wn_len) : vec3(0.0, 1.0, 0.0);
    }
    gl_Position = u_view_proj * wp;
    v_world_pos = wp.xyz;
    v_world_norm = wn;
    if (a_submat.w > 0.5) {
        float sub_met = (a_pos.w >= 0.0) ? clamp(a_pos.w, 0.0, 1.0) : a_albedo_met.w;
        float sub_rough = (a_norm.w >= 0.0) ? clamp(a_norm.w, 0.05, 1.0) : a_emissive_rough.w;
        v_base_met = vec4(clamp(a_submat.rgb, 0.0, 1.0), sub_met);
        v_emissive_rough = vec4(0.0, 0.0, 0.0, sub_rough);
    } else {
        v_base_met = vec4(a_albedo_met.rgb * a_submat.rgb, a_albedo_met.w);
        v_emissive_rough = a_emissive_rough;
    }
    v_submat_mode = a_submat.w;
    v_detail_mode = detail_mode;
}
"#;

pub const GLSL_ES3_SCENE_FULLSCREEN_VERT: &str = "#version 300 es\n\
precision highp float;\n\
precision highp int;\n\
out highp vec2 v_uv;\n\
void main() {\n\
    vec2 p = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);\n\
    gl_Position = vec4(p, 1.0, 1.0);\n\
    v_uv = vec2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);\n\
}\n";

/// Environment variable overriding the persistent JSON preferences file path on desktop and CLI targets.
pub const ENV_EUV_PREFS_PATH: &str = "EUV_PREFS_PATH";

/// Environment variable overriding detected OS light/dark theme mode (`dark` / `light`).
pub const ENV_EUV_SYSTEM_THEME: &str = "EUV_SYSTEM_THEME";

/// Error prefix when a requested OS window handle does not exist.
pub(crate) const ERR_WINDOW_NOT_FOUND: &str = "window handle not found";

/// Error prefix when the native OS API fails to initialize a display or window.
pub(crate) const ERR_NATIVE_INIT_FAILED: &str = "native platform initialization failed";

/// Error prefix when a requested graphics surface operation is unsupported.
pub(crate) const ERR_SURFACE_UNAVAILABLE: &str = "native rendering surface unavailable";

/// Subdirectory name under OS application-config roots for persistent preferences.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_APP_DIR_NAME: &str = "euv";

/// Canonical JSON preferences filename stored under the OS application-config directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_FILE_NAME: &str = "prefs.json";

/// Error message when persistent storage cannot resolve a writable preferences path.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFS_PATH_UNAVAILABLE: &str = "persistent preferences path unavailable";
/// Error message when persistent preferences cannot acquire their process-wide lock.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const ERR_PREFS_LOCK_CONTENDED: &str = "persistent preferences lock contended";

/// macOS Library directory component for application support paths.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_MACOS_LIBRARY_DIR: &str = "Library";

/// macOS Application Support directory component for persistent preferences.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_MACOS_APP_SUPPORT_DIR: &str = "Application Support";

/// Unix XDG fallback configuration directory component under `HOME`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_UNIX_CONFIG_DIR: &str = ".config";

/// Environment variable storing the Unix user home directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_HOME: &str = "HOME";

/// Environment variable storing the Windows user profile directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_USERPROFILE: &str = "USERPROFILE";

/// Environment variable storing the XDG user config root directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";

/// Environment variable storing the Windows roaming AppData directory.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_APPDATA: &str = "APPDATA";

/// Environment variable storing GTK theme hint (`Adwaita:dark`, `Yaru-dark`, etc.).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_GTK_THEME: &str = "GTK_THEME";

/// Environment variable storing Libadwaita debug color scheme hint.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_ADW_DEBUG_COLOR_SCHEME: &str = "ADW_DEBUG_COLOR_SCHEME";

/// Environment variable storing Qt style override hint.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_QT_STYLE_OVERRIDE: &str = "QT_STYLE_OVERRIDE";

/// Environment variable storing KDE color scheme hint.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_KDE_COLOR_SCHEME: &str = "KDE_COLOR_SCHEME";

/// Environment variable storing terminal foreground/background ANSI color indices.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const PREFS_ENV_COLORFGBG: &str = "COLORFGBG";

/// GTK 4 configuration subdirectory name under XDG config root.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GTK4_CONFIG_DIR: &str = "gtk-4.0";

/// GTK 3 configuration subdirectory name under XDG config root.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GTK3_CONFIG_DIR: &str = "gtk-3.0";

/// GTK configuration INI filename.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const GTK_SETTINGS_INI_FILE: &str = "settings.ini";

/// Lowercase token denoting dark appearance.
pub(crate) const THEME_TOKEN_DARK: &str = "dark";

/// Lowercase token denoting light appearance.
pub(crate) const THEME_TOKEN_LIGHT: &str = "light";

/// Lowercase boolean true token for theme configuration parsers.
pub(crate) const THEME_TOKEN_TRUE: &str = "true";

/// Lowercase boolean false token for theme configuration parsers.
pub(crate) const THEME_TOKEN_FALSE: &str = "false";

/// GTK theme suffix indicating dark variant (`:dark`).
pub(crate) const GTK_THEME_COLON_DARK: &str = ":dark";

/// GTK theme suffix indicating dark variant (`-dark`).
pub(crate) const GTK_THEME_DASH_DARK: &str = "-dark";

/// GTK theme suffix indicating light variant (`:light`).
pub(crate) const GTK_THEME_COLON_LIGHT: &str = ":light";

/// GTK theme suffix indicating light variant (`-light`).
pub(crate) const GTK_THEME_DASH_LIGHT: &str = "-light";

/// GTK `settings.ini` key controlling dark theme preference.
pub(crate) const GTK_PREFER_DARK_KEY: &str = "gtk-application-prefer-dark-theme";

/// Error detail reported when a platform GPU or swapchain lock remains contended on a single-threaded runtime.
#[cfg(any(
    target_os = "macos",
    target_os = "ios",
    target_os = "windows",
    target_os = "linux"
))]
pub(crate) const ERR_SURFACE_LOCK_CONTENDED: &str = "platform surface lock contended";

/// Fallback namespace identifier used by `PlatformStorageHandle::persistent` when the caller passes an empty string.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const STORAGE_DEFAULT_NAMESPACE: &str = "default";
