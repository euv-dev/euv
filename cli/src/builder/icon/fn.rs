use super::*;

/// Decodes a standard RFC 4648 Base64 string into raw bytes.
///
/// # Arguments
///
/// - `&str` - Base64-encoded ASCII text (whitespace ignored).
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Decoded byte vector or format error.
pub fn decode_base64(input: &str) -> io::Result<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity((input.len() * 3) / 4);
    let mut quartet: [u8; 4] = [0u8; 4];
    let mut q_len: usize = 0;
    let mut pad_count: usize = 0;
    for byte_val in input.bytes() {
        if byte_val.is_ascii_whitespace() {
            continue;
        }
        if byte_val == b'=' {
            pad_count += 1;
            quartet[q_len] = 0;
            q_len += 1;
        } else {
            if pad_count > 0 {
                return Err(Error::new(ErrorKind::InvalidData, ERR_BASE64_INVALID));
            }
            let decoded: u8 = decode_base64_char(byte_val)
                .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_BASE64_INVALID))?;
            quartet[q_len] = decoded;
            q_len += 1;
        }
        if q_len == 4 {
            let triple: u32 = (u32::from(quartet[0]) << 18)
                | (u32::from(quartet[1]) << 12)
                | (u32::from(quartet[2]) << 6)
                | u32::from(quartet[3]);
            out.push(((triple >> 16) & 0xFF) as u8);
            if pad_count < 2 {
                out.push(((triple >> 8) & 0xFF) as u8);
            }
            if pad_count < 1 {
                out.push((triple & 0xFF) as u8);
            }
            q_len = 0;
            pad_count = 0;
        }
    }
    if q_len != 0 {
        return Err(Error::new(ErrorKind::InvalidData, ERR_BASE64_INVALID));
    }
    Ok(out)
}

/// Encodes raw bytes as standard RFC 4648 Base64 ASCII text.
///
/// # Arguments
///
/// - `&[u8]` - Raw byte slice.
///
/// # Returns
///
/// - `String` - Base64-encoded ASCII string.
#[must_use]
pub fn encode_base64(bytes: &[u8]) -> String {
    let mut out: String = String::with_capacity(bytes.len().div_ceil(3) * 4);
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let first: u32 = u32::from(bytes[idx]);
        let has_second: bool = idx + 1 < bytes.len();
        let has_third: bool = idx + 2 < bytes.len();
        let second: u32 = if has_second {
            u32::from(bytes[idx + 1])
        } else {
            0
        };
        let third: u32 = if has_third {
            u32::from(bytes[idx + 2])
        } else {
            0
        };
        let triple: u32 = (first << 16) | (second << 8) | third;
        out.push(BASE64_ALPHABET[((triple >> 18) & 0x3F) as usize] as char);
        out.push(BASE64_ALPHABET[((triple >> 12) & 0x3F) as usize] as char);
        if has_second {
            out.push(BASE64_ALPHABET[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if has_third {
            out.push(BASE64_ALPHABET[(triple & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        idx += 3;
    }
    out
}

/// Returns the embedded lossless `1024x1024` canonical Euv brand PNG bytes with zero network access.
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Raw `1024x1024` PNG bytes copied from `DEFAULT_BRAND_ICON_1024_PNG`.
pub fn default_brand_logo_png_bytes() -> io::Result<Vec<u8>> {
    if !DEFAULT_BRAND_ICON_1024_PNG.starts_with(&PNG_SIGNATURE) {
        return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
    }
    Ok(DEFAULT_BRAND_ICON_1024_PNG.to_vec())
}

/// Resolves source icon PNG bytes from explicit path, `EUV_APP_ICON`, or embedded `1024x1024` master.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit PNG icon path override.
///
/// # Returns
///
/// - `io::Result<Vec<u8>>` - Validated PNG byte buffer.
pub fn resolve_icon_png_bytes(custom_icon: Option<&Path>) -> io::Result<Vec<u8>> {
    if let Some(path) = custom_icon {
        let bytes: Vec<u8> = fs::read(path)?;
        if bytes.starts_with(&PNG_SIGNATURE) {
            return Ok(bytes);
        }
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("{ERR_ICON_SOURCE_INVALID}: {}", path.display()),
        ));
    }
    if let Some(env_path) = resolve_env_icon_path() {
        let bytes: Vec<u8> = fs::read(&env_path)?;
        if bytes.starts_with(&PNG_SIGNATURE) {
            return Ok(bytes);
        }
    }
    default_brand_logo_png_bytes()
}

/// Resolves and decodes the source icon into an RGBA8 raster image.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional explicit PNG icon path override.
///
/// # Returns
///
/// - `io::Result<RgbaImage>` - Decoded RGBA8 image.
pub fn resolve_icon_rgba(custom_icon: Option<&Path>) -> io::Result<RgbaImage> {
    let png_bytes: Vec<u8> = resolve_icon_png_bytes(custom_icon)?;
    decode_png_rgba(&png_bytes)
}

/// Resolves an inline `data:image/png;base64,...` URI for HTML favicons and splash screens.
///
/// # Arguments
///
/// - `Option<&Path>` - Optional custom PNG icon path override.
///
/// # Returns
///
/// - `io::Result<String>` - Self-contained crisp `192x192` luminous studio badge PNG data URI.
pub fn resolve_icon_data_uri(custom_icon: Option<&Path>) -> io::Result<String> {
    if custom_icon.is_none() && resolve_env_icon_path().is_none() {
        return Ok(DEFAULT_BRAND_LOGO_DATA_URI.to_string());
    }
    let rgba: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let badge: RgbaImage = compose_studio_badge_icon(&rgba, ICON_DATA_URI_SIZE);
    let png_bytes: Vec<u8> = encode_png_rgba(&badge);
    let encoded: String = encode_base64(&png_bytes);
    Ok(format!("{PNG_DATA_URI_PREFIX}{encoded}"))
}

/// Decodes a non-interlaced PNG image (grayscale, RGB, palette+tRNS, gray+alpha, RGBA) to `RgbaImage`.
///
/// # Arguments
///
/// - `&[u8]` - Raw PNG file bytes.
///
/// # Returns
///
/// - `io::Result<RgbaImage>` - Decoded RGBA8 pixel buffer.
pub fn decode_png_rgba(png_bytes: &[u8]) -> io::Result<RgbaImage> {
    if png_bytes.len() < 33 || !png_bytes.starts_with(&PNG_SIGNATURE) {
        return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
    }
    let mut pos: usize = PNG_SIGNATURE.len();
    let mut width: u32 = 0;
    let mut height: u32 = 0;
    let mut bit_depth: u8 = 0;
    let mut color_type: u8 = 0;
    let mut seen_ihdr: bool = false;
    let mut palette: Vec<[u8; 3]> = Vec::new();
    let mut trns: Vec<u8> = Vec::new();
    let mut idat_all: Vec<u8> = Vec::new();
    while pos + 12 <= png_bytes.len() {
        let chunk_len: usize = read_be_u32(png_bytes, pos)? as usize;
        let tag: [u8; 4] = [
            png_bytes[pos + 4],
            png_bytes[pos + 5],
            png_bytes[pos + 6],
            png_bytes[pos + 7],
        ];
        let data_start: usize = pos + 8;
        let data_end: usize = data_start
            .checked_add(chunk_len)
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
        let crc_end: usize = data_end
            .checked_add(4)
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
        let chunk_data: &[u8] = png_bytes
            .get(data_start..data_end)
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
        if crc_end > png_bytes.len() {
            return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
        }
        if tag == PNG_CHUNK_IHDR {
            if chunk_data.len() != 13 {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
            }
            width = read_be_u32(chunk_data, 0)?;
            height = read_be_u32(chunk_data, 4)?;
            bit_depth = chunk_data[8];
            color_type = chunk_data[9];
            let comp_method: u8 = chunk_data[10];
            let filter_method: u8 = chunk_data[11];
            let interlace_method: u8 = chunk_data[12];
            let supported_depth: bool = [1u8, 2, 4, 8].contains(&bit_depth);
            if width == 0
                || height == 0
                || comp_method != 0
                || filter_method != 0
                || interlace_method != 0
                || !supported_depth
            {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED));
            }
            seen_ihdr = true;
        } else if tag == PNG_CHUNK_PLTE {
            if !chunk_data.len().is_multiple_of(3) {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
            }
            palette.clear();
            let mut idx: usize = 0;
            while idx < chunk_data.len() {
                palette.push([chunk_data[idx], chunk_data[idx + 1], chunk_data[idx + 2]]);
                idx += 3;
            }
        } else if tag == PNG_CHUNK_TRNS {
            trns = chunk_data.to_vec();
        } else if tag == PNG_CHUNK_IDAT {
            idat_all.extend_from_slice(chunk_data);
        } else if tag == PNG_CHUNK_IEND {
            break;
        }
        pos = crc_end;
    }
    if !seen_ihdr || idat_all.is_empty() {
        return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
    }
    let samples_per_pixel: usize = match color_type {
        0 | 3 => 1,
        2 => 3,
        4 => 2,
        6 => 4,
        _ => return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED)),
    };
    let bits_per_pixel: usize = samples_per_pixel * usize::from(bit_depth);
    let stride: usize = (usize::try_from(width).unwrap_or(0) * bits_per_pixel).div_ceil(8);
    let filter_bpp: usize = cmp::max(1, bits_per_pixel.div_ceil(8));
    let expected_raw_len: usize = (stride + 1)
        .checked_mul(usize::try_from(height).unwrap_or(0))
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
    let raw_scanlines: Vec<u8> = zlib_decompress(&idat_all)?;
    if raw_scanlines.len() < expected_raw_len {
        return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
    }
    let mut prev_row: Vec<u8> = vec![0u8; stride];
    let mut curr_row: Vec<u8> = vec![0u8; stride];
    let mut rgba: Vec<u8> = Vec::with_capacity(
        usize::try_from(width).unwrap_or(0) * usize::try_from(height).unwrap_or(0) * 4,
    );
    let height_usize: usize = usize::try_from(height).unwrap_or(0);
    let width_usize: usize = usize::try_from(width).unwrap_or(0);
    let mut row_idx: usize = 0;
    while row_idx < height_usize {
        let row_start: usize = row_idx * (stride + 1);
        let filter_type: u8 = raw_scanlines[row_start];
        let src_row: &[u8] = &raw_scanlines[row_start + 1..row_start + 1 + stride];
        unfilter_png_scanline(filter_type, src_row, &prev_row, &mut curr_row, filter_bpp)?;
        expand_png_row_to_rgba(
            &curr_row,
            width_usize,
            bit_depth,
            color_type,
            &palette,
            &trns,
            &mut rgba,
        )?;
        prev_row.copy_from_slice(&curr_row);
        row_idx += 1;
    }
    Ok(RgbaImage::new(width, height, rgba))
}

