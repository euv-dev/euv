use super::*;

/// Default bounded decoding budgets and browser-compatible frame-delay policy for `GifDecodeConfig`.
impl Default for GifDecodeConfig {
    /// Returns default GIF decoding budgets (`64 MiB` canvas, `16 MiB` / `16` frame cache, `20ms` min / `100ms` zero-delay fallback).
    ///
    /// # Returns
    ///
    /// - `Self` - Default GIF decode configuration.
    fn default() -> Self {
        Self::new(
            GIF_DEFAULT_MAX_CANVAS_BYTES,
            GIF_DEFAULT_MAX_CACHE_BYTES,
            GIF_DEFAULT_MAX_PREDECODE_FRAMES,
            GIF_DEFAULT_MIN_DELAY_MS,
            GIF_DEFAULT_ZERO_DELAY_FALLBACK_MS,
            false,
        )
    }
}

/// Conversion helpers for `GifDisposalMethod`.
impl GifDisposalMethod {
    /// Decodes a 3-bit GIF89a Graphic Control Extension disposal value (`0..=7`).
    ///
    /// # Arguments
    ///
    /// - `u8` - 3-bit disposal field extracted from GCE packed byte.
    ///
    /// # Returns
    ///
    /// - `Self` - Normalized disposal method.
    #[must_use]
    pub const fn from_gce_bits(bits: u8) -> Self {
        match bits & 0x07 {
            1 => Self::Keep,
            2 => Self::RestoreToBackground,
            3 => Self::RestoreToPrevious,
            _ => Self::Unspecified,
        }
    }

    /// Encodes this disposal method into its 3-bit GIF89a GCE field representation.
    ///
    /// # Arguments
    ///
    /// - `Self` - Disposal method variant.
    ///
    /// # Returns
    ///
    /// - `u8` - 3-bit value (`0..=3`).
    #[must_use]
    pub const fn to_gce_bits(self) -> u8 {
        match self {
            Self::Unspecified => 0,
            Self::Keep => 1,
            Self::RestoreToBackground => 2,
            Self::RestoreToPrevious => 3,
        }
    }
}

/// Rectangle union and emptiness helpers for `GifDirtyRect`.
impl GifDirtyRect {
    /// Returns `true` when either width or height is zero.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Dirty rectangle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the rectangle covers zero pixels.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        let Self { width, height, .. } = *self;
        width == 0 || height == 0
    }

    /// Computes the tight axis-aligned bounding union of `self` and `other`.
    ///
    /// # Arguments
    ///
    /// - `Self` - First dirty rectangle.
    /// - `Self` - Second dirty rectangle.
    ///
    /// # Returns
    ///
    /// - `Self` - Enclosing dirty rectangle union.
    #[must_use]
    pub fn union(self, other: Self) -> Self {
        if self.is_empty() {
            return other;
        }
        if other.is_empty() {
            return self;
        }
        let x0: u32 = self.get_x().min(other.get_x());
        let y0: u32 = self.get_y().min(other.get_y());
        let x1: u32 = (self.get_x().saturating_add(self.get_width()))
            .max(other.get_x().saturating_add(other.get_width()));
        let y1: u32 = (self.get_y().saturating_add(self.get_height()))
            .max(other.get_y().saturating_add(other.get_height()));
        Self::new(x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
    }

    /// Clips `(left, top, width, height)` to the logical canvas `(canvas_w, canvas_h)`.
    ///
    /// # Arguments
    ///
    /// - `u16` - Sub-frame left offset.
    /// - `u16` - Sub-frame top offset.
    /// - `u16` - Sub-frame width.
    /// - `u16` - Sub-frame height.
    /// - `u32` - Logical canvas width.
    /// - `u32` - Logical canvas height.
    ///
    /// # Returns
    ///
    /// - `Self` - Clipped dirty rectangle inside `[0..canvas_w, 0..canvas_h)`.
    #[must_use]
    pub fn clipped_subframe(
        left: u16,
        top: u16,
        width: u16,
        height: u16,
        canvas_w: u32,
        canvas_h: u32,
    ) -> Self {
        let x0: u32 = (left as u32).min(canvas_w);
        let y0: u32 = (top as u32).min(canvas_h);
        let x1: u32 = (left as u32).saturating_add(width as u32).min(canvas_w);
        let y1: u32 = (top as u32).saturating_add(height as u32).min(canvas_h);
        Self::new(x0, y0, x1.saturating_sub(x0), y1.saturating_sub(y0))
    }
}

/// Optional field accessors for `GifFrameDescriptor`.
impl GifFrameDescriptor {
    /// Returns the optional transparent color table index for this frame.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame descriptor reference.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Transparent palette index if enabled by GCE.
    #[must_use]
    pub const fn transparent_color_index(&self) -> Option<u8> {
        let Self {
            transparent_index, ..
        } = *self;
        transparent_index
    }

    /// Returns the optional byte range of the frame's Local Color Table inside the raw GIF stream.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame descriptor reference.
    ///
    /// # Returns
    ///
    /// - `Option<(usize, usize)>` - Byte slice `(start, end)` of RGB triplets.
    #[must_use]
    pub const fn local_color_table_range(&self) -> Option<(usize, usize)> {
        let Self { lct_range, .. } = *self;
        lct_range
    }
}

