use super::*;

/// Magic-byte detection, MIME classification, and pure-Rust decoders for all cross-platform media formats.
impl MediaCodecRegistry {
    /// Checks whether `haystack` starts with `prefix` using zero-allocation ASCII case folding.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte slice.
    /// - `&[u8]` - Expected ASCII prefix bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `haystack` begins with `prefix` ignoring ASCII case.
    #[inline(always)]
    #[must_use]
    fn starts_with_ignore_ascii_case(haystack: &[u8], prefix: &[u8]) -> bool {
        haystack.len() >= prefix.len() && haystack[..prefix.len()].eq_ignore_ascii_case(prefix)
    }

    /// Checks whether `haystack` ends with `suffix` using zero-allocation ASCII case folding.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte slice.
    /// - `&[u8]` - Expected ASCII suffix bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `haystack` ends with `suffix` ignoring ASCII case.
    #[inline(always)]
    #[must_use]
    fn ends_with_ignore_ascii_case(haystack: &[u8], suffix: &[u8]) -> bool {
        haystack.len() >= suffix.len()
            && haystack[(haystack.len() - suffix.len())..].eq_ignore_ascii_case(suffix)
    }

    /// Checks whether `haystack` contains `needle` using zero-allocation ASCII case folding.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source byte slice.
    /// - `&[u8]` - Expected ASCII substring bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `needle` occurs anywhere inside `haystack` ignoring ASCII case.
    #[inline]
    #[must_use]
    fn contains_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
        if needle.is_empty() {
            return true;
        }
        if haystack.len() < needle.len() {
            return false;
        }
        haystack
            .windows(needle.len())
            .any(|win: &[u8]| win.eq_ignore_ascii_case(needle))
    }

    /// Sniffs `MediaKind` from raw payload magic bytes first, falling back to `uri` extension without heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source URI or filename.
    /// - `&[u8]` - Optional leading raw bytes.
    ///
    /// # Returns
    ///
    /// - `MediaKind` - Detected high-level media type.
    #[must_use]
    pub fn detect_media_kind(uri: &str, bytes: &[u8]) -> MediaKind {
        if bytes.starts_with(MAGIC_PDF) {
            return MediaKind::Pdf;
        }
        if bytes.starts_with(MAGIC_GIF87A) || bytes.starts_with(MAGIC_GIF89A) {
            return MediaKind::AnimatedGif;
        }
        if bytes.len() >= 12 && &bytes[0..4] == MAGIC_RIFF && &bytes[8..12] == MAGIC_WAVE {
            return MediaKind::Audio;
        }
        if bytes.len() >= 12 && &bytes[0..4] == MAGIC_RIFF && &bytes[8..12] == MAGIC_WEBP {
            return MediaKind::Image;
        }
        let is_png_or_jpg: bool =
            bytes.starts_with(MAGIC_PNG) || bytes.starts_with(&[0xFF, 0xD8, 0xFF]);
        if is_png_or_jpg || bytes.starts_with(MAGIC_BMP) {
            return MediaKind::Image;
        }
        if bytes.starts_with(MAGIC_ID3)
            || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0)
        {
            return MediaKind::Audio;
        }
        if bytes.len() >= 8 && &bytes[4..8] == MAGIC_FTYP {
            return MediaKind::Video;
        }
        if let Ok(text) = from_utf8(bytes) {
            let trimmed: &[u8] = text.trim_start().as_bytes();
            let head: &[u8] = &trimmed[..trimmed.len().min(32)];
            if Self::starts_with_ignore_ascii_case(head, TAG_SVG_OPEN.as_bytes())
                || Self::contains_ignore_ascii_case(head, TAG_SVG_SPACE)
            {
                return MediaKind::Svg;
            }
            let is_doc_or_html: bool = Self::starts_with_ignore_ascii_case(head, TAG_DOCTYPE_HTML)
                || Self::starts_with_ignore_ascii_case(head, TAG_HTML_OPEN);
            let is_art_or_div: bool = Self::starts_with_ignore_ascii_case(head, TAG_ARTICLE_OPEN)
                || Self::starts_with_ignore_ascii_case(head, TAG_DIV_OPEN);
            if is_doc_or_html || is_art_or_div {
                return MediaKind::Html;
            }
        }
        let uri_b: &[u8] = uri.as_bytes();
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_GIF.as_bytes()) {
            return MediaKind::AnimatedGif;
        }
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_LIVE_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_LIVP_BYTES)
        {
            return MediaKind::LivePhoto;
        }
        let vid_a: bool = Self::ends_with_ignore_ascii_case(uri_b, EXT_MP4_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_MOV_BYTES);
        let vid_b: bool = Self::ends_with_ignore_ascii_case(uri_b, EXT_WEBM_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_MKV_BYTES);
        if vid_a || vid_b {
            return MediaKind::Video;
        }
        let aud_a: bool = Self::ends_with_ignore_ascii_case(uri_b, EXT_WAV_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_MP3_BYTES);
        let aud_b: bool = Self::ends_with_ignore_ascii_case(uri_b, EXT_AAC_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_OGG_BYTES);
        let aud_ab: bool = aud_a || aud_b;
        if aud_ab || Self::ends_with_ignore_ascii_case(uri_b, EXT_FLAC_BYTES) {
            return MediaKind::Audio;
        }
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_PDF_BYTES) {
            return MediaKind::Pdf;
        }
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_HTML_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_HTM_BYTES)
        {
            return MediaKind::Html;
        }
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_SVG.as_bytes()) {
            return MediaKind::Svg;
        }
        MediaKind::Image
    }

    /// Detects the encoded `ImageFormat` from leading magic bytes or filename extension without heap allocations.
    ///
    /// # Arguments
    ///
    /// - `&str` - Source URI or filename.
    /// - `&[u8]` - Optional leading bytes.
    ///
    /// # Returns
    ///
    /// - `ImageFormat` - Resolved image format.
    #[must_use]
    pub fn detect_image_format(uri: &str, bytes: &[u8]) -> ImageFormat {
        if bytes.starts_with(MAGIC_PNG) {
            return ImageFormat::Png;
        }
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return ImageFormat::Jpeg;
        }
        if bytes.starts_with(MAGIC_GIF87A) || bytes.starts_with(MAGIC_GIF89A) {
            return ImageFormat::Gif;
        }
        if bytes.starts_with(MAGIC_BMP) {
            return ImageFormat::Bmp;
        }
        if bytes.len() >= 12 && &bytes[0..4] == MAGIC_RIFF && &bytes[8..12] == MAGIC_WEBP {
            return ImageFormat::WebP;
        }
        let uri_b: &[u8] = uri.as_bytes();
        if Self::ends_with_ignore_ascii_case(uri_b, EXT_JPG_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_JPEG_BYTES)
        {
            ImageFormat::Jpeg
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_WEBP_BYTES) {
            ImageFormat::WebP
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_GIF.as_bytes()) {
            ImageFormat::Gif
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_BMP_BYTES) {
            ImageFormat::Bmp
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_SVG.as_bytes()) {
            ImageFormat::Svg
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_HEIC_BYTES)
            || Self::ends_with_ignore_ascii_case(uri_b, EXT_HEIF_BYTES)
        {
            ImageFormat::Heic
        } else if Self::ends_with_ignore_ascii_case(uri_b, EXT_AVIF_BYTES) {
            ImageFormat::Avif
        } else {
            ImageFormat::Png
        }
    }

    /// Decodes an uncompressed 24-bit or 32-bit Windows BMP byte slice into an `ImageAsset`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.bmp` file bytes.
    /// - `&str` - Accessibility alt text.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded `ImageAsset` or format error message.
    pub fn decode_bmp(bytes: &[u8], alt_text: &str) -> Result<ImageAsset, String> {
        if bytes.len() < 54 || &bytes[0..2] != MAGIC_BMP {
            return Err("invalid BMP header".to_string());
        }
        let data_offset: usize =
            u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
        let width_i: i32 = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
        let height_i: i32 = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
        let bpp: u16 = u16::from_le_bytes([bytes[28], bytes[29]]);
        let compression: u32 = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);
        let bad_dims: bool = width_i <= 0 || height_i == 0;
        let bad_fmt: bool = compression != 0 || (bpp != 24 && bpp != 32);
        if bad_dims || bad_fmt {
            return Err(
                "unsupported BMP pixel layout (expected uncompressed 24/32bpp)".to_string(),
            );
        }
        let width: u32 = width_i as u32;
        let height: u32 = height_i.unsigned_abs();
        let w_usize: usize = width as usize;
        let h_usize: usize = height as usize;
        let top_down: bool = height_i < 0;
        let bytes_per_pixel: usize = (bpp / 8) as usize;
        let Some(row_raw) = w_usize
            .checked_mul(bytes_per_pixel)
            .and_then(|v: usize| v.checked_add(3))
        else {
            return Err(ERR_BMP_TRUNCATED.to_string());
        };
        let row_stride: usize = row_raw & !3;
        let Some(total_src) = row_stride.checked_mul(h_usize) else {
            return Err(ERR_BMP_TRUNCATED.to_string());
        };
        let Some(needed) = data_offset.checked_add(total_src) else {
            return Err(ERR_BMP_TRUNCATED.to_string());
        };
        if bytes.len() < needed {
            return Err(ERR_BMP_TRUNCATED.to_string());
        }
        let Some(total_bytes) = w_usize
            .checked_mul(h_usize)
            .and_then(|v: usize| v.checked_mul(4))
        else {
            return Err(ERR_BMP_TRUNCATED.to_string());
        };
        let mut rgba: Vec<u8> = Vec::with_capacity(total_bytes);
        let dst_ptr: *mut u8 = rgba.as_mut_ptr();
        let dst_row_bytes: usize = w_usize * 4;
        if bytes_per_pixel == 4 {
            let src_row_bytes: usize = w_usize * 4;
            for pos_y in 0..h_usize {
                let src_y: usize = if top_down { pos_y } else { h_usize - 1 - pos_y };
                let src_off: usize = data_offset + src_y * row_stride;
                let src_slice: &[u8] = &bytes[src_off..(src_off + src_row_bytes)];
                let dst_row_off: usize = pos_y * dst_row_bytes;
                for (pos_x, px) in src_slice.as_chunks::<4>().0.iter().enumerate() {
                    // SAFETY: `dst_row_off + x * 4 + 4 <= total_bytes <= rgba.capacity()`, `[u8; 4]` align is 1.
                    unsafe {
                        dst_ptr
                            .add(dst_row_off + pos_x * 4)
                            .cast::<[u8; 4]>()
                            .write([px[2], px[1], px[0], px[3]]);
                    }
                }
            }
        } else {
            let src_row_bytes: usize = w_usize * 3;
            for coord_y in 0..h_usize {
                let src_y: usize = if top_down {
                    coord_y
                } else {
                    h_usize - 1 - coord_y
                };
                let src_off: usize = data_offset + src_y * row_stride;
                let src_slice: &[u8] = &bytes[src_off..(src_off + src_row_bytes)];
                let dst_row_off: usize = coord_y * dst_row_bytes;
                for (coord_x, px) in src_slice.as_chunks::<3>().0.iter().enumerate() {
                    // SAFETY: `dst_row_off + x * 4 + 4 <= total_bytes <= rgba.capacity()`, `[u8; 4]` align is 1.
                    unsafe {
                        dst_ptr
                            .add(dst_row_off + coord_x * 4)
                            .cast::<[u8; 4]>()
                            .write([px[2], px[1], px[0], 255]);
                    }
                }
            }
        }
        // SAFETY: Both branches unconditionally initialize all `h_usize * w_usize * 4 == total_bytes` bytes.
        unsafe {
            rgba.set_len(total_bytes);
        }
        let meta: MediaMetadata = MediaMetadata {
            title: alt_text.to_string(),
            width,
            height,
            duration_secs: 0.0,
            page_count: 1,
            frame_count: 1,
            sample_rate_hz: 0,
            channels: 0,
            format_label: "BMP".to_string(),
        };
        Ok(ImageAsset {
            format: ImageFormat::Bmp,
            buffer: ImageBuffer::new(width, height, rgba),
            alt_text: alt_text.to_string(),
            metadata: meta,
        })
    }

    /// Decodes a real PNG byte stream into an `ImageAsset` using the pure-Rust PNG codec.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.png` file bytes.
    /// - `&str` - Accessibility alt text.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded `ImageAsset` or parse/decompression error.
    pub fn decode_png(bytes: &[u8], alt_text: &str) -> Result<ImageAsset, String> {
        let decoded: DecodedRgbaImage = decode_png_rgba(bytes)?;
        let width: u32 = decoded.get_width();
        let height: u32 = decoded.get_height();
        let meta: MediaMetadata = MediaMetadata {
            title: alt_text.to_string(),
            width,
            height,
            duration_secs: 0.0,
            page_count: 1,
            frame_count: 1,
            sample_rate_hz: 0,
            channels: 0,
            format_label: FORMAT_LABEL_PNG.to_string(),
        };
        Ok(ImageAsset {
            format: ImageFormat::Png,
            buffer: decoded.into_image_buffer(),
            alt_text: alt_text.to_string(),
            metadata: meta,
        })
    }

    /// Decodes a real Baseline JPEG byte stream into an `ImageAsset` using the pure-Rust JPEG codec.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.jpg` / `.jpeg` file bytes.
    /// - `&str` - Accessibility alt text.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded `ImageAsset` or parse/decode error.
    pub fn decode_jpeg(bytes: &[u8], alt_text: &str) -> Result<ImageAsset, String> {
        let decoded: DecodedRgbaImage = decode_jpeg_rgba(bytes)?;
        let width: u32 = decoded.get_width();
        let height: u32 = decoded.get_height();
        let meta: MediaMetadata = MediaMetadata {
            title: alt_text.to_string(),
            width,
            height,
            duration_secs: 0.0,
            page_count: 1,
            frame_count: 1,
            sample_rate_hz: 0,
            channels: 0,
            format_label: FORMAT_LABEL_JPEG.to_string(),
        };
        Ok(ImageAsset {
            format: ImageFormat::Jpeg,
            buffer: decoded.into_image_buffer(),
            alt_text: alt_text.to_string(),
            metadata: meta,
        })
    }

    /// Decodes a Google WebP Lossless (`RIFF`/`WEBP`/`VP8L`) byte stream into an `ImageAsset`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.webp` bytes.
    /// - `&str` - Accessible alternative text.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded `ImageAsset` or parse error.
    pub fn decode_webp(bytes: &[u8], alt_text: &str) -> Result<ImageAsset, String> {
        let decoded: DecodedRgbaImage = decode_webp_rgba(bytes)?;
        let width: u32 = decoded.get_width();
        let height: u32 = decoded.get_height();
        let meta: MediaMetadata = MediaMetadata {
            title: alt_text.to_string(),
            width,
            height,
            duration_secs: 0.0,
            page_count: 1,
            frame_count: 1,
            sample_rate_hz: 0,
            channels: 0,
            format_label: FORMAT_LABEL_WEBP.to_string(),
        };
        Ok(ImageAsset {
            format: ImageFormat::WebP,
            buffer: decoded.into_image_buffer(),
            alt_text: alt_text.to_string(),
            metadata: meta,
        })
    }

    /// Decodes an image byte stream automatically detecting PNG, JPEG, WebP, BMP, Radiance HDR, and OpenEXR.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw encoded image file bytes.
    /// - `&str` - Accessible alternative text.
    ///
    /// # Returns
    ///
    /// - `Result<ImageAsset, String>` - Decoded `ImageAsset` or unsupported format error.
    pub fn decode_image(bytes: &[u8], alt_text: &str) -> Result<ImageAsset, String> {
        if bytes.starts_with(MAGIC_PNG) {
            return Self::decode_png(bytes, alt_text);
        }
        if bytes.len() >= 3 && bytes[0] == 0xFF && bytes[1] == 0xD8 && bytes[2] == 0xFF {
            return Self::decode_jpeg(bytes, alt_text);
        }
        if bytes.len() >= 12 && &bytes[0..4] == MAGIC_RIFF && &bytes[8..12] == MAGIC_WEBP {
            return Self::decode_webp(bytes, alt_text);
        }
        if bytes.starts_with(MAGIC_BMP) {
            return Self::decode_bmp(bytes, alt_text);
        }
        if let Ok(decoded) = decode_raster_image_rgba(bytes) {
            let width: u32 = decoded.get_width();
            let height: u32 = decoded.get_height();
            let meta: MediaMetadata = MediaMetadata {
                title: alt_text.to_string(),
                width,
                height,
                duration_secs: 0.0,
                page_count: 1,
                frame_count: 1,
                sample_rate_hz: 0,
                channels: 0,
                format_label: FORMAT_LABEL_HDR.to_string(),
            };
            return Ok(ImageAsset {
                format: ImageFormat::Png,
                buffer: decoded.into_image_buffer(),
                alt_text: alt_text.to_string(),
                metadata: meta,
            });
        }
        Err(ERR_DECODE_IMAGE_UNSUPPORTED.to_string())
    }

    /// Decodes a real GIF87a/GIF89a byte stream using full LZW decompression, palettes, de-interlacing, transparency, and all 4 disposal methods.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.gif` file bytes.
    /// - `&str` - Asset title.
    ///
    /// # Returns
    ///
    /// - `Result<GifAnimation, String>` - Decoded multi-frame `GifAnimation` with exact source dimensions or parse/decode error.
    pub fn decode_gif(bytes: &[u8], title: &str) -> Result<GifAnimation, String> {
        Self::decode_gif_with_config(bytes, title, GifDecodeConfig::default())
    }

    /// Decodes a GIF87a/GIF89a byte stream using explicit `GifDecodeConfig` memory budgets and frame-delay compatibility settings.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.gif` file bytes.
    /// - `&str` - Asset title.
    /// - `GifDecodeConfig` - Canvas/cache byte budget and frame-delay compatibility policy.
    ///
    /// # Returns
    ///
    /// - `Result<GifAnimation, String>` - Decoded multi-frame `GifAnimation` or parse/decode error.
    pub fn decode_gif_with_config(
        bytes: &[u8],
        title: &str,
        config: GifDecodeConfig,
    ) -> Result<GifAnimation, String> {
        let decoder: GifDecoder = GifDecoder::parse_with_config(bytes, config)?;
        decoder.decode_all_animation(title)
    }

    /// Decodes a RIFF PCM WAV audio byte slice (8-bit or 16-bit) into a normalized `AudioTrack` with waveform peaks.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.wav` bytes.
    /// - `&str` - Track title.
    ///
    /// # Returns
    ///
    /// - `Result<AudioTrack, String>` - Decoded `AudioTrack` or format error.
    pub fn decode_wav(bytes: &[u8], title: &str) -> Result<AudioTrack, String> {
        let bad_riff: bool = bytes.len() < 44 || &bytes[0..4] != MAGIC_RIFF;
        if bad_riff || &bytes[8..12] != MAGIC_WAVE {
            return Err("invalid RIFF WAVE header".to_string());
        }
        let mut cursor: usize = 12;
        let mut audio_format: u16 = WAV_FORMAT_PCM;
        let mut channels: u16 = 1;
        let mut sample_rate: u32 = 44_100;
        let mut block_align: u16 = 0;
        let mut bits_per_sample: u16 = 16;
        let mut pcm_bytes: &[u8] = &[];
        while cursor + 8 <= bytes.len() {
            let chunk_id: &[u8] = &bytes[cursor..cursor + 4];
            let chunk_size: usize = u32::from_le_bytes([
                bytes[cursor + 4],
                bytes[cursor + 5],
                bytes[cursor + 6],
                bytes[cursor + 7],
            ]) as usize;
            let body_start: usize = cursor + 8;
            let body_end: usize = body_start.saturating_add(chunk_size).min(bytes.len());
            if chunk_id == MAGIC_WAV_FMT && body_end - body_start >= 16 {
                audio_format = u16::from_le_bytes([bytes[body_start], bytes[body_start + 1]]);
                channels =
                    u16::from_le_bytes([bytes[body_start + 2], bytes[body_start + 3]]).max(1);
                sample_rate = u32::from_le_bytes([
                    bytes[body_start + 4],
                    bytes[body_start + 5],
                    bytes[body_start + 6],
                    bytes[body_start + 7],
                ])
                .max(8_000);
                block_align = u16::from_le_bytes([bytes[body_start + 12], bytes[body_start + 13]]);
                bits_per_sample =
                    u16::from_le_bytes([bytes[body_start + 14], bytes[body_start + 15]]);
            } else if chunk_id == MAGIC_WAV_DATA {
                pcm_bytes = &bytes[body_start..body_end];
            }
            let padded: usize = chunk_size + (chunk_size & 1);
            cursor = body_start.saturating_add(padded);
        }
        if pcm_bytes.is_empty() {
            return Err("WAV file contained no data chunk".to_string());
        }
        let samples: Vec<f32> = match audio_format {
            WAV_FORMAT_PCM if bits_per_sample == 16 => {
                let inv_scale: f32 = 1.0 / 32_768.0;
                let chunks: &[[u8; 2]] = pcm_bytes.as_chunks::<2>().0;
                let mut out: Vec<f32> = Vec::with_capacity(chunks.len());
                for pair in chunks.iter() {
                    let source_val: i16 = i16::from_le_bytes(*pair);
                    out.push((source_val as f32) * inv_scale);
                }
                out
            }
            WAV_FORMAT_PCM if bits_per_sample == 8 => {
                let inv_scale: f32 = 1.0 / 128.0;
                let mut out: Vec<f32> = Vec::with_capacity(pcm_bytes.len());
                for blue_val in pcm_bytes.iter().copied() {
                    out.push(((blue_val as f32) - 128.0) * inv_scale);
                }
                out
            }
            WAV_FORMAT_IEEE_FLOAT if bits_per_sample == 32 => {
                let chunks: &[[u8; 4]] = pcm_bytes.as_chunks::<4>().0;
                let mut out: Vec<f32> = Vec::with_capacity(chunks.len());
                for quad in chunks.iter() {
                    let val: f32 = f32::from_le_bytes(*quad);
                    out.push(if val.is_finite() {
                        val.clamp(-1.0, 1.0)
                    } else {
                        0.0
                    });
                }
                out
            }
            WAV_FORMAT_MULAW => {
                let inv_scale: f32 = 1.0 / 32_768.0;
                let mut out: Vec<f32> = Vec::with_capacity(pcm_bytes.len());
                for byte in pcm_bytes.iter().copied() {
                    let u: u8 = !byte;
                    let sign: i32 = if (u & 0x80) != 0 { -1 } else { 1 };
                    let exponent: i32 = ((u >> 4) & 0x07) as i32;
                    let mantissa: i32 = (u & 0x0F) as i32;
                    let mag: i32 = (((mantissa << 3) + 0x84) << exponent) - 0x84;
                    out.push(((sign * mag) as f32) * inv_scale);
                }
                out
            }
            WAV_FORMAT_ALAW => {
                let inv_scale: f32 = 1.0 / 32_768.0;
                let mut out: Vec<f32> = Vec::with_capacity(pcm_bytes.len());
                for byte in pcm_bytes.iter().copied() {
                    let a: u8 = byte ^ 0x55;
                    let sign: i32 = if (a & 0x80) != 0 { 1 } else { -1 };
                    let exponent: i32 = ((a >> 4) & 0x07) as i32;
                    let mantissa: i32 = (a & 0x0F) as i32;
                    let mag: i32 = if exponent == 0 {
                        (mantissa << 4) + 8
                    } else {
                        ((mantissa << 4) + 0x108) << (exponent - 1)
                    };
                    out.push(((sign * mag) as f32) * inv_scale);
                }
                out
            }
            WAV_FORMAT_IMA_ADPCM => {
                Self::decode_ima_adpcm_blocks(pcm_bytes, channels, block_align)?
            }
            _ => {
                return Err(ERR_WAV_UNSUPPORTED.to_string());
            }
        };
        let frames_total: usize = samples.len() / (channels as usize).max(1);
        let duration_secs: f32 = (frames_total as f32) / (sample_rate as f32).max(1.0);
        let waveform_peaks: Vec<f32> = Self::compute_waveform_peaks(&samples, 48);
        Ok(AudioTrack {
            metadata: MediaMetadata {
                title: title.to_string(),
                width: 0,
                height: 0,
                duration_secs,
                page_count: 1,
                frame_count: frames_total,
                sample_rate_hz: sample_rate,
                channels,
                format_label: format!(
                    "WAV · {:.1} kHz · {}",
                    (sample_rate as f32) / 1000.0,
                    if channels == 1 { "Mono" } else { "Stereo" }
                ),
            },
            codec: AudioCodec::Wav,
            samples,
            waveform_peaks,
            state: PlaybackState::Idle,
            current_time_secs: 0.0,
            volume: 0.85,
            muted: false,
            playback_rate: 1.0,
            looping: true,
        })
    }

    /// Decodes one IMA-ADPCM 4-bit nibble updating `(predictor, step_index)` and returning normalized `f32`.
    ///
    /// # Arguments
    ///
    /// - `u8` - 4-bit IMA-ADPCM code (`0..=15`).
    /// - `&mut i32` - Mutable predictor state (`-32768..=32767`).
    /// - `&mut i32` - Mutable step-table index (`0..=88`).
    ///
    /// # Returns
    ///
    /// - `f32` - Normalized decoded audio sample in `[-1.0, 1.0]`.
    fn decode_ima_nibble(nibble: u8, predictor: &mut i32, step_index: &mut i32) -> f32 {
        let code: usize = (nibble & 0x0F) as usize;
        let step: i32 = IMA_ADPCM_STEP_TABLE[(*step_index).clamp(0, 88) as usize];
        let mut diff: i32 = step >> 3;
        if (code & 1) != 0 {
            diff += step >> 2;
        }
        if (code & 2) != 0 {
            diff += step >> 1;
        }
        if (code & 4) != 0 {
            diff += step;
        }
        if (code & 8) != 0 {
            *predictor = (*predictor - diff).clamp(-32_768, 32_767);
        } else {
            *predictor = (*predictor + diff).clamp(-32_768, 32_767);
        }
        *step_index = (*step_index + IMA_ADPCM_INDEX_TABLE[code]).clamp(0, 88);
        (*predictor as f32) / 32_768.0
    }

    /// Decodes Microsoft/DVI IMA-ADPCM (`0x0011`) WAV data blocks into interleaved normalized `f32` samples.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `data` chunk bytes.
    /// - `u16` - Channel count (`1` = mono, `2` = stereo).
    /// - `u16` - WAV block alignment in bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<f32>, String>` - Interleaved normalized `f32` PCM samples or validation error.
    fn decode_ima_adpcm_blocks(
        data: &[u8],
        channels: u16,
        block_align: u16,
    ) -> Result<Vec<f32>, String> {
        let ch: usize = (channels as usize).clamp(1, 2);
        let header_bytes: usize = ch * 4;
        let blk: usize = if (block_align as usize) >= header_bytes {
            block_align as usize
        } else {
            data.len()
        };
        if blk < header_bytes {
            return Err(ERR_WAV_UNSUPPORTED.to_string());
        }
        let mut out: Vec<f32> = Vec::with_capacity(data.len() * 2);
        let mut offset: usize = 0;
        while offset + header_bytes <= data.len() {
            let block_end: usize = (offset + blk).min(data.len());
            let mut pred: [i32; 2] = [0; 2];
            let mut step_idx: [i32; 2] = [0; 2];
            for c in 0..ch {
                let h_off: usize = offset + c * 4;
                pred[c] = i16::from_le_bytes([data[h_off], data[h_off + 1]]) as i32;
                step_idx[c] = (data[h_off + 2] as i32).clamp(0, 88);
                out.push((pred[c] as f32) / 32_768.0);
            }
            let mut pos: usize = offset + header_bytes;
            if ch == 1 {
                while pos < block_end {
                    let byte: u8 = data[pos];
                    out.push(Self::decode_ima_nibble(
                        byte & 0x0F,
                        &mut pred[0],
                        &mut step_idx[0],
                    ));
                    out.push(Self::decode_ima_nibble(
                        (byte >> 4) & 0x0F,
                        &mut pred[0],
                        &mut step_idx[0],
                    ));
                    pos += 1;
                }
            } else {
                while pos + 8 <= block_end {
                    let mut left_s: [f32; 8] = [0.0; 8];
                    let mut right_s: [f32; 8] = [0.0; 8];
                    for i in 0..4usize {
                        let lb: u8 = data[pos + i];
                        left_s[i * 2] =
                            Self::decode_ima_nibble(lb & 0x0F, &mut pred[0], &mut step_idx[0]);
                        left_s[i * 2 + 1] = Self::decode_ima_nibble(
                            (lb >> 4) & 0x0F,
                            &mut pred[0],
                            &mut step_idx[0],
                        );
                        let rb: u8 = data[pos + 4 + i];
                        right_s[i * 2] =
                            Self::decode_ima_nibble(rb & 0x0F, &mut pred[1], &mut step_idx[1]);
                        right_s[i * 2 + 1] = Self::decode_ima_nibble(
                            (rb >> 4) & 0x0F,
                            &mut pred[1],
                            &mut step_idx[1],
                        );
                    }
                    for i in 0..8usize {
                        out.push(left_s[i]);
                        out.push(right_s[i]);
                    }
                    pos += 8;
                }
            }
            offset = block_end;
        }
        Ok(out)
    }

    /// Encodes mono 16-bit PCM samples into a compressed 4:1 Microsoft/DVI IMA-ADPCM (`0x0011`) WAV byte vector.
    ///
    /// # Arguments
    ///
    /// - `&[i16]` - Input mono 16-bit PCM samples.
    /// - `u32` - Sample rate in Hertz.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Spec-compliant IMA-ADPCM RIFF/WAVE file bytes.
    #[must_use]
    pub fn encode_ima_adpcm_mono_wav(pcm_i16: &[i16], sample_rate: u32) -> Vec<u8> {
        let rate: u32 = sample_rate.max(8_000);
        if pcm_i16.is_empty() {
            return Vec::new();
        }
        let mut predictor: i32 = pcm_i16[0] as i32;
        let mut step_index: i32 = 0;
        let payload_samples: usize = pcm_i16.len().saturating_sub(1);
        let nibble_bytes: usize = payload_samples.div_ceil(2);
        let block_align: u16 = (4 + nibble_bytes).min(u16::MAX as usize) as u16;
        let mut data_chunk: Vec<u8> = Vec::with_capacity(4 + nibble_bytes);
        data_chunk.extend_from_slice(&(predictor as i16).to_le_bytes());
        data_chunk.push(step_index as u8);
        data_chunk.push(0);
        let mut idx: usize = 1;
        while idx < pcm_i16.len() {
            let mut packed: u8 = 0;
            for shift in [0u8, 4u8] {
                if idx >= pcm_i16.len() {
                    break;
                }
                let sample: i32 = pcm_i16[idx] as i32;
                let step: i32 = IMA_ADPCM_STEP_TABLE[step_index as usize];
                let mut diff: i32 = sample - predictor;
                let mut code: u8 = 0;
                if diff < 0 {
                    code = 8;
                    diff = -diff;
                }
                let mut vpdiff: i32 = step >> 3;
                if diff >= step {
                    code |= 4;
                    diff -= step;
                    vpdiff += step;
                }
                if diff >= (step >> 1) {
                    code |= 2;
                    diff -= step >> 1;
                    vpdiff += step >> 1;
                }
                if diff >= (step >> 2) {
                    code |= 1;
                    vpdiff += step >> 2;
                }
                if (code & 8) != 0 {
                    predictor = (predictor - vpdiff).clamp(-32_768, 32_767);
                } else {
                    predictor = (predictor + vpdiff).clamp(-32_768, 32_767);
                }
                step_index = (step_index + IMA_ADPCM_INDEX_TABLE[code as usize]).clamp(0, 88);
                packed |= code << shift;
                idx += 1;
            }
            data_chunk.push(packed);
        }
        let samples_per_block: u16 = pcm_i16.len().min(u16::MAX as usize) as u16;
        let data_len: u32 = data_chunk.len() as u32;
        let byte_rate: u32 = (rate / 2).max(1);
        let fmt_len: u32 = 20;
        let riff_size: u32 = 4 + (8 + fmt_len) + (8 + data_len + (data_len & 1));
        let mut out: Vec<u8> = Vec::with_capacity((riff_size + 8) as usize);
        out.extend_from_slice(MAGIC_RIFF);
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(MAGIC_WAVE);
        out.extend_from_slice(MAGIC_WAV_FMT);
        out.extend_from_slice(&fmt_len.to_le_bytes());
        out.extend_from_slice(&WAV_FORMAT_IMA_ADPCM.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&byte_rate.to_le_bytes());
        out.extend_from_slice(&block_align.to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&samples_per_block.to_le_bytes());
        out.extend_from_slice(MAGIC_WAV_DATA);
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&data_chunk);
        if (data_len & 1) == 1 {
            out.push(0);
        }
        out
    }

    /// Parses a `%PDF-1.x` byte stream extracting version, info dictionary metadata, page count, and `Tj`/`TJ` text runs.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.pdf` document bytes.
    ///
    /// # Returns
    ///
    /// - `Result<PdfDocument, String>` - Structured multi-page `PdfDocument` or format error.
    pub fn parse_pdf(bytes: &[u8]) -> Result<PdfDocument, String> {
        if bytes.len() < 8 || !bytes.starts_with(MAGIC_PDF) {
            return Err("invalid PDF signature (expected %PDF-)".to_string());
        }
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        let version: String = text
            .lines()
            .next()
            .and_then(|line: &str| line.strip_prefix(PREFIX_PDF))
            .map(|text_value: &str| text_value.trim().to_string())
            .filter(|label_str: &String| !label_str.is_empty())
            .unwrap_or_else(|| "1.7".to_string());
        let title: String = Self::extract_pdf_dict_string(&text, "/Title")
            .unwrap_or_else(|| "Untitled PDF Document".to_string());
        let author: String =
            Self::extract_pdf_dict_string(&text, "/Author").unwrap_or_else(|| "euv".to_string());
        let mut extracted_runs: Vec<String> = Vec::new();
        let raw_bytes: &[u8] = text.as_bytes();
        let mut item_index: usize = 0;
        while item_index < raw_bytes.len() {
            if raw_bytes[item_index] == BYTE_PAREN_OPEN {
                let start: usize = item_index + 1;
                let mut inner_index: usize = start;
                let mut depth: i32 = 1;
                while inner_index < raw_bytes.len() && depth > 0 {
                    if raw_bytes[inner_index] == b'\\' && inner_index + 1 < raw_bytes.len() {
                        inner_index += 2;
                        continue;
                    }
                    if raw_bytes[inner_index] == BYTE_PAREN_OPEN {
                        depth += 1;
                    } else if raw_bytes[inner_index] == BYTE_PAREN_CLOSE {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    inner_index += 1;
                }
                let tail: &str = text.get(inner_index..).unwrap_or("");
                let trimmed_tail: &str = tail.trim_start_matches(')').trim_start();
                if trimmed_tail.starts_with("Tj") || trimmed_tail.starts_with("] TJ") {
                    let run: String = text[start..inner_index]
                        .replace("\\(", "(")
                        .replace("\\)", ")")
                        .replace("\\\\", "\\")
                        .trim()
                        .to_string();
                    if !run.is_empty() {
                        extracted_runs.push(run);
                    }
                }
                item_index = inner_index.saturating_add(1);
            } else {
                item_index += 1;
            }
        }
        let declared_pages: usize = text
            .matches("/Type /Page")
            .count()
            .saturating_sub(text.matches("/Type /Pages").count())
            .max(1);
        let mut pages: Vec<PdfPage> = Vec::with_capacity(declared_pages);
        let per_page: usize = extracted_runs.len().div_ceil(declared_pages).max(1);
        for p_idx in 0..declared_pages {
            let start: usize = p_idx.saturating_mul(per_page);
            let end: usize = start.saturating_add(per_page).min(extracted_runs.len());
            let mut blocks: Vec<String> = if start < end {
                extracted_runs[start..end].to_vec()
            } else {
                Vec::new()
            };
            if blocks.is_empty() {
                blocks.push(format!(
                    "Page {} content stream parsed from PDF {version}.",
                    p_idx + 1
                ));
            }
            let page_title: String = blocks
                .first()
                .cloned()
                .unwrap_or_else(|| format!("Page {}", p_idx + 1));
            pages.push(PdfPage {
                page_number: p_idx + 1,
                width_pt: 595.0,
                height_pt: 842.0,
                title: page_title,
                text_blocks: blocks,
                preview_image: None,
            });
        }
        Ok(PdfDocument {
            title,
            author,
            version,
            pages,
            current_page: 0,
            zoom: 1.0,
        })
    }

    /// Parses raw HTML5 markup into a sanitized, zero-JS `HtmlDocument` ready for native `euv` rendering.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw HTML markup string.
    ///
    /// # Returns
    ///
    /// - `HtmlDocument` - Parsed document title, links count, and ordered `HtmlBlock` items.
    #[must_use]
    pub fn parse_html(raw: &str) -> HtmlDocument {
        let mut title: String = String::new();
        let mut blocks: Vec<HtmlBlock> = Vec::new();
        let mut links_count: usize = 0;
        let bytes: &[u8] = raw.as_bytes();
        let mut item_index: usize = 0;
        let mut current_kind: Option<HtmlNodeKind> = None;
        let mut current_href: Option<String> = None;
        let mut in_title: bool = false;
        let mut in_script_or_style: bool = false;
        let mut buf: String = String::new();
        while item_index < bytes.len() {
            if bytes[item_index] == BYTE_ANGLE_OPEN {
                let text_chunk: String = Self::decode_html_entities(buf.trim());
                buf.clear();
                if !text_chunk.is_empty() && !in_script_or_style {
                    if in_title {
                        title = text_chunk;
                    } else {
                        let kind: HtmlNodeKind = current_kind.unwrap_or(HtmlNodeKind::Paragraph);
                        if kind == HtmlNodeKind::Link {
                            links_count += 1;
                        }
                        blocks.push(HtmlBlock {
                            kind,
                            text: text_chunk,
                            href: current_href.clone(),
                            src: None,
                        });
                    }
                }
                let Some(close_rel) = raw[item_index..].find('>') else {
                    break;
                };
                let tag_inner: &str = raw[item_index + 1..item_index + close_rel].trim();
                let tag_b: &[u8] = tag_inner.as_bytes();
                if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_SCRIPT)
                    || Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_STYLE)
                {
                    in_script_or_style = true;
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_CLOSE_SCRIPT)
                    || Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_CLOSE_STYLE)
                {
                    in_script_or_style = false;
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_TITLE) {
                    in_title = true;
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_CLOSE_TITLE) {
                    in_title = false;
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_HR) {
                    blocks.push(HtmlBlock {
                        kind: HtmlNodeKind::HorizontalRule,
                        text: String::new(),
                        href: None,
                        src: None,
                    });
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_IMG) {
                    let src_val: Option<String> = Self::extract_html_attr(tag_inner, "src");
                    let alt_val: String = Self::extract_html_attr(tag_inner, "alt")
                        .unwrap_or_else(|| "Embedded Image".to_string());
                    blocks.push(HtmlBlock {
                        kind: HtmlNodeKind::Image,
                        text: alt_val,
                        href: None,
                        src: src_val,
                    });
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_H1) {
                    current_kind = Some(HtmlNodeKind::Heading(1));
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_H2) {
                    current_kind = Some(HtmlNodeKind::Heading(2));
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_H3) {
                    current_kind = Some(HtmlNodeKind::Heading(3));
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_BLOCKQUOTE) {
                    current_kind = Some(HtmlNodeKind::Blockquote);
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_PRE)
                    || Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_CODE)
                {
                    current_kind = Some(HtmlNodeKind::CodeBlock);
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_LI) {
                    current_kind = Some(HtmlNodeKind::ListItem);
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_A_SPACE)
                    || tag_b.eq_ignore_ascii_case(HTML_TAG_A)
                {
                    current_kind = Some(HtmlNodeKind::Link);
                    current_href = Self::extract_html_attr(tag_inner, "href");
                } else if Self::starts_with_ignore_ascii_case(tag_b, HTML_TAG_P_SPACE)
                    || tag_b.eq_ignore_ascii_case(HTML_TAG_P)
                {
                    current_kind = Some(HtmlNodeKind::Paragraph);
                } else if tag_b.starts_with(HTML_TAG_CLOSE_PREFIX) {
                    current_kind = None;
                    current_href = None;
                }
                item_index += close_rel + 1;
            } else {
                let ch: char = raw[item_index..].chars().next().unwrap_or(' ');
                buf.push(ch);
                item_index += ch.len_utf8();
            }
        }
        let trailing: String = Self::decode_html_entities(buf.trim());
        if !trailing.is_empty() && !in_script_or_style {
            blocks.push(HtmlBlock {
                kind: current_kind.unwrap_or(HtmlNodeKind::Paragraph),
                text: trailing,
                href: current_href,
                src: None,
            });
        }
        if title.is_empty() {
            title = blocks
                .iter()
                .find(|blue_val: &&HtmlBlock| {
                    matches!(blue_val.get_kind(), HtmlNodeKind::Heading(_))
                })
                .map(|byte_val: &HtmlBlock| byte_val.get_text().clone())
                .unwrap_or_else(|| "HTML Document".to_string());
        }
        HtmlDocument {
            title,
            raw_html: raw.to_string(),
            blocks,
            links_count,
        }
    }

    /// Parses an SVG document (`<svg>`, `<rect>`, `<circle>`, `<line>`) and rasterizes it into an `ImageBuffer`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw SVG XML source.
    /// - `u32` - Target rasterization width in pixels.
    /// - `u32` - Target rasterization height in pixels.
    /// - `f32` - Display scale factor.
    ///
    /// # Returns
    ///
    /// - `Result<SvgDocument, String>` - Parsed and rasterized `SvgDocument` or error.
    pub fn parse_and_rasterize_svg_scaled(
        raw_svg: &str,
        logical_width: u32,
        logical_height: u32,
        scale_factor: f32,
    ) -> Result<SvgDocument, String> {
        let clamped_scale: f32 = if scale_factor.is_finite() {
            scale_factor.clamp(1.0, 4.0)
        } else {
            1.0
        };
        let scaled_width: u32 = ((logical_width.max(1) as f32) * clamped_scale).round() as u32;
        let scaled_height: u32 = ((logical_height.max(1) as f32) * clamped_scale).round() as u32;
        Self::parse_and_rasterize_svg(raw_svg, scaled_width, scaled_height)
    }

    /// Parses and rasterizes a subset of vector SVG tags into an RGBA `SvgDocument` up to `2048x2048` physical pixels.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw SVG XML string.
    /// - `u32` - Target raster width in physical pixels.
    /// - `u32` - Target raster height in physical pixels.
    ///
    /// # Returns
    ///
    /// - `Result<SvgDocument, String>` - Parsed and rasterized `SvgDocument` or error.
    pub fn parse_and_rasterize_svg(
        raw_svg: &str,
        out_w: u32,
        out_h: u32,
    ) -> Result<SvgDocument, String> {
        if !raw_svg.contains(TAG_SVG_OPEN) {
            return Err("invalid SVG document (missing <svg> root)".to_string());
        }
        let width_val: u32 = out_w.clamp(16, 2048);
        let height_val: u32 = out_h.clamp(16, 2048);
        let mut vb_w: f32 = width_val as f32;
        let mut vb_h: f32 = height_val as f32;
        if let Some(vb_str) = Self::extract_html_attr(raw_svg, "viewBox") {
            let nums: Vec<f32> = vb_str
                .split_whitespace()
                .filter_map(|text_value: &str| text_value.parse::<f32>().ok())
                .collect();
            if nums.len() >= 4 {
                vb_w = nums[2].max(1.0);
                vb_h = nums[3].max(1.0);
            }
        }
        let scale_x: f32 = (width_val as f32) / vb_w;
        let scale_y: f32 = (height_val as f32) / vb_h;
        let mut pixels: Vec<u8> = vec![0; (width_val as usize) * (height_val as usize) * 4];
        let mut primitive_count: usize = 0;
        let mut cursor: usize = 0;
        while let Some(open_rel) = raw_svg[cursor..].find('<') {
            let start: usize = cursor + open_rel;
            let Some(close_rel) = raw_svg[start..].find('>') else {
                break;
            };
            let tag: &str = raw_svg[start + 1..start + close_rel].trim();
            cursor = start + close_rel + 1;
            if tag.starts_with("rect") {
                let pos_x: f32 = Self::attr_f32(tag, "x", 0.0) * scale_x;
                let pos_y: f32 = Self::attr_f32(tag, "y", 0.0) * scale_y;
                let rw: f32 = Self::attr_f32(tag, "width", vb_w) * scale_x;
                let rh: f32 = Self::attr_f32(tag, "height", vb_h) * scale_y;
                let col: Color = Self::parse_hex_color(
                    Self::extract_html_attr(tag, "fill")
                        .as_deref()
                        .unwrap_or("#0F172A"),
                );
                Self::fill_rect_rgba(
                    &mut pixels,
                    width_val,
                    height_val,
                    Rect::new(pos_x, pos_y, rw, rh),
                    col,
                );
                primitive_count += 1;
            } else if tag.starts_with("circle") {
                let cx: f32 = Self::attr_f32(tag, "cx", vb_w * 0.5) * scale_x;
                let cy: f32 = Self::attr_f32(tag, "cy", vb_h * 0.5) * scale_y;
                let red_val: f32 = Self::attr_f32(tag, "r", 16.0) * scale_x.min(scale_y);
                let col: Color = Self::parse_hex_color(
                    Self::extract_html_attr(tag, "fill")
                        .as_deref()
                        .unwrap_or("#38BDF8"),
                );
                Self::fill_circle_rgba(&mut pixels, width_val, height_val, cx, cy, red_val, col);
                primitive_count += 1;
            } else if tag.starts_with("line") {
                let x1: f32 = Self::attr_f32(tag, "x1", 0.0) * scale_x;
                let y1: f32 = Self::attr_f32(tag, "y1", 0.0) * scale_y;
                let x2: f32 = Self::attr_f32(tag, "x2", vb_w) * scale_x;
                let y2: f32 = Self::attr_f32(tag, "y2", vb_h) * scale_y;
                let stroke_width_px: f32 =
                    (Self::attr_f32(tag, "stroke-width", 1.0) * scale_x.min(scale_y)).max(1.0);
                let col: Color = Self::parse_hex_color(
                    Self::extract_html_attr(tag, "stroke")
                        .as_deref()
                        .unwrap_or("#FFFFFF"),
                );
                Self::draw_line_thick_rgba(
                    &mut pixels,
                    width_val,
                    height_val,
                    Point::new(x1, y1),
                    Point::new(x2, y2),
                    stroke_width_px,
                    col,
                );
                primitive_count += 1;
            }
        }
        Ok(SvgDocument {
            view_box_width: vb_w,
            view_box_height: vb_h,
            raw_svg: raw_svg.to_string(),
            rasterized: ImageBuffer::new(width_val, height_val, pixels),
            primitive_count,
        })
    }

    /// Computes normalized RMS waveform bar peaks (`0.08..=1.0`) from PCM samples.
    ///
    /// # Arguments
    ///
    /// - `&[f32]` - Input PCM samples.
    /// - `usize` - Number of output bars.
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - Normalized bar peak heights.
    #[must_use]
    pub fn compute_waveform_peaks(samples: &[f32], bars: usize) -> Vec<f32> {
        let count: usize = bars.max(8);
        if samples.is_empty() {
            return vec![0.25; count];
        }
        let step: usize = (samples.len() / count).max(1);
        let mut peaks: Vec<f32> = Vec::with_capacity(count);
        for item_index in 0..count {
            let start: usize = (item_index * step).min(samples.len());
            let end: usize = (start + step).min(samples.len());
            let mut sum_sq: f32 = 0.0;
            let len: usize = end.saturating_sub(start).max(1);
            for source_val in &samples[start..end] {
                sum_sq += (*source_val) * (*source_val);
            }
            let rms: f32 = (sum_sq / (len as f32)).sqrt();
            peaks.push((rms * 1.45).clamp(0.10, 1.0));
        }
        peaks
    }

    /// Synthesizes a clean multi-band gradient + orbiting geometric emblem frame for sample GIF/Video/LIVE buffers.
    ///
    /// # Arguments
    ///
    /// - `u32` - Frame width in pixels.
    /// - `u32` - Frame height in pixels.
    /// - `Color` - Base background tone.
    /// - `Color` - Primary accent tone.
    /// - `usize` - Animation frame index.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Rendered RGBA8 bitmap frame.
    #[must_use]
    pub fn synthesize_frame(
        width: u32,
        height: u32,
        bg: Color,
        accent: Color,
        frame_idx: usize,
    ) -> ImageBuffer {
        let width_val: u32 = width.max(16);
        let height_val: u32 = height.max(16);
        let mut pixels: Vec<u8> = vec![0; (width_val as usize) * (height_val as usize) * 4];
        let phase: f32 = (frame_idx as f32) * 0.55;
        let orb_x: f32 = (width_val as f32) * (0.5 + 0.28 * phase.cos());
        let orb_y: f32 = (height_val as f32) * (0.48 + 0.18 * (phase * 1.3).sin());
        let orb_r: f32 = (width_val.min(height_val) as f32) * 0.22;
        let bg_r: f32 = bg.get_red() as f32;
        let bg_g: f32 = bg.get_green() as f32;
        let bg_b: f32 = bg.get_blue() as f32;
        let ac_r: f32 = accent.get_red() as f32;
        let ac_g: f32 = accent.get_green() as f32;
        let ac_b: f32 = accent.get_blue() as f32;
        for pos_y in 0..height_val {
            let fy: f32 = pos_y as f32;
            let item_val: f32 = fy / (height_val as f32);
            let row: usize = (pos_y as usize) * (width_val as usize) * 4;
            for pos_x in 0..width_val {
                let fx: f32 = pos_x as f32;
                let tex_u: f32 = fx / (width_val as f32);
                let dx: f32 = fx - orb_x;
                let dy: f32 = fy - orb_y;
                let dist: f32 = (dx * dx + dy * dy).sqrt();
                let glow: f32 = (1.0 - (dist / (orb_r * 2.2)).clamp(0.0, 1.0)).powf(2.0);
                let horizon: f32 = if item_val > 0.68 {
                    (item_val - 0.68) * 1.4
                } else {
                    0.0
                };
                let wave: f32 = ((tex_u * 8.0 + phase).sin() * 0.5 + 0.5) * horizon;
                let mix: f32 = (glow * 0.85 + wave * 0.45 + item_val * 0.18).clamp(0.0, 1.0);
                let idx: usize = row + (pos_x as usize) * 4;
                pixels[idx] = (bg_r + (ac_r - bg_r) * mix).clamp(0.0, 255.0) as u8;
                pixels[idx + 1] = (bg_g + (ac_g - bg_g) * mix).clamp(0.0, 255.0) as u8;
                pixels[idx + 2] = (bg_b + (ac_b - bg_b) * mix).clamp(0.0, 255.0) as u8;
                pixels[idx + 3] = 255;
            }
        }
        ImageBuffer::new(width_val, height_val, pixels)
    }

    /// Extracts a PDF Info dictionary parenthesized value such as `/Title (Hello)`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Decoded PDF ASCII text.
    /// - `&str` - Dictionary key prefix (e.g. `"/Title"`).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Extracted string value if present.
    #[must_use]
    fn extract_pdf_dict_string(text: &str, key: &str) -> Option<String> {
        let pos: usize = text.find(key)?;
        let rest: &str = text.get(pos + key.len()..)?.trim_start();
        let after_open: &str = rest.strip_prefix('(')?;
        let close: usize = after_open.find(')')?;
        let val: String = after_open[..close].trim().to_string();
        if val.is_empty() { None } else { Some(val) }
    }

    /// Extracts an HTML/XML quoted attribute value (`attr="value"` or `attr='value'`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Tag inner source slice.
    /// - `&str` - Attribute name.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Unquoted attribute value if present.
    #[must_use]
    fn extract_html_attr(tag: &str, attr: &str) -> Option<String> {
        let needle_dq: String = format!("{attr}=\"");
        if let Some(pos) = tag.find(&needle_dq) {
            let rest: &str = &tag[pos + needle_dq.len()..];
            let end: usize = rest.find('"')?;
            return Some(rest[..end].to_string());
        }
        let needle_sq: String = format!("{attr}='");
        if let Some(pos) = tag.find(&needle_sq) {
            let rest: &str = &tag[pos + needle_sq.len()..];
            let end: usize = rest.find('\'')?;
            return Some(rest[..end].to_string());
        }
        None
    }

    /// Parses a numeric SVG attribute with fallback default.
    ///
    /// # Arguments
    ///
    /// - `&str` - Tag inner string.
    /// - `&str` - Attribute name.
    /// - `f32` - Default fallback scalar.
    ///
    /// # Returns
    ///
    /// - `f32` - Parsed value or default.
    #[must_use]
    fn attr_f32(tag: &str, attr: &str, default: f32) -> f32 {
        Self::extract_html_attr(tag, attr)
            .and_then(|text_value: String| text_value.trim_end_matches("px").parse::<f32>().ok())
            .unwrap_or(default)
    }

    /// Decodes standard HTML character entities into UTF-8 text.
    ///
    /// # Arguments
    ///
    /// - `&str` - Input text slice.
    ///
    /// # Returns
    ///
    /// - `String` - Decoded string.
    #[must_use]
    fn decode_html_entities(text_value: &str) -> String {
        text_value
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&#39;", "'")
            .replace("&nbsp;", " ")
    }

    /// Parses a `#RRGGBB` hex color string with safe fallback.
    ///
    /// # Arguments
    ///
    /// - `&str` - Hex color text.
    ///
    /// # Returns
    ///
    /// - `Color` - Parsed RGBA color.
    #[must_use]
    fn parse_hex_color(raw: &str) -> Color {
        let trimmed: &str = raw.trim().trim_start_matches('#');
        if trimmed.len() == 6
            && let Ok(val) = u32::from_str_radix(trimmed, 16)
        {
            return Color::hex(val);
        }
        Color::hex(0x38BDF8)
    }

    /// Rasterizes a solid axis-aligned rectangle into `pixels`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination RGBA8 buffer.
    /// - `u32` - Buffer width.
    /// - `u32` - Buffer height.
    /// - `Rect` - Rectangle bounds in pixel coordinates.
    /// - `Color` - Fill color.
    fn fill_rect_rgba(
        pixels: &mut [u8],
        width_val: u32,
        height_val: u32,
        rect: Rect,
        color: Color,
    ) {
        let x0: u32 = (rect.get_x().floor().max(0.0) as u32).min(width_val);
        let y0: u32 = (rect.get_y().floor().max(0.0) as u32).min(height_val);
        let x1: u32 = (rect.right().ceil().max(0.0) as u32).min(width_val);
        let y1: u32 = (rect.bottom().ceil().max(0.0) as u32).min(height_val);
        let rgba: [u8; 4] = color.to_rgba_bytes();
        for py in y0..y1 {
            let row: usize = (py as usize) * (width_val as usize) * 4;
            for px in x0..x1 {
                let idx: usize = row + (px as usize) * 4;
                pixels[idx..idx + 4].copy_from_slice(&rgba);
            }
        }
    }

    /// Rasterizes a filled circle into `pixels`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination RGBA8 buffer.
    /// - `u32` - Buffer width.
    /// - `u32` - Buffer height.
    /// - `f32` - Center X coordinate.
    /// - `f32` - Center Y coordinate.
    /// - `f32` - Circle radius.
    /// - `Color` - Fill color.
    fn fill_circle_rgba(
        pixels: &mut [u8],
        width_val: u32,
        height_val: u32,
        cx: f32,
        cy: f32,
        red_val: f32,
        color: Color,
    ) {
        let pad: f32 = red_val + 1.5;
        let x0: u32 = ((cx - pad).floor().max(0.0) as u32).min(width_val);
        let y0: u32 = ((cy - pad).floor().max(0.0) as u32).min(height_val);
        let x1: u32 = ((cx + pad).ceil().max(0.0) as u32).min(width_val);
        let y1: u32 = ((cy + pad).ceil().max(0.0) as u32).min(height_val);
        let rgba: [u8; 4] = color.to_rgba_bytes();
        let src_a: f32 = (rgba[3] as f32) / 255.0;
        for py in y0..y1 {
            let dy: f32 = (py as f32) + 0.5 - cy;
            let row: usize = (py as usize) * (width_val as usize) * 4;
            for px in x0..x1 {
                let dx: f32 = (px as f32) + 0.5 - cx;
                let dist: f32 = (dx * dx + dy * dy).sqrt();
                let cov: f32 = (red_val + 0.5 - dist).clamp(0.0, 1.0) * src_a;
                if cov <= 0.0 {
                    continue;
                }
                let idx: usize = row + (px as usize) * 4;
                if cov >= 0.999 {
                    pixels[idx..idx + 4].copy_from_slice(&rgba);
                } else {
                    let inv: f32 = 1.0 - cov;
                    pixels[idx] =
                        ((rgba[0] as f32) * cov + (pixels[idx] as f32) * inv).round() as u8;
                    pixels[idx + 1] =
                        ((rgba[1] as f32) * cov + (pixels[idx + 1] as f32) * inv).round() as u8;
                    pixels[idx + 2] =
                        ((rgba[2] as f32) * cov + (pixels[idx + 2] as f32) * inv).round() as u8;
                    pixels[idx + 3] = 255;
                }
            }
        }
    }

    /// Rasterizes a straight line segment into `pixels` using uniform sampling.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Destination RGBA8 buffer.
    /// - `u32` - Buffer width.
    /// - `u32` - Buffer height.
    /// - `Point` - Segment start point.
    /// - `Point` - Segment end point.
    /// - `f32` - Stroke width in physical pixels.
    /// - `Color` - Stroke color.
    fn draw_line_thick_rgba(
        pixels: &mut [u8],
        width_px: u32,
        height_px: u32,
        from_point: Point,
        to_point: Point,
        stroke_width_px: f32,
        color: Color,
    ) {
        let delta_x: f32 = to_point.get_x() - from_point.get_x();
        let delta_y: f32 = to_point.get_y() - from_point.get_y();
        let step_count: usize = (delta_x.abs().max(delta_y.abs()).ceil() as usize).max(1);
        let rgba_bytes: [u8; 4] = color.to_rgba_bytes();
        let half_radius: i32 = ((stroke_width_px * 0.5).floor() as i32).max(0);
        for step_index in 0..=step_count {
            let ratio: f32 = (step_index as f32) / (step_count as f32);
            let center_x: i32 = (from_point.get_x() + delta_x * ratio).round() as i32;
            let center_y: i32 = (from_point.get_y() + delta_y * ratio).round() as i32;
            for offset_y in -half_radius..=half_radius {
                for offset_x in -half_radius..=half_radius {
                    let pixel_x: i32 = center_x + offset_x;
                    let pixel_y: i32 = center_y + offset_y;
                    if pixel_x >= 0
                        && pixel_y >= 0
                        && (pixel_x as u32) < width_px
                        && (pixel_y as u32) < height_px
                    {
                        let byte_index: usize =
                            ((pixel_y as usize) * (width_px as usize) + (pixel_x as usize)) * 4;
                        pixels[byte_index..byte_index + 4].copy_from_slice(&rgba_bytes);
                    }
                }
            }
        }
    }
}