/// Resizes an `RgbaImage` using separable two-pass linear-light premultiplied-alpha Lanczos-3 resampling.
///
/// # Arguments
///
/// - `&RgbaImage` - Source RGBA8 image.
/// - `u32` - Target width in pixels (`>= 1`).
/// - `u32` - Target height in pixels (`>= 1`).
///
/// # Returns
///
/// - `RgbaImage` - High-definition resampled RGBA8 image.
#[must_use]
pub fn resize_rgba(image: &RgbaImage, target_width: u32, target_height: u32) -> RgbaImage {
    let dst_w: u32 = cmp::max(1, target_width);
    let dst_h: u32 = cmp::max(1, target_height);
    let src_w: u32 = image.get_width();
    let src_h: u32 = image.get_height();
    if src_w == dst_w && src_h == dst_h {
        return image.clone();
    }
    let src_w_usize: usize = src_w as usize;
    let src_h_usize: usize = src_h as usize;
    let dst_w_usize: usize = dst_w as usize;
    let dst_h_usize: usize = dst_h as usize;
    let src_pixels: &[u8] = image.get_pixels();
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    let horiz_taps: Vec<(usize, Vec<f64>)> = build_lanczos3_taps(src_w_usize, dst_w_usize);
    let vert_taps: Vec<(usize, Vec<f64>)> = build_lanczos3_taps(src_h_usize, dst_h_usize);
    let mut inter: Vec<[f64; 4]> = vec![[0.0; 4]; dst_w_usize * src_h_usize];
    let mut row_linear: Vec<[f64; 4]> = vec![[0.0; 4]; src_w_usize];
    let mut sy: usize = 0;
    while sy < src_h_usize {
        let row_base: usize = sy * src_w_usize * 4;
        let mut sx: usize = 0;
        while sx < src_w_usize {
            let off: usize = row_base + sx * 4;
            let alpha: f64 = f64::from(src_pixels[off + 3]) / 255.0;
            if alpha > 0.0 {
                row_linear[sx] = [
                    srgb_lut[usize::from(src_pixels[off])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 1])] * alpha,
                    srgb_lut[usize::from(src_pixels[off + 2])] * alpha,
                    alpha,
                ];
            } else {
                row_linear[sx] = [0.0; 4];
            }
            sx += 1;
        }
        let dst_row_off: usize = sy * dst_w_usize;
        let mut dx: usize = 0;
        while dx < dst_w_usize {
            let (tap_start, weights): &(usize, Vec<f64>) = &horiz_taps[dx];
            let mut acc_r: f64 = 0.0;
            let mut acc_g: f64 = 0.0;
            let mut acc_b: f64 = 0.0;
            let mut acc_a: f64 = 0.0;
            let mut k: usize = 0;
            while k < weights.len() {
                let wt: f64 = weights[k];
                let px: [f64; 4] = row_linear[*tap_start + k];
                acc_r += px[0] * wt;
                acc_g += px[1] * wt;
                acc_b += px[2] * wt;
                acc_a += px[3] * wt;
                k += 1;
            }
            inter[dst_row_off + dx] = [acc_r, acc_g, acc_b, acc_a];
            dx += 1;
        }
        sy += 1;
    }
    let mut dst_pixels: Vec<u8> = vec![0u8; dst_w_usize * dst_h_usize * 4];
    let mut dy: usize = 0;
    while dy < dst_h_usize {
        let (tap_start, weights): &(usize, Vec<f64>) = &vert_taps[dy];
        let out_row_base: usize = dy * dst_w_usize * 4;
        let mut dx: usize = 0;
        while dx < dst_w_usize {
            let mut acc_r: f64 = 0.0;
            let mut acc_g: f64 = 0.0;
            let mut acc_b: f64 = 0.0;
            let mut acc_a: f64 = 0.0;
            let mut k: usize = 0;
            while k < weights.len() {
                let wt: f64 = weights[k];
                let px: [f64; 4] = inter[(*tap_start + k) * dst_w_usize + dx];
                acc_r += px[0] * wt;
                acc_g += px[1] * wt;
                acc_b += px[2] * wt;
                acc_a += px[3] * wt;
                k += 1;
            }
            let alpha_out: f64 = acc_a.clamp(0.0, 1.0);
            if alpha_out > LANCZOS_ALPHA_CUTOFF {
                let inv_a: f64 = 1.0 / alpha_out;
                let dst_off: usize = out_row_base + dx * 4;
                dst_pixels[dst_off] = linear_to_srgb_u8((acc_r * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 1] = linear_to_srgb_u8((acc_g * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 2] = linear_to_srgb_u8((acc_b * inv_a).clamp(0.0, 1.0));
                dst_pixels[dst_off + 3] = (alpha_out * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            dx += 1;
        }
        dy += 1;
    }
    RgbaImage::new(dst_w, dst_h, dst_pixels)
}

/// Crops an `RgbaImage` to the tight optical bounding box of its non-transparent pixels (`alpha > 8`).
///
/// # Arguments
///
/// - `&RgbaImage` - Source RGBA8 icon raster.
///
/// # Returns
///
/// - `RgbaImage` - Tightly cropped RGBA8 sub-image ready for optical centering.
#[must_use]
pub fn crop_icon_optical_bounds(source: &RgbaImage) -> RgbaImage {
    let width: u32 = source.get_width();
    let height: u32 = source.get_height();
    if width == 0 || height == 0 {
        return source.clone();
    }
    let w_usize: usize = width as usize;
    let h_usize: usize = height as usize;
    let pixels: &[u8] = source.get_pixels();
    let mut row_counts: Vec<usize> = vec![0usize; h_usize];
    let mut col_counts: Vec<usize> = vec![0usize; w_usize];
    let mut y: usize = 0;
    while y < h_usize {
        let row_base: usize = y * w_usize * 4;
        let mut x: usize = 0;
        while x < w_usize {
            if pixels[row_base + x * 4 + 3] > ICON_ALPHA_BBOX_THRESHOLD {
                row_counts[y] += 1;
                col_counts[x] += 1;
            }
            x += 1;
        }
        y += 1;
    }
    let min_edge_px: usize =
        if width >= ICON_BBOX_DENOISE_MIN_DIM && height >= ICON_BBOX_DENOISE_MIN_DIM {
            ICON_BBOX_MIN_EDGE_PIXELS
        } else {
            1
        };
    let bounds: Option<(usize, usize, usize, usize)> =
        find_axis_bounds(&row_counts, &col_counts, min_edge_px)
            .or_else(|| find_axis_bounds(&row_counts, &col_counts, 1));
    let Some((min_x, max_x, min_y, max_y)) = bounds else {
        return source.clone();
    };
    if min_x == 0 && max_x + 1 == w_usize && min_y == 0 && max_y + 1 == h_usize {
        return source.clone();
    }
    let crop_w: usize = max_x - min_x + 1;
    let crop_h: usize = max_y - min_y + 1;
    let mut cropped: Vec<u8> = vec![0u8; crop_w * crop_h * 4];
    let mut dst_y: usize = 0;
    while dst_y < crop_h {
        let src_start: usize = ((min_y + dst_y) * w_usize + min_x) * 4;
        let dst_start: usize = dst_y * crop_w * 4;
        let row_bytes: usize = crop_w * 4;
        cropped[dst_start..dst_start + row_bytes]
            .copy_from_slice(&pixels[src_start..src_start + row_bytes]);
        dst_y += 1;
    }
    RgbaImage::new(crop_w as u32, crop_h as u32, cropped)
}

/// Composites a transparent `RgbaImage` onto an opaque solid RGB backdrop in linear light.
///
/// # Arguments
///
/// - `&RgbaImage` - Source straight-alpha RGBA8 image.
/// - `[u8; 3]` - Solid opaque background RGB color (for example `ICON_STUDIO_LIGHT_BG_RGB`).
///
/// # Returns
///
/// - `RgbaImage` - Fully opaque (`alpha == 255`) composited RGBA8 image.
#[must_use]
pub fn composite_rgba_on_background(image: &RgbaImage, bg_rgb: [u8; 3]) -> RgbaImage {
    let pixels: &[u8] = image.get_pixels();
    let width: u32 = image.get_width();
    let height: u32 = image.get_height();
    let total_px: usize = (width as usize) * (height as usize);
    let mut all_opaque: bool = true;
    let mut idx: usize = 0;
    while idx < total_px {
        if pixels[idx * 4 + 3] < 255 {
            all_opaque = false;
            break;
        }
        idx += 1;
    }
    if all_opaque {
        return image.clone();
    }
    let lut: [f64; 256] = build_srgb_to_linear_lut();
    let bg_r: f64 = lut[usize::from(bg_rgb[0])];
    let bg_g: f64 = lut[usize::from(bg_rgb[1])];
    let bg_b: f64 = lut[usize::from(bg_rgb[2])];
    let mut out: Vec<u8> = vec![0u8; total_px * 4];
    let mut px_idx: usize = 0;
    while px_idx < total_px {
        let off: usize = px_idx * 4;
        let alpha_u8: u8 = pixels[off + 3];
        if alpha_u8 == 255 {
            out[off] = pixels[off];
            out[off + 1] = pixels[off + 1];
            out[off + 2] = pixels[off + 2];
            out[off + 3] = 255;
        } else if alpha_u8 == 0 {
            out[off] = bg_rgb[0];
            out[off + 1] = bg_rgb[1];
            out[off + 2] = bg_rgb[2];
            out[off + 3] = 255;
        } else {
            let a: f64 = f64::from(alpha_u8) / 255.0;
            let inv_a: f64 = 1.0 - a;
            let r_lin: f64 = lut[usize::from(pixels[off])] * a + bg_r * inv_a;
            let g_lin: f64 = lut[usize::from(pixels[off + 1])] * a + bg_g * inv_a;
            let b_lin: f64 = lut[usize::from(pixels[off + 2])] * a + bg_b * inv_a;
            out[off] = linear_to_srgb_u8(r_lin);
            out[off + 1] = linear_to_srgb_u8(g_lin);
            out[off + 2] = linear_to_srgb_u8(b_lin);
            out[off + 3] = 255;
        }
        px_idx += 1;
    }
    RgbaImage::new(width, height, out)
}

/// Composes a full-bleed opaque luminous white/pearl studio card with optical safe-zone inset centering.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels.
/// - `u32` - Maximum percentage of the square occupied by the optically centered emblem.
///
/// # Returns
///
/// - `RgbaImage` - Fully opaque (`alpha == 255`) luminous white/pearl studio icon raster.
#[must_use]
pub fn compose_studio_card_icon(source: &RgbaImage, size: u32, fill_pct: u32) -> RgbaImage {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    compose_studio_card_from_cropped(&cropped, size, fill_pct)
}

/// Composes an Apple iOS/iPadOS opaque luminous white/pearl studio icon with `70%` safe-zone centering.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels (for example `120`, `180`, `1024`).
///
/// # Returns
///
/// - `RgbaImage` - Fully opaque (`alpha == 255`) studio icon strictly clear of Apple squircle masks.
#[must_use]
pub fn compose_apple_opaque_icon(source: &RgbaImage, size: u32) -> RgbaImage {
    compose_studio_card_icon(source, size, IOS_ICON_SAFE_ZONE_PCT)
}

/// Composes a macOS Big Sur–Sequoia HIG icon featuring an `824/1024` white/pearl rounded tile, soft shadow, and `56%` centered emblem.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels (`16..1024`).
///
/// # Returns
///
/// - `RgbaImage` - Transparent-corner RGBA8 macOS HIG icon raster.
#[must_use]
pub fn compose_macos_icon(source: &RgbaImage, size: u32) -> RgbaImage {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    compose_rounded_studio_tile_from_cropped(
        &cropped,
        size,
        MACOS_ICON_TILE_RATIO,
        MACOS_ICON_CORNER_RATIO,
        MACOS_ICON_EMBLEM_PCT,
        true,
    )
}

/// Composes a crisp rounded-square luminous white/pearl studio badge for `.ico`, Linux hicolor, and Web favicons.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels (`16..512`).
///
/// # Returns
///
/// - `RgbaImage` - Transparent-corner RGBA8 rounded-square studio badge legible on Light and Dark surfaces.
#[must_use]
pub fn compose_studio_badge_icon(source: &RgbaImage, size: u32) -> RgbaImage {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    compose_rounded_studio_tile_from_cropped(
        &cropped,
        size,
        STUDIO_BADGE_TILE_RATIO,
        STUDIO_BADGE_CORNER_RATIO,
        STUDIO_BADGE_EMBLEM_PCT,
        false,
    )
}

/// Composes an Android legacy square `ic_launcher.png` on a luminous white/pearl studio card with `68%` centered emblem.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels (`48..192`).
///
/// # Returns
///
/// - `RgbaImage` - Fully opaque luminous white/pearl legacy launcher icon raster.
#[must_use]
pub fn compose_android_legacy_icon(source: &RgbaImage, size: u32) -> RgbaImage {
    compose_studio_card_icon(source, size, ANDROID_LEGACY_ICON_INSET_PCT)
}

/// Composes an Android API 26+ adaptive icon foreground layer strictly inside the `66dp` circular safe zone.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Full `108dp` adaptive foreground square pixel dimension (for example `432` for `xxxhdpi`).
///
/// # Returns
///
/// - `RgbaImage` - Transparent `layer_size x layer_size` RGBA8 foreground with zero pixels outside the `66dp` safe zone.
#[must_use]
pub fn compose_android_adaptive_foreground(source: &RgbaImage, layer_size: u32) -> RgbaImage {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    compose_android_adaptive_foreground_from_cropped(&cropped, layer_size)
}

/// Composes a circular anti-aliased Android `ic_launcher_round.png` badge on a luminous white/pearl studio disc.
///
/// # Arguments
///
/// - `&RgbaImage` - High-resolution source RGBA8 icon master.
/// - `u32` - Target square icon dimension in pixels (`48..192`).
///
/// # Returns
///
/// - `RgbaImage` - Circular RGBA8 round launcher icon with luminous white disc and transparent outer corners.
#[must_use]
pub fn compose_android_round_icon(source: &RgbaImage, size: u32) -> RgbaImage {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    compose_android_round_from_cropped(&cropped, size)
}

/// Encodes an `RgbaImage` as an 8-bit RGBA PNG using adaptive row filtering, pure-Rust zlib, and CRC-32.
///
/// # Arguments
///
/// - `&RgbaImage` - Source RGBA8 pixel buffer.
///
/// # Returns
///
/// - `Vec<u8>` - Complete standards-compliant RGBA PNG file bytes.
#[must_use]
pub fn encode_png_rgba(image: &RgbaImage) -> Vec<u8> {
    let width: u32 = image.get_width();
    let height: u32 = image.get_height();
    let stride: usize = (width as usize) * 4;
    let scanlines: Vec<u8> =
        build_adaptive_filtered_scanlines(image.get_pixels(), stride, height as usize, 4);
    encode_png_with_ihdr(width, height, 6, &scanlines)
}

/// Encodes an opaque `RgbaImage` as a 24-bit RGB PNG (zero alpha channel) for Apple AppIcon compliance.
///
/// # Arguments
///
/// - `&RgbaImage` - Source opaque RGBA8 pixel buffer.
///
/// # Returns
///
/// - `Vec<u8>` - Complete standards-compliant 24-bit RGB PNG file bytes.
#[must_use]
pub fn encode_png_rgb(image: &RgbaImage) -> Vec<u8> {
    let width: u32 = image.get_width();
    let height: u32 = image.get_height();
    let px_count: usize = (width as usize) * (height as usize);
    let src: &[u8] = image.get_pixels();
    let mut rgb: Vec<u8> = Vec::with_capacity(px_count * 3);
    let mut idx: usize = 0;
    while idx < px_count {
        let off: usize = idx * 4;
        if off + 2 < src.len() {
            rgb.push(src[off]);
            rgb.push(src[off + 1]);
            rgb.push(src[off + 2]);
        } else {
            rgb.extend_from_slice(&[0u8; 3]);
        }
        idx += 1;
    }
    let stride: usize = (width as usize) * 3;
    let scanlines: Vec<u8> = build_adaptive_filtered_scanlines(&rgb, stride, height as usize, 3);
    encode_png_with_ihdr(width, height, 2, &scanlines)
}

/// Encodes a multi-resolution Windows `.ico` container (`16, 24, 32, 48, 64, 128, 256` PNG studio badge frames).
///
/// # Arguments
///
/// - `&RgbaImage` - Source RGBA8 icon raster.
///
/// # Returns
///
/// - `Vec<u8>` - Complete Windows `.ico` file bytes.
#[must_use]
pub fn encode_ico_from_rgba(source: &RgbaImage) -> Vec<u8> {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(ICO_ICON_SIZES.len());
    for &size in ICO_ICON_SIZES.iter() {
        let badge: RgbaImage = compose_rounded_studio_tile_from_cropped(
            &cropped,
            size,
            STUDIO_BADGE_TILE_RATIO,
            STUDIO_BADGE_CORNER_RATIO,
            STUDIO_BADGE_EMBLEM_PCT,
            false,
        );
        frames.push((size, encode_png_rgba(&badge)));
    }
    let count: u16 = frames.len() as u16;
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    let mut data_offset: u32 = 6 + u32::from(count) * 16;
    for (size, png_bytes) in frames.iter() {
        let dim_byte: u8 = if *size >= 256 { 0 } else { *size as u8 };
        out.push(dim_byte);
        out.push(dim_byte);
        out.push(0u8);
        out.push(0u8);
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&(png_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&data_offset.to_le_bytes());
        data_offset += png_bytes.len() as u32;
    }
    for (_, png_bytes) in frames.into_iter() {
        out.extend_from_slice(&png_bytes);
    }
    out
}

/// Encodes a multi-resolution macOS `.icns` container with all 11 standard and Retina `@2x` HIG PNG chunks.
///
/// # Arguments
///
/// - `&RgbaImage` - Source RGBA8 icon raster.
///
/// # Returns
///
/// - `Vec<u8>` - Complete macOS `.icns` file bytes.
#[must_use]
pub fn encode_icns_from_rgba(source: &RgbaImage) -> Vec<u8> {
    let cropped: RgbaImage = crop_icon_optical_bounds(source);
    let mut png_cache: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    let mut body: Vec<u8> = Vec::new();
    for &(tag, size) in ICNS_ICON_SPECS.iter() {
        let png_bytes: &Vec<u8> = png_cache.entry(size).or_insert_with(|| {
            let mac_tile: RgbaImage = compose_rounded_studio_tile_from_cropped(
                &cropped,
                size,
                MACOS_ICON_TILE_RATIO,
                MACOS_ICON_CORNER_RATIO,
                MACOS_ICON_EMBLEM_PCT,
                true,
            );
            encode_png_rgba(&mac_tile)
        });
        let chunk_len: u32 = (8 + png_bytes.len()) as u32;
        body.extend_from_slice(&tag);
        body.extend_from_slice(&chunk_len.to_be_bytes());
        body.extend_from_slice(png_bytes);
    }
    let total_len: u32 = (8 + body.len()) as u32;
    let mut out: Vec<u8> = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&ICNS_MAGIC);
    out.extend_from_slice(&total_len.to_be_bytes());
    out.extend_from_slice(&body);
    out
}

/// Writes a square Lanczos-3 resized PNG icon of `size x size` pixels to `output_path`.
///
/// # Arguments
///
/// - `&Path` - Destination PNG file path.
/// - `u32` - Target square icon dimension in pixels.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<()>` - Write completion result.
pub fn write_icon_png(output_path: &Path, size: u32, custom_icon: Option<&Path>) -> io::Result<()> {
    if size == DEFAULT_MASTER_ICON_SIZE
        && custom_icon.is_none()
        && resolve_env_icon_path().is_none()
    {
        return write_icon_file(output_path, DEFAULT_BRAND_ICON_1024_PNG);
    }
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let resized: RgbaImage = resize_rgba(&source, size, size);
    let encoded: Vec<u8> = encode_png_rgba(&resized);
    write_icon_file(output_path, &encoded)
}

/// Writes an opaque 24-bit RGB PNG icon optically inset over `bg_rgb` (or luminous studio canvas when white).
///
/// # Arguments
///
/// - `&Path` - Destination PNG file path.
/// - `u32` - Target square icon dimension in pixels.
/// - `[u8; 3]` - Solid opaque background RGB color.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<()>` - Write completion result.
pub fn write_opaque_icon_png(
    output_path: &Path,
    size: u32,
    bg_rgb: [u8; 3],
    custom_icon: Option<&Path>,
) -> io::Result<()> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let composited: RgbaImage = if bg_rgb == ICON_STUDIO_LIGHT_BG_RGB {
        compose_apple_opaque_icon(&source, size)
    } else {
        let cropped: RgbaImage = crop_icon_optical_bounds(&source);
        let dim: u32 = cmp::max(1, size);
        let dim_usize: usize = dim as usize;
        let (scaled, off_x, off_y): (RgbaImage, usize, usize) =
            fit_cropped_icon_to_canvas(&cropped, dim, IOS_ICON_SAFE_ZONE_PCT, None);
        let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
        let mut canvas: Vec<u8> = vec![0u8; dim_usize * dim_usize * 4];
        let mut px_idx: usize = 0;
        let total_px: usize = dim_usize * dim_usize;
        while px_idx < total_px {
            let off: usize = px_idx * 4;
            canvas[off] = bg_rgb[0];
            canvas[off + 1] = bg_rgb[1];
            canvas[off + 2] = bg_rgb[2];
            canvas[off + 3] = 255;
            px_idx += 1;
        }
        composite_layer_over_canvas(&mut canvas, dim_usize, &scaled, off_x, off_y, &srgb_lut);
        RgbaImage::new(dim, dim, canvas)
    };
    let encoded: Vec<u8> = encode_png_rgb(&composited);
    write_icon_file(output_path, &encoded)
}

/// Flattens an existing PNG file onto `bg_rgb` as a 24-bit opaque RGB PNG when it contains PNG bytes.
///
/// # Arguments
///
/// - `&Path` - Path to an icon file written by a builder callback.
/// - `[u8; 3]` - Solid opaque background RGB color.
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn flatten_png_file_to_opaque_rgb(png_path: &Path, bg_rgb: [u8; 3]) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let composited: RgbaImage = composite_rgba_on_background(&decoded, bg_rgb);
    write_icon_file(png_path, &encode_png_rgb(&composited))
}