/// GIF87a/GIF89a container parsing and true LZW pixel decompression for `GifDecoder`.
impl GifDecoder {
    /// Parses a GIF87a/GIF89a byte stream into lightweight frame descriptors using default `GifDecodeConfig`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.gif` file bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed GIF decoder or structural/budget error.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        Self::parse_with_config(bytes, GifDecodeConfig::default())
    }

    /// Parses a GIF87a/GIF89a byte stream validating header, palettes, GCEs, Netscape loop count, and sub-block bounds.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.gif` file bytes.
    /// - `GifDecodeConfig` - Memory budget and frame-delay compatibility policy.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed GIF decoder or error.
    pub fn parse_with_config(bytes: &[u8], config: GifDecodeConfig) -> Result<Self, String> {
        let is_87a: bool = bytes.starts_with(MAGIC_GIF87A);
        let is_89a: bool = bytes.starts_with(MAGIC_GIF89A);
        if bytes.len() < 13 || (!is_87a && !is_89a) {
            return Err(GIF_ERR_HEADER.to_string());
        }
        let version: String = if is_89a {
            GIF_VER_89A.to_string()
        } else {
            GIF_VER_87A.to_string()
        };
        let logical_width: u16 = u16::from_le_bytes([bytes[6], bytes[7]]);
        let logical_height: u16 = u16::from_le_bytes([bytes[8], bytes[9]]);
        if logical_width == 0 || logical_height == 0 {
            return Err(GIF_ERR_ZERO_DIM.to_string());
        }
        let canvas_bytes: usize = (logical_width as usize)
            .saturating_mul(logical_height as usize)
            .saturating_mul(4);
        if canvas_bytes > config.get_max_canvas_bytes() {
            return Err(GIF_ERR_BUDGET.to_string());
        }
        let packed: u8 = bytes[10];
        let background_color_index: u8 = bytes[11];
        let has_gct: bool = (packed & 0x80) != 0;
        let gct_entries: usize = if has_gct {
            1_usize << ((packed & 0x07) + 1)
        } else {
            0
        };
        let mut cursor: usize = 13;
        let mut global_color_table: Vec<[u8; 3]> = Vec::with_capacity(gct_entries);
        if has_gct {
            let gct_bytes: usize = gct_entries * 3;
            if cursor.saturating_add(gct_bytes) > bytes.len() {
                return Err(GIF_ERR_TRUNC_GCT.to_string());
            }
            for item_index in 0..gct_entries {
                let off: usize = cursor + item_index * 3;
                global_color_table.push([bytes[off], bytes[off + 1], bytes[off + 2]]);
            }
            cursor += gct_bytes;
        }
        let mut frames: Vec<GifFrameDescriptor> = Vec::new();
        let mut has_netscape_loop: bool = false;
        let mut loop_count: u32 = 0;
        let mut next_disposal: GifDisposalMethod = GifDisposalMethod::Unspecified;
        let mut next_transparent: Option<u8> = None;
        let mut next_delay_ms: u32 = Self::normalize_delay_ms(0, &config);
        let mut timeline_ms: u32 = 0;
        while cursor < bytes.len() {
            let intro: u8 = bytes[cursor];
            cursor += 1;
            if intro == GIF_TRAILER {
                break;
            }
            if intro == GIF_EXT_INTRO {
                if cursor >= bytes.len() {
                    return Err(GIF_ERR_TRUNC_SUB.to_string());
                }
                let label: u8 = bytes[cursor];
                cursor += 1;
                if label == GIF_EXT_GCE {
                    if cursor >= bytes.len() {
                        return Err(GIF_ERR_TRUNC_SUB.to_string());
                    }
                    let block_size: usize = bytes[cursor] as usize;
                    cursor += 1;
                    if block_size == 4 && cursor + 4 <= bytes.len() {
                        let gce_packed: u8 = bytes[cursor];
                        let delay_cs: u16 =
                            u16::from_le_bytes([bytes[cursor + 1], bytes[cursor + 2]]);
                        let trans_idx: u8 = bytes[cursor + 3];
                        next_disposal = GifDisposalMethod::from_gce_bits(gce_packed >> 2);
                        next_transparent = if (gce_packed & 0x01) != 0 {
                            Some(trans_idx)
                        } else {
                            None
                        };
                        next_delay_ms = Self::normalize_delay_ms(delay_cs, &config);
                        cursor += 4;
                    } else if cursor.saturating_add(block_size) <= bytes.len() {
                        cursor += block_size;
                    } else {
                        return Err(GIF_ERR_TRUNC_SUB.to_string());
                    }
                    cursor = Self::skip_subblocks(bytes, cursor)?;
                } else if label == GIF_EXT_APP {
                    if cursor >= bytes.len() {
                        return Err(GIF_ERR_TRUNC_SUB.to_string());
                    }
                    let app_len: usize = bytes[cursor] as usize;
                    cursor += 1;
                    if cursor.saturating_add(app_len) > bytes.len() {
                        return Err(GIF_ERR_TRUNC_SUB.to_string());
                    }
                    let app_id: &[u8] = &bytes[cursor..(cursor + app_len)];
                    cursor += app_len;
                    let is_netscape: bool = app_id == GIF_NETSCAPE_20 || app_id == GIF_ANIMEXTS_10;
                    let mut parsed_first_sub: bool = false;
                    loop {
                        if cursor >= bytes.len() {
                            return Err(GIF_ERR_TRUNC_SUB.to_string());
                        }
                        let sub_len: usize = bytes[cursor] as usize;
                        cursor += 1;
                        if sub_len == 0 {
                            break;
                        }
                        if cursor.saturating_add(sub_len) > bytes.len() {
                            return Err(GIF_ERR_TRUNC_SUB.to_string());
                        }
                        if is_netscape && !parsed_first_sub && sub_len >= 3 && bytes[cursor] == 0x01
                        {
                            loop_count =
                                u16::from_le_bytes([bytes[cursor + 1], bytes[cursor + 2]]) as u32;
                            has_netscape_loop = true;
                        }
                        parsed_first_sub = true;
                        cursor += sub_len;
                    }
                } else {
                    cursor = Self::skip_subblocks(bytes, cursor)?;
                }
            } else if intro == GIF_IMG_INTRO {
                if cursor + 9 > bytes.len() {
                    return Err(GIF_ERR_TRUNC_IMG.to_string());
                }
                let left: u16 = u16::from_le_bytes([bytes[cursor], bytes[cursor + 1]]);
                let top: u16 = u16::from_le_bytes([bytes[cursor + 2], bytes[cursor + 3]]);
                let width: u16 = u16::from_le_bytes([bytes[cursor + 4], bytes[cursor + 5]]);
                let height: u16 = u16::from_le_bytes([bytes[cursor + 6], bytes[cursor + 7]]);
                let img_packed: u8 = bytes[cursor + 8];
                cursor += 9;
                let has_lct: bool = (img_packed & 0x80) != 0;
                let interlaced: bool = (img_packed & 0x40) != 0;
                let lct_range: Option<(usize, usize)> = if has_lct {
                    let lct_entries: usize = 1_usize << ((img_packed & 0x07) + 1);
                    let lct_bytes: usize = lct_entries * 3;
                    if cursor.saturating_add(lct_bytes) > bytes.len() {
                        return Err(GIF_ERR_TRUNC_LCT.to_string());
                    }
                    let start: usize = cursor;
                    cursor += lct_bytes;
                    Some((start, cursor))
                } else {
                    None
                };
                if lct_range.is_none() && global_color_table.is_empty() {
                    return Err(GIF_ERR_NO_PALETTE.to_string());
                }
                if cursor >= bytes.len() {
                    return Err(GIF_ERR_LZW_MIN.to_string());
                }
                let lzw_min_code_size: u8 = bytes[cursor];
                cursor += 1;
                if !(2..=8).contains(&lzw_min_code_size) {
                    return Err(GIF_ERR_LZW_MIN.to_string());
                }
                let lzw_data_start: usize = cursor;
                cursor = Self::skip_subblocks(bytes, cursor)?;
                let lzw_data_end: usize = cursor;
                let frame_index: usize = frames.len();
                frames.push(GifFrameDescriptor {
                    index: frame_index,
                    left,
                    top,
                    width,
                    height,
                    interlaced,
                    disposal: next_disposal,
                    transparent_index: next_transparent,
                    delay_ms: next_delay_ms,
                    timestamp_ms: timeline_ms,
                    lct_range,
                    lzw_min_code_size,
                    lzw_data_start,
                    lzw_data_end,
                });
                timeline_ms = timeline_ms.saturating_add(next_delay_ms);
                next_disposal = GifDisposalMethod::Unspecified;
                next_transparent = None;
                next_delay_ms = Self::normalize_delay_ms(0, &config);
            } else {
                continue;
            }
        }
        if frames.is_empty() {
            return Err(GIF_ERR_NO_FRAMES.to_string());
        }
        Ok(Self {
            bytes: Arc::from(bytes),
            version,
            logical_width,
            logical_height,
            background_color_index,
            global_color_table,
            has_netscape_loop,
            loop_count,
            frames,
            config,
        })
    }

    /// Returns a zero-copy borrowed slice over the backing encoded GIF stream bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GIF decoder reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Backing GIF byte stream.
    #[must_use]
    pub fn get_bytes(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// Normalizes a GIF89a centisecond frame delay according to `GifDecodeConfig`.
    ///
    /// # Arguments
    ///
    /// - `u16` - Raw delay in `1/100 s` centiseconds.
    /// - `&GifDecodeConfig` - Compatibility policy.
    ///
    /// # Returns
    ///
    /// - `u32` - Effective millisecond frame delay.
    #[must_use]
    pub fn normalize_delay_ms(delay_cs: u16, config: &GifDecodeConfig) -> u32 {
        let raw_ms: u32 = (delay_cs as u32).saturating_mul(10);
        if config.get_strict_delays() {
            return raw_ms;
        }
        if delay_cs <= 1 {
            config.get_zero_delay_fallback_ms().max(1)
        } else {
            raw_ms.max(config.get_min_delay_ms())
        }
    }

    /// Advances past a sequence of GIF length-prefixed data sub-blocks terminated by a `0x00` byte.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Full GIF stream bytes.
    /// - `usize` - Starting byte offset at the first sub-block length byte.
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Offset immediately after the `0x00` terminator or truncation error.
    fn skip_subblocks(bytes: &[u8], mut cursor: usize) -> Result<usize, String> {
        loop {
            if cursor >= bytes.len() {
                return Err(GIF_ERR_TRUNC_SUB.to_string());
            }
            let sub_len: usize = bytes[cursor] as usize;
            cursor += 1;
            if sub_len == 0 {
                return Ok(cursor);
            }
            if cursor.saturating_add(sub_len) > bytes.len() {
                return Err(GIF_ERR_TRUNC_SUB.to_string());
            }
            cursor += sub_len;
        }
    }

    /// Decompresses variable-width GIF LZW sub-blocks directly into `out_indices` without copying sub-blocks.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw sub-block byte slice starting at the first sub-block length byte.
    /// - `u8` - Initial LZW minimum code size (`2..=8`).
    /// - `usize` - Expected pixel index count (`frame_width * frame_height`).
    /// - `&mut Vec<u8>` - Reusable destination palette-index vector cleared and populated in place.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on exact decompression, or `Err` on corrupt/truncated LZW data.
    pub fn decode_lzw_subblocks(
        subblocks: &[u8],
        min_code_size: u8,
        expected_pixels: usize,
        out_indices: &mut Vec<u8>,
    ) -> Result<(), String> {
        if !(2..=8).contains(&min_code_size) {
            return Err(GIF_ERR_LZW_MIN.to_string());
        }
        out_indices.clear();
        if expected_pixels == 0 {
            return Ok(());
        }
        if out_indices.capacity() < expected_pixels {
            out_indices.reserve(expected_pixels - out_indices.capacity());
        }
        let clear_code: u16 = 1_u16 << min_code_size;
        let eoi_code: u16 = clear_code + 1;
        let mut code_size: u8 = min_code_size + 1;
        let mut next_code: u16 = eoi_code + 1;
        let mut prefix: [u16; GIF_LZW_MAX_TABLE] = [0; GIF_LZW_MAX_TABLE];
        let mut suffix: [u8; GIF_LZW_MAX_TABLE] = [0; GIF_LZW_MAX_TABLE];
        let mut stack: [u8; GIF_LZW_MAX_TABLE] = [0; GIF_LZW_MAX_TABLE];
        for (item_index, slot) in suffix.iter_mut().enumerate().take(clear_code as usize) {
            *slot = item_index as u8;
        }
        let mut sub_cursor: usize = 0;
        let mut cur_block_end: usize = 0;
        let mut cur_byte_pos: usize = 0;
        let mut bit_buf: u32 = 0;
        let mut bit_count: u8 = 0;
        let mut prev_code: Option<u16> = None;
        let mut first_char: u8 = 0;
        let mut saw_any_byte: bool = false;
        while out_indices.len() < expected_pixels {
            while bit_count < code_size {
                while cur_byte_pos >= cur_block_end {
                    if sub_cursor >= subblocks.len() {
                        if out_indices.len() == expected_pixels {
                            return Ok(());
                        }
                        return Err(GIF_ERR_LZW_EMPTY.to_string());
                    }
                    let block_len: usize = subblocks[sub_cursor] as usize;
                    sub_cursor += 1;
                    if block_len == 0 {
                        if out_indices.len() == expected_pixels {
                            return Ok(());
                        }
                        return Err(GIF_ERR_LZW_EMPTY.to_string());
                    }
                    if sub_cursor.saturating_add(block_len) > subblocks.len() {
                        return Err(GIF_ERR_TRUNC_SUB.to_string());
                    }
                    cur_byte_pos = sub_cursor;
                    cur_block_end = sub_cursor + block_len;
                    sub_cursor = cur_block_end;
                }
                let byte: u8 = subblocks[cur_byte_pos];
                cur_byte_pos += 1;
                saw_any_byte = true;
                bit_buf |= (byte as u32) << bit_count;
                bit_count += 8;
            }
            let mask: u32 = (1_u32 << code_size) - 1;
            let code: u16 = (bit_buf & mask) as u16;
            bit_buf >>= code_size;
            bit_count -= code_size;
            if code == clear_code {
                code_size = min_code_size + 1;
                next_code = eoi_code + 1;
                prev_code = None;
                continue;
            }
            if code == eoi_code {
                break;
            }
            if prev_code.is_none() {
                if code >= clear_code {
                    return Err(GIF_ERR_LZW_CODE.to_string());
                }
                let ch: u8 = code as u8;
                out_indices.push(ch);
                first_char = ch;
                prev_code = Some(code);
                continue;
            }
            let mut sp: usize = 0;
            let mut cur: u16 = code;
            if cur >= next_code {
                if cur != next_code {
                    return Err(GIF_ERR_LZW_CODE.to_string());
                }
                if sp >= GIF_LZW_MAX_TABLE {
                    return Err(GIF_ERR_LZW_CODE.to_string());
                }
                stack[sp] = first_char;
                sp += 1;
                let Some(point_val) = prev_code else {
                    return Err(GIF_ERR_LZW_CODE.to_string());
                };
                cur = point_val;
            }
            while cur >= clear_code {
                if (cur as usize) >= GIF_LZW_MAX_TABLE || sp >= GIF_LZW_MAX_TABLE {
                    return Err(GIF_ERR_LZW_CODE.to_string());
                }
                stack[sp] = suffix[cur as usize];
                sp += 1;
                cur = prefix[cur as usize];
            }
            first_char = suffix[cur as usize];
            if sp < GIF_LZW_MAX_TABLE {
                stack[sp] = first_char;
                sp += 1;
            }
            while sp > 0 && out_indices.len() < expected_pixels {
                sp -= 1;
                out_indices.push(stack[sp]);
            }
            if let Some(palette_val) = prev_code
                && (next_code as usize) < GIF_LZW_MAX_TABLE
            {
                prefix[next_code as usize] = palette_val;
                suffix[next_code as usize] = first_char;
                next_code += 1;
                if next_code == (1_u16 << code_size) && code_size < GIF_LZW_MAX_BITS {
                    code_size += 1;
                }
            }
            prev_code = Some(code);
        }
        if !saw_any_byte || out_indices.len() < expected_pixels {
            return Err(GIF_ERR_LZW_EMPTY.to_string());
        }
        Ok(())
    }

    /// Maps an interlaced decoded row index `src_row` to its visual canvas row inside `0..height`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Decoded row index in stream order.
    /// - `usize` - Frame height in pixels.
    ///
    /// # Returns
    ///
    /// - `usize` - Target visual row index inside `0..height`.
    #[must_use]
    pub fn deinterlace_row(src_row: usize, height: usize) -> usize {
        let mut remaining: usize = src_row;
        for pass in 0..4 {
            let start: usize = GIF_INTERLACE_STARTS[pass];
            let step: usize = GIF_INTERLACE_STEPS[pass];
            if start >= height {
                continue;
            }
            let rows_in_pass: usize = (height - 1 - start) / step + 1;
            if remaining < rows_in_pass {
                return start + remaining * step;
            }
            remaining -= rows_in_pass;
        }
        src_row.min(height.saturating_sub(1))
    }

    /// Resolves RGB color for palette index `color_idx` against the frame's Local Color Table or fallback Global Color Table.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GIF decoder reference.
    /// - `&GifFrameDescriptor` - Active frame descriptor.
    /// - `u8` - Palette index.
    ///
    /// # Returns
    ///
    /// - `[u8; 3]` - Resolved `[r, g, b]` color triplet (`[0, 0, 0]` if out of palette bounds).
    #[must_use]
    pub fn lookup_rgb(&self, desc: &GifFrameDescriptor, color_idx: u8) -> [u8; 3] {
        let idx: usize = color_idx as usize;
        if let Some((start, end)) = desc.local_color_table_range() {
            let off: usize = start.saturating_add(idx.saturating_mul(3));
            let raw: &[u8] = self.get_bytes();
            if off + 3 <= end && off + 3 <= raw.len() {
                return [raw[off], raw[off + 1], raw[off + 2]];
            }
            return [0, 0, 0];
        }
        self.get_global_color_table()
            .get(idx)
            .copied()
            .unwrap_or([0, 0, 0])
    }

    /// Decodes all frames in sequence into a `GifAnimation` using a single reusable composite canvas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - GIF decoder reference.
    /// - `&str` - Asset title.
    ///
    /// # Returns
    ///
    /// - `Result<GifAnimation, String>` - Fully decoded `GifAnimation` with exact source dimensions and composited RGBA8 frames.
    pub fn decode_all_animation(&self, title: &str) -> Result<GifAnimation, String> {
        let mut player: GifStreamPlayer = GifStreamPlayer::from_decoder(self.clone());
        let total: usize = self.get_frames().len();
        let mut media_frames: Vec<MediaFrame> = Vec::with_capacity(total);
        let mut total_ms: u32 = 0;
        for idx in 0..total {
            let decoded: GifDecodedFrame = player.decode_frame(idx)?;
            total_ms = total_ms.saturating_add(decoded.get_delay_ms());
            media_frames.push(MediaFrame {
                image: decoded.get_image().clone(),
                delay_ms: decoded.get_delay_ms(),
                timestamp_secs: decoded.get_timestamp_secs(),
            });
        }
        let width: u32 = self.get_logical_width() as u32;
        let height: u32 = self.get_logical_height() as u32;
        let frame_count: usize = media_frames.len();
        Ok(GifAnimation {
            frames: media_frames,
            loop_count: self.get_loop_count(),
            current_frame: 0,
            elapsed_ms: 0,
            playing: true,
            metadata: MediaMetadata {
                title: title.to_string(),
                width,
                height,
                duration_secs: (total_ms as f32) / 1000.0,
                page_count: 1,
                frame_count,
                sample_rate_hz: 0,
                channels: 0,
                format_label: format!("{} · {}f", self.get_version(), frame_count),
            },
        })
    }
}

