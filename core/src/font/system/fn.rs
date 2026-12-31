use super::*;

/// Returns `true` when `ch` belongs to wide CJK, Kana, Hangul, or fullwidth Unicode blocks.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to classify.
///
/// # Returns
///
/// - `bool` - True when the character occupies a full em advance width.
#[inline(always)]
#[must_use]
pub(crate) fn is_wide_unicode(ch: char) -> bool {
    let cp: u32 = ch as u32;
    if cp == 0x00A9 {
        return true;
    }
    if cp < 0x2013 {
        return false;
    }
    if (0x2013..=0x2026).contains(&cp)
        || (LETTERLIKE_START..=LETTERLIKE_END).contains(&cp)
        || (0x2190..=0x22FF).contains(&cp)
        || (0x2300..=0x27BF).contains(&cp)
        || (0x2900..=0x2BFF).contains(&cp)
        || (CJK_RADICALS_START..=CJK_RADICALS_END).contains(&cp)
        || (0x1F000..=0x1FAFF).contains(&cp)
        || (0x20000..=0x2FFFD).contains(&cp)
        || (0x30000..=0x3FFFD).contains(&cp)
    {
        return true;
    }
    if cp < CJK_PUNCT_START {
        return false;
    }
    let in_cjk: bool = (CJK_UNIFIED_START..=CJK_UNIFIED_END).contains(&cp)
        || (CJK_EXT_A_START..=CJK_EXT_A_END).contains(&cp)
        || (CJK_COMPAT_IDEO_START..=CJK_COMPAT_IDEO_END).contains(&cp);
    if in_cjk {
        return true;
    }
    let in_punct: bool = (CJK_PUNCT_START..=CJK_COMPAT_EXT_END).contains(&cp)
        || (CJK_COMPAT_FORMS_START..=CJK_COMPAT_FORMS_END).contains(&cp)
        || (FULLWIDTH_START..=FULLWIDTH_END).contains(&cp);
    if in_punct {
        return true;
    }
    (HANGUL_START..=HANGUL_END).contains(&cp)
}

/// Returns `true` when `ch` belongs to pictographic emoji, dingbat, or technical symbol blocks wider than a standard CJK em square.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to classify.
///
/// # Returns
///
/// - `bool` - True when the character occupies a wide emoji advance width.
#[inline(always)]
#[must_use]
pub(crate) fn is_emoji_unicode(ch: char) -> bool {
    grapheme_category(ch) == GRAPHEME_CAT_EXTENDED_PICTOGRAPHIC
}

/// Formats the canonical CSS `font` shorthand declaration for a quantized `GlyphKey`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph style descriptor.
///
/// # Returns
///
/// - `String` - CSS `font` shorthand ready for Canvas 2D caching.
#[must_use]
pub(crate) fn format_web_css_font(key: GlyphKey) -> String {
    let size_px: f32 = ((key.get_size_tenths() as f32) * 0.1).max(8.0);
    let style_prefix: &str = if key.get_italic() {
        WEB_FONT_STYLE_ITALIC
    } else {
        ""
    };
    let weight: &str = if key.get_bold() {
        WEB_FONT_WEIGHT_BOLD
    } else {
        WEB_FONT_WEIGHT_NORMAL
    };
    let family_decl: &str = match key.get_family() {
        FontFamily::Monospace => FONT_FAMILY_WEB_MONO,
        FontFamily::Serif => FONT_FAMILY_WEB_SERIF,
        FontFamily::Sans => FONT_FAMILY_WEB_SYSTEM,
    };
    format!("{style_prefix}{weight} {size_px}px {family_decl}")
}

/// Shelf-packs measured glyph cells into a tight batched strip layout for single-readback or direct-GPU Web upload.
///
/// # Arguments
///
/// - `&[(GlyphKey, u32, u32, u32)]` - Slice of `(key, width, height, advance)` entries to pack.
/// - `u32` - Maximum strip row width in pixels before wrapping to a new shelf row.
/// - `u32` - Recorded readback count (`0` for direct WebGL2/WebGPU canvas upload, `<= 1` for software fallback).
///
/// # Returns
///
/// - `WebGlyphStripBatch` - Tight strip dimensions and non-overlapping per-glyph placements.
#[must_use]
pub(crate) fn pack_glyph_strip_placements(
    items: &[(GlyphKey, u32, u32, u32)],
    max_strip_width: u32,
    readbacks_performed: u32,
) -> WebGlyphStripBatch {
    if items.is_empty() {
        return WebGlyphStripBatch::new(0, 0, Vec::new(), 0);
    }
    let pad: u32 = WEB_GLYPH_STRIP_PADDING;
    let max_row_w: u32 = max_strip_width.max(32);
    let mut cursor_x: u32 = pad;
    let mut cursor_y: u32 = pad;
    let mut shelf_h: u32 = 0;
    let mut used_w: u32 = pad;
    let mut placements: Vec<GlyphStripPlacement> = Vec::with_capacity(items.len());
    for &(key, width, height, advance) in items.iter() {
        let cell_w: u32 = width.max(1);
        let cell_h: u32 = height.max(1);
        if cursor_x > pad && cursor_x.saturating_add(cell_w).saturating_add(pad) > max_row_w {
            cursor_x = pad;
            cursor_y = cursor_y.saturating_add(shelf_h).saturating_add(pad);
            shelf_h = 0;
        }
        placements.push(GlyphStripPlacement::new(
            key, cursor_x, cursor_y, cell_w, cell_h, advance,
        ));
        cursor_x = cursor_x.saturating_add(cell_w).saturating_add(pad);
        if cursor_x > used_w {
            used_w = cursor_x;
        }
        if cell_h > shelf_h {
            shelf_h = cell_h;
        }
    }
    let strip_h: u32 = cursor_y.saturating_add(shelf_h).saturating_add(pad);
    WebGlyphStripBatch::new(used_w, strip_h, placements, readbacks_performed)
}

/// Deterministically rasterizes a color emoji grapheme cluster into a smooth anti-aliased straight RGBA8 emblem bitmap.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
///
/// # Returns
///
/// - `RasterizedGlyph` - Straight RGBA8 color bitmap (`width * height * 4` bytes) with proportional emoji advance.
#[must_use]
pub(crate) fn rasterize_emoji_deterministic(cluster: &str, physical_size: f32) -> RasterizedGlyph {
    let clamped_px: f32 = quantize_physical_font_size(physical_size);
    let adv_f: f32 = (clamped_px * WIDE_EMOJI_ADVANCE_RATIO).max(8.0);
    let advance: u32 = adv_f.round().max(8.0) as u32;
    let advance_q4: u32 = (adv_f * GLYPH_ADVANCE_Q4_SCALE).round().max(1.0) as u32;
    let out_h: u32 = (clamped_px * 1.04).round().max(10.0) as u32;
    let out_w: u32 = advance.max(out_h);
    let baseline_y: u16 = ((out_h as f32) * CANONICAL_ASCENT_RATIO)
        .round()
        .clamp(1.0, (out_h as f32).min(u16::MAX as f32)) as u16;
    let out_w_u: usize = out_w as usize;
    let out_h_u: usize = out_h as usize;
    let mut rgba: Vec<u8> = vec![0; out_w_u.saturating_mul(out_h_u).saturating_mul(4)];
    let mut hash: u32 = 0x811C_9DC5;
    let mut first_cp: u32 = 0;
    let mut is_flag: bool = false;
    let mut has_heart: bool = false;
    let mut has_skin: u32 = 0;
    for (idx, ch) in cluster.chars().enumerate() {
        let cp: u32 = ch as u32;
        if idx == 0 {
            first_cp = cp;
        }
        if is_regional_indicator(ch) {
            is_flag = true;
        }
        if cp == 0x2764 || cp == 0x1F496 || cp == 0x1F497 || cp == 0x1F499 || cp == 0x1F49A {
            has_heart = true;
        }
        if is_emoji_modifier(ch) {
            has_skin = cp - 0x1F3FB + 1;
        }
        hash = (hash ^ cp).wrapping_mul(0x0100_0193);
    }
    let base_rgb: [u8; 3] = if has_heart {
        [239, 68, 68]
    } else if is_flag {
        [220, 38, 38]
    } else if has_skin > 0 {
        match has_skin {
            1 => [248, 219, 195],
            2 => [232, 189, 152],
            3 => [198, 146, 104],
            4 => [156, 102, 68],
            _ => [102, 66, 44],
        }
    } else if (0x1F600..=0x1F64F).contains(&first_cp) {
        [250, 204, 21]
    } else if first_cp == 0x1F680 {
        [59, 130, 246]
    } else {
        let palette: [[u8; 3]; 6] = [
            [250, 204, 21],
            [59, 130, 246],
            [16, 185, 129],
            [249, 115, 22],
            [168, 85, 247],
            [236, 72, 153],
        ];
        palette[(hash as usize) % palette.len()]
    };
    let accent_rgb: [u8; 3] = if is_flag {
        [250, 204, 21]
    } else if has_heart {
        [254, 202, 202]
    } else {
        [45, 36, 30]
    };
    let cx: f32 = (out_w as f32) * 0.5;
    let cy: f32 = (out_h as f32) * 0.5;
    let rad: f32 = ((out_w.min(out_h) as f32) * 0.42).max(3.0);
    for py in 0..out_h_u {
        let ny: f32 = ((py as f32) + 0.5 - cy) / rad;
        for px in 0..out_w_u {
            let nx: f32 = ((px as f32) + 0.5 - cx) / rad;
            let dist_px: f32 = if is_flag {
                let bx: f32 = (nx.abs() - 0.96).max(0.0);
                let by: f32 = (ny.abs() - 0.68).max(0.0);
                let inner: f32 = (nx.abs() - 0.96).max(ny.abs() - 0.68).min(0.0);
                ((bx * bx + by * by).sqrt() + inner) * rad
            } else if has_heart {
                let hx: f32 = nx.abs();
                let hy: f32 = -ny * 1.05 + 0.12;
                let a: f32 = hx * hx + hy * hy - 0.72;
                (a * a * a - hx * hx * hy * hy * hy) * rad * 1.4
            } else {
                ((nx * nx + ny * ny).sqrt() - 1.0) * rad
            };
            let cov: f32 = (0.5 - dist_px).clamp(0.0, 1.0);
            if cov <= 0.001 {
                continue;
            }
            let is_feature: bool = if is_flag {
                nx < -0.15
                    && ny < 0.05
                    && ((nx + 0.55) * (nx + 0.55) + (ny + 0.25) * (ny + 0.25)) < 0.09
            } else if has_heart {
                nx < -0.15
                    && ny < -0.15
                    && ((nx + 0.35) * (nx + 0.35) + (ny + 0.32) * (ny + 0.32)) < 0.05
            } else {
                let left_eye: bool =
                    ((nx + 0.34) * (nx + 0.34) + (ny + 0.20) * (ny + 0.20)) < 0.028;
                let right_eye: bool =
                    ((nx - 0.34) * (nx - 0.34) + (ny + 0.20) * (ny + 0.20)) < 0.028;
                let smile_r: f32 = (nx * nx + (ny - 0.06) * (ny - 0.06)).sqrt();
                let smile: bool = ny > 0.16 && (smile_r - 0.46).abs() < 0.09 && nx.abs() < 0.45;
                let has_eye: bool = left_eye || right_eye;
                has_eye || smile
            };
            let rgb: [u8; 3] = if is_feature { accent_rgb } else { base_rgb };
            let alpha_u8: u8 = (cov * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            let off: usize = (py * out_w_u + px) * 4;
            rgba[off] = rgb[0];
            rgba[off + 1] = rgb[1];
            rgba[off + 2] = rgb[2];
            rgba[off + 3] = alpha_u8;
        }
    }
    rasterized_glyph_with_metrics(out_w, out_h, advance, rgba, (advance_q4, 0, baseline_y))
}

/// Builds a `RasterizedGlyph` and populates its subpixel advance, horizontal bearing, and baseline metrics via generated setters.
///
/// # Arguments
///
/// - `u32` - Bitmap width in physical pixels.
/// - `u32` - Bitmap height in physical pixels.
/// - `u32` - Rounded integer horizontal advance in physical pixels.
/// - `Vec<u8>` - Row-major alpha8 or straight RGBA8 pixel payload.
/// - `(u32, i16, u16)` - Tuple of `(advance_q4, bearing_x, baseline_y)`.
///
/// # Returns
///
/// - `RasterizedGlyph` - Configured rasterized glyph bitmap.
#[must_use]
fn rasterized_glyph_with_metrics(
    out_w: u32,
    out_h: u32,
    advance: u32,
    coverage: Vec<u8>,
    metrics: (u32, i16, u16),
) -> RasterizedGlyph {
    let (advance_q4, bearing_x, baseline_y): (u32, i16, u16) = metrics;
    let mut glyph: RasterizedGlyph = RasterizedGlyph::new(out_w, out_h, advance, coverage);
    let _: &mut RasterizedGlyph = glyph
        .set_advance_q4(advance_q4)
        .set_bearing_x(bearing_x)
        .set_baseline_y(baseline_y);
    glyph
}

/// Deterministically rasterizes a multi-codepoint extended grapheme cluster (color emoji or base scalar with combining marks).
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `RasterizedGlyph` - Straight RGBA8 bitmap for emoji clusters or alpha8 bitmap for text clusters.
#[must_use]
pub(crate) fn rasterize_cluster_deterministic(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> RasterizedGlyph {
    if cluster.is_empty() {
        return RasterizedGlyph::new(0, 0, 0, Vec::new());
    }
    if is_emoji_presentation_cluster(cluster) {
        return rasterize_emoji_deterministic(cluster, physical_size);
    }
    for ch in cluster.chars() {
        if !is_zero_width_or_combining(ch) {
            let key: GlyphKey = GlyphKey::from_text_style(ch, physical_size, style);
            return rasterize_glyph(key);
        }
    }
    RasterizedGlyph::new(0, 0, 0, Vec::new())
}

/// Deterministically rasterizes non-ASCII / CJK glyphs into distinct, crisp stroke patterns.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `RasterizedGlyph` - Bit-identical cross-platform coverage bitmap for `key`.
#[must_use]
pub(crate) fn rasterize_unicode_deterministic(key: GlyphKey) -> RasterizedGlyph {
    if is_zero_width_or_combining(key.get_codepoint()) && !is_emoji_modifier(key.get_codepoint()) {
        return RasterizedGlyph::new(0, 0, 0, Vec::new());
    }
    let size_px: f32 = (key.get_size_tenths() as f32) * 0.1;
    if is_default_color_emoji_scalar(key.get_codepoint()) {
        let mut utf8_buf: [u8; 4] = [0; 4];
        let text_slice: &str = key.get_codepoint().encode_utf8(&mut utf8_buf);
        return rasterize_emoji_deterministic(text_slice, size_px);
    }
    let out_h: u32 = (size_px * 0.88).round().max(8.0) as u32;
    let wide: bool = is_wide_unicode(key.get_codepoint());
    let target_adv: f32 = if wide {
        let wide_ratio: f32 = if is_default_color_emoji_scalar(key.get_codepoint()) {
            WIDE_EMOJI_ADVANCE_RATIO
        } else {
            WIDE_CJK_ADVANCE_RATIO
        };
        size_px * wide_ratio
    } else {
        let is_mono: bool = key.get_family() == FontFamily::Monospace;
        let bold_factor: f32 = if key.get_bold() && !is_mono {
            BOLD_PROPORTIONAL_FACTOR
        } else {
            1.0
        };
        let ratio: f32 = if is_mono {
            MONOSPACE_ADVANCE_RATIO
        } else {
            NON_ASCII_ADVANCE_RATIO
        };
        size_px * ratio * bold_factor
    };
    let advance: u32 = target_adv.round().max(6.0) as u32;
    let out_w: u32 = if wide {
        out_h.min(advance)
    } else {
        (target_adv * 0.86).round().max(5.0).min(advance as f32) as u32
    };
    let out_w_usize: usize = out_w as usize;
    let mut coverage: Vec<u8> = vec![0; out_w_usize * (out_h as usize)];
    let mut seed: u32 = (key.get_codepoint() as u32).wrapping_mul(0x9E37_79B1);
    let stroke: u32 = if key.get_bold() { 2 } else { 1 };
    let grid: u32 = 7;
    let mut x_spans: [(usize, usize); 7] = [(0, 0); 7];
    for gx in 0..grid {
        let x0: u32 = (gx * out_w) / grid;
        let x1: u32 = (x0 + stroke).min(((gx + 1) * out_w) / grid).min(out_w);
        x_spans[gx as usize] = (x0 as usize, x1 as usize);
    }
    for gy in 0..grid {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let row_mask: u32 = (seed >> 20) & 0x7F;
        let y0: usize = ((gy * out_h) / grid) as usize;
        let y1: usize = (((gy + 1) * out_h) / grid).min(out_h) as usize;
        if y0 >= y1 {
            continue;
        }
        let border_row: bool = gy == 0 || gy == grid - 1;
        let first_start: usize = y0 * out_w_usize;
        let first_end: usize = first_start + out_w_usize;
        let first_row: &mut [u8] = &mut coverage[first_start..first_end];
        for (gx_idx, &(x0, x1)) in x_spans.iter().enumerate() {
            let mirror_x: usize = if gx_idx < 4 { gx_idx } else { 6 - gx_idx };
            let bit_on: bool = border_row || ((row_mask >> mirror_x) & 1) != 0;
            if bit_on && x0 < x1 {
                first_row[x0..x1].fill(255);
            }
        }
        for py in (y0 + 1)..y1 {
            coverage.copy_within(first_start..first_end, py * out_w_usize);
        }
    }
    let advance_q4: u32 = (target_adv * GLYPH_ADVANCE_Q4_SCALE).round().max(1.0) as u32;
    let baseline_y: u16 = ((out_h as f32) * DETERMINISTIC_BASELINE_RATIO)
        .round()
        .clamp(1.0, (out_h as f32).min(u16::MAX as f32)) as u16;
    rasterized_glyph_with_metrics(out_w, out_h, advance, coverage, (advance_q4, 0, baseline_y))
}

/// Returns the active host operating system's native font descriptor with zero synchronous filesystem, `dlopen`, `CTFont`, or `DirectWrite` probes.
///
/// # Returns
///
/// - `SystemFontInfo` - Resolved native font backend descriptor; actual OS handles bind lazily on first glyph miss.
#[must_use]
pub(crate) fn probe_system_font() -> SystemFontInfo {
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
    {
        SystemFontInfo::new(
            FontRenderBackend::CoreText,
            FONT_FAMILY_APPLE_SYSTEM.to_string(),
            true,
            true,
        )
    }
    #[cfg(target_os = "windows")]
    {
        SystemFontInfo::new(
            FontRenderBackend::Win32Gdi,
            FONT_FAMILY_WINDOWS_SYSTEM.to_string(),
            true,
            true,
        )
    }
    #[cfg(target_os = "linux")]
    {
        let failed_lazy_load: bool = matches!(FREETYPE_LIB.get(), Some(None));
        if failed_lazy_load {
            SystemFontInfo::new(
                FontRenderBackend::DeterministicBitmap,
                FONT_FAMILY_DETERMINISTIC.to_string(),
                true,
                false,
            )
        } else {
            let family: &str = if cfg!(target_env = "ohos") {
                FONT_FAMILY_HARMONY_SYSTEM
            } else {
                FONT_FAMILY_LINUX_SYSTEM
            };
            SystemFontInfo::new(FontRenderBackend::FreeType, family.to_string(), true, true)
        }
    }
    #[cfg(target_os = "android")]
    {
        let has_external: bool = !EXTERNAL_GLYPH_RASTERIZER.load(Ordering::Acquire).is_null();
        let failed_lazy_load: bool = matches!(FREETYPE_LIB.get(), Some(None));
        if failed_lazy_load && !has_external {
            SystemFontInfo::new(
                FontRenderBackend::DeterministicBitmap,
                FONT_FAMILY_DETERMINISTIC.to_string(),
                true,
                false,
            )
        } else {
            SystemFontInfo::new(
                FontRenderBackend::FreeType,
                FONT_FAMILY_ANDROID_SYSTEM.to_string(),
                true,
                true,
            )
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        SystemFontInfo::new(
            FontRenderBackend::WebCanvas,
            FONT_FAMILY_WEB_SYSTEM.to_string(),
            true,
            true,
        )
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        SystemFontInfo::new(
            FontRenderBackend::DeterministicBitmap,
            FONT_FAMILY_DETERMINISTIC.to_string(),
            true,
            false,
        )
    }
    #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
    {
        SystemFontInfo::new(
            FontRenderBackend::DeterministicBitmap,
            FONT_FAMILY_DETERMINISTIC.to_string(),
            true,
            false,
        )
    }
}

/// Registers an external platform-host native glyph rasterizer callback (for example legacy mobile host bridges).
///
/// # Arguments
///
/// - `fn(GlyphKey) -> Option<RasterizedGlyph>` - Anti-aliased native glyph rasterizer function pointer.
pub(crate) fn register_external_glyph_rasterizer(f: fn(GlyphKey) -> Option<RasterizedGlyph>) {
    let raw: *mut () = f as *mut ();
    EXTERNAL_GLYPH_RASTERIZER.store(raw, Ordering::Release);
}

/// Registers or clears an external platform-host native grapheme cluster rasterizer callback (for example Android JNI `Canvas.drawText`).
///
/// # Arguments
///
/// - `Option<ExternalClusterRasterizerFn>` - Optional native cluster rasterizer function pointer (`None` clears the hook).
pub(crate) fn register_external_cluster_rasterizer(
    rasterizer: Option<ExternalClusterRasterizerFn>,
) {
    let raw: *mut () = match rasterizer {
        Some(func) => func as *mut (),
        None => null_mut(),
    };
    EXTERNAL_CLUSTER_RASTERIZER.store(raw, Ordering::Release);
}

/// Invokes the registered external native grapheme cluster rasterizer if one has been installed.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Native alpha8 or straight RGBA8 bitmap from the host OS bridge.
#[must_use]
fn try_external_cluster_rasterizer(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    let raw: *mut () = EXTERNAL_CLUSTER_RASTERIZER.load(Ordering::Acquire);
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` was exclusively stored by `register_external_cluster_rasterizer` from a valid `ExternalClusterRasterizerFn` pointer.
    let func: ExternalClusterRasterizerFn = unsafe { transmute(raw) };
    func(cluster, physical_size, style)
}

/// Invokes the registered external native glyph rasterizer if one has been installed.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased glyph bitmap from the host OS bridge.
#[must_use]
fn try_external_glyph_rasterizer(key: GlyphKey) -> Option<RasterizedGlyph> {
    let raw: *mut () = EXTERNAL_GLYPH_RASTERIZER.load(Ordering::Acquire);
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` was exclusively stored by `register_external_glyph_rasterizer` from a valid `fn(GlyphKey) -> Option<RasterizedGlyph>` pointer.
    let func: fn(GlyphKey) -> Option<RasterizedGlyph> = unsafe { transmute(raw) };
    func(key)
}

/// Increments the per-thread counter tracking lazy primary OS font face binds.
#[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
pub(crate) fn record_primary_font_bind() {
    THREAD_PRIMARY_FONT_BINDS.with(|counter: &Cell<usize>| {
        counter.set(counter.get().saturating_add(1));
    });
}

/// Increments the per-thread counter tracking lazy native fallback font loads (CJK / symbol cascades).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn record_fallback_font_load() {
    THREAD_FALLBACK_FONT_LOADS.with(|counter: &Cell<usize>| {
        counter.set(counter.get().saturating_add(1));
    });
}

/// Rasterizes a multi-codepoint extended grapheme cluster through the active OS native shaping engine, returning `None` when unavailable.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Native alpha8 or straight RGBA8 bitmap when supported by the host OS.
#[must_use]
pub(crate) fn rasterize_native_cluster(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    if cluster.is_empty() {
        return Some(RasterizedGlyph::new(0, 0, 0, Vec::new()));
    }
    let q_size: f32 = quantize_physical_font_size(physical_size);
    if let Some(ext) = try_external_cluster_rasterizer(cluster, q_size, style) {
        return Some(ext);
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
    {
        rasterize_coretext_cluster(cluster, q_size, style)
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        rasterize_web_canvas_cluster(cluster, q_size, style)
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let _: TextStyle = style;
        if is_emoji_presentation_cluster(cluster) {
            return Some(rasterize_emoji_deterministic(cluster, q_size));
        }
        if cluster
            .chars()
            .any(|ch: char| !is_zero_width_or_combining(ch))
        {
            None
        } else {
            Some(RasterizedGlyph::new(0, 0, 0, Vec::new()))
        }
    }
    #[cfg(not(any(
        target_os = "macos",
        target_os = "ios",
        target_os = "watchos",
        target_arch = "wasm32"
    )))]
    {
        #[cfg(target_os = "windows")]
        if let Some(shaped) = rasterize_win32_dwrite_cluster(cluster, q_size, style)
            && (!is_emoji_presentation_cluster(cluster) || shaped.is_color_rgba())
        {
            return Some(shaped);
        }
        #[cfg(target_os = "linux")]
        if let Some(shaped) = rasterize_freetype_cluster(cluster, q_size, style)
            && (!is_emoji_presentation_cluster(cluster) || shaped.is_color_rgba())
        {
            return Some(shaped);
        }
        if is_emoji_presentation_cluster(cluster) {
            for ch in cluster.chars() {
                if !is_zero_width_or_combining(ch) {
                    let key: GlyphKey = GlyphKey::from_text_style(ch, q_size, style);
                    if let Some(native) = rasterize_native_glyph(key)
                        && native.is_color_rgba()
                    {
                        return Some(native);
                    }
                    break;
                }
            }
            return Some(rasterize_emoji_deterministic(cluster, q_size));
        }
        for ch in cluster.chars() {
            if !is_zero_width_or_combining(ch) {
                let key: GlyphKey = GlyphKey::from_text_style(ch, q_size, style);
                return rasterize_native_glyph(key);
            }
        }
        Some(RasterizedGlyph::new(0, 0, 0, Vec::new()))
    }
}

/// Returns `true` when `ch` has Unicode 18.0.0 `Emoji_Presentation=Yes`.
///
/// # Arguments
///
/// - `char` - Unicode scalar value to inspect.
///
/// # Returns
///
/// - `bool` - `true` when the scalar defaults to color emoji RGBA8 presentation.
#[inline]
#[must_use]
pub(crate) fn is_default_color_emoji_scalar(ch: char) -> bool {
    let cp: u32 = ch as u32;
    if cp < 0x231A {
        return false;
    }
    let mut lo: usize = 0;
    let mut hi: usize = EMOJI_PRESENTATION_RANGES.len();
    while lo < hi {
        let mid: usize = lo + ((hi - lo) >> 1);
        let (start, end): (u32, u32) = EMOJI_PRESENTATION_RANGES[mid];
        if cp < start {
            hi = mid;
        } else if cp > end {
            lo = mid + 1;
        } else {
            return true;
        }
    }
    false
}

/// Validates whether a native OS rasterizer bitmap satisfies color-emoji presentation requirements for `key`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `u32` - Rasterized bitmap width in pixels.
/// - `u32` - Rasterized bitmap height in pixels.
/// - `usize` - Rasterized pixel buffer length in bytes (`w * h` for alpha8, `w * h * 4` for color RGBA8).
///
/// # Returns
///
/// - `bool` - `false` when `key` is a default color emoji pictograph that the OS rasterized as a monochrome outline.
#[inline(always)]
#[must_use]
pub(crate) fn should_accept_native_glyph_bitmap(
    key: GlyphKey,
    width: u32,
    height: u32,
    buf_len: usize,
) -> bool {
    if !is_default_color_emoji_scalar(key.codepoint) {
        return true;
    }
    let px_count: usize = (width as usize).saturating_mul(height as usize);
    px_count > 0 && buf_len == px_count.saturating_mul(4)
}

/// Routes Android glyph fallback to `try_external_cluster_rasterizer` for `COLRv1`-only single-scalar default color emoji before falling back to `try_external_glyph_rasterizer`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Accepted external glyph or cluster bitmap when available.
#[cfg(target_os = "android")]
fn resolve_android_external_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    if is_default_color_emoji_scalar(key.codepoint) {
        let mut utf8_buf: [u8; 4] = [0; 4];
        let cluster: &str = key.codepoint.encode_utf8(&mut utf8_buf);
        let size_px: f32 = ((key.get_size_tenths() as f32) * 0.1).max(GLYPH_MIN_PHYSICAL_PX);
        let mut style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = style
            .set_font_size(size_px)
            .set_weight(if key.get_bold() {
                FontWeight::Bold
            } else {
                FontWeight::Normal
            })
            .set_family(key.get_family())
            .set_italic(key.get_italic());
        if let Some(ext_cluster) = try_external_cluster_rasterizer(cluster, size_px, style)
            && should_accept_native_glyph_bitmap(
                key,
                ext_cluster.get_width(),
                ext_cluster.get_height(),
                ext_cluster.get_coverage().len(),
            )
        {
            return Some(ext_cluster);
        }
    }
    try_external_glyph_rasterizer(key)
}

/// Rasterizes a glyph through the active OS native font API, falling back to `None` if unavailable.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased native OS glyph bitmap when available.
#[must_use]
pub(crate) fn rasterize_native_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    if is_zero_width_or_combining(key.codepoint) && !is_emoji_modifier(key.codepoint) {
        return Some(RasterizedGlyph::new(0, 0, 0, Vec::new()));
    }
    let raw_opt: Option<RasterizedGlyph> = {
        #[cfg(target_os = "android")]
        {
            if let Some(ft_glyph) = rasterize_freetype_glyph(key)
                && should_accept_native_glyph_bitmap(
                    key,
                    ft_glyph.get_width(),
                    ft_glyph.get_height(),
                    ft_glyph.get_coverage().len(),
                )
            {
                Some(ft_glyph)
            } else {
                resolve_android_external_glyph(key)
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            if let Some(ext) = try_external_glyph_rasterizer(key) {
                Some(ext)
            } else {
                #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
                {
                    rasterize_coretext_glyph(key)
                }
                #[cfg(target_os = "windows")]
                {
                    rasterize_win32_gdi_glyph(key)
                }
                #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
                {
                    rasterize_web_canvas_glyph(key)
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    let _: GlyphKey = key;
                    None
                }
                #[cfg(target_os = "linux")]
                {
                    rasterize_freetype_glyph(key)
                }
                #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
                {
                    let _: GlyphKey = key;
                    None
                }
            }
        }
    };
    raw_opt.filter(|glyph: &RasterizedGlyph| {
        should_accept_native_glyph_bitmap(
            key,
            glyph.get_width(),
            glyph.get_height(),
            glyph.get_coverage().len(),
        )
    })
}

/// Rasterizes a glyph through the active OS native font API directly into reusable `dst` staging storage.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable destination alpha8 staging buffer overwritten with row-major coverage bytes.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(width, height, advance)` when native rasterization succeeded.
#[must_use]
pub(crate) fn rasterize_native_glyph_into(
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32)> {
    if is_zero_width_or_combining(key.codepoint) && !is_emoji_modifier(key.codepoint) {
        dst.clear();
        return Some((0, 0, 0));
    }
    let raw_metrics: Option<(u32, u32, u32)> = {
        #[cfg(target_os = "android")]
        {
            if let Some((w, h, adv)) = rasterize_freetype_glyph_into(key, dst)
                && should_accept_native_glyph_bitmap(key, w, h, dst.len())
            {
                Some((w, h, adv))
            } else if let Some(ext) = resolve_android_external_glyph(key) {
                dst.clear();
                dst.extend_from_slice(ext.get_coverage().as_slice());
                Some((ext.get_width(), ext.get_height(), ext.get_advance()))
            } else {
                dst.clear();
                None
            }
        }
        #[cfg(not(target_os = "android"))]
        {
            if let Some(ext) = try_external_glyph_rasterizer(key) {
                dst.clear();
                dst.extend_from_slice(ext.get_coverage().as_slice());
                Some((ext.get_width(), ext.get_height(), ext.get_advance()))
            } else {
                #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
                {
                    rasterize_coretext_glyph_into(key, dst)
                }
                #[cfg(target_os = "windows")]
                {
                    rasterize_win32_gdi_glyph_into(key, dst)
                }
                #[cfg(target_os = "linux")]
                {
                    rasterize_freetype_glyph_into(key, dst)
                }
                #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
                {
                    if let Some(web_glyph) = rasterize_web_canvas_glyph(key) {
                        dst.clear();
                        dst.extend_from_slice(web_glyph.get_coverage().as_slice());
                        Some((
                            web_glyph.get_width(),
                            web_glyph.get_height(),
                            web_glyph.get_advance(),
                        ))
                    } else {
                        None
                    }
                }
                #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
                {
                    let _: (GlyphKey, &mut Vec<u8>) = (key, dst);
                    None
                }
                #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
                {
                    let _: (GlyphKey, &mut Vec<u8>) = (key, dst);
                    None
                }
            }
        }
    };
    if let Some((w, h, adv)) = raw_metrics {
        if should_accept_native_glyph_bitmap(key, w, h, dst.len()) {
            return Some((w, h, adv));
        }
        dst.clear();
    }
    None
}

/// Batch-rasterizes a slice of missing `GlyphKey` entries in a single OS/Web pass (`<= 1` readback on Web).
///
/// # Arguments
///
/// - `&[GlyphKey]` - Missing glyph keys to rasterize together.
///
/// # Returns
///
/// - `Vec<Option<RasterizedGlyph>>` - Native rasterized bitmaps aligned 1:1 with `keys`.
#[must_use]
pub(crate) fn rasterize_native_glyph_batch(keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
    if keys.is_empty() {
        return Vec::new();
    }
    let mut results: Vec<Option<RasterizedGlyph>> = {
        #[cfg(target_os = "android")]
        {
            let mut batch: Vec<Option<RasterizedGlyph>> = rasterize_freetype_batch(keys);
            for (idx, &key) in keys.iter().enumerate() {
                let accepted: bool = batch.get(idx).and_then(Option::as_ref).is_some_and(
                    |glyph: &RasterizedGlyph| {
                        should_accept_native_glyph_bitmap(
                            key,
                            glyph.get_width(),
                            glyph.get_height(),
                            glyph.get_coverage().len(),
                        )
                    },
                );
                if !accepted && let Some(ext) = resolve_android_external_glyph(key) {
                    if idx < batch.len() {
                        batch[idx] = Some(ext);
                    } else {
                        batch.push(Some(ext));
                    }
                }
            }
            batch
        }
        #[cfg(not(target_os = "android"))]
        {
            if !EXTERNAL_GLYPH_RASTERIZER.load(Ordering::Acquire).is_null() {
                let mut ext_results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
                for &key in keys.iter() {
                    ext_results.push(rasterize_native_glyph(key));
                }
                return ext_results;
            }
            #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
            {
                rasterize_coretext_batch(keys)
            }
            #[cfg(target_os = "windows")]
            {
                rasterize_win32_gdi_batch(keys)
            }
            #[cfg(target_os = "linux")]
            {
                rasterize_freetype_batch(keys)
            }
            #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
            {
                rasterize_web_canvas_batch(keys)
            }
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            {
                vec![None; keys.len()]
            }
            #[cfg(not(any(target_arch = "wasm32", unix, windows)))]
            {
                vec![None; keys.len()]
            }
        }
    };
    for (idx, &key) in keys.iter().enumerate() {
        if is_zero_width_or_combining(key.codepoint) && !is_emoji_modifier(key.codepoint) {
            if idx < results.len() {
                results[idx] = Some(RasterizedGlyph::new(0, 0, 0, Vec::new()));
            }
            continue;
        }
        if let Some(Some(glyph)) = results.get(idx)
            && !should_accept_native_glyph_bitmap(
                key,
                glyph.get_width(),
                glyph.get_height(),
                glyph.get_coverage().len(),
            )
        {
            results[idx] = None;
        }
    }
    results
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[link(name = "CoreText", kind = "framework")]
unsafe extern "C" {
    /// Creates an Apple system UI `CTFontRef` at `size` points.
    ///
    /// # Arguments
    ///
    /// - `u32` - Apple CoreText UI font type constant.
    /// - `f64` - Point size.
    /// - `*const c_void` - Optional BCP-47 language `CFStringRef`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CTFontRef` handle.
    fn CTFontCreateUIFontForLanguage(
        ui_type: u32,
        size: f64,
        language: *const c_void,
    ) -> *mut c_void;
    /// Creates a `CTFontRef` matching a PostScript or family name `CFStringRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Family or PostScript font name `CFStringRef`.
    /// - `f64` - Point size.
    /// - `*const c_void` - Optional affine transform matrix pointer.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CTFontRef`, or null when unavailable.
    fn CTFontCreateWithName(name: *const c_void, size: f64, matrix: *const c_void) -> *mut c_void;
    /// Derives a variant `CTFontRef` with the requested symbolic traits (bold / italic).
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Base CoreText font handle.
    /// - `f64` - Point size (`0.0` preserves base size).
    /// - `*const c_void` - Optional transform matrix pointer.
    /// - `u32` - Desired symbolic trait bitmask.
    /// - `u32` - Mask of symbolic traits to update.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Derived `CTFontRef`, or null when unavailable.
    fn CTFontCreateCopyWithSymbolicTraits(
        font: *const c_void,
        size: f64,
        matrix: *const c_void,
        sym_trait_value: u32,
        sym_trait_mask: u32,
    ) -> *mut c_void;
    /// Derives a scaled variant `CTFontRef` preserving the source font's optical metrics via an affine transform matrix.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Base CoreText font handle.
    /// - `f64` - Point size (`0.0` preserves base size).
    /// - `*const CtAffineTransform` - Affine scaling transform matrix pointer.
    /// - `*const c_void` - Optional font descriptor attributes (null to preserve base descriptor).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Derived `CTFontRef`, or null when unavailable.
    fn CTFontCreateCopyWithAttributes(
        font: *const c_void,
        size: f64,
        matrix: *const CtAffineTransform,
        attributes: *const c_void,
    ) -> *mut c_void;
    /// Resolves a fallback `CTFontRef` covering the UTF-16 `range` in `string`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Current `CTFontRef`.
    /// - `*const c_void` - Source `CFStringRef`.
    /// - `CtRange` - UTF-16 range to match.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained fallback `CTFontRef`.
    fn CTFontCreateForString(
        current_font: *mut c_void,
        string: *const c_void,
        range: CtRange,
    ) -> *mut c_void;
    /// Maps UTF-16 code units to CoreText glyph indices.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTFontRef`.
    /// - `*const u16` - Input UTF-16 code units.
    /// - `*mut u16` - Output glyph indices.
    /// - `isize` - Number of UTF-16 code units.
    ///
    /// # Returns
    ///
    /// - `bool` - True when all characters mapped to non-zero glyphs.
    fn CTFontGetGlyphsForCharacters(
        font: *const c_void,
        characters: *const u16,
        glyphs: *mut u16,
        count: isize,
    ) -> bool;
    /// Queries typographic advance metrics for CoreText glyph indices.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTFontRef`.
    /// - `u32` - Orientation constant.
    /// - `*const u16` - Glyph index buffer.
    /// - `*mut CtSize` - Output per-glyph advance sizes.
    /// - `isize` - Glyph count.
    ///
    /// # Returns
    ///
    /// - `f64` - Aggregate advance sum.
    fn CTFontGetAdvancesForGlyphs(
        font: *const c_void,
        orientation: u32,
        glyphs: *const u16,
        advances: *mut CtSize,
        count: isize,
    ) -> f64;
    /// Queries tight ink bounding rectangles for CoreText glyph indices.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTFontRef`.
    /// - `u32` - Orientation constant.
    /// - `*const u16` - Glyph index buffer.
    /// - `*mut CtRect` - Output per-glyph bounding rectangles.
    /// - `isize` - Glyph count.
    ///
    /// # Returns
    ///
    /// - `CtRect` - Aggregate bounding rectangle.
    fn CTFontGetBoundingRectsForGlyphs(
        font: *const c_void,
        orientation: u32,
        glyphs: *const u16,
        bounding_rects: *mut CtRect,
        count: isize,
    ) -> CtRect;
    /// Draws positioned CoreText glyphs into a CoreGraphics bitmap context.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTFontRef`.
    /// - `*const u16` - Glyph indices.
    /// - `*const CtPoint` - Baseline drawing positions.
    /// - `usize` - Glyph count.
    /// - `*mut c_void` - Destination `CGContextRef`.
    fn CTFontDrawGlyphs(
        font: *const c_void,
        glyphs: *const u16,
        positions: *const CtPoint,
        count: usize,
        context: *mut c_void,
    );
    /// Returns the typographic ascent metric of a CoreText font.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - A CoreText `CTFontRef` handle.
    ///
    /// # Returns
    ///
    /// - `f64` - Ascent distance above the baseline in points.
    fn CTFontGetAscent(font: *const c_void) -> f64;
    /// Returns the typographic descent metric of a CoreText font.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - A CoreText `CTFontRef` handle.
    ///
    /// # Returns
    ///
    /// - `f64` - Descent distance below the baseline in points.
    fn CTFontGetDescent(font: *const c_void) -> f64;
    /// Returns the symbolic traits bitmask of a CoreText font (including `kCTFontTraitColorGlyphs`).
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - A CoreText `CTFontRef` handle.
    ///
    /// # Returns
    ///
    /// - `u32` - CoreText symbolic traits bitmask.
    fn CTFontGetSymbolicTraits(font: *const c_void) -> u32;
    /// Creates an immutable shaped `CTLineRef` from a `CFAttributedStringRef` supporting ZWJ emoji, flags, skin tones, and combining marks.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Retained `CFAttributedStringRef`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CTLineRef` handle.
    fn CTLineCreateWithAttributedString(attr_string: *const c_void) -> *mut c_void;
    /// Queries typographic advance width, ascent, descent, and leading of a shaped `CTLineRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTLineRef`.
    /// - `*mut f64` - Optional output ascent in points.
    /// - `*mut f64` - Optional output descent in points.
    /// - `*mut f64` - Optional output leading in points.
    ///
    /// # Returns
    ///
    /// - `f64` - Total typographic advance width of the line.
    fn CTLineGetTypographicBounds(
        line: *const c_void,
        ascent: *mut f64,
        descent: *mut f64,
        leading: *mut f64,
    ) -> f64;
    /// Queries tight ink image bounds for a shaped `CTLineRef` relative to `context`'s current text position.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Target `CTLineRef`.
    /// - `*mut c_void` - Non-null target `CGContextRef`.
    ///
    /// # Returns
    ///
    /// - `CtRect` - Ink bounding rectangle (or `CGRectNull` when empty).
    fn CTLineGetImageBounds(line: *const c_void, context: *mut c_void) -> CtRect;
    /// Draws a shaped `CTLineRef` (including full-color `sbix` emoji runs) into a CoreGraphics context at its current text position.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CTLineRef`.
    /// - `*mut c_void` - Target `CGContextRef`.
    fn CTLineDraw(line: *const c_void, context: *mut c_void);
    /// Returns the non-retained `CFArrayRef` of `CTRunRef` glyph runs contained in `line`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CTLineRef`.
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Non-retained `CFArrayRef` of `CTRunRef` handles.
    fn CTLineGetGlyphRuns(line: *const c_void) -> *const c_void;
    /// Returns the number of shaped glyphs inside a `CTRunRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CTRunRef`.
    ///
    /// # Returns
    ///
    /// - `isize` - Shaped glyph count.
    fn CTRunGetGlyphCount(run: *const c_void) -> isize;
    /// Copies shaped horizontal/vertical advances for glyphs in `range` of a `CTRunRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CTRunRef`.
    /// - `CtRange` - Glyph range (`length == 0` selects the entire run).
    /// - `*mut CtSize` - Destination buffer of `CtSize` advances.
    fn CTRunGetAdvances(run: *const c_void, range: CtRange, buffer: *mut CtSize);
    /// Copies source UTF-16 string indices for glyphs in `range` of a `CTRunRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CTRunRef`.
    /// - `CtRange` - Glyph range (`length == 0` selects the entire run).
    /// - `*mut isize` - Destination buffer of UTF-16 string indices.
    fn CTRunGetStringIndices(run: *const c_void, range: CtRange, buffer: *mut isize);
    /// Attribute key binding a `CTFontRef` inside a `CFAttributedString` attribute dictionary.
    static kCTFontAttributeName: *const c_void;
    /// Attribute key directing CoreText to paint monochrome glyphs using the destination `CGContext` fill color.
    static kCTForegroundColorFromContextAttributeName: *const c_void;
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    /// Returns the element count of a `CFArrayRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CFArrayRef`.
    ///
    /// # Returns
    ///
    /// - `isize` - Number of array elements.
    fn CFArrayGetCount(the_array: *const c_void) -> isize;
    /// Returns the non-retained element pointer at `idx` inside a `CFArrayRef`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Source `CFArrayRef`.
    /// - `isize` - Zero-based element index.
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Non-retained element pointer.
    fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
    /// Allocates a `CFStringRef` from a UTF-16 code unit buffer.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Allocator pointer (null for default).
    /// - `*const u16` - UTF-16 character buffer.
    /// - `isize` - UTF-16 code unit count.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CFStringRef`.
    fn CFStringCreateWithCharacters(
        alloc: *const c_void,
        chars: *const u16,
        num_chars: isize,
    ) -> *mut c_void;
    /// Creates an immutable `CFDictionaryRef` from parallel key and value arrays.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Allocator pointer (null for default).
    /// - `*const *const c_void` - Pointer to key handles.
    /// - `*const *const c_void` - Pointer to value handles.
    /// - `isize` - Entry count.
    /// - `*const c_void` - Key callbacks pointer.
    /// - `*const c_void` - Value callbacks pointer.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CFDictionaryRef`.
    fn CFDictionaryCreate(
        allocator: *const c_void,
        keys: *const *const c_void,
        values: *const *const c_void,
        num_values: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> *mut c_void;
    /// Creates an immutable `CFAttributedStringRef` pairing `string` with `attributes`.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Allocator pointer (null for default).
    /// - `*const c_void` - Source `CFStringRef`.
    /// - `*const c_void` - Attribute `CFDictionaryRef`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CFAttributedStringRef`.
    fn CFAttributedStringCreate(
        alloc: *const c_void,
        string: *const c_void,
        attributes: *const c_void,
    ) -> *mut c_void;
    /// Tests whether two non-null CoreFoundation objects are equal.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - First non-null `CFTypeRef`.
    /// - `*const c_void` - Second non-null `CFTypeRef`.
    ///
    /// # Returns
    ///
    /// - `u8` - Non-zero when equal.
    fn CFEqual(cf1: *const c_void, cf2: *const c_void) -> u8;
    /// Decrements the reference count of a CoreFoundation object.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - CoreFoundation handle to release.
    fn CFRelease(cf: *const c_void);
    /// Singleton CoreFoundation boolean true value (`kCFBooleanTrue`).
    static kCFBooleanTrue: *const c_void;
    /// Standard CoreFoundation dictionary key callbacks for CFType keys.
    static kCFTypeDictionaryKeyCallBacks: c_void;
    /// Standard CoreFoundation dictionary value callbacks for CFType values.
    static kCFTypeDictionaryValueCallBacks: c_void;
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[link(name = "CoreGraphics", kind = "framework")]
unsafe extern "C" {
    /// Creates a device-dependent grayscale `CGColorSpaceRef`.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CGColorSpaceRef`.
    fn CGColorSpaceCreateDeviceGray() -> *mut c_void;
    /// Creates a device-dependent RGB `CGColorSpaceRef` for color emoji rasterization.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained RGB `CGColorSpaceRef`.
    fn CGColorSpaceCreateDeviceRGB() -> *mut c_void;
    /// Releases a `CGColorSpaceRef`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Color space handle to release.
    fn CGColorSpaceRelease(space: *mut c_void);
    /// Creates an offscreen CoreGraphics bitmap drawing context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Backing pixel buffer pointer.
    /// - `usize` - Width in pixels.
    /// - `usize` - Height in pixels.
    /// - `usize` - Bits per component (`8`).
    /// - `usize` - Row stride in bytes.
    /// - `*const c_void` - `CGColorSpaceRef`.
    /// - `u32` - `CGBitmapInfo` flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Retained `CGBitmapContextRef`.
    fn CGBitmapContextCreate(
        data: *mut c_void,
        width: usize,
        height: usize,
        bits_per_component: usize,
        bytes_per_row: usize,
        space: *const c_void,
        bitmap_info: u32,
    ) -> *mut c_void;
    /// Pushes a copy of the current CoreGraphics graphics state onto the stack.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    fn CGContextSaveGState(ctx: *mut c_void);
    /// Pops and restores the most recently saved CoreGraphics graphics state.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    fn CGContextRestoreGState(ctx: *mut c_void);
    /// Intersects the CoreGraphics clipping path with `rect`, preventing pixels outside the exact glyph dirty bbox.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `CtRect` - Clipping rectangle in CoreGraphics coordinates.
    fn CGContextClipToRect(ctx: *mut c_void, rect: CtRect);
    /// Sets the grayscale fill intensity and alpha for a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `f64` - Grayscale luminance `[0.0, 1.0]`.
    /// - `f64` - Alpha opacity `[0.0, 1.0]`.
    fn CGContextSetGrayFillColor(ctx: *mut c_void, gray: f64, alpha: f64);
    /// Sets the RGBA fill color for an RGB CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `f64` - Red channel `[0.0, 1.0]`.
    /// - `f64` - Green channel `[0.0, 1.0]`.
    /// - `f64` - Blue channel `[0.0, 1.0]`.
    /// - `f64` - Alpha channel `[0.0, 1.0]`.
    fn CGContextSetRGBFillColor(ctx: *mut c_void, red: f64, green: f64, blue: f64, alpha: f64);
    /// Sets the text drawing origin inside a CoreGraphics context before `CTLineDraw`.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `f64` - Baseline X coordinate.
    /// - `f64` - Baseline Y coordinate.
    fn CGContextSetTextPosition(ctx: *mut c_void, x: f64, y: f64);
    /// Sets the CoreGraphics text transformation matrix.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `CtAffineTransform` - Affine text transform matrix.
    fn CGContextSetTextMatrix(ctx: *mut c_void, transform: CtAffineTransform);
    /// Enables or disables anti-aliasing on a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `CGContextRef`.
    /// - `bool` - Whether anti-aliasing is enabled.
    fn CGContextSetShouldAntialias(ctx: *mut c_void, should_antialias: bool);
    /// Allows or disallows anti-aliasing on a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - CoreGraphics context pointer.
    /// - `bool` - Whether anti-aliasing is permitted.
    fn CGContextSetAllowsAntialiasing(ctx: *mut c_void, allows_antialiasing: bool);
    /// Allows or disallows subpixel font smoothing on a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - CoreGraphics context pointer.
    /// - `bool` - Whether font smoothing is permitted.
    fn CGContextSetAllowsFontSmoothing(ctx: *mut c_void, allows_font_smoothing: bool);
    /// Enables or disables font smoothing on a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - CoreGraphics context pointer.
    /// - `bool` - Whether font smoothing should be active.
    fn CGContextSetShouldSmoothFonts(ctx: *mut c_void, should_smooth_fonts: bool);
    /// Releases a CoreGraphics context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Context handle to release.
    fn CGContextRelease(ctx: *mut c_void);
}

/// Computes a 6-bit open-addressed index hash for a CoreText `style_sig`.
///
/// # Arguments
///
/// - `u32` - Packed glyph style signature.
///
/// # Returns
///
/// - `usize` - Starting bucket in `0..CORETEXT_FONT_INDEX_CAP`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
#[inline(always)]
#[must_use]
fn coretext_hash_style(style_sig: u32) -> usize {
    ((style_sig.wrapping_mul(0x9E37_79B1)) >> 26) as usize
}

/// Rebuilds the 64-byte open-addressed `CoreTextFontCache::index` table with zero tombstones.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Thread-local CoreText cache to re-index.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn coretext_rebuild_index(cache: &mut CoreTextFontCache) {
    cache.index.fill(CORETEXT_INDEX_EMPTY);
    let mask: usize = CORETEXT_FONT_INDEX_CAP - 1;
    for slot_idx in 0..cache.count {
        let sig: u32 = cache.slots[slot_idx].style_sig;
        let mut bucket: usize = coretext_hash_style(sig) & mask;
        while cache.index[bucket] != CORETEXT_INDEX_EMPTY {
            bucket = (bucket + 1) & mask;
        }
        cache.index[bucket] = slot_idx as u8;
    }
}

/// Releases all CoreText handles stored in a single `CoreTextFontCacheEntry`.
///
/// # Arguments
///
/// - `&mut CoreTextFontCacheEntry` - Entry whose retained `CTFontRef` handles should be released.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn release_coretext_entry(entry: &mut CoreTextFontCacheEntry) {
    // SAFETY: Handles were created by CoreText and retained exclusively by this thread-local cache.
    unsafe {
        for framebuffer in entry.fallback_fonts.iter_mut() {
            if !framebuffer.is_null() {
                CFRelease(*framebuffer);
                *framebuffer = null_mut();
            }
        }
        if !entry.color_font.is_null() {
            CFRelease(entry.color_font);
            entry.color_font = null_mut();
        }
        if !entry.font.is_null() {
            CFRelease(entry.font);
            entry.font = null_mut();
        }
    }
}

/// Releases the scratch CoreGraphics bitmap contexts, cached CoreText `CTFontRef` handles, and singleton `CGColorSpaceRef` handles.
///
/// # Arguments
///
/// - `(*mut c_void, *mut c_void)` - Cached `(gray_space, rgb_space)` `CGColorSpaceRef` handles (may be null).
/// - `(*mut c_void, *mut c_void)` - Cached `(scratch_ctx, rgba_scratch_ctx)` `CGBitmapContextRef` handles (may be null).
/// - `&mut [CoreTextFontCacheEntry]` - Active cached CoreText font entries to release.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) fn release_coretext_cache(
    spaces: (*mut c_void, *mut c_void),
    contexts: (*mut c_void, *mut c_void),
    slots: &mut [CoreTextFontCacheEntry],
) {
    let (gray_space, rgb_space): (*mut c_void, *mut c_void) = spaces;
    let (scratch_ctx, rgba_scratch_ctx): (*mut c_void, *mut c_void) = contexts;
    // SAFETY: Every cached handle was created by CoreText/CoreGraphics and retained exclusively by this thread-local cache.
    unsafe {
        if !scratch_ctx.is_null() {
            CGContextRelease(scratch_ctx);
        }
        if !rgba_scratch_ctx.is_null() {
            CGContextRelease(rgba_scratch_ctx);
        }
        for entry in slots.iter_mut() {
            release_coretext_entry(entry);
        }
        if !gray_space.is_null() {
            CGColorSpaceRelease(gray_space);
        }
        if !rgb_space.is_null() {
            CGColorSpaceRelease(rgb_space);
        }
    }
}

/// Ensures the thread-local premultiplied RGBA8 CoreGraphics scratch `CGBitmapContextRef` can accommodate `(need_w, need_h)` pixels.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Thread-local CoreText cache owning the RGBA scratch bitmap and context.
/// - `usize` - Minimum required pixel width.
/// - `usize` - Minimum required pixel height.
///
/// # Returns
///
/// - `Option<*mut c_void>` - Ready RGBA8 scratch `CGBitmapContextRef`, or `None` on CoreGraphics allocation failure.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn ensure_coretext_rgba_scratch_context(
    cache: &mut CoreTextFontCache,
    need_w: usize,
    need_h: usize,
) -> Option<*mut c_void> {
    if !cache.rgba_scratch_ctx.is_null()
        && cache.rgba_scratch_w >= need_w
        && cache.rgba_scratch_h >= need_h
    {
        return Some(cache.rgba_scratch_ctx);
    }
    // SAFETY: Releases any prior RGBA `CGBitmapContextRef` before reallocating `rgba_scratch_buf`, then creates and configures a new context.
    unsafe {
        if cache.rgb_space.is_null() {
            cache.rgb_space = CGColorSpaceCreateDeviceRGB();
            if cache.rgb_space.is_null() {
                return None;
            }
        }
        if !cache.rgba_scratch_ctx.is_null() {
            CGContextRelease(cache.rgba_scratch_ctx);
            cache.rgba_scratch_ctx = null_mut();
        }
        let next_w: usize = need_w.max(CORETEXT_SCRATCH_INIT_DIM).next_power_of_two();
        let next_h: usize = need_h.max(CORETEXT_SCRATCH_INIT_DIM).next_power_of_two();
        cache.rgba_scratch_buf.clear();
        cache.rgba_scratch_buf.resize(next_w * next_h * 4, 0);
        let ctx: *mut c_void = CGBitmapContextCreate(
            cache.rgba_scratch_buf.as_mut_ptr().cast::<c_void>(),
            next_w,
            next_h,
            8,
            next_w * 4,
            cache.rgb_space,
            CG_IMAGE_ALPHA_PREMULTIPLIED_LAST,
        );
        if ctx.is_null() {
            cache.rgba_scratch_w = 0;
            cache.rgba_scratch_h = 0;
            return None;
        }
        CGContextSetAllowsAntialiasing(ctx, true);
        CGContextSetShouldAntialias(ctx, true);
        CGContextSetAllowsFontSmoothing(ctx, false);
        CGContextSetShouldSmoothFonts(ctx, false);
        CGContextSetRGBFillColor(ctx, 1.0, 1.0, 1.0, 1.0);
        cache.rgba_scratch_ctx = ctx;
        cache.rgba_scratch_w = next_w;
        cache.rgba_scratch_h = next_h;
        Some(ctx)
    }
}

/// Un-premultiplies one row of premultiplied RGBA8 pixels into straight RGBA8 bytes appended to `dst` while clearing `src_row` to zero.
///
/// # Arguments
///
/// - `&mut [u8]` - Source premultiplied RGBA8 row slice cleared in place after copy.
/// - `&mut Vec<u8>` - Destination straight RGBA8 buffer.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn unpremultiply_coretext_rgba_row(src_row: &mut [u8], dst: &mut Vec<u8>) {
    for px in src_row.as_chunks_mut::<4>().0.iter_mut() {
        let alpha: u8 = px[3];
        if alpha == 0 {
            dst.extend_from_slice(&[0, 0, 0, 0]);
        } else if alpha == 255 {
            dst.extend_from_slice(px);
        } else {
            let a_u32: u32 = alpha as u32;
            let half: u32 = a_u32 >> 1;
            let red: u8 = (((px[0] as u32) * 255 + half) / a_u32).min(255) as u8;
            let green: u8 = (((px[1] as u32) * 255 + half) / a_u32).min(255) as u8;
            let blue: u8 = (((px[2] as u32) * 255 + half) / a_u32).min(255) as u8;
            dst.extend_from_slice(&[red, green, blue, alpha]);
        }
        *px = [0, 0, 0, 0];
    }
}

/// Ensures the thread-local CoreGraphics scratch `CGBitmapContextRef` can accommodate at least `(need_w, need_h)` pixels.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Thread-local CoreText cache owning the scratch bitmap and context.
/// - `usize` - Minimum required pixel width.
/// - `usize` - Minimum required pixel height.
///
/// # Returns
///
/// - `Option<*mut c_void>` - Ready scratch `CGBitmapContextRef`, or `None` on CoreGraphics allocation failure.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn ensure_coretext_scratch_context(
    cache: &mut CoreTextFontCache,
    need_w: usize,
    need_h: usize,
) -> Option<*mut c_void> {
    if !cache.scratch_ctx.is_null() && cache.scratch_w >= need_w && cache.scratch_h >= need_h {
        return Some(cache.scratch_ctx);
    }
    // SAFETY: Releases any prior `CGBitmapContextRef` before reallocating `scratch_buf`, then creates and configures a new context.
    unsafe {
        if !cache.scratch_ctx.is_null() {
            CGContextRelease(cache.scratch_ctx);
            cache.scratch_ctx = null_mut();
        }
        let next_w: usize = need_w.max(CORETEXT_SCRATCH_INIT_DIM).next_power_of_two();
        let next_h: usize = need_h.max(CORETEXT_SCRATCH_INIT_DIM).next_power_of_two();
        cache.scratch_buf.clear();
        cache.scratch_buf.resize(next_w * next_h, 0);
        let ctx: *mut c_void = CGBitmapContextCreate(
            cache.scratch_buf.as_mut_ptr().cast::<c_void>(),
            next_w,
            next_h,
            8,
            next_w,
            cache.gray_space,
            0,
        );
        if ctx.is_null() {
            cache.scratch_w = 0;
            cache.scratch_h = 0;
            return None;
        }
        CGContextSetAllowsAntialiasing(ctx, true);
        CGContextSetShouldAntialias(ctx, true);
        CGContextSetAllowsFontSmoothing(ctx, false);
        CGContextSetShouldSmoothFonts(ctx, false);
        CGContextSetGrayFillColor(ctx, 1.0, 1.0);
        cache.scratch_ctx = ctx;
        cache.scratch_w = next_w;
        cache.scratch_h = next_h;
        Some(ctx)
    }
}

/// Resolves or creates a cached Apple CoreText base font entry inside `cache` using O(1) open-addressed lookup and Clock-LRU eviction.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Thread-local CoreText handle cache.
/// - `GlyphKey` - Quantized glyph style descriptor.
///
/// # Returns
///
/// - `Option<usize>` - Slot index of the matching entry inside `cache.slots`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn lookup_or_create_coretext_entry(cache: &mut CoreTextFontCache, key: GlyphKey) -> Option<usize> {
    let style_sig: u32 = GlyphAtlas::pack_style_sig(
        key.get_size_tenths(),
        key.get_bold(),
        key.get_family(),
        key.get_italic(),
    );
    let mask: usize = CORETEXT_FONT_INDEX_CAP - 1;
    let mut bucket: usize = coretext_hash_style(style_sig) & mask;
    loop {
        let mapped: u8 = cache.index[bucket];
        if mapped == CORETEXT_INDEX_EMPTY {
            break;
        }
        let slot_idx: usize = mapped as usize;
        if cache.slots[slot_idx].style_sig == style_sig {
            cache.slots[slot_idx].referenced = true;
            return Some(slot_idx);
        }
        bucket = (bucket + 1) & mask;
    }
    // SAFETY: CoreGraphics/CoreText handles live inside this thread-local cache and are released on eviction or `Drop`.
    unsafe {
        if cache.gray_space.is_null() {
            cache.gray_space = CGColorSpaceCreateDeviceGray();
            if cache.gray_space.is_null() {
                return None;
            }
        }
        let size_px: f64 = ((key.get_size_tenths() as f64) * 0.1).max(6.0);
        let family: FontFamily = key.get_family();
        let is_mono: bool = family == FontFamily::Monospace;
        let is_serif: bool = family == FontFamily::Serif;
        let use_optical_scale: bool =
            family == FontFamily::Sans && size_px > CT_FONT_OPTICAL_BASE_PT;
        let create_pt: f64 = if use_optical_scale {
            CT_FONT_OPTICAL_BASE_PT
        } else {
            size_px
        };
        let mut serif_created: bool = false;
        let raw_base: *mut c_void = if is_serif {
            let cf_name: *mut c_void = CFStringCreateWithCharacters(
                null(),
                CT_FONT_SERIF_NAME_UTF16.as_ptr(),
                CT_FONT_SERIF_NAME_UTF16.len() as isize,
            );
            let serif_font: *mut c_void = if !cf_name.is_null() {
                let font_ref: *mut c_void = CTFontCreateWithName(cf_name, create_pt, null());
                CFRelease(cf_name);
                font_ref
            } else {
                null_mut()
            };
            if !serif_font.is_null() {
                serif_created = true;
                serif_font
            } else {
                let ui_fallback: u32 = if key.get_bold() {
                    CT_FONT_UI_EMPHASIZED_SYSTEM
                } else {
                    CT_FONT_UI_SYSTEM
                };
                CTFontCreateUIFontForLanguage(ui_fallback, create_pt, null())
            }
        } else {
            let ui_font_kind: u32 = if is_mono {
                CT_FONT_UI_FIXED_PITCH
            } else if key.get_bold() {
                CT_FONT_UI_EMPHASIZED_SYSTEM
            } else {
                CT_FONT_UI_SYSTEM
            };
            CTFontCreateUIFontForLanguage(ui_font_kind, create_pt, null())
        };
        if raw_base.is_null() {
            return None;
        }
        let mut desired_traits: u32 = 0;
        if (is_mono || serif_created) && key.get_bold() {
            desired_traits |= CT_FONT_TRAIT_BOLD;
        }
        if key.get_italic() {
            desired_traits |= CT_FONT_TRAIT_ITALIC;
        }
        let scale_mat: CtAffineTransform = if use_optical_scale {
            let ratio: f64 = size_px / CT_FONT_OPTICAL_BASE_PT;
            CtAffineTransform {
                a: ratio,
                b: 0.0,
                c: 0.0,
                d: ratio,
                tx: 0.0,
                ty: 0.0,
            }
        } else {
            CtAffineTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                tx: 0.0,
                ty: 0.0,
            }
        };
        let matrix_ptr: *const c_void = if use_optical_scale {
            (&scale_mat as *const CtAffineTransform).cast::<c_void>()
        } else {
            null()
        };
        let base_font: *mut c_void = if desired_traits != 0 {
            let styled: *mut c_void = CTFontCreateCopyWithSymbolicTraits(
                raw_base,
                0.0,
                matrix_ptr,
                desired_traits,
                desired_traits,
            );
            if styled.is_null() {
                if use_optical_scale {
                    let scaled: *mut c_void =
                        CTFontCreateCopyWithAttributes(raw_base, 0.0, &scale_mat, null());
                    if scaled.is_null() {
                        raw_base
                    } else {
                        CFRelease(raw_base);
                        scaled
                    }
                } else {
                    raw_base
                }
            } else {
                CFRelease(raw_base);
                styled
            }
        } else if use_optical_scale {
            let scaled: *mut c_void =
                CTFontCreateCopyWithAttributes(raw_base, 0.0, &scale_mat, null());
            if scaled.is_null() {
                raw_base
            } else {
                CFRelease(raw_base);
                scaled
            }
        } else {
            raw_base
        };
        record_primary_font_bind();
        let base_ascent: f64 = CTFontGetAscent(base_font).max(size_px * 0.80);
        let base_descent: f64 = CTFontGetDescent(base_font).max(size_px * 0.24);
        let new_entry: CoreTextFontCacheEntry = CoreTextFontCacheEntry {
            style_sig,
            referenced: true,
            font: base_font,
            color_font: null_mut(),
            ascent: base_ascent,
            descent: base_descent,
            fallback_fonts: [null_mut(); CORETEXT_FALLBACK_SLOTS],
        };
        if cache.count < CORETEXT_FONT_CACHE_SLOTS {
            let idx: usize = cache.count;
            cache.slots[idx] = new_entry;
            cache.count += 1;
            cache.index[bucket] = idx as u8;
            return Some(idx);
        }
        let slot_mask: usize = CORETEXT_FONT_CACHE_SLOTS - 1;
        let victim: usize = loop {
            let hand: usize = cache.clock_hand & slot_mask;
            cache.clock_hand = hand.wrapping_add(1) & slot_mask;
            if !cache.slots[hand].referenced {
                break hand;
            }
            cache.slots[hand].referenced = false;
        };
        release_coretext_entry(&mut cache.slots[victim]);
        cache.slots[victim] = new_entry;
        coretext_rebuild_index(cache);
        Some(victim)
    }
}

/// Returns an unscaled true-`size_px` CoreText `CTFontRef` for `entry_idx` so color emoji select native `sbix` strikes instead of upscaling the 14pt optical base font.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Borrowed thread-local CoreText cache.
/// - `usize` - Cached entry slot index.
/// - `GlyphKey` - Quantized glyph descriptor carrying physical size and style flags.
///
/// # Returns
///
/// - `*mut c_void` - Retained `CTFontRef` owned by `cache.slots[entry_idx]`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn coretext_true_size_font(
    cache: &mut CoreTextFontCache,
    entry_idx: usize,
    key: GlyphKey,
) -> *mut c_void {
    let size_px: f64 = ((key.get_size_tenths() as f64) * 0.1).max(6.0);
    if key.get_family() != FontFamily::Sans || size_px <= CT_FONT_OPTICAL_BASE_PT {
        return cache.slots[entry_idx].font;
    }
    let existing: *mut c_void = cache.slots[entry_idx].color_font;
    if !existing.is_null() {
        return existing;
    }
    let ui_font_kind: u32 = if key.get_bold() {
        CT_FONT_UI_EMPHASIZED_SYSTEM
    } else {
        CT_FONT_UI_SYSTEM
    };
    // SAFETY: Retained handle is stored on `cache.slots[entry_idx].color_font` and released in `release_coretext_entry`.
    let unscaled: *mut c_void =
        unsafe { CTFontCreateUIFontForLanguage(ui_font_kind, size_px, null()) };
    if !unscaled.is_null() {
        cache.slots[entry_idx].color_font = unscaled;
        return unscaled;
    }
    cache.slots[entry_idx].font
}

/// Resolves the active CoreText `CTFontRef` (primary or cached/cascaded fallback) and glyph index for `key`.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Borrowed thread-local CoreText cache.
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<(*mut c_void, u16, f64, f64, bool)>` - Tuple `(active_font, glyph_id, base_ascent, base_descent, is_fallback)` on success.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn resolve_coretext_active_font_and_glyph(
    cache: &mut CoreTextFontCache,
    key: GlyphKey,
) -> Option<(*mut c_void, u16, f64, f64, bool)> {
    let mut utf16_buf: [u16; 2] = [0; 2];
    let encoded: &[u16] = key.get_codepoint().encode_utf16(&mut utf16_buf);
    let count: isize = encoded.len() as isize;
    let prefer_color: bool = is_default_color_emoji_scalar(key.get_codepoint());
    let entry_idx: usize = lookup_or_create_coretext_entry(cache, key)?;
    let (base_font, base_ascent, base_descent): (*mut c_void, f64, f64) = {
        let entry: &CoreTextFontCacheEntry = &cache.slots[entry_idx];
        (entry.font, entry.ascent, entry.descent)
    };
    let lookup_base: *mut c_void = if prefer_color {
        coretext_true_size_font(cache, entry_idx, key)
    } else {
        base_font
    };
    // SAFETY: `base_font`, `lookup_base`, and cached fallback fonts are owned by this thread-local cache.
    unsafe {
        let mut glyphs: [u16; 2] = [0; 2];
        if !prefer_color {
            let found_primary: bool = CTFontGetGlyphsForCharacters(
                base_font,
                encoded.as_ptr(),
                glyphs.as_mut_ptr(),
                count,
            );
            if found_primary && glyphs[0] != 0 {
                return Some((base_font, glyphs[0], base_ascent, base_descent, false));
            }
            for fb_font in cache.slots[entry_idx].fallback_fonts.into_iter() {
                if !fb_font.is_null()
                    && (CTFontGetSymbolicTraits(fb_font) & CT_FONT_TRAIT_COLOR_GLYPHS) == 0
                    && CTFontGetGlyphsForCharacters(
                        fb_font,
                        encoded.as_ptr(),
                        glyphs.as_mut_ptr(),
                        count,
                    )
                    && glyphs[0] != 0
                {
                    #[cfg(test)]
                    THREAD_CORETEXT_FALLBACK_CACHE_HITS.with(|counter: &Cell<usize>| {
                        counter.set(counter.get().saturating_add(1));
                    });
                    return Some((fb_font, glyphs[0], base_ascent, base_descent, true));
                }
            }
        } else {
            for fb_font in cache.slots[entry_idx].fallback_fonts.into_iter() {
                if !fb_font.is_null()
                    && (CTFontGetSymbolicTraits(fb_font) & CT_FONT_TRAIT_COLOR_GLYPHS) != 0
                    && CTFontGetGlyphsForCharacters(
                        fb_font,
                        encoded.as_ptr(),
                        glyphs.as_mut_ptr(),
                        count,
                    )
                    && glyphs[0] != 0
                {
                    return Some((fb_font, glyphs[0], base_ascent, base_descent, true));
                }
            }
        }
        let cf_str: *mut c_void = CFStringCreateWithCharacters(null(), encoded.as_ptr(), count);
        if cf_str.is_null() {
            return None;
        }
        let range: CtRange = CtRange {
            location: 0,
            length: count,
        };
        #[cfg(test)]
        THREAD_CORETEXT_CASCADE_CALLS.with(|counter: &Cell<usize>| {
            counter.set(counter.get().saturating_add(1));
        });
        let mut cascaded: *mut c_void = CTFontCreateForString(lookup_base, cf_str, range);
        CFRelease(cf_str);
        if cascaded.is_null() {
            return None;
        }
        if prefer_color && (CTFontGetSymbolicTraits(cascaded) & CT_FONT_TRAIT_COLOR_GLYPHS) == 0 {
            let mut vs16_buf: [u16; 3] = [0; 3];
            vs16_buf[..encoded.len()].copy_from_slice(encoded);
            vs16_buf[encoded.len()] = 0xFE0F;
            let vs16_len: isize = (encoded.len() + 1) as isize;
            let vs16_str: *mut c_void =
                CFStringCreateWithCharacters(null(), vs16_buf.as_ptr(), vs16_len);
            if !vs16_str.is_null() {
                let vs16_range: CtRange = CtRange {
                    location: 0,
                    length: vs16_len,
                };
                let vs16_font: *mut c_void =
                    CTFontCreateForString(lookup_base, vs16_str, vs16_range);
                CFRelease(vs16_str);
                if !vs16_font.is_null() {
                    if (CTFontGetSymbolicTraits(vs16_font) & CT_FONT_TRAIT_COLOR_GLYPHS) != 0
                        && CTFontGetGlyphsForCharacters(
                            vs16_font,
                            encoded.as_ptr(),
                            glyphs.as_mut_ptr(),
                            count,
                        )
                        && glyphs[0] != 0
                    {
                        CFRelease(cascaded);
                        cascaded = vs16_font;
                    } else {
                        CFRelease(vs16_font);
                    }
                }
            }
        }
        if prefer_color && (CTFontGetSymbolicTraits(cascaded) & CT_FONT_TRAIT_COLOR_GLYPHS) == 0 {
            CFRelease(cascaded);
            return None;
        }
        let found_fallback: bool =
            CTFontGetGlyphsForCharacters(cascaded, encoded.as_ptr(), glyphs.as_mut_ptr(), count);
        if !found_fallback || glyphs[0] == 0 {
            CFRelease(cascaded);
            return None;
        }
        let fb_slots: &mut [*mut c_void; CORETEXT_FALLBACK_SLOTS] =
            &mut cache.slots[entry_idx].fallback_fonts;
        for &existing_fb in fb_slots.iter() {
            if !existing_fb.is_null()
                && (existing_fb == cascaded || CFEqual(existing_fb, cascaded) != 0)
            {
                CFRelease(cascaded);
                return Some((existing_fb, glyphs[0], base_ascent, base_descent, true));
            }
        }
        record_fallback_font_load();
        let mut stored: bool = false;
        for slot in fb_slots.iter_mut() {
            if slot.is_null() {
                *slot = cascaded;
                stored = true;
                break;
            }
        }
        if !stored {
            let last_idx: usize = CORETEXT_FALLBACK_SLOTS - 1;
            if !fb_slots[last_idx].is_null() {
                CFRelease(fb_slots[last_idx]);
            }
            fb_slots[last_idx] = cascaded;
        }
        Some((cascaded, glyphs[0], base_ascent, base_descent, true))
    }
}

/// Queries the exact Q28.4-quantized physical horizontal advance of `key` from Apple CoreText without allocating or rasterizing a bitmap.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<f32>` - Exact horizontal advance in physical pixels matching `RasterizedGlyph::advance_px()`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn measure_coretext_glyph_advance_px(key: GlyphKey) -> Option<f32> {
    if is_zero_width_or_combining(key.get_codepoint()) && !is_emoji_modifier(key.get_codepoint()) {
        return Some(0.0);
    }
    CORETEXT_FONT_CACHE
        .try_with(|cell: &RefCell<CoreTextFontCache>| {
            let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
            let (active_font, glyph_id, _, _, _): (*mut c_void, u16, f64, f64, bool) =
                resolve_coretext_active_font_and_glyph(&mut cache, key)?;
            let mut adv_size: CtSize = CtSize {
                width: 0.0,
                height: 0.0,
            };
            // SAFETY: `active_font` is retained inside `cache` for the duration of this borrow.
            let adv_f64: f64 = unsafe {
                CTFontGetAdvancesForGlyphs(
                    active_font,
                    CT_FONT_ORIENTATION_DEFAULT,
                    &glyph_id,
                    &mut adv_size,
                    1,
                )
            };
            let adv_q4: u32 = (adv_f64.max(0.0) * (GLYPH_ADVANCE_Q4_SCALE as f64))
                .round()
                .max(1.0) as u32;
            Some((adv_q4 as f32) * GLYPH_ADVANCE_Q4_INV)
        })
        .ok()
        .flatten()
}

/// Queries the exact Q28.4-quantized physical horizontal advance of a multi-codepoint grapheme cluster via CoreText `CTLine` without rasterizing a bitmap.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<f32>` - Exact horizontal advance in physical pixels matching `rasterize_coretext_cluster`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn measure_coretext_cluster_advance_px(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<f32> {
    let utf16: Vec<u16> = cluster.encode_utf16().collect();
    if utf16.is_empty() {
        return Some(0.0);
    }
    let style_key: GlyphKey = GlyphKey::from_text_style('A', physical_size, style);
    let expect_color: bool = is_emoji_presentation_cluster(cluster);
    CORETEXT_FONT_CACHE
        .try_with(|cell: &RefCell<CoreTextFontCache>| {
            let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
            let entry_idx: usize = lookup_or_create_coretext_entry(&mut cache, style_key)?;
            let base_font: *mut c_void = if expect_color {
                coretext_true_size_font(&mut cache, entry_idx, style_key)
            } else {
                cache.slots[entry_idx].font
            };
            // SAFETY: All temporary CoreFoundation and CoreText objects are explicitly released before returning.
            unsafe {
                let cf_str: *mut c_void =
                    CFStringCreateWithCharacters(null(), utf16.as_ptr(), utf16.len() as isize);
                if cf_str.is_null() {
                    return None;
                }
                let keys: [*const c_void; 1] = [kCTFontAttributeName];
                let values: [*const c_void; 1] = [base_font as *const c_void];
                let attrs: *mut c_void = CFDictionaryCreate(
                    null(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    1,
                    &raw const kCFTypeDictionaryKeyCallBacks,
                    &raw const kCFTypeDictionaryValueCallBacks,
                );
                if attrs.is_null() {
                    CFRelease(cf_str);
                    return None;
                }
                let attr_str: *mut c_void = CFAttributedStringCreate(null(), cf_str, attrs);
                CFRelease(attrs);
                CFRelease(cf_str);
                if attr_str.is_null() {
                    return None;
                }
                let line: *mut c_void = CTLineCreateWithAttributedString(attr_str);
                CFRelease(attr_str);
                if line.is_null() {
                    return None;
                }
                let mut line_ascent: f64 = 0.0;
                let mut line_descent: f64 = 0.0;
                let mut line_leading: f64 = 0.0;
                let adv_f64: f64 = CTLineGetTypographicBounds(
                    line,
                    &mut line_ascent,
                    &mut line_descent,
                    &mut line_leading,
                );
                CFRelease(line);
                let adv_q4: u32 = (adv_f64.max(0.0) * (GLYPH_ADVANCE_Q4_SCALE as f64))
                    .round()
                    .max(1.0) as u32;
                Some((adv_q4 as f32) * GLYPH_ADVANCE_Q4_INV)
            }
        })
        .ok()
        .flatten()
}

/// Rasterizes a single CoreText glyph into reusable `dst` staging storage, returning exact dimensions, rounded advance, Q28.4 subpixel advance, horizontal left-side bearing, and top-to-baseline distance.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Borrowed thread-local CoreText cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 or RGBA8 coverage buffer overwritten with exact glyph rows.
///
/// # Returns
///
/// - `Option<(u32, u32, u32, u32, i16, u16)>` - Tuple `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)` on success.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_entry_metrics_into(
    cache: &mut CoreTextFontCache,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32, u32, i16, u16)> {
    if is_zero_width_or_combining(key.get_codepoint()) && !is_emoji_modifier(key.get_codepoint()) {
        dst.clear();
        return Some((0, 0, 0, 0, 0, 0));
    }
    let (active_font, glyph_id, base_ascent, base_descent, is_fallback): (
        *mut c_void,
        u16,
        f64,
        f64,
        bool,
    ) = resolve_coretext_active_font_and_glyph(cache, key)?;
    // SAFETY: `active_font` and `scratch_ctx` are owned by this thread-local cache.
    unsafe {
        let mut adv_size: CtSize = CtSize {
            width: 0.0,
            height: 0.0,
        };
        let adv_f64: f64 = CTFontGetAdvancesForGlyphs(
            active_font,
            CT_FONT_ORIENTATION_DEFAULT,
            &glyph_id,
            &mut adv_size,
            1,
        );
        let mut bbox: CtRect = CtRect {
            origin: CtPoint { x: 0.0, y: 0.0 },
            size: CtSize {
                width: 0.0,
                height: 0.0,
            },
        };
        let _: CtRect = CTFontGetBoundingRectsForGlyphs(
            active_font,
            CT_FONT_ORIENTATION_DEFAULT,
            &glyph_id,
            &mut bbox,
            1,
        );
        let advance: u32 = adv_f64.round().max(1.0) as u32;
        let advance_q4: u32 = (adv_f64.max(0.0) * (GLYPH_ADVANCE_Q4_SCALE as f64))
            .round()
            .max(1.0) as u32;
        let bearing_x: i16 = if bbox.origin.x.is_finite() && bbox.origin.x < 0.0 {
            (bbox.origin.x.floor() as i32).clamp(i16::MIN as i32, 0) as i16
        } else {
            0
        };
        let draw_x: f64 = 1.0 - (bearing_x as f64);
        let ink_right: f64 = if bbox.origin.x.is_finite() && bbox.size.width.is_finite() {
            (draw_x + bbox.origin.x + bbox.size.width).ceil() + 1.0
        } else {
            0.0
        };
        let out_w: u32 = (draw_x + adv_f64.ceil() + 2.0).max(ink_right).max(4.0) as u32;
        let (eff_ascent, eff_descent): (f64, f64) = if is_fallback {
            (
                base_ascent.max(CTFontGetAscent(active_font)),
                base_descent.max(CTFontGetDescent(active_font)),
            )
        } else {
            (base_ascent, base_descent)
        };
        let out_h: u32 = (eff_ascent + eff_descent).ceil().max(8.0) as u32 + 2;
        let baseline_y: u16 = ((out_h as f64) - (eff_descent.ceil() + 1.0))
            .round()
            .clamp(1.0, (out_h as f64).min(u16::MAX as f64)) as u16;
        let out_w_usize: usize = out_w as usize;
        let out_h_usize: usize = out_h as usize;
        let pixel_count: usize = out_w_usize * out_h_usize;
        if key.get_codepoint() == ' ' {
            dst.clear();
            dst.resize(pixel_count, 0);
            return Some((out_w, out_h, advance, advance_q4, 0, baseline_y));
        }
        let is_color_font: bool =
            (CTFontGetSymbolicTraits(active_font) & CT_FONT_TRAIT_COLOR_GLYPHS) != 0;
        if is_color_font {
            let color_h: u32 = out_h;
            let color_w: u32 = (adv_f64.ceil() + 4.0).max(ink_right).max(color_h as f64) as u32;
            let color_w_usize: usize = color_w as usize;
            let color_h_usize: usize = color_h as usize;
            let rgba_ctx: *mut c_void =
                ensure_coretext_rgba_scratch_context(cache, color_w_usize, color_h_usize)?;
            let rgba_w: usize = cache.rgba_scratch_w;
            let rgba_h: usize = cache.rgba_scratch_h;
            let clip_rect: CtRect = CtRect {
                origin: CtPoint {
                    x: 0.0,
                    y: (rgba_h - color_h_usize) as f64,
                },
                size: CtSize {
                    width: color_w_usize as f64,
                    height: color_h_usize as f64,
                },
            };
            let pos: CtPoint = CtPoint {
                x: draw_x,
                y: ((rgba_h - color_h_usize) as f64) + eff_descent.ceil() + 1.0,
            };
            CGContextSaveGState(rgba_ctx);
            CGContextClipToRect(rgba_ctx, clip_rect);
            CTFontDrawGlyphs(active_font, &glyph_id, &pos, 1, rgba_ctx);
            CGContextRestoreGState(rgba_ctx);
            dst.clear();
            dst.reserve(color_w_usize * color_h_usize * 4);
            let row_bytes: usize = color_w_usize * 4;
            for row in 0..color_h_usize {
                let src_off: usize = row * rgba_w * 4;
                let row_slice: &mut [u8] =
                    &mut cache.rgba_scratch_buf[src_off..src_off + row_bytes];
                unpremultiply_coretext_rgba_row(row_slice, dst);
            }
            return Some((color_w, color_h, advance, advance_q4, bearing_x, baseline_y));
        }
        let cg_ctx: *mut c_void = ensure_coretext_scratch_context(cache, out_w_usize, out_h_usize)?;
        let scratch_w: usize = cache.scratch_w;
        let scratch_h: usize = cache.scratch_h;
        let clip_rect: CtRect = CtRect {
            origin: CtPoint {
                x: 0.0,
                y: (scratch_h - out_h_usize) as f64,
            },
            size: CtSize {
                width: out_w_usize as f64,
                height: out_h_usize as f64,
            },
        };
        let pos: CtPoint = CtPoint {
            x: draw_x,
            y: ((scratch_h - out_h_usize) as f64) + eff_descent.ceil() + 1.0,
        };
        CGContextSaveGState(cg_ctx);
        CGContextClipToRect(cg_ctx, clip_rect);
        CTFontDrawGlyphs(active_font, &glyph_id, &pos, 1, cg_ctx);
        CGContextRestoreGState(cg_ctx);
        dst.clear();
        dst.reserve(pixel_count);
        for row in 0..out_h_usize {
            let src_off: usize = row * scratch_w;
            let row_slice: &mut [u8] = &mut cache.scratch_buf[src_off..src_off + out_w_usize];
            dst.extend_from_slice(row_slice);
            row_slice.fill(0);
        }
        Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y))
    }
}

/// Rasterizes a single CoreText glyph into reusable `dst` staging storage, clipping and clearing only the exact `(out_w, out_h)` dirty bbox.
///
/// # Arguments
///
/// - `&mut CoreTextFontCache` - Borrowed thread-local CoreText cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 coverage buffer overwritten with exact glyph rows.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(out_w, out_h, advance)` on success.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_entry_into(
    cache: &mut CoreTextFontCache,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32)> {
    let (out_w, out_h, advance, _, _, _): (u32, u32, u32, u32, i16, u16) =
        rasterize_coretext_entry_metrics_into(cache, key, dst)?;
    Some((out_w, out_h, advance))
}

/// Rasterizes a Unicode or ASCII glyph using cached Apple CoreText + persistent CoreGraphics scratch context directly into `dst`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 destination buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(width, height, advance)` or `None` on FFI failure.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_glyph_into(key: GlyphKey, dst: &mut Vec<u8>) -> Option<(u32, u32, u32)> {
    CORETEXT_FONT_CACHE.with(|cell: &RefCell<CoreTextFontCache>| {
        let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
        rasterize_coretext_entry_into(&mut cache, key, dst)
    })
}

/// Rasterizes a Unicode or ASCII glyph using cached Apple CoreText + persistent CoreGraphics scratch context without zero-initializing the output buffer.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased coverage bitmap or `None` on FFI failure.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    CORETEXT_FONT_CACHE.with(|cell: &RefCell<CoreTextFontCache>| {
        let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
        let mut coverage: Vec<u8> = Vec::new();
        let (out_w, out_h, advance, advance_q4, bearing_x, baseline_y): (
            u32,
            u32,
            u32,
            u32,
            i16,
            u16,
        ) = rasterize_coretext_entry_metrics_into(&mut cache, key, &mut coverage)?;
        Some(rasterized_glyph_with_metrics(
            out_w,
            out_h,
            advance,
            coverage,
            (advance_q4, bearing_x, baseline_y),
        ))
    })
}

/// Shapes a directional text run via Apple CoreText `CTLineGetGlyphRuns` and returns logical per-grapheme advances.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical advances aligned 1:1 with `next_grapheme_boundary`, or `None` if unavailable.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
pub(crate) fn shape_coretext_run(text: &str, style: TextStyle, _rtl: bool) -> Option<Vec<f32>> {
    if text.is_empty() {
        return Some(Vec::new());
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 {
        return None;
    }
    let scale: f32 = native_text_metrics_scale();
    let inv_scale: f32 = 1.0 / scale;
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    let phys_size: f32 = quantize_physical_font_size(raw_fs * scale);
    let mut u16_starts: Vec<usize> = Vec::new();
    let mut is_zw: Vec<bool> = Vec::new();
    let mut utf16: Vec<u16> = Vec::with_capacity(text.len());
    let mut byte_idx: usize = 0;
    while byte_idx < text.len() {
        let next_idx: usize = next_grapheme_boundary(text, byte_idx);
        let cluster: &str = &text[byte_idx..next_idx];
        byte_idx = next_idx;
        u16_starts.push(utf16.len());
        let zw: bool = cluster
            .chars()
            .all(|ch: char| is_zero_width_or_combining(ch) && !is_emoji_modifier(ch));
        is_zw.push(zw);
        utf16.extend(cluster.encode_utf16());
    }
    let style_key: GlyphKey = GlyphKey::from_text_style('A', phys_size, style);
    CORETEXT_FONT_CACHE
        .try_with(|cell: &RefCell<CoreTextFontCache>| {
            let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
            let entry_idx: usize = lookup_or_create_coretext_entry(&mut cache, style_key)?;
            let base_font: *mut c_void = cache.slots[entry_idx].font;
            // SAFETY: Every CoreFoundation and CoreText object created below is released before returning.
            unsafe {
                let cf_str: *mut c_void =
                    CFStringCreateWithCharacters(null(), utf16.as_ptr(), utf16.len() as isize);
                if cf_str.is_null() {
                    return None;
                }
                let keys: [*const c_void; 1] = [kCTFontAttributeName];
                let values: [*const c_void; 1] = [base_font as *const c_void];
                let attrs: *mut c_void = CFDictionaryCreate(
                    null(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    1,
                    &raw const kCFTypeDictionaryKeyCallBacks,
                    &raw const kCFTypeDictionaryValueCallBacks,
                );
                if attrs.is_null() {
                    CFRelease(cf_str);
                    return None;
                }
                let attr_str: *mut c_void = CFAttributedStringCreate(null(), cf_str, attrs);
                CFRelease(attrs);
                CFRelease(cf_str);
                if attr_str.is_null() {
                    return None;
                }
                let line: *mut c_void = CTLineCreateWithAttributedString(attr_str);
                CFRelease(attr_str);
                if line.is_null() {
                    return None;
                }
                let mut out: Vec<f32> = vec![0.0; u16_starts.len()];
                let runs_arr: *const c_void = CTLineGetGlyphRuns(line);
                if !runs_arr.is_null() {
                    let run_count: isize = CFArrayGetCount(runs_arr);
                    for r_idx in 0..run_count {
                        let run_ref: *const c_void = CFArrayGetValueAtIndex(runs_arr, r_idx);
                        if run_ref.is_null() {
                            continue;
                        }
                        let g_count: isize = CTRunGetGlyphCount(run_ref);
                        if g_count <= 0 {
                            continue;
                        }
                        let gn: usize = g_count as usize;
                        let mut advs: Vec<CtSize> = vec![
                            CtSize {
                                width: 0.0,
                                height: 0.0,
                            };
                            gn
                        ];
                        let mut indices: Vec<isize> = vec![0; gn];
                        let full: CtRange = CtRange {
                            location: 0,
                            length: 0,
                        };
                        CTRunGetAdvances(run_ref, full, advs.as_mut_ptr());
                        CTRunGetStringIndices(run_ref, full, indices.as_mut_ptr());
                        for (adv, &str_idx) in advs.iter().zip(indices.iter()) {
                            if str_idx >= 0 {
                                let bucket: usize = u16_starts
                                    .partition_point(|&s: &usize| s <= (str_idx as usize))
                                    .saturating_sub(1);
                                if bucket < out.len() && adv.width.is_finite() && adv.width > 0.0 {
                                    out[bucket] += (adv.width as f32) * inv_scale;
                                }
                            }
                        }
                    }
                }
                CFRelease(line);
                for (adv_slot, &zw) in out.iter_mut().zip(is_zw.iter()) {
                    if !zw {
                        *adv_slot = (*adv_slot + letter_spacing).max(0.0);
                    }
                }
                Some(out)
            }
        })
        .ok()
        .flatten()
}

/// Rasterizes a multi-codepoint extended grapheme cluster (ZWJ emoji, flags, skin-tone sequences, VS16 emoji, or combining marks) using Apple CoreText `CTLine`.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Straight RGBA8 bitmap for color emoji or alpha8 bitmap for monochrome combining clusters.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_cluster(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    let utf16: Vec<u16> = cluster.encode_utf16().collect();
    if utf16.is_empty() {
        return Some(RasterizedGlyph::new(0, 0, 0, Vec::new()));
    }
    let style_key: GlyphKey = GlyphKey::from_text_style('A', physical_size, style);
    let expect_color: bool = is_emoji_presentation_cluster(cluster);
    CORETEXT_FONT_CACHE.with(|cell: &RefCell<CoreTextFontCache>| {
        let mut cache: RefMut<'_, CoreTextFontCache> = cell.try_borrow_mut().ok()?;
        let entry_idx: usize = lookup_or_create_coretext_entry(&mut cache, style_key)?;
        let (base_font, base_ascent, base_descent): (*mut c_void, f64, f64) = {
            let entry: &CoreTextFontCacheEntry = &cache.slots[entry_idx];
            (entry.font, entry.ascent, entry.descent)
        };
        let cluster_font: *mut c_void = if expect_color {
            coretext_true_size_font(&mut cache, entry_idx, style_key)
        } else {
            base_font
        };
        // SAFETY: All created CoreFoundation and CoreText objects are explicitly released before returning.
        unsafe {
            let cf_str: *mut c_void =
                CFStringCreateWithCharacters(null(), utf16.as_ptr(), utf16.len() as isize);
            if cf_str.is_null() {
                return None;
            }
            let keys: [*const c_void; 2] = [
                kCTFontAttributeName,
                kCTForegroundColorFromContextAttributeName,
            ];
            let values: [*const c_void; 2] = [cluster_font as *const c_void, kCFBooleanTrue];
            let attrs: *mut c_void = CFDictionaryCreate(
                null(),
                keys.as_ptr(),
                values.as_ptr(),
                2,
                &raw const kCFTypeDictionaryKeyCallBacks,
                &raw const kCFTypeDictionaryValueCallBacks,
            );
            if attrs.is_null() {
                CFRelease(cf_str);
                return None;
            }
            let attr_str: *mut c_void = CFAttributedStringCreate(null(), cf_str, attrs);
            CFRelease(attrs);
            CFRelease(cf_str);
            if attr_str.is_null() {
                return None;
            }
            let line: *mut c_void = CTLineCreateWithAttributedString(attr_str);
            CFRelease(attr_str);
            if line.is_null() {
                return None;
            }
            let mut line_ascent: f64 = 0.0;
            let mut line_descent: f64 = 0.0;
            let mut line_leading: f64 = 0.0;
            let adv_f64: f64 = CTLineGetTypographicBounds(
                line,
                &mut line_ascent,
                &mut line_descent,
                &mut line_leading,
            );
            let identity: CtAffineTransform = CtAffineTransform {
                a: 1.0,
                b: 0.0,
                c: 0.0,
                d: 1.0,
                tx: 0.0,
                ty: 0.0,
            };
            let Some(probe_ctx) = ensure_coretext_rgba_scratch_context(&mut cache, 8, 8) else {
                CFRelease(line);
                return None;
            };
            CGContextSetTextMatrix(probe_ctx, identity);
            CGContextSetTextPosition(probe_ctx, 0.0, 0.0);
            let ink: CtRect = CTLineGetImageBounds(line, probe_ctx);
            let mut eff_ascent: f64 = base_ascent.max(line_ascent);
            let mut eff_descent: f64 = base_descent.max(line_descent);
            if ink.origin.y.is_finite() && ink.size.height.is_finite() && ink.size.height > 0.0 {
                eff_descent = eff_descent.max(-ink.origin.y);
                eff_ascent = eff_ascent.max(ink.origin.y + ink.size.height);
            }
            let bearing_x: i16 = if ink.origin.x.is_finite() && ink.origin.x < 0.0 {
                (ink.origin.x.floor() as i32).clamp(i16::MIN as i32, 0) as i16
            } else {
                0
            };
            let draw_x: f64 = 1.0 - (bearing_x as f64);
            let ink_right: f64 = if ink.origin.x.is_finite() && ink.size.width.is_finite() {
                (draw_x + ink.origin.x + ink.size.width).ceil() + 1.0
            } else {
                0.0
            };
            let advance: u32 = adv_f64.round().max(1.0) as u32;
            let advance_q4: u32 = (adv_f64.max(0.0) * (GLYPH_ADVANCE_Q4_SCALE as f64))
                .round()
                .max(1.0) as u32;
            let out_h: u32 = ((eff_ascent + eff_descent).ceil().clamp(8.0, 4094.0) as u32) + 2;
            let baseline_y: u16 = ((out_h as f64) - (eff_descent.ceil() + 1.0))
                .round()
                .clamp(1.0, (out_h as f64).min(u16::MAX as f64))
                as u16;
            let out_w: u32 = (draw_x + adv_f64.ceil() + 2.0)
                .max(ink_right)
                .clamp(4.0, 4096.0) as u32;
            let out_w_usize: usize = out_w as usize;
            let out_h_usize: usize = out_h as usize;
            let Some(rgba_ctx) =
                ensure_coretext_rgba_scratch_context(&mut cache, out_w_usize, out_h_usize)
            else {
                CFRelease(line);
                return None;
            };
            let rgba_w: usize = cache.rgba_scratch_w;
            let rgba_h: usize = cache.rgba_scratch_h;
            let clip_rect: CtRect = CtRect {
                origin: CtPoint {
                    x: 0.0,
                    y: (rgba_h - out_h_usize) as f64,
                },
                size: CtSize {
                    width: out_w_usize as f64,
                    height: out_h_usize as f64,
                },
            };
            CGContextSaveGState(rgba_ctx);
            CGContextClipToRect(rgba_ctx, clip_rect);
            CGContextSetTextMatrix(rgba_ctx, identity);
            CGContextSetRGBFillColor(rgba_ctx, 1.0, 1.0, 1.0, 1.0);
            CGContextSetTextPosition(
                rgba_ctx,
                draw_x,
                ((rgba_h - out_h_usize) as f64) + eff_descent.ceil() + 1.0,
            );
            CTLineDraw(line, rgba_ctx);
            CGContextRestoreGState(rgba_ctx);
            CFRelease(line);
            let row_bytes: usize = out_w_usize * 4;
            let mut is_chromatic: bool = false;
            for row in 0..out_h_usize {
                let src_off: usize = row * rgba_w * 4;
                let row_slice: &[u8] = &cache.rgba_scratch_buf[src_off..src_off + row_bytes];
                for px in row_slice.as_chunks::<4>().0.iter() {
                    if px[3] > 8 && (px[0] != px[1] || px[1] != px[2] || px[3].abs_diff(px[0]) > 12)
                    {
                        is_chromatic = true;
                        break;
                    }
                }
                if is_chromatic {
                    break;
                }
            }
            if is_chromatic {
                let mut rgba_out: Vec<u8> = Vec::with_capacity(out_w_usize * out_h_usize * 4);
                for row in 0..out_h_usize {
                    let src_off: usize = row * rgba_w * 4;
                    let row_slice: &mut [u8] =
                        &mut cache.rgba_scratch_buf[src_off..src_off + row_bytes];
                    unpremultiply_coretext_rgba_row(row_slice, &mut rgba_out);
                }
                return Some(rasterized_glyph_with_metrics(
                    out_w,
                    out_h,
                    advance,
                    rgba_out,
                    (advance_q4, bearing_x, baseline_y),
                ));
            }
            let mut alpha_out: Vec<u8> = Vec::with_capacity(out_w_usize * out_h_usize);
            for row in 0..out_h_usize {
                let src_off: usize = row * rgba_w * 4;
                let row_slice: &mut [u8] =
                    &mut cache.rgba_scratch_buf[src_off..src_off + row_bytes];
                for px in row_slice.as_chunks_mut::<4>().0.iter_mut() {
                    alpha_out.push(px[3]);
                    *px = [0, 0, 0, 0];
                }
            }
            Some(rasterized_glyph_with_metrics(
                out_w,
                out_h,
                advance,
                alpha_out,
                (advance_q4, bearing_x, baseline_y),
            ))
        }
    })
}

/// Batch-rasterizes missing CoreText glyphs under a single thread-local cache borrow.
///
/// # Arguments
///
/// - `&[GlyphKey]` - Slice of missing glyph keys.
///
/// # Returns
///
/// - `Vec<Option<RasterizedGlyph>>` - Rasterized glyph results aligned 1:1 with `keys`.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
fn rasterize_coretext_batch(keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
    CORETEXT_FONT_CACHE
        .try_with(|cell: &RefCell<CoreTextFontCache>| {
            let Ok(mut cache) = cell.try_borrow_mut() else {
                return vec![None; keys.len()];
            };
            let mut results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
            for &key in keys.iter() {
                let mut coverage: Vec<u8> = Vec::new();
                if let Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y)) =
                    rasterize_coretext_entry_metrics_into(&mut cache, key, &mut coverage)
                {
                    results.push(Some(rasterized_glyph_with_metrics(
                        out_w,
                        out_h,
                        advance,
                        coverage,
                        (advance_q4, bearing_x, baseline_y),
                    )));
                } else {
                    results.push(None);
                }
            }
            results
        })
        .unwrap_or_else(|_| vec![None; keys.len()])
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Dynamically loads a Windows DLL by ANSI module name.
    ///
    /// # Arguments
    ///
    /// - `*const u8` - Null-terminated ANSI DLL file name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Module handle, or null on failure.
    fn LoadLibraryA(lp_lib_file_name: *const u8) -> *mut c_void;
    /// Resolves an exported symbol address from a loaded Windows module handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Loaded DLL module handle.
    /// - `*const u8` - Null-terminated ANSI procedure name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Exported function pointer, or null when missing.
    fn GetProcAddress(h_module: *mut c_void, lp_proc_name: *const u8) -> *mut c_void;
}

#[cfg(target_os = "windows")]
#[link(name = "gdi32")]
unsafe extern "system" {
    /// Creates a Win32 memory device context compatible with the screen.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Reference device context handle (null for screen).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Created memory `HDC`.
    fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
    /// Deletes a Win32 device context handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Device context handle to delete.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn DeleteDC(hdc: *mut c_void) -> i32;
    /// Selects a GDI object into a device context.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Target `HDC`.
    /// - `*mut c_void` - GDI object handle (`HFONT`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Previously selected GDI object handle.
    fn SelectObject(hdc: *mut c_void, half_extent: *mut c_void) -> *mut c_void;
    /// Deletes a GDI object handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - GDI object handle to delete.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn DeleteObject(ho: *mut c_void) -> i32;
    /// Creates a logical Win32 font handle.
    ///
    /// # Arguments
    ///
    /// - `i32` - Character cell height.
    /// - `i32` - Average character width (`0` for default).
    /// - `i32` - Escapement angle.
    /// - `i32` - Orientation angle.
    /// - `i32` - Font weight (`400` normal, `700` bold).
    /// - `u32` - Italic flag.
    /// - `u32` - Underline flag.
    /// - `u32` - Strikeout flag.
    /// - `u32` - Character set constant.
    /// - `u32` - Output precision.
    /// - `u32` - Clip precision.
    /// - `u32` - Output quality.
    /// - `u32` - Pitch and family flags.
    /// - `*const u16` - Null-terminated UTF-16 face name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Created `HFONT` handle.
    fn CreateFontW(
        c_height: i32,
        c_width: i32,
        c_escapement: i32,
        c_orientation: i32,
        c_weight: i32,
        b_italic: u32,
        b_underline: u32,
        b_strike_out: u32,
        i_char_set: u32,
        i_out_precision: u32,
        i_clip_precision: u32,
        i_quality: u32,
        i_pitch_and_family: u32,
        psz_face_name: *const u16,
    ) -> *mut c_void;
    /// Queries typographic ascent and descent metrics for the selected Win32 font.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Device context handle.
    /// - `*mut WinTextMetricW` - Output text metrics structure.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn GetTextMetricsW(hdc: *mut c_void, lptm: *mut WinTextMetricW) -> i32;
    /// Extracts a grayscale glyph bitmap and metrics via Win32 GDI.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Device context handle.
    /// - `u32` - Unicode character code.
    /// - `u32` - Glyph format (`WIN_GGO_GRAY8_BITMAP`).
    /// - `*mut WinGlyphMetrics` - Output glyph metrics struct.
    /// - `u32` - Output buffer capacity in bytes.
    /// - `*mut c_void` - Output bitmap buffer pointer.
    /// - `*const WinMat2` - 2x2 transformation matrix.
    ///
    /// # Returns
    ///
    /// - `u32` - Buffer size required/written, or `u32::MAX` on error.
    fn GetGlyphOutlineW(
        hdc: *mut c_void,
        u_char: u32,
        fu_format: u32,
        lpgm: *mut WinGlyphMetrics,
        cj_buffer: u32,
        pv_buffer: *mut c_void,
        lpmat2: *const WinMat2,
    ) -> u32;
}

/// Lazily loads `dwrite.dll` and resolves `DWriteCreateFactory` once per process on first glyph miss.
///
/// # Returns
///
/// - `Option<DirectWriteLib>` - Cached DirectWrite entry point when `dwrite.dll` is present.
#[cfg(target_os = "windows")]
fn load_dwrite_lib() -> Option<DirectWriteLib> {
    *DWRITE_LIB.get_or_init(|| {
        // SAFETY: Loads standard Windows `dwrite.dll` lazily and resolves `DWriteCreateFactory`.
        unsafe {
            let module: *mut c_void = LoadLibraryA(WIN_DWRITE_DLL_NAME.as_ptr());
            if module.is_null() {
                return None;
            }
            let sym: *mut c_void = GetProcAddress(module, WIN_DWRITE_CREATE_FACTORY_SYM.as_ptr());
            if sym.is_null() {
                return None;
            }
            let create_factory: WinDWriteCreateFactoryFn = transmute(sym);
            Some(DirectWriteLib { create_factory })
        }
    })
}

/// Releases a COM interface pointer via `IUnknown::Release` when non-null.
///
/// # Arguments
///
/// - `*mut c_void` - COM interface pointer to release (may be null).
#[cfg(target_os = "windows")]
unsafe fn com_release(ptr: *mut c_void) {
    if !ptr.is_null() {
        // SAFETY: `ptr` points to a live Windows COM interface whose vtable slot 2 is `IUnknown::Release`.
        unsafe {
            let vtable: *const *const c_void = *(ptr as *const *const *const c_void);
            if !vtable.is_null() {
                let release_fn: WinComReleaseFn = transmute(*vtable.add(2));
                let _: u32 = release_fn(ptr);
            }
        }
    }
}

/// Queries a secondary COM interface from `ptr` via `IUnknown::QueryInterface`.
///
/// # Arguments
///
/// - `*mut c_void` - Source COM interface pointer (may be null).
/// - `(u32, u16, u16, [u8; 8])` - Target COM interface GUID components.
///
/// # Returns
///
/// - `*mut c_void` - Retained target interface pointer, or null when unsupported.
#[cfg(target_os = "windows")]
unsafe fn com_query_interface(
    ptr: *mut c_void,
    iid_tuple: (u32, u16, u16, [u8; 8]),
) -> *mut c_void {
    if ptr.is_null() {
        return null_mut();
    }
    // SAFETY: `ptr` points to a live Windows COM interface whose vtable slot 0 is `IUnknown::QueryInterface`.
    unsafe {
        let vtable: *const *const c_void = *(ptr as *const *const *const c_void);
        if vtable.is_null() {
            return null_mut();
        }
        let qi_fn: WinComQueryInterfaceFn = transmute(*vtable);
        let iid: WinGuid = WinGuid {
            data1: iid_tuple.0,
            data2: iid_tuple.1,
            data3: iid_tuple.2,
            data4: iid_tuple.3,
        };
        let mut out: *mut c_void = null_mut();
        let hr: i32 = qi_fn(ptr, &iid, &mut out);
        if hr >= 0 && !out.is_null() {
            out
        } else {
            null_mut()
        }
    }
}

/// Lazily initializes the thread-local COM `IDWriteFactory`, `IDWriteFactory2`, and optional `IDWriteFactory4` on first glyph miss (never during startup).
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Windows font cache.
#[cfg(target_os = "windows")]
fn ensure_dwrite_factory(cache: &mut Win32FontCache) {
    if cache.dwrite_attempted {
        return;
    }
    cache.dwrite_attempted = true;
    let Some(lib) = load_dwrite_lib() else {
        return;
    };
    let iid: WinGuid = WinGuid {
        data1: WIN_IID_IDWRITE_FACTORY.0,
        data2: WIN_IID_IDWRITE_FACTORY.1,
        data3: WIN_IID_IDWRITE_FACTORY.2,
        data4: WIN_IID_IDWRITE_FACTORY.3,
    };
    let mut factory: *mut c_void = null_mut();
    // SAFETY: `DWriteCreateFactory` writes a valid COM `IDWriteFactory` pointer when returning `S_OK` (`>= 0`).
    let hr: i32 =
        unsafe { (lib.create_factory)(WIN_DWRITE_FACTORY_TYPE_SHARED, &iid, &mut factory) };
    if hr >= 0 && !factory.is_null() {
        cache.dwrite_factory = factory;
        // SAFETY: Queries optional `IDWriteFactory2` and `IDWriteFactory4` interfaces from the live factory.
        unsafe {
            cache.dwrite_factory2 = com_query_interface(factory, WIN_IID_IDWRITE_FACTORY2);
            cache.dwrite_factory4 = com_query_interface(factory, WIN_IID_IDWRITE_FACTORY4);
        }
    }
}

/// Computes a 6-bit open-addressed index hash for a Win32 `style_sig`.
///
/// # Arguments
///
/// - `u32` - Packed glyph style signature.
///
/// # Returns
///
/// - `usize` - Starting bucket in `0..WIN32_FONT_INDEX_CAP`.
#[cfg(target_os = "windows")]
#[inline(always)]
#[must_use]
fn win32_hash_style(style_sig: u32) -> usize {
    ((style_sig.wrapping_mul(0x9E37_79B1)) >> 26) as usize
}

/// Rebuilds the 64-byte open-addressed `Win32FontCache::index` table with zero tombstones.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Win32 cache to re-index.
#[cfg(target_os = "windows")]
fn win32_rebuild_index(cache: &mut Win32FontCache) {
    cache.index.fill(WIN32_INDEX_EMPTY);
    let mask: usize = WIN32_FONT_INDEX_CAP - 1;
    for slot_idx in 0..cache.count {
        let sig: u32 = cache.slots[slot_idx].style_sig;
        let mut bucket: usize = win32_hash_style(sig) & mask;
        while cache.index[bucket] != WIN32_INDEX_EMPTY {
            bucket = (bucket + 1) & mask;
        }
        cache.index[bucket] = slot_idx as u8;
    }
}

/// Releases cached Windows Win32 `HFONT` handles, DirectWrite COM factories/formats, and persistent memory `HDC`.
///
/// # Arguments
///
/// - `*mut c_void` - Cached memory `HDC` handle (may be null).
/// - `(*mut c_void, *mut c_void, *mut c_void)` - DirectWrite `(factory, factory2, factory4)` COM pointers.
/// - `&mut [WinDWriteFormatSlot]` - Cached `IDWriteTextFormat` COM slots to release.
/// - `&mut [Win32FontCacheEntry]` - Active cached `HFONT` entries to delete.
#[cfg(target_os = "windows")]
pub(crate) fn release_win32_cache(
    hdc: *mut c_void,
    dwrite_factories: (*mut c_void, *mut c_void, *mut c_void),
    dwrite_formats: &mut [WinDWriteFormatSlot],
    slots: &mut [Win32FontCacheEntry],
) {
    let (dwrite_factory, dwrite_factory2, dwrite_factory4): (
        *mut c_void,
        *mut c_void,
        *mut c_void,
    ) = dwrite_factories;
    // SAFETY: Every cached handle was created by Win32 GDI/DirectWrite and owned exclusively by this thread-local cache.
    unsafe {
        for entry in slots.iter_mut() {
            if !entry.hfont.is_null() {
                let _: i32 = DeleteObject(entry.hfont);
                entry.hfont = null_mut();
            }
        }
        for fmt_slot in dwrite_formats.iter_mut() {
            if !fmt_slot.format.is_null() {
                com_release(fmt_slot.format);
                fmt_slot.format = null_mut();
                fmt_slot.style_sig = 0;
            }
        }
        com_release(dwrite_factory4);
        com_release(dwrite_factory2);
        com_release(dwrite_factory);
        if !hdc.is_null() {
            let _: i32 = DeleteDC(hdc);
        }
    }
}

/// Tests whether a Windows COM `WinGuid` matches the given `(data1, data2, data3, data4)` tuple.
///
/// # Arguments
///
/// - `&WinGuid` - Incoming interface GUID reference.
/// - `(u32, u16, u16, [u8; 8])` - Target constant GUID tuple.
///
/// # Returns
///
/// - `bool` - `true` when all 16 bytes match.
#[cfg(target_os = "windows")]
#[must_use]
fn dwrite_guid_eq(guid: &WinGuid, expected: (u32, u16, u16, [u8; 8])) -> bool {
    guid.data1 == expected.0
        && guid.data2 == expected.1
        && guid.data3 == expected.2
        && guid.data4 == expected.3
}

/// Resolves or creates a cached DirectWrite `IDWriteTextFormat` keyed by quantized `style_sig` inside `cache`.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Windows font cache holding `dwrite_factory`.
/// - `TextStyle` - Active typography style.
/// - `f32` - Effective physical font size in pixels.
///
/// # Returns
///
/// - `*mut c_void` - Borrowed `IDWriteTextFormat` pointer, or null if unavailable.
#[cfg(target_os = "windows")]
fn lookup_or_create_dwrite_format(
    cache: &mut Win32FontCache,
    style: TextStyle,
    physical_size: f32,
) -> *mut c_void {
    if cache.dwrite_factory.is_null() {
        return null_mut();
    }
    let size_px: f32 = physical_size.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let size_tenths: u16 = (size_px * 10.0 + 0.5) as u16;
    let bold: bool = style.get_weight().is_bold();
    let family: FontFamily = style.get_family();
    let italic: bool = style.get_italic();
    let style_sig: u32 = GlyphAtlas::pack_style_sig(size_tenths, bold, family, italic);
    for slot in cache.dwrite_formats.iter_mut() {
        if slot.style_sig == style_sig && !slot.format.is_null() {
            slot.referenced = true;
            return slot.format;
        }
    }
    let family_ptr: *const u16 = match family {
        FontFamily::Monospace => WIN_FONT_MONO_UTF16.as_ptr(),
        FontFamily::Serif => WIN_FONT_SERIF_UTF16.as_ptr(),
        FontFamily::Sans => WIN_FONT_NAME_UTF16.as_ptr(),
    };
    let weight: u32 = if bold {
        WIN_FW_BOLD as u32
    } else {
        WIN_FW_NORMAL as u32
    };
    let font_style: u32 = if italic {
        WIN_DWRITE_STYLE_ITALIC
    } else {
        WIN_DWRITE_STYLE_NORMAL
    };
    // SAFETY: Invokes `IDWriteFactory::CreateTextFormat` (slot 15) and `IDWriteTextFormat::SetWordWrapping` (slot 5).
    unsafe {
        let vtable: *const *const c_void = *(cache.dwrite_factory as *const *const *const c_void);
        if vtable.is_null() {
            return null_mut();
        }
        let create_fmt: WinDWriteCreateTextFormatFn = transmute(*vtable.add(15));
        let mut fmt_ptr: *mut c_void = null_mut();
        let hr: i32 = create_fmt(
            cache.dwrite_factory,
            family_ptr,
            null_mut(),
            weight,
            font_style,
            WIN_DWRITE_STRETCH_NORMAL,
            size_px,
            WIN_DWRITE_LOCALE_EN_US_UTF16.as_ptr(),
            &mut fmt_ptr,
        );
        if hr < 0 || fmt_ptr.is_null() {
            return null_mut();
        }
        let fmt_vtbl: *const *const c_void = *(fmt_ptr as *const *const *const c_void);
        if !fmt_vtbl.is_null() {
            let set_wrap: WinDWriteSetU32PropertyFn = transmute(*fmt_vtbl.add(5));
            let _: i32 = set_wrap(fmt_ptr, WIN_DWRITE_WORD_WRAPPING_NO_WRAP);
        }
        record_primary_font_bind();
        let free_opt: Option<usize> = cache
            .dwrite_formats
            .iter()
            .position(|slot: &WinDWriteFormatSlot| slot.format.is_null());
        let target_idx: usize = match free_opt {
            Some(idx) => idx,
            None => {
                let mask: usize = WIN_DWRITE_FORMAT_CACHE_SLOTS - 1;
                let victim: usize = loop {
                    let hand: usize = cache.dwrite_format_hand & mask;
                    cache.dwrite_format_hand = hand.wrapping_add(1) & mask;
                    if !cache.dwrite_formats[hand].referenced {
                        break hand;
                    }
                    cache.dwrite_formats[hand].referenced = false;
                };
                com_release(cache.dwrite_formats[victim].format);
                victim
            }
        };
        cache.dwrite_formats[target_idx] = WinDWriteFormatSlot {
            style_sig,
            referenced: true,
            format: fmt_ptr,
        };
        fmt_ptr
    }
}

/// Rasterizes one DirectWrite glyph run into an antialiased alpha8 mask and tight `WinRect` bounds.
///
/// # Arguments
///
/// - `*mut c_void` - Live `IDWriteFactory` COM pointer.
/// - `*mut c_void` - Optional live `IDWriteFactory2` COM pointer.
/// - `*const DWriteGlyphRun` - Target glyph run descriptor.
/// - `(f32, f32)` - Baseline origin `(origin_x, origin_y)` in pixels.
///
/// # Returns
///
/// - `Option<(WinRect, Vec<u8>)>` - Pixel bounds and antialiased alpha8 mask when non-empty.
#[cfg(target_os = "windows")]
unsafe fn dwrite_rasterize_analysis(
    factory: *mut c_void,
    factory2: *mut c_void,
    glyph_run: *const DWriteGlyphRun,
    origin: (f32, f32),
) -> Option<(WinRect, Vec<u8>)> {
    let (origin_x, origin_y): (f32, f32) = origin;
    let mut analysis: *mut c_void = null_mut();
    // SAFETY: Uses `IDWriteFactory2::CreateGlyphRunAnalysis` (slot 30) when available, otherwise `IDWriteFactory` slot 23.
    unsafe {
        let use_grayscale: bool = !factory2.is_null();
        let hr: i32 = if use_grayscale {
            let vt2: *const *const c_void = *(factory2 as *const *const *const c_void);
            if vt2.is_null() {
                return None;
            }
            let create_ana2: WinDWriteCreateGlyphRunAnalysis2Fn = transmute(*vt2.add(30));
            create_ana2(
                factory2,
                glyph_run,
                null(),
                WIN_DWRITE_RENDERING_NATURAL_SYMMETRIC,
                WIN_DWRITE_MEASURING_NATURAL,
                WIN_DWRITE_GRID_FIT_DEFAULT,
                WIN_DWRITE_AA_GRAYSCALE,
                origin_x,
                origin_y,
                &mut analysis,
            )
        } else {
            let vt: *const *const c_void = *(factory as *const *const *const c_void);
            if vt.is_null() {
                return None;
            }
            let create_ana: WinDWriteCreateGlyphRunAnalysisFn = transmute(*vt.add(23));
            create_ana(
                factory,
                glyph_run,
                1.0,
                null(),
                WIN_DWRITE_RENDERING_NATURAL_SYMMETRIC,
                WIN_DWRITE_MEASURING_NATURAL,
                origin_x,
                origin_y,
                &mut analysis,
            )
        };
        if hr < 0 || analysis.is_null() {
            return None;
        }
        let ana_vtbl: *const *const c_void = *(analysis as *const *const *const c_void);
        if ana_vtbl.is_null() {
            com_release(analysis);
            return None;
        }
        let get_bounds: WinDWriteAnalysisGetBoundsFn = transmute(*ana_vtbl.add(3));
        let create_tex: WinDWriteAnalysisCreateTextureFn = transmute(*ana_vtbl.add(4));
        let (first_tex, fallback_tex): (u32, u32) = if use_grayscale {
            (
                WIN_DWRITE_TEXTURE_ALIASED_1X1,
                WIN_DWRITE_TEXTURE_CLEARTYPE_3X1,
            )
        } else {
            (
                WIN_DWRITE_TEXTURE_CLEARTYPE_3X1,
                WIN_DWRITE_TEXTURE_ALIASED_1X1,
            )
        };
        let mut tex_type: u32 = first_tex;
        let mut bounds: WinRect = WinRect::default();
        let hr_b: i32 = get_bounds(analysis, tex_type, &mut bounds);
        if hr_b < 0 || bounds.right <= bounds.left || bounds.bottom <= bounds.top {
            tex_type = fallback_tex;
            bounds = WinRect::default();
            let hr_a: i32 = get_bounds(analysis, tex_type, &mut bounds);
            if hr_a < 0 || bounds.right <= bounds.left || bounds.bottom <= bounds.top {
                com_release(analysis);
                return None;
            }
        }
        let w: usize = (bounds.right - bounds.left) as usize;
        let h: usize = (bounds.bottom - bounds.top) as usize;
        let px_count: usize = w.saturating_mul(h);
        let bpp: usize = if tex_type == WIN_DWRITE_TEXTURE_CLEARTYPE_3X1 {
            3
        } else {
            1
        };
        let buf_len: usize = px_count.saturating_mul(bpp);
        let max_buf: usize =
            (WIN_DWRITE_MAX_RASTER_DIM as usize) * (WIN_DWRITE_MAX_RASTER_DIM as usize) * 3;
        if buf_len == 0 || buf_len > max_buf {
            com_release(analysis);
            return None;
        }
        let mut raw: Vec<u8> = vec![0_u8; buf_len];
        let hr_t: i32 = create_tex(
            analysis,
            tex_type,
            &bounds,
            raw.as_mut_ptr(),
            buf_len as u32,
        );
        com_release(analysis);
        if hr_t < 0 {
            return None;
        }
        let alpha: Vec<u8> = if bpp == 3 {
            let mut mono: Vec<u8> = Vec::with_capacity(px_count);
            for rgb in raw.as_chunks::<3>().0.iter() {
                let avg: u16 = (u16::from(rgb[0]) + u16::from(rgb[1]) + u16::from(rgb[2]) + 1) / 3;
                mono.push(avg as u8);
            }
            mono
        } else {
            raw
        };
        Some((bounds, alpha))
    }
}

/// COM `IUnknown::QueryInterface` implementation for the stack-allocated DirectWrite text renderer.
///
/// # Arguments
///
/// - `*mut c_void` - Stack `DWriteTextRendererObj` pointer.
/// - `*const WinGuid` - Requested interface IID.
/// - `*mut *mut c_void` - Output interface pointer slot.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`) when matched, otherwise `WIN_E_NOINTERFACE`.
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_qi(
    this: *mut c_void,
    riid: *const WinGuid,
    ppv: *mut *mut c_void,
) -> i32 {
    if ppv.is_null() {
        return WIN_E_NOINTERFACE;
    }
    // SAFETY: Caller supplies valid COM `riid` and `ppv` pointers.
    unsafe {
        if !riid.is_null() {
            let g: &WinGuid = &*riid;
            if dwrite_guid_eq(g, WIN_IID_IUNKNOWN)
                || dwrite_guid_eq(g, WIN_IID_IDWRITE_PIXEL_SNAPPING)
                || dwrite_guid_eq(g, WIN_IID_IDWRITE_TEXT_RENDERER)
            {
                *ppv = this;
                return 0;
            }
        }
        *ppv = null_mut();
        WIN_E_NOINTERFACE
    }
}

/// COM `IUnknown::AddRef` stub for the stack-allocated DirectWrite text renderer.
///
/// # Arguments
///
/// - `*mut c_void` - Stack `DWriteTextRendererObj` pointer.
///
/// # Returns
///
/// - `u32` - Constant reference count `1`.
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_add_ref(_this: *mut c_void) -> u32 {
    1
}

/// COM `IUnknown::Release` stub for the stack-allocated DirectWrite text renderer.
///
/// # Arguments
///
/// - `*mut c_void` - Stack `DWriteTextRendererObj` pointer.
///
/// # Returns
///
/// - `u32` - Constant reference count `1`.
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_release(_this: *mut c_void) -> u32 {
    1
}

/// COM `IDWritePixelSnapping::IsPixelSnappingDisabled` callback returning pixel snapping enabled.
///
/// # Arguments
///
/// - `*mut c_void` - Stack renderer pointer.
/// - `*mut c_void` - Client drawing context.
/// - `*mut i32` - Output boolean flag (`0` = enabled).
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_snap(
    _this: *mut c_void,
    _ctx: *mut c_void,
    is_disabled: *mut i32,
) -> i32 {
    if !is_disabled.is_null() {
        // SAFETY: Caller supplies writable `BOOL` out-pointer.
        unsafe {
            *is_disabled = 0;
        }
    }
    0
}

/// COM `IDWritePixelSnapping::GetCurrentTransform` callback returning the identity matrix.
///
/// # Arguments
///
/// - `*mut c_void` - Stack renderer pointer.
/// - `*mut c_void` - Client drawing context.
/// - `*mut DWriteMatrix` - Output transform matrix pointer.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_transform(
    _this: *mut c_void,
    _ctx: *mut c_void,
    transform: *mut DWriteMatrix,
) -> i32 {
    if !transform.is_null() {
        // SAFETY: Caller supplies writable `DWriteMatrix` out-pointer.
        unsafe {
            *transform = DWriteMatrix {
                m11: 1.0,
                m12: 0.0,
                m21: 0.0,
                m22: 1.0,
                dx: 0.0,
                dy: 0.0,
            };
        }
    }
    0
}

/// COM `IDWritePixelSnapping::GetPixelsPerDip` callback returning `1.0` (physical pixels already baked into em size).
///
/// # Arguments
///
/// - `*mut c_void` - Stack renderer pointer.
/// - `*mut c_void` - Client drawing context.
/// - `*mut f32` - Output DIP scale factor.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_ppd(
    _this: *mut c_void,
    _ctx: *mut c_void,
    ppd: *mut f32,
) -> i32 {
    if !ppd.is_null() {
        // SAFETY: Caller supplies writable `f32` out-pointer.
        unsafe {
            *ppd = 1.0;
        }
    }
    0
}

/// COM `IDWriteTextRenderer::DrawGlyphRun` callback translating `COLRv0/CPAL` color layers via `IDWriteFactory2` and falling back to alpha8 on `DWRITE_E_NOCOLOR`.
///
/// # Arguments
///
/// - `*mut c_void` - Stack `DWriteTextRendererObj` pointer.
/// - `*mut c_void` - Client drawing context.
/// - `f32` - Baseline X origin in pixels.
/// - `f32` - Baseline Y origin in pixels.
/// - `u32` - DirectWrite measuring mode.
/// - `*const DWriteGlyphRun` - Shaped glyph run descriptor.
/// - `*const c_void` - Optional glyph run description.
/// - `*mut c_void` - Optional client drawing effect.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_draw_glyph_run(
    this: *mut c_void,
    _ctx: *mut c_void,
    origin_x: f32,
    origin_y: f32,
    measuring_mode: u32,
    glyph_run: *const DWriteGlyphRun,
    glyph_run_desc: *const c_void,
    _effect: *mut c_void,
) -> i32 {
    if this.is_null() || glyph_run.is_null() {
        return 0;
    }
    // SAFETY: `this` is a valid stack `DWriteTextRendererObj` whose `state` outlives `IDWriteTextLayout::Draw`.
    unsafe {
        let obj: &DWriteTextRendererObj = &*(this as *const DWriteTextRendererObj);
        if obj.state.is_null() {
            return 0;
        }
        let state: &mut DWriteRendererState = &mut *obj.state;
        if state.baseline_origin_y.is_none() && origin_y.is_finite() {
            state.baseline_origin_y = Some(origin_y);
        }
        let mut translated_color: bool = false;
        let mut fallback_nocolor: bool = false;
        if !state.factory4.is_null() {
            let vt4: *const *const c_void = *(state.factory4 as *const *const *const c_void);
            if !vt4.is_null() {
                let translate4_fn: WinDWriteTranslateColorGlyphRun4Fn = transmute(*vt4.add(40));
                let mut enumerator1: *mut c_void = null_mut();
                let pt: DWritePoint2F = DWritePoint2F {
                    x: origin_x,
                    y: origin_y,
                };
                let hr4: i32 = translate4_fn(
                    state.factory4,
                    pt,
                    glyph_run,
                    glyph_run_desc,
                    WIN_DWRITE_GLYPH_IMAGE_FORMATS_COLR_OUTLINE,
                    measuring_mode,
                    null(),
                    0,
                    &mut enumerator1,
                );
                if hr4 == WIN_DWRITE_E_NOCOLOR {
                    fallback_nocolor = true;
                } else if hr4 >= 0 && !enumerator1.is_null() {
                    let enum_vt: *const *const c_void =
                        *(enumerator1 as *const *const *const c_void);
                    if !enum_vt.is_null() {
                        let move_next: WinDWriteColorEnumMoveNextFn = transmute(*enum_vt.add(3));
                        let get_cur1: WinDWriteColorEnum1GetCurrentRunFn =
                            transmute(*enum_vt.add(5));
                        loop {
                            let mut has_run: i32 = 0;
                            if move_next(enumerator1, &mut has_run) < 0 || has_run == 0 {
                                break;
                            }
                            let mut color_run1_ptr: *const DWriteColorGlyphRun1 = null();
                            if get_cur1(enumerator1, &mut color_run1_ptr) < 0
                                || color_run1_ptr.is_null()
                            {
                                continue;
                            }
                            let cr1: &DWriteColorGlyphRun1 = &*color_run1_ptr;
                            if (cr1.glyph_image_format
                                & WIN_DWRITE_GLYPH_IMAGE_FORMATS_COLR_OUTLINE)
                                == 0
                            {
                                continue;
                            }
                            let cr: &DWriteColorGlyphRun = &cr1.base;
                            let rgba: [u8; 4] = if cr.palette_index == u16::MAX {
                                [255, 255, 255, 255]
                            } else {
                                [
                                    (cr.run_color.r.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.g.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.b.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.a.clamp(0.0, 1.0) * 255.0).round() as u8,
                                ]
                            };
                            if let Some((bounds, alpha)) = dwrite_rasterize_analysis(
                                state.factory,
                                state.factory2,
                                &cr.glyph_run,
                                (cr.baseline_origin_x, cr.baseline_origin_y),
                            ) {
                                state.layers.push(DWriteLayerBitmap {
                                    bounds,
                                    alpha,
                                    color_rgba: rgba,
                                });
                                translated_color = true;
                            }
                        }
                    }
                    com_release(enumerator1);
                    if translated_color {
                        state.has_color = true;
                        return 0;
                    }
                }
            }
        }
        if !fallback_nocolor && !state.factory2.is_null() {
            let vt2: *const *const c_void = *(state.factory2 as *const *const *const c_void);
            if !vt2.is_null() {
                let translate_fn: WinDWriteTranslateColorGlyphRunFn = transmute(*vt2.add(28));
                let mut enumerator: *mut c_void = null_mut();
                let hr: i32 = translate_fn(
                    state.factory2,
                    origin_x,
                    origin_y,
                    glyph_run,
                    glyph_run_desc,
                    measuring_mode,
                    null(),
                    0,
                    &mut enumerator,
                );
                if hr == WIN_DWRITE_E_NOCOLOR {
                    fallback_nocolor = true;
                } else if hr >= 0 && !enumerator.is_null() {
                    let enum_vt: *const *const c_void =
                        *(enumerator as *const *const *const c_void);
                    if !enum_vt.is_null() {
                        let move_next: WinDWriteColorEnumMoveNextFn = transmute(*enum_vt.add(3));
                        let get_cur: WinDWriteColorEnumGetCurrentRunFn = transmute(*enum_vt.add(4));
                        loop {
                            let mut has_run: i32 = 0;
                            if move_next(enumerator, &mut has_run) < 0 || has_run == 0 {
                                break;
                            }
                            let mut color_run_ptr: *const DWriteColorGlyphRun = null();
                            if get_cur(enumerator, &mut color_run_ptr) < 0
                                || color_run_ptr.is_null()
                            {
                                continue;
                            }
                            let cr: &DWriteColorGlyphRun = &*color_run_ptr;
                            let rgba: [u8; 4] = if cr.palette_index == u16::MAX {
                                [255, 255, 255, 255]
                            } else {
                                [
                                    (cr.run_color.r.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.g.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.b.clamp(0.0, 1.0) * 255.0).round() as u8,
                                    (cr.run_color.a.clamp(0.0, 1.0) * 255.0).round() as u8,
                                ]
                            };
                            if let Some((bounds, alpha)) = dwrite_rasterize_analysis(
                                state.factory,
                                state.factory2,
                                &cr.glyph_run,
                                (cr.baseline_origin_x, cr.baseline_origin_y),
                            ) {
                                state.layers.push(DWriteLayerBitmap {
                                    bounds,
                                    alpha,
                                    color_rgba: rgba,
                                });
                                translated_color = true;
                            }
                        }
                    }
                    com_release(enumerator);
                    if translated_color {
                        state.has_color = true;
                        return 0;
                    }
                }
            }
        }
        if (fallback_nocolor || !translated_color)
            && let Some((bounds, alpha)) = dwrite_rasterize_analysis(
                state.factory,
                state.factory2,
                glyph_run,
                (origin_x, origin_y),
            )
        {
            state.layers.push(DWriteLayerBitmap {
                bounds,
                alpha,
                color_rgba: [255, 255, 255, 255],
            });
        }
    }
    0
}

/// COM `IDWriteTextRenderer::DrawUnderline` / `DrawStrikethrough` no-op callback.
///
/// # Arguments
///
/// - `*mut c_void` - Stack renderer pointer.
/// - `*mut c_void` - Client drawing context.
/// - `f32` - Baseline X origin.
/// - `f32` - Baseline Y origin.
/// - `*const c_void` - Decoration descriptor.
/// - `*mut c_void` - Optional client effect.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_draw_line(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _origin_x: f32,
    _origin_y: f32,
    _desc: *const c_void,
    _effect: *mut c_void,
) -> i32 {
    0
}

/// COM `IDWriteTextRenderer::DrawInlineObject` no-op callback.
///
/// # Arguments
///
/// - `*mut c_void` - Stack renderer pointer.
/// - `*mut c_void` - Client drawing context.
/// - `f32` - Origin X.
/// - `f32` - Origin Y.
/// - `*mut c_void` - Inline object interface.
/// - `i32` - Sideways flag.
/// - `i32` - Right-to-left flag.
/// - `*mut c_void` - Optional client effect.
///
/// # Returns
///
/// - `i32` - `0` (`S_OK`).
#[cfg(target_os = "windows")]
unsafe extern "system" fn dwrite_renderer_draw_inline(
    _this: *mut c_void,
    _ctx: *mut c_void,
    _origin_x: f32,
    _origin_y: f32,
    _inline_obj: *mut c_void,
    _is_sideways: i32,
    _is_rtl: i32,
    _effect: *mut c_void,
) -> i32 {
    0
}

/// Composites captured DirectWrite layers into one straight RGBA8 (when `has_color`) or alpha8 `RasterizedGlyph`.
///
/// # Arguments
///
/// - `&[DWriteLayerBitmap]` - Captured layers in back-to-front draw order.
/// - `bool` - Whether color layers were emitted via `TranslateColorGlyphRun`.
/// - `(f32, f32, Option<f32>)` - DirectWrite layout metrics `(advance_width, layout_height, baseline_origin_y)`.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Tight rasterized bitmap with `advance_q4`, `bearing_x`, and `baseline_y`.
#[cfg(target_os = "windows")]
#[must_use]
fn dwrite_composite_layers(
    layers: &[DWriteLayerBitmap],
    has_color: bool,
    metrics: (f32, f32, Option<f32>),
) -> Option<RasterizedGlyph> {
    let (adv_f, layout_h, baseline_origin_y): (f32, f32, Option<f32>) = metrics;
    let adv_px: u32 = adv_f.round().max(1.0) as u32;
    let adv_q4: u32 = (adv_f * 16.0).round().max(1.0) as u32;
    let mut min_x: i32 = 0;
    let mut max_x: i32 = adv_f.ceil().max(1.0) as i32;
    let mut min_y: i32 = 0;
    let mut max_y: i32 = layout_h.ceil().max(8.0) as i32;
    for layer in layers.iter() {
        min_x = min_x.min(layer.bounds.left);
        max_x = max_x.max(layer.bounds.right);
        min_y = min_y.min(layer.bounds.top);
        max_y = max_y.max(layer.bounds.bottom);
    }
    let bearing_x: i16 = min_x.min(0).clamp(i16::MIN as i32, 0) as i16;
    let shift_x: i32 = 1_i32.saturating_sub(bearing_x as i32);
    let shift_y: i32 = 1_i32.saturating_sub(min_y.min(0));
    let out_w: u32 = max_x
        .saturating_add(shift_x)
        .saturating_add(2)
        .clamp(4, WIN_DWRITE_MAX_RASTER_DIM) as u32;
    let out_h: u32 = max_y
        .saturating_add(shift_y)
        .saturating_add(2)
        .clamp(8, WIN_DWRITE_MAX_RASTER_DIM) as u32;
    let raw_baseline: f32 = baseline_origin_y.unwrap_or(layout_h * CANONICAL_ASCENT_RATIO);
    let baseline_y: u16 = (raw_baseline + (shift_y as f32))
        .round()
        .clamp(1.0, (out_h as f32).min(u16::MAX as f32)) as u16;
    let ow: usize = out_w as usize;
    let oh: usize = out_h as usize;
    let px_count: usize = ow.saturating_mul(oh);
    if has_color {
        let mut premult: Vec<[f32; 4]> = vec![[0.0; 4]; px_count];
        for layer in layers.iter() {
            let lw: usize = (layer.bounds.right - layer.bounds.left).max(0) as usize;
            let lh: usize = (layer.bounds.bottom - layer.bounds.top).max(0) as usize;
            let lr: f32 = f32::from(layer.color_rgba[0]) / 255.0;
            let lg: f32 = f32::from(layer.color_rgba[1]) / 255.0;
            let lb: f32 = f32::from(layer.color_rgba[2]) / 255.0;
            let la: f32 = f32::from(layer.color_rgba[3]) / 255.0;
            for py in 0..lh {
                let dy: i32 = layer
                    .bounds
                    .top
                    .saturating_add(py as i32)
                    .saturating_add(shift_y);
                if dy < 0 || (dy as usize) >= oh {
                    continue;
                }
                for px in 0..lw {
                    let dx: i32 = layer
                        .bounds
                        .left
                        .saturating_add(px as i32)
                        .saturating_add(shift_x);
                    if dx < 0 || (dx as usize) >= ow {
                        continue;
                    }
                    let mask: u8 = layer.alpha[py * lw + px];
                    if mask == 0 {
                        continue;
                    }
                    let sa: f32 = (f32::from(mask) / 255.0) * la;
                    let inv: f32 = 1.0 - sa;
                    let dst: &mut [f32; 4] = &mut premult[(dy as usize) * ow + (dx as usize)];
                    dst[0] = lr * sa + dst[0] * inv;
                    dst[1] = lg * sa + dst[1] * inv;
                    dst[2] = lb * sa + dst[2] * inv;
                    dst[3] = sa + dst[3] * inv;
                }
            }
        }
        let mut straight: Vec<u8> = vec![0_u8; px_count.saturating_mul(4)];
        for (i, pm) in premult.iter().enumerate() {
            let a: f32 = pm[3].clamp(0.0, 1.0);
            if a > 0.0 {
                let o: usize = i * 4;
                straight[o] = ((pm[0] / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                straight[o + 1] = ((pm[1] / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                straight[o + 2] = ((pm[2] / a).clamp(0.0, 1.0) * 255.0).round() as u8;
                straight[o + 3] = (a * 255.0).round() as u8;
            }
        }
        Some(rasterized_glyph_with_metrics(
            out_w,
            out_h,
            adv_px,
            straight,
            (adv_q4, bearing_x, baseline_y),
        ))
    } else {
        let mut out: Vec<u8> = vec![0_u8; px_count];
        for layer in layers.iter() {
            let lw: usize = (layer.bounds.right - layer.bounds.left).max(0) as usize;
            let lh: usize = (layer.bounds.bottom - layer.bounds.top).max(0) as usize;
            for py in 0..lh {
                let dy: i32 = layer
                    .bounds
                    .top
                    .saturating_add(py as i32)
                    .saturating_add(shift_y);
                if dy < 0 || (dy as usize) >= oh {
                    continue;
                }
                for px in 0..lw {
                    let dx: i32 = layer
                        .bounds
                        .left
                        .saturating_add(px as i32)
                        .saturating_add(shift_x);
                    if dx < 0 || (dx as usize) >= ow {
                        continue;
                    }
                    let di: usize = (dy as usize) * ow + (dx as usize);
                    out[di] = out[di].max(layer.alpha[py * lw + px]);
                }
            }
        }
        Some(rasterized_glyph_with_metrics(
            out_w,
            out_h,
            adv_px,
            out,
            (adv_q4, bearing_x, baseline_y),
        ))
    }
}

/// Rasterizes a Unicode scalar or grapheme cluster via DirectWrite `IDWriteTextLayout` and stack `IDWriteTextRenderer`.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Windows font cache holding `dwrite_factory`.
/// - `&str` - UTF-8 text slice to rasterize.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Straight RGBA8 color emoji or antialiased alpha8 glyph bitmap.
#[cfg(target_os = "windows")]
fn rasterize_win32_dwrite_text(
    cache: &mut Win32FontCache,
    text: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    ensure_dwrite_factory(cache);
    if cache.dwrite_factory.is_null() || text.is_empty() {
        return None;
    }
    let q_size: f32 = quantize_physical_font_size(physical_size);
    let fmt_ptr: *mut c_void = lookup_or_create_dwrite_format(cache, style, q_size);
    if fmt_ptr.is_null() {
        return None;
    }
    let utf16: Vec<u16> = text.encode_utf16().collect();
    if utf16.is_empty() {
        return None;
    }
    let factory: *mut c_void = cache.dwrite_factory;
    let factory2: *mut c_void = cache.dwrite_factory2;
    let factory4: *mut c_void = cache.dwrite_factory4;
    // SAFETY: Uses live `IDWriteFactory::CreateTextLayout` (slot 18), `GetMetrics` (slot 60), and `Draw` (slot 58).
    unsafe {
        let vt: *const *const c_void = *(factory as *const *const *const c_void);
        if vt.is_null() {
            return None;
        }
        let create_layout: WinDWriteCreateTextLayoutFn = transmute(*vt.add(18));
        let mut layout: *mut c_void = null_mut();
        let hr: i32 = create_layout(
            factory,
            utf16.as_ptr(),
            utf16.len() as u32,
            fmt_ptr,
            4096.0,
            4096.0,
            &mut layout,
        );
        if hr < 0 || layout.is_null() {
            return None;
        }
        let layout_vt: *const *const c_void = *(layout as *const *const *const c_void);
        if layout_vt.is_null() {
            com_release(layout);
            return None;
        }
        let get_metrics: WinDWriteLayoutGetMetricsFn = transmute(*layout_vt.add(60));
        let draw_fn: WinDWriteLayoutDrawFn = transmute(*layout_vt.add(58));
        let mut metrics: DWriteTextMetrics = DWriteTextMetrics::default();
        let _: i32 = get_metrics(layout, &mut metrics);
        let mut state: DWriteRendererState = DWriteRendererState {
            factory,
            factory2,
            factory4,
            baseline_origin_y: None,
            has_color: false,
            layers: Vec::new(),
        };
        let vtbl: DWriteTextRendererVtbl = DWriteTextRendererVtbl {
            query_interface: dwrite_renderer_qi,
            add_ref: dwrite_renderer_add_ref,
            release: dwrite_renderer_release,
            is_pixel_snapping_disabled: dwrite_renderer_snap,
            get_current_transform: dwrite_renderer_transform,
            get_pixels_per_dip: dwrite_renderer_ppd,
            draw_glyph_run: dwrite_renderer_draw_glyph_run,
            draw_underline: dwrite_renderer_draw_line,
            draw_strikethrough: dwrite_renderer_draw_line,
            draw_inline_object: dwrite_renderer_draw_inline,
        };
        let mut renderer_obj: DWriteTextRendererObj = DWriteTextRendererObj {
            vtbl: &vtbl,
            state: &mut state,
        };
        let hr_d: i32 = draw_fn(
            layout,
            null_mut(),
            (&raw mut renderer_obj).cast::<c_void>(),
            0.0,
            0.0,
        );
        com_release(layout);
        if hr_d < 0 {
            return None;
        }
        if state.layers.is_empty() && !text.chars().all(char::is_whitespace) {
            return None;
        }
        dwrite_composite_layers(
            state.layers.as_slice(),
            state.has_color,
            (
                metrics.width_including_trailing_whitespace,
                metrics.height,
                state.baseline_origin_y,
            ),
        )
    }
}

/// Rasterizes a multi-codepoint grapheme cluster on Windows via DirectWrite `IDWriteTextLayout` and `COLRv0/CPAL` color layers.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Straight RGBA8 or alpha8 bitmap when DirectWrite is available.
#[cfg(target_os = "windows")]
fn rasterize_win32_dwrite_cluster(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    WIN32_FONT_CACHE
        .try_with(|cell: &RefCell<Win32FontCache>| {
            let mut cache: RefMut<'_, Win32FontCache> = cell.try_borrow_mut().ok()?;
            rasterize_win32_dwrite_text(&mut cache, cluster, physical_size, style)
        })
        .ok()
        .flatten()
}

/// Shapes a directional text run via Windows DirectWrite `IDWriteTextLayout::GetClusterMetrics` and returns logical per-grapheme advances.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical advances aligned 1:1 with `next_grapheme_boundary`, or `None` if unavailable.
#[cfg(target_os = "windows")]
pub(crate) fn shape_win32_dwrite_run(text: &str, style: TextStyle, rtl: bool) -> Option<Vec<f32>> {
    if text.is_empty() {
        return Some(Vec::new());
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 {
        return None;
    }
    let scale: f32 = native_text_metrics_scale();
    let inv_scale: f32 = 1.0 / scale;
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    let phys_size: f32 = quantize_physical_font_size(raw_fs * scale);
    let mut u16_starts: Vec<usize> = Vec::new();
    let mut is_zw: Vec<bool> = Vec::new();
    let mut utf16: Vec<u16> = Vec::with_capacity(text.len());
    let mut byte_idx: usize = 0;
    while byte_idx < text.len() {
        let next_idx: usize = next_grapheme_boundary(text, byte_idx);
        let cluster: &str = &text[byte_idx..next_idx];
        byte_idx = next_idx;
        u16_starts.push(utf16.len());
        let zw: bool = cluster
            .chars()
            .all(|ch: char| is_zero_width_or_combining(ch) && !is_emoji_modifier(ch));
        is_zw.push(zw);
        utf16.extend(cluster.encode_utf16());
    }
    WIN32_FONT_CACHE
        .try_with(|cell: &RefCell<Win32FontCache>| {
            let mut cache: RefMut<'_, Win32FontCache> = cell.try_borrow_mut().ok()?;
            ensure_dwrite_factory(&mut cache);
            if cache.dwrite_factory.is_null() {
                return None;
            }
            let fmt_ptr: *mut c_void = lookup_or_create_dwrite_format(&mut cache, style, phys_size);
            if fmt_ptr.is_null() {
                return None;
            }
            let factory: *mut c_void = cache.dwrite_factory;
            // SAFETY: Uses live `IDWriteFactory::CreateTextLayout` (slot 18), `SetReadingDirection` (slot 6), and `GetClusterMetrics` (slot 62).
            unsafe {
                let vt: *const *const c_void = *(factory as *const *const *const c_void);
                if vt.is_null() {
                    return None;
                }
                let create_layout: WinDWriteCreateTextLayoutFn = transmute(*vt.add(18));
                let mut layout: *mut c_void = null_mut();
                let hr: i32 = create_layout(
                    factory,
                    utf16.as_ptr(),
                    utf16.len() as u32,
                    fmt_ptr,
                    65536.0,
                    4096.0,
                    &mut layout,
                );
                if hr < 0 || layout.is_null() {
                    return None;
                }
                let layout_vt: *const *const c_void = *(layout as *const *const *const c_void);
                if layout_vt.is_null() {
                    com_release(layout);
                    return None;
                }
                let set_dir: WinDWriteSetU32PropertyFn = transmute(*layout_vt.add(6));
                let _: i32 = set_dir(
                    layout,
                    if rtl {
                        WIN_DWRITE_READING_RTL
                    } else {
                        WIN_DWRITE_READING_LTR
                    },
                );
                let get_clusters: WinDWriteLayoutGetClusterMetricsFn =
                    transmute(*layout_vt.add(62));
                let mut count: u32 = 0;
                let _: i32 = get_clusters(layout, null_mut(), 0, &mut count);
                if count == 0 {
                    com_release(layout);
                    return None;
                }
                let mut metrics: Vec<DWriteClusterMetrics> =
                    vec![DWriteClusterMetrics::default(); count as usize];
                let mut actual: u32 = 0;
                let hr_c: i32 = get_clusters(layout, metrics.as_mut_ptr(), count, &mut actual);
                com_release(layout);
                if hr_c < 0 || actual == 0 {
                    return None;
                }
                let mut out: Vec<f32> = vec![0.0; u16_starts.len()];
                let mut u16_pos: usize = 0;
                for cm in metrics.iter().take(actual as usize) {
                    let bucket: usize = u16_starts
                        .partition_point(|&s: &usize| s <= u16_pos)
                        .saturating_sub(1);
                    if bucket < out.len() && cm.width.is_finite() && cm.width > 0.0 {
                        out[bucket] += cm.width * inv_scale;
                    }
                    u16_pos = u16_pos.saturating_add(cm.length as usize);
                }
                for (adv_slot, &zw) in out.iter_mut().zip(is_zw.iter()) {
                    if !zw {
                        *adv_slot = (*adv_slot + letter_spacing).max(0.0);
                    }
                }
                Some(out)
            }
        })
        .ok()
        .flatten()
}

/// Resolves or creates a cached Win32 `HFONT` and metrics inside `cache` using O(1) lookup and Clock-LRU eviction.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Win32 GDI cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `u32` - Face slot discriminant (`0` = UI sans, `1` = mono, `2` = CJK).
/// - `*const u16` - Null-terminated UTF-16 font family name.
///
/// # Returns
///
/// - `Option<(*mut c_void, i32, i32)>` - Tuple `(hfont, ascent, descent)`.
#[cfg(target_os = "windows")]
fn lookup_or_create_win32_font(
    cache: &mut Win32FontCache,
    key: GlyphKey,
    face_kind: u32,
    face_utf16: *const u16,
) -> Option<(*mut c_void, i32, i32)> {
    let size_px: i32 = ((key.get_size_tenths() as f32) * 0.1).round().max(8.0) as i32;
    let style_sig: u32 = ((size_px as u32) & 0xFFFF)
        | (u32::from(key.get_bold()) << 16)
        | (u32::from(key.get_italic()) << 17)
        | (face_kind << 18);
    let mask: usize = WIN32_FONT_INDEX_CAP - 1;
    let mut bucket: usize = win32_hash_style(style_sig) & mask;
    loop {
        let mapped: u8 = cache.index[bucket];
        if mapped == WIN32_INDEX_EMPTY {
            break;
        }
        let slot_idx: usize = mapped as usize;
        if cache.slots[slot_idx].style_sig == style_sig {
            cache.slots[slot_idx].referenced = true;
            let entry: &Win32FontCacheEntry = &cache.slots[slot_idx];
            return Some((entry.hfont, entry.ascent, entry.descent));
        }
        bucket = (bucket + 1) & mask;
    }
    let weight: i32 = if key.get_bold() {
        WIN_FW_BOLD
    } else {
        WIN_FW_NORMAL
    };
    // SAFETY: `cache.hdc` is a valid compatible memory DC and `face_utf16` is a static null-terminated UTF-16 string.
    unsafe {
        let hfont: *mut c_void = CreateFontW(
            -size_px,
            0,
            0,
            0,
            weight,
            u32::from(key.get_italic()),
            0,
            0,
            WIN_DEFAULT_CHARSET,
            0,
            0,
            4,
            0,
            face_utf16,
        );
        if hfont.is_null() {
            return None;
        }
        if face_kind == 2 {
            record_fallback_font_load();
        } else {
            record_primary_font_bind();
        }
        let prev_obj: *mut c_void = SelectObject(cache.hdc, hfont);
        let mut tm: WinTextMetricW = WinTextMetricW::default();
        let _: i32 = GetTextMetricsW(cache.hdc, &mut tm);
        let _: *mut c_void = SelectObject(cache.hdc, prev_obj);
        let ascent: i32 = tm.tm_ascent.max(((size_px as f32) * 0.80).ceil() as i32);
        let descent: i32 = tm.tm_descent.max(((size_px as f32) * 0.24).ceil() as i32);
        let new_entry: Win32FontCacheEntry = Win32FontCacheEntry {
            style_sig,
            referenced: true,
            hfont,
            ascent,
            descent,
        };
        if cache.count < WIN32_FONT_CACHE_SLOTS {
            let idx: usize = cache.count;
            cache.slots[idx] = new_entry;
            cache.count += 1;
            cache.index[bucket] = idx as u8;
            return Some((hfont, ascent, descent));
        }
        let slot_mask: usize = WIN32_FONT_CACHE_SLOTS - 1;
        let victim: usize = loop {
            let hand: usize = cache.clock_hand & slot_mask;
            cache.clock_hand = hand.wrapping_add(1) & slot_mask;
            if !cache.slots[hand].referenced {
                break hand;
            }
            cache.slots[hand].referenced = false;
        };
        if !cache.slots[victim].hfont.is_null() {
            let _: i32 = DeleteObject(cache.slots[victim].hfont);
        }
        cache.slots[victim] = new_entry;
        win32_rebuild_index(cache);
        Some((hfont, ascent, descent))
    }
}

/// Rasterizes a glyph using a cached Win32 GDI font face directly into reusable `dst` coverage storage.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Thread-local Win32 GDI handle and scratch buffer cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `u32` - Face slot discriminant (`0` = UI sans, `1` = mono, `2` = CJK).
/// - `*const u16` - Null-terminated UTF-16 font family name.
/// - `&WinMat2` - Identity transformation matrix.
/// - `&mut Vec<u8>` - Reusable destination alpha8 coverage buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32, u32, i16, u16)>` - Tuple `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)` on success.
#[cfg(target_os = "windows")]
fn rasterize_win32_face_metrics_into(
    cache: &mut Win32FontCache,
    key: GlyphKey,
    face_kind: u32,
    face_utf16: *const u16,
    identity: &WinMat2,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32, u32, i16, u16)> {
    let (hfont, ascent, descent): (*mut c_void, i32, i32) =
        lookup_or_create_win32_font(cache, key, face_kind, face_utf16)?;
    let hdc: *mut c_void = cache.hdc;
    let out_h: u32 = ((ascent + descent).max(8) as u32) + 2;
    let baseline_y: u16 = (ascent + 1).clamp(1, (out_h as i32).min(u16::MAX as i32)) as u16;
    // SAFETY: `hdc` and `hfont` are valid handles cached on this thread.
    unsafe {
        let prev_obj: *mut c_void = SelectObject(hdc, hfont);
        let mut metrics: WinGlyphMetrics = WinGlyphMetrics::default();
        let needed: u32 = GetGlyphOutlineW(
            hdc,
            key.get_codepoint() as u32,
            WIN_GGO_GRAY8_BITMAP,
            &mut metrics,
            0,
            null_mut(),
            identity,
        );
        if needed == u32::MAX {
            let _: *mut c_void = SelectObject(hdc, prev_obj);
            return None;
        }
        let adv_i32: i32 = (metrics.cell_inc_x as i32).max(2);
        let border_width: i32 = metrics.black_box_x as i32;
        let bh: i32 = metrics.black_box_y as i32;
        let bearing_x: i16 = metrics.glyph_origin_x.min(0).clamp(i16::MIN as i32, 0) as i16;
        let dst_x0: i32 = metrics.glyph_origin_x.saturating_sub(bearing_x as i32) + 1;
        let dst_y0: i32 = ascent - metrics.glyph_origin_y + 1;
        let out_w: u32 = (adv_i32.max(dst_x0 + border_width) + 3).max(4) as u32;
        let advance: u32 = adv_i32 as u32;
        let advance_q4: u32 = advance << 4;
        let pixel_count: usize = (out_w as usize) * (out_h as usize);
        if needed == 0 || border_width <= 0 || bh <= 0 {
            let _: *mut c_void = SelectObject(hdc, prev_obj);
            dst.clear();
            dst.resize(pixel_count, 0);
            return Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y));
        }
        cache.raw_buf.clear();
        cache.raw_buf.resize(needed as usize, 0);
        let written: u32 = GetGlyphOutlineW(
            hdc,
            key.get_codepoint() as u32,
            WIN_GGO_GRAY8_BITMAP,
            &mut metrics,
            needed,
            cache.raw_buf.as_mut_ptr().cast::<c_void>(),
            identity,
        );
        let _: *mut c_void = SelectObject(hdc, prev_obj);
        if written == u32::MAX {
            return None;
        }
        let stride: usize = ((border_width as usize) + 3) & !3;
        dst.clear();
        dst.resize(pixel_count, 0);
        for py in 0..(bh as usize) {
            let ty: i32 = dst_y0 + (py as i32);
            if ty < 0 || ty >= (out_h as i32) {
                continue;
            }
            let row_off: usize = (ty as usize) * (out_w as usize);
            for px in 0..(border_width as usize) {
                let tx: i32 = dst_x0 + (px as i32);
                if tx < 0 || tx >= (out_w as i32) {
                    continue;
                }
                let src_idx: usize = py * stride + px;
                if src_idx < cache.raw_buf.len() {
                    let level: u16 = (cache.raw_buf[src_idx] as u16).min(64);
                    dst[row_off + (tx as usize)] = ((level * 255) / 64) as u8;
                }
            }
        }
        Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y))
    }
}

/// Rasterizes a glyph using cached Windows Win32 GDI + lazily initialized DirectWrite factory directly into `dst`, returning exact subpixel and baseline metrics.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Borrowed thread-local Win32 font cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 destination buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32, u32, i16, u16)>` - Tuple `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)` on success.
#[cfg(target_os = "windows")]
fn rasterize_win32_entry_metrics_into(
    cache: &mut Win32FontCache,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32, u32, i16, u16)> {
    ensure_dwrite_factory(cache);
    if !cache.dwrite_factory.is_null() {
        let mut utf8_buf: [u8; 4] = [0; 4];
        let text: &str = key.get_codepoint().encode_utf8(&mut utf8_buf);
        let size_px: f32 = ((key.get_size_tenths() as f32) * 0.1).max(GLYPH_MIN_PHYSICAL_PX);
        let mut style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = style
            .set_font_size(size_px)
            .set_weight(if key.get_bold() {
                FontWeight::Bold
            } else {
                FontWeight::Normal
            })
            .set_family(key.get_family())
            .set_italic(key.get_italic());
        if let Some(dw_glyph) = rasterize_win32_dwrite_text(cache, text, size_px, style) {
            dst.clear();
            dst.extend_from_slice(dw_glyph.get_coverage().as_slice());
            return Some((
                dw_glyph.get_width(),
                dw_glyph.get_height(),
                dw_glyph.get_advance(),
                dw_glyph.get_advance_q4(),
                dw_glyph.get_bearing_x(),
                dw_glyph.get_baseline_y(),
            ));
        }
    }
    // SAFETY: Persistent memory DC is created lazily once per thread and deleted on `Drop`.
    unsafe {
        if cache.hdc.is_null() {
            cache.hdc = CreateCompatibleDC(null_mut());
            if cache.hdc.is_null() {
                return None;
            }
        }
    }
    let identity: WinMat2 = WinMat2 {
        em11: WinFixed { fract: 0, value: 1 },
        em12: WinFixed { fract: 0, value: 0 },
        em21: WinFixed { fract: 0, value: 0 },
        em22: WinFixed { fract: 0, value: 1 },
    };
    let (primary_kind, primary_ptr): (u32, *const u16) = if is_wide_unicode(key.get_codepoint()) {
        (2, WIN_FONT_CJK_UTF16.as_ptr())
    } else {
        match key.get_family() {
            FontFamily::Monospace => (1, WIN_FONT_MONO_UTF16.as_ptr()),
            FontFamily::Serif => (3, WIN_FONT_SERIF_UTF16.as_ptr()),
            FontFamily::Sans => (0, WIN_FONT_NAME_UTF16.as_ptr()),
        }
    };
    let mut result: Option<(u32, u32, u32, u32, i16, u16)> =
        rasterize_win32_face_metrics_into(cache, key, primary_kind, primary_ptr, &identity, dst);
    if result.is_none() && primary_kind != 2 {
        result = rasterize_win32_face_metrics_into(
            cache,
            key,
            2,
            WIN_FONT_CJK_UTF16.as_ptr(),
            &identity,
            dst,
        );
    }
    result
}

/// Rasterizes a glyph using cached Windows Win32 GDI + lazily initialized DirectWrite factory directly into `dst`.
///
/// # Arguments
///
/// - `&mut Win32FontCache` - Borrowed thread-local Win32 font cache.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 destination buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(out_w, out_h, advance)` on success.
#[cfg(target_os = "windows")]
fn rasterize_win32_entry_into(
    cache: &mut Win32FontCache,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32)> {
    let (out_w, out_h, advance, _, _, _): (u32, u32, u32, u32, i16, u16) =
        rasterize_win32_entry_metrics_into(cache, key, dst)?;
    Some((out_w, out_h, advance))
}

/// Rasterizes a glyph on Windows directly into reusable `dst` storage.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 destination buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(out_w, out_h, advance)` on success.
#[cfg(target_os = "windows")]
fn rasterize_win32_gdi_glyph_into(key: GlyphKey, dst: &mut Vec<u8>) -> Option<(u32, u32, u32)> {
    WIN32_FONT_CACHE.with(|cell: &RefCell<Win32FontCache>| {
        let mut cache: RefMut<'_, Win32FontCache> = cell.try_borrow_mut().ok()?;
        rasterize_win32_entry_into(&mut cache, key, dst)
    })
}

/// Rasterizes a glyph using cached Windows Win32 GDI + lazily initialized DirectWrite factory.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased coverage bitmap or `None` when unavailable.
#[cfg(target_os = "windows")]
fn rasterize_win32_gdi_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    WIN32_FONT_CACHE.with(|cell: &RefCell<Win32FontCache>| {
        let mut cache: RefMut<'_, Win32FontCache> = cell.try_borrow_mut().ok()?;
        let mut coverage: Vec<u8> = Vec::new();
        let (out_w, out_h, advance, advance_q4, bearing_x, baseline_y): (
            u32,
            u32,
            u32,
            u32,
            i16,
            u16,
        ) = rasterize_win32_entry_metrics_into(&mut cache, key, &mut coverage)?;
        Some(rasterized_glyph_with_metrics(
            out_w,
            out_h,
            advance,
            coverage,
            (advance_q4, bearing_x, baseline_y),
        ))
    })
}

/// Batch-rasterizes missing Windows glyphs under a single thread-local cache borrow.
///
/// # Arguments
///
/// - `&[GlyphKey]` - Missing glyph keys to rasterize.
///
/// # Returns
///
/// - `Vec<Option<RasterizedGlyph>>` - Rasterized bitmaps aligned 1:1 with `keys`.
#[cfg(target_os = "windows")]
fn rasterize_win32_gdi_batch(keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
    WIN32_FONT_CACHE
        .try_with(|cell: &RefCell<Win32FontCache>| {
            let Ok(mut cache) = cell.try_borrow_mut() else {
                return vec![None; keys.len()];
            };
            let mut results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
            for &key in keys.iter() {
                let mut coverage: Vec<u8> = Vec::new();
                if let Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y)) =
                    rasterize_win32_entry_metrics_into(&mut cache, key, &mut coverage)
                {
                    results.push(Some(rasterized_glyph_with_metrics(
                        out_w,
                        out_h,
                        advance,
                        coverage,
                        (advance_q4, bearing_x, baseline_y),
                    )));
                } else {
                    results.push(None);
                }
            }
            results
        })
        .unwrap_or_else(|_| vec![None; keys.len()])
}

#[cfg(any(target_os = "linux", target_os = "android"))]
unsafe extern "C" {
    /// Dynamically opens a shared library object by name.
    ///
    /// # Arguments
    ///
    /// - `*const c_char` - Null-terminated library SONAME.
    /// - `i32` - `RTLD_*` mode flags.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Shared library handle, or null on error.
    fn dlopen(filename: *const c_char, flags: i32) -> *mut c_void;
    /// Resolves a symbol pointer from an open shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Open shared library handle.
    /// - `*const c_char` - Null-terminated symbol name.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Resolved symbol address, or null if absent.
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    /// Closes an open shared library handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Shared library handle to close.
    ///
    /// # Returns
    ///
    /// - `i32` - Zero on success.
    fn dlclose(handle: *mut c_void) -> i32;
}

/// Lazily loads a single persistent `OnceLock` FreeType 2 shared library handle once per process (eliminating double-`dlopen`).
///
/// # Returns
///
/// - `Option<FreeTypeLib>` - Persistent FreeType symbol table when available on the host OS.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn load_freetype_lib() -> Option<FreeTypeLib> {
    *FREETYPE_LIB.get_or_init(|| {
        let s_init: CString = CString::new(SYM_FT_INIT).ok()?;
        let s_done: CString = CString::new(SYM_FT_DONE).ok()?;
        let s_new_face: CString = CString::new(SYM_FT_NEW_FACE).ok()?;
        let s_done_face: CString = CString::new(SYM_FT_DONE_FACE).ok()?;
        let s_set_px: CString = CString::new(SYM_FT_SET_PIXEL_SIZES).ok()?;
        let s_set_char: CString = CString::new(SYM_FT_SET_CHAR_SIZE).ok()?;
        let s_select_size: CString = CString::new(SYM_FT_SELECT_SIZE).ok()?;
        let s_char_idx: CString = CString::new(SYM_FT_GET_CHAR_INDEX).ok()?;
        let s_load: CString = CString::new(SYM_FT_LOAD_GLYPH).ok()?;
        let s_set_transform: CString = CString::new(SYM_FT_SET_TRANSFORM).ok()?;
        for &soname in LIB_FREETYPE_CANDIDATES.iter() {
            let Ok(lib_name) = CString::new(soname) else {
                continue;
            };
            // SAFETY: Dynamically resolves standard FreeType 2 C ABI symbols and keeps the first valid handle open for process lifetime.
            unsafe {
                let handle: *mut c_void = dlopen(lib_name.as_ptr(), RTLD_LAZY_FONT);
                if handle.is_null() {
                    continue;
                }
                let p_init: *mut c_void = dlsym(handle, s_init.as_ptr());
                let p_done: *mut c_void = dlsym(handle, s_done.as_ptr());
                let p_new_face: *mut c_void = dlsym(handle, s_new_face.as_ptr());
                let p_done_face: *mut c_void = dlsym(handle, s_done_face.as_ptr());
                let p_set_px: *mut c_void = dlsym(handle, s_set_px.as_ptr());
                let p_set_char: *mut c_void = dlsym(handle, s_set_char.as_ptr());
                let p_select_size: *mut c_void = dlsym(handle, s_select_size.as_ptr());
                let p_char_idx: *mut c_void = dlsym(handle, s_char_idx.as_ptr());
                let p_load: *mut c_void = dlsym(handle, s_load.as_ptr());
                let p_set_transform: *mut c_void = dlsym(handle, s_set_transform.as_ptr());
                if p_init.is_null()
                    || p_done.is_null()
                    || p_new_face.is_null()
                    || p_set_px.is_null()
                    || p_char_idx.is_null()
                    || p_load.is_null()
                {
                    let _: i32 = dlclose(handle);
                    continue;
                }
                let done_face: Option<FtDoneFaceFn> = if p_done_face.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, FtDoneFaceFn>(p_done_face))
                };
                let set_char_size: Option<FtSetCharSizeFn> = if p_set_char.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, FtSetCharSizeFn>(p_set_char))
                };
                let select_size: Option<FtSelectSizeFn> = if p_select_size.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, FtSelectSizeFn>(p_select_size))
                };
                let set_transform: Option<FtSetTransformFn> = if p_set_transform.is_null() {
                    None
                } else {
                    Some(transmute::<*mut c_void, FtSetTransformFn>(p_set_transform))
                };
                return Some(FreeTypeLib {
                    handle_addr: handle as usize,
                    init: transmute::<*mut c_void, FtInitFreeTypeFn>(p_init),
                    done: transmute::<*mut c_void, FtDoneFreeTypeFn>(p_done),
                    new_face: transmute::<*mut c_void, FtNewFaceFn>(p_new_face),
                    done_face,
                    set_pixel_sizes: transmute::<*mut c_void, FtSetPixelSizesFn>(p_set_px),
                    set_char_size,
                    select_size,
                    get_char_index: transmute::<*mut c_void, FtGetCharIndexFn>(p_char_idx),
                    load_glyph: transmute::<*mut c_void, FtLoadGlyphFn>(p_load),
                    set_transform,
                });
            }
        }
        None
    })
}

/// Lazily loads Android NDK `libandroid.so` `AFontMatcher` symbols once per process (API 29+).
///
/// # Returns
///
/// - `Option<AndroidFontMatcherLib>` - Persistent Android `AFontMatcher` symbol table when supported.
#[cfg(target_os = "android")]
fn load_android_font_matcher_lib() -> Option<AndroidFontMatcherLib> {
    *ANDROID_FONT_MATCHER_LIB.get_or_init(|| {
        let lib_name: CString = CString::new(LIB_ANDROID_SONAME).ok()?;
        let s_create: CString = CString::new(SYM_AFONT_MATCHER_CREATE).ok()?;
        let s_destroy: CString = CString::new(SYM_AFONT_MATCHER_DESTROY).ok()?;
        let s_set_style: CString = CString::new(SYM_AFONT_MATCHER_SET_STYLE).ok()?;
        let s_match: CString = CString::new(SYM_AFONT_MATCHER_MATCH).ok()?;
        let s_path: CString = CString::new(SYM_AFONT_GET_FILE_PATH).ok()?;
        let s_coll: CString = CString::new(SYM_AFONT_GET_COLLECTION_INDEX).ok()?;
        let s_close: CString = CString::new(SYM_AFONT_CLOSE).ok()?;
        // SAFETY: Resolves standard Android NDK API 29+ `<android/font_matcher.h>` C ABI symbols from `libandroid.so`.
        unsafe {
            let handle: *mut c_void = dlopen(lib_name.as_ptr(), RTLD_LAZY_FONT);
            if handle.is_null() {
                return None;
            }
            let p_create: *mut c_void = dlsym(handle, s_create.as_ptr());
            let p_destroy: *mut c_void = dlsym(handle, s_destroy.as_ptr());
            let p_set_style: *mut c_void = dlsym(handle, s_set_style.as_ptr());
            let p_match: *mut c_void = dlsym(handle, s_match.as_ptr());
            let p_path: *mut c_void = dlsym(handle, s_path.as_ptr());
            let p_coll: *mut c_void = dlsym(handle, s_coll.as_ptr());
            let p_close: *mut c_void = dlsym(handle, s_close.as_ptr());
            if p_create.is_null()
                || p_destroy.is_null()
                || p_set_style.is_null()
                || p_match.is_null()
                || p_path.is_null()
                || p_coll.is_null()
                || p_close.is_null()
            {
                let _: i32 = dlclose(handle);
                return None;
            }
            Some(AndroidFontMatcherLib {
                handle_addr: handle as usize,
                create: transmute::<*mut c_void, AFontMatcherCreateFn>(p_create),
                destroy: transmute::<*mut c_void, AFontMatcherDestroyFn>(p_destroy),
                set_style: transmute::<*mut c_void, AFontMatcherSetStyleFn>(p_set_style),
                match_font: transmute::<*mut c_void, AFontMatcherMatchFn>(p_match),
                font_file_path: transmute::<*mut c_void, AFontGetFilePathFn>(p_path),
                collection_index: transmute::<*mut c_void, AFontGetCollectionIndexFn>(p_coll),
                font_close: transmute::<*mut c_void, AFontCloseFn>(p_close),
            })
        }
    })
}

/// Opens the first loadable shared library in `candidates` and resolves all null-terminated symbol names in `syms`.
///
/// # Arguments
///
/// - `&[&str]` - Ordered shared-library soname candidates.
/// - `&[&[u8]]` - Null-terminated C ABI symbol names that must all resolve non-null.
///
/// # Returns
///
/// - `Option<Vec<*mut c_void>>` - Resolved non-null symbol pointers aligned 1:1 with `syms`.
#[cfg(target_os = "linux")]
fn linux_dlopen_symbols(candidates: &[&str], syms: &[&[u8]]) -> Option<Vec<*mut c_void>> {
    for &soname in candidates.iter() {
        let Ok(lib_name) = CString::new(soname) else {
            continue;
        };
        // SAFETY: Dynamically resolves required C ABI symbols and retains the first complete handle for process lifetime.
        unsafe {
            let handle: *mut c_void = dlopen(lib_name.as_ptr(), RTLD_LAZY_FONT);
            if handle.is_null() {
                continue;
            }
            let mut ptrs: Vec<*mut c_void> = Vec::with_capacity(syms.len());
            let mut all_ok: bool = true;
            for &sym in syms.iter() {
                let ptr: *mut c_void = dlsym(handle, sym.as_ptr().cast::<c_char>());
                if ptr.is_null() {
                    all_ok = false;
                    break;
                }
                ptrs.push(ptr);
            }
            if all_ok {
                return Some(ptrs);
            }
            let _: i32 = dlclose(handle);
        }
    }
    None
}

/// Loads a Fontconfig symbol table from explicit shared-library soname candidates.
///
/// # Arguments
///
/// - `&[&str]` - Ordered Fontconfig soname candidates.
///
/// # Returns
///
/// - `Option<FontconfigLib>` - Resolved Fontconfig symbol table, or `None` when absent.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) fn load_fontconfig_lib_from(candidates: &[&str]) -> Option<FontconfigLib> {
    let p: Vec<*mut c_void> = linux_dlopen_symbols(candidates, &FC_SYMBOL_NAMES)?;
    // SAFETY: Every pointer in `p` was resolved non-null from `FC_SYMBOL_NAMES` matching standard `fontconfig.h` C ABI signatures.
    unsafe {
        Some(FontconfigLib {
            init_load: transmute::<*mut c_void, FcInitLoadConfigAndFontsFn>(p[0]),
            config_destroy: transmute::<*mut c_void, FcConfigDestroyFn>(p[1]),
            pattern_create: transmute::<*mut c_void, FcPatternCreateFn>(p[2]),
            pattern_destroy: transmute::<*mut c_void, FcPatternDestroyFn>(p[3]),
            pattern_add_string: transmute::<*mut c_void, FcPatternAddStringFn>(p[4]),
            pattern_add_integer: transmute::<*mut c_void, FcPatternAddIntegerFn>(p[5]),
            pattern_add_bool: transmute::<*mut c_void, FcPatternAddBoolFn>(p[6]),
            pattern_add_charset: transmute::<*mut c_void, FcPatternAddCharSetFn>(p[7]),
            pattern_get_string: transmute::<*mut c_void, FcPatternGetStringFn>(p[8]),
            pattern_get_integer: transmute::<*mut c_void, FcPatternGetIntegerFn>(p[9]),
            pattern_get_bool: transmute::<*mut c_void, FcPatternGetBoolFn>(p[10]),
            charset_create: transmute::<*mut c_void, FcCharSetCreateFn>(p[11]),
            charset_destroy: transmute::<*mut c_void, FcCharSetDestroyFn>(p[12]),
            charset_add_char: transmute::<*mut c_void, FcCharSetAddCharFn>(p[13]),
            config_substitute: transmute::<*mut c_void, FcConfigSubstituteFn>(p[14]),
            default_substitute: transmute::<*mut c_void, FcDefaultSubstituteFn>(p[15]),
            font_match: transmute::<*mut c_void, FcFontMatchFn>(p[16]),
        })
    }
}

/// Lazily loads the process-wide Fontconfig symbol table once on desktop Linux.
///
/// # Returns
///
/// - `Option<FontconfigLib>` - Persistent Fontconfig symbol table when installed.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
fn load_fontconfig_lib() -> Option<FontconfigLib> {
    *FONTCONFIG_LIB.get_or_init(|| load_fontconfig_lib_from(&LIB_FONTCONFIG_CANDIDATES))
}

/// Loads a HarfBuzz symbol table from explicit shared-library soname candidates.
///
/// # Arguments
///
/// - `&[&str]` - Ordered HarfBuzz soname candidates.
///
/// # Returns
///
/// - `Option<HarfBuzzLib>` - Resolved HarfBuzz symbol table, or `None` when absent.
#[cfg(target_os = "linux")]
pub(crate) fn load_harfbuzz_lib_from(candidates: &[&str]) -> Option<HarfBuzzLib> {
    let p: Vec<*mut c_void> = linux_dlopen_symbols(candidates, &HB_SYMBOL_NAMES)?;
    // SAFETY: Every pointer in `p` was resolved non-null from `HB_SYMBOL_NAMES` matching standard `hb.h`/`hb-ft.h` C ABI signatures.
    unsafe {
        Some(HarfBuzzLib {
            ft_font_create_ref: transmute::<*mut c_void, HbFtFontCreateRefFn>(p[0]),
            ft_font_changed: transmute::<*mut c_void, HbFtFontChangedFn>(p[1]),
            font_destroy: transmute::<*mut c_void, HbFontDestroyFn>(p[2]),
            buffer_create: transmute::<*mut c_void, HbBufferCreateFn>(p[3]),
            buffer_destroy: transmute::<*mut c_void, HbBufferDestroyFn>(p[4]),
            buffer_add_utf8: transmute::<*mut c_void, HbBufferAddUtf8Fn>(p[5]),
            buffer_guess_props: transmute::<*mut c_void, HbBufferGuessPropsFn>(p[6]),
            shape: transmute::<*mut c_void, HbShapeFn>(p[7]),
            buffer_get_infos: transmute::<*mut c_void, HbBufferGetInfosFn>(p[8]),
            buffer_get_pos: transmute::<*mut c_void, HbBufferGetPosFn>(p[9]),
        })
    }
}

/// Lazily loads the process-wide HarfBuzz symbol table once on Linux and OpenHarmony.
///
/// # Returns
///
/// - `Option<HarfBuzzLib>` - Persistent HarfBuzz symbol table when installed.
#[cfg(target_os = "linux")]
fn load_harfbuzz_lib() -> Option<HarfBuzzLib> {
    *HARFBUZZ_LIB.get_or_init(|| load_harfbuzz_lib_from(&LIB_HARFBUZZ_CANDIDATES))
}

/// Destroys a cached HarfBuzz font handle before calling `FT_Done_Face` on `slot`.
///
/// # Arguments
///
/// - `Option<FtDoneFaceFn>` - Optional resolved `FT_Done_Face` function pointer.
/// - `&mut FtLazyFace` - Target lazy FreeType face slot to release.
#[cfg(target_os = "linux")]
fn linux_release_lazy_face(done_face: Option<FtDoneFaceFn>, slot: &mut FtLazyFace) {
    // SAFETY: `slot.hb_font` and `slot.face` belong exclusively to this thread's `FreeTypeRuntime`; `hb_font` is always destroyed before `face`.
    unsafe {
        if !slot.hb_font.is_null() {
            if let Some(hb) = load_harfbuzz_lib() {
                (hb.font_destroy)(slot.hb_font);
            }
            slot.hb_font = null_mut();
        }
        if let Some(done_fn) = done_face
            && !slot.face.is_null()
        {
            let _: i32 = done_fn(slot.face);
            slot.face = null_mut();
        }
    }
}

/// Resolves and caches a Fontconfig fallback FreeType face slot for `ch` into the 16-slot Clock-LRU table on desktop Linux.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Per-thread FreeType runtime.
/// - `char` - Target Unicode scalar value requiring a font face.
/// - `(bool, bool, FontFamily)` - Style flags `(bold, italic, font_family)`.
/// - `bool` - When `true`, requests `FC_COLOR` and rejects non-color matches.
///
/// # Returns
///
/// - `Option<usize>` - Index inside `runtime_ref.linux_fallbacks`, or `None` when Fontconfig is unavailable or omits a match.
#[cfg(all(target_os = "linux", not(target_env = "ohos")))]
pub(crate) fn linux_resolve_fontconfig_slot(
    runtime_ref: &mut FreeTypeRuntime,
    ch: char,
    style_flags: (bool, bool, FontFamily),
    prefer_color: bool,
) -> Option<usize> {
    let fc: FontconfigLib = load_fontconfig_lib()?;
    if !runtime_ref.fc_probed {
        runtime_ref.fc_probed = true;
        // SAFETY: `FcInitLoadConfigAndFonts` returns a thread-owned `FcConfig` released via `FcConfigDestroy` on `Drop`.
        runtime_ref.fc_config = unsafe { (fc.init_load)() };
    }
    if runtime_ref.fc_config.is_null() {
        return None;
    }
    let (bold, italic, font_family): (bool, bool, FontFamily) = style_flags;
    // SAFETY: Every `FcPattern` and `FcCharSet` allocated below is explicitly destroyed before returning.
    unsafe {
        let pat: *mut c_void = (fc.pattern_create)();
        if pat.is_null() {
            return None;
        }
        let family: &[u8] = match font_family {
            FontFamily::Monospace => FC_FAMILY_MONO,
            FontFamily::Serif => FC_FAMILY_SERIF,
            FontFamily::Sans => FC_FAMILY_SANS,
        };
        let weight: i32 = if bold {
            FC_WEIGHT_BOLD
        } else {
            FC_WEIGHT_REGULAR
        };
        let slant: i32 = if italic {
            FC_SLANT_ITALIC
        } else {
            FC_SLANT_ROMAN
        };
        let _: i32 = (fc.pattern_add_string)(
            pat,
            FC_PROP_FAMILY.as_ptr().cast::<c_char>(),
            family.as_ptr(),
        );
        let _: i32 =
            (fc.pattern_add_integer)(pat, FC_PROP_WEIGHT.as_ptr().cast::<c_char>(), weight);
        let _: i32 = (fc.pattern_add_integer)(pat, FC_PROP_SLANT.as_ptr().cast::<c_char>(), slant);
        if prefer_color {
            let _: i32 = (fc.pattern_add_bool)(pat, FC_PROP_COLOR.as_ptr().cast::<c_char>(), 1);
        }
        let charset: *mut c_void = (fc.charset_create)();
        if charset.is_null() {
            (fc.pattern_destroy)(pat);
            return None;
        }
        let _: i32 = (fc.charset_add_char)(charset, ch as u32);
        let _: i32 =
            (fc.pattern_add_charset)(pat, FC_PROP_CHARSET.as_ptr().cast::<c_char>(), charset);
        let _: i32 = (fc.config_substitute)(runtime_ref.fc_config, pat, FC_MATCH_PATTERN);
        (fc.default_substitute)(pat);
        let mut result: i32 = -1;
        let matched: *mut c_void = (fc.font_match)(runtime_ref.fc_config, pat, &mut result);
        (fc.charset_destroy)(charset);
        (fc.pattern_destroy)(pat);
        if matched.is_null() {
            return None;
        }
        let mut file_ptr: *mut u8 = null_mut();
        let file_ok: bool = (fc.pattern_get_string)(
            matched,
            FC_PROP_FILE.as_ptr().cast::<c_char>(),
            0,
            &mut file_ptr,
        ) == FC_RESULT_MATCH
            && !file_ptr.is_null();
        if !file_ok {
            (fc.pattern_destroy)(matched);
            return None;
        }
        if prefer_color {
            let mut is_color: i32 = 0;
            let color_res: i32 = (fc.pattern_get_bool)(
                matched,
                FC_PROP_COLOR.as_ptr().cast::<c_char>(),
                0,
                &mut is_color,
            );
            if color_res == FC_RESULT_MATCH && is_color == 0 {
                (fc.pattern_destroy)(matched);
                return None;
            }
        }
        let mut coll_idx: i32 = 0;
        let _: i32 = (fc.pattern_get_integer)(
            matched,
            FC_PROP_INDEX.as_ptr().cast::<c_char>(),
            0,
            &mut coll_idx,
        );
        let path_cstr: *const c_char = file_ptr.cast::<c_char>();
        let path_hash: u64 = hash_font_path_bytes(CStr::from_ptr(path_cstr).to_bytes());
        for (idx, cached) in runtime_ref.linux_fallbacks.iter_mut().enumerate() {
            if cached.path_hash == path_hash && cached.collection_index == coll_idx {
                cached.referenced = true;
                (fc.pattern_destroy)(matched);
                return Some(idx);
            }
        }
        let mut face: *mut FtFaceRec = null_mut();
        let err: i32 =
            (runtime_ref.new_face)(runtime_ref.library, path_cstr, coll_idx as isize, &mut face);
        (fc.pattern_destroy)(matched);
        if err != 0 || face.is_null() {
            return None;
        }
        record_fallback_font_load();
        let free_opt: Option<usize> = runtime_ref
            .linux_fallbacks
            .iter()
            .position(|cached: &FtLinuxFallbackFace| cached.path_hash == 0);
        let slot_idx: usize = match free_opt {
            Some(free_idx) => free_idx,
            None => {
                let slot_mask: usize = LINUX_FALLBACK_CACHE_SLOTS - 1;
                let victim: usize = loop {
                    let hand: usize = runtime_ref.linux_fallback_hand & slot_mask;
                    runtime_ref.linux_fallback_hand = hand.wrapping_add(1) & slot_mask;
                    if !runtime_ref.linux_fallbacks[hand].referenced {
                        break hand;
                    }
                    runtime_ref.linux_fallbacks[hand].referenced = false;
                };
                linux_release_lazy_face(
                    runtime_ref.done_face,
                    &mut runtime_ref.linux_fallbacks[victim].slot,
                );
                victim
            }
        };
        runtime_ref.linux_fallbacks[slot_idx] = FtLinuxFallbackFace {
            path_hash,
            collection_index: coll_idx,
            referenced: true,
            slot: FtLazyFace {
                probed: true,
                face,
                last_size_tenths: 0,
                hb_font: null_mut(),
            },
        };
        Some(slot_idx)
    }
}

#[cfg(all(
    any(target_os = "android", target_os = "linux"),
    not(target_env = "ohos")
))]
/// Computes a 64-bit FNV-1a hash over raw font file path bytes for fallback face deduplication.
///
/// # Arguments
///
/// - `&[u8]` - Font file path byte slice.
///
/// # Returns
///
/// - `u64` - Non-zero 64-bit hash digest.
#[inline]
#[must_use]
fn hash_font_path_bytes(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &blue_val in bytes.iter() {
        hash ^= blue_val as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    if hash == 0 { 1 } else { hash }
}

/// Uses Android NDK `AFontMatcher` (API 29+) to open a FreeType face directly from the OS font file without JNI crossings.
///
/// # Arguments
///
/// - `*mut c_void` - Initialized `FT_Library` handle.
/// - `FtNewFaceFn` - Resolved `FT_New_Face` function pointer.
/// - `*mut c_void` - Thread-local `AFontMatcher` handle.
/// - `&str` - Android generic family name (`"sans-serif"` or `"monospace"`).
/// - `u16` - Requested CSS weight (`400` or `700`).
/// - `bool` - Whether italic style is requested.
/// - `char` - Representative Unicode scalar value to match.
///
/// # Returns
///
/// - `*mut FtFaceRec` - Opened FreeType face pointer, or null if `AFontMatcher` is unavailable.
#[cfg(target_os = "android")]
fn android_open_face_via_matcher(
    library: *mut c_void,
    new_face: FtNewFaceFn,
    matcher: *mut c_void,
    family: &str,
    weight: u16,
    italic: bool,
    ch: char,
) -> *mut FtFaceRec {
    if matcher.is_null() {
        return null_mut();
    }
    let Some(api) = load_android_font_matcher_lib() else {
        return null_mut();
    };
    if api.handle_addr == 0 {
        return null_mut();
    }
    let Ok(c_family) = CString::new(family) else {
        return null_mut();
    };
    let mut utf16: [u16; 2] = [0; 2];
    let encoded: &[u16] = ch.encode_utf16(&mut utf16);
    // SAFETY: `matcher` and `library` are valid handles owned by this thread's `FreeTypeRuntime`.
    unsafe {
        (api.set_style)(matcher, weight, italic);
        let afont: *mut c_void = (api.match_font)(
            matcher,
            c_family.as_ptr(),
            encoded.as_ptr(),
            encoded.len() as u32,
            null_mut(),
        );
        if afont.is_null() {
            return null_mut();
        }
        let path_ptr: *const c_char = (api.font_file_path)(afont);
        let coll_idx: u32 = (api.collection_index)(afont);
        let mut face: *mut FtFaceRec = null_mut();
        if !path_ptr.is_null() {
            let err: i32 = new_face(library, path_ptr, coll_idx as isize, &mut face);
            if err != 0 {
                face = null_mut();
            }
        }
        (api.font_close)(afont);
        face
    }
}

/// Resolves or caches an Android `AFontMatcher` fallback FreeType face for a codepoint missing from the primary face.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Thread-local FreeType runtime holding the `AFontMatcher` and fallback cache.
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<usize>` - Slot index inside `rt.android_fallbacks` when matched and opened.
#[cfg(target_os = "android")]
fn android_resolve_fallback_slot(
    runtime_ref: &mut FreeTypeRuntime,
    key: GlyphKey,
) -> Option<usize> {
    if runtime_ref.matcher.is_null() {
        return None;
    }
    let api: AndroidFontMatcherLib = load_android_font_matcher_lib()?;
    if api.handle_addr == 0 {
        return None;
    }
    let family: &str = match key.get_family() {
        FontFamily::Monospace => ANDROID_FAMILY_MONO,
        FontFamily::Serif => ANDROID_FAMILY_SERIF,
        FontFamily::Sans => ANDROID_FAMILY_SANS,
    };
    let c_family: CString = CString::new(family).ok()?;
    let weight: u16 = if key.get_bold() {
        ANDROID_WEIGHT_BOLD
    } else {
        ANDROID_WEIGHT_NORMAL
    };
    let mut utf16: [u16; 2] = [0; 2];
    let encoded: &[u16] = key.get_codepoint().encode_utf16(&mut utf16);
    // SAFETY: `rt.matcher` and `rt.library` are valid handles owned by this thread's `FreeTypeRuntime`.
    unsafe {
        (api.set_style)(runtime_ref.matcher, weight, key.get_italic());
        let afont: *mut c_void = (api.match_font)(
            runtime_ref.matcher,
            c_family.as_ptr(),
            encoded.as_ptr(),
            encoded.len() as u32,
            null_mut(),
        );
        if afont.is_null() {
            return None;
        }
        let path_ptr: *const c_char = (api.font_file_path)(afont);
        let coll_idx: u32 = (api.collection_index)(afont);
        if path_ptr.is_null() {
            (api.font_close)(afont);
            return None;
        }
        let path_hash: u64 = hash_font_path_bytes(CStr::from_ptr(path_ptr).to_bytes());
        for (idx, cached) in runtime_ref.android_fallbacks.iter_mut().enumerate() {
            if cached.path_hash == path_hash
                && cached.collection_index == coll_idx
                && !cached.slot.face.is_null()
            {
                cached.referenced = true;
                (api.font_close)(afont);
                return Some(idx);
            }
        }
        let mut face: *mut FtFaceRec = null_mut();
        let err: i32 =
            (runtime_ref.new_face)(runtime_ref.library, path_ptr, coll_idx as isize, &mut face);
        (api.font_close)(afont);
        if err != 0 || face.is_null() {
            return None;
        }
        record_fallback_font_load();
        let mut target_idx: Option<usize> = None;
        for (idx, cached) in runtime_ref.android_fallbacks.iter().enumerate() {
            if cached.path_hash == 0 {
                target_idx = Some(idx);
                break;
            }
        }
        let slot_idx: usize = match target_idx {
            Some(free_idx) => free_idx,
            None => {
                let slot_mask: usize = ANDROID_FALLBACK_CACHE_SLOTS - 1;
                let victim: usize = loop {
                    let hand: usize = runtime_ref.android_fallback_hand & slot_mask;
                    runtime_ref.android_fallback_hand = hand.wrapping_add(1) & slot_mask;
                    if !runtime_ref.android_fallbacks[hand].referenced {
                        break hand;
                    }
                    runtime_ref.android_fallbacks[hand].referenced = false;
                };
                if let Some(done_face) = runtime_ref.done_face
                    && !runtime_ref.android_fallbacks[victim].slot.face.is_null()
                {
                    let _: i32 = done_face(runtime_ref.android_fallbacks[victim].slot.face);
                }
                victim
            }
        };
        runtime_ref.android_fallbacks[slot_idx] = FtAndroidFallbackFace {
            path_hash,
            collection_index: coll_idx,
            referenced: true,
            slot: FtLazyFace {
                probed: true,
                face,
                last_size_tenths: 0,
            },
        };
        Some(slot_idx)
    }
}

/// Releases all opened FreeType faces, the thread-local `FT_Library`, and Android `AFontMatcher`.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Dropping per-thread FreeType runtime.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn release_freetype_runtime(runtime_ref: &mut FreeTypeRuntime) {
    // SAFETY: Every face and library handle was created by this thread's `FreeTypeRuntime`.
    unsafe {
        #[cfg(target_os = "linux")]
        {
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.regular);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.bold);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.italic);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.bold_italic);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.mono);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.mono_bold);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.serif);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.serif_bold);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.cjk);
            linux_release_lazy_face(runtime_ref.done_face, &mut runtime_ref.emoji);
            #[cfg(not(target_env = "ohos"))]
            {
                for fallback in runtime_ref.linux_fallbacks.iter_mut() {
                    linux_release_lazy_face(runtime_ref.done_face, &mut fallback.slot);
                    fallback.path_hash = 0;
                }
                if !runtime_ref.fc_config.is_null() {
                    if let Some(fc) = load_fontconfig_lib() {
                        (fc.config_destroy)(runtime_ref.fc_config);
                    }
                    runtime_ref.fc_config = null_mut();
                }
            }
        }
        #[cfg(target_os = "android")]
        if let Some(done_face) = runtime_ref.done_face {
            let faces: [&mut *mut FtFaceRec; 10] = [
                &mut runtime_ref.regular.face,
                &mut runtime_ref.bold.face,
                &mut runtime_ref.italic.face,
                &mut runtime_ref.bold_italic.face,
                &mut runtime_ref.mono.face,
                &mut runtime_ref.mono_bold.face,
                &mut runtime_ref.serif.face,
                &mut runtime_ref.serif_bold.face,
                &mut runtime_ref.cjk.face,
                &mut runtime_ref.emoji.face,
            ];
            for face_ptr in faces.into_iter() {
                if !face_ptr.is_null() {
                    let _: i32 = done_face(*face_ptr);
                    *face_ptr = null_mut();
                }
            }
            for framebuffer in runtime_ref.android_fallbacks.iter_mut() {
                if !framebuffer.slot.face.is_null() {
                    let _: i32 = done_face(framebuffer.slot.face);
                    framebuffer.slot.face = null_mut();
                }
            }
        }
        #[cfg(target_os = "android")]
        if !runtime_ref.matcher.is_null() {
            if let Some(api) = load_android_font_matcher_lib() {
                (api.destroy)(runtime_ref.matcher);
            }
            runtime_ref.matcher = null_mut();
        }
        if !runtime_ref.library.is_null() {
            let _: i32 = (runtime_ref.done)(runtime_ref.library);
            runtime_ref.library = null_mut();
        }
    }
}

/// Opens the first loadable FreeType font face directly via `FT_New_Face` without redundant `Path::exists()` stat syscalls.
///
/// # Arguments
///
/// - `*mut c_void` - Initialized `FT_Library` handle.
/// - `FtNewFaceFn` - Resolved `FT_New_Face` function pointer.
/// - `&[&str]` - Ordered font file path candidates.
///
/// # Returns
///
/// - `*mut FtFaceRec` - Loaded face pointer, or null when none could be opened.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn freetype_open_first_face(
    library: *mut c_void,
    new_face: FtNewFaceFn,
    candidates: &[&str],
) -> *mut FtFaceRec {
    for path in candidates.iter() {
        let Ok(c_path) = CString::new(*path) else {
            continue;
        };
        let mut face: *mut FtFaceRec = null_mut();
        // SAFETY: Valid `FT_Library` handle and null-terminated path.
        let err: i32 = unsafe { new_face(library, c_path.as_ptr(), 0, &mut face) };
        if err == 0 && !face.is_null() {
            return face;
        }
    }
    null_mut()
}

/// Lazily resolves a FreeType face slot at most once on first demand.
///
/// # Arguments
///
/// - `*mut c_void` - Initialized `FT_Library` handle.
/// - `FtNewFaceFn` - Resolved `FT_New_Face` function pointer.
/// - `&mut FtLazyFace` - Lazy face slot to resolve.
/// - `&[&str]` - Ordered OS font file candidates.
/// - `bool` - Whether a successful open counts as a lazy fallback (CJK/Unicode) load.
///
/// # Returns
///
/// - `*mut FtFaceRec` - Cached face pointer (or null when unavailable).
#[cfg(any(target_os = "linux", target_os = "android"))]
fn freetype_resolve_lazy_face(
    library: *mut c_void,
    new_face: FtNewFaceFn,
    slot: &mut FtLazyFace,
    candidates: &[&str],
    count_fallback: bool,
) -> *mut FtFaceRec {
    if !slot.probed {
        slot.probed = true;
        slot.face = freetype_open_first_face(library, new_face, candidates);
        if !slot.face.is_null() {
            if count_fallback {
                record_fallback_font_load();
            } else {
                record_primary_font_bind();
            }
        }
    }
    slot.face
}

/// Ensures `slot.face` is configured to `size_tenths` (`px * 10`), using `FT_Set_Char_Size` for exact fractional pixel sizing and falling back to `FT_Set_Pixel_Sizes` and `FT_Select_Size` for fixed-strike fonts.
///
/// # Arguments
///
/// - `Option<FtSetCharSizeFn>` - Optional resolved `FT_Set_Char_Size` function pointer.
/// - `FtSetPixelSizesFn` - Resolved `FT_Set_Pixel_Sizes` function pointer.
/// - `Option<FtSelectSizeFn>` - Optional resolved `FT_Select_Size` function pointer for CBDT/CBLC fixed strikes.
/// - `&mut FtLazyFace` - Target loaded FreeType face slot.
/// - `u32` - Desired physical pixel height in tenths (`px * 10`).
///
/// # Returns
///
/// - `bool` - True when the requested pixel size is active on `slot.face`.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn freetype_ensure_pixel_size(
    set_char_size: Option<FtSetCharSizeFn>,
    set_pixel_sizes: FtSetPixelSizesFn,
    select_size: Option<FtSelectSizeFn>,
    slot: &mut FtLazyFace,
    size_tenths: u32,
) -> bool {
    if slot.last_size_tenths == size_tenths {
        return true;
    }
    let size_px_f32: f32 = (size_tenths as f32) * 0.1;
    let size_26_6: isize = (size_px_f32 * 64.0).round().max(64.0) as isize;
    let char_ok: bool = if let Some(char_fn) = set_char_size {
        // SAFETY: `slot.face` is a valid opened `FT_Face` belonging to this thread's FreeType library.
        unsafe { char_fn(slot.face, 0, size_26_6, FT_DPI_72, FT_DPI_72) == 0 }
    } else {
        false
    };
    if !char_ok {
        let size_px_int: u32 = size_px_f32.round().max(1.0) as u32;
        // SAFETY: `slot.face` is a valid opened `FT_Face` belonging to this thread's FreeType library.
        let err: i32 = unsafe { set_pixel_sizes(slot.face, 0, size_px_int) };
        if err != 0 {
            let Some(select_fn) = select_size else {
                return false;
            };
            // SAFETY: `slot.face` is a valid fixed-strike `FT_Face`; strike index 0 selects the primary bitmap strike.
            if unsafe { select_fn(slot.face, 0) } != 0 {
                return false;
            }
        }
    }
    slot.last_size_tenths = size_tenths;
    #[cfg(target_os = "linux")]
    if !slot.hb_font.is_null()
        && let Some(hb) = load_harfbuzz_lib()
    {
        // SAFETY: `slot.hb_font` is a live HarfBuzz font wrapping `slot.face` whose pixel size just changed.
        unsafe {
            (hb.ft_font_changed)(slot.hb_font);
        }
    }
    true
}

/// Initializes a per-thread FreeType 2 runtime borrowing the single persistent `OnceLock` library with zero eager face opens.
///
/// # Returns
///
/// - `Option<FreeTypeRuntime>` - Initialized FreeType runtime with all face slots deferred until first glyph miss.
#[cfg(any(target_os = "linux", target_os = "android"))]
pub(crate) fn init_freetype_runtime() -> Option<FreeTypeRuntime> {
    let lib: FreeTypeLib = load_freetype_lib()?;
    if lib.handle_addr == 0 {
        return None;
    }
    let mut library: *mut c_void = null_mut();
    // SAFETY: Calls `FT_Init_FreeType` from the persistently retained FreeType shared library.
    let err: i32 = unsafe { (lib.init)(&mut library) };
    if err != 0 || library.is_null() {
        return None;
    }
    #[cfg(target_os = "android")]
    let matcher: *mut c_void = load_android_font_matcher_lib()
        .map(|api: AndroidFontMatcherLib| {
            // SAFETY: Creates a thread-local Android NDK `AFontMatcher` released on `Drop`.
            unsafe { (api.create)() }
        })
        .unwrap_or(null_mut());
    Some(FreeTypeRuntime {
        library,
        done: lib.done,
        new_face: lib.new_face,
        done_face: lib.done_face,
        regular: FtLazyFace::unprobed(),
        bold: FtLazyFace::unprobed(),
        italic: FtLazyFace::unprobed(),
        bold_italic: FtLazyFace::unprobed(),
        mono: FtLazyFace::unprobed(),
        mono_bold: FtLazyFace::unprobed(),
        serif: FtLazyFace::unprobed(),
        serif_bold: FtLazyFace::unprobed(),
        cjk: FtLazyFace::unprobed(),
        emoji: FtLazyFace::unprobed(),
        set_pixel_sizes: lib.set_pixel_sizes,
        set_char_size: lib.set_char_size,
        select_size: lib.select_size,
        get_char_index: lib.get_char_index,
        load_glyph: lib.load_glyph,
        set_transform: lib.set_transform,
        #[cfg(target_os = "android")]
        matcher,
        #[cfg(target_os = "android")]
        android_fallbacks: [FtAndroidFallbackFace::empty(); ANDROID_FALLBACK_CACHE_SLOTS],
        #[cfg(target_os = "android")]
        android_fallback_hand: 0,
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        fc_probed: false,
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        fc_config: null_mut(),
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        linux_fallbacks: [FtLinuxFallbackFace::empty(); LINUX_FALLBACK_CACHE_SLOTS],
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        linux_fallback_hand: 0,
    })
}

/// Ensures the primary regular UI sans face is bound lazily on first glyph miss.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Per-thread FreeType runtime.
///
/// # Returns
///
/// - `*mut FtFaceRec` - Bound primary regular face pointer, or null if no OS sans font is loadable.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn freetype_ensure_regular_face(runtime_ref: &mut FreeTypeRuntime) -> *mut FtFaceRec {
    if runtime_ref.regular.probed {
        return runtime_ref.regular.face;
    }
    runtime_ref.regular.probed = true;
    #[cfg(target_os = "android")]
    {
        let matched: *mut FtFaceRec = android_open_face_via_matcher(
            runtime_ref.library,
            runtime_ref.new_face,
            runtime_ref.matcher,
            ANDROID_FAMILY_SANS,
            ANDROID_WEIGHT_NORMAL,
            false,
            'A',
        );
        if !matched.is_null() {
            runtime_ref.regular.face = matched;
            record_primary_font_bind();
            return matched;
        }
        runtime_ref.regular.face = freetype_open_first_face(
            runtime_ref.library,
            runtime_ref.new_face,
            &ANDROID_FONT_CANDIDATES,
        );
        if !runtime_ref.regular.face.is_null() {
            record_primary_font_bind();
        }
        runtime_ref.regular.face
    }
    #[cfg(target_os = "linux")]
    {
        runtime_ref.regular.face = freetype_open_first_face(
            runtime_ref.library,
            runtime_ref.new_face,
            &LINUX_FONT_CANDIDATES,
        );
        if !runtime_ref.regular.face.is_null() {
            record_primary_font_bind();
        }
        runtime_ref.regular.face
    }
}

/// Rasterizes one glyph through `rt` directly into reusable `dst` coverage storage.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Per-thread FreeType runtime.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 coverage buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32, u32, i16, u16)>` - Tuple `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)` on success.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn rasterize_freetype_entry_metrics_into(
    runtime_ref: &mut FreeTypeRuntime,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32, u32, i16, u16)> {
    let regular_face: *mut FtFaceRec = freetype_ensure_regular_face(runtime_ref);
    if regular_face.is_null() {
        return None;
    }
    let size_px_f32: f32 = ((key.get_size_tenths() as f32) * 0.1)
        .clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let size_tenths: u32 = (size_px_f32 * 10.0).round() as u32;
    #[cfg(target_os = "linux")]
    let bold_list: &[&str] = &LINUX_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let italic_list: &[&str] = &LINUX_ITALIC_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let bold_italic_list: &[&str] = &LINUX_BOLD_ITALIC_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let mono_list: &[&str] = &LINUX_MONO_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let mono_bold_list: &[&str] = &LINUX_MONO_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let serif_list: &[&str] = &LINUX_SERIF_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let serif_bold_list: &[&str] = &LINUX_SERIF_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let cjk_list: &[&str] = &LINUX_CJK_FONT_CANDIDATES;
    #[cfg(target_os = "linux")]
    let emoji_list: &[&str] = &LINUX_EMOJI_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let bold_list: &[&str] = &ANDROID_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let italic_list: &[&str] = &ANDROID_ITALIC_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let bold_italic_list: &[&str] = &ANDROID_BOLD_ITALIC_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let mono_list: &[&str] = &ANDROID_MONO_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let mono_bold_list: &[&str] = &ANDROID_MONO_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let serif_list: &[&str] = &ANDROID_SERIF_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let serif_bold_list: &[&str] = &ANDROID_SERIF_BOLD_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let cjk_list: &[&str] = &ANDROID_CJK_FONT_CANDIDATES;
    #[cfg(target_os = "android")]
    let emoji_list: &[&str] = &ANDROID_EMOJI_FONT_CANDIDATES;
    let lib: *mut c_void = runtime_ref.library;
    let new_face: FtNewFaceFn = runtime_ref.new_face;
    let get_char_index: FtGetCharIndexFn = runtime_ref.get_char_index;
    let set_pixel_sizes: FtSetPixelSizesFn = runtime_ref.set_pixel_sizes;
    let set_char_size: Option<FtSetCharSizeFn> = runtime_ref.set_char_size;
    let select_size: Option<FtSelectSizeFn> = runtime_ref.select_size;
    let load_glyph: FtLoadGlyphFn = runtime_ref.load_glyph;
    let set_transform: Option<FtSetTransformFn> = runtime_ref.set_transform;
    let mut primary_slot: u8 = 0;
    if key.get_family() == FontFamily::Monospace {
        if key.get_bold() {
            #[cfg(target_os = "android")]
            if !runtime_ref.mono_bold.probed {
                let matched: *mut FtFaceRec = android_open_face_via_matcher(
                    lib,
                    new_face,
                    runtime_ref.matcher,
                    ANDROID_FAMILY_MONO,
                    ANDROID_WEIGHT_BOLD,
                    key.get_italic(),
                    'A',
                );
                if !matched.is_null() {
                    runtime_ref.mono_bold.probed = true;
                    runtime_ref.mono_bold.face = matched;
                    record_primary_font_bind();
                }
            }
            if !freetype_resolve_lazy_face(
                lib,
                new_face,
                &mut runtime_ref.mono_bold,
                mono_bold_list,
                false,
            )
            .is_null()
            {
                primary_slot = 3;
            }
        }
        if primary_slot == 0 {
            #[cfg(target_os = "android")]
            if !runtime_ref.mono.probed {
                let matched: *mut FtFaceRec = android_open_face_via_matcher(
                    lib,
                    new_face,
                    runtime_ref.matcher,
                    ANDROID_FAMILY_MONO,
                    ANDROID_WEIGHT_NORMAL,
                    key.get_italic(),
                    'A',
                );
                if !matched.is_null() {
                    runtime_ref.mono.probed = true;
                    runtime_ref.mono.face = matched;
                    record_primary_font_bind();
                }
            }
            if !freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.mono, mono_list, false)
                .is_null()
            {
                primary_slot = 2;
            } else if key.get_bold()
                && !freetype_resolve_lazy_face(
                    lib,
                    new_face,
                    &mut runtime_ref.bold,
                    bold_list,
                    false,
                )
                .is_null()
            {
                primary_slot = 1;
            }
        }
    } else if key.get_family() == FontFamily::Serif {
        if key.get_bold() {
            #[cfg(target_os = "android")]
            if !runtime_ref.serif_bold.probed {
                let matched: *mut FtFaceRec = android_open_face_via_matcher(
                    lib,
                    new_face,
                    runtime_ref.matcher,
                    ANDROID_FAMILY_SERIF,
                    ANDROID_WEIGHT_BOLD,
                    key.get_italic(),
                    'A',
                );
                if !matched.is_null() {
                    runtime_ref.serif_bold.probed = true;
                    runtime_ref.serif_bold.face = matched;
                    record_primary_font_bind();
                }
            }
            if !freetype_resolve_lazy_face(
                lib,
                new_face,
                &mut runtime_ref.serif_bold,
                serif_bold_list,
                false,
            )
            .is_null()
            {
                primary_slot = 11;
            }
        }
        if primary_slot == 0 {
            #[cfg(target_os = "android")]
            if !runtime_ref.serif.probed {
                let matched: *mut FtFaceRec = android_open_face_via_matcher(
                    lib,
                    new_face,
                    runtime_ref.matcher,
                    ANDROID_FAMILY_SERIF,
                    ANDROID_WEIGHT_NORMAL,
                    key.get_italic(),
                    'A',
                );
                if !matched.is_null() {
                    runtime_ref.serif.probed = true;
                    runtime_ref.serif.face = matched;
                    record_primary_font_bind();
                }
            }
            if !freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.serif, serif_list, false)
                .is_null()
            {
                primary_slot = 10;
            }
        }
    } else if key.get_bold() && key.get_italic() {
        #[cfg(target_os = "android")]
        if !runtime_ref.bold_italic.probed {
            let matched: *mut FtFaceRec = android_open_face_via_matcher(
                lib,
                new_face,
                runtime_ref.matcher,
                ANDROID_FAMILY_SANS,
                ANDROID_WEIGHT_BOLD,
                true,
                'A',
            );
            if !matched.is_null() {
                runtime_ref.bold_italic.probed = true;
                runtime_ref.bold_italic.face = matched;
                record_primary_font_bind();
            }
        }
        if !freetype_resolve_lazy_face(
            lib,
            new_face,
            &mut runtime_ref.bold_italic,
            bold_italic_list,
            false,
        )
        .is_null()
        {
            primary_slot = 9;
        } else if !freetype_resolve_lazy_face(
            lib,
            new_face,
            &mut runtime_ref.bold,
            bold_list,
            false,
        )
        .is_null()
        {
            primary_slot = 1;
        }
    } else if key.get_italic() {
        #[cfg(target_os = "android")]
        if !runtime_ref.italic.probed {
            let matched: *mut FtFaceRec = android_open_face_via_matcher(
                lib,
                new_face,
                runtime_ref.matcher,
                ANDROID_FAMILY_SANS,
                ANDROID_WEIGHT_NORMAL,
                true,
                'A',
            );
            if !matched.is_null() {
                runtime_ref.italic.probed = true;
                runtime_ref.italic.face = matched;
                record_primary_font_bind();
            }
        }
        if !freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.italic, italic_list, false)
            .is_null()
        {
            primary_slot = 8;
        }
    } else if key.get_bold() {
        #[cfg(target_os = "android")]
        if !runtime_ref.bold.probed {
            let matched: *mut FtFaceRec = android_open_face_via_matcher(
                lib,
                new_face,
                runtime_ref.matcher,
                ANDROID_FAMILY_SANS,
                ANDROID_WEIGHT_BOLD,
                false,
                'A',
            );
            if !matched.is_null() {
                runtime_ref.bold.probed = true;
                runtime_ref.bold.face = matched;
                record_primary_font_bind();
            }
        }
        if !freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.bold, bold_list, false)
            .is_null()
        {
            primary_slot = 1;
        }
    }
    let primary_face: *mut FtFaceRec = match primary_slot {
        1 => runtime_ref.bold.face,
        2 => runtime_ref.mono.face,
        3 => runtime_ref.mono_bold.face,
        8 => runtime_ref.italic.face,
        9 => runtime_ref.bold_italic.face,
        10 => runtime_ref.serif.face,
        11 => runtime_ref.serif_bold.face,
        _ => runtime_ref.regular.face,
    };
    let codepoint: usize = key.get_codepoint() as usize;
    let prefer_emoji_face: bool = is_default_color_emoji_scalar(key.get_codepoint());
    // SAFETY: Faces and function pointers are initialized by `init_freetype_runtime` and valid for thread lifetime.
    unsafe {
        let mut active_slot: u8 = primary_slot;
        #[cfg(target_os = "android")]
        let mut android_fb_idx: Option<usize> = None;
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        let mut linux_fb_idx: Option<usize> = None;
        #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
        let fc_style: (bool, bool, FontFamily) =
            (key.get_bold(), key.get_italic(), key.get_family());
        let mut glyph_idx: u32 = 0;
        if prefer_emoji_face {
            let emoji_face: *mut FtFaceRec =
                freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.emoji, emoji_list, true);
            if !emoji_face.is_null() {
                let emoji_idx: u32 = get_char_index(emoji_face, codepoint);
                if emoji_idx != 0 {
                    active_slot = 6;
                    glyph_idx = emoji_idx;
                }
            }
            #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
            if glyph_idx == 0
                && let Some(fb_idx) =
                    linux_resolve_fontconfig_slot(runtime_ref, key.get_codepoint(), fc_style, true)
            {
                let fb_glyph_idx: u32 =
                    get_char_index(runtime_ref.linux_fallbacks[fb_idx].slot.face, codepoint);
                if fb_glyph_idx != 0 {
                    active_slot = 7;
                    linux_fb_idx = Some(fb_idx);
                    glyph_idx = fb_glyph_idx;
                }
            }
        }
        if glyph_idx == 0 {
            glyph_idx = get_char_index(primary_face, codepoint);
        }
        if glyph_idx == 0 {
            #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
            if let Some(fb_idx) =
                linux_resolve_fontconfig_slot(runtime_ref, key.get_codepoint(), fc_style, false)
            {
                let fb_glyph_idx: u32 =
                    get_char_index(runtime_ref.linux_fallbacks[fb_idx].slot.face, codepoint);
                if fb_glyph_idx != 0 {
                    active_slot = 7;
                    linux_fb_idx = Some(fb_idx);
                    glyph_idx = fb_glyph_idx;
                }
            }
            #[cfg(target_os = "android")]
            if let Some(fb_idx) = android_resolve_fallback_slot(runtime_ref, key) {
                let fb_face: *mut FtFaceRec = runtime_ref.android_fallbacks[fb_idx].slot.face;
                let fb_glyph_idx: u32 = get_char_index(fb_face, codepoint);
                if fb_glyph_idx != 0 {
                    active_slot = 5;
                    android_fb_idx = Some(fb_idx);
                    glyph_idx = fb_glyph_idx;
                }
            }
            if glyph_idx == 0 {
                let cjk_face: *mut FtFaceRec =
                    freetype_resolve_lazy_face(lib, new_face, &mut runtime_ref.cjk, cjk_list, true);
                if !cjk_face.is_null() {
                    let cjk_idx: u32 = get_char_index(cjk_face, codepoint);
                    if cjk_idx != 0 {
                        active_slot = 4;
                        glyph_idx = cjk_idx;
                    }
                }
            }
            if glyph_idx == 0 && !prefer_emoji_face {
                let emoji_face: *mut FtFaceRec = freetype_resolve_lazy_face(
                    lib,
                    new_face,
                    &mut runtime_ref.emoji,
                    emoji_list,
                    true,
                );
                if !emoji_face.is_null() {
                    let emoji_idx: u32 = get_char_index(emoji_face, codepoint);
                    if emoji_idx != 0 {
                        active_slot = 6;
                        glyph_idx = emoji_idx;
                    }
                }
            }
        }
        if glyph_idx == 0 && active_slot != 0 {
            let reg_idx: u32 = get_char_index(runtime_ref.regular.face, codepoint);
            if reg_idx != 0 {
                active_slot = 0;
                glyph_idx = reg_idx;
            }
        }
        if glyph_idx == 0 {
            return None;
        }
        let slot_ref: &mut FtLazyFace = match active_slot {
            1 => &mut runtime_ref.bold,
            2 => &mut runtime_ref.mono,
            3 => &mut runtime_ref.mono_bold,
            4 => &mut runtime_ref.cjk,
            #[cfg(target_os = "android")]
            5 => {
                let fb_idx: usize = android_fb_idx?;
                &mut runtime_ref.android_fallbacks[fb_idx].slot
            }
            6 => &mut runtime_ref.emoji,
            #[cfg(all(target_os = "linux", not(target_env = "ohos")))]
            7 => {
                let fb_idx: usize = linux_fb_idx?;
                &mut runtime_ref.linux_fallbacks[fb_idx].slot
            }
            8 => &mut runtime_ref.italic,
            9 => &mut runtime_ref.bold_italic,
            10 => &mut runtime_ref.serif,
            11 => &mut runtime_ref.serif_bold,
            _ => &mut runtime_ref.regular,
        };
        if !freetype_ensure_pixel_size(
            set_char_size,
            set_pixel_sizes,
            select_size,
            slot_ref,
            size_tenths,
        ) {
            return None;
        }
        let active_face: *mut FtFaceRec = slot_ref.face;
        let need_synthetic_oblique: bool = key.get_italic()
            && active_slot != 8
            && active_slot != 9
            && active_slot != 7
            && active_slot != 5
            && active_slot != 6;
        if let Some(tf_fn) = set_transform {
            if need_synthetic_oblique {
                let oblique: FtMatrix = FtMatrix {
                    xx: FT_FIXED_ONE,
                    xy: FT_OBLIQUE_SHEAR_XY,
                    yx: 0,
                    yy: FT_FIXED_ONE,
                };
                tf_fn(active_face, &oblique, null_mut::<FtVector>().cast_const());
            } else {
                tf_fn(
                    active_face,
                    null_mut::<FtMatrix>().cast_const(),
                    null_mut::<FtVector>().cast_const(),
                );
            }
        }
        let light_render_flags: i32 = FT_LOAD_RENDER | FT_LOAD_TARGET_LIGHT;
        let light_color_flags: i32 = light_render_flags | FT_LOAD_COLOR;
        if load_glyph(active_face, glyph_idx, light_color_flags) != 0
            && load_glyph(active_face, glyph_idx, light_render_flags) != 0
            && load_glyph(active_face, glyph_idx, FT_LOAD_RENDER) != 0
        {
            return None;
        }
        let face_ref: &FtFaceRec = &*active_face;
        if face_ref.glyph.is_null() || face_ref.size.is_null() {
            return None;
        }
        let slot: &FtGlyphSlotRec = &*face_ref.glyph;
        let size_rec: &FtSizeRec = &*face_ref.size;
        let bmp_w: i32 = slot.bitmap.width as i32;
        let bmp_h: i32 = slot.bitmap.rows as i32;
        let pitch: i32 = slot.bitmap.pitch;
        let abs_pitch: usize = pitch.unsigned_abs() as usize;
        let src_slice: &[u8] =
            if bmp_w > 0 && bmp_h > 0 && abs_pitch > 0 && !slot.bitmap.buffer.is_null() {
                let total_src_bytes: usize = (bmp_h as usize).saturating_mul(abs_pitch);
                from_raw_parts(slot.bitmap.buffer, total_src_bytes)
            } else {
                &[]
            };
        let target_h_px: i32 = size_px_f32.round().max(4.0) as i32;
        if slot.bitmap.pixel_mode == FT_PIXEL_MODE_BGRA
            && bmp_w > 0
            && bmp_h > 0
            && bmp_h != target_h_px
        {
            return Some(decode_and_scale_freetype_color_strike(
                src_slice,
                (bmp_w as u32, bmp_h as u32, pitch),
                size_px_f32,
                dst,
            ));
        }
        let ascent: i32 = ((size_rec.metrics.ascender + 63) >> 6)
            .max((size_px_f32 * 0.80).ceil() as isize) as i32;
        let descent: i32 = (((-size_rec.metrics.descender) + 63) >> 6)
            .max((size_px_f32 * 0.24).ceil() as isize) as i32;
        let out_h: u32 = ((ascent + descent).max(8) as u32) + 2;
        let baseline_y: u16 =
            (ascent.saturating_add(1)).clamp(1, (out_h as i32).min(u16::MAX as i32)) as u16;
        let adv_px: i32 = (((slot.advance.x + 32) >> 6) as i32).max(1);
        let advance_q4: u32 = ((slot.advance.x.max(0) + 2) >> 2).max(1) as u32;
        let bearing_x: i16 = slot.bitmap_left.min(0).clamp(i16::MIN as i32, 0) as i16;
        let dst_x0: i32 = slot
            .bitmap_left
            .saturating_sub(bearing_x as i32)
            .saturating_add(1);
        let dst_y0: i32 = ascent.saturating_sub(slot.bitmap_top).saturating_add(1);
        let out_w: u32 = adv_px
            .max(dst_x0.saturating_add(bmp_w))
            .saturating_add(3)
            .max(4) as u32;
        let advance: u32 = adv_px as u32;
        decode_freetype_bitmap_into(
            src_slice,
            (
                bmp_w.max(0) as u32,
                bmp_h.max(0) as u32,
                pitch,
                slot.bitmap.pixel_mode,
            ),
            (out_w, out_h, dst_x0, dst_y0),
            dst,
        );
        Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y))
    }
}

/// Rasterizes one glyph through `runtime_ref` directly into reusable `dst` coverage storage.
///
/// # Arguments
///
/// - `&mut FreeTypeRuntime` - Per-thread FreeType runtime.
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 coverage buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(out_w, out_h, advance)` on success.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn rasterize_freetype_entry_into(
    runtime_ref: &mut FreeTypeRuntime,
    key: GlyphKey,
    dst: &mut Vec<u8>,
) -> Option<(u32, u32, u32)> {
    let (out_w, out_h, advance, _, _, _): (u32, u32, u32, u32, i16, u16) =
        rasterize_freetype_entry_metrics_into(runtime_ref, key, dst)?;
    Some((out_w, out_h, advance))
}

/// Decodes a FreeType glyph bitmap into `dst` (RGBA8 for `FT_PIXEL_MODE_BGRA`, alpha8 otherwise) with strict `abs_pitch` row-length clamping across all pixel modes.
///
/// # Arguments
///
/// - `&[u8]` - Source FreeType bitmap bytes (`rows * abs_pitch`).
/// - `(u32, u32, i32, u8)` - Source bitmap tuple `(bmp_w, bmp_h, pitch, pixel_mode)`.
/// - `(u32, u32, i32, i32)` - Destination layout tuple `(out_w, out_h, dst_x0, dst_y0)`.
/// - `&mut Vec<u8>` - Reusable destination coverage or RGBA8 buffer.
pub(crate) fn decode_freetype_bitmap_into(
    src: &[u8],
    src_spec: (u32, u32, i32, u8),
    dst_spec: (u32, u32, i32, i32),
    dst: &mut Vec<u8>,
) {
    let (bmp_w_u32, bmp_h_u32, pitch, pixel_mode): (u32, u32, i32, u8) = src_spec;
    let (out_w, out_h, dst_x0, dst_y0): (u32, u32, i32, i32) = dst_spec;
    let out_w_usize: usize = out_w as usize;
    let out_h_usize: usize = out_h as usize;
    let is_bgra: bool = pixel_mode == FT_PIXEL_MODE_BGRA;
    let out_bytes: usize = out_w_usize
        .saturating_mul(out_h_usize)
        .saturating_mul(if is_bgra { 4 } else { 1 });
    dst.clear();
    dst.resize(out_bytes, 0);
    let abs_pitch: usize = pitch.unsigned_abs() as usize;
    if bmp_w_u32 == 0 || bmp_h_u32 == 0 || abs_pitch == 0 || src.is_empty() {
        return;
    }
    let bmp_w: usize = bmp_w_u32 as usize;
    let bmp_h: usize = bmp_h_u32 as usize;
    let x_clip_start: usize = (-dst_x0).max(0) as usize;
    let dst_avail_x: usize = (out_w as i32).saturating_sub(dst_x0).max(0) as usize;
    let raw_x_end: usize = bmp_w.min(dst_avail_x);
    let pitch_x_cap: usize = match pixel_mode {
        FT_PIXEL_MODE_BGRA => abs_pitch / 4,
        FT_PIXEL_MODE_MONO => abs_pitch.saturating_mul(8),
        FT_PIXEL_MODE_GRAY2 => abs_pitch.saturating_mul(4),
        FT_PIXEL_MODE_GRAY4 => abs_pitch.saturating_mul(2),
        _ => abs_pitch,
    };
    let x_clip_end: usize = raw_x_end.min(pitch_x_cap);
    if x_clip_start >= x_clip_end {
        return;
    }
    let copy_len: usize = x_clip_end - x_clip_start;
    for py in 0..bmp_h {
        let ty: i32 = dst_y0.saturating_add(py as i32);
        if ty < 0 || ty >= (out_h as i32) {
            continue;
        }
        let src_row: usize = if pitch >= 0 { py } else { bmp_h - 1 - py };
        let row_start: usize = src_row.saturating_mul(abs_pitch);
        let row_end: usize = row_start.saturating_add(abs_pitch);
        let Some(row_slice) = src.get(row_start..row_end) else {
            continue;
        };
        let dst_row: usize = (ty as usize).saturating_mul(out_w_usize);
        if is_bgra {
            for px in x_clip_start..x_clip_end {
                let s_off: usize = px * 4;
                let b_val: u8 = row_slice[s_off];
                let g_val: u8 = row_slice[s_off + 1];
                let r_val: u8 = row_slice[s_off + 2];
                let a_val: u8 = row_slice[s_off + 3];
                if a_val == 0 {
                    continue;
                }
                let tx: usize = (dst_x0 + (px as i32)) as usize;
                let dst_off: usize = (dst_row + tx) * 4;
                if a_val == 255 {
                    dst[dst_off] = r_val;
                    dst[dst_off + 1] = g_val;
                    dst[dst_off + 2] = b_val;
                    dst[dst_off + 3] = 255;
                } else {
                    let a_u32: u32 = a_val as u32;
                    let half: u32 = a_u32 >> 1;
                    dst[dst_off] = (((r_val as u32) * 255 + half) / a_u32).min(255) as u8;
                    dst[dst_off + 1] = (((g_val as u32) * 255 + half) / a_u32).min(255) as u8;
                    dst[dst_off + 2] = (((b_val as u32) * 255 + half) / a_u32).min(255) as u8;
                    dst[dst_off + 3] = a_val;
                }
            }
        } else if pixel_mode == FT_PIXEL_MODE_MONO {
            for px in x_clip_start..x_clip_end {
                let byte: u8 = row_slice[px >> 3];
                let alpha: u8 = if (byte & (0x80 >> (px & 7))) != 0 {
                    255
                } else {
                    0
                };
                let tx: usize = (dst_x0 + (px as i32)) as usize;
                dst[dst_row + tx] = alpha;
            }
        } else if pixel_mode == FT_PIXEL_MODE_GRAY2 {
            for px in x_clip_start..x_clip_end {
                let byte: u8 = row_slice[px >> 2];
                let shift: usize = 6 - ((px & 3) * 2);
                let level: u8 = (byte >> shift) & 0x03;
                let tx: usize = (dst_x0 + (px as i32)) as usize;
                dst[dst_row + tx] = level.saturating_mul(85);
            }
        } else if pixel_mode == FT_PIXEL_MODE_GRAY4 {
            for px in x_clip_start..x_clip_end {
                let byte: u8 = row_slice[px >> 1];
                let shift: usize = 4 - ((px & 1) * 4);
                let level: u8 = (byte >> shift) & 0x0F;
                let tx: usize = (dst_x0 + (px as i32)) as usize;
                dst[dst_row + tx] = level.saturating_mul(17);
            }
        } else {
            let dst_x_start: usize = (dst_x0 + (x_clip_start as i32)) as usize;
            let dst_end: usize = dst_row + dst_x_start + copy_len;
            if dst_end <= dst.len() {
                dst[dst_row + dst_x_start..dst_end]
                    .copy_from_slice(&row_slice[x_clip_start..x_clip_end]);
            }
        }
    }
}

/// Resamples a straight RGBA8 bitmap to `dst_dims` using premultiplied bilinear interpolation to preserve clean alpha edges on fixed-strike color emoji bitmaps.
///
/// # Arguments
///
/// - `&[u8]` - Source straight RGBA8 pixel bytes (`src_w * src_h * 4`).
/// - `(u32, u32)` - Source bitmap `(width, height)` in pixels.
/// - `(u32, u32)` - Destination bitmap `(width, height)` in pixels.
/// - `&mut Vec<u8>` - Reusable destination straight RGBA8 buffer overwritten with resampled pixels.
pub(crate) fn scale_rgba_bitmap_bilinear(
    src: &[u8],
    src_dims: (u32, u32),
    dst_dims: (u32, u32),
    dst: &mut Vec<u8>,
) {
    let (src_w_u32, src_h_u32): (u32, u32) = src_dims;
    let (dst_w_u32, dst_h_u32): (u32, u32) = dst_dims;
    let dst_w: usize = dst_w_u32 as usize;
    let dst_h: usize = dst_h_u32 as usize;
    let out_len: usize = dst_w.saturating_mul(dst_h).saturating_mul(4);
    dst.clear();
    dst.resize(out_len, 0);
    let src_w: usize = src_w_u32 as usize;
    let src_h: usize = src_h_u32 as usize;
    let need_src: usize = src_w.saturating_mul(src_h).saturating_mul(4);
    if src_w == 0 || src_h == 0 || dst_w == 0 || dst_h == 0 || src.len() < need_src {
        return;
    }
    let scale_x: f32 = (src_w as f32) / (dst_w as f32);
    let scale_y: f32 = (src_h as f32) / (dst_h as f32);
    for dy in 0..dst_h {
        let sy_center: f32 = (((dy as f32) + 0.5) * scale_y - 0.5).clamp(0.0, (src_h - 1) as f32);
        let y0: usize = sy_center.floor() as usize;
        let y1: usize = (y0 + 1).min(src_h - 1);
        let wy1: f32 = sy_center - (y0 as f32);
        let wy0: f32 = 1.0 - wy1;
        for dx in 0..dst_w {
            let sx_center: f32 =
                (((dx as f32) + 0.5) * scale_x - 0.5).clamp(0.0, (src_w - 1) as f32);
            let x0: usize = sx_center.floor() as usize;
            let x1: usize = (x0 + 1).min(src_w - 1);
            let wx1: f32 = sx_center - (x0 as f32);
            let wx0: f32 = 1.0 - wx1;
            let samples: [(usize, usize, f32); 4] = [
                (x0, y0, wx0 * wy0),
                (x1, y0, wx1 * wy0),
                (x0, y1, wx0 * wy1),
                (x1, y1, wx1 * wy1),
            ];
            let mut acc_r: f32 = 0.0;
            let mut acc_g: f32 = 0.0;
            let mut acc_b: f32 = 0.0;
            let mut acc_a: f32 = 0.0;
            for (sx, sy, weight) in samples {
                let off: usize = (sy * src_w + sx) * 4;
                let alpha: f32 = (src[off + 3] as f32) / 255.0;
                let w_alpha: f32 = weight * alpha;
                acc_r += (src[off] as f32) * w_alpha;
                acc_g += (src[off + 1] as f32) * w_alpha;
                acc_b += (src[off + 2] as f32) * w_alpha;
                acc_a += w_alpha;
            }
            let dst_off: usize = (dy * dst_w + dx) * 4;
            if acc_a > 1e-4 {
                let inv_a: f32 = 1.0 / acc_a;
                dst[dst_off] = (acc_r * inv_a).round().clamp(0.0, 255.0) as u8;
                dst[dst_off + 1] = (acc_g * inv_a).round().clamp(0.0, 255.0) as u8;
                dst[dst_off + 2] = (acc_b * inv_a).round().clamp(0.0, 255.0) as u8;
                dst[dst_off + 3] = (acc_a * 255.0).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Decodes an oversized FreeType `FT_PIXEL_MODE_BGRA` fixed bitmap strike and bilinearly scales it to `size_px`, writing centered straight RGBA8 pixels into `dst`.
///
/// # Arguments
///
/// - `&[u8]` - Raw FreeType BGRA bitmap bytes (`bmp_h * abs_pitch`).
/// - `(u32, u32, i32)` - Source bitmap tuple `(bmp_w, bmp_h, pitch)`.
/// - `f32` - Desired logical-to-physical pixel height.
/// - `&mut Vec<u8>` - Reusable straight RGBA8 output buffer overwritten with padded glyph pixels.
///
/// # Returns
///
/// - `(u32, u32, u32, u32, i16, u16)` - Scaled glyph metrics `(out_w, out_h, advance, advance_q4, bearing_x, baseline_y)`.
pub(crate) fn decode_and_scale_freetype_color_strike(
    src_slice: &[u8],
    src_spec: (u32, u32, i32),
    size_px: f32,
    dst: &mut Vec<u8>,
) -> (u32, u32, u32, u32, i16, u16) {
    let (bmp_w, bmp_h, pitch): (u32, u32, i32) = src_spec;
    let mut raw_strike: Vec<u8> = Vec::new();
    decode_freetype_bitmap_into(
        src_slice,
        (bmp_w, bmp_h, pitch, FT_PIXEL_MODE_BGRA),
        (bmp_w, bmp_h, 0, 0),
        &mut raw_strike,
    );
    let clamped_px: f32 = quantize_physical_font_size(size_px);
    let out_h: u32 = ((clamped_px * 1.04).ceil().max(8.0) as u32) + 2;
    let target_h: u32 = (clamped_px.round().max(4.0) as u32).min(out_h.saturating_sub(2).max(1));
    let target_w_f: f32 = ((bmp_w.max(1) as f32) * (target_h as f32)) / (bmp_h.max(1) as f32);
    let target_w: u32 = target_w_f.round().max(1.0) as u32;
    let mut scaled: Vec<u8> = Vec::new();
    scale_rgba_bitmap_bilinear(
        raw_strike.as_slice(),
        (bmp_w, bmp_h),
        (target_w, target_h),
        &mut scaled,
    );
    let out_w: u32 = target_w.saturating_add(4).max(4);
    let adv_f: f32 = (target_w_f + 2.0).max(1.0);
    let advance: u32 = adv_f.round().max(1.0) as u32;
    let advance_q4: u32 = (adv_f * GLYPH_ADVANCE_Q4_SCALE).round().max(1.0) as u32;
    let baseline_y: u16 = (((out_h as f32) + clamped_px * CANONICAL_BASELINE_SHIFT_RATIO) * 0.5)
        .round()
        .clamp(1.0, (out_h as f32).min(u16::MAX as f32)) as u16;
    let dst_x0: usize = 1;
    let dst_y0: usize = (out_h.saturating_sub(target_h) / 2) as usize;
    dst.clear();
    dst.resize(
        (out_w as usize)
            .saturating_mul(out_h as usize)
            .saturating_mul(4),
        0,
    );
    let row_bytes: usize = (target_w as usize).saturating_mul(4);
    for row in 0..(target_h as usize) {
        let src_off: usize = row.saturating_mul(row_bytes);
        let dst_off: usize = (dst_y0 + row)
            .saturating_mul(out_w as usize)
            .saturating_add(dst_x0)
            .saturating_mul(4);
        if dst_off + row_bytes <= dst.len() && src_off + row_bytes <= scaled.len() {
            dst[dst_off..dst_off + row_bytes]
                .copy_from_slice(&scaled[src_off..src_off + row_bytes]);
        }
    }
    (out_w, out_h, advance, advance_q4, 0, baseline_y)
}

/// Rasterizes a glyph on Linux / Android directly into reusable `dst` storage via FreeType 2 + Android `AFontMatcher`.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
/// - `&mut Vec<u8>` - Reusable alpha8 destination buffer.
///
/// # Returns
///
/// - `Option<(u32, u32, u32)>` - Tuple `(out_w, out_h, advance)` on success.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn rasterize_freetype_glyph_into(key: GlyphKey, dst: &mut Vec<u8>) -> Option<(u32, u32, u32)> {
    FREETYPE_RUNTIME_CACHE
        .try_with(|cell: &RefCell<Option<Option<FreeTypeRuntime>>>| {
            let mut guard: RefMut<'_, Option<Option<FreeTypeRuntime>>> =
                cell.try_borrow_mut().ok()?;
            if guard.is_none() {
                *guard = Some(init_freetype_runtime());
            }
            let runtime_ref: &mut FreeTypeRuntime = guard.as_mut()?.as_mut()?;
            rasterize_freetype_entry_into(runtime_ref, key, dst)
        })
        .ok()
        .flatten()
}

/// Composites positioned HarfBuzz-shaped FreeType glyph bitmaps into one tight alpha8 or straight RGBA8 `RasterizedGlyph`.
///
/// # Arguments
///
/// - `&[ShapedClusterBitmap]` - Positioned decoded glyph bitmaps `(x, y, w, h, is_rgba, pixels)`.
/// - `(i32, i32, i32)` - Line metrics tuple `(ascent, descent, total_adv_26_6)`.
///
/// # Returns
///
/// - `RasterizedGlyph` - Composited cluster bitmap with `advance_q4` and negative `bearing_x`.
#[cfg(target_os = "linux")]
pub(crate) fn composite_freetype_shaped_glyphs(
    bitmaps: &[ShapedClusterBitmap],
    metrics: (i32, i32, i32),
) -> RasterizedGlyph {
    let (ascent, descent, total_adv_26_6): (i32, i32, i32) = metrics;
    let mut any_rgba: bool = false;
    let mut min_x: i32 = 0;
    let mut max_x: i32 = 0;
    let mut min_y: i32 = 0;
    let mut max_y: i32 = ascent.saturating_add(descent);
    for (gx, gy, gw, gh, is_rgba, _) in bitmaps.iter() {
        any_rgba = any_rgba || *is_rgba;
        if *gw > 0 && *gh > 0 {
            min_x = min_x.min(*gx);
            max_x = max_x.max(gx.saturating_add(*gw as i32));
            min_y = min_y.min(*gy);
            max_y = max_y.max(gy.saturating_add(*gh as i32));
        }
    }
    let bearing_x: i16 = min_x.min(0).clamp(i16::MIN as i32, 0) as i16;
    let shift_x: i32 = 1_i32.saturating_sub(bearing_x as i32);
    let shift_y: i32 = 1_i32.saturating_sub(min_y.min(0));
    let adv_px: u32 = ((total_adv_26_6.saturating_add(32)) >> 6).max(1) as u32;
    let adv_q4: u32 = ((total_adv_26_6.max(0).saturating_add(2)) >> 2).max(1) as u32;
    let out_w: u32 = (adv_px as i32)
        .max(max_x.saturating_add(shift_x))
        .saturating_add(3)
        .clamp(4, FT_MAX_CLUSTER_DIM) as u32;
    let out_h: u32 = max_y
        .saturating_add(shift_y)
        .saturating_add(2)
        .clamp(8, FT_MAX_CLUSTER_DIM) as u32;
    let baseline_y: u16 = ascent
        .saturating_add(shift_y)
        .clamp(1, (out_h as i32).min(u16::MAX as i32)) as u16;
    let ow: usize = out_w as usize;
    let oh: usize = out_h as usize;
    let mut out: Vec<u8> = vec![0_u8; ow * oh * if any_rgba { 4 } else { 1 }];
    for (gx, gy, gw, gh, is_rgba, pixels) in bitmaps.iter() {
        let w: usize = *gw as usize;
        let h: usize = *gh as usize;
        let dx0: i32 = gx.saturating_add(shift_x);
        let dy0: i32 = gy.saturating_add(shift_y);
        for row in 0..h {
            let dy: i32 = dy0.saturating_add(row as i32);
            if dy < 0 || (dy as usize) >= oh {
                continue;
            }
            for col in 0..w {
                let dx: i32 = dx0.saturating_add(col as i32);
                if dx < 0 || (dx as usize) >= ow {
                    continue;
                }
                let src_i: usize = row * w + col;
                let dst_i: usize = (dy as usize) * ow + (dx as usize);
                if any_rgba {
                    let (sr, sg, sb, sa): (u32, u32, u32, u32) = if *is_rgba {
                        let o: usize = src_i * 4;
                        (
                            u32::from(pixels[o]),
                            u32::from(pixels[o + 1]),
                            u32::from(pixels[o + 2]),
                            u32::from(pixels[o + 3]),
                        )
                    } else {
                        (255, 255, 255, u32::from(pixels[src_i]))
                    };
                    if sa == 0 {
                        continue;
                    }
                    let d: usize = dst_i * 4;
                    let inv: u32 = 255 - sa;
                    let da: u32 = u32::from(out[d + 3]);
                    let oa: u32 = sa + (da * inv + 127) / 255;
                    out[d] = ((sr * sa + u32::from(out[d]) * da * inv / 255) / oa) as u8;
                    out[d + 1] = ((sg * sa + u32::from(out[d + 1]) * da * inv / 255) / oa) as u8;
                    out[d + 2] = ((sb * sa + u32::from(out[d + 2]) * da * inv / 255) / oa) as u8;
                    out[d + 3] = oa as u8;
                } else {
                    out[dst_i] = out[dst_i].max(pixels[src_i]);
                }
            }
        }
    }
    rasterized_glyph_with_metrics(out_w, out_h, adv_px, out, (adv_q4, bearing_x, baseline_y))
}

/// Shapes and rasterizes a grapheme cluster on Linux and OpenHarmony using dynamically loaded HarfBuzz and FreeType (plus Fontconfig on desktop Linux).
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Shaped alpha8 or straight RGBA8 bitmap, or `None` when HarfBuzz/fonts are unavailable.
#[cfg(target_os = "linux")]
pub(crate) fn rasterize_freetype_cluster(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    if cluster.is_empty() {
        return None;
    }
    let hb: HarfBuzzLib = load_harfbuzz_lib()?;
    let base_ch: char = cluster
        .chars()
        .find(|&ch: &char| !is_zero_width_or_combining(ch) || is_emoji_modifier(ch))
        .or_else(|| cluster.chars().next())?;
    let expect_color: bool = is_emoji_presentation_cluster(cluster);
    let size_px: f32 = quantize_physical_font_size(physical_size);
    let size_tenths: u32 = (size_px * 10.0).round() as u32;
    let is_bold: bool = style.get_weight().is_bold();
    let is_italic: bool = style.get_italic();
    let is_mono: bool = style.get_family() == FontFamily::Monospace;
    #[cfg(not(target_env = "ohos"))]
    let fc_style: (bool, bool, FontFamily) = (is_bold, is_italic, style.get_family());
    FREETYPE_RUNTIME_CACHE
        .try_with(|cell: &RefCell<Option<Option<FreeTypeRuntime>>>| {
            let mut guard: RefMut<'_, Option<Option<FreeTypeRuntime>>> =
                cell.try_borrow_mut().ok()?;
            if guard.is_none() {
                *guard = Some(init_freetype_runtime());
            }
            let rt: &mut FreeTypeRuntime = guard.as_mut()?.as_mut()?;
            let lib: *mut c_void = rt.library;
            let new_face: FtNewFaceFn = rt.new_face;
            let get_char_index: FtGetCharIndexFn = rt.get_char_index;
            let set_pixel_sizes: FtSetPixelSizesFn = rt.set_pixel_sizes;
            let set_char_size: Option<FtSetCharSizeFn> = rt.set_char_size;
            let select_size: Option<FtSelectSizeFn> = rt.select_size;
            let load_glyph: FtLoadGlyphFn = rt.load_glyph;
            let set_transform: Option<FtSetTransformFn> = rt.set_transform;
            let cp: usize = base_ch as usize;
            let mut active_slot: u8 = u8::MAX;
            #[cfg(not(target_env = "ohos"))]
            let mut fb_idx_opt: Option<usize> = None;
            // SAFETY: Face handles and FreeType/HarfBuzz pointers belong to this thread's initialized `FreeTypeRuntime`.
            unsafe {
                if expect_color {
                    let ef: *mut FtFaceRec = freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.emoji,
                        &LINUX_EMOJI_FONT_CANDIDATES,
                        true,
                    );
                    if !ef.is_null() {
                        active_slot = 6;
                    }
                    #[cfg(not(target_env = "ohos"))]
                    if active_slot == u8::MAX
                        && let Some(fb) = linux_resolve_fontconfig_slot(rt, base_ch, fc_style, true)
                    {
                        active_slot = 7;
                        fb_idx_opt = Some(fb);
                    }
                } else {
                    let mut primary_slot: u8 = 0;
                    if is_mono {
                        if is_bold
                            && !freetype_resolve_lazy_face(
                                lib,
                                new_face,
                                &mut rt.mono_bold,
                                &LINUX_MONO_BOLD_FONT_CANDIDATES,
                                false,
                            )
                            .is_null()
                        {
                            primary_slot = 3;
                        } else if !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.mono,
                            &LINUX_MONO_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                        {
                            primary_slot = 2;
                        }
                    } else if is_bold && is_italic {
                        if !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.bold_italic,
                            &LINUX_BOLD_ITALIC_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                        {
                            primary_slot = 9;
                        } else if !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.bold,
                            &LINUX_BOLD_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                        {
                            primary_slot = 1;
                        }
                    } else if is_italic {
                        if !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.italic,
                            &LINUX_ITALIC_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                        {
                            primary_slot = 8;
                        }
                    } else if is_bold
                        && !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.bold,
                            &LINUX_BOLD_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                    {
                        primary_slot = 1;
                    }
                    let primary_face: *mut FtFaceRec = match primary_slot {
                        1 => rt.bold.face,
                        2 => rt.mono.face,
                        3 => rt.mono_bold.face,
                        8 => rt.italic.face,
                        9 => rt.bold_italic.face,
                        _ => freetype_ensure_regular_face(rt),
                    };
                    if !primary_face.is_null() && get_char_index(primary_face, cp) != 0 {
                        active_slot = primary_slot;
                    } else {
                        let reg: *mut FtFaceRec = freetype_ensure_regular_face(rt);
                        if !reg.is_null() && get_char_index(reg, cp) != 0 {
                            active_slot = 0;
                        }
                        #[cfg(not(target_env = "ohos"))]
                        if active_slot == u8::MAX
                            && let Some(fb) =
                                linux_resolve_fontconfig_slot(rt, base_ch, fc_style, false)
                            && get_char_index(rt.linux_fallbacks[fb].slot.face, cp) != 0
                        {
                            active_slot = 7;
                            fb_idx_opt = Some(fb);
                        }
                        if active_slot == u8::MAX {
                            let cf: *mut FtFaceRec = freetype_resolve_lazy_face(
                                lib,
                                new_face,
                                &mut rt.cjk,
                                &LINUX_CJK_FONT_CANDIDATES,
                                true,
                            );
                            if !cf.is_null() && get_char_index(cf, cp) != 0 {
                                active_slot = 4;
                            }
                        }
                    }
                }
                let slot_ref: &mut FtLazyFace = match active_slot {
                    0 => &mut rt.regular,
                    1 => &mut rt.bold,
                    2 => &mut rt.mono,
                    3 => &mut rt.mono_bold,
                    4 => &mut rt.cjk,
                    6 => &mut rt.emoji,
                    #[cfg(not(target_env = "ohos"))]
                    7 => &mut rt.linux_fallbacks[fb_idx_opt?].slot,
                    8 => &mut rt.italic,
                    9 => &mut rt.bold_italic,
                    _ => return None,
                };
                if !freetype_ensure_pixel_size(
                    set_char_size,
                    set_pixel_sizes,
                    select_size,
                    slot_ref,
                    size_tenths,
                ) {
                    return None;
                }
                if slot_ref.hb_font.is_null() {
                    slot_ref.hb_font = (hb.ft_font_create_ref)(slot_ref.face);
                    if slot_ref.hb_font.is_null() {
                        return None;
                    }
                }
                let hb_buf: *mut c_void = (hb.buffer_create)();
                if hb_buf.is_null() {
                    return None;
                }
                let len_i32: i32 = cluster.len().min(i32::MAX as usize) as i32;
                (hb.buffer_add_utf8)(
                    hb_buf,
                    cluster.as_ptr().cast::<c_char>(),
                    len_i32,
                    0,
                    len_i32,
                );
                (hb.buffer_guess_props)(hb_buf);
                (hb.shape)(slot_ref.hb_font, hb_buf, null(), 0);
                let mut info_len: u32 = 0;
                let mut pos_len: u32 = 0;
                let infos_ptr: *const HbGlyphInfo = (hb.buffer_get_infos)(hb_buf, &mut info_len);
                let pos_ptr: *const HbGlyphPosition = (hb.buffer_get_pos)(hb_buf, &mut pos_len);
                let count: usize = info_len.min(pos_len) as usize;
                let mut shaped: Vec<(u32, i32, i32, i32)> = Vec::with_capacity(count);
                if count > 0 && !infos_ptr.is_null() && !pos_ptr.is_null() {
                    let infos: &[HbGlyphInfo] = from_raw_parts(infos_ptr, count);
                    let positions: &[HbGlyphPosition] = from_raw_parts(pos_ptr, count);
                    for (info, pos) in infos.iter().zip(positions.iter()) {
                        shaped.push((info.codepoint, pos.x_advance, pos.x_offset, pos.y_offset));
                    }
                }
                (hb.buffer_destroy)(hb_buf);
                if shaped.is_empty()
                    || shaped
                        .iter()
                        .any(|&(gid, _, _, _): &(u32, i32, i32, i32)| gid == 0)
                {
                    return None;
                }
                let face: *mut FtFaceRec = slot_ref.face;
                let face_ref: &FtFaceRec = &*face;
                if face_ref.glyph.is_null() || face_ref.size.is_null() {
                    return None;
                }
                let size_rec: &FtSizeRec = &*face_ref.size;
                let ascent: i32 = ((size_rec.metrics.ascender + 63) >> 6)
                    .max((size_px * 0.80).ceil() as isize) as i32;
                let descent: i32 = (((-size_rec.metrics.descender) + 63) >> 6)
                    .max((size_px * 0.24).ceil() as isize)
                    as i32;
                let need_synthetic_oblique: bool = is_italic
                    && active_slot != 8
                    && active_slot != 9
                    && active_slot != 7
                    && active_slot != 6;
                if let Some(tf_fn) = set_transform {
                    if need_synthetic_oblique {
                        let oblique: FtMatrix = FtMatrix {
                            xx: FT_FIXED_ONE,
                            xy: FT_OBLIQUE_SHEAR_XY,
                            yx: 0,
                            yy: FT_FIXED_ONE,
                        };
                        tf_fn(face, &oblique, null());
                    } else {
                        tf_fn(face, null(), null());
                    }
                }
                let target_h_px: i32 = size_px.round().max(4.0) as i32;
                let mut bitmaps: Vec<ShapedClusterBitmap> = Vec::with_capacity(shaped.len());
                let mut pen_x: i32 = 0;
                let light_render_flags: i32 = FT_LOAD_RENDER | FT_LOAD_TARGET_LIGHT;
                let light_color_flags: i32 = light_render_flags | FT_LOAD_COLOR;
                for &(gid, x_adv, x_off, y_off) in shaped.iter() {
                    if load_glyph(face, gid, light_color_flags) != 0
                        && load_glyph(face, gid, light_render_flags) != 0
                        && load_glyph(face, gid, FT_LOAD_RENDER) != 0
                    {
                        return None;
                    }
                    let gs: &FtGlyphSlotRec = &*(*face).glyph;
                    let bw: i32 = gs.bitmap.width as i32;
                    let bh: i32 = gs.bitmap.rows as i32;
                    let pitch: i32 = gs.bitmap.pitch;
                    let abs_p: usize = pitch.unsigned_abs() as usize;
                    let src: &[u8] = if bw > 0 && bh > 0 && abs_p > 0 && !gs.bitmap.buffer.is_null()
                    {
                        from_raw_parts(gs.bitmap.buffer, (bh as usize).saturating_mul(abs_p))
                    } else {
                        &[]
                    };
                    let is_bgra: bool = gs.bitmap.pixel_mode == FT_PIXEL_MODE_BGRA;
                    if is_bgra && bw > 0 && bh > 0 && bh != target_h_px {
                        let mut scaled: Vec<u8> = Vec::new();
                        let (ow, oh, adv, adv_q4, bx, by): (u32, u32, u32, u32, i16, u16) =
                            decode_and_scale_freetype_color_strike(
                                src,
                                (bw as u32, bh as u32, pitch),
                                size_px,
                                &mut scaled,
                            );
                        if shaped.len() == 1 {
                            return Some(rasterized_glyph_with_metrics(
                                ow,
                                oh,
                                adv,
                                scaled,
                                (adv_q4, bx, by),
                            ));
                        }
                        let gx: i32 = (pen_x.saturating_add(x_off) + 32) >> 6;
                        bitmaps.push((gx, 0, ow, oh, true, scaled));
                        pen_x = pen_x.saturating_add((adv as i32) << 6);
                        continue;
                    }
                    let mut decoded: Vec<u8> = Vec::new();
                    if bw > 0 && bh > 0 {
                        decode_freetype_bitmap_into(
                            src,
                            (bw as u32, bh as u32, pitch, gs.bitmap.pixel_mode),
                            (bw as u32, bh as u32, 0, 0),
                            &mut decoded,
                        );
                    }
                    let gx: i32 =
                        ((pen_x.saturating_add(x_off) + 32) >> 6).saturating_add(gs.bitmap_left);
                    let gy: i32 = ascent
                        .saturating_sub(gs.bitmap_top)
                        .saturating_sub((y_off + 32) >> 6);
                    bitmaps.push((gx, gy, bw.max(0) as u32, bh.max(0) as u32, is_bgra, decoded));
                    pen_x = pen_x.saturating_add(x_adv);
                }
                Some(composite_freetype_shaped_glyphs(
                    bitmaps.as_slice(),
                    (ascent, descent, pen_x),
                ))
            }
        })
        .ok()
        .flatten()
}

/// Shapes a directional text run on Linux and OpenHarmony via HarfBuzz `hb_shape`, returning logical per-grapheme advances.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical advances aligned 1:1 with `next_grapheme_boundary`, or `None` when HarfBuzz or single-face coverage is unavailable.
#[cfg(target_os = "linux")]
pub(crate) fn shape_freetype_harfbuzz_run(
    text: &str,
    style: TextStyle,
    _rtl: bool,
) -> Option<Vec<f32>> {
    if text.is_empty() {
        return Some(Vec::new());
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 || is_emoji_presentation_cluster(text) {
        return None;
    }
    let hb: HarfBuzzLib = load_harfbuzz_lib()?;
    let scale: f32 = native_text_metrics_scale();
    let inv_scale: f32 = 1.0 / scale;
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    let phys_size: f32 = quantize_physical_font_size(raw_fs * scale);
    let size_tenths: u32 = (phys_size * 10.0).round() as u32;
    let mut byte_starts: Vec<usize> = Vec::new();
    let mut is_zw: Vec<bool> = Vec::new();
    let mut byte_idx: usize = 0;
    while byte_idx < text.len() {
        let next_idx: usize = next_grapheme_boundary(text, byte_idx);
        let cluster: &str = &text[byte_idx..next_idx];
        byte_starts.push(byte_idx);
        let zw: bool = cluster
            .chars()
            .all(|ch: char| is_zero_width_or_combining(ch) && !is_emoji_modifier(ch));
        is_zw.push(zw);
        byte_idx = next_idx;
    }
    let base_ch: char = text
        .chars()
        .find(|&ch: &char| !is_zero_width_or_combining(ch) || is_emoji_modifier(ch))
        .or_else(|| text.chars().next())?;
    let is_bold: bool = style.get_weight().is_bold();
    let is_italic: bool = style.get_italic();
    let is_mono: bool = style.get_family() == FontFamily::Monospace;
    #[cfg(not(target_env = "ohos"))]
    let fc_style: (bool, bool, FontFamily) = (is_bold, is_italic, style.get_family());
    FREETYPE_RUNTIME_CACHE
        .try_with(|cell: &RefCell<Option<Option<FreeTypeRuntime>>>| {
            let mut guard: RefMut<'_, Option<Option<FreeTypeRuntime>>> =
                cell.try_borrow_mut().ok()?;
            if guard.is_none() {
                *guard = Some(init_freetype_runtime());
            }
            let rt: &mut FreeTypeRuntime = guard.as_mut()?.as_mut()?;
            let lib: *mut c_void = rt.library;
            let new_face: FtNewFaceFn = rt.new_face;
            let get_char_index: FtGetCharIndexFn = rt.get_char_index;
            let set_pixel_sizes: FtSetPixelSizesFn = rt.set_pixel_sizes;
            let set_char_size: Option<FtSetCharSizeFn> = rt.set_char_size;
            let select_size: Option<FtSelectSizeFn> = rt.select_size;
            let cp: usize = base_ch as usize;
            let mut active_slot: u8 = u8::MAX;
            #[cfg(not(target_env = "ohos"))]
            let mut fb_idx_opt: Option<usize> = None;
            // SAFETY: Face handles and HarfBuzz pointers belong to this thread's initialized `FreeTypeRuntime`.
            unsafe {
                let mut primary_slot: u8 = 0;
                if is_mono {
                    if is_bold
                        && !freetype_resolve_lazy_face(
                            lib,
                            new_face,
                            &mut rt.mono_bold,
                            &LINUX_MONO_BOLD_FONT_CANDIDATES,
                            false,
                        )
                        .is_null()
                    {
                        primary_slot = 3;
                    } else if !freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.mono,
                        &LINUX_MONO_FONT_CANDIDATES,
                        false,
                    )
                    .is_null()
                    {
                        primary_slot = 2;
                    }
                } else if is_bold && is_italic {
                    if !freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.bold_italic,
                        &LINUX_BOLD_ITALIC_FONT_CANDIDATES,
                        false,
                    )
                    .is_null()
                    {
                        primary_slot = 9;
                    } else if !freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.bold,
                        &LINUX_BOLD_FONT_CANDIDATES,
                        false,
                    )
                    .is_null()
                    {
                        primary_slot = 1;
                    }
                } else if is_italic {
                    if !freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.italic,
                        &LINUX_ITALIC_FONT_CANDIDATES,
                        false,
                    )
                    .is_null()
                    {
                        primary_slot = 8;
                    }
                } else if is_bold
                    && !freetype_resolve_lazy_face(
                        lib,
                        new_face,
                        &mut rt.bold,
                        &LINUX_BOLD_FONT_CANDIDATES,
                        false,
                    )
                    .is_null()
                {
                    primary_slot = 1;
                }
                let primary_face: *mut FtFaceRec = match primary_slot {
                    1 => rt.bold.face,
                    2 => rt.mono.face,
                    3 => rt.mono_bold.face,
                    8 => rt.italic.face,
                    9 => rt.bold_italic.face,
                    _ => freetype_ensure_regular_face(rt),
                };
                if !primary_face.is_null() && get_char_index(primary_face, cp) != 0 {
                    active_slot = primary_slot;
                } else {
                    let reg: *mut FtFaceRec = freetype_ensure_regular_face(rt);
                    if !reg.is_null() && get_char_index(reg, cp) != 0 {
                        active_slot = 0;
                    }
                    #[cfg(not(target_env = "ohos"))]
                    if active_slot == u8::MAX
                        && let Some(fb) =
                            linux_resolve_fontconfig_slot(rt, base_ch, fc_style, false)
                        && get_char_index(rt.linux_fallbacks[fb].slot.face, cp) != 0
                    {
                        active_slot = 7;
                        fb_idx_opt = Some(fb);
                    }
                }
                let slot_ref: &mut FtLazyFace = match active_slot {
                    0 => &mut rt.regular,
                    1 => &mut rt.bold,
                    2 => &mut rt.mono,
                    3 => &mut rt.mono_bold,
                    #[cfg(not(target_env = "ohos"))]
                    7 => &mut rt.linux_fallbacks[fb_idx_opt?].slot,
                    8 => &mut rt.italic,
                    9 => &mut rt.bold_italic,
                    _ => return None,
                };
                if !freetype_ensure_pixel_size(
                    set_char_size,
                    set_pixel_sizes,
                    select_size,
                    slot_ref,
                    size_tenths,
                ) {
                    return None;
                }
                if slot_ref.hb_font.is_null() {
                    slot_ref.hb_font = (hb.ft_font_create_ref)(slot_ref.face);
                    if slot_ref.hb_font.is_null() {
                        return None;
                    }
                }
                let hb_buf: *mut c_void = (hb.buffer_create)();
                if hb_buf.is_null() {
                    return None;
                }
                let len_i32: i32 = text.len().min(i32::MAX as usize) as i32;
                (hb.buffer_add_utf8)(hb_buf, text.as_ptr().cast::<c_char>(), len_i32, 0, len_i32);
                (hb.buffer_guess_props)(hb_buf);
                (hb.shape)(slot_ref.hb_font, hb_buf, null(), 0);
                let mut info_len: u32 = 0;
                let mut pos_len: u32 = 0;
                let infos_ptr: *const HbGlyphInfo = (hb.buffer_get_infos)(hb_buf, &mut info_len);
                let pos_ptr: *const HbGlyphPosition = (hb.buffer_get_pos)(hb_buf, &mut pos_len);
                let count: usize = info_len.min(pos_len) as usize;
                let mut out: Vec<f32> = vec![0.0; byte_starts.len()];
                let mut valid: bool = count > 0 && !infos_ptr.is_null() && !pos_ptr.is_null();
                if valid {
                    let infos: &[HbGlyphInfo] = from_raw_parts(infos_ptr, count);
                    let positions: &[HbGlyphPosition] = from_raw_parts(pos_ptr, count);
                    for (info, pos) in infos.iter().zip(positions.iter()) {
                        if info.codepoint == 0 {
                            valid = false;
                            break;
                        }
                        let bucket: usize = byte_starts
                            .partition_point(|&s: &usize| s <= (info.cluster as usize))
                            .saturating_sub(1);
                        if bucket < out.len() && pos.x_advance > 0 {
                            out[bucket] += ((pos.x_advance as f32) / 64.0) * inv_scale;
                        }
                    }
                }
                (hb.buffer_destroy)(hb_buf);
                if !valid {
                    return None;
                }
                for (adv_slot, &zw) in out.iter_mut().zip(is_zw.iter()) {
                    if !zw {
                        *adv_slot = (*adv_slot + letter_spacing).max(0.0);
                    }
                }
                Some(out)
            }
        })
        .ok()
        .flatten()
}

#[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
/// Dispatches whole-run OS native shaping to Apple CoreText `CTLineGetGlyphRuns`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical per-grapheme advances aligned 1:1 with `next_grapheme_boundary`, or `None` for fallback.
#[must_use]
pub(crate) fn shape_native_run_advances(
    text: &str,
    style: TextStyle,
    rtl: bool,
) -> Option<Vec<f32>> {
    shape_coretext_run(text, style, rtl)
}

#[cfg(target_os = "windows")]
/// Dispatches whole-run OS native shaping to Windows DirectWrite `IDWriteTextLayout`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical per-grapheme advances aligned 1:1 with `next_grapheme_boundary`, or `None` for fallback.
#[must_use]
pub(crate) fn shape_native_run_advances(
    text: &str,
    style: TextStyle,
    rtl: bool,
) -> Option<Vec<f32>> {
    shape_win32_dwrite_run(text, style, rtl)
}

#[cfg(target_os = "linux")]
/// Dispatches whole-run OS native shaping to Linux and OpenHarmony HarfBuzz `hb_shape`.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Logical per-grapheme advances aligned 1:1 with `next_grapheme_boundary`, or `None` for fallback.
#[must_use]
pub(crate) fn shape_native_run_advances(
    text: &str,
    style: TextStyle,
    rtl: bool,
) -> Option<Vec<f32>> {
    shape_freetype_harfbuzz_run(text, style, rtl)
}

#[cfg(any(target_os = "android", target_arch = "wasm32"))]
/// Returns `None` on Android and Web targets so whole-run shaping falls back cleanly to per-cluster metrics.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 directional run slice.
/// - `TextStyle` - Logical typography style.
/// - `bool` - Whether this run is right-to-left.
///
/// # Returns
///
/// - `Option<Vec<f32>>` - Always `None` on targets without whole-run OS shaper hooks.
#[must_use]
pub(crate) fn shape_native_run_advances(
    _text: &str,
    _style: TextStyle,
    _rtl: bool,
) -> Option<Vec<f32>> {
    None
}

/// Rasterizes a Unicode or ASCII glyph on Linux / Android using dynamically loaded FreeType 2 with lazy style and CJK/Android fallback faces.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased coverage bitmap matching CoreText baseline alignment.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn rasterize_freetype_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    FREETYPE_RUNTIME_CACHE
        .try_with(|cell: &RefCell<Option<Option<FreeTypeRuntime>>>| {
            let mut guard: RefMut<'_, Option<Option<FreeTypeRuntime>>> =
                cell.try_borrow_mut().ok()?;
            if guard.is_none() {
                *guard = Some(init_freetype_runtime());
            }
            let runtime_ref: &mut FreeTypeRuntime = guard.as_mut()?.as_mut()?;
            let mut coverage: Vec<u8> = Vec::new();
            let (out_w, out_h, advance, advance_q4, bearing_x, baseline_y): (
                u32,
                u32,
                u32,
                u32,
                i16,
                u16,
            ) = rasterize_freetype_entry_metrics_into(runtime_ref, key, &mut coverage)?;
            Some(rasterized_glyph_with_metrics(
                out_w,
                out_h,
                advance,
                coverage,
                (advance_q4, bearing_x, baseline_y),
            ))
        })
        .ok()
        .flatten()
}

/// Batch-rasterizes missing Linux / Android glyphs under a single thread-local FreeType borrow.
///
/// # Arguments
///
/// - `&[GlyphKey]` - Slice of missing glyph keys.
///
/// # Returns
///
/// - `Vec<Option<RasterizedGlyph>>` - Rasterized bitmaps aligned 1:1 with `keys`.
#[cfg(any(target_os = "linux", target_os = "android"))]
fn rasterize_freetype_batch(keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
    FREETYPE_RUNTIME_CACHE
        .try_with(|cell: &RefCell<Option<Option<FreeTypeRuntime>>>| {
            let Ok(mut guard) = cell.try_borrow_mut() else {
                return vec![None; keys.len()];
            };
            if guard.is_none() {
                *guard = Some(init_freetype_runtime());
            }
            let Some(Some(runtime_ref)) = guard.as_mut() else {
                return vec![None; keys.len()];
            };
            let mut results: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(keys.len());
            for &key in keys.iter() {
                let mut coverage: Vec<u8> = Vec::new();
                if let Some((out_w, out_h, advance, advance_q4, bearing_x, baseline_y)) =
                    rasterize_freetype_entry_metrics_into(runtime_ref, key, &mut coverage)
                {
                    results.push(Some(rasterized_glyph_with_metrics(
                        out_w,
                        out_h,
                        advance,
                        coverage,
                        (advance_q4, bearing_x, baseline_y),
                    )));
                } else {
                    results.push(None);
                }
            }
            results
        })
        .unwrap_or_else(|_| vec![None; keys.len()])
}

/// Lazily initializes or grows either the GPU-resident or CPU-backed (`willReadFrequently`) offscreen Web `<canvas>` surface.
///
/// # Arguments
///
/// - `&mut WebFontScratch` - Thread-local Web font scratchpad owning both canvas surfaces.
/// - `(u32, u32)` - Minimum required `(width, height)` in pixels.
/// - `bool` - `true` selects the GPU-resident strip surface; `false` selects the CPU-backed readback surface.
///
/// # Returns
///
/// - `Option<()>` - `Some(())` once the selected canvas and 2D context are ready.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn ensure_web_surface(
    scratch: &mut WebFontScratch,
    need_dims: (u32, u32),
    use_gpu_surface: bool,
) -> Option<()> {
    let (need_w, need_h): (u32, u32) = need_dims;
    let (canvas, ctx2d, width, height, last_sig): (
        &mut Option<HtmlCanvasElement>,
        &mut Option<CanvasRenderingContext2d>,
        &mut u32,
        &mut u32,
        &mut u32,
    ) = if use_gpu_surface {
        (
            &mut scratch.gpu_canvas,
            &mut scratch.gpu_ctx2d,
            &mut scratch.gpu_width,
            &mut scratch.gpu_height,
            &mut scratch.gpu_last_sig,
        )
    } else {
        (
            &mut scratch.readback_canvas,
            &mut scratch.readback_ctx2d,
            &mut scratch.readback_width,
            &mut scratch.readback_height,
            &mut scratch.readback_last_sig,
        )
    };
    let will_read_frequently: bool = !use_gpu_surface;
    if canvas.is_none() || ctx2d.is_none() {
        let init_w: u32 = need_w.max(WEB_FONT_SCRATCH_INIT_DIM).next_power_of_two();
        let init_h: u32 = need_h.max(WEB_FONT_SCRATCH_INIT_DIM).next_power_of_two();
        let next_canvas: HtmlCanvasElement = if let Some(el) = window()
            .and_then(|win: Window| win.document())
            .and_then(|doc: Document| doc.create_element(WEB_FONT_CANVAS_TAG).ok())
            && let Ok(dom_canvas) = el.dyn_into::<HtmlCanvasElement>()
        {
            dom_canvas.set_width(init_w);
            dom_canvas.set_height(init_h);
            dom_canvas
        } else {
            let green_val: JsValue = global().into();
            let factory_val: JsValue =
                Reflect::get(&green_val, &JsValue::from_str(WEB_FONT_OFFSCREEN_FACTORY)).ok()?;
            let factory_fn: Function = factory_val.dyn_into::<Function>().ok()?;
            let created: JsValue = factory_fn
                .call2(
                    &green_val,
                    &JsValue::from_f64(init_w as f64),
                    &JsValue::from_f64(init_h as f64),
                )
                .ok()?;
            if created.is_null() || created.is_undefined() {
                return None;
            }
            created.unchecked_into::<HtmlCanvasElement>()
        };
        let raw: Object = if will_read_frequently {
            let opts: Object = Object::new();
            let _: Result<bool, JsValue> = Reflect::set(
                &opts,
                &JsValue::from_str(WEB_FONT_WILL_READ_FREQUENTLY),
                &JsValue::TRUE,
            );
            match next_canvas.get_context_with_context_options(WEB_FONT_CONTEXT_2D, &opts) {
                Ok(Some(ctx)) => ctx,
                _ => next_canvas.get_context(WEB_FONT_CONTEXT_2D).ok()??,
            }
        } else {
            next_canvas.get_context(WEB_FONT_CONTEXT_2D).ok()??
        };
        let next_ctx2d: CanvasRenderingContext2d = raw.unchecked_into::<CanvasRenderingContext2d>();
        next_ctx2d.set_fill_style_str(WEB_FONT_WHITE);
        *canvas = Some(next_canvas);
        *ctx2d = Some(next_ctx2d);
        *width = init_w;
        *height = init_h;
        *last_sig = u32::MAX;
        record_primary_font_bind();
        return Some(());
    }
    if need_w > *width || need_h > *height {
        let next_w: u32 = need_w.max(*width).next_power_of_two();
        let next_h: u32 = need_h.max(*height).next_power_of_two();
        let canvas_ref: &HtmlCanvasElement = canvas.as_ref()?;
        let ctx2d_ref: &CanvasRenderingContext2d = ctx2d.as_ref()?;
        canvas_ref.set_width(next_w);
        canvas_ref.set_height(next_h);
        ctx2d_ref.set_fill_style_str(WEB_FONT_WHITE);
        *width = next_w;
        *height = next_h;
        *last_sig = u32::MAX;
    }
    Some(())
}

/// Applies the pre-cached CSS font string for `key` to `ctx2d` only when `style_sig` changes, avoiding per-glyph `format!`.
///
/// # Arguments
///
/// - `&CanvasRenderingContext2d` - Active 2D canvas context.
/// - `&mut u32` - Cached last applied packed style signature.
/// - `&mut WebCssFontCache` - Bounded pre-cached CSS font string table.
/// - `GlyphKey` - Quantized glyph descriptor.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[inline]
fn apply_web_css_font(
    ctx2d: &CanvasRenderingContext2d,
    last_sig: &mut u32,
    css_cache: &mut WebCssFontCache,
    key: GlyphKey,
) {
    let style_sig: u32 = GlyphAtlas::pack_style_sig(
        key.get_size_tenths(),
        key.get_bold(),
        key.get_family(),
        key.get_italic(),
    );
    if *last_sig == style_sig {
        return;
    }
    let (_, font_decl): (u32, &str) = css_cache.resolve(key);
    ctx2d.set_font(font_decl);
    *last_sig = style_sig;
}

/// Measures exact Canvas 2D text bounding box, subpixel advance, left overhang bearing, and baseline offset for `text`.
///
/// # Arguments
///
/// - `&CanvasRenderingContext2d` - Active 2D canvas context with CSS font already applied.
/// - `&str` - UTF-8 glyph or grapheme cluster slice to measure.
/// - `f32` - Effective quantized physical font size in pixels.
///
/// # Returns
///
/// - `(u32, u32, u32, u32, i16, u16)` - Tuple `(cell_width, cell_height, advance, advance_q4, bearing_x, baseline_y)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn measure_web_text_box(
    ctx2d: &CanvasRenderingContext2d,
    text: &str,
    size_px: f32,
) -> (u32, u32, u32, u32, i16, u16) {
    let fallback_w: f64 = (size_px * PROPORTIONAL_ADVANCE_RATIO) as f64;
    let fallback_asc: f64 = (size_px as f64) * (CANONICAL_ASCENT_RATIO as f64);
    let fallback_desc: f64 = (size_px as f64) * 0.24;
    let (raw_w, left_ext, right_ext, eff_asc, eff_desc): (f64, f64, f64, f64, f64) =
        match ctx2d.measure_text(text) {
            Ok(tm) => {
                let raw_width: f64 = tm.width();
                let width_val: f64 = if raw_width.is_finite() && raw_width >= 0.0 {
                    raw_width
                } else {
                    fallback_w
                };
                let left: f64 = tm.actual_bounding_box_left();
                let right: f64 = tm.actual_bounding_box_right();
                let f_asc: f64 = tm.font_bounding_box_ascent();
                let f_desc: f64 = tm.font_bounding_box_descent();
                let a_asc: f64 = tm.actual_bounding_box_ascent();
                let a_desc: f64 = tm.actual_bounding_box_descent();
                let safe_left: f64 = if left.is_finite() { left.max(0.0) } else { 0.0 };
                let safe_right: f64 = if right.is_finite() {
                    right.max(0.0)
                } else {
                    width_val
                };
                let asc_f: f64 = if f_asc.is_finite() && f_asc > 0.0 {
                    f_asc
                } else {
                    0.0
                };
                let asc_a: f64 = if a_asc.is_finite() && a_asc > 0.0 {
                    a_asc
                } else {
                    0.0
                };
                let desc_f: f64 = if f_desc.is_finite() && f_desc >= 0.0 {
                    f_desc
                } else {
                    0.0
                };
                let desc_a: f64 = if a_desc.is_finite() && a_desc >= 0.0 {
                    a_desc
                } else {
                    0.0
                };
                (
                    width_val,
                    safe_left,
                    safe_right,
                    asc_f.max(asc_a).max(fallback_asc),
                    desc_f.max(desc_a).max(fallback_desc),
                )
            }
            Err(_) => (fallback_w, 0.0, fallback_w, fallback_asc, fallback_desc),
        };
    let advance: u32 = raw_w.round().max(1.0) as u32;
    let advance_q4: u32 = (raw_w.max(0.0) * (GLYPH_ADVANCE_Q4_SCALE as f64))
        .round()
        .max(1.0) as u32;
    let bearing_x: i16 = if left_ext > 0.0 {
        -(left_ext.ceil() as i32).clamp(0, i16::MAX as i32) as i16
    } else {
        0
    };
    let draw_x_rel: f64 = 1.0 - (bearing_x as f64);
    let width_val: u32 = (draw_x_rel + raw_w.ceil() + 2.0)
        .max(draw_x_rel + right_ext.ceil() + 1.0)
        .clamp(4.0, 1024.0) as u32;
    let asc_px: u32 = eff_asc.ceil().max(1.0) as u32;
    let desc_px: u32 = eff_desc.ceil().max(1.0) as u32;
    let height_val: u32 = asc_px
        .saturating_add(desc_px)
        .saturating_add(2)
        .clamp(8, 1024);
    let baseline_y: u16 = asc_px
        .saturating_add(1)
        .clamp(1, height_val.min(u16::MAX as u32)) as u16;
    (
        width_val, height_val, advance, advance_q4, bearing_x, baseline_y,
    )
}

/// Measures a single glyph cell `(width, height, advance, advance_q4, bearing_x, baseline_y)` using pre-cached CSS font strings on `ctx2d`.
///
/// # Arguments
///
/// - `&CanvasRenderingContext2d` - Active 2D canvas context.
/// - `&mut u32` - Cached last applied packed style signature.
/// - `&mut WebCssFontCache` - Pre-cached CSS font string table.
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `(u32, u32, u32, u32, i16, u16)` - Tuple `(cell_width, cell_height, advance, advance_q4, bearing_x, baseline_y)`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn measure_web_glyph_cell(
    ctx2d: &CanvasRenderingContext2d,
    last_sig: &mut u32,
    css_cache: &mut WebCssFontCache,
    key: GlyphKey,
) -> (u32, u32, u32, u32, i16, u16) {
    let size_px: f32 = ((key.get_size_tenths() as f32) * 0.1).max(8.0);
    apply_web_css_font(ctx2d, last_sig, css_cache, key);
    let mut text_buf: [u8; 4] = [0; 4];
    let text: &str = key.get_codepoint().encode_utf8(&mut text_buf);
    measure_web_text_box(ctx2d, text, size_px)
}

/// Rasterizes all missing monochrome glyphs in `keys` onto the GPU-resident persistent Web `<canvas>` strip with **0 `getImageData` readbacks** for direct WebGL2 `texSubImage2D` / WebGPU `copyExternalImageToTexture` (skipping chromatic emoji scalars so they route through the RGBA8 color path).
///
/// # Arguments
///
/// - `&[GlyphKey]` - Missing glyph keys to pack and draw onto the strip surface.
///
/// # Returns
///
/// - `Option<(HtmlCanvasElement, WebGlyphStripBatch)>` - Ready GPU-uploadable strip canvas and non-overlapping UV placement batch.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn rasterize_web_glyph_strip_surface(
    keys: &[GlyphKey],
) -> Option<(HtmlCanvasElement, WebGlyphStripBatch)> {
    if keys.is_empty() {
        return None;
    }
    WEB_FONT_SCRATCH.with(|cell: &RefCell<WebFontScratch>| {
        let mut scratch: RefMut<'_, WebFontScratch> = cell.try_borrow_mut().ok()?;
        ensure_web_surface(
            &mut scratch,
            (WEB_FONT_SCRATCH_INIT_DIM, WEB_FONT_SCRATCH_INIT_DIM),
            true,
        )?;
        let mut measured: Vec<(GlyphKey, u32, u32, u32)> = Vec::with_capacity(keys.len());
        let mut extra_metrics: Vec<(u32, i16, u16)> = Vec::with_capacity(keys.len());
        {
            let WebFontScratch {
                gpu_ctx2d,
                gpu_last_sig,
                css_cache,
                ..
            } = &mut *scratch;
            let ctx2d_ref: &CanvasRenderingContext2d = gpu_ctx2d.as_ref()?;
            for &key in keys.iter() {
                if is_default_color_emoji_scalar(key.get_codepoint()) {
                    continue;
                }
                let (width_val, height_val, advance, advance_q4, bearing_x, baseline_y): (
                    u32,
                    u32,
                    u32,
                    u32,
                    i16,
                    u16,
                ) = measure_web_glyph_cell(ctx2d_ref, gpu_last_sig, css_cache, key);
                measured.push((key, width_val, height_val, advance));
                extra_metrics.push((advance_q4, bearing_x, baseline_y));
            }
        }
        if measured.is_empty() {
            return None;
        }
        let mut batch: WebGlyphStripBatch =
            pack_glyph_strip_placements(&measured, WEB_GLYPH_STRIP_MAX_WIDTH, 0);
        for (placement, &(adv_q4, bx, by)) in batch.placements.iter_mut().zip(extra_metrics.iter())
        {
            placement.advance_q4 = adv_q4;
            placement.bearing_x = bx;
            placement.baseline_y = by;
        }
        let strip_w: u32 = batch.get_strip_width().max(1);
        let strip_h: u32 = batch.get_strip_height().max(1);
        ensure_web_surface(&mut scratch, (strip_w, strip_h), true)?;
        let WebFontScratch {
            gpu_canvas,
            gpu_ctx2d,
            gpu_last_sig,
            css_cache,
            total_gpu_strip_batches,
            ..
        } = &mut *scratch;
        let ctx2d_ref: &CanvasRenderingContext2d = gpu_ctx2d.as_ref()?;
        ctx2d_ref.clear_rect(0.0, 0.0, strip_w as f64, strip_h as f64);
        let mut text_buf: [u8; 4] = [0; 4];
        for placement in batch.get_placements().iter() {
            let key: GlyphKey = placement.get_key();
            if key.get_codepoint() == ' ' {
                continue;
            }
            apply_web_css_font(ctx2d_ref, gpu_last_sig, css_cache, key);
            let text: &str = key.get_codepoint().encode_utf8(&mut text_buf);
            let draw_x: f64 = (placement.get_x() as f64) + 1.0 - (placement.get_bearing_x() as f64);
            let draw_y: f64 = (placement.get_y() as f64) + (placement.get_baseline_y() as f64);
            let _: Result<(), JsValue> = ctx2d_ref.fill_text(text, draw_x, draw_y);
        }
        *total_gpu_strip_batches = total_gpu_strip_batches.saturating_add(1);
        Some((gpu_canvas.as_ref()?.clone(), batch))
    })
}

/// Returns cumulative `getImageData` readbacks executed by the Web software fallback glyph rasterizer.
///
/// # Returns
///
/// - `u64` - Total batched readbacks performed on this thread.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_font_readback_count() -> u64 {
    WEB_FONT_SCRATCH.with(|cell: &RefCell<WebFontScratch>| {
        cell.try_borrow()
            .map(|source_val: Ref<'_, WebFontScratch>| source_val.total_readbacks)
            .unwrap_or(0)
    })
}

/// Returns cumulative zero-readback GPU glyph strip batches prepared for WebGL2/WebGPU upload.
///
/// # Returns
///
/// - `u64` - Total GPU strip batches rendered on this thread.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
pub(crate) fn web_font_gpu_strip_batch_count() -> u64 {
    WEB_FONT_SCRATCH.with(|cell: &RefCell<WebFontScratch>| {
        cell.try_borrow()
            .map(|source_val: Ref<'_, WebFontScratch>| source_val.total_gpu_strip_batches)
            .unwrap_or(0)
    })
}

/// Batch-rasterizes all missing glyphs in `keys` on Web onto one CPU-backed strip with **at most 1 `getImageData` readback** for the entire batch.
///
/// # Arguments
///
/// - `&[GlyphKey]` - Slice of missing glyph keys to rasterize together.
///
/// # Returns
///
/// - `Vec<Option<RasterizedGlyph>>` - Rasterized coverage bitmaps aligned 1:1 with `keys`.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn rasterize_web_canvas_batch(keys: &[GlyphKey]) -> Vec<Option<RasterizedGlyph>> {
    if keys.is_empty() {
        return Vec::new();
    }
    WEB_FONT_SCRATCH
        .try_with(|cell: &RefCell<WebFontScratch>| {
            let Ok(mut scratch) = cell.try_borrow_mut() else {
                return vec![None; keys.len()];
            };
            if ensure_web_surface(
                &mut scratch,
                (WEB_FONT_SCRATCH_INIT_DIM, WEB_FONT_SCRATCH_INIT_DIM),
                false,
            )
            .is_none()
            {
                return vec![None; keys.len()];
            }
            let mut measured: Vec<(GlyphKey, u32, u32, u32)> = Vec::with_capacity(keys.len());
            let mut extra_metrics: Vec<(u32, i16, u16)> = Vec::with_capacity(keys.len());
            let mut any_non_space: bool = false;
            {
                let WebFontScratch {
                    readback_ctx2d,
                    readback_last_sig,
                    css_cache,
                    ..
                } = &mut *scratch;
                let Some(ctx2d_ref) = readback_ctx2d.as_ref() else {
                    return vec![None; keys.len()];
                };
                for &key in keys.iter() {
                    if key.get_codepoint() != ' ' {
                        any_non_space = true;
                    }
                    let (width_val, height_val, advance, advance_q4, bearing_x, baseline_y): (
                        u32,
                        u32,
                        u32,
                        u32,
                        i16,
                        u16,
                    ) = measure_web_glyph_cell(ctx2d_ref, readback_last_sig, css_cache, key);
                    measured.push((key, width_val, height_val, advance));
                    extra_metrics.push((advance_q4, bearing_x, baseline_y));
                }
            }
            if !any_non_space {
                let mut spaces: Vec<Option<RasterizedGlyph>> = Vec::with_capacity(measured.len());
                for (&(_, span_width, span_height, advance), &(adv_q4, bx, by)) in
                    measured.iter().zip(extra_metrics.iter())
                {
                    spaces.push(Some(rasterized_glyph_with_metrics(
                        span_width,
                        span_height,
                        advance,
                        vec![0; (span_width as usize) * (span_height as usize)],
                        (adv_q4, bx, by),
                    )));
                }
                return spaces;
            }
            let mut batch: WebGlyphStripBatch =
                pack_glyph_strip_placements(&measured, WEB_GLYPH_STRIP_MAX_WIDTH, 1);
            for (placement, &(adv_q4, bx, by)) in
                batch.placements.iter_mut().zip(extra_metrics.iter())
            {
                placement.advance_q4 = adv_q4;
                placement.bearing_x = bx;
                placement.baseline_y = by;
            }
            let strip_w: u32 = batch.get_strip_width().max(1);
            let strip_h: u32 = batch.get_strip_height().max(1);
            if ensure_web_surface(&mut scratch, (strip_w, strip_h), false).is_none() {
                return vec![None; keys.len()];
            }
            let WebFontScratch {
                readback_ctx2d,
                readback_last_sig,
                css_cache,
                total_readbacks,
                ..
            } = &mut *scratch;
            let Some(ctx2d_ref) = readback_ctx2d.as_ref() else {
                return vec![None; keys.len()];
            };
            ctx2d_ref.clear_rect(0.0, 0.0, strip_w as f64, strip_h as f64);
            let mut text_buf: [u8; 4] = [0; 4];
            for placement in batch.get_placements().iter() {
                let key: GlyphKey = placement.get_key();
                if key.get_codepoint() == ' ' {
                    continue;
                }
                apply_web_css_font(ctx2d_ref, readback_last_sig, css_cache, key);
                let text: &str = key.get_codepoint().encode_utf8(&mut text_buf);
                let draw_x: f64 =
                    (placement.get_x() as f64) + 1.0 - (placement.get_bearing_x() as f64);
                let draw_y: f64 = (placement.get_y() as f64) + (placement.get_baseline_y() as f64);
                let _: Result<(), JsValue> = ctx2d_ref.fill_text(text, draw_x, draw_y);
            }
            let Ok(img) = ctx2d_ref.get_image_data(0.0, 0.0, strip_w as f64, strip_h as f64) else {
                return vec![None; keys.len()];
            };
            *total_readbacks = total_readbacks.saturating_add(1);
            let rgba: Clamped<Vec<u8>> = img.data();
            let strip_w_usize: usize = strip_w as usize;
            let mut results: Vec<Option<RasterizedGlyph>> =
                Vec::with_capacity(batch.get_placements().len());
            for placement in batch.get_placements().iter() {
                let gw: usize = placement.get_width() as usize;
                let gh: usize = placement.get_height() as usize;
                if placement.get_key().get_codepoint() == ' ' {
                    results.push(Some(rasterized_glyph_with_metrics(
                        placement.get_width(),
                        placement.get_height(),
                        placement.get_advance(),
                        vec![0; gw * gh],
                        (
                            placement.get_advance_q4(),
                            placement.get_bearing_x(),
                            placement.get_baseline_y(),
                        ),
                    )));
                    continue;
                }
                let px_x: usize = placement.get_x() as usize;
                let px_y: usize = placement.get_y() as usize;
                let mut has_color_px: bool = false;
                for row in 0..gh {
                    let row_start: usize = ((px_y + row) * strip_w_usize + px_x) * 4;
                    let row_end: usize = row_start + gw * 4;
                    if row_end <= rgba.0.len() {
                        for px in rgba.0[row_start..row_end].as_chunks::<4>().0.iter() {
                            if px[3] > 8 && (px[0] != px[1] || px[1] != px[2] || px[0] < 240) {
                                has_color_px = true;
                                break;
                            }
                        }
                    }
                    if has_color_px {
                        break;
                    }
                }
                let mut coverage: Vec<u8> = if has_color_px {
                    Vec::with_capacity(gw * gh * 4)
                } else {
                    Vec::with_capacity(gw * gh)
                };
                for row in 0..gh {
                    let row_start: usize = ((px_y + row) * strip_w_usize + px_x) * 4;
                    let row_end: usize = row_start + gw * 4;
                    if row_end <= rgba.0.len() {
                        if has_color_px {
                            coverage.extend_from_slice(&rgba.0[row_start..row_end]);
                        } else {
                            for px in rgba.0[row_start..row_end].as_chunks::<4>().0.iter() {
                                coverage.push(px[3]);
                            }
                        }
                    } else if has_color_px {
                        coverage.resize(coverage.len() + gw * 4, 0);
                    } else {
                        coverage.resize(coverage.len() + gw, 0);
                    }
                }
                results.push(Some(rasterized_glyph_with_metrics(
                    placement.get_width(),
                    placement.get_height(),
                    placement.get_advance(),
                    coverage,
                    (
                        placement.get_advance_q4(),
                        placement.get_bearing_x(),
                        placement.get_baseline_y(),
                    ),
                )));
            }
            results
        })
        .unwrap_or_else(|_| vec![None; keys.len()])
}

/// Rasterizes a multi-codepoint extended grapheme cluster on Web Canvas 2D preserving full color RGBA8 for emoji sequences and alpha8 for monochrome combining clusters.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Native browser Canvas 2D rasterized cluster bitmap.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn rasterize_web_canvas_cluster(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<RasterizedGlyph> {
    let style_key: GlyphKey = GlyphKey::from_text_style('A', physical_size, style);
    let size_px: f32 = ((style_key.get_size_tenths() as f32) * 0.1).max(8.0);
    WEB_FONT_SCRATCH
        .try_with(|cell: &RefCell<WebFontScratch>| {
            let mut scratch: RefMut<'_, WebFontScratch> = cell.try_borrow_mut().ok()?;
            let init_dim: u32 = ((size_px * 2.0).ceil() as u32).max(WEB_FONT_SCRATCH_INIT_DIM);
            ensure_web_surface(&mut scratch, (init_dim, init_dim), false)?;
            let (out_w, out_h, advance, advance_q4, bearing_x, baseline_y): (
                u32,
                u32,
                u32,
                u32,
                i16,
                u16,
            ) = {
                let WebFontScratch {
                    readback_ctx2d,
                    readback_last_sig,
                    css_cache,
                    ..
                } = &mut *scratch;
                let ctx2d_ref: &CanvasRenderingContext2d = readback_ctx2d.as_ref()?;
                apply_web_css_font(ctx2d_ref, readback_last_sig, css_cache, style_key);
                measure_web_text_box(ctx2d_ref, cluster, size_px)
            };
            ensure_web_surface(&mut scratch, (out_w, out_h), false)?;
            let WebFontScratch {
                readback_ctx2d,
                readback_last_sig,
                css_cache,
                total_readbacks,
                ..
            } = &mut *scratch;
            let ctx2d_ref: &CanvasRenderingContext2d = readback_ctx2d.as_ref()?;
            ctx2d_ref.clear_rect(0.0, 0.0, out_w as f64, out_h as f64);
            apply_web_css_font(ctx2d_ref, readback_last_sig, css_cache, style_key);
            let draw_x: f64 = 1.0 - (bearing_x as f64);
            let draw_y: f64 = baseline_y as f64;
            let _: Result<(), JsValue> = ctx2d_ref.fill_text(cluster, draw_x, draw_y);
            let img: ImageData = ctx2d_ref
                .get_image_data(0.0, 0.0, out_w as f64, out_h as f64)
                .ok()?;
            *total_readbacks = total_readbacks.saturating_add(1);
            let rgba: Clamped<Vec<u8>> = img.data();
            let mut is_color: bool = false;
            for px in rgba.0.as_chunks::<4>().0.iter() {
                if px[3] > 8 && (px[0] != px[1] || px[1] != px[2] || px[0] < 240) {
                    is_color = true;
                    break;
                }
            }
            if is_color {
                return Some(rasterized_glyph_with_metrics(
                    out_w,
                    out_h,
                    advance,
                    rgba.0,
                    (advance_q4, bearing_x, baseline_y),
                ));
            }
            let mut alpha: Vec<u8> = Vec::with_capacity((out_w as usize) * (out_h as usize));
            for px in rgba.0.as_chunks::<4>().0.iter() {
                alpha.push(px[3]);
            }
            Some(rasterized_glyph_with_metrics(
                out_w,
                out_h,
                advance,
                alpha,
                (advance_q4, bearing_x, baseline_y),
            ))
        })
        .ok()
        .flatten()
}

/// Rasterizes a single glyph on Web delegating to the pre-cached CSS + CPU-backed strip rasterizer.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized glyph descriptor.
///
/// # Returns
///
/// - `Option<RasterizedGlyph>` - Anti-aliased coverage bitmap extracted from Canvas alpha channel.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
fn rasterize_web_canvas_glyph(key: GlyphKey) -> Option<RasterizedGlyph> {
    let single: [GlyphKey; 1] = [key];
    let mut batch: Vec<Option<RasterizedGlyph>> = rasterize_web_canvas_batch(&single);
    batch.pop().flatten()
}

/// Measures exact horizontal advance width in physical pixels for a single glyph via Canvas 2D `measureText` with zero `fillText` or `getImageData` readbacks.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized physical glyph descriptor.
///
/// # Returns
///
/// - `Option<f32>` - Exact browser Canvas 2D physical advance width matching rasterization.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn measure_web_glyph_advance_px(key: GlyphKey) -> Option<f32> {
    WEB_FONT_SCRATCH
        .try_with(|cell: &RefCell<WebFontScratch>| {
            let mut scratch: RefMut<'_, WebFontScratch> = cell.try_borrow_mut().ok()?;
            ensure_web_surface(
                &mut scratch,
                (WEB_FONT_SCRATCH_INIT_DIM, WEB_FONT_SCRATCH_INIT_DIM),
                true,
            )?;
            let WebFontScratch {
                gpu_ctx2d,
                gpu_last_sig,
                css_cache,
                ..
            } = &mut *scratch;
            let ctx2d_ref: &CanvasRenderingContext2d = gpu_ctx2d.as_ref()?;
            let (_, _, _, advance_q4, _, _): (u32, u32, u32, u32, i16, u16) =
                measure_web_glyph_cell(ctx2d_ref, gpu_last_sig, css_cache, key);
            Some((advance_q4 as f32) * GLYPH_ADVANCE_Q4_INV)
        })
        .ok()
        .flatten()
}

/// Measures exact horizontal advance width in physical pixels for a multi-codepoint grapheme cluster via Canvas 2D `measureText` with zero pixel readbacks.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<f32>` - Exact browser Canvas 2D physical advance width matching cluster rasterization.
#[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
#[must_use]
fn measure_web_cluster_advance_px(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<f32> {
    let size_px: f32 = physical_size.clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let style_key: GlyphKey = GlyphKey::from_text_style('A', size_px, style);
    WEB_FONT_SCRATCH
        .try_with(|cell: &RefCell<WebFontScratch>| {
            let mut scratch: RefMut<'_, WebFontScratch> = cell.try_borrow_mut().ok()?;
            ensure_web_surface(
                &mut scratch,
                (WEB_FONT_SCRATCH_INIT_DIM, WEB_FONT_SCRATCH_INIT_DIM),
                true,
            )?;
            let WebFontScratch {
                gpu_ctx2d,
                gpu_last_sig,
                css_cache,
                ..
            } = &mut *scratch;
            let ctx2d_ref: &CanvasRenderingContext2d = gpu_ctx2d.as_ref()?;
            apply_web_css_font(ctx2d_ref, gpu_last_sig, css_cache, style_key);
            let (_, _, _, advance_q4, _, _): (u32, u32, u32, u32, i16, u16) =
                measure_web_text_box(ctx2d_ref, cluster, size_px);
            Some((advance_q4 as f32) * GLYPH_ADVANCE_Q4_INV)
        })
        .ok()
        .flatten()
}

/// Clamps a candidate DPI scale factor into the finite supported range `[0.5, 4.0]`.
///
/// # Arguments
///
/// - `f32` - Candidate DPI scale factor.
///
/// # Returns
///
/// - `f32` - Finite clamped scale factor (`1.0` for non-finite or non-positive input).
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn sanitize_text_metrics_scale(scale: f32) -> f32 {
    if scale.is_finite() && scale > 0.0 {
        scale.clamp(TEXT_METRICS_MIN_SCALE, TEXT_METRICS_MAX_SCALE)
    } else {
        1.0
    }
}

/// Enables or disables process-wide native OS glyph advance metrics across layout, wrapping, and rendering.
///
/// # Arguments
///
/// - `bool` - `true` when real OS native fonts are active; `false` for deterministic headless layout.
pub(crate) fn set_native_text_metrics_enabled(enabled: bool) {
    NATIVE_TEXT_METRICS_ENABLED.store(enabled, Ordering::Release);
}

/// Updates the process-wide active DPI scale factor used when querying native OS glyph advances during layout.
///
/// # Arguments
///
/// - `f32` - Active display DPI scale factor (clamped to `[0.5, 4.0]`).
pub(crate) fn set_native_text_metrics_scale(scale: f32) {
    let clamped: f32 = sanitize_text_metrics_scale(scale);
    NATIVE_TEXT_METRICS_SCALE_BITS.store(clamped.to_bits(), Ordering::Release);
}

/// Returns `true` when native OS glyph advance metrics are active on the current thread.
///
/// # Returns
///
/// - `bool` - `true` when layout, wrapping, and rendering use native OS glyph advances.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn native_text_metrics_enabled() -> bool {
    let local_mode: u8 = THREAD_TEXT_METRICS_MODE
        .try_with(Cell::get)
        .unwrap_or(TEXT_METRICS_MODE_INHERIT);
    match local_mode {
        TEXT_METRICS_MODE_DETERMINISTIC => false,
        TEXT_METRICS_MODE_NATIVE => true,
        _ => {
            #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
            {
                true
            }
            #[cfg(not(all(target_arch = "wasm32", feature = "guest-wasm")))]
            {
                NATIVE_TEXT_METRICS_ENABLED.load(Ordering::Acquire)
            }
        }
    }
}

/// Returns the active DPI scale factor used for native OS text metric queries on the current thread.
///
/// # Returns
///
/// - `f32` - Active display scale factor in `[0.5, 4.0]`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
pub(crate) fn native_text_metrics_scale() -> f32 {
    let local_bits: u32 = THREAD_TEXT_METRICS_SCALE_BITS
        .try_with(Cell::get)
        .unwrap_or(0);
    if local_bits != 0 {
        sanitize_text_metrics_scale(f32::from_bits(local_bits))
    } else {
        sanitize_text_metrics_scale(f32::from_bits(
            NATIVE_TEXT_METRICS_SCALE_BITS.load(Ordering::Acquire),
        ))
    }
}

/// Executes `body` with an unwind-safe thread-local native text metrics override without mutating process-wide state.
///
/// # Arguments
///
/// - `bool` - Whether native OS glyph advance metrics are enabled inside `body`.
/// - `f32` - Active DPI scale factor inside `body`.
/// - `BodyFn` - Closure executed under the thread-local text metrics override.
///
/// # Returns
///
/// - `Ret` - Return value produced by `body`.
pub(crate) fn with_native_text_metrics<Ret, BodyFn>(enabled: bool, scale: f32, body: BodyFn) -> Ret
where
    BodyFn: FnOnce() -> Ret,
{
    let prev_mode: u8 = THREAD_TEXT_METRICS_MODE
        .try_with(Cell::get)
        .unwrap_or(TEXT_METRICS_MODE_INHERIT);
    let prev_scale_bits: u32 = THREAD_TEXT_METRICS_SCALE_BITS
        .try_with(Cell::get)
        .unwrap_or(0);
    let next_mode: u8 = if enabled {
        TEXT_METRICS_MODE_NATIVE
    } else {
        TEXT_METRICS_MODE_DETERMINISTIC
    };
    let next_scale_bits: u32 = sanitize_text_metrics_scale(scale).to_bits();
    let _: Result<(), _> = THREAD_TEXT_METRICS_MODE.try_with(|cell: &Cell<u8>| {
        cell.set(next_mode);
    });
    let _: Result<(), _> = THREAD_TEXT_METRICS_SCALE_BITS.try_with(|cell: &Cell<u32>| {
        cell.set(next_scale_bits);
    });
    let _guard: NativeTextMetricsGuard = NativeTextMetricsGuard {
        prev_mode,
        prev_scale_bits,
    };
    body()
}

/// Packs `(size_tenths, bold, monospace, italic)` into the canonical `NativeAdvanceFaceSlot` style signature.
///
/// # Arguments
///
/// - `u16` - Physical glyph size in tenths of a pixel.
/// - `bool` - Whether bold weight is active.
/// - `FontFamily` - Active font family (`Sans`, `Serif`, or `Monospace`).
/// - `bool` - Whether italic slant is active.
///
/// # Returns
///
/// - `u32` - Non-zero packed style signature.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn pack_native_metric_style_sig(
    size_tenths: u16,
    bold: bool,
    family: FontFamily,
    italic: bool,
) -> u32 {
    GlyphAtlas::pack_style_sig(size_tenths, bold, family, italic)
}

/// Queries the exact physical horizontal advance width of one glyph from the active OS native font engine.
///
/// # Arguments
///
/// - `GlyphKey` - Quantized physical glyph descriptor.
///
/// # Returns
///
/// - `Option<f32>` - Exact horizontal advance in physical pixels matching `RasterizedGlyph::advance_px()`.
#[must_use]
fn measure_native_glyph_advance_px(key: GlyphKey) -> Option<f32> {
    if is_zero_width_or_combining(key.get_codepoint()) && !is_emoji_modifier(key.get_codepoint()) {
        return Some(0.0);
    }
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let scale: f32 = native_text_metrics_scale();
        let logical_size: f32 = (key.physical_size_px() / scale).max(1.0);
        let mut probe_style: TextStyle = TextStyle::default();
        let _: &mut TextStyle = probe_style
            .set_font_size(logical_size)
            .set_letter_spacing(0.0)
            .set_weight(if key.get_bold() {
                FontWeight::Bold
            } else {
                FontWeight::Normal
            })
            .set_family(key.get_family())
            .set_italic(key.get_italic());
        let mut utf8_buf: [u8; 4] = [0u8; 4];
        let ch_str: &str = key.get_codepoint().encode_utf8(&mut utf8_buf);
        let measured: Size = GuestSdkHost::host_measure_text(ch_str, &probe_style, 0.0);
        let logical_w: f32 = measured.get_width();
        if logical_w.is_finite() && logical_w > 0.0 {
            Some(logical_w * scale)
        } else {
            None
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        measure_web_glyph_advance_px(key)
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
    {
        measure_coretext_glyph_advance_px(key)
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "watchos")))]
    {
        rasterize_native_glyph(key).map(|glyph: RasterizedGlyph| glyph.advance_px())
    }
}

/// Queries the exact physical horizontal advance width of a multi-codepoint grapheme cluster from the active OS native font engine.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `f32` - Effective physical font size in pixels.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<f32>` - Exact horizontal advance in physical pixels matching native cluster rasterization.
#[must_use]
fn measure_native_cluster_advance_px(
    cluster: &str,
    physical_size: f32,
    style: TextStyle,
) -> Option<f32> {
    #[cfg(all(target_arch = "wasm32", feature = "guest-wasm"))]
    {
        let scale: f32 = native_text_metrics_scale();
        let mut probe_style: TextStyle = style;
        let _: &mut TextStyle = probe_style
            .set_font_size((physical_size / scale).max(1.0))
            .set_letter_spacing(0.0);
        let measured: Size = GuestSdkHost::host_measure_text(cluster, &probe_style, 0.0);
        let logical_w: f32 = measured.get_width();
        if logical_w.is_finite() && logical_w > 0.0 {
            Some(logical_w * scale)
        } else {
            None
        }
    }
    #[cfg(all(target_arch = "wasm32", not(feature = "guest-wasm")))]
    {
        measure_web_cluster_advance_px(cluster, physical_size, style)
    }
    #[cfg(any(target_os = "macos", target_os = "ios", target_os = "watchos"))]
    {
        measure_coretext_cluster_advance_px(cluster, physical_size, style)
    }
    #[cfg(not(target_arch = "wasm32"))]
    #[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "watchos")))]
    {
        rasterize_native_cluster(cluster, physical_size, style)
            .map(|glyph: RasterizedGlyph| glyph.advance_px())
    }
}

/// Computes the deterministic fallback logical advance width (without `letter_spacing`) for one scalar under `style`.
///
/// # Arguments
///
/// - `char` - Unicode scalar value.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Deterministic logical advance width excluding `letter_spacing`.
#[cfg_attr(not(target_arch = "wasm32"), inline)]
#[must_use]
fn deterministic_char_advance_no_spacing(ch: char, style: TextStyle) -> f32 {
    let mut no_sp: TextStyle = style;
    no_sp.set_letter_spacing(0.0);
    measure_char_advance(ch, no_sp)
}

/// Populates `slot.ascii_adv` with exact logical advances (excluding `letter_spacing`) for all ASCII bytes `0..128`.
///
/// # Arguments
///
/// - `&mut NativeAdvanceFaceSlot` - Target cache slot.
/// - `TextStyle` - Typography style describing family, weight, slant, and logical font size.
/// - `f32` - Active DPI scale factor.
/// - `u16` - Quantized physical font size in tenths of a pixel.
fn populate_native_ascii_slot(
    slot: &mut NativeAdvanceFaceSlot,
    style: TextStyle,
    scale: f32,
    size_tenths: u16,
) {
    let bold: bool = style.get_weight().is_bold();
    let family: FontFamily = style.get_family();
    let italic: bool = style.get_italic();
    let inv_scale: f32 = 1.0 / scale;
    for byte in 0u8..128u8 {
        let ch: char = byte as char;
        let det_adv: f32 = deterministic_char_advance_no_spacing(ch, style);
        if (ASCII_FIRST_PRINTABLE..=ASCII_LAST_PRINTABLE).contains(&(byte as u32)) {
            let key: GlyphKey = GlyphKey {
                codepoint: ch,
                size_tenths,
                bold,
                family,
                italic,
            };
            let logical_adv: f32 = measure_native_glyph_advance_px(key)
                .map_or(det_adv, |phys_adv: f32| phys_adv * inv_scale);
            slot.ascii_adv[byte as usize] = logical_adv;
        } else {
            slot.ascii_adv[byte as usize] = det_adv;
        }
    }
    slot.ascii_ready = true;
}

/// Copies the cached 128-entry logical ASCII advance table (including `letter_spacing`) for `style` when native text metrics are active.
///
/// # Arguments
///
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `Option<[f32; 128]>` - Stack-copied logical advance table for ASCII bytes `0..128`, or `None` when deterministic mode is active.
#[must_use]
pub(crate) fn copy_effective_ascii_advances(style: TextStyle) -> Option<[f32; 128]> {
    if !native_text_metrics_enabled() {
        return None;
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 {
        return Some([0.0; 128]);
    }
    let scale: f32 = native_text_metrics_scale();
    let phys_size: f32 = (raw_fs * scale).clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let size_tenths: u16 = (phys_size * 10.0 + 0.5) as u16;
    let style_sig: u32 = pack_native_metric_style_sig(
        size_tenths,
        style.get_weight().is_bold(),
        style.get_family(),
        style.get_italic(),
    );
    let scale_bits: u32 = scale.to_bits();
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    NATIVE_ADVANCE_CACHE
        .try_with(|cell: &RefCell<NativeAdvanceCache>| {
            let mut cache: RefMut<'_, NativeAdvanceCache> = cell.try_borrow_mut().ok()?;
            let slot_idx: usize = cache.get_or_alloc_slot(style_sig, scale_bits);
            let slot: &mut NativeAdvanceFaceSlot = &mut cache.slots[slot_idx];
            if !slot.ascii_ready {
                populate_native_ascii_slot(slot, style, scale, size_tenths);
            }
            let mut out: [f32; 128] = slot.ascii_adv;
            if letter_spacing != 0.0 {
                for adv in out.iter_mut() {
                    *adv += letter_spacing;
                }
            }
            Some(out)
        })
        .ok()
        .flatten()
}

/// Invokes `visit` with the effective logical ASCII advance table for `style`, borrowing the cached `[f32; 128]` table zero-copy whenever `text_is_ascii` holds and `letter_spacing` is zero.
///
/// # Arguments
///
/// - `TextStyle` - Active typography style.
/// - `bool` - `true` when the text being measured contains only ASCII bytes (`< 0x80`), guaranteeing no nested native non-ASCII cache borrows occur inside `visit`.
/// - `F` - Closure receiving `Option<&[f32; 128]>` (`None` in deterministic mode).
///
/// # Returns
///
/// - `R` - Value returned by `visit`.
pub(crate) fn with_effective_ascii_advances<R, F>(
    style: TextStyle,
    text_is_ascii: bool,
    visit: F,
) -> R
where
    F: FnOnce(Option<&[f32; 128]>) -> R,
{
    if !native_text_metrics_enabled() {
        return visit(None);
    }
    let raw_fs: f32 = style.get_font_size();
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    if text_is_ascii && letter_spacing == 0.0 && raw_fs.is_finite() && raw_fs > 0.0 {
        let scale: f32 = native_text_metrics_scale();
        let phys_size: f32 =
            (raw_fs * scale).clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
        let size_tenths: u16 = (phys_size * 10.0 + 0.5) as u16;
        let style_sig: u32 = pack_native_metric_style_sig(
            size_tenths,
            style.get_weight().is_bold(),
            style.get_family(),
            style.get_italic(),
        );
        let scale_bits: u32 = scale.to_bits();
        return NATIVE_ADVANCE_CACHE.with(|cell: &RefCell<NativeAdvanceCache>| {
            let mut cache: RefMut<'_, NativeAdvanceCache> = cell.borrow_mut();
            let slot_idx: usize = cache.get_or_alloc_slot(style_sig, scale_bits);
            let slot: &mut NativeAdvanceFaceSlot = &mut cache.slots[slot_idx];
            if !slot.ascii_ready {
                populate_native_ascii_slot(slot, style, scale, size_tenths);
            }
            visit(Some(&slot.ascii_adv))
        });
    }
    let native_table: Option<[f32; 128]> = copy_effective_ascii_advances(style);
    visit(native_table.as_ref())
}

/// Computes the exact logical horizontal advance width of `ch` under `style` using the active single-source-of-truth metric provider (native OS font when enabled, deterministic fallback otherwise).
///
/// # Arguments
///
/// - `char` - Unicode scalar value to measure.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Exact logical horizontal advance width matching layout, wrapping, and rendering.
#[must_use]
pub(crate) fn measure_effective_char_advance(ch: char, style: TextStyle) -> f32 {
    if !native_text_metrics_enabled() {
        return measure_char_advance(ch, style);
    }
    if is_zero_width_or_combining(ch) && !is_emoji_modifier(ch) {
        return 0.0;
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 {
        return 0.0;
    }
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    let scale: f32 = native_text_metrics_scale();
    let phys_size: f32 = (raw_fs * scale).clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let size_tenths: u16 = (phys_size * 10.0 + 0.5) as u16;
    let bold: bool = style.get_weight().is_bold();
    let family: FontFamily = style.get_family();
    let italic: bool = style.get_italic();
    let style_sig: u32 = pack_native_metric_style_sig(size_tenths, bold, family, italic);
    let scale_bits: u32 = scale.to_bits();
    let cp: u32 = ch as u32;
    let cached_no_sp: Option<f32> = NATIVE_ADVANCE_CACHE
        .try_with(|cell: &RefCell<NativeAdvanceCache>| {
            let mut cache: RefMut<'_, NativeAdvanceCache> = cell.try_borrow_mut().ok()?;
            let slot_idx: usize = cache.get_or_alloc_slot(style_sig, scale_bits);
            let slot: &mut NativeAdvanceFaceSlot = &mut cache.slots[slot_idx];
            if cp < 128 {
                if !slot.ascii_ready {
                    populate_native_ascii_slot(slot, style, scale, size_tenths);
                }
                return Some(slot.ascii_adv[cp as usize]);
            }
            let bucket: usize =
                ((cp.wrapping_mul(2_654_435_761)) >> 21) as usize & NATIVE_NON_ASCII_CACHE_MASK;
            let (cached_cp, cached_adv): (u32, f32) = slot.non_ascii[bucket];
            if cached_cp == cp {
                return Some(cached_adv);
            }
            let key: GlyphKey = GlyphKey {
                codepoint: ch,
                size_tenths,
                bold,
                family,
                italic,
            };
            let inv_scale: f32 = 1.0 / scale;
            let logical_adv: f32 = measure_native_glyph_advance_px(key).map_or_else(
                || deterministic_char_advance_no_spacing(ch, style),
                |phys_adv: f32| phys_adv * inv_scale,
            );
            slot.non_ascii[bucket] = (cp, logical_adv);
            Some(logical_adv)
        })
        .ok()
        .flatten();
    match cached_no_sp {
        Some(base_adv) => base_adv + letter_spacing,
        None => measure_char_advance(ch, style),
    }
}

/// Computes the exact logical horizontal advance width of one extended grapheme cluster under `style` using the active single-source-of-truth metric provider.
///
/// # Arguments
///
/// - `&str` - Extended grapheme cluster UTF-8 slice.
/// - `TextStyle` - Active typography style.
///
/// # Returns
///
/// - `f32` - Exact logical horizontal advance width matching layout, wrapping, and rendering.
#[must_use]
pub(crate) fn measure_effective_grapheme_advance(cluster: &str, style: TextStyle) -> f32 {
    if cluster.is_empty() {
        return 0.0;
    }
    if !native_text_metrics_enabled() {
        return measure_grapheme_advance(cluster, style);
    }
    if cluster.len() == 1 {
        return measure_effective_char_advance(cluster.as_bytes()[0] as char, style);
    }
    let Some(first_ch) = cluster.chars().next() else {
        return 0.0;
    };
    if cluster.len() == first_ch.len_utf8() {
        return measure_effective_char_advance(first_ch, style);
    }
    let raw_fs: f32 = style.get_font_size();
    if !raw_fs.is_finite() || raw_fs <= 0.0 {
        return 0.0;
    }
    let raw_ls: f32 = style.get_letter_spacing();
    let letter_spacing: f32 = if raw_ls.is_finite() { raw_ls } else { 0.0 };
    let scale: f32 = native_text_metrics_scale();
    let phys_size: f32 = (raw_fs * scale).clamp(GLYPH_MIN_PHYSICAL_PX, GLYPH_DIRECT_RASTER_MAX_PX);
    let size_tenths: u16 = (phys_size * 10.0 + 0.5) as u16;
    let style_sig: u32 = pack_native_metric_style_sig(
        size_tenths,
        style.get_weight().is_bold(),
        style.get_family(),
        style.get_italic(),
    );
    let face_key: u64 = ((style_sig as u64) << 32) | (scale.to_bits() as u64);
    let cluster_hash: u64 =
        GlyphAtlas::hash_cluster_str(cluster) ^ face_key.wrapping_mul(0x9E37_79B1_85EB_CA87);
    let bucket: usize =
        ((cluster_hash ^ (cluster_hash >> 32)) as usize) & NATIVE_CLUSTER_CACHE_MASK;
    let cached_no_sp: Option<f32> = NATIVE_ADVANCE_CACHE
        .try_with(|cell: &RefCell<NativeAdvanceCache>| {
            let mut cache: RefMut<'_, NativeAdvanceCache> = cell.try_borrow_mut().ok()?;
            if let Some(Some(entry)) = cache.clusters.get(bucket)
                && entry.face_key == face_key
                && entry.cluster == cluster
            {
                return Some(entry.logical_adv);
            }
            let inv_scale: f32 = 1.0 / scale;
            let logical_adv: f32 = measure_native_cluster_advance_px(cluster, phys_size, style)
                .map_or_else(
                    || {
                        let mut no_sp: TextStyle = style;
                        no_sp.set_letter_spacing(0.0);
                        measure_grapheme_advance(cluster, no_sp)
                    },
                    |phys_adv: f32| phys_adv * inv_scale,
                );
            if cache.clusters.len() < NATIVE_CLUSTER_CACHE_CAP {
                cache
                    .clusters
                    .resize_with(NATIVE_CLUSTER_CACHE_CAP, || None);
            }
            cache.clusters[bucket] = Some(NativeClusterAdvanceEntry {
                face_key,
                cluster: cluster.to_string(),
                logical_adv,
            });
            Some(logical_adv)
        })
        .ok()
        .flatten();
    match cached_no_sp {
        Some(base_adv) => base_adv + letter_spacing,
        None => measure_grapheme_advance(cluster, style),
    }
}

/// Computes the exact physical-pixel horizontal advance of `ch` under `(style, scale)` for renderer cursor stepping (e.g. spaces and tabs), matching layout metrics 1:1.
///
/// # Arguments
///
/// - `char` - Unicode scalar value (typically `' '` or `'\t'`).
/// - `TextStyle` - Active typography style.
/// - `f32` - Active display DPI scale factor.
///
/// # Returns
///
/// - `f32` - Exact horizontal advance in physical pixels including `letter_spacing * scale`.
#[must_use]
pub(crate) fn measure_effective_glyph_advance_phys(ch: char, style: TextStyle, scale: f32) -> f32 {
    let safe_scale: f32 = sanitize_text_metrics_scale(scale);
    if !native_text_metrics_enabled() {
        return measure_char_advance(ch, style) * safe_scale;
    }
    let adv_logical: f32 = with_native_text_metrics(true, safe_scale, || {
        measure_effective_char_advance(ch, style)
    });
    adv_logical * safe_scale
}