/// Re-composes an existing PNG file into an opaque 24-bit RGB luminous studio Apple AppIcon PNG.
///
/// # Arguments
///
/// - `&Path` - Path to an icon file written by a builder callback.
/// - `u32` - Target square AppIcon dimension in pixels (`120..1024`).
/// - `bool` - Whether the target uses circular watchOS safe-zone inset (`true`) or iOS/iPadOS squircle inset (`false`).
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn convert_png_file_to_apple_app_icon(
    png_path: &Path,
    size: u32,
    is_watch: bool,
) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let fill_pct: u32 = if is_watch {
        WATCHOS_ICON_SAFE_ZONE_PCT
    } else {
        IOS_ICON_SAFE_ZONE_PCT
    };
    let composed: RgbaImage = compose_studio_card_icon(&decoded, size, fill_pct);
    write_icon_file(png_path, &encode_png_rgb(&composed))
}

/// Re-composes an existing PNG file into an opaque luminous studio card PNG for ecosystem and mobile launchers.
///
/// # Arguments
///
/// - `&Path` - Path to an icon file written by a builder callback.
/// - `u32` - Target square icon dimension in pixels.
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn convert_png_file_to_studio_card_icon(png_path: &Path, size: u32) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let composed: RgbaImage = compose_apple_opaque_icon(&decoded, size);
    write_icon_file(png_path, &encode_png_rgb(&composed))
}