/// Reusable-canvas compositing, bounded pre-decode caching, disposal dirty reporting, and visibility pause/resume for `GifStreamPlayer`.
impl GifStreamPlayer {
    /// Creates a streaming GIF player directly from raw `.gif` bytes and `GifDecodeConfig`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.gif` file bytes.
    /// - `GifDecodeConfig` - Memory budget and frame-delay compatibility policy.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Initialized streaming GIF player or parse error.
    pub fn from_bytes_with_config(bytes: &[u8], config: GifDecodeConfig) -> Result<Self, String> {
        let decoder: GifDecoder = GifDecoder::parse_with_config(bytes, config)?;
        Ok(Self::from_decoder(decoder))
    }

    /// Creates a streaming GIF player from an already-parsed `GifDecoder`.
    ///
    /// # Arguments
    ///
    /// - `GifDecoder` - Parsed GIF stream decoder.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized streaming GIF player with reusable canvas.
    #[must_use]
    pub fn from_decoder(decoder: GifDecoder) -> Self {
        let width_val: usize = decoder.get_logical_width() as usize;
        let height_val: usize = decoder.get_logical_height() as usize;
        let canvas_len: usize = width_val.saturating_mul(height_val).saturating_mul(4);
        Self {
            decoder,
            canvas: vec![0; canvas_len],
            restore_snapshot: Vec::new(),
            index_scratch: Vec::new(),
            cache: VecDeque::new(),
            cache_bytes: 0,
            last_composited_index: None,
            pending_disposal_rect: None,
            pending_disposal: GifDisposalMethod::Unspecified,
            current_frame: 0,
            elapsed_ms: 0,
            completed_loops: 0,
            visible: true,
            visibility_policy: GifVisibilityPolicy::PauseAndResumeFromCurrent,
            status: GifPlaybackStatus::Playing,
            last_dirty_rect: GifDirtyRect::new(0, 0, width_val as u32, height_val as u32),
            cache_hits: 0,
            decode_count: 0,
        }
    }

