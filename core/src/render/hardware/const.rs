/// Portable WGSL 64-byte `GpuPrimitiveInstance` instanced uber-shader covering all 8 `PrimKind` variants for WebGPU and Vulkan pipelines.
pub const WGSL_UI_SHADER: &str = r#"
struct LayerUniforms {
    viewport: vec2<f32>,
    scroll_offset: vec2<f32>,
};
struct GpuPrimitiveInstance {
    rect: vec4<f32>,
    clip_rect: vec4<f32>,
    color_rgba: u32,
    aux_color_rgba: u32,
    uv_rect: vec2<u32>,
    radii_border: vec2<u32>,
    kind_flags: u32,
    extra_param: u32,
};
struct VertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) half_size: vec2<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) clip_rect: vec4<f32>,
    @location(4) color: vec4<f32>,
    @location(5) aux_color: vec4<f32>,
    @location(6) radii: vec4<f32>,
    @location(7) params: vec2<f32>,
    @location(8) @interpolate(flat) kind_flags: u32,
    @location(9) @interpolate(flat) uv_raw: vec4<f32>,
};
@group(0) @binding(0) var<uniform> u_layer: LayerUniforms;
@group(0) @binding(1) var<storage, read> instances: array<GpuPrimitiveInstance>;
@group(0) @binding(2) var u_sampler: sampler;
@group(0) @binding(3) var glyph_atlas_r8: texture_2d<f32>;
@group(0) @binding(4) var glyph_atlas_rgba8: texture_2d<f32>;
@group(0) @binding(5) var image_tex: texture_2d<f32>;
@group(0) @binding(6) var external_tex: texture_2d<f32>;
fn unpack_rgba8(c: u32) -> vec4<f32> {
    return vec4<f32>(
        f32(c & 0xFFu),
        f32((c >> 8u) & 0xFFu),
        f32((c >> 16u) & 0xFFu),
        f32((c >> 24u) & 0xFFu)
    ) * (1.0 / 255.0);
}
fn unpack_u16x4(packed: vec2<u32>) -> vec4<f32> {
    return vec4<f32>(
        f32(packed.x & 0xFFFFu),
        f32((packed.x >> 16u) & 0xFFFFu),
        f32(packed.y & 0xFFFFu),
        f32((packed.y >> 16u) & 0xFFFFu)
    );
}
@vertex
fn vs_main(@builtin(vertex_index) vid: u32, @builtin(instance_index) iid: u32) -> VertexOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(0.0, 1.0),
        vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0)
    );
    let inst = instances[iid];
    let corner = corners[vid % 6u];
    let vp = max(u_layer.viewport, vec2<f32>(1.0, 1.0));
    let kind = inst.kind_flags & 0xFu;
    let sub_kind = (inst.kind_flags >> 4u) & 0x3u;
    let params = unpack2x16float(inst.extra_param);
    let raw_origin = inst.rect.xy - u_layer.scroll_offset;
    let snap_bounds = (kind == 7u || kind == 8u) || (kind == 0u && (params.x > 0.0 || inst.rect.z <= 2.5 || inst.rect.w <= 2.5));
    let snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);
    let snap_p0 = floor(raw_origin + vec2<f32>(0.5, 0.5));
    let snap_p1 = max(floor(raw_origin + inst.rect.zw + vec2<f32>(0.5, 0.5)), snap_p0 + vec2<f32>(1.0, 1.0));
    let quad_origin = select(raw_origin, snap_p0, snap_bounds || snap_origin);
    let quad_size = select(inst.rect.zw, snap_p1 - snap_p0, snap_bounds);
    let px = quad_origin + corner * quad_size;
    let ndc = vec2<f32>((px.x / vp.x) * 2.0 - 1.0, 1.0 - (px.y / vp.y) * 2.0);
    let uv_raw = unpack_u16x4(inst.uv_rect) * (1.0 / 65535.0);
    var out: VertexOut;
    out.pos = vec4<f32>(ndc, 0.0, 1.0);
    out.local_pos = (corner - vec2<f32>(0.5, 0.5)) * quad_size;
    out.half_size = quad_size * 0.5;
    out.uv = mix(uv_raw.xy, uv_raw.zw, corner);
    out.clip_rect = inst.clip_rect;
    out.color = unpack_rgba8(inst.color_rgba);
    out.aux_color = unpack_rgba8(inst.aux_color_rgba);
    out.radii = unpack_u16x4(inst.radii_border) * (1.0 / 16.0);
    out.params = params;
    out.kind_flags = inst.kind_flags;
    out.uv_raw = uv_raw;
    return out;
}
fn sdf_box(p: vec2<f32>, half_sz: vec2<f32>, r: f32) -> f32 {
    let cr = min(r, min(half_sz.x, half_sz.y));
    let q = abs(p) - half_sz + vec2<f32>(cr, cr);
    return length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - cr;
}
fn sdf_segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let denom = max(dot(ba, ba), 1e-6);
    let h = clamp(dot(pa, ba) / denom, 0.0, 1.0);
    return length(pa - ba * h);
}
fn sdf_triangle(p: vec2<f32>, p0: vec2<f32>, p1: vec2<f32>, p2: vec2<f32>) -> f32 {
    let e0 = p1 - p0;
    let e1 = p2 - p1;
    let e2 = p0 - p2;
    let v0 = p - p0;
    let v1 = p - p1;
    let v2 = p - p2;
    let pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-6), 0.0, 1.0);
    let pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-6), 0.0, 1.0);
    let pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-6), 0.0, 1.0);
    let s = sign(e0.x * e2.y - e0.y * e2.x);
    let d0 = vec2<f32>(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    let d1 = vec2<f32>(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    let d2 = vec2<f32>(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    let d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}
fn unit_cov(dist: f32, aa: f32) -> f32 {
    return clamp(0.5 - dist / max(aa, 1.0), 0.0, 1.0);
}
fn decode_clip_radius(q: u32) -> f32 {
    if (q <= 31u) {
        return f32(q) * 0.5;
    }
    if (q <= 47u) {
        return 16.0 + f32(q - 32u) * 4.0;
    }
    return 80.0 + f32(q - 48u) * 28.0;
}
fn ign_dither(pos_xy: vec2<f32>) -> f32 {
    return fract(52.982918 * fract(dot(pos_xy, vec2<f32>(0.06711056, 0.00583715)))) - 0.5;
}
fn gaussian_falloff(dist: f32, sigma: f32) -> f32 {
    let s = max(sigma, 0.5);
    let x = dist / (s * 1.4142135);
    let ax = abs(x);
    let t = 1.0 / (1.0 + 0.3275911 * ax);
    let poly = t * (0.2548296 + t * (-0.28449672 + t * (1.4214137 + t * (-1.453152 + t * 1.0614054))));
    let erfc_abs = poly * exp(-ax * ax);
    return clamp(select(1.0 - 0.5 * erfc_abs, 0.5 * erfc_abs, x >= 0.0), 0.0, 1.0);
}
@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let aa = max(max(fwidth(in.local_pos.x), fwidth(in.local_pos.y)), 1.0);
    if (in.pos.x < in.clip_rect.x || in.pos.y < in.clip_rect.y || in.pos.x > in.clip_rect.z || in.pos.y > in.clip_rect.w) {
        discard;
    }
    let clip_corners = (in.kind_flags >> 6u) & 0xFu;
    var clip_cov = 1.0;
    if (clip_corners != 0u) {
        let clip_r_px = decode_clip_radius((in.kind_flags >> 10u) & 0x3Fu);
        let clip_center = (in.clip_rect.xy + in.clip_rect.zw) * 0.5;
        let clip_half = max((in.clip_rect.zw - in.clip_rect.xy) * 0.5, vec2<f32>(0.5, 0.5));
        let clip_p = in.pos.xy - clip_center;
        let cr_tl = select(0.0, clip_r_px, (clip_corners & 1u) != 0u);
        let cr_tr = select(0.0, clip_r_px, (clip_corners & 2u) != 0u);
        let cr_br = select(0.0, clip_r_px, (clip_corners & 4u) != 0u);
        let cr_bl = select(0.0, clip_r_px, (clip_corners & 8u) != 0u);
        let cr_top = select(cr_tr, cr_tl, clip_p.x < 0.0);
        let cr_bot = select(cr_br, cr_bl, clip_p.x < 0.0);
        let cr_active = select(cr_bot, cr_top, clip_p.y < 0.0);
        clip_cov = unit_cov(sdf_box(clip_p, clip_half, cr_active), aa);
        if (clip_cov <= 0.0001) {
            discard;
        }
    }
    let kind = in.kind_flags & 0xFu;
    let sub_kind = (in.kind_flags >> 4u) & 0x3u;
    let r_top = select(in.radii.y, in.radii.x, in.local_pos.x < 0.0);
    let r_bot = select(in.radii.z, in.radii.w, in.local_pos.x < 0.0);
    let r_quad = select(r_bot, r_top, in.local_pos.y < 0.0);
    let r = min(r_quad, min(in.half_size.x, in.half_size.y));
    let cov_box = unit_cov(sdf_box(in.local_pos, in.half_size, r), aa);
    if (kind == 1u) {
        let dir = vec2<f32>(sin(in.params.y), cos(in.params.y));
        let norm_p = in.local_pos / max(in.half_size, vec2<f32>(1.0, 1.0));
        let t = clamp(dot(norm_p, dir) * 0.5 + 0.5, 0.0, 1.0);
        let lin0 = in.color.rgb * in.color.rgb;
        let lin1 = in.aux_color.rgb * in.aux_color.rgb;
        let grad_dither = ign_dither(in.pos.xy) * (1.0 / 255.0);
        let grad_rgb = clamp(sqrt(clamp(mix(lin0, lin1, t), vec3<f32>(0.0), vec3<f32>(1.0))) + vec3<f32>(grad_dither), vec3<f32>(0.0), vec3<f32>(1.0));
        let grad_a = mix(in.color.a, in.aux_color.a, t) * cov_box * clip_cov;
        return vec4<f32>(grad_rgb, grad_a);
    }
    if (kind == 2u) {
        let caster_half = max(in.half_size - vec2<f32>(in.params.y, in.params.y), vec2<f32>(0.5, 0.5));
        let sdist = sdf_box(in.local_pos, caster_half, r_quad);
        let sa = in.color.a * gaussian_falloff(sdist, in.params.x);
        let d = ign_dither(in.pos.xy) * (1.0 / 255.0);
        return vec4<f32>(clamp(in.color.rgb + vec3<f32>(d, d, d), vec3<f32>(0.0), vec3<f32>(1.0)), clamp(sa + d * 0.5, 0.0, 1.0) * clip_cov);
    }
    if (kind == 3u) {
        let gd = vec2<i32>(textureDimensions(glyph_atlas_r8));
        let gc = clamp(vec2<i32>(floor(in.uv * vec2<f32>(gd))), vec2<i32>(0, 0), max(gd - vec2<i32>(1, 1), vec2<i32>(0, 0)));
        let glyph_cov = textureLoad(glyph_atlas_r8, gc, 0).r;
        return vec4<f32>(in.color.rgb, clamp(in.color.a * glyph_cov, 0.0, 1.0) * clip_cov);
    }
    if (kind == 4u) {
        let ed = vec2<i32>(textureDimensions(glyph_atlas_rgba8));
        let ec = clamp(vec2<i32>(floor(in.uv * vec2<f32>(ed))), vec2<i32>(0, 0), max(ed - vec2<i32>(1, 1), vec2<i32>(0, 0)));
        let emoji = textureLoad(glyph_atlas_rgba8, ec, 0);
        return vec4<f32>(emoji.rgb, emoji.a * in.color.a * clip_cov);
    }
    if (kind == 5u) {
        if (sub_kind == 1u) {
            let id = vec2<i32>(textureDimensions(image_tex));
            let ic = clamp(vec2<i32>(floor(in.uv * vec2<f32>(id))), vec2<i32>(0, 0), max(id - vec2<i32>(1, 1), vec2<i32>(0, 0)));
            let texel = textureLoad(image_tex, ic, 0);
            return vec4<f32>(texel.rgb * in.color.rgb, texel.a * in.color.a * clip_cov);
        }
        let texel = textureSample(image_tex, u_sampler, in.uv);
        return vec4<f32>(texel.rgb * in.color.rgb, texel.a * in.color.a * cov_box * clip_cov);
    }
    if (kind == 6u) {
        var shape_cov = 0.0;
        if (sub_kind == 0u) {
            let rad = select(min(in.half_size.x, in.half_size.y), in.params.x, in.params.x > 0.0);
            shape_cov = unit_cov(length(in.local_pos) - rad, aa);
        } else if (sub_kind == 1u) {
            let a = (in.uv_raw.xy - vec2<f32>(0.5, 0.5)) * (in.half_size * 2.0);
            let b = (in.uv_raw.zw - vec2<f32>(0.5, 0.5)) * (in.half_size * 2.0);
            let line_alpha = select(1.0, clamp(in.params.x, 0.0, 1.0), in.params.x > 0.0 && in.params.x < 1.0);
            shape_cov = unit_cov(sdf_segment(in.local_pos, a, b) - max(in.params.x * 0.5, 0.5), aa) * line_alpha;
        } else {
            let p0_norm = (in.radii.xy * 16.0) / 65535.0;
            let p0 = (p0_norm - vec2<f32>(0.5, 0.5)) * (in.half_size * 2.0);
            let p1 = (in.uv_raw.xy - vec2<f32>(0.5, 0.5)) * (in.half_size * 2.0);
            let p2 = (in.uv_raw.zw - vec2<f32>(0.5, 0.5)) * (in.half_size * 2.0);
            shape_cov = unit_cov(sdf_triangle(in.local_pos, p0, p1, p2), aa);
        }
        return vec4<f32>(in.color.rgb, in.color.a * shape_cov * clip_cov);
    }
    if (kind == 7u || kind == 8u) {
        let ext_dims = max(vec2<f32>(textureDimensions(external_tex)), vec2<f32>(1.0, 1.0));
        let inv_dims = vec2<f32>(1.0, 1.0) / ext_dims;
        let half_px = vec2<f32>(0.5, 0.5) * inv_dims;
        let max_uv = vec2<f32>(1.0, 1.0) - half_px;
        let raw_uv = select(in.uv, in.pos.xy / max(u_layer.viewport, vec2<f32>(1.0, 1.0)), kind == 8u);
        let safe_uv = clamp(raw_uv, half_px, max_uv);
        var ext_texel = textureSampleLevel(external_tex, u_sampler, safe_uv, 0.0);
        if (kind == 7u && ext_dims.x >= 64.0 && ext_dims.y >= 64.0) {
            let luma_w = vec3<f32>(0.299, 0.587, 0.114);
            let l_m = dot(ext_texel.rgb, luma_w);
            let l_nw = dot(textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + vec2<f32>(-0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            let l_ne = dot(textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + vec2<f32>(0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            let l_sw = dot(textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + vec2<f32>(-0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            let l_se = dot(textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + vec2<f32>(0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            let l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
            let l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
            let l_range = l_max - l_min;
            if (l_range >= max(0.0312, l_max * 0.125)) {
                let dir_raw = vec2<f32>(-((l_nw + l_ne) - (l_sw + l_se)), (l_nw + l_sw) - (l_ne + l_se));
                let dir_reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125, 0.0078125);
                let rcp_dir_min = 1.0 / (min(abs(dir_raw.x), abs(dir_raw.y)) + dir_reduce);
                let dir = clamp(dir_raw * rcp_dir_min, vec2<f32>(-8.0, -8.0), vec2<f32>(8.0, 8.0)) * inv_dims;
                let rgb_a = 0.5 * (
                    textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + dir * (1.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                    + textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + dir * (2.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                );
                let rgb_b = rgb_a * 0.5 + 0.25 * (
                    textureSampleLevel(external_tex, u_sampler, clamp(safe_uv - dir * 0.5, half_px, max_uv), 0.0).rgb
                    + textureSampleLevel(external_tex, u_sampler, clamp(safe_uv + dir * 0.5, half_px, max_uv), 0.0).rgb
                );
                let l_b = dot(rgb_b, luma_w);
                let aa_rgb = select(rgb_b, rgb_a, l_b < l_min || l_b > l_max);
                ext_texel = vec4<f32>(aa_rgb, ext_texel.a);
            }
        }
        let ext_cov = select(1.0, cov_box, r > 0.001);
        return vec4<f32>(ext_texel.rgb * in.color.rgb, ext_texel.a * in.color.a * ext_cov * clip_cov);
    }
    let outer_cov = cov_box;
    let bw_raw = in.params.x;
    let bw = select(0.0, select(1.0, max(floor(bw_raw + 0.5), 1.0), bw_raw >= 0.75), bw_raw > 0.0);
    let bw_alpha = select(1.0, clamp(bw_raw, 0.0, 1.0), bw_raw > 0.0 && bw_raw < 0.75);
    let inner_half = max(in.half_size - vec2<f32>(bw, bw), vec2<f32>(0.0, 0.0));
    let inner_r = max(r - bw, 0.0);
    let inner_valid = inner_half.x > 0.0 && inner_half.y > 0.0;
    let inner_cov = select(outer_cov, select(0.0, unit_cov(sdf_box(in.local_pos, inner_half, inner_r), aa), inner_valid), bw > 0.0);
    let border_cov = clamp(outer_cov - inner_cov, 0.0, 1.0) * bw_alpha;
    let fill_cov = clamp(outer_cov - border_cov, 0.0, 1.0);
    let fill_a = in.color.a * fill_cov;
    let border_a = in.aux_color.a * border_cov;
    let total_a = clamp(fill_a + border_a, 0.0, 1.0);
    let safe_a = max(total_a, 0.0001);
    let lin_rgb = (in.color.rgb * in.color.rgb * fill_a + in.aux_color.rgb * in.aux_color.rgb * border_a) / safe_a;
    let rgb = sqrt(clamp(lin_rgb, vec3<f32>(0.0), vec3<f32>(1.0)));
    return vec4<f32>(rgb, total_a * clip_cov);
}
"#;

/// WGSL Dual-Kawase / separable Gaussian `BackdropBlur` downsample & upsample pass shader for WebGPU and Vulkan.
pub const WGSL_BACKDROP_BLUR_SHADER: &str = r#"
struct BlurUniforms {
    texel_size: vec2<f32>,
    blur_offset: f32,
    pass_mode: u32,
    clip_uv: vec4<f32>,
};
struct BlurVertexOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};
@group(0) @binding(0) var<uniform> u_blur: BlurUniforms;
@group(0) @binding(1) var u_blur_sampler: sampler;
@group(0) @binding(2) var u_blur_src: texture_2d<f32>;
fn blur_clip_bounds() -> vec4<f32> {
    let half_px = u_blur.texel_size * 0.5;
    let has_clip = u_blur.clip_uv.z > u_blur.clip_uv.x && u_blur.clip_uv.w > u_blur.clip_uv.y;
    let lo = select(half_px, clamp(u_blur.clip_uv.xy + half_px, vec2<f32>(0.0), vec2<f32>(1.0)), has_clip);
    let hi = select(vec2<f32>(1.0) - half_px, clamp(u_blur.clip_uv.zw - half_px, lo, vec2<f32>(1.0)), has_clip);
    return vec4<f32>(lo, hi);
}
@vertex
fn vs_blur(@builtin(vertex_index) vid: u32) -> BlurVertexOut {
    var verts = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0)
    );
    let p = verts[vid % 3u];
    var out: BlurVertexOut;
    out.pos = vec4<f32>(p, 0.0, 1.0);
    out.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return out;
}
@fragment
fn fs_blur_downsample(in: BlurVertexOut) -> @location(0) vec4<f32> {
    let cb = blur_clip_bounds();
    let lo = cb.xy;
    let hi = cb.zw;
    let half_px = u_blur.texel_size * max(u_blur.blur_offset, 0.5);
    var sum = textureSample(u_blur_src, u_blur_sampler, clamp(in.uv, lo, hi)) * 4.0;
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv - half_px, lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + half_px, lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(half_px.x, -half_px.y), lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv - vec2<f32>(half_px.x, -half_px.y), lo, hi));
    return sum * 0.125;
}
@fragment
fn fs_blur_upsample(in: BlurVertexOut) -> @location(0) vec4<f32> {
    if (u_blur.pass_mode == 2u) {
        return textureSample(u_blur_src, u_blur_sampler, in.uv);
    }
    let cb = blur_clip_bounds();
    let lo = cb.xy;
    let hi = cb.zw;
    let hp = u_blur.texel_size * max(u_blur.blur_offset, 0.5);
    var sum = textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(-hp.x * 2.0, 0.0), lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(-hp.x, hp.y), lo, hi)) * 2.0;
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(0.0, hp.y * 2.0), lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(hp.x, hp.y), lo, hi)) * 2.0;
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(hp.x * 2.0, 0.0), lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(hp.x, -hp.y), lo, hi)) * 2.0;
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(0.0, -hp.y * 2.0), lo, hi));
    sum += textureSample(u_blur_src, u_blur_sampler, clamp(in.uv + vec2<f32>(-hp.x, -hp.y), lo, hi)) * 2.0;
    return sum * (1.0 / 12.0);
}
"#;