/// Re-composes an existing PNG file into an Android legacy square `ic_launcher.png` studio icon.
///
/// # Arguments
///
/// - `&Path` - Path to a PNG file written by an icon callback.
/// - `u32` - Target square icon dimension in pixels (`48..192`).
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn convert_png_file_to_android_legacy_icon(png_path: &Path, size: u32) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let legacy_icon: RgbaImage = compose_android_legacy_icon(&decoded, size);
    write_icon_file(png_path, &encode_png_rgba(&legacy_icon))
}

/// Re-composes an existing PNG file into an Android API 26+ safe-zone adaptive foreground PNG.
///
/// # Arguments
///
/// - `&Path` - Path to a PNG file written by an icon callback.
/// - `u32` - Target adaptive foreground square pixel dimension (`108..432`).
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn convert_png_file_to_android_adaptive_foreground(
    png_path: &Path,
    layer_size: u32,
) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let foreground: RgbaImage = compose_android_adaptive_foreground(&decoded, layer_size);
    write_icon_file(png_path, &encode_png_rgba(&foreground))
}

/// Re-composes an existing PNG file into an anti-aliased circular Android round launcher icon PNG.
///
/// # Arguments
///
/// - `&Path` - Path to a PNG file written by an icon callback.
/// - `u32` - Target round icon square pixel dimension (`48..192`).
///
/// # Returns
///
/// - `io::Result<()>` - Rewrite result (no-op for non-PNG test stubs or `1x1` fallback placeholders).
pub fn convert_png_file_to_android_round_icon(png_path: &Path, size: u32) -> io::Result<()> {
    let Some(decoded) = try_decode_non_placeholder_png(png_path)? else {
        return Ok(());
    };
    let round_icon: RgbaImage = compose_android_round_icon(&decoded, size);
    write_icon_file(png_path, &encode_png_rgba(&round_icon))
}

/// Writes a multi-resolution Windows `.ico` icon file to `output_path`.
///
/// # Arguments
///
/// - `&Path` - Destination `.ico` file path.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<()>` - Write completion result.
pub fn write_icon_ico(output_path: &Path, custom_icon: Option<&Path>) -> io::Result<()> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let encoded: Vec<u8> = encode_ico_from_rgba(&source);
    write_icon_file(output_path, &encoded)
}

/// Writes a multi-resolution macOS `.icns` icon bundle to `output_path`.
///
/// # Arguments
///
/// - `&Path` - Destination `.icns` file path.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<()>` - Write completion result.
pub fn write_icon_icns(output_path: &Path, custom_icon: Option<&Path>) -> io::Result<()> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let encoded: Vec<u8> = encode_icns_from_rgba(&source);
    write_icon_file(output_path, &encoded)
}

/// Writes all Android/Wear OS legacy, round, and API 26+ adaptive icon resources under `res_dir`.
///
/// # Arguments
///
/// - `&Path` - Android `res/` directory root.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written launcher icon PNG and XML resource paths.
pub fn write_android_mipmap_icons(
    res_dir: &Path,
    custom_icon: Option<&Path>,
) -> io::Result<Vec<PathBuf>> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let cropped: RgbaImage = crop_icon_optical_bounds(&source);
    let mut written: Vec<PathBuf> = Vec::with_capacity(
        ANDROID_MIPMAP_SPECS.len() * 2 + ANDROID_ADAPTIVE_FOREGROUND_SPECS.len() + 3,
    );
    for &(density_dir, size) in ANDROID_MIPMAP_SPECS.iter() {
        let legacy_dest: PathBuf = res_dir.join(density_dir).join(ANDROID_LAUNCHER_ICON_NAME);
        let legacy_img: RgbaImage =
            compose_studio_card_from_cropped(&cropped, size, ANDROID_LEGACY_ICON_INSET_PCT);
        write_icon_file(&legacy_dest, &encode_png_rgba(&legacy_img))?;
        written.push(legacy_dest);
        let round_dest: PathBuf = res_dir
            .join(density_dir)
            .join(ANDROID_LAUNCHER_ROUND_ICON_NAME);
        let round_img: RgbaImage = compose_android_round_from_cropped(&cropped, size);
        write_icon_file(&round_dest, &encode_png_rgba(&round_img))?;
        written.push(round_dest);
    }
    for &(density_dir, layer_size) in ANDROID_ADAPTIVE_FOREGROUND_SPECS.iter() {
        let fg_dest: PathBuf = res_dir
            .join(density_dir)
            .join(ANDROID_LAUNCHER_FOREGROUND_ICON_NAME);
        let fg_img: RgbaImage =
            compose_android_adaptive_foreground_from_cropped(&cropped, layer_size);
        write_icon_file(&fg_dest, &encode_png_rgba(&fg_img))?;
        written.push(fg_dest);
    }
    let bg_xml_path: PathBuf = res_dir
        .join(ANDROID_VALUES_DIR)
        .join(ANDROID_ADAPTIVE_BG_XML_NAME);
    write_icon_file(&bg_xml_path, ANDROID_ADAPTIVE_BG_XML_BODY.as_bytes())?;
    written.push(bg_xml_path);
    let adaptive_xml_path: PathBuf = res_dir
        .join(ANDROID_ANYDPI_V26_DIR)
        .join(ANDROID_ADAPTIVE_ICON_XML_NAME);
    write_icon_file(
        &adaptive_xml_path,
        ANDROID_ADAPTIVE_ICON_XML_BODY.as_bytes(),
    )?;
    written.push(adaptive_xml_path);
    let adaptive_round_xml_path: PathBuf = res_dir
        .join(ANDROID_ANYDPI_V26_DIR)
        .join(ANDROID_ADAPTIVE_ROUND_XML_NAME);
    write_icon_file(
        &adaptive_round_xml_path,
        ANDROID_ADAPTIVE_ICON_XML_BODY.as_bytes(),
    )?;
    written.push(adaptive_round_xml_path);
    Ok(written)
}

/// Writes all five universal iOS/iPadOS opaque `.app` bundle icon PNGs (`120, 152, 167, 180, 1024`) into `bundle_dir`.
///
/// # Arguments
///
/// - `&Path` - `.app` bundle root directory.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written bundle icon file paths.
pub fn write_ios_bundle_icons(
    bundle_dir: &Path,
    custom_icon: Option<&Path>,
) -> io::Result<Vec<PathBuf>> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let cropped: RgbaImage = crop_icon_optical_bounds(&source);
    let mut written: Vec<PathBuf> = Vec::with_capacity(IOS_BUNDLE_ICON_SPECS.len());
    for &(filename, size) in IOS_BUNDLE_ICON_SPECS.iter() {
        let dest: PathBuf = bundle_dir.join(filename);
        let composited: RgbaImage =
            compose_studio_card_from_cropped(&cropped, size, IOS_ICON_SAFE_ZONE_PCT);
        write_icon_file(&dest, &encode_png_rgb(&composited))?;
        written.push(dest);
    }
    Ok(written)
}

/// Writes Linux desktop top-level (`512`, `256`) and FreeDesktop hicolor (`32..512`) studio badge PNG icons into `out_dir`.
///
/// # Arguments
///
/// - `&Path` - Linux desktop staging output directory.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written PNG icon paths starting with top-level `euv.png`.
pub fn write_linux_desktop_icons(
    out_dir: &Path,
    custom_icon: Option<&Path>,
) -> io::Result<Vec<PathBuf>> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let cropped: RgbaImage = crop_icon_optical_bounds(&source);
    let mut png_cache: BTreeMap<u32, Vec<u8>> = BTreeMap::new();
    let mut written: Vec<PathBuf> = Vec::with_capacity(LINUX_HICOLOR_ICON_SIZES.len() + 2);
    let top_512_bytes: Vec<u8> = encode_png_rgba(&compose_rounded_studio_tile_from_cropped(
        &cropped,
        512,
        STUDIO_BADGE_TILE_RATIO,
        STUDIO_BADGE_CORNER_RATIO,
        STUDIO_BADGE_EMBLEM_PCT,
        false,
    ));
    let top_512_path: PathBuf = out_dir.join(LINUX_TOP_ICON_512_NAME);
    write_icon_file(&top_512_path, &top_512_bytes)?;
    written.push(top_512_path);
    let _: Option<Vec<u8>> = png_cache.insert(512, top_512_bytes);
    let top_256_bytes: Vec<u8> = encode_png_rgba(&compose_rounded_studio_tile_from_cropped(
        &cropped,
        256,
        STUDIO_BADGE_TILE_RATIO,
        STUDIO_BADGE_CORNER_RATIO,
        STUDIO_BADGE_EMBLEM_PCT,
        false,
    ));
    let top_256_path: PathBuf = out_dir.join(LINUX_TOP_ICON_256_NAME);
    write_icon_file(&top_256_path, &top_256_bytes)?;
    written.push(top_256_path);
    let _: Option<Vec<u8>> = png_cache.insert(256, top_256_bytes);
    for &size in LINUX_HICOLOR_ICON_SIZES.iter() {
        let png_bytes: &Vec<u8> = png_cache.entry(size).or_insert_with(|| {
            let badge: RgbaImage = compose_rounded_studio_tile_from_cropped(
                &cropped,
                size,
                STUDIO_BADGE_TILE_RATIO,
                STUDIO_BADGE_CORNER_RATIO,
                STUDIO_BADGE_EMBLEM_PCT,
                false,
            );
            encode_png_rgba(&badge)
        });
        let size_dir: String = format!("{size}x{size}");
        let dest: PathBuf = out_dir
            .join(LINUX_HICOLOR_ROOT_REL)
            .join(size_dir)
            .join(LINUX_HICOLOR_APPS_DIR)
            .join(LINUX_TOP_ICON_512_NAME);
        write_icon_file(&dest, png_bytes)?;
        written.push(dest);
    }
    Ok(written)
}

/// Writes standard Web showcase and PWA icon PNGs (`64`, `180`, `192`, `512`).
///
/// # Arguments
///
/// - `&Path` - Web output directory.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written icon file paths.
pub fn write_web_icons(out_dir: &Path, custom_icon: Option<&Path>) -> io::Result<Vec<PathBuf>> {
    write_named_png_specs(out_dir, &WEB_BUNDLE_ICON_SPECS, custom_icon)
}

/// Writes raw Web WASM artifact and PWA icons (`64`, `180`, `192`, `512`).
///
/// # Arguments
///
/// - `&Path` - Web output directory.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written icon file paths.
pub fn write_web_raw_icons(out_dir: &Path, custom_icon: Option<&Path>) -> io::Result<Vec<PathBuf>> {
    write_named_png_specs(out_dir, &WEB_RAW_ICON_SPECS, custom_icon)
}

/// Resolves an existing custom icon path from the `EUV_APP_ICON` environment variable, if set.
///
/// # Returns
///
/// - `Option<PathBuf>` - Validated file path when `EUV_APP_ICON` points to a readable file.
fn resolve_env_icon_path() -> Option<PathBuf> {
    env::var(ENV_APP_ICON)
        .ok()
        .map(|val: String| val.trim().to_string())
        .filter(|val: &String| !val.is_empty())
        .map(PathBuf::from)
        .filter(|path: &PathBuf| path.is_file())
}

/// Evaluates the Lanczos-3 reconstruction kernel at normalized offset `offset`.
///
/// # Arguments
///
/// - `f64` - Normalized sample offset relative to the kernel center.
///
/// # Returns
///
/// - `f64` - Lanczos-3 kernel weight.
fn lanczos3_weight(offset: f64) -> f64 {
    let abs_x: f64 = offset.abs();
    if abs_x < LANCZOS_EPSILON {
        return 1.0;
    }
    if abs_x >= LANCZOS_RADIUS {
        return 0.0;
    }
    let pi_x: f64 = LANCZOS_PI * abs_x;
    let pi_x_over_a: f64 = pi_x / LANCZOS_RADIUS;
    (pi_x.sin() / pi_x) * (pi_x_over_a.sin() / pi_x_over_a)
}