    /// Updates viewport visibility, suspending pre-decoding and timing while off-screen and resuming cleanly per `visibility_policy`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `bool` - `true` when the GIF is visible on screen, `false` when off-screen or frozen.
    pub fn set_visible(&mut self, visible: bool) {
        let was_visible: bool = self.get_visible();
        self.set_visible_flag(visible);
        if !visible {
            if self.get_status() == GifPlaybackStatus::Playing
                || self.get_status() == GifPlaybackStatus::Ready
            {
                self.set_status(GifPlaybackStatus::PausedOffscreen);
            }
            return;
        }
        if !was_visible && self.get_status() == GifPlaybackStatus::PausedOffscreen {
            if self.get_visibility_policy() == GifVisibilityPolicy::PauseAndRestart {
                self.set_current_frame(0);
                self.set_elapsed_ms(0);
                self.set_completed_loops(0);
            }
            self.set_status(GifPlaybackStatus::Playing);
        }
    }

    /// Internal helper updating the visibility boolean without name collision.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `bool` - New visibility state.
    fn set_visible_flag(&mut self, value: bool) {
        let Self { visible, .. } = self;
        *visible = value;
    }

    /// Pre-decodes up to `window` upcoming frames into the bounded cache when visible (no-op when off-screen).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `usize` - Maximum number of upcoming frames to pre-decode.
    ///
    /// # Returns
    ///
    /// - `Result<usize, String>` - Number of frames present in the cache after pre-decoding.
    pub fn predecode_upcoming(&mut self, window: usize) -> Result<usize, String> {
        if !self.get_visible() || self.get_status() == GifPlaybackStatus::Corrupt {
            return Ok(self.get_cache().len());
        }
        let total: usize = self.get_decoder().get_frames().len();
        if total == 0 {
            return Ok(0);
        }
        let limit: usize = window
            .min(self.get_decoder().get_config().get_max_predecode_frames())
            .min(total);
        let start: usize = self.get_current_frame();
        for offset in 0..limit {
            let idx: usize = (start + offset) % total;
            let _: GifDecodedFrame = self.decode_frame(idx)?;
        }
        Ok(self.get_cache().len())
    }