/// Apple Metal Shading Language (MSL) 64-byte `GpuPrimitiveInstance` instanced uber-shader covering all 8 `PrimKind` variants for macOS, iOS, and iPadOS.
#[cfg(target_arch = "wasm32")]
pub const MSL_UI_SHADER: &str = "";

/// Apple Metal Shading Language (MSL) 64-byte `GpuPrimitiveInstance` instanced uber-shader covering all 8 `PrimKind` variants for macOS, iOS, and iPadOS.
#[cfg(not(target_arch = "wasm32"))]
pub const MSL_UI_SHADER: &str = r#"
#include <metal_stdlib>
using namespace metal;
struct LayerUniforms {
    float2 viewport_size;
    float2 scroll_offset;
};
struct GpuPrimitiveInstance {
    float4 rect;
    float4 clip_rect;
    uint color_rgba;
    uint aux_color_rgba;
    ushort4 uv_rect;
    ushort4 radii_border;
    uint kind_flags;
    uint extra_param;
};
struct QuadIn {
    float4 position [[position]];
    float2 local_pos;
    float2 half_size;
    float2 uv;
    float4 clip_rect;
    float4 color;
    float4 aux_color;
    float4 radii;
    float2 params;
    uint kind_flags [[flat]];
    float4 uv_raw [[flat]];
};
static inline float4 euv_unpack_rgba8(uint c) {
    return float4(
        float(c & 0xFFu),
        float((c >> 8u) & 0xFFu),
        float((c >> 16u) & 0xFFu),
        float((c >> 24u) & 0xFFu)
    ) * (1.0f / 255.0f);
}
vertex QuadIn euv_ui_vertex(
    uint vid [[vertex_id]],
    uint iid [[instance_id]],
    const device GpuPrimitiveInstance* instances [[buffer(0)]],
    constant LayerUniforms& layer [[buffer(1)]]
) {
    float2 corners[6] = {
        float2(0.0f, 0.0f), float2(1.0f, 0.0f), float2(0.0f, 1.0f),
        float2(1.0f, 0.0f), float2(1.0f, 1.0f), float2(0.0f, 1.0f)
    };
    GpuPrimitiveInstance inst = instances[iid];
    float2 corner = corners[vid % 6u];
    float2 vp = max(layer.viewport_size, float2(1.0f, 1.0f));
    uint kind = inst.kind_flags & 0xFu;
    uint sub_kind = (inst.kind_flags >> 4u) & 0x3u;
    float2 params = float2(as_type<half2>(inst.extra_param));
    float2 raw_origin = inst.rect.xy - layer.scroll_offset;
    bool snap_bounds = (kind == 7u || kind == 8u) || (kind == 0u && (params.x > 0.0f || inst.rect.z <= 2.5f || inst.rect.w <= 2.5f));
    bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);
    float2 snap_p0 = floor(raw_origin + 0.5f);
    float2 snap_p1 = max(floor(raw_origin + inst.rect.zw + 0.5f), snap_p0 + 1.0f);
    float2 quad_origin = (snap_bounds || snap_origin) ? snap_p0 : raw_origin;
    float2 quad_size = snap_bounds ? (snap_p1 - snap_p0) : inst.rect.zw;
    float2 px = quad_origin + corner * quad_size;
    float2 ndc = float2((px.x / vp.x) * 2.0f - 1.0f, 1.0f - (px.y / vp.y) * 2.0f);
    float4 uv_raw = float4(inst.uv_rect) * (1.0f / 65535.0f);
    QuadIn out;
    out.position = float4(ndc, 0.0f, 1.0f);
    out.local_pos = (corner - 0.5f) * quad_size;
    out.half_size = quad_size * 0.5f;
    out.uv = mix(uv_raw.xy, uv_raw.zw, corner);
    out.clip_rect = inst.clip_rect;
    out.color = euv_unpack_rgba8(inst.color_rgba);
    out.aux_color = euv_unpack_rgba8(inst.aux_color_rgba);
    out.radii = float4(inst.radii_border) * (1.0f / 16.0f);
    out.params = params;
    out.kind_flags = inst.kind_flags;
    out.uv_raw = uv_raw;
    return out;
}
static inline float euv_sdf_box(float2 p, float2 half_sz, float r) {
    float cr = min(r, min(half_sz.x, half_sz.y));
    float2 q = abs(p) - half_sz + float2(cr);
    return length(max(q, 0.0f)) + min(max(q.x, q.y), 0.0f) - cr;
}
static inline float euv_sdf_segment(float2 p, float2 a, float2 b) {
    float2 pa = p - a;
    float2 ba = b - a;
    float denom = max(dot(ba, ba), 1e-6f);
    float h = clamp(dot(pa, ba) / denom, 0.0f, 1.0f);
    return length(pa - ba * h);
}
static inline float euv_sdf_triangle(float2 p, float2 p0, float2 p1, float2 p2) {
    float2 e0 = p1 - p0;
    float2 e1 = p2 - p1;
    float2 e2 = p0 - p2;
    float2 v0 = p - p0;
    float2 v1 = p - p1;
    float2 v2 = p - p2;
    float2 pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-6f), 0.0f, 1.0f);
    float2 pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-6f), 0.0f, 1.0f);
    float2 pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-6f), 0.0f, 1.0f);
    float s = sign(e0.x * e2.y - e0.y * e2.x);
    float2 d0 = float2(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    float2 d1 = float2(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    float2 d2 = float2(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    float2 d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}
static inline float euv_unit_cov(float dist, float aa) {
    return clamp(0.5f - dist / max(aa, 1.0f), 0.0f, 1.0f);
}
static inline float euv_decode_clip_radius(uint q) {
    if (q <= 31u) {
        return float(q) * 0.5f;
    }
    if (q <= 47u) {
        return 16.0f + float(q - 32u) * 4.0f;
    }
    return 80.0f + float(q - 48u) * 28.0f;
}
static inline float euv_ign_dither(float2 pos_xy) {
    return fract(52.982918f * fract(dot(pos_xy, float2(0.06711056f, 0.00583715f)))) - 0.5f;
}
static inline float euv_gaussian_falloff(float dist, float sigma) {
    float s = max(sigma, 0.5f);
    float x = dist / (s * 1.4142135f);
    float ax = fabs(x);
    float t = 1.0f / (1.0f + 0.3275911f * ax);
    float poly = t * (0.2548296f + t * (-0.28449672f + t * (1.4214137f + t * (-1.453152f + t * 1.0614054f))));
    float erfc_abs = poly * exp(-ax * ax);
    return clamp((x >= 0.0f) ? (0.5f * erfc_abs) : (1.0f - 0.5f * erfc_abs), 0.0f, 1.0f);
}
fragment float4 euv_ui_fragment(
    QuadIn in [[stage_in]],
    texture2d<float> glyph_atlas_r8 [[texture(0)]],
    texture2d<float> glyph_atlas_rgba8 [[texture(1)]],
    texture2d<float> image_tex [[texture(2)]],
    texture2d<float> external_tex [[texture(3)]]
) {
    float aa = max(max(fwidth(in.local_pos.x), fwidth(in.local_pos.y)), 1.0f);
    if (in.position.x < in.clip_rect.x || in.position.y < in.clip_rect.y ||
        in.position.x > in.clip_rect.z || in.position.y > in.clip_rect.w) {
        discard_fragment();
    }
    uint clip_corners = (in.kind_flags >> 6u) & 0xFu;
    float clip_cov = 1.0f;
    if (clip_corners != 0u) {
        float clip_r_px = euv_decode_clip_radius((in.kind_flags >> 10u) & 0x3Fu);
        float2 clip_center = (in.clip_rect.xy + in.clip_rect.zw) * 0.5f;
        float2 clip_half = max((in.clip_rect.zw - in.clip_rect.xy) * 0.5f, float2(0.5f));
        float2 clip_p = in.position.xy - clip_center;
        float cr_tl = ((clip_corners & 1u) != 0u) ? clip_r_px : 0.0f;
        float cr_tr = ((clip_corners & 2u) != 0u) ? clip_r_px : 0.0f;
        float cr_br = ((clip_corners & 4u) != 0u) ? clip_r_px : 0.0f;
        float cr_bl = ((clip_corners & 8u) != 0u) ? clip_r_px : 0.0f;
        float cr_top = (clip_p.x < 0.0f) ? cr_tl : cr_tr;
        float cr_bot = (clip_p.x < 0.0f) ? cr_bl : cr_br;
        float cr_active = (clip_p.y < 0.0f) ? cr_top : cr_bot;
        clip_cov = euv_unit_cov(euv_sdf_box(clip_p, clip_half, cr_active), aa);
        if (clip_cov <= 0.0001f) {
            discard_fragment();
        }
    }
    constexpr sampler linear_sampler(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
    constexpr sampler nearest_sampler(mag_filter::nearest, min_filter::nearest, address::clamp_to_edge);
    uint kind = in.kind_flags & 0xFu;
    uint sub_kind = (in.kind_flags >> 4u) & 0x3u;
    float r_top = (in.local_pos.x < 0.0f) ? in.radii.x : in.radii.y;
    float r_bot = (in.local_pos.x < 0.0f) ? in.radii.w : in.radii.z;
    float r_quad = (in.local_pos.y < 0.0f) ? r_top : r_bot;
    float r = min(r_quad, min(in.half_size.x, in.half_size.y));
    float cov_box = euv_unit_cov(euv_sdf_box(in.local_pos, in.half_size, r), aa);
    if (kind == 1u) {
        float2 dir = float2(sin(in.params.y), cos(in.params.y));
        float2 norm_p = in.local_pos / max(in.half_size, float2(1.0f));
        float t = clamp(dot(norm_p, dir) * 0.5f + 0.5f, 0.0f, 1.0f);
        float3 lin0 = in.color.rgb * in.color.rgb;
        float3 lin1 = in.aux_color.rgb * in.aux_color.rgb;
        float grad_dither = euv_ign_dither(in.position.xy) * (1.0f / 255.0f);
        float3 grad_rgb = clamp(sqrt(clamp(mix(lin0, lin1, t), 0.0f, 1.0f)) + grad_dither, 0.0f, 1.0f);
        float grad_a = mix(in.color.a, in.aux_color.a, t) * cov_box * clip_cov;
        return float4(grad_rgb, grad_a);
    }
    if (kind == 2u) {
        float2 caster_half = max(in.half_size - float2(in.params.y), float2(0.5f));
        float sdist = euv_sdf_box(in.local_pos, caster_half, r_quad);
        float sa = in.color.a * euv_gaussian_falloff(sdist, in.params.x);
        float d = euv_ign_dither(in.position.xy) * (1.0f / 255.0f);
        return float4(clamp(in.color.rgb + d, 0.0f, 1.0f), clamp(sa + d * 0.5f, 0.0f, 1.0f) * clip_cov);
    }
    if (kind == 3u) {
        float glyph_cov = glyph_atlas_r8.sample(nearest_sampler, in.uv).r;
        return float4(in.color.rgb, clamp(in.color.a * glyph_cov, 0.0f, 1.0f) * clip_cov);
    }
    if (kind == 4u) {
        float4 emoji = glyph_atlas_rgba8.sample(nearest_sampler, in.uv);
        return float4(emoji.rgb, emoji.a * in.color.a * clip_cov);
    }
    if (kind == 5u) {
        if (sub_kind == 1u) {
            float4 texel = image_tex.sample(nearest_sampler, in.uv);
            return float4(texel.rgb * in.color.rgb, texel.a * in.color.a * clip_cov);
        }
        float4 texel = image_tex.sample(linear_sampler, in.uv);
        return float4(texel.rgb * in.color.rgb, texel.a * in.color.a * cov_box * clip_cov);
    }
    if (kind == 6u) {
        float shape_cov = 0.0f;
        if (sub_kind == 0u) {
            float rad = (in.params.x > 0.0f) ? in.params.x : min(in.half_size.x, in.half_size.y);
            shape_cov = euv_unit_cov(length(in.local_pos) - rad, aa);
        } else if (sub_kind == 1u) {
            float2 a = (in.uv_raw.xy - 0.5f) * (in.half_size * 2.0f);
            float2 b = (in.uv_raw.zw - 0.5f) * (in.half_size * 2.0f);
            float line_alpha = (in.params.x > 0.0f && in.params.x < 1.0f) ? clamp(in.params.x, 0.0f, 1.0f) : 1.0f;
            shape_cov = euv_unit_cov(euv_sdf_segment(in.local_pos, a, b) - max(in.params.x * 0.5f, 0.5f), aa) * line_alpha;
        } else {
            float2 p0_norm = (in.radii.xy * 16.0f) / 65535.0f;
            float2 p0 = (p0_norm - 0.5f) * (in.half_size * 2.0f);
            float2 p1 = (in.uv_raw.xy - 0.5f) * (in.half_size * 2.0f);
            float2 p2 = (in.uv_raw.zw - 0.5f) * (in.half_size * 2.0f);
            shape_cov = euv_unit_cov(euv_sdf_triangle(in.local_pos, p0, p1, p2), aa);
        }
        return float4(in.color.rgb, in.color.a * shape_cov * clip_cov);
    }
    if (kind == 7u || kind == 8u) {
        float2 ext_dims = max(float2(float(external_tex.get_width()), float(external_tex.get_height())), float2(1.0f));
        float2 inv_dims = float2(1.0f) / ext_dims;
        float2 half_px = float2(0.5f) * inv_dims;
        float2 max_uv = float2(1.0f) - half_px;
        float2 raw_uv = (kind == 8u) ? (in.position.xy / ext_dims) : in.uv;
        float2 safe_uv = clamp(raw_uv, half_px, max_uv);
        float4 ext_texel = external_tex.sample(linear_sampler, safe_uv, level(0.0f));
        if (kind == 7u && ext_dims.x >= 64.0f && ext_dims.y >= 64.0f) {
            float3 luma_w = float3(0.299f, 0.587f, 0.114f);
            float l_m = dot(ext_texel.rgb, luma_w);
            float l_nw = dot(external_tex.sample(linear_sampler, clamp(safe_uv + float2(-0.5f, -0.5f) * inv_dims, half_px, max_uv), level(0.0f)).rgb, luma_w);
            float l_ne = dot(external_tex.sample(linear_sampler, clamp(safe_uv + float2(0.5f, -0.5f) * inv_dims, half_px, max_uv), level(0.0f)).rgb, luma_w);
            float l_sw = dot(external_tex.sample(linear_sampler, clamp(safe_uv + float2(-0.5f, 0.5f) * inv_dims, half_px, max_uv), level(0.0f)).rgb, luma_w);
            float l_se = dot(external_tex.sample(linear_sampler, clamp(safe_uv + float2(0.5f, 0.5f) * inv_dims, half_px, max_uv), level(0.0f)).rgb, luma_w);
            float l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
            float l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
            float l_range = l_max - l_min;
            if (l_range >= max(0.0312f, l_max * 0.125f)) {
                float2 dir_raw = float2(-((l_nw + l_ne) - (l_sw + l_se)), (l_nw + l_sw) - (l_ne + l_se));
                float dir_reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125f, 0.0078125f);
                float rcp_dir_min = 1.0f / (min(abs(dir_raw.x), abs(dir_raw.y)) + dir_reduce);
                float2 dir = clamp(dir_raw * rcp_dir_min, float2(-8.0f), float2(8.0f)) * inv_dims;
                float3 rgb_a = 0.5f * (
                    external_tex.sample(linear_sampler, clamp(safe_uv + dir * (1.0f / 3.0f - 0.5f), half_px, max_uv), level(0.0f)).rgb
                    + external_tex.sample(linear_sampler, clamp(safe_uv + dir * (2.0f / 3.0f - 0.5f), half_px, max_uv), level(0.0f)).rgb
                );
                float3 rgb_b = rgb_a * 0.5f + 0.25f * (
                    external_tex.sample(linear_sampler, clamp(safe_uv - dir * 0.5f, half_px, max_uv), level(0.0f)).rgb
                    + external_tex.sample(linear_sampler, clamp(safe_uv + dir * 0.5f, half_px, max_uv), level(0.0f)).rgb
                );
                float l_b = dot(rgb_b, luma_w);
                ext_texel.rgb = (l_b < l_min || l_b > l_max) ? rgb_a : rgb_b;
            }
        }
        float ext_cov = (r > 0.001f) ? cov_box : 1.0f;
        return float4(ext_texel.rgb * in.color.rgb, ext_texel.a * in.color.a * ext_cov * clip_cov);
    }
    float outer_cov = cov_box;
    float bw_raw = in.params.x;
    float bw = (bw_raw > 0.0f) ? ((bw_raw >= 0.75f) ? max(floor(bw_raw + 0.5f), 1.0f) : 1.0f) : 0.0f;
    float bw_alpha = (bw_raw > 0.0f && bw_raw < 0.75f) ? clamp(bw_raw, 0.0f, 1.0f) : 1.0f;
    float2 inner_half = max(in.half_size - float2(bw), float2(0.0f));
    float inner_r = max(r - bw, 0.0f);
    float inner_cov = outer_cov;
    if (bw > 0.0f) {
        inner_cov = (inner_half.x > 0.0f && inner_half.y > 0.0f)
            ? euv_unit_cov(euv_sdf_box(in.local_pos, inner_half, inner_r), aa)
            : 0.0f;
    }
    float border_cov = clamp(outer_cov - inner_cov, 0.0f, 1.0f) * bw_alpha;
    float fill_cov = clamp(outer_cov - border_cov, 0.0f, 1.0f);
    float fill_a = in.color.a * fill_cov;
    float border_a = in.aux_color.a * border_cov;
    float total_a = clamp(fill_a + border_a, 0.0f, 1.0f);
    if (total_a <= 0.0001f) {
        return float4(0.0f);
    }
    float3 lin_rgb = (in.color.rgb * in.color.rgb * fill_a + in.aux_color.rgb * in.aux_color.rgb * border_a) / total_a;
    float3 rgb = sqrt(clamp(lin_rgb, 0.0f, 1.0f));
    return float4(rgb, total_a * clip_cov);
}
"#;

/// Apple Metal Dual-Kawase / separable Gaussian `BackdropBlur` pass shader for macOS, iOS, and iPadOS.
#[cfg(target_arch = "wasm32")]
pub const MSL_BACKDROP_BLUR_SHADER: &str = "";

/// Apple Metal Dual-Kawase / separable Gaussian `BackdropBlur` pass shader for macOS, iOS, and iPadOS.
#[cfg(not(target_arch = "wasm32"))]
pub const MSL_BACKDROP_BLUR_SHADER: &str = r#"
#include <metal_stdlib>
using namespace metal;
struct BlurUniforms {
    float2 texel_size;
    float blur_offset;
    uint pass_mode;
    float4 clip_uv;
};
struct BlurOut {
    float4 position [[position]];
    float2 uv;
};
static inline float4 euv_blur_clip_bounds(constant BlurUniforms& u_blur) {
    float2 half_px = u_blur.texel_size * 0.5f;
    bool has_clip = u_blur.clip_uv.z > u_blur.clip_uv.x && u_blur.clip_uv.w > u_blur.clip_uv.y;
    float2 lo = has_clip ? clamp(u_blur.clip_uv.xy + half_px, float2(0.0f), float2(1.0f)) : half_px;
    float2 hi = has_clip ? clamp(u_blur.clip_uv.zw - half_px, lo, float2(1.0f)) : (float2(1.0f) - half_px);
    return float4(lo, hi);
}
vertex BlurOut euv_blur_vertex(uint vid [[vertex_id]]) {
    float2 verts[3] = {
        float2(-1.0f, -1.0f),
        float2(3.0f, -1.0f),
        float2(-1.0f, 3.0f)
    };
    float2 p = verts[vid % 3u];
    BlurOut out;
    out.position = float4(p, 0.0f, 1.0f);
    out.uv = float2(p.x * 0.5f + 0.5f, 0.5f - p.y * 0.5f);
    return out;
}
fragment float4 euv_blur_downsample(
    BlurOut in [[stage_in]],
    constant BlurUniforms& u_blur [[buffer(0)]],
    texture2d<float> src_tex [[texture(0)]]
) {
    constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
    float4 cb = euv_blur_clip_bounds(u_blur);
    float2 lo = cb.xy;
    float2 hi = cb.zw;
    float2 hp = u_blur.texel_size * max(u_blur.blur_offset, 0.5f);
    float4 sum = src_tex.sample(s, clamp(in.uv, lo, hi)) * 4.0f;
    sum += src_tex.sample(s, clamp(in.uv - hp, lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + hp, lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + float2(hp.x, -hp.y), lo, hi));
    sum += src_tex.sample(s, clamp(in.uv - float2(hp.x, -hp.y), lo, hi));
    return sum * 0.125f;
}
fragment float4 euv_blur_upsample(
    BlurOut in [[stage_in]],
    constant BlurUniforms& u_blur [[buffer(0)]],
    texture2d<float> src_tex [[texture(0)]]
) {
    constexpr sampler s(mag_filter::linear, min_filter::linear, address::clamp_to_edge);
    if (u_blur.pass_mode == 2u) {
        return src_tex.sample(s, in.uv);
    }
    float4 cb = euv_blur_clip_bounds(u_blur);
    float2 lo = cb.xy;
    float2 hi = cb.zw;
    float2 hp = u_blur.texel_size * max(u_blur.blur_offset, 0.5f);
    float4 sum = src_tex.sample(s, clamp(in.uv + float2(-hp.x * 2.0f, 0.0f), lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + float2(-hp.x, hp.y), lo, hi)) * 2.0f;
    sum += src_tex.sample(s, clamp(in.uv + float2(0.0f, hp.y * 2.0f), lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + float2(hp.x, hp.y), lo, hi)) * 2.0f;
    sum += src_tex.sample(s, clamp(in.uv + float2(hp.x * 2.0f, 0.0f), lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + float2(hp.x, -hp.y), lo, hi)) * 2.0f;
    sum += src_tex.sample(s, clamp(in.uv + float2(0.0f, -hp.y * 2.0f), lo, hi));
    sum += src_tex.sample(s, clamp(in.uv + float2(-hp.x, -hp.y), lo, hi)) * 2.0f;
    return sum * (1.0f / 12.0f);
}
"#;

/// OpenGL ES 3.0 / WebGL 2 instanced 64-byte `GpuPrimitiveInstance` vertex shader paired with `GLSL_ES3_UI_FRAGMENT_SHADER`.
pub const GLSL_ES3_UI_VERTEX_SHADER: &str = r#"#version 300 es
precision highp float;
precision highp int;
uniform vec2 u_viewport;
uniform vec2 u_scroll_offset;
uniform vec2 u_tile_origin;
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec4 a_rect;
layout(location = 2) in vec4 a_clip_rect;
layout(location = 3) in uvec2 a_colors;
layout(location = 4) in uvec4 a_uv_radii;
layout(location = 5) in uvec2 a_kind_extra;
out vec2 v_local_pos;
out vec2 v_half_size;
out vec2 v_uv;
out vec4 v_clip_rect;
out vec4 v_color;
out vec4 v_aux_color;
out vec4 v_radii;
out vec2 v_params;
flat out uint v_kind_flags;
flat out vec4 v_uv_raw;
vec4 unpack_rgba8(uint c) {
    return vec4(
        float(c & 0xFFu),
        float((c >> 8u) & 0xFFu),
        float((c >> 16u) & 0xFFu),
        float((c >> 24u) & 0xFFu)
    ) * (1.0 / 255.0);
}
void main() {
    vec2 vp = max(u_viewport, vec2(1.0));
    uint kind = a_kind_extra.x & 0xFu;
    uint sub_kind = (a_kind_extra.x >> 4u) & 0x3u;
    vec2 params = unpackHalf2x16(a_kind_extra.y);
    vec2 raw_origin = a_rect.xy - u_scroll_offset - u_tile_origin;
    bool snap_bounds = (kind == 7u || kind == 8u) || (kind == 0u && (params.x > 0.0 || a_rect.z <= 2.5 || a_rect.w <= 2.5));
    bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);
    vec2 snap_p0 = floor(raw_origin + 0.5);
    vec2 snap_p1 = max(floor(raw_origin + a_rect.zw + 0.5), snap_p0 + 1.0);
    vec2 quad_origin = (snap_bounds || snap_origin) ? snap_p0 : raw_origin;
    vec2 quad_size = snap_bounds ? (snap_p1 - snap_p0) : a_rect.zw;
    vec2 px = quad_origin + a_corner * quad_size;
    vec2 ndc = vec2((px.x / vp.x) * 2.0 - 1.0, 1.0 - (px.y / vp.y) * 2.0);
    vec4 uv_raw = vec4(
        float(a_uv_radii.x & 0xFFFFu),
        float((a_uv_radii.x >> 16u) & 0xFFFFu),
        float(a_uv_radii.y & 0xFFFFu),
        float((a_uv_radii.y >> 16u) & 0xFFFFu)
    ) * (1.0 / 65535.0);
    v_half_size = quad_size * 0.5;
    v_local_pos = (a_corner - 0.5) * quad_size;
    v_uv = mix(uv_raw.xy, uv_raw.zw, a_corner);
    v_clip_rect = vec4(a_clip_rect.xy - u_tile_origin, a_clip_rect.zw - u_tile_origin);
    v_color = unpack_rgba8(a_colors.x);
    v_aux_color = unpack_rgba8(a_colors.y);
    v_radii = vec4(
        float(a_uv_radii.z & 0xFFFFu),
        float((a_uv_radii.z >> 16u) & 0xFFFFu),
        float(a_uv_radii.w & 0xFFFFu),
        float((a_uv_radii.w >> 16u) & 0xFFFFu)
    ) * (1.0 / 16.0);
    v_params = params;
    v_kind_flags = a_kind_extra.x;
    v_uv_raw = uv_raw;
    gl_Position = vec4(ndc, 0.0, 1.0);
}
"#;

/// OpenGL ES 3.0 / WebGL 2 fragment uber-shader matching all 8 `PrimKind` variants, exact clipping, and linear-light compositing.
pub const GLSL_ES3_UI_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
uniform sampler2D u_glyph_r8;
uniform sampler2D u_glyph_rgba8;
uniform sampler2D u_image_tex;
uniform sampler2D u_external_tex;
uniform vec2 u_viewport;
in vec2 v_local_pos;
in vec2 v_half_size;
in vec2 v_uv;
in vec4 v_clip_rect;
in vec4 v_color;
in vec4 v_aux_color;
in vec4 v_radii;
in vec2 v_params;
flat in uint v_kind_flags;
flat in vec4 v_uv_raw;
out vec4 frag_color;
float sdf_box(vec2 p, vec2 half_sz, float r) {
    float cr = min(r, min(half_sz.x, half_sz.y));
    vec2 q = abs(p) - half_sz + vec2(cr);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - cr;
}
float sdf_segment(vec2 p, vec2 a, vec2 b) {
    vec2 pa = p - a;
    vec2 ba = b - a;
    float denom = max(dot(ba, ba), 1e-6);
    float h = clamp(dot(pa, ba) / denom, 0.0, 1.0);
    return length(pa - ba * h);
}
float sdf_triangle(vec2 p, vec2 p0, vec2 p1, vec2 p2) {
    vec2 e0 = p1 - p0;
    vec2 e1 = p2 - p1;
    vec2 e2 = p0 - p2;
    vec2 v0 = p - p0;
    vec2 v1 = p - p1;
    vec2 v2 = p - p2;
    vec2 pq0 = v0 - e0 * clamp(dot(v0, e0) / max(dot(e0, e0), 1e-6), 0.0, 1.0);
    vec2 pq1 = v1 - e1 * clamp(dot(v1, e1) / max(dot(e1, e1), 1e-6), 0.0, 1.0);
    vec2 pq2 = v2 - e2 * clamp(dot(v2, e2) / max(dot(e2, e2), 1e-6), 0.0, 1.0);
    float s = sign(e0.x * e2.y - e0.y * e2.x);
    vec2 d0 = vec2(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    vec2 d1 = vec2(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    vec2 d2 = vec2(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    vec2 d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}
float unit_cov(float dist, float aa) {
    return clamp(0.5 - dist / max(aa, 1.0), 0.0, 1.0);
}
float decode_clip_radius(uint q) {
    if (q <= 31u) {
        return float(q) * 0.5;
    }
    if (q <= 47u) {
        return 16.0 + float(q - 32u) * 4.0;
    }
    return 80.0 + float(q - 48u) * 28.0;
}
float ign_dither(vec2 pos_xy) {
    return fract(52.982918 * fract(dot(pos_xy, vec2(0.06711056, 0.00583715)))) - 0.5;
}
float gaussian_falloff(float dist, float sigma) {
    float s = max(sigma, 0.5);
    float x = dist / (s * 1.4142135);
    float ax = abs(x);
    float t = 1.0 / (1.0 + 0.3275911 * ax);
    float poly = t * (0.2548296 + t * (-0.28449672 + t * (1.4214137 + t * (-1.453152 + t * 1.0614054))));
    float erfc_abs = poly * exp(-ax * ax);
    return clamp((x >= 0.0) ? (0.5 * erfc_abs) : (1.0 - 0.5 * erfc_abs), 0.0, 1.0);
}
void main() {
    float aa = max(max(fwidth(v_local_pos.x), fwidth(v_local_pos.y)), 1.0);
    vec2 frag_top = vec2(gl_FragCoord.x, u_viewport.y - gl_FragCoord.y);
    if (frag_top.x < v_clip_rect.x || frag_top.y < v_clip_rect.y ||
        frag_top.x > v_clip_rect.z || frag_top.y > v_clip_rect.w) {
        discard;
    }
    uint clip_corners = (v_kind_flags >> 6u) & 0xFu;
    float clip_cov = 1.0;
    if (clip_corners != 0u) {
        float clip_r_px = decode_clip_radius((v_kind_flags >> 10u) & 0x3Fu);
        vec2 clip_center = (v_clip_rect.xy + v_clip_rect.zw) * 0.5;
        vec2 clip_half = max((v_clip_rect.zw - v_clip_rect.xy) * 0.5, vec2(0.5));
        vec2 clip_p = frag_top - clip_center;
        float cr_tl = ((clip_corners & 1u) != 0u) ? clip_r_px : 0.0;
        float cr_tr = ((clip_corners & 2u) != 0u) ? clip_r_px : 0.0;
        float cr_br = ((clip_corners & 4u) != 0u) ? clip_r_px : 0.0;
        float cr_bl = ((clip_corners & 8u) != 0u) ? clip_r_px : 0.0;
        float cr_top = (clip_p.x < 0.0) ? cr_tl : cr_tr;
        float cr_bot = (clip_p.x < 0.0) ? cr_bl : cr_br;
        float cr_active = (clip_p.y < 0.0) ? cr_top : cr_bot;
        clip_cov = unit_cov(sdf_box(clip_p, clip_half, cr_active), aa);
        if (clip_cov <= 0.0001) {
            discard;
        }
    }
    uint kind = v_kind_flags & 0xFu;
    uint sub_kind = (v_kind_flags >> 4u) & 0x3u;
    float r_top = (v_local_pos.x < 0.0) ? v_radii.x : v_radii.y;
    float r_bot = (v_local_pos.x < 0.0) ? v_radii.w : v_radii.z;
    float r_quad = (v_local_pos.y < 0.0) ? r_top : r_bot;
    float r = min(r_quad, min(v_half_size.x, v_half_size.y));
    float cov_box = unit_cov(sdf_box(v_local_pos, v_half_size, r), aa);
    if (kind == 1u) {
        vec2 dir = vec2(sin(v_params.y), cos(v_params.y));
        vec2 norm_p = v_local_pos / max(v_half_size, vec2(1.0));
        float t = clamp(dot(norm_p, dir) * 0.5 + 0.5, 0.0, 1.0);
        vec3 lin0 = v_color.rgb * v_color.rgb;
        vec3 lin1 = v_aux_color.rgb * v_aux_color.rgb;
        float grad_dither = ign_dither(gl_FragCoord.xy) * (1.0 / 255.0);
        vec3 grad_rgb = clamp(sqrt(clamp(mix(lin0, lin1, t), 0.0, 1.0)) + vec3(grad_dither), 0.0, 1.0);
        float grad_a = mix(v_color.a, v_aux_color.a, t) * cov_box * clip_cov;
        frag_color = vec4(grad_rgb, grad_a);
        return;
    }
    if (kind == 2u) {
        vec2 caster_half = max(v_half_size - vec2(v_params.y), vec2(0.5));
        float sdist = sdf_box(v_local_pos, caster_half, r_quad);
        float sa = v_color.a * gaussian_falloff(sdist, v_params.x);
        float d = ign_dither(gl_FragCoord.xy) * (1.0 / 255.0);
        frag_color = vec4(clamp(v_color.rgb + vec3(d), 0.0, 1.0), clamp(sa + d * 0.5, 0.0, 1.0) * clip_cov);
        return;
    }
    if (kind == 3u) {
        ivec2 gd = textureSize(u_glyph_r8, 0);
        ivec2 gc = clamp(ivec2(floor(v_uv * vec2(gd))), ivec2(0), max(gd - ivec2(1), ivec2(0)));
        float glyph_cov = texelFetch(u_glyph_r8, gc, 0).r;
        frag_color = vec4(v_color.rgb, clamp(v_color.a * glyph_cov, 0.0, 1.0) * clip_cov);
        return;
    }
    if (kind == 4u) {
        ivec2 ed = textureSize(u_glyph_rgba8, 0);
        ivec2 ec = clamp(ivec2(floor(v_uv * vec2(ed))), ivec2(0), max(ed - ivec2(1), ivec2(0)));
        vec4 emoji = texelFetch(u_glyph_rgba8, ec, 0);
        frag_color = vec4(emoji.rgb, emoji.a * v_color.a * clip_cov);
        return;
    }
    if (kind == 5u) {
        if (sub_kind == 1u) {
            ivec2 id = textureSize(u_image_tex, 0);
            ivec2 ic = clamp(ivec2(floor(v_uv * vec2(id))), ivec2(0), max(id - ivec2(1), ivec2(0)));
            vec4 texel = texelFetch(u_image_tex, ic, 0);
            frag_color = vec4(texel.rgb * v_color.rgb, texel.a * v_color.a * clip_cov);
            return;
        }
        vec4 texel = texture(u_image_tex, v_uv);
        frag_color = vec4(texel.rgb * v_color.rgb, texel.a * v_color.a * cov_box * clip_cov);
        return;
    }
    if (kind == 6u) {
        float shape_cov = 0.0;
        if (sub_kind == 0u) {
            float rad = (v_params.x > 0.0) ? v_params.x : min(v_half_size.x, v_half_size.y);
            shape_cov = unit_cov(length(v_local_pos) - rad, aa);
        } else if (sub_kind == 1u) {
            vec2 a = (v_uv_raw.xy - 0.5) * (v_half_size * 2.0);
            vec2 b = (v_uv_raw.zw - 0.5) * (v_half_size * 2.0);
            float line_alpha = (v_params.x > 0.0 && v_params.x < 1.0) ? clamp(v_params.x, 0.0, 1.0) : 1.0;
            shape_cov = unit_cov(sdf_segment(v_local_pos, a, b) - max(v_params.x * 0.5, 0.5), aa) * line_alpha;
        } else {
            vec2 p0_norm = (v_radii.xy * 16.0) / 65535.0;
            vec2 p0 = (p0_norm - 0.5) * (v_half_size * 2.0);
            vec2 p1 = (v_uv_raw.xy - 0.5) * (v_half_size * 2.0);
            vec2 p2 = (v_uv_raw.zw - 0.5) * (v_half_size * 2.0);
            shape_cov = unit_cov(sdf_triangle(v_local_pos, p0, p1, p2), aa);
        }
        frag_color = vec4(v_color.rgb, v_color.a * shape_cov * clip_cov);
        return;
    }
    if (kind == 7u || kind == 8u) {
        vec2 ext_dims = max(vec2(textureSize(u_external_tex, 0)), vec2(1.0));
        vec2 inv_dims = vec2(1.0) / ext_dims;
        vec2 half_px = vec2(0.5) * inv_dims;
        vec2 max_uv = vec2(1.0) - half_px;
        vec2 raw_uv = (kind == 8u)
            ? (gl_FragCoord.xy / max(u_viewport, vec2(1.0)))
            : vec2(v_uv.x, 1.0 - v_uv.y);
        vec2 safe_uv = clamp(raw_uv, half_px, max_uv);
        vec4 ext_texel = textureLod(u_external_tex, safe_uv, 0.0);
        if (kind == 7u && ext_dims.x >= 64.0 && ext_dims.y >= 64.0) {
            vec3 luma_w = vec3(0.299, 0.587, 0.114);
            float l_m = dot(ext_texel.rgb, luma_w);
            float l_nw = dot(textureLod(u_external_tex, clamp(safe_uv + vec2(-0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_ne = dot(textureLod(u_external_tex, clamp(safe_uv + vec2(0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_sw = dot(textureLod(u_external_tex, clamp(safe_uv + vec2(-0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_se = dot(textureLod(u_external_tex, clamp(safe_uv + vec2(0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
            float l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
            float l_range = l_max - l_min;
            if (l_range >= max(0.0312, l_max * 0.125)) {
                vec2 dir_raw = vec2(-((l_nw + l_ne) - (l_sw + l_se)), (l_nw + l_sw) - (l_ne + l_se));
                float dir_reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125, 0.0078125);
                float rcp_dir_min = 1.0 / (min(abs(dir_raw.x), abs(dir_raw.y)) + dir_reduce);
                vec2 dir = clamp(dir_raw * rcp_dir_min, vec2(-8.0), vec2(8.0)) * inv_dims;
                vec3 rgb_a = 0.5 * (
                    textureLod(u_external_tex, clamp(safe_uv + dir * (1.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                    + textureLod(u_external_tex, clamp(safe_uv + dir * (2.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                );
                vec3 rgb_b = rgb_a * 0.5 + 0.25 * (
                    textureLod(u_external_tex, clamp(safe_uv - dir * 0.5, half_px, max_uv), 0.0).rgb
                    + textureLod(u_external_tex, clamp(safe_uv + dir * 0.5, half_px, max_uv), 0.0).rgb
                );
                float l_b = dot(rgb_b, luma_w);
                ext_texel.rgb = (l_b < l_min || l_b > l_max) ? rgb_a : rgb_b;
            }
        }
        float ext_cov = (r > 0.001) ? cov_box : 1.0;
        frag_color = vec4(ext_texel.rgb * v_color.rgb, ext_texel.a * v_color.a * ext_cov * clip_cov);
        return;
    }
    float outer_cov = cov_box;
    float bw_raw = v_params.x;
    float bw = (bw_raw > 0.0) ? ((bw_raw >= 0.75) ? max(floor(bw_raw + 0.5), 1.0) : 1.0) : 0.0;
    float bw_alpha = (bw_raw > 0.0 && bw_raw < 0.75) ? clamp(bw_raw, 0.0, 1.0) : 1.0;
    vec2 inner_half = max(v_half_size - vec2(bw), vec2(0.0));
    float inner_r = max(r - bw, 0.0);
    float inner_cov = outer_cov;
    if (bw > 0.0) {
        inner_cov = (inner_half.x > 0.0 && inner_half.y > 0.0)
            ? unit_cov(sdf_box(v_local_pos, inner_half, inner_r), aa)
            : 0.0;
    }
    float border_cov = clamp(outer_cov - inner_cov, 0.0, 1.0) * bw_alpha;
    float fill_cov = clamp(outer_cov - border_cov, 0.0, 1.0);
    float fill_a = v_color.a * fill_cov;
    float border_a = v_aux_color.a * border_cov;
    float total_a = clamp(fill_a + border_a, 0.0, 1.0);
    if (total_a <= 0.0001) {
        frag_color = vec4(0.0);
        return;
    }
    vec3 lin_rgb = (v_color.rgb * v_color.rgb * fill_a + v_aux_color.rgb * v_aux_color.rgb * border_a) / total_a;
    vec3 rgb = sqrt(clamp(lin_rgb, 0.0, 1.0));
    frag_color = vec4(rgb, total_a * clip_cov);
}
"#;

/// OpenGL ES 3.0 / WebGL 2 Dual-Kawase / separable Gaussian `BackdropBlur` fragment shader.
pub const GLSL_ES3_BACKDROP_BLUR_FRAGMENT_SHADER: &str = r#"#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
uniform sampler2D u_blur_tex;
uniform vec2 u_texel_size;
uniform float u_blur_offset;
uniform int u_blur_pass_mode;
uniform vec4 u_clip_uv;
in vec2 v_uv;
out vec4 frag_color;
void main() {
    if (u_blur_pass_mode == 2) {
        frag_color = texture(u_blur_tex, v_uv);
        return;
    }
    vec2 half_px = u_texel_size * 0.5;
    bool has_clip = (u_clip_uv.z > u_clip_uv.x) && (u_clip_uv.w > u_clip_uv.y);
    vec2 lo = has_clip ? clamp(u_clip_uv.xy + half_px, vec2(0.0), vec2(1.0)) : half_px;
    vec2 hi = has_clip ? clamp(u_clip_uv.zw - half_px, lo, vec2(1.0)) : (vec2(1.0) - half_px);
    vec2 hp = u_texel_size * max(u_blur_offset, 0.5);
    if (u_blur_pass_mode == 0) {
        vec4 sum = texture(u_blur_tex, clamp(v_uv, lo, hi)) * 4.0;
        sum += texture(u_blur_tex, clamp(v_uv - hp, lo, hi));
        sum += texture(u_blur_tex, clamp(v_uv + hp, lo, hi));
        sum += texture(u_blur_tex, clamp(v_uv + vec2(hp.x, -hp.y), lo, hi));
        sum += texture(u_blur_tex, clamp(v_uv - vec2(hp.x, -hp.y), lo, hi));
        frag_color = sum * 0.125;
        return;
    }
    vec4 sum = texture(u_blur_tex, clamp(v_uv + vec2(-hp.x * 2.0, 0.0), lo, hi));
    sum += texture(u_blur_tex, clamp(v_uv + vec2(-hp.x, hp.y), lo, hi)) * 2.0;
    sum += texture(u_blur_tex, clamp(v_uv + vec2(0.0, hp.y * 2.0), lo, hi));
    sum += texture(u_blur_tex, clamp(v_uv + vec2(hp.x, hp.y), lo, hi)) * 2.0;
    sum += texture(u_blur_tex, clamp(v_uv + vec2(hp.x * 2.0, 0.0), lo, hi));
    sum += texture(u_blur_tex, clamp(v_uv + vec2(hp.x, -hp.y), lo, hi)) * 2.0;
    sum += texture(u_blur_tex, clamp(v_uv + vec2(0.0, -hp.y * 2.0), lo, hi));
    sum += texture(u_blur_tex, clamp(v_uv + vec2(-hp.x, -hp.y), lo, hi)) * 2.0;
    frag_color = sum * (1.0 / 12.0);
}
"#;

/// Direct3D 11/12 HLSL vertex (`VSMain`) and pixel (`PSMain`) 64-byte `GpuPrimitiveInstance` uber-shader covering all 8 `PrimKind` variants.
#[cfg(target_arch = "wasm32")]
pub const HLSL_UI_SHADER: &str = "";

/// Direct3D 11/12 HLSL vertex (`VSMain`) and pixel (`PSMain`) 64-byte `GpuPrimitiveInstance` uber-shader covering all 8 `PrimKind` variants.
#[cfg(not(target_arch = "wasm32"))]
pub const HLSL_UI_SHADER: &str = r#"
cbuffer LayerUniforms : register(b0) {
    float2 viewport_size;
    float2 scroll_offset;
};
struct GpuPrimitiveInstance {
    float4 rect;
    float4 clip_rect;
    uint color_rgba;
    uint aux_color_rgba;
    uint2 uv_rect;
    uint2 radii_border;
    uint kind_flags;
    uint extra_param;
};
StructuredBuffer<GpuPrimitiveInstance> Instances : register(t0);
Texture2D<float> GlyphAtlasR8 : register(t1);
Texture2D<float4> GlyphAtlasRgba8 : register(t2);
Texture2D<float4> ImageTex : register(t3);
Texture2D<float4> ExternalTex : register(t4);
SamplerState LinearSampler : register(s0);
struct PSInput {
    float4 pos : SV_POSITION;
    float2 local_pos : TEXCOORD0;
    float2 half_size : TEXCOORD1;
    float2 uv : TEXCOORD2;
    float4 clip_rect : TEXCOORD3;
    float4 color : COLOR0;
    float4 aux_color : COLOR1;
    float4 radii : TEXCOORD4;
    float2 params : TEXCOORD5;
    nointerpolation uint kind_flags : TEXCOORD6;
    nointerpolation float4 uv_raw : TEXCOORD7;
};
float4 UnpackRgba8(uint c) {
    return float4(
        float(c & 0xFFu),
        float((c >> 8u) & 0xFFu),
        float((c >> 16u) & 0xFFu),
        float((c >> 24u) & 0xFFu)
    ) * (1.0 / 255.0);
}
float4 UnpackU16x4(uint2 packed) {
    return float4(
        float(packed.x & 0xFFFFu),
        float((packed.x >> 16u) & 0xFFFFu),
        float(packed.y & 0xFFFFu),
        float((packed.y >> 16u) & 0xFFFFu)
    );
}
PSInput VSMain(uint vid : SV_VertexID, uint iid : SV_InstanceID) {
    static const float2 corners[6] = {
        float2(0.0, 0.0), float2(1.0, 0.0), float2(0.0, 1.0),
        float2(1.0, 0.0), float2(1.0, 1.0), float2(0.0, 1.0)
    };
    GpuPrimitiveInstance inst = Instances[iid];
    float2 corner = corners[vid % 6u];
    float2 vp = max(viewport_size, float2(1.0, 1.0));
    uint kind = inst.kind_flags & 0xFu;
    uint sub_kind = (inst.kind_flags >> 4u) & 0x3u;
    float2 params = float2(f16tof32(inst.extra_param & 0xFFFFu), f16tof32(inst.extra_param >> 16u));
    float2 raw_origin = inst.rect.xy - scroll_offset;
    bool snap_bounds = (kind == 7u || kind == 8u) || (kind == 0u && (params.x > 0.0 || inst.rect.z <= 2.5 || inst.rect.w <= 2.5));
    bool snap_origin = (kind == 3u || kind == 4u) || (kind == 5u && sub_kind == 1u);
    float2 snap_p0 = floor(raw_origin + 0.5);
    float2 snap_p1 = max(floor(raw_origin + inst.rect.zw + 0.5), snap_p0 + 1.0);
    float2 quad_origin = (snap_bounds || snap_origin) ? snap_p0 : raw_origin;
    float2 quad_size = snap_bounds ? (snap_p1 - snap_p0) : inst.rect.zw;
    float2 px = quad_origin + corner * quad_size;
    float2 ndc = float2((px.x / vp.x) * 2.0 - 1.0, 1.0 - (px.y / vp.y) * 2.0);
    float4 uv_raw = UnpackU16x4(inst.uv_rect) * (1.0 / 65535.0);
    PSInput o;
    o.pos = float4(ndc, 0.0, 1.0);
    o.local_pos = (corner - 0.5) * quad_size;
    o.half_size = quad_size * 0.5;
    o.uv = lerp(uv_raw.xy, uv_raw.zw, corner);
    o.clip_rect = inst.clip_rect;
    o.color = UnpackRgba8(inst.color_rgba);
    o.aux_color = UnpackRgba8(inst.aux_color_rgba);
    o.radii = UnpackU16x4(inst.radii_border) * (1.0 / 16.0);
    o.params = params;
    o.kind_flags = inst.kind_flags;
    o.uv_raw = uv_raw;
    return o;
}
float SdfBox(float2 p, float2 half_sz, float r) {
    float cr = min(r, min(half_sz.x, half_sz.y));
    float2 q = abs(p) - half_sz + float2(cr, cr);
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - cr;
}
float SdfSegment(float2 p, float2 a, float2 b) {
    float2 pa = p - a;
    float2 ba = b - a;
    float denom = max(dot(ba, ba), 1e-6);
    float h = saturate(dot(pa, ba) / denom);
    return length(pa - ba * h);
}
float SdfTriangle(float2 p, float2 p0, float2 p1, float2 p2) {
    float2 e0 = p1 - p0;
    float2 e1 = p2 - p1;
    float2 e2 = p0 - p2;
    float2 v0 = p - p0;
    float2 v1 = p - p1;
    float2 v2 = p - p2;
    float2 pq0 = v0 - e0 * saturate(dot(v0, e0) / max(dot(e0, e0), 1e-6));
    float2 pq1 = v1 - e1 * saturate(dot(v1, e1) / max(dot(e1, e1), 1e-6));
    float2 pq2 = v2 - e2 * saturate(dot(v2, e2) / max(dot(e2, e2), 1e-6));
    float s = sign(e0.x * e2.y - e0.y * e2.x);
    float2 d0 = float2(dot(pq0, pq0), s * (v0.x * e0.y - v0.y * e0.x));
    float2 d1 = float2(dot(pq1, pq1), s * (v1.x * e1.y - v1.y * e1.x));
    float2 d2 = float2(dot(pq2, pq2), s * (v2.x * e2.y - v2.y * e2.x));
    float2 d = min(min(d0, d1), d2);
    return -sqrt(d.x) * sign(d.y);
}
float UnitCov(float dist, float aa) {
    return saturate(0.5 - dist / max(aa, 1.0));
}
float DecodeClipRadius(uint q) {
    if (q <= 31u) {
        return float(q) * 0.5;
    }
    if (q <= 47u) {
        return 16.0 + float(q - 32u) * 4.0;
    }
    return 80.0 + float(q - 48u) * 28.0;
}
float IgnDither(float2 pos_xy) {
    return frac(52.982918 * frac(dot(pos_xy, float2(0.06711056, 0.00583715)))) - 0.5;
}
float GaussianFalloff(float dist, float sigma) {
    float s = max(sigma, 0.5);
    float x = dist / (s * 1.4142135);
    float ax = abs(x);
    float t = 1.0 / (1.0 + 0.3275911 * ax);
    float poly = t * (0.2548296 + t * (-0.28449672 + t * (1.4214137 + t * (-1.453152 + t * 1.0614054))));
    float erfc_abs = poly * exp(-ax * ax);
    return saturate((x >= 0.0) ? (0.5 * erfc_abs) : (1.0 - 0.5 * erfc_abs));
}
float4 PSMain(PSInput input) : SV_TARGET {
    float aa = max(max(fwidth(input.local_pos.x), fwidth(input.local_pos.y)), 1.0);
    if (input.pos.x < input.clip_rect.x || input.pos.y < input.clip_rect.y ||
        input.pos.x > input.clip_rect.z || input.pos.y > input.clip_rect.w) {
        discard;
    }
    uint clip_corners = (input.kind_flags >> 6u) & 0xFu;
    float clip_cov = 1.0;
    if (clip_corners != 0u) {
        float clip_r_px = DecodeClipRadius((input.kind_flags >> 10u) & 0x3Fu);
        float2 clip_center = (input.clip_rect.xy + input.clip_rect.zw) * 0.5;
        float2 clip_half = max((input.clip_rect.zw - input.clip_rect.xy) * 0.5, float2(0.5, 0.5));
        float2 clip_p = input.pos.xy - clip_center;
        float cr_tl = ((clip_corners & 1u) != 0u) ? clip_r_px : 0.0;
        float cr_tr = ((clip_corners & 2u) != 0u) ? clip_r_px : 0.0;
        float cr_br = ((clip_corners & 4u) != 0u) ? clip_r_px : 0.0;
        float cr_bl = ((clip_corners & 8u) != 0u) ? clip_r_px : 0.0;
        float cr_top = (clip_p.x < 0.0) ? cr_tl : cr_tr;
        float cr_bot = (clip_p.x < 0.0) ? cr_bl : cr_br;
        float cr_active = (clip_p.y < 0.0) ? cr_top : cr_bot;
        clip_cov = UnitCov(SdfBox(clip_p, clip_half, cr_active), aa);
        if (clip_cov <= 0.0001) {
            discard;
        }
    }
    uint kind = input.kind_flags & 0xFu;
    uint sub_kind = (input.kind_flags >> 4u) & 0x3u;
    float r_top = (input.local_pos.x < 0.0) ? input.radii.x : input.radii.y;
    float r_bot = (input.local_pos.x < 0.0) ? input.radii.w : input.radii.z;
    float r_quad = (input.local_pos.y < 0.0) ? r_top : r_bot;
    float r = min(r_quad, min(input.half_size.x, input.half_size.y));
    float cov_box = UnitCov(SdfBox(input.local_pos, input.half_size, r), aa);
    if (kind == 1u) {
        float2 dir = float2(sin(input.params.y), cos(input.params.y));
        float2 norm_p = input.local_pos / max(input.half_size, float2(1.0, 1.0));
        float t = saturate(dot(norm_p, dir) * 0.5 + 0.5);
        float3 lin0 = input.color.rgb * input.color.rgb;
        float3 lin1 = input.aux_color.rgb * input.aux_color.rgb;
        float grad_dither = IgnDither(input.pos.xy) * (1.0 / 255.0);
        float3 grad_rgb = saturate(sqrt(saturate(lerp(lin0, lin1, t))) + grad_dither);
        float grad_a = lerp(input.color.a, input.aux_color.a, t) * cov_box * clip_cov;
        return float4(grad_rgb, grad_a);
    }
    if (kind == 2u) {
        float2 caster_half = max(input.half_size - float2(input.params.y, input.params.y), float2(0.5, 0.5));
        float sdist = SdfBox(input.local_pos, caster_half, r_quad);
        float sa = input.color.a * GaussianFalloff(sdist, input.params.x);
        float d = IgnDither(input.pos.xy) * (1.0 / 255.0);
        return float4(saturate(input.color.rgb + d), saturate(sa + d * 0.5) * clip_cov);
    }
    if (kind == 3u) {
        uint gw;
        uint gh;
        GlyphAtlasR8.GetDimensions(gw, gh);
        int2 gc = clamp(int2(floor(input.uv * float2(gw, gh))), int2(0, 0), max(int2(gw, gh) - int2(1, 1), int2(0, 0)));
        float glyph_cov = GlyphAtlasR8.Load(int3(gc, 0));
        return float4(input.color.rgb, saturate(input.color.a * glyph_cov) * clip_cov);
    }
    if (kind == 4u) {
        uint ew;
        uint eh;
        GlyphAtlasRgba8.GetDimensions(ew, eh);
        int2 ec = clamp(int2(floor(input.uv * float2(ew, eh))), int2(0, 0), max(int2(ew, eh) - int2(1, 1), int2(0, 0)));
        float4 emoji = GlyphAtlasRgba8.Load(int3(ec, 0));
        return float4(emoji.rgb, emoji.a * input.color.a * clip_cov);
    }
    if (kind == 5u) {
        if (sub_kind == 1u) {
            uint iw;
            uint ih;
            ImageTex.GetDimensions(iw, ih);
            int2 ic = clamp(int2(floor(input.uv * float2(iw, ih))), int2(0, 0), max(int2(iw, ih) - int2(1, 1), int2(0, 0)));
            float4 texel = ImageTex.Load(int3(ic, 0));
            return float4(texel.rgb * input.color.rgb, texel.a * input.color.a * clip_cov);
        }
        float4 texel = ImageTex.Sample(LinearSampler, input.uv);
        return float4(texel.rgb * input.color.rgb, texel.a * input.color.a * cov_box * clip_cov);
    }
    if (kind == 6u) {
        float shape_cov = 0.0;
        if (sub_kind == 0u) {
            float rad = (input.params.x > 0.0) ? input.params.x : min(input.half_size.x, input.half_size.y);
            shape_cov = UnitCov(length(input.local_pos) - rad, aa);
        } else if (sub_kind == 1u) {
            float2 a = (input.uv_raw.xy - 0.5) * (input.half_size * 2.0);
            float2 b = (input.uv_raw.zw - 0.5) * (input.half_size * 2.0);
            float line_alpha = (input.params.x > 0.0 && input.params.x < 1.0) ? saturate(input.params.x) : 1.0;
            shape_cov = UnitCov(SdfSegment(input.local_pos, a, b) - max(input.params.x * 0.5, 0.5), aa) * line_alpha;
        } else {
            float2 p0_norm = (input.radii.xy * 16.0) / 65535.0;
            float2 p0 = (p0_norm - 0.5) * (input.half_size * 2.0);
            float2 p1 = (input.uv_raw.xy - 0.5) * (input.half_size * 2.0);
            float2 p2 = (input.uv_raw.zw - 0.5) * (input.half_size * 2.0);
            shape_cov = UnitCov(SdfTriangle(input.local_pos, p0, p1, p2), aa);
        }
        return float4(input.color.rgb, input.color.a * shape_cov * clip_cov);
    }
    if (kind == 7u || kind == 8u) {
        uint ext_w = 1u;
        uint ext_h = 1u;
        ExternalTex.GetDimensions(ext_w, ext_h);
        float2 ext_dims = max(float2((float)ext_w, (float)ext_h), float2(1.0, 1.0));
        float2 inv_dims = float2(1.0, 1.0) / ext_dims;
        float2 half_px = float2(0.5, 0.5) * inv_dims;
        float2 max_uv = float2(1.0, 1.0) - half_px;
        float2 raw_uv = (kind == 8u)
            ? (input.pos.xy / max(viewport_size, float2(1.0, 1.0)))
            : input.uv;
        float2 safe_uv = clamp(raw_uv, half_px, max_uv);
        float4 ext_texel = ExternalTex.SampleLevel(LinearSampler, safe_uv, 0.0);
        if (kind == 7u && ext_dims.x >= 64.0 && ext_dims.y >= 64.0) {
            float3 luma_w = float3(0.299, 0.587, 0.114);
            float l_m = dot(ext_texel.rgb, luma_w);
            float l_nw = dot(ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + float2(-0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_ne = dot(ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + float2(0.5, -0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_sw = dot(ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + float2(-0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_se = dot(ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + float2(0.5, 0.5) * inv_dims, half_px, max_uv), 0.0).rgb, luma_w);
            float l_min = min(l_m, min(min(l_nw, l_ne), min(l_sw, l_se)));
            float l_max = max(l_m, max(max(l_nw, l_ne), max(l_sw, l_se)));
            float l_range = l_max - l_min;
            if (l_range >= max(0.0312, l_max * 0.125)) {
                float2 dir_raw = float2(-((l_nw + l_ne) - (l_sw + l_se)), (l_nw + l_sw) - (l_ne + l_se));
                float dir_reduce = max((l_nw + l_ne + l_sw + l_se) * 0.03125, 0.0078125);
                float rcp_dir_min = 1.0 / (min(abs(dir_raw.x), abs(dir_raw.y)) + dir_reduce);
                float2 dir = clamp(dir_raw * rcp_dir_min, float2(-8.0, -8.0), float2(8.0, 8.0)) * inv_dims;
                float3 rgb_a = 0.5 * (
                    ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + dir * (1.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                    + ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + dir * (2.0 / 3.0 - 0.5), half_px, max_uv), 0.0).rgb
                );
                float3 rgb_b = rgb_a * 0.5 + 0.25 * (
                    ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv - dir * 0.5, half_px, max_uv), 0.0).rgb
                    + ExternalTex.SampleLevel(LinearSampler, clamp(safe_uv + dir * 0.5, half_px, max_uv), 0.0).rgb
                );
                float l_b = dot(rgb_b, luma_w);
                ext_texel.rgb = (l_b < l_min || l_b > l_max) ? rgb_a : rgb_b;
            }
        }
        float ext_cov = (r > 0.001) ? cov_box : 1.0;
        return float4(ext_texel.rgb * input.color.rgb, ext_texel.a * input.color.a * ext_cov * clip_cov);
    }
    float outer_cov = cov_box;
    float bw_raw = input.params.x;
    float bw = (bw_raw > 0.0) ? ((bw_raw >= 0.75) ? max(floor(bw_raw + 0.5), 1.0) : 1.0) : 0.0;
    float bw_alpha = (bw_raw > 0.0 && bw_raw < 0.75) ? saturate(bw_raw) : 1.0;
    float2 inner_half = max(input.half_size - float2(bw, bw), float2(0.0, 0.0));
    float inner_r = max(r - bw, 0.0);
    float inner_cov = outer_cov;
    if (bw > 0.0) {
        inner_cov = (inner_half.x > 0.0 && inner_half.y > 0.0)
            ? UnitCov(SdfBox(input.local_pos, inner_half, inner_r), aa)
            : 0.0;
    }
    float border_cov = saturate(outer_cov - inner_cov) * bw_alpha;
    float fill_cov = saturate(outer_cov - border_cov);
    float fill_a = input.color.a * fill_cov;
    float border_a = input.aux_color.a * border_cov;
    float total_a = saturate(fill_a + border_a);
    if (total_a <= 0.0001) {
        return float4(0.0, 0.0, 0.0, 0.0);
    }
    float3 lin_rgb = (input.color.rgb * input.color.rgb * fill_a + input.aux_color.rgb * input.aux_color.rgb * border_a) / total_a;
    float3 rgb = sqrt(saturate(lin_rgb));
    return float4(rgb, total_a * clip_cov);
}
"#;

/// Direct3D 11/12 HLSL Dual-Kawase / separable Gaussian `BackdropBlur` pass shader.
#[cfg(target_arch = "wasm32")]
pub const HLSL_BACKDROP_BLUR_SHADER: &str = "";

/// Direct3D 11/12 HLSL Dual-Kawase / separable Gaussian `BackdropBlur` pass shader.
#[cfg(not(target_arch = "wasm32"))]
pub const HLSL_BACKDROP_BLUR_SHADER: &str = r#"
cbuffer BlurUniforms : register(b0) {
    float2 texel_size;
    float blur_offset;
    uint pass_mode;
    float4 clip_uv;
};
Texture2D<float4> SrcTex : register(t0);
SamplerState LinearSampler : register(s0);
struct BlurPSInput {
    float4 pos : SV_POSITION;
    float2 uv : TEXCOORD0;
};
float4 BlurClipBounds() {
    float2 half_px = texel_size * 0.5;
    bool has_clip = (clip_uv.z > clip_uv.x) && (clip_uv.w > clip_uv.y);
    float2 lo = has_clip ? clamp(clip_uv.xy + half_px, float2(0.0, 0.0), float2(1.0, 1.0)) : half_px;
    float2 hi = has_clip ? clamp(clip_uv.zw - half_px, lo, float2(1.0, 1.0)) : (float2(1.0, 1.0) - half_px);
    return float4(lo, hi);
}
BlurPSInput VSBlur(uint vid : SV_VertexID) {
    static const float2 verts[3] = {
        float2(-1.0, -1.0),
        float2(3.0, -1.0),
        float2(-1.0, 3.0)
    };
    float2 p = verts[vid % 3u];
    BlurPSInput o;
    o.pos = float4(p, 0.0, 1.0);
    o.uv = float2(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}
float4 PSBlurDownsample(BlurPSInput input) : SV_TARGET {
    float4 cb = BlurClipBounds();
    float2 lo = cb.xy;
    float2 hi = cb.zw;
    float2 hp = texel_size * max(blur_offset, 0.5);
    float4 sum = SrcTex.Sample(LinearSampler, clamp(input.uv, lo, hi)) * 4.0;
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv - hp, lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + hp, lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(hp.x, -hp.y), lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv - float2(hp.x, -hp.y), lo, hi));
    return sum * 0.125;
}
float4 PSBlurUpsample(BlurPSInput input) : SV_TARGET {
    if (pass_mode == 2u) {
        return SrcTex.Sample(LinearSampler, input.uv);
    }
    float4 cb = BlurClipBounds();
    float2 lo = cb.xy;
    float2 hi = cb.zw;
    float2 hp = texel_size * max(blur_offset, 0.5);
    float4 sum = SrcTex.Sample(LinearSampler, clamp(input.uv + float2(-hp.x * 2.0, 0.0), lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(-hp.x, hp.y), lo, hi)) * 2.0;
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(0.0, hp.y * 2.0), lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(hp.x, hp.y), lo, hi)) * 2.0;
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(hp.x * 2.0, 0.0), lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(hp.x, -hp.y), lo, hi)) * 2.0;
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(0.0, -hp.y * 2.0), lo, hi));
    sum += SrcTex.Sample(LinearSampler, clamp(input.uv + float2(-hp.x, -hp.y), lo, hi)) * 2.0;
    return sum * (1.0 / 12.0);
}
"#;

/// Maximum instanced quads packed into a single GPU vertex-instance draw batch.
pub const MAX_QUADS_PER_BATCH: usize = 4096;

/// Exact packed byte stride of one legacy `#[repr(C)]` `GpuQuadInstance` (`5 * 16 + 4 * 4 = 96` bytes).
pub const GPU_QUAD_INSTANCE_BYTES: usize = 96;

/// Exact packed byte stride of one unified `#[repr(C)]` `GpuPrimitiveInstance` (`64` bytes).
pub const GPU_PRIMITIVE_INSTANCE_BYTES: usize = 64;

/// Exact packed byte stride of one `#[repr(C)]` `GpuLayerUniform` (`16` bytes).
pub const GPU_LAYER_UNIFORM_BYTES: usize = 16;

/// Exact packed byte stride of one `#[repr(C)]` `GpuBlurUniforms` (`32` bytes).
pub const GPU_BLUR_UNIFORMS_BYTES: usize = 32;

/// Dual-Kawase blur shader pass mode selecting the half-resolution downsample filter.
pub const GPU_BLUR_PASS_MODE_DOWN: u32 = 0;

/// Dual-Kawase blur shader pass mode selecting the full-resolution upsample filter.
pub const GPU_BLUR_PASS_MODE_UP: u32 = 1;

/// Dual-Kawase blur shader pass mode selecting exact 1:1 opaque offscreen-to-swapchain copy.
pub const GPU_BLUR_PASS_MODE_COPY: u32 = 2;

/// Null-terminated GLSL ES 3.0 uniform name binding the blur source sampler.
#[cfg(target_os = "linux")]
pub(crate) const GPU_BLUR_UNIFORM_TEX_CSTR: &[u8] = b"u_blur_tex\0";

/// Null-terminated GLSL ES 3.0 uniform name carrying source texel dimensions.
#[cfg(target_os = "linux")]
pub(crate) const GPU_BLUR_UNIFORM_TEXEL_CSTR: &[u8] = b"u_texel_size\0";

/// Null-terminated GLSL ES 3.0 uniform name carrying Dual-Kawase tap radius.
#[cfg(target_os = "linux")]
pub(crate) const GPU_BLUR_UNIFORM_OFFSET_CSTR: &[u8] = b"u_blur_offset\0";

/// Null-terminated GLSL ES 3.0 uniform name selecting downsample, upsample, or copy pass.
#[cfg(target_os = "linux")]
pub(crate) const GPU_BLUR_UNIFORM_MODE_CSTR: &[u8] = b"u_blur_pass_mode\0";

/// Null-terminated GLSL ES 3.0 uniform name carrying normalized active clip UV bounds.
#[cfg(target_os = "linux")]
pub(crate) const GPU_BLUR_UNIFORM_CLIP_UV_CSTR: &[u8] = b"u_clip_uv\0";

/// GLSL ES 3.0 / WebGL 2 uniform name carrying normalized active clip UV bounds.
#[cfg(target_arch = "wasm32")]
pub(crate) const GPU_BLUR_UNIFORM_CLIP_UV_STR: &str = "u_clip_uv";

/// Null-terminated dynamic GLES symbol name for `glUniform1f`.
#[cfg(target_os = "linux")]
pub(crate) const GPU_GL_SYM_UNIFORM1F: &str = "glUniform1f\0";

/// Null-terminated HLSL entry point for `HLSL_BACKDROP_BLUR_SHADER` vertex shader.
#[cfg(target_os = "windows")]
pub(crate) const GPU_HLSL_ENTRY_BLUR_VS: &str = "VSBlur\0";

/// Null-terminated HLSL entry point for `HLSL_BACKDROP_BLUR_SHADER` downsample pixel shader.
#[cfg(target_os = "windows")]
pub(crate) const GPU_HLSL_ENTRY_BLUR_DOWN_PS: &str = "PSBlurDownsample\0";

/// Null-terminated HLSL entry point for `HLSL_BACKDROP_BLUR_SHADER` upsample/copy pixel shader.
#[cfg(target_os = "windows")]
pub(crate) const GPU_HLSL_ENTRY_BLUR_UP_PS: &str = "PSBlurUpsample\0";