/// Precomputes normalized 1D Lanczos-3 tap start indices and weights mapping `src_dim` to `dst_dim`.
///
/// # Arguments
///
/// - `usize` - Source axis length in pixels (`>= 1`).
/// - `usize` - Destination axis length in pixels (`>= 1`).
///
/// # Returns
///
/// - `Vec<(usize, Vec<f64>)>` - Per-destination-pixel `(first_src_index, normalized_weights)` table.
fn build_lanczos3_taps(src_dim: usize, dst_dim: usize) -> Vec<(usize, Vec<f64>)> {
    let ratio: f64 = (src_dim as f64) / (dst_dim as f64);
    let filter_scale: f64 = ratio.max(1.0);
    let support: f64 = LANCZOS_RADIUS * filter_scale;
    let max_idx: isize = (src_dim.saturating_sub(1)) as isize;
    let mut taps: Vec<(usize, Vec<f64>)> = Vec::with_capacity(dst_dim);
    let mut dst_idx: usize = 0;
    while dst_idx < dst_dim {
        let center: f64 = ((dst_idx as f64) + 0.5) * ratio - 0.5;
        let start_i: isize = ((center - support).floor() as isize).clamp(0, max_idx);
        let end_i: isize = ((center + support).ceil() as isize).clamp(0, max_idx);
        let start_u: usize = start_i as usize;
        let end_u: usize = end_i as usize;
        let mut weights: Vec<f64> = Vec::with_capacity(end_u - start_u + 1);
        let mut weight_sum: f64 = 0.0;
        let mut src_idx: usize = start_u;
        while src_idx <= end_u {
            let wt: f64 = lanczos3_weight(((src_idx as f64) - center) / filter_scale);
            weights.push(wt);
            weight_sum += wt;
            src_idx += 1;
        }
        if weight_sum.abs() > LANCZOS_EPSILON {
            let inv_sum: f64 = 1.0 / weight_sum;
            for wt in weights.iter_mut() {
                *wt *= inv_sum;
            }
        }
        taps.push((start_u, weights));
        dst_idx += 1;
    }
    taps
}

/// Builds a 256-entry IEC 61966-2-1 sRGB-to-linear lookup table for fast resampling and compositing.
///
/// # Returns
///
/// - `[f64; 256]` - Exact linear-light radiance values for all 8-bit sRGB codes `0..=255`.
fn build_srgb_to_linear_lut() -> [f64; 256] {
    let mut lut: [f64; 256] = [0.0; 256];
    let mut idx: usize = 0;
    while idx < 256 {
        let s: f64 = (idx as f64) / 255.0;
        lut[idx] = if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        };
        idx += 1;
    }
    lut
}