    /// Advances playback by `dt_ms` milliseconds when visible and playing, returning `Some(GifDecodedFrame)` whenever the active frame updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `u32` - Elapsed wall time in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Result<Option<GifDecodedFrame>, String>` - Newly active composited frame and dirty region, or `None` when unchanged/paused/off-screen.
    pub fn step_ms(&mut self, dt_ms: u32) -> Result<Option<GifDecodedFrame>, String> {
        if !self.get_visible() || self.get_status() != GifPlaybackStatus::Playing {
            return Ok(None);
        }
        let total: usize = self.get_decoder().get_frames().len();
        if total == 0 {
            return Ok(None);
        }
        let cur: usize = self.get_current_frame() % total;
        let delay: u32 = self.get_decoder().get_frames()[cur].get_delay_ms().max(1);
        let next_elapsed: u32 = self.get_elapsed_ms().saturating_add(dt_ms);
        if next_elapsed < delay {
            self.set_elapsed_ms(next_elapsed);
            return Ok(None);
        }
        let remainder: u32 = next_elapsed - delay;
        let next_idx: usize = cur + 1;
        if next_idx >= total {
            let max_loops: u32 = self.get_decoder().get_loop_count();
            let completed: u32 = self.get_completed_loops().saturating_add(1);
            self.set_completed_loops(completed);
            if self.get_decoder().get_has_netscape_loop() && max_loops > 0 && completed >= max_loops
            {
                self.set_elapsed_ms(0);
                self.set_status(GifPlaybackStatus::Ended);
                return Ok(None);
            }
            self.set_current_frame(0);
            self.set_elapsed_ms(remainder);
            let frame: GifDecodedFrame = self.decode_frame(0)?;
            self.set_last_dirty_rect(frame.get_dirty_rect());
            return Ok(Some(frame));
        }
        self.set_current_frame(next_idx);
        self.set_elapsed_ms(remainder);
        let frame: GifDecodedFrame = self.decode_frame(next_idx)?;
        self.set_last_dirty_rect(frame.get_dirty_rect());
        Ok(Some(frame))
    }

    /// Returns the composited `GifDecodedFrame` for `target_index`, hitting the bounded cache when available or compositing sequentially on the reusable canvas.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `usize` - Zero-based frame index.
    ///
    /// # Returns
    ///
    /// - `Result<GifDecodedFrame, String>` - Composited frame with disposal-aware dirty rectangle or decode error.
    pub fn decode_frame(&mut self, target_index: usize) -> Result<GifDecodedFrame, String> {
        let total: usize = self.get_decoder().get_frames().len();
        if target_index >= total {
            return Err(GIF_ERR_FRAME_OOB.to_string());
        }
        if let Some(pos) = self
            .get_cache()
            .iter()
            .position(|entry: &GifDecodedFrame| entry.get_frame_index() == target_index)
        {
            let cached: GifDecodedFrame = if pos + 1 == self.get_cache().len() {
                self.get_cache()[pos].clone()
            } else if let Some(entry) = self.get_mut_cache().remove(pos) {
                let shared_copy: GifDecodedFrame = entry.clone();
                self.get_mut_cache().push_back(entry);
                shared_copy
            } else {
                return Err(GIF_ERR_FRAME_OOB.to_string());
            };
            let next_hits: u64 = self.get_cache_hits().saturating_add(1);
            self.set_cache_hits(next_hits);
            self.set_last_dirty_rect(cached.get_dirty_rect());
            return Ok(cached);
        }
        let last_idx: Option<usize> = {
            let Self {
                last_composited_index,
                ..
            } = self;
            *last_composited_index
        };
        let start_from: usize = match last_idx {
            Some(prev) if prev < target_index => prev + 1,
            _ => {
                self.reset_canvas_state();
                0
            }
        };
        let mut latest_frame: Option<GifDecodedFrame> = None;
        for step_idx in start_from..=target_index {
            match self.composite_next_frame(step_idx) {
                Ok(decoded) => {
                    self.insert_cache_bounded(decoded.clone());
                    latest_frame = Some(decoded);
                }
                Err(err) => {
                    self.set_status(GifPlaybackStatus::Corrupt);
                    return Err(err);
                }
            }
        }
        let Some(frame) = latest_frame else {
            return Err(GIF_ERR_FRAME_OOB.to_string());
        };
        self.set_last_dirty_rect(frame.get_dirty_rect());
        Ok(frame)
    }

    /// Resets the reusable composite canvas and pending disposal state back to a clean transparent screen.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    fn reset_canvas_state(&mut self) {
        self.get_mut_canvas().fill(0);
        let Self {
            last_composited_index,
            pending_disposal_rect,
            restore_snapshot,
            ..
        } = self;
        *last_composited_index = None;
        *pending_disposal_rect = None;
        restore_snapshot.clear();
        self.set_pending_disposal(GifDisposalMethod::Unspecified);
    }

    /// Composites frame `frame_idx` onto `self.canvas`, applying the prior frame's disposal and computing the exact dirty region.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `usize` - Sequential frame index to composite.
    ///
    /// # Returns
    ///
    /// - `Result<GifDecodedFrame, String>` - Composited RGBA8 frame and disposal-aware dirty rectangle.
    fn composite_next_frame(&mut self, frame_idx: usize) -> Result<GifDecodedFrame, String> {
        let canvas_w: u32 = self.get_decoder().get_logical_width() as u32;
        let canvas_h: u32 = self.get_decoder().get_logical_height() as u32;
        let desc: GifFrameDescriptor = self.get_decoder().get_frames()[frame_idx];
        let mut dirty_rect: GifDirtyRect = if frame_idx == 0 {
            GifDirtyRect::new(0, 0, canvas_w, canvas_h)
        } else {
            GifDirtyRect::default()
        };
        let prev_disposal: GifDisposalMethod = self.get_pending_disposal();
        let prev_rect_opt: Option<GifDirtyRect> = {
            let Self {
                pending_disposal_rect,
                ..
            } = self;
            *pending_disposal_rect
        };
        if let Some(prev_rect) = prev_rect_opt {
            match prev_disposal {
                GifDisposalMethod::RestoreToBackground => {
                    Self::clear_canvas_rect(
                        self.get_mut_canvas().as_mut_slice(),
                        canvas_w as usize,
                        prev_rect,
                    );
                    dirty_rect = dirty_rect.union(prev_rect);
                }
                GifDisposalMethod::RestoreToPrevious => {
                    let Self {
                        canvas,
                        restore_snapshot,
                        ..
                    } = self;
                    if restore_snapshot.len() == canvas.len() {
                        canvas.copy_from_slice(restore_snapshot.as_slice());
                    }
                    dirty_rect = dirty_rect.union(prev_rect);
                }
                GifDisposalMethod::Unspecified | GifDisposalMethod::Keep => {}
            }
        }
        if desc.get_disposal() == GifDisposalMethod::RestoreToPrevious {
            let Self {
                canvas,
                restore_snapshot,
                ..
            } = self;
            if restore_snapshot.len() != canvas.len() {
                restore_snapshot.resize(canvas.len(), 0);
            }
            restore_snapshot.copy_from_slice(canvas.as_slice());
        }
        let expected_pixels: usize =
            (desc.get_width() as usize).saturating_mul(desc.get_height() as usize);
        {
            let Self {
                decoder,
                index_scratch,
                ..
            } = self;
            let raw_subblocks: &[u8] =
                &decoder.get_bytes()[desc.get_lzw_data_start()..desc.get_lzw_data_end()];
            GifDecoder::decode_lzw_subblocks(
                raw_subblocks,
                desc.get_lzw_min_code_size(),
                expected_pixels,
                index_scratch,
            )?;
        }
        let sub_rect: GifDirtyRect = GifDirtyRect::clipped_subframe(
            desc.get_left(),
            desc.get_top(),
            desc.get_width(),
            desc.get_height(),
            canvas_w,
            canvas_h,
        );
        dirty_rect = dirty_rect.union(sub_rect);
        let fw: usize = desc.get_width() as usize;
        let fh: usize = desc.get_height() as usize;
        let left: usize = desc.get_left() as usize;
        let top: usize = desc.get_top() as usize;
        let cw: usize = canvas_w as usize;
        let ch: usize = canvas_h as usize;
        let interlaced: bool = desc.get_interlaced();
        let transparent_idx: Option<u8> = desc.transparent_color_index();
        let Self {
            decoder,
            canvas,
            index_scratch,
            ..
        } = self;
        for src_row in 0..fh {
            let local_y: usize = if interlaced {
                GifDecoder::deinterlace_row(src_row, fh)
            } else {
                src_row
            };
            let dst_y: usize = top.saturating_add(local_y);
            if dst_y >= ch {
                continue;
            }
            let src_row_off: usize = src_row * fw;
            let dst_row_off: usize = dst_y * cw;
            for local_x in 0..fw {
                let dst_x: usize = left.saturating_add(local_x);
                if dst_x >= cw {
                    break;
                }
                let pal_idx: u8 = index_scratch[src_row_off + local_x];
                if transparent_idx == Some(pal_idx) {
                    continue;
                }
                let rgb: [u8; 3] = decoder.lookup_rgb(&desc, pal_idx);
                let out_off: usize = (dst_row_off + dst_x) * 4;
                canvas[out_off] = rgb[0];
                canvas[out_off + 1] = rgb[1];
                canvas[out_off + 2] = rgb[2];
                canvas[out_off + 3] = 255;
            }
        }
        let Self {
            last_composited_index,
            pending_disposal_rect,
            ..
        } = self;
        *last_composited_index = Some(frame_idx);
        *pending_disposal_rect = Some(sub_rect);
        self.set_pending_disposal(desc.get_disposal());
        let next_decodes: u64 = self.get_decode_count().saturating_add(1);
        self.set_decode_count(next_decodes);
        let image: ImageBuffer = ImageBuffer::new(canvas_w, canvas_h, self.get_canvas().as_slice());
        Ok(GifDecodedFrame {
            frame_index: frame_idx,
            image,
            delay_ms: desc.get_delay_ms(),
            timestamp_secs: (desc.get_timestamp_ms() as f32) / 1000.0,
            dirty_rect,
            disposal: desc.get_disposal(),
        })
    }

    /// Clears all RGBA pixels inside `rect` on `canvas` to transparent `[0, 0, 0, 0]`.
    ///
    /// # Arguments
    ///
    /// - `&mut [u8]` - Full RGBA8 canvas buffer.
    /// - `usize` - Canvas width in pixels.
    /// - `GifDirtyRect` - Sub-rectangle to clear.
    fn clear_canvas_rect(canvas: &mut [u8], canvas_w: usize, rect: GifDirtyRect) {
        if rect.is_empty() || canvas_w == 0 {
            return;
        }
        let x0: usize = rect.get_x() as usize;
        let y0: usize = rect.get_y() as usize;
        let rw: usize = rect.get_width() as usize;
        let rh: usize = rect.get_height() as usize;
        let row_bytes: usize = rw * 4;
        for dy in 0..rh {
            let start: usize = ((y0 + dy) * canvas_w + x0) * 4;
            let end: usize = start.saturating_add(row_bytes).min(canvas.len());
            if start < end {
                canvas[start..end].fill(0);
            }
        }
    }

    /// Inserts `frame` into the bounded pre-decode cache, evicting oldest entries whenever frame count or byte budgets are exceeded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable streaming GIF player.
    /// - `GifDecodedFrame` - Composited frame to cache.
    fn insert_cache_bounded(&mut self, frame: GifDecodedFrame) {
        let config_spec: GifDecodeConfig = self.get_decoder().get_config();
        let frame_bytes: usize = frame.get_image().get_pixels().len();
        if config_spec.get_max_predecode_frames() == 0
            || frame_bytes > config_spec.get_max_cache_bytes()
        {
            return;
        }
        if self.get_cache().iter().any(|event_ref: &GifDecodedFrame| {
            event_ref.get_frame_index() == frame.get_frame_index()
        }) {
            return;
        }
        while !self.get_cache().is_empty()
            && (self.get_cache().len() >= config_spec.get_max_predecode_frames()
                || self.get_cache_bytes().saturating_add(frame_bytes)
                    > config_spec.get_max_cache_bytes())
        {
            let Some(evicted) = self.get_mut_cache().pop_front() else {
                break;
            };
            let next_bytes: usize = self
                .get_cache_bytes()
                .saturating_sub(evicted.get_image().get_pixels().len());
            self.set_cache_bytes(next_bytes);
        }
        let next_bytes: usize = self.get_cache_bytes().saturating_add(frame_bytes);
        self.set_cache_bytes(next_bytes);
        self.get_mut_cache().push_back(frame);
    }
}