/// Converts a linear-light channel value in `[0.0, 1.0]` to an 8-bit IEC 61966-2-1 sRGB byte.
///
/// # Arguments
///
/// - `f64` - Linear-light intensity value.
///
/// # Returns
///
/// - `u8` - Quantized sRGB channel byte in `0..=255`.
fn linear_to_srgb_u8(linear: f64) -> u8 {
    let clamped: f64 = linear.clamp(0.0, 1.0);
    let srgb: f64 = if clamped <= 0.003_130_8 {
        clamped * 12.92
    } else {
        1.055 * clamped.powf(1.0 / 2.4) - 0.055
    };
    (srgb * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Filters raw image rows using per-scanline adaptive None/Sub/Up/Paeth selection for compact PNGs.
///
/// # Arguments
///
/// - `&[u8]` - Tightly packed row-major pixel bytes (`stride * height`).
/// - `usize` - Bytes per unfiltered scanline.
/// - `usize` - Image height in rows.
/// - `usize` - Bytes per pixel filter stride (`3` for RGB, `4` for RGBA).
///
/// # Returns
///
/// - `Vec<u8>` - Filtered PNG scanline byte stream ready for zlib compression.
fn build_adaptive_filtered_scanlines(
    pixels: &[u8],
    stride: usize,
    height: usize,
    bpp: usize,
) -> Vec<u8> {
    let mut scanlines: Vec<u8> = Vec::with_capacity((stride + 1) * height);
    let mut prev_row: Vec<u8> = vec![0u8; stride];
    let mut curr_row: Vec<u8> = vec![0u8; stride];
    let mut sub_row: Vec<u8> = vec![0u8; stride];
    let mut up_row: Vec<u8> = vec![0u8; stride];
    let mut paeth_row: Vec<u8> = vec![0u8; stride];
    let mut row_idx: usize = 0;
    while row_idx < height {
        let start: usize = row_idx * stride;
        let end: usize = start + stride;
        if end <= pixels.len() {
            curr_row.copy_from_slice(&pixels[start..end]);
        } else {
            curr_row.fill(0u8);
        }
        let mut score_none: u64 = 0;
        let mut score_sub: u64 = 0;
        let mut score_up: u64 = 0;
        let mut score_paeth: u64 = 0;
        let mut col: usize = 0;
        while col < stride {
            let cur: u8 = curr_row[col];
            let left: u8 = if col >= bpp { curr_row[col - bpp] } else { 0 };
            let up: u8 = prev_row[col];
            let up_left: u8 = if col >= bpp { prev_row[col - bpp] } else { 0 };
            let f_sub: u8 = cur.wrapping_sub(left);
            let f_up: u8 = cur.wrapping_sub(up);
            let f_paeth: u8 = cur.wrapping_sub(paeth_predictor(left, up, up_left));
            sub_row[col] = f_sub;
            up_row[col] = f_up;
            paeth_row[col] = f_paeth;
            score_none += u64::from(signed_byte_abs(cur));
            score_sub += u64::from(signed_byte_abs(f_sub));
            score_up += u64::from(signed_byte_abs(f_up));
            score_paeth += u64::from(signed_byte_abs(f_paeth));
            col += 1;
        }
        if score_paeth <= score_none && score_paeth <= score_sub && score_paeth <= score_up {
            scanlines.push(4u8);
            scanlines.extend_from_slice(&paeth_row);
        } else if score_sub <= score_none && score_sub <= score_up {
            scanlines.push(1u8);
            scanlines.extend_from_slice(&sub_row);
        } else if score_up <= score_none {
            scanlines.push(2u8);
            scanlines.extend_from_slice(&up_row);
        } else {
            scanlines.push(0u8);
            scanlines.extend_from_slice(&curr_row);
        }
        prev_row.copy_from_slice(&curr_row);
        row_idx += 1;
    }
    scanlines
}

/// Computes the signed magnitude (`0..=128`) of a filtered PNG delta byte for adaptive filter selection.
///
/// # Arguments
///
/// - `u8` - Unsigned filtered delta byte.
///
/// # Returns
///
/// - `u8` - Distance from zero modulo 256 (`min(val, 256 - val)`).
fn signed_byte_abs(val: u8) -> u8 {
    if val < 128 {
        val
    } else {
        256u16.saturating_sub(u16::from(val)) as u8
    }
}

/// Wraps filtered PNG scanlines in zlib compression and standard `IHDR`/`IDAT`/`IEND` chunks.
///
/// # Arguments
///
/// - `u32` - Image width in pixels.
/// - `u32` - Image height in pixels.
/// - `u8` - PNG color type (`2` for RGB, `6` for RGBA).
/// - `&[u8]` - Filtered scanline bytes.
///
/// # Returns
///
/// - `Vec<u8>` - Complete PNG file bytes.
fn encode_png_with_ihdr(width: u32, height: u32, color_type: u8, scanlines: &[u8]) -> Vec<u8> {
    let compressed: Vec<u8> = zlib_compress(scanlines);
    let mut ihdr: [u8; 13] = [0u8; 13];
    ihdr[0..4].copy_from_slice(&width.to_be_bytes());
    ihdr[4..8].copy_from_slice(&height.to_be_bytes());
    ihdr[8] = 8;
    ihdr[9] = color_type;
    ihdr[10] = 0;
    ihdr[11] = 0;
    ihdr[12] = 0;
    let mut out: Vec<u8> = Vec::with_capacity(PNG_SIGNATURE.len() + compressed.len() + 64);
    out.extend_from_slice(&PNG_SIGNATURE);
    push_png_chunk(&mut out, PNG_CHUNK_IHDR, &ihdr);
    push_png_chunk(&mut out, PNG_CHUNK_IDAT, &compressed);
    push_png_chunk(&mut out, PNG_CHUNK_IEND, &[]);
    out
}

/// Writes a batch of `(filename, size_px)` Web PNG icons decoding and cropping the source image only once.
///
/// # Arguments
///
/// - `&Path` - Destination directory.
/// - `&[(&str, u32)]` - Icon filename and dimension specifications.
/// - `Option<&Path>` - Optional custom source PNG override.
///
/// # Returns
///
/// - `io::Result<Vec<PathBuf>>` - Written icon paths.
fn write_named_png_specs(
    out_dir: &Path,
    specs: &[(&str, u32)],
    custom_icon: Option<&Path>,
) -> io::Result<Vec<PathBuf>> {
    let source: RgbaImage = resolve_icon_rgba(custom_icon)?;
    let cropped: RgbaImage = crop_icon_optical_bounds(&source);
    let mut cache: BTreeMap<(u32, bool), Vec<u8>> = BTreeMap::new();
    let mut written: Vec<PathBuf> = Vec::with_capacity(specs.len());
    for &(filename, size) in specs.iter() {
        let is_opaque_card: bool = WEB_OPAQUE_CARD_ICON_NAMES.contains(&filename);
        let png_bytes: &Vec<u8> = cache.entry((size, is_opaque_card)).or_insert_with(|| {
            if is_opaque_card {
                let card: RgbaImage =
                    compose_studio_card_from_cropped(&cropped, size, IOS_ICON_SAFE_ZONE_PCT);
                encode_png_rgb(&card)
            } else {
                let badge: RgbaImage = compose_rounded_studio_tile_from_cropped(
                    &cropped,
                    size,
                    STUDIO_BADGE_TILE_RATIO,
                    STUDIO_BADGE_CORNER_RATIO,
                    STUDIO_BADGE_EMBLEM_PCT,
                    false,
                );
                encode_png_rgba(&badge)
            }
        });
        let dest: PathBuf = out_dir.join(filename);
        write_icon_file(&dest, png_bytes)?;
        written.push(dest);
    }
    Ok(written)
}

/// Decodes a PNG file unless it is a non-PNG test stub or `1x1` fallback placeholder.
///
/// # Arguments
///
/// - `&Path` - Candidate PNG file path.
///
/// # Returns
///
/// - `io::Result<Option<RgbaImage>>` - Decoded image or `None` when the file is a stub/placeholder.
fn try_decode_non_placeholder_png(png_path: &Path) -> io::Result<Option<RgbaImage>> {
    let raw: Vec<u8> = fs::read(png_path)?;
    if !raw.starts_with(&PNG_SIGNATURE) {
        return Ok(None);
    }
    let decoded: RgbaImage = decode_png_rgba(&raw)?;
    if decoded.get_width() <= 1 && decoded.get_height() <= 1 {
        return Ok(None);
    }
    Ok(Some(decoded))
}

/// Finds inclusive `(min_x, max_x, min_y, max_y)` bounds whose row/column pixel counts meet `min_count`.
///
/// # Arguments
///
/// - `&[usize]` - Visible pixel count per row.
/// - `&[usize]` - Visible pixel count per column.
/// - `usize` - Minimum visible pixel count required along the outer edges.
///
/// # Returns
///
/// - `Option<(usize, usize, usize, usize)>` - Tight inclusive bounds when non-empty.
fn find_axis_bounds(
    row_counts: &[usize],
    col_counts: &[usize],
    min_count: usize,
) -> Option<(usize, usize, usize, usize)> {
    let min_y: usize = row_counts
        .iter()
        .position(|count: &usize| *count >= min_count)?;
    let max_y: usize = row_counts
        .iter()
        .rposition(|count: &usize| *count >= min_count)?;
    let min_x: usize = col_counts
        .iter()
        .position(|count: &usize| *count >= min_count)?;
    let max_x: usize = col_counts
        .iter()
        .rposition(|count: &usize| *count >= min_count)?;
    Some((min_x, max_x, min_y, max_y))
}

/// Computes the maximum radial distance of visible pixels in `cropped` normalized by half its longest side.
///
/// # Arguments
///
/// - `&RgbaImage` - Tightly cropped RGBA8 icon artwork.
///
/// # Returns
///
/// - `f64` - Circumradius ratio (`1.0` for an inscribed circle, `~1.414` for a filled square).
fn compute_optical_circumradius_ratio(cropped: &RgbaImage) -> f64 {
    let width: usize = cropped.get_width() as usize;
    let height: usize = cropped.get_height() as usize;
    if width == 0 || height == 0 {
        return 1.0;
    }
    let half_max: f64 = (cmp::max(width, height) as f64) * 0.5;
    let cx: f64 = (width as f64) * 0.5;
    let cy: f64 = (height as f64) * 0.5;
    let pixels: &[u8] = cropped.get_pixels();
    let mut max_ratio: f64 = 0.0;
    let mut y: usize = 0;
    while y < height {
        let dy: f64 = (y as f64) + 0.5 - cy;
        let row_base: usize = y * width * 4;
        let mut x: usize = 0;
        while x < width {
            if pixels[row_base + x * 4 + 3] > ICON_ALPHA_BBOX_THRESHOLD {
                let dx: f64 = (x as f64) + 0.5 - cx;
                let ratio: f64 = dx.hypot(dy) / half_max;
                if ratio > max_ratio {
                    max_ratio = ratio;
                }
            }
            x += 1;
        }
        y += 1;
    }
    if max_ratio <= 0.0 { 1.0 } else { max_ratio }
}

/// Scales `cropped` with aspect preservation to fit within `max_fill_pct` and an optional circular radius cap.
///
/// # Arguments
///
/// - `&RgbaImage` - Tightly cropped RGBA8 icon artwork.
/// - `u32` - Destination square canvas dimension in pixels.
/// - `u32` - Upper-bound bounding-box percentage of `canvas_size`.
/// - `Option<f64>` - Optional maximum pixel radius ratio relative to `canvas_size`.
///
/// # Returns
///
/// - `(RgbaImage, usize, usize)` - Lanczos-3 resampled artwork and centered `(offset_x, offset_y)` coordinates.
fn fit_cropped_icon_to_canvas(
    cropped: &RgbaImage,
    canvas_size: u32,
    max_fill_pct: u32,
    max_radius_ratio: Option<f64>,
) -> (RgbaImage, usize, usize) {
    let dim: u32 = cmp::max(1, canvas_size);
    let crop_w: u32 = cmp::max(1, cropped.get_width());
    let crop_h: u32 = cmp::max(1, cropped.get_height());
    let mut max_side_f: f64 = f64::from(dim) * (f64::from(max_fill_pct) / 100.0);
    if let Some(radius_limit) = max_radius_ratio {
        let circum_ratio: f64 = compute_optical_circumradius_ratio(cropped);
        let radius_limited_side: f64 = (f64::from(dim) * radius_limit * 2.0) / circum_ratio;
        if radius_limited_side < max_side_f {
            max_side_f = radius_limited_side;
        }
    }
    let max_inner: u32 = cmp::max(1, cmp::min(dim, max_side_f.round() as u32));
    let (fit_w, fit_h): (u32, u32) = if crop_w >= crop_h {
        let scaled_h: u32 = cmp::max(
            1,
            ((u64::from(crop_h) * u64::from(max_inner) + u64::from(crop_w) / 2) / u64::from(crop_w))
                as u32,
        );
        (max_inner, scaled_h)
    } else {
        let scaled_w: u32 = cmp::max(
            1,
            ((u64::from(crop_w) * u64::from(max_inner) + u64::from(crop_h) / 2) / u64::from(crop_h))
                as u32,
        );
        (scaled_w, max_inner)
    };
    let scaled: RgbaImage = resize_rgba(cropped, fit_w, fit_h);
    let dim_usize: usize = dim as usize;
    let offset_x: usize = (dim_usize.saturating_sub(fit_w as usize)) / 2;
    let offset_y: usize = (dim_usize.saturating_sub(fit_h as usize)) / 2;
    (scaled, offset_x, offset_y)
}

/// Evaluates the luminous white-to-pearl studio radial backdrop RGB color at normalized coordinates.
///
/// # Arguments
///
/// - `f64` - Signed horizontal offset relative to tile width in `[-0.5, 0.5]`.
/// - `f64` - Signed vertical offset relative to tile height in `[-0.5, 0.5]`.
///
/// # Returns
///
/// - `[u8; 3]` - Luminous white/pearl RGB triple (`#FFFFFF` center blending smoothly to `#F3F6FA` edge).
fn sample_studio_light_rgb(norm_dx: f64, norm_dy: f64) -> [u8; 3] {
    let dist_norm: f64 = (norm_dx.hypot(norm_dy) / STUDIO_RADIAL_MAX_NORM).clamp(0.0, 1.0);
    let t: f64 = dist_norm * dist_norm;
    let inv_t: f64 = 1.0 - t;
    let r: u8 = (f64::from(ICON_STUDIO_LIGHT_BG_RGB[0]) * inv_t
        + f64::from(ICON_STUDIO_PEARL_EDGE_RGB[0]) * t)
        .round()
        .clamp(0.0, 255.0) as u8;
    let g: u8 = (f64::from(ICON_STUDIO_LIGHT_BG_RGB[1]) * inv_t
        + f64::from(ICON_STUDIO_PEARL_EDGE_RGB[1]) * t)
        .round()
        .clamp(0.0, 255.0) as u8;
    let b: u8 = (f64::from(ICON_STUDIO_LIGHT_BG_RGB[2]) * inv_t
        + f64::from(ICON_STUDIO_PEARL_EDGE_RGB[2]) * t)
        .round()
        .clamp(0.0, 255.0) as u8;
    [r, g, b]
}

/// Computes the exact Euclidean signed distance from `(px, py)` to a centered rounded square.
///
/// # Arguments
///
/// - `f64` - Sample X coordinate in pixels.
/// - `f64` - Sample Y coordinate in pixels.
/// - `f64` - Rounded square center X coordinate.
/// - `f64` - Rounded square center Y coordinate.
/// - `f64` - Half side length of the rounded square.
/// - `f64` - Corner radius of the rounded square.
///
/// # Returns
///
/// - `f64` - Signed pixel distance (negative inside, zero on perimeter, positive outside).
fn rounded_rect_sdf(px: f64, py: f64, cx: f64, cy: f64, half_size: f64, radius: f64) -> f64 {
    let inner: f64 = (half_size - radius).max(0.0);
    let qx: f64 = (px - cx).abs() - inner;
    let qy: f64 = (py - cy).abs() - inner;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

/// Blends the subtle neutral 1px studio hairline stroke over `base_rgb` in linear light.
///
/// # Arguments
///
/// - `[u8; 3]` - Underlying tile RGB color.
/// - `f64` - Normalized rim factor in `[0.0, 1.0]`.
/// - `&[f64; 256]` - Precomputed sRGB-to-linear lookup table.
///
/// # Returns
///
/// - `[u8; 3]` - Blended sRGB color.
fn blend_hairline_rgb(base_rgb: [u8; 3], rim_weight: f64, srgb_lut: &[f64; 256]) -> [u8; 3] {
    if rim_weight <= 0.0 {
        return base_rgb;
    }
    let a: f64 = (rim_weight * STUDIO_HAIRLINE_ALPHA).clamp(0.0, 1.0);
    let inv_a: f64 = 1.0 - a;
    let r_lin: f64 = srgb_lut[usize::from(STUDIO_HAIRLINE_RGB[0])] * a
        + srgb_lut[usize::from(base_rgb[0])] * inv_a;
    let g_lin: f64 = srgb_lut[usize::from(STUDIO_HAIRLINE_RGB[1])] * a
        + srgb_lut[usize::from(base_rgb[1])] * inv_a;
    let b_lin: f64 = srgb_lut[usize::from(STUDIO_HAIRLINE_RGB[2])] * a
        + srgb_lut[usize::from(base_rgb[2])] * inv_a;
    [
        linear_to_srgb_u8(r_lin),
        linear_to_srgb_u8(g_lin),
        linear_to_srgb_u8(b_lin),
    ]
}

/// Composites `layer` onto a square straight-alpha RGBA8 `canvas` at `(offset_x, offset_y)` in linear light.
///
/// # Arguments
///
/// - `&mut [u8]` - Destination square RGBA8 pixel buffer (`canvas_dim * canvas_dim * 4`).
/// - `usize` - Destination square canvas width and height in pixels.
/// - `&RgbaImage` - Straight-alpha foreground layer to composite.
/// - `usize` - Horizontal placement offset in pixels.
/// - `usize` - Vertical placement offset in pixels.
/// - `&[f64; 256]` - Precomputed sRGB-to-linear lookup table.
fn composite_layer_over_canvas(
    canvas: &mut [u8],
    canvas_dim: usize,
    layer: &RgbaImage,
    offset_x: usize,
    offset_y: usize,
    srgb_lut: &[f64; 256],
) {
    let layer_w: usize = layer.get_width() as usize;
    let layer_h: usize = layer.get_height() as usize;
    let src_px: &[u8] = layer.get_pixels();
    let mut ly: usize = 0;
    while ly < layer_h {
        let dst_y: usize = offset_y + ly;
        if dst_y >= canvas_dim {
            break;
        }
        let mut lx: usize = 0;
        while lx < layer_w {
            let dst_x: usize = offset_x + lx;
            if dst_x >= canvas_dim {
                break;
            }
            let src_off: usize = (ly * layer_w + lx) * 4;
            let src_a_u8: u8 = src_px[src_off + 3];
            if src_a_u8 > 0 {
                let dst_off: usize = (dst_y * canvas_dim + dst_x) * 4;
                let dst_a_u8: u8 = canvas[dst_off + 3];
                if src_a_u8 == 255 || dst_a_u8 == 0 {
                    canvas[dst_off] = src_px[src_off];
                    canvas[dst_off + 1] = src_px[src_off + 1];
                    canvas[dst_off + 2] = src_px[src_off + 2];
                    canvas[dst_off + 3] = src_a_u8;
                } else {
                    let sa: f64 = f64::from(src_a_u8) / 255.0;
                    let da: f64 = f64::from(dst_a_u8) / 255.0;
                    let out_a: f64 = sa + da * (1.0 - sa);
                    let da_wt: f64 = da * (1.0 - sa);
                    let inv_out_a: f64 = 1.0 / out_a;
                    let r_lin: f64 = (srgb_lut[usize::from(src_px[src_off])] * sa
                        + srgb_lut[usize::from(canvas[dst_off])] * da_wt)
                        * inv_out_a;
                    let g_lin: f64 = (srgb_lut[usize::from(src_px[src_off + 1])] * sa
                        + srgb_lut[usize::from(canvas[dst_off + 1])] * da_wt)
                        * inv_out_a;
                    let b_lin: f64 = (srgb_lut[usize::from(src_px[src_off + 2])] * sa
                        + srgb_lut[usize::from(canvas[dst_off + 2])] * da_wt)
                        * inv_out_a;
                    canvas[dst_off] = linear_to_srgb_u8(r_lin);
                    canvas[dst_off + 1] = linear_to_srgb_u8(g_lin);
                    canvas[dst_off + 2] = linear_to_srgb_u8(b_lin);
                    canvas[dst_off + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            lx += 1;
        }
        ly += 1;
    }
}

/// Composes a full-bleed opaque luminous white/pearl studio card from an already optically cropped icon.
///
/// # Arguments
///
/// - `&RgbaImage` - Optically cropped source RGBA8 icon artwork.
/// - `u32` - Target square icon dimension in pixels.
/// - `u32` - Percentage of the square occupied by the centered emblem.
///
/// # Returns
///
/// - `RgbaImage` - Fully opaque (`alpha == 255`) studio card raster.
fn compose_studio_card_from_cropped(cropped: &RgbaImage, size: u32, fill_pct: u32) -> RgbaImage {
    let dim: u32 = cmp::max(1, size);
    let dim_usize: usize = dim as usize;
    let dim_f: f64 = f64::from(dim);
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    let mut canvas: Vec<u8> = vec![0u8; dim_usize * dim_usize * 4];
    let mut y: usize = 0;
    while y < dim_usize {
        let ny: f64 = ((y as f64) + 0.5) / dim_f - 0.5;
        let row_base: usize = y * dim_usize * 4;
        let mut x: usize = 0;
        while x < dim_usize {
            let nx: f64 = ((x as f64) + 0.5) / dim_f - 0.5;
            let rgb: [u8; 3] = sample_studio_light_rgb(nx, ny);
            let off: usize = row_base + x * 4;
            canvas[off] = rgb[0];
            canvas[off + 1] = rgb[1];
            canvas[off + 2] = rgb[2];
            canvas[off + 3] = 255;
            x += 1;
        }
        y += 1;
    }
    let (scaled, off_x, off_y): (RgbaImage, usize, usize) =
        fit_cropped_icon_to_canvas(cropped, dim, fill_pct, None);
    composite_layer_over_canvas(&mut canvas, dim_usize, &scaled, off_x, off_y, &srgb_lut);
    RgbaImage::new(dim, dim, canvas)
}

/// Composes a rounded-square luminous white/pearl studio tile on a transparent canvas from cropped artwork.
///
/// # Arguments
///
/// - `&RgbaImage` - Optically cropped source RGBA8 icon artwork.
/// - `u32` - Target square icon dimension in pixels.
/// - `f64` - Rounded tile side length ratio relative to `size`.
/// - `f64` - Rounded corner radius ratio relative to tile side length.
/// - `u32` - Percentage of full `size` occupied by the optically centered emblem.
/// - `bool` - Whether to render a subtle neutral macOS HIG drop shadow beneath the tile.
///
/// # Returns
///
/// - `RgbaImage` - Anti-aliased RGBA8 rounded-square studio icon with transparent corners.
fn compose_rounded_studio_tile_from_cropped(
    cropped: &RgbaImage,
    size: u32,
    tile_ratio: f64,
    corner_ratio: f64,
    emblem_pct: u32,
    with_drop_shadow: bool,
) -> RgbaImage {
    let dim: u32 = cmp::max(1, size);
    let dim_usize: usize = dim as usize;
    let dim_f: f64 = f64::from(dim);
    let center: f64 = dim_f * 0.5;
    let tile_size: f64 = dim_f * tile_ratio;
    let half_tile: f64 = tile_size * 0.5;
    let corner_rad: f64 = tile_size * corner_ratio;
    let hairline_w: f64 = (dim_f / 512.0).clamp(0.75, 1.5);
    let draw_shadow: bool = with_drop_shadow && dim >= MACOS_ICON_SHADOW_MIN_DIM;
    let shadow_cy: f64 = center + dim_f * MACOS_ICON_SHADOW_OFFSET_Y_RATIO;
    let shadow_sigma: f64 = (dim_f * MACOS_ICON_SHADOW_SIGMA_RATIO).max(0.5);
    let shadow_cutoff: f64 = shadow_sigma * 3.0;
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    let shadow_r_lin: f64 = srgb_lut[usize::from(MACOS_ICON_SHADOW_RGB[0])];
    let shadow_g_lin: f64 = srgb_lut[usize::from(MACOS_ICON_SHADOW_RGB[1])];
    let shadow_b_lin: f64 = srgb_lut[usize::from(MACOS_ICON_SHADOW_RGB[2])];
    let mut canvas: Vec<u8> = vec![0u8; dim_usize * dim_usize * 4];
    let mut y: usize = 0;
    while y < dim_usize {
        let py: f64 = (y as f64) + 0.5;
        let row_base: usize = y * dim_usize * 4;
        let mut x: usize = 0;
        while x < dim_usize {
            let px: f64 = (x as f64) + 0.5;
            let sdf: f64 = rounded_rect_sdf(px, py, center, center, half_tile, corner_rad);
            let tile_cov: f64 = (0.5 - sdf).clamp(0.0, 1.0);
            let shadow_a: f64 = if draw_shadow && tile_cov < 1.0 {
                let s_sdf: f64 = rounded_rect_sdf(px, py, center, shadow_cy, half_tile, corner_rad);
                if s_sdf <= 0.0 {
                    MACOS_ICON_SHADOW_MAX_ALPHA
                } else if s_sdf < shadow_cutoff {
                    let norm_d: f64 = s_sdf / shadow_sigma;
                    let fade: f64 = ((shadow_cutoff - s_sdf) / shadow_sigma).clamp(0.0, 1.0);
                    MACOS_ICON_SHADOW_MAX_ALPHA * (-0.5 * norm_d * norm_d).exp() * fade
                } else {
                    0.0
                }
            } else {
                0.0
            };
            if tile_cov > 0.0 || shadow_a > 0.0 {
                let off: usize = row_base + x * 4;
                if tile_cov >= 1.0 {
                    let base_rgb: [u8; 3] = sample_studio_light_rgb(
                        (px - center) / tile_size,
                        (py - center) / tile_size,
                    );
                    let rim_wt: f64 = if sdf > -hairline_w {
                        ((sdf + hairline_w) / hairline_w).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let rgb: [u8; 3] = blend_hairline_rgb(base_rgb, rim_wt, &srgb_lut);
                    canvas[off] = rgb[0];
                    canvas[off + 1] = rgb[1];
                    canvas[off + 2] = rgb[2];
                    canvas[off + 3] = 255;
                } else if tile_cov <= 0.0 {
                    canvas[off] = MACOS_ICON_SHADOW_RGB[0];
                    canvas[off + 1] = MACOS_ICON_SHADOW_RGB[1];
                    canvas[off + 2] = MACOS_ICON_SHADOW_RGB[2];
                    canvas[off + 3] = (shadow_a * 255.0).round().clamp(0.0, 255.0) as u8;
                } else {
                    let base_rgb: [u8; 3] = sample_studio_light_rgb(
                        (px - center) / tile_size,
                        (py - center) / tile_size,
                    );
                    let rim_wt: f64 = ((sdf + hairline_w) / hairline_w).clamp(0.0, 1.0);
                    let tile_rgb: [u8; 3] = blend_hairline_rgb(base_rgb, rim_wt, &srgb_lut);
                    let bg_wt: f64 = shadow_a * (1.0 - tile_cov);
                    let out_a: f64 = tile_cov + bg_wt;
                    let inv_a: f64 = 1.0 / out_a;
                    let r_lin: f64 = (srgb_lut[usize::from(tile_rgb[0])] * tile_cov
                        + shadow_r_lin * bg_wt)
                        * inv_a;
                    let g_lin: f64 = (srgb_lut[usize::from(tile_rgb[1])] * tile_cov
                        + shadow_g_lin * bg_wt)
                        * inv_a;
                    let b_lin: f64 = (srgb_lut[usize::from(tile_rgb[2])] * tile_cov
                        + shadow_b_lin * bg_wt)
                        * inv_a;
                    canvas[off] = linear_to_srgb_u8(r_lin);
                    canvas[off + 1] = linear_to_srgb_u8(g_lin);
                    canvas[off + 2] = linear_to_srgb_u8(b_lin);
                    canvas[off + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
            x += 1;
        }
        y += 1;
    }
    let (scaled, off_x, off_y): (RgbaImage, usize, usize) =
        fit_cropped_icon_to_canvas(cropped, dim, emblem_pct, None);
    composite_layer_over_canvas(&mut canvas, dim_usize, &scaled, off_x, off_y, &srgb_lut);
    RgbaImage::new(dim, dim, canvas)
}

/// Composes an Android `108dp` adaptive foreground layer strictly inside the `66dp` circular safe zone.
///
/// # Arguments
///
/// - `&RgbaImage` - Optically cropped source RGBA8 icon artwork.
/// - `u32` - Full `108dp` adaptive foreground square pixel dimension.
///
/// # Returns
///
/// - `RgbaImage` - Transparent RGBA8 foreground layer with zero non-transparent pixels outside `66dp`.
fn compose_android_adaptive_foreground_from_cropped(
    cropped: &RgbaImage,
    layer_size: u32,
) -> RgbaImage {
    let dim: u32 = cmp::max(1, layer_size);
    let dim_usize: usize = dim as usize;
    let (scaled, off_x, off_y): (RgbaImage, usize, usize) = fit_cropped_icon_to_canvas(
        cropped,
        dim,
        ANDROID_ADAPTIVE_SAFE_ZONE_PCT,
        Some(ANDROID_ADAPTIVE_SAFE_RADIUS_RATIO),
    );
    let mut canvas: Vec<u8> = vec![0u8; dim_usize * dim_usize * 4];
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    composite_layer_over_canvas(&mut canvas, dim_usize, &scaled, off_x, off_y, &srgb_lut);
    let center: f64 = f64::from(dim) * 0.5;
    let safe_limit: f64 = f64::from(dim) * ANDROID_ADAPTIVE_CIRCLE_LIMIT_RATIO;
    let mut y: usize = 0;
    while y < dim_usize {
        let dy: f64 = (y as f64) + 0.5 - center;
        let row_base: usize = y * dim_usize * 4;
        let mut x: usize = 0;
        while x < dim_usize {
            let dx: f64 = (x as f64) + 0.5 - center;
            if dx.hypot(dy) > safe_limit {
                let off: usize = row_base + x * 4;
                canvas[off] = 0;
                canvas[off + 1] = 0;
                canvas[off + 2] = 0;
                canvas[off + 3] = 0;
            }
            x += 1;
        }
        y += 1;
    }
    RgbaImage::new(dim, dim, canvas)
}

/// Composes an anti-aliased circular Android round launcher icon on a luminous white/pearl studio disc.
///
/// # Arguments
///
/// - `&RgbaImage` - Optically cropped source RGBA8 icon artwork.
/// - `u32` - Target square icon dimension in pixels.
///
/// # Returns
///
/// - `RgbaImage` - Circular RGBA8 launcher icon with luminous white disc and transparent corners.
fn compose_android_round_from_cropped(cropped: &RgbaImage, size: u32) -> RgbaImage {
    let dim: u32 = cmp::max(1, size);
    let dim_usize: usize = dim as usize;
    let dim_f: f64 = f64::from(dim);
    let center: f64 = dim_f * 0.5;
    let radius: f64 = center - 0.5;
    let hairline_w: f64 = (dim_f / 512.0).clamp(0.75, 1.5);
    let srgb_lut: [f64; 256] = build_srgb_to_linear_lut();
    let mut canvas: Vec<u8> = vec![0u8; dim_usize * dim_usize * 4];
    let mut y: usize = 0;
    while y < dim_usize {
        let dy: f64 = (y as f64) + 0.5 - center;
        let row_base: usize = y * dim_usize * 4;
        let mut x: usize = 0;
        while x < dim_usize {
            let dx: f64 = (x as f64) + 0.5 - center;
            let dist: f64 = dx.hypot(dy);
            let sdf: f64 = dist - radius;
            let cov: f64 = (0.5 - sdf).clamp(0.0, 1.0);
            if cov > 0.0 {
                let base_rgb: [u8; 3] = sample_studio_light_rgb(dx / dim_f, dy / dim_f);
                let rim_wt: f64 = if sdf > -hairline_w {
                    ((sdf + hairline_w) / hairline_w).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let rgb: [u8; 3] = blend_hairline_rgb(base_rgb, rim_wt, &srgb_lut);
                let off: usize = row_base + x * 4;
                canvas[off] = rgb[0];
                canvas[off + 1] = rgb[1];
                canvas[off + 2] = rgb[2];
                canvas[off + 3] = (cov * 255.0).round().clamp(0.0, 255.0) as u8;
            }
            x += 1;
        }
        y += 1;
    }
    let (scaled, off_x, off_y): (RgbaImage, usize, usize) = fit_cropped_icon_to_canvas(
        cropped,
        dim,
        ANDROID_ROUND_INSET_PCT,
        Some(ANDROID_ROUND_MAX_RADIUS_RATIO),
    );
    composite_layer_over_canvas(&mut canvas, dim_usize, &scaled, off_x, off_y, &srgb_lut);
    RgbaImage::new(dim, dim, canvas)
}

/// Creates parent directories and writes encoded icon bytes to `output_path`.
///
/// # Arguments
///
/// - `&Path` - Destination file path.
/// - `&[u8]` - Encoded icon bytes.
///
/// # Returns
///
/// - `io::Result<()>` - Filesystem write result.
fn write_icon_file(output_path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = output_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(output_path, bytes)
}

/// Appends one PNG chunk `(length, type, data, crc32)` to `out`.
///
/// # Arguments
///
/// - `&mut Vec<u8>` - Destination PNG buffer.
/// - `[u8; 4]` - 4-byte ASCII chunk type tag.
/// - `&[u8]` - Chunk payload bytes.
fn push_png_chunk(out: &mut Vec<u8>, tag: [u8; 4], data: &[u8]) {
    let mut crc_buf: Vec<u8> = Vec::with_capacity(4 + data.len());
    crc_buf.extend_from_slice(&tag);
    crc_buf.extend_from_slice(data);
    let checksum: u32 = crc32_bytes(&crc_buf);
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&tag);
    out.extend_from_slice(data);
    out.extend_from_slice(&checksum.to_be_bytes());
}

/// Decodes a single Base64 ASCII character to its 6-bit value.
///
/// # Arguments
///
/// - `u8` - Input ASCII byte.
///
/// # Returns
///
/// - `Option<u8>` - 6-bit symbol value or `None` if invalid.
fn decode_base64_char(byte_val: u8) -> Option<u8> {
    match byte_val {
        b'A'..=b'Z' => Some(byte_val - b'A'),
        b'a'..=b'z' => Some(byte_val - b'a' + 26),
        b'0'..=b'9' => Some(byte_val - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

/// Reads a big-endian `u32` at `offset` with bounds validation.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `io::Result<u32>` - Decoded 32-bit integer.
fn read_be_u32(bytes: &[u8], offset: usize) -> io::Result<u32> {
    let slice: &[u8] = bytes
        .get(offset..offset + 4)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
    Ok(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Reverses PNG scanline filtering (None, Sub, Up, Average, Paeth) into `dst`.
///
/// # Arguments
///
/// - `u8` - PNG filter method byte (`0..=4`).
/// - `&[u8]` - Filtered scanline bytes.
/// - `&[u8]` - Previous unfiltered scanline bytes.
/// - `&mut [u8]` - Destination unfiltered scanline buffer.
/// - `usize` - Bytes-per-pixel filter stride (`>= 1`).
///
/// # Returns
///
/// - `io::Result<()>` - Error if `filter_type` is unrecognized.
fn unfilter_png_scanline(
    filter_type: u8,
    src: &[u8],
    prev: &[u8],
    dst: &mut [u8],
    bpp: usize,
) -> io::Result<()> {
    match filter_type {
        0 => dst.copy_from_slice(src),
        1 => {
            let mut idx: usize = 0;
            while idx < src.len() {
                let left: u8 = if idx >= bpp { dst[idx - bpp] } else { 0 };
                dst[idx] = src[idx].wrapping_add(left);
                idx += 1;
            }
        }
        2 => {
            let mut idx: usize = 0;
            while idx < src.len() {
                dst[idx] = src[idx].wrapping_add(prev[idx]);
                idx += 1;
            }
        }
        3 => {
            let mut idx: usize = 0;
            while idx < src.len() {
                let left: u16 = if idx >= bpp {
                    u16::from(dst[idx - bpp])
                } else {
                    0
                };
                let up: u16 = u16::from(prev[idx]);
                let avg: u8 = ((left + up) / 2) as u8;
                dst[idx] = src[idx].wrapping_add(avg);
                idx += 1;
            }
        }
        4 => {
            let mut idx: usize = 0;
            while idx < src.len() {
                let left: u8 = if idx >= bpp { dst[idx - bpp] } else { 0 };
                let up: u8 = prev[idx];
                let up_left: u8 = if idx >= bpp { prev[idx - bpp] } else { 0 };
                dst[idx] = src[idx].wrapping_add(paeth_predictor(left, up, up_left));
                idx += 1;
            }
        }
        _ => return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_FILTER)),
    }
    Ok(())
}

/// Computes the standard PNG Paeth predictor byte from left, above, and upper-left neighbors.
///
/// # Arguments
///
/// - `u8` - Left neighbor byte.
/// - `u8` - Above neighbor byte.
/// - `u8` - Upper-left neighbor byte.
///
/// # Returns
///
/// - `u8` - Selected predictor byte.
fn paeth_predictor(left: u8, up: u8, up_left: u8) -> u8 {
    let left_i: i32 = i32::from(left);
    let up_i: i32 = i32::from(up);
    let up_left_i: i32 = i32::from(up_left);
    let pred: i32 = left_i + up_i - up_left_i;
    let dist_left: i32 = (pred - left_i).abs();
    let dist_up: i32 = (pred - up_i).abs();
    let dist_up_left: i32 = (pred - up_left_i).abs();
    if dist_left <= dist_up && dist_left <= dist_up_left {
        left
    } else if dist_up <= dist_up_left {
        up
    } else {
        up_left
    }
}

/// Expands one unfiltered PNG scanline of any supported color type and bit depth into RGBA8 bytes.
///
/// # Arguments
///
/// - `&[u8]` - Unfiltered scanline bytes.
/// - `usize` - Row width in pixels.
/// - `u8` - Sample bit depth (`1`, `2`, `4`, or `8`).
/// - `u8` - PNG color type (`0`, `2`, `3`, `4`, or `6`).
/// - `&[[u8; 3]]` - Decoded `PLTE` RGB entries.
/// - `&[u8]` - Optional raw `tRNS` chunk bytes.
/// - `&mut Vec<u8>` - Destination RGBA8 accumulator.
///
/// # Returns
///
/// - `io::Result<()>` - Error if palette indices or row layout are invalid.
fn expand_png_row_to_rgba(
    row: &[u8],
    width: usize,
    bit_depth: u8,
    color_type: u8,
    palette: &[[u8; 3]],
    trns: &[u8],
    out: &mut Vec<u8>,
) -> io::Result<()> {
    match color_type {
        6 => {
            if bit_depth != 8 || row.len() < width * 4 {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED));
            }
            out.extend_from_slice(&row[..width * 4]);
        }
        2 => {
            if bit_depth != 8 || row.len() < width * 3 {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED));
            }
            let has_key: bool = trns.len() >= 6;
            let key_r: u8 = if has_key { trns[1] } else { 0 };
            let key_g: u8 = if has_key { trns[3] } else { 0 };
            let key_b: u8 = if has_key { trns[5] } else { 0 };
            let mut col: usize = 0;
            while col < width {
                let offset: usize = col * 3;
                let red: u8 = row[offset];
                let green: u8 = row[offset + 1];
                let blue: u8 = row[offset + 2];
                let alpha: u8 = if has_key && red == key_r && green == key_g && blue == key_b {
                    0
                } else {
                    255
                };
                out.extend_from_slice(&[red, green, blue, alpha]);
                col += 1;
            }
        }
        4 => {
            if bit_depth != 8 || row.len() < width * 2 {
                return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED));
            }
            let mut col: usize = 0;
            while col < width {
                let gray: u8 = row[col * 2];
                let alpha: u8 = row[col * 2 + 1];
                out.extend_from_slice(&[gray, gray, gray, alpha]);
                col += 1;
            }
        }
        3 => {
            let mut col: usize = 0;
            while col < width {
                let pal_idx: usize = usize::from(extract_packed_sample(row, col, bit_depth)?);
                let rgb: [u8; 3] = *palette
                    .get(pal_idx)
                    .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
                let alpha: u8 = trns.get(pal_idx).copied().unwrap_or(255);
                out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], alpha]);
                col += 1;
            }
        }
        0 => {
            let max_sample: u16 = (1u16 << bit_depth) - 1;
            let has_key: bool = trns.len() >= 2;
            let key_gray: u8 = if has_key { trns[1] } else { 0 };
            let mut col: usize = 0;
            while col < width {
                let raw_val: u8 = extract_packed_sample(row, col, bit_depth)?;
                let gray: u8 = if bit_depth == 8 {
                    raw_val
                } else {
                    ((u16::from(raw_val) * 255) / max_sample) as u8
                };
                let alpha: u8 = if has_key && raw_val == key_gray {
                    0
                } else {
                    255
                };
                out.extend_from_slice(&[gray, gray, gray, alpha]);
                col += 1;
            }
        }
        _ => return Err(Error::new(ErrorKind::InvalidData, ERR_PNG_UNSUPPORTED)),
    }
    Ok(())
}

/// Extracts a 1, 2, 4, or 8-bit sample at `col` from a packed PNG scanline.
///
/// # Arguments
///
/// - `&[u8]` - Unfiltered scanline bytes.
/// - `usize` - Pixel column index.
/// - `u8` - Sample bit depth (`1`, `2`, `4`, or `8`).
///
/// # Returns
///
/// - `io::Result<u8>` - Extracted unsigned sample value.
fn extract_packed_sample(row: &[u8], col: usize, bit_depth: u8) -> io::Result<u8> {
    if bit_depth == 8 {
        return row
            .get(col)
            .copied()
            .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID));
    }
    let samples_per_byte: usize = usize::from(8 / bit_depth);
    let byte_idx: usize = col / samples_per_byte;
    let sub_idx: usize = col % samples_per_byte;
    let byte_val: u8 = *row
        .get(byte_idx)
        .ok_or_else(|| Error::new(ErrorKind::InvalidData, ERR_PNG_INVALID))?;
    let shift: u8 = 8 - bit_depth * ((sub_idx as u8) + 1);
    let mask: u8 = (1u8 << bit_depth) - 1;
    Ok((byte_val >> shift) & mask)
}