/// Optional field accessors for `GifEncodeFrameInput`.
impl GifEncodeFrameInput {
    /// Returns the optional transparent palette index.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Encode frame descriptor reference.
    ///
    /// # Returns
    ///
    /// - `Option<u8>` - Transparent palette index if set.
    #[must_use]
    pub const fn transparent_color_index(&self) -> Option<u8> {
        let Self {
            transparent_index, ..
        } = *self;
        transparent_index
    }

    /// Returns the optional frame-specific local palette.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Encode frame descriptor reference.
    ///
    /// # Returns
    ///
    /// - `Option<&[[u8; 3]]>` - Borrowed local palette slice if set.
    #[must_use]
    pub fn local_palette_slice(&self) -> Option<&[[u8; 3]]> {
        let Self { local_palette, .. } = self;
        local_palette.as_deref()
    }
}

/// Generation-stamped O(1) flat LZW dictionary operations for `GifLzwEncodeScratch`.
impl GifLzwEncodeScratch {
    /// Allocates a single reusable flat LZW dictionary table and bitstream buffer for an encode pass.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready scratch state.
    #[must_use]
    fn new_scratch() -> Self {
        Self {
            table: vec![0; GIF_LZW_HASH_TABLE_SIZE],
            generation: 1,
            packed_bytes: Vec::new(),
        }
    }

    /// Invalidates all entries in the flat LZW dictionary table in O(1) time via generation bump.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable LZW encode scratch.
    fn reset_table(&mut self) {
        let next_gen: u32 = self.get_generation().wrapping_add(1);
        if next_gen == 0 {
            self.get_mut_table().fill(0);
            self.set_generation(1);
        } else {
            self.set_generation(next_gen);
        }
    }

    /// Looks up `(prefix, sym)` in the fixed flat LZW table and optionally inserts `next_code` on miss.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable LZW encode scratch.
    /// - `u16` - Active LZW prefix code (`< 4096`).
    /// - `u8` - Next palette index symbol.
    /// - `u16` - Code value to record if absent and `can_insert` is `true`.
    /// - `bool` - Whether the dictionary has room to insert a new entry (`next_code < 4096`).
    ///
    /// # Returns
    ///
    /// - `Option<u16>` - Existing code on hit, or `None` on miss.
    fn find_or_insert(
        &mut self,
        prefix: u16,
        sym: u8,
        next_code: u16,
        can_insert: bool,
    ) -> Option<u16> {
        let key: u32 = ((prefix as u32) << 8) | (sym as u32);
        let cur_gen: u32 = self.get_generation();
        let table: &mut [u64] = self.get_mut_table().as_mut_slice();
        let mut slot: usize = (((key.wrapping_mul(GIF_LZW_HASH_MULT)) >> GIF_LZW_HASH_SHIFT)
            as usize)
            & GIF_LZW_HASH_TABLE_MASK;
        loop {
            let entry: u64 = table[slot];
            if ((entry >> 32) as u32) != cur_gen {
                if can_insert {
                    table[slot] = ((cur_gen as u64) << 32)
                        | (((next_code as u64) & GIF_LZW_CODE_MASK) << 20)
                        | (key as u64);
                }
                return None;
            }
            if ((entry & GIF_LZW_KEY_MASK) as u32) == key {
                return Some(((entry >> 20) & GIF_LZW_CODE_MASK) as u16);
            }
            slot = (slot + 1) & GIF_LZW_HASH_TABLE_MASK;
        }
    }
}

/// Spec-compliant pure-Rust GIF89a LZW encoding for `GifEncoder`.
impl GifEncoder {
    /// Computes the power-of-two color table bits `(table_size_code, padded_entries, min_lzw_bits)` for a palette of length `len`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Number of RGB palette entries (`1..=256`).
    ///
    /// # Returns
    ///
    /// - `(u8, usize, u8)` - `(packed_size_bits, padded_table_entries, lzw_min_code_size)`.
    #[must_use]
    fn palette_table_params(len: usize) -> (u8, usize, u8) {
        let clamped: usize = len.clamp(2, 256);
        let mut bits: u8 = 1;
        while (1_usize << bits) < clamped && bits < 8 {
            bits += 1;
        }
        let entries: usize = 1_usize << bits;
        let min_lzw: u8 = bits.max(2);
        (bits - 1, entries, min_lzw)
    }

    /// Compresses `indices` into GIF variable-width LSB-first LZW data sub-blocks using a fixed reusable flat table.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Stream-ordered palette indices.
    /// - `u8` - Initial LZW minimum code size (`2..=8`).
    /// - `&mut GifLzwEncodeScratch` - Reusable flat LZW dictionary table and packed byte scratch buffer.
    /// - `&mut Vec<u8>` - Destination GIF byte buffer.
    fn encode_lzw_subblocks(
        indices: &[u8],
        min_code_size: u8,
        scratch: &mut GifLzwEncodeScratch,
        out: &mut Vec<u8>,
    ) {
        out.push(min_code_size);
        let clear_code: u16 = 1_u16 << min_code_size;
        let eoi_code: u16 = clear_code + 1;
        let mut code_size: u8 = min_code_size + 1;
        let mut next_code: u16 = eoi_code + 1;
        scratch.reset_table();
        scratch.get_mut_packed_bytes().clear();
        let needed_cap: usize = indices.len().saturating_add(16);
        if scratch.get_packed_bytes().capacity() < needed_cap {
            let extra: usize = needed_cap - scratch.get_packed_bytes().capacity();
            scratch.get_mut_packed_bytes().reserve(extra);
        }
        let mut bit_buf: u32 = 0;
        let mut bit_count: u8 = 0;
        Self::emit_lzw_code(
            clear_code,
            code_size,
            &mut bit_buf,
            &mut bit_count,
            scratch.get_mut_packed_bytes(),
        );
        if let Some(&first_px) = indices.first() {
            let mut prefix: u16 = first_px as u16;
            for &sym in indices[1..].iter() {
                let can_insert: bool = (next_code as usize) < GIF_LZW_MAX_TABLE;
                if let Some(existing) = scratch.find_or_insert(prefix, sym, next_code, can_insert) {
                    prefix = existing;
                } else {
                    Self::emit_lzw_code(
                        prefix,
                        code_size,
                        &mut bit_buf,
                        &mut bit_count,
                        scratch.get_mut_packed_bytes(),
                    );
                    if can_insert {
                        next_code += 1;
                        if next_code > (1_u16 << code_size) && code_size < GIF_LZW_MAX_BITS {
                            code_size += 1;
                        }
                    } else {
                        Self::emit_lzw_code(
                            clear_code,
                            code_size,
                            &mut bit_buf,
                            &mut bit_count,
                            scratch.get_mut_packed_bytes(),
                        );
                        scratch.reset_table();
                        code_size = min_code_size + 1;
                        next_code = eoi_code + 1;
                    }
                    prefix = sym as u16;
                }
            }
            Self::emit_lzw_code(
                prefix,
                code_size,
                &mut bit_buf,
                &mut bit_count,
                scratch.get_mut_packed_bytes(),
            );
        }
        Self::emit_lzw_code(
            eoi_code,
            code_size,
            &mut bit_buf,
            &mut bit_count,
            scratch.get_mut_packed_bytes(),
        );
        if bit_count > 0 {
            scratch.get_mut_packed_bytes().push((bit_buf & 0xFF) as u8);
        }
        for chunk in scratch.get_packed_bytes().chunks(255) {
            out.push(chunk.len() as u8);
            out.extend_from_slice(chunk);
        }
        out.push(0x00);
    }

    /// Writes one variable-width LSB-first LZW code into the active bit buffer and flushes complete bytes.
    ///
    /// # Arguments
    ///
    /// - `u16` - LZW code value to emit.
    /// - `u8` - Active code width in bits.
    /// - `&mut u32` - Accumulated bit buffer.
    /// - `&mut u8` - Number of buffered bits currently held.
    /// - `&mut Vec<u8>` - Destination packed byte buffer.
    fn emit_lzw_code(code: u16, width: u8, buf: &mut u32, bits: &mut u8, dst: &mut Vec<u8>) {
        *buf |= (code as u32) << *bits;
        *bits += width;
        while *bits >= 8 {
            dst.push((*buf & 0xFF) as u8);
            *buf >>= 8;
            *bits -= 8;
        }
    }

    /// Encodes a complete spec-compliant GIF89a animated image stream with LZW compression, Netscape loop count, GCE, interlacing, and local palettes.
    ///
    /// # Arguments
    ///
    /// - `u16` - Logical screen width in pixels.
    /// - `u16` - Logical screen height in pixels.
    /// - `&[[u8; 3]]` - Global Color Table RGB triplets (may be empty if every frame supplies a local palette).
    /// - `Option<u16>` - Optional Netscape 2.0 loop count (`Some(0)` = infinite, `Some(n)` = `n` loops).
    /// - `&[GifEncodeFrameInput]` - Ordered animation frames to encode.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Encoded GIF89a binary payload.
    #[must_use]
    pub fn encode(
        logical_width: u16,
        logical_height: u16,
        global_palette: &[[u8; 3]],
        netscape_loop: Option<u16>,
        frames: &[GifEncodeFrameInput],
    ) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::new();
        out.extend_from_slice(MAGIC_GIF89A);
        out.extend_from_slice(&logical_width.to_le_bytes());
        out.extend_from_slice(&logical_height.to_le_bytes());
        let (gct_packed, gct_entries, gct_lzw_min): (u8, usize, u8) = if global_palette.is_empty() {
            (0x00, 0, 2)
        } else {
            let (sz_bits, entries, lzw_min): (u8, usize, u8) =
                Self::palette_table_params(global_palette.len());
            let gct_flags: u8 = 0xF0 | (sz_bits & 0x07);
            (gct_flags, entries, lzw_min)
        };
        out.push(gct_packed);
        out.push(0);
        out.push(0);
        for item_index in 0..gct_entries {
            let rgb: [u8; 3] = global_palette.get(item_index).copied().unwrap_or([0, 0, 0]);
            out.extend_from_slice(&rgb);
        }
        if let Some(loops) = netscape_loop {
            out.push(GIF_EXT_INTRO);
            out.push(GIF_EXT_APP);
            out.push(11);
            out.extend_from_slice(GIF_NETSCAPE_20);
            out.push(3);
            out.push(0x01);
            out.extend_from_slice(&loops.to_le_bytes());
            out.push(0x00);
        }
        let mut lzw_scratch: GifLzwEncodeScratch = GifLzwEncodeScratch::new_scratch();
        let mut frame_scratch: Vec<u8> = Vec::new();
        for frame in frames.iter() {
            let trans_opt: Option<u8> = frame.transparent_color_index();
            let gce_packed: u8 =
                (frame.get_disposal().to_gce_bits() << 2) | u8::from(trans_opt.is_some());
            out.push(GIF_EXT_INTRO);
            out.push(GIF_EXT_GCE);
            out.push(4);
            out.push(gce_packed);
            out.extend_from_slice(&frame.get_delay_cs().to_le_bytes());
            out.push(trans_opt.unwrap_or(0));
            out.push(0x00);
            out.push(GIF_IMG_INTRO);
            out.extend_from_slice(&frame.get_left().to_le_bytes());
            out.extend_from_slice(&frame.get_top().to_le_bytes());
            out.extend_from_slice(&frame.get_width().to_le_bytes());
            out.extend_from_slice(&frame.get_height().to_le_bytes());
            let (lct_flag_bits, lct_entries, lzw_min): (u8, usize, u8) =
                if let Some(lpal) = frame.local_palette_slice() {
                    let (sz_bits, entries, min_bits): (u8, usize, u8) =
                        Self::palette_table_params(lpal.len());
                    (0x80 | (sz_bits & 0x07), entries, min_bits)
                } else {
                    (0x00, 0, gct_lzw_min)
                };
            let interlace_bit: u8 = if frame.get_interlaced() { 0x40 } else { 0x00 };
            out.push(lct_flag_bits | interlace_bit);
            if let Some(lpal) = frame.local_palette_slice() {
                for outer_index in 0..lct_entries {
                    let rgb: [u8; 3] = lpal.get(outer_index).copied().unwrap_or([0, 0, 0]);
                    out.extend_from_slice(&rgb);
                }
            }
            let fw: usize = frame.get_width() as usize;
            let fh: usize = frame.get_height() as usize;
            let expected: usize = fw.saturating_mul(fh);
            let src_indices: &[u8] = frame.get_indices().as_slice();
            let stream_slice: &[u8] = if frame.get_interlaced() && fh > 0 && fw > 0 {
                frame_scratch.clear();
                if frame_scratch.capacity() < expected {
                    frame_scratch.reserve(expected - frame_scratch.capacity());
                }
                for pass in 0..4 {
                    let mut row: usize = GIF_INTERLACE_STARTS[pass];
                    let step: usize = GIF_INTERLACE_STEPS[pass];
                    while row < fh {
                        let start: usize = row * fw;
                        let end: usize = (start + fw).min(src_indices.len());
                        if start < end {
                            frame_scratch.extend_from_slice(&src_indices[start..end]);
                        }
                        while frame_scratch.len() < (frame_scratch.len().div_ceil(fw)) * fw {
                            frame_scratch.push(0);
                        }
                        row += step;
                    }
                }
                frame_scratch.resize(expected, 0);
                frame_scratch.as_slice()
            } else if src_indices.len() == expected {
                src_indices
            } else {
                frame_scratch.clear();
                let copy_len: usize = src_indices.len().min(expected);
                frame_scratch.extend_from_slice(&src_indices[..copy_len]);
                frame_scratch.resize(expected, 0);
                frame_scratch.as_slice()
            };
            Self::encode_lzw_subblocks(stream_slice, lzw_min, &mut lzw_scratch, &mut out);
        }
        out.push(GIF_TRAILER);
        out
    }
}
