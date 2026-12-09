use super::*;

/// Pixel access, blitting, BGRA conversion, and deterministic hashing for `Framebuffer`.
impl Framebuffer {
    /// Allocates a new zero-initialized RGBA8 framebuffer of `(width, height)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Physical width in pixels.
    /// - `u32` - Physical height in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Allocated framebuffer.
    #[must_use]
    pub fn allocate(width: u32, height: u32) -> Self {
        let (width_val, height_val): (u32, u32) = sanitize_framebuffer_dims(width, height);
        let byte_len: usize = (width_val as usize)
            .saturating_mul(height_val as usize)
            .saturating_mul(4);
        Self {
            width: width_val,
            height: height_val,
            pixels: vec![0; byte_len],
        }
    }

    /// Returns the number of allocated RGBA8 pixel bytes currently resident in this framebuffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Framebuffer reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Resident RGBA8 pixel byte count (`0` when unallocated).
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        self.get_pixels().len()
    }

    /// Resizes the framebuffer only when dimensions changed, avoiding per-frame reallocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - Target width.
    /// - `u32` - Target height.
    ///
    /// # Returns
    ///
    /// - `bool` - True if dimensions changed and buffer was resized.
    pub fn resize(&mut self, width: u32, height: u32) -> bool {
        let (width_val, height_val): (u32, u32) = sanitize_framebuffer_dims(width, height);
        if self.get_width() == width_val && self.get_height() == height_val {
            return false;
        }
        self.set_width(width_val);
        self.set_height(height_val);
        let byte_len: usize = (width_val as usize)
            .saturating_mul(height_val as usize)
            .saturating_mul(4);
        self.get_mut_pixels().resize(byte_len, 0);
        true
    }

    /// Fills the entire framebuffer with solid `color` using 32-byte wide auto-vectorized stores.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `Color` - Clear color.
    pub fn clear(&mut self, color: Color) {
        fill_rgba_span_32(self.get_mut_pixels().as_mut_slice(), color.to_rgba_bytes());
    }

    /// Fills or composites a contiguous horizontal pixel span `[x0, x1)` on row `y`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - Inclusive start X pixel coordinate.
    /// - `u32` - Exclusive end X pixel coordinate.
    /// - `u32` - Row Y pixel coordinate.
    /// - `Color` - Foreground color to write or alpha-blend.
    pub fn fill_span(&mut self, x0: u32, x1: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        let width: u32 = self.get_width();
        let height: u32 = self.get_height();
        if sa == 0 || pos_y >= height || x0 >= x1 || x0 >= width {
            return;
        }
        let end_x: u32 = x1.min(width);
        let row_base: usize = (pos_y as usize) * (width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = self.get_mut_pixels().get_mut(start_byte..end_byte) else {
            return;
        };
        if sa == 255 {
            fill_rgba_span_32(
                span,
                [color.get_red(), color.get_green(), color.get_blue(), 255],
            );
            return;
        }
        let sr: u32 = color.get_red() as u32;
        let sg: u32 = color.get_green() as u32;
        let sb: u32 = color.get_blue() as u32;
        let sa_u32: u32 = sa as u32;
        let inv_a: u32 = 255 - sa_u32;
        for px in span.as_chunks_mut::<4>().0.iter_mut() {
            let dr: u32 = px[0] as u32;
            let dg: u32 = px[1] as u32;
            let db: u32 = px[2] as u32;
            let da: u32 = px[3] as u32;
            let vr: u32 = sr * sa_u32 + dr * inv_a + 128;
            let vg: u32 = sg * sa_u32 + dg * inv_a + 128;
            let vb: u32 = sb * sa_u32 + db * inv_a + 128;
            let va: u32 = da * inv_a + 128;
            px[0] = ((vr + (vr >> 8)) >> 8) as u8;
            px[1] = ((vg + (vg >> 8)) >> 8) as u8;
            px[2] = ((vb + (vb >> 8)) >> 8) as u8;
            px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
        }
    }

    /// Fills or composites a contiguous horizontal pixel span `[x0, x1)` on row `y` using gamma-correct linear-light blending.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - Inclusive start X pixel coordinate.
    /// - `u32` - Exclusive end X pixel coordinate.
    /// - `u32` - Row Y pixel coordinate.
    /// - `Color` - Foreground color to write or linear-light blend.
    pub fn fill_span_linear(&mut self, x0: u32, x1: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        let width: u32 = self.get_width();
        let height: u32 = self.get_height();
        if sa == 0 || pos_y >= height || x0 >= x1 || x0 >= width {
            return;
        }
        if sa == 255 {
            self.fill_span(x0, x1, pos_y, color);
            return;
        }
        let end_x: u32 = x1.min(width);
        let row_base: usize = (pos_y as usize) * (width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = self.get_mut_pixels().get_mut(start_byte..end_byte) else {
            return;
        };
        let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
        let inv_a: f32 = 1.0 - alpha_val;
        let sr_a: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize] * alpha_val;
        let sg_a: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize] * alpha_val;
        let sb_a: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize] * alpha_val;
        let sa_u32: u32 = sa as u32;
        let inv_a_u32: u32 = 255 - sa_u32;
        for px in span.as_chunks_mut::<4>().0.iter_mut() {
            let dr: f32 = SRGB_TO_LIN_LUT[px[0] as usize];
            let dg: f32 = SRGB_TO_LIN_LUT[px[1] as usize];
            let db: f32 = SRGB_TO_LIN_LUT[px[2] as usize];
            let ir: usize = ((sr_a + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ig: usize = ((sg_a + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let ib: usize = ((sb_a + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
            let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
            px[0] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
            px[1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
            px[2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
            px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
        }
    }

    /// Blends a contiguous glyph alpha coverage row directly onto framebuffer row `dy` starting at `dx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - Destination starting X pixel coordinate.
    /// - `u32` - Destination Y pixel coordinate.
    /// - `&[u8]` - Glyph coverage alpha bytes for the clipped horizontal slice.
    /// - `Color` - Foreground text color.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of non-zero coverage pixels shaded.
    pub fn blend_glyph_row(&mut self, dx: u32, dy: u32, coverage: &[u8], color: Color) -> usize {
        let width: u32 = self.get_width();
        let height: u32 = self.get_height();
        if color.get_alpha() == 0 || dy >= height || dx >= width || coverage.is_empty() {
            return 0;
        }
        let max_len: usize = ((width - dx) as usize).min(coverage.len());
        let start_byte: usize = ((dy as usize) * (width as usize) + (dx as usize)) * 4;
        let end_byte: usize = start_byte + max_len * 4;
        let Some(dst_span) = self.get_mut_pixels().get_mut(start_byte..end_byte) else {
            return 0;
        };
        blend_glyph_row_span(dst_span, &coverage[..max_len], color)
    }

    /// Reads the RGBA `Color` at pixel coordinates `(x, y)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Framebuffer reference.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Y pixel coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Pixel color if within bounds.
    #[must_use]
    pub fn get_pixel(&self, pos_x: u32, pos_y: u32) -> Option<Color> {
        if pos_x >= self.get_width() || pos_y >= self.get_height() {
            return None;
        }
        let offset: usize = ((pos_y as usize) * (self.get_width() as usize) + (pos_x as usize)) * 4;
        let slice: &[u8] = self.get_pixels().get(offset..offset + 4)?;
        Some(Color::new(slice[0], slice[1], slice[2], slice[3]))
    }

    /// Blends `color` over the pixel at `(x, y)` using gamma-correct linear-light compositing with optional sub-LSB dithering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Y pixel coordinate.
    /// - `Color` - Foreground color to composite.
    /// - `f32` - Normalized dither offset in `[-0.5, 0.5]` to eliminate 8-bit banding.
    pub fn blend_pixel_linear_dithered(
        &mut self,
        pos_x: u32,
        pos_y: u32,
        color: Color,
        dither: f32,
    ) {
        let sa: u8 = color.get_alpha();
        if sa == 0 || pos_x >= self.get_width() || pos_y >= self.get_height() {
            return;
        }
        let offset: usize = ((pos_y as usize) * (self.get_width() as usize) + (pos_x as usize)) * 4;
        let pixels: &mut [u8] = self.get_mut_pixels().as_mut_slice();
        if offset + 4 > pixels.len() {
            return;
        }
        if sa == 255 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
        let inv_a: f32 = 1.0 - alpha_val;
        let sr: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize];
        let sg: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize];
        let sb: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize];
        let dr: f32 = SRGB_TO_LIN_LUT[pixels[offset] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[pixels[offset + 1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[pixels[offset + 2] as usize];
        let ir: usize = ((sr * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((sg * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((sb * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let dq: i32 = (dither * 16.0) as i32 + 8;
        pixels[offset] = (((LIN_TO_SRGB_Q4_LUT[ir] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 1] = (((LIN_TO_SRGB_Q4_LUT[ig] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 2] = (((LIN_TO_SRGB_Q4_LUT[ib] as i32) + dq) >> 4).clamp(0, 255) as u8;
        let sa_u32: u32 = sa as u32;
        let va: u32 = (pixels[offset + 3] as u32) * (255 - sa_u32) + 128;
        pixels[offset + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }

    /// Blends a foreground RGBA color with continuous floating-point alpha `alpha_f` in `[0.0, 1.0]` using linear-light compositing and IGN dithering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Y pixel coordinate.
    /// - `Color` - Foreground RGB tint (its own alpha is already folded into `alpha_f`).
    /// - `f32` - Continuous opacity in `[0.0, 1.0]`.
    /// - `f32` - Normalized dither offset in `[-0.5, 0.5]`.
    pub fn blend_pixel_f32_dithered(
        &mut self,
        pos_x: u32,
        pos_y: u32,
        color: Color,
        alpha_f: f32,
        dither: f32,
    ) {
        if alpha_f <= 0.0002 || pos_x >= self.get_width() || pos_y >= self.get_height() {
            return;
        }
        let offset: usize = ((pos_y as usize) * (self.get_width() as usize) + (pos_x as usize)) * 4;
        let pixels: &mut [u8] = self.get_mut_pixels().as_mut_slice();
        if offset + 4 > pixels.len() {
            return;
        }
        let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
        if alpha_val >= 0.9995 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let inv_a: f32 = 1.0 - alpha_val;
        let sr: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize];
        let sg: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize];
        let sb: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize];
        let dr: f32 = SRGB_TO_LIN_LUT[pixels[offset] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[pixels[offset + 1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[pixels[offset + 2] as usize];
        let ir: usize = ((sr * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((sg * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((sb * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let dq: i32 = (dither * 16.0) as i32 + 8;
        pixels[offset] = (((LIN_TO_SRGB_Q4_LUT[ir] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 1] = (((LIN_TO_SRGB_Q4_LUT[ig] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 2] = (((LIN_TO_SRGB_Q4_LUT[ib] as i32) + dq) >> 4).clamp(0, 255) as u8;
        let sa_u32: u32 = (alpha_val * 255.0) as u32;
        let va: u32 = (pixels[offset + 3] as u32) * (255 - sa_u32) + 128;
        pixels[offset + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }

    /// Blends `color` over the pixel at `(x, y)` using fast integer Porter-Duff source-over.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Y pixel coordinate.
    /// - `Color` - Foreground color to composite.
    pub fn blend_pixel(&mut self, pos_x: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        if sa == 0 || pos_x >= self.get_width() || pos_y >= self.get_height() {
            return;
        }
        let offset: usize = ((pos_y as usize) * (self.get_width() as usize) + (pos_x as usize)) * 4;
        let pixels: &mut [u8] = self.get_mut_pixels().as_mut_slice();
        if offset + 4 > pixels.len() {
            return;
        }
        if sa == 255 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let dst: Color = Color::new(
            pixels[offset],
            pixels[offset + 1],
            pixels[offset + 2],
            pixels[offset + 3],
        );
        let blended: Color = color.blend_over(dst);
        pixels[offset] = blended.get_red();
        pixels[offset + 1] = blended.get_green();
        pixels[offset + 2] = blended.get_blue();
        pixels[offset + 3] = blended.get_alpha();
    }

    /// Converts RGBA8 pixels into BGRA8 byte order required by Win32 GDI, X11, and Cocoa/Metal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Packed BGRA8 pixel buffer.
    #[must_use]
    pub fn to_bgra_bytes(&self) -> Vec<u8> {
        let src: &[u8] = self.get_pixels().as_slice();
        let len: usize = src.len() & !3usize;
        let mut out: Vec<u8> = vec![0u8; len];
        let (src_wide, src_tail): (&[[u8; 16]], &[u8]) = src[..len].as_chunks::<16>();
        let (dst_wide, dst_tail): (&mut [[u8; 16]], &mut [u8]) = out.as_chunks_mut::<16>();
        for (source_val, delta_val) in src_wide.iter().zip(dst_wide.iter_mut()) {
            *delta_val = [
                source_val[2],
                source_val[1],
                source_val[0],
                source_val[3],
                source_val[6],
                source_val[5],
                source_val[4],
                source_val[7],
                source_val[10],
                source_val[9],
                source_val[8],
                source_val[11],
                source_val[14],
                source_val[13],
                source_val[12],
                source_val[15],
            ];
        }
        for (scale_val, distance_val) in src_tail
            .as_chunks::<4>()
            .0
            .iter()
            .zip(dst_tail.as_chunks_mut::<4>().0.iter_mut())
        {
            *distance_val = [scale_val[2], scale_val[1], scale_val[0], scale_val[3]];
        }
        out
    }

    /// Computes a deterministic 64-bit 4-lane word-folded FNV-1a hash of one `128x16` pixel tile `(tx, ty)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Framebuffer reference.
    /// - `u32` - Tile column index (`0..width.div_ceil(128)`).
    /// - `u32` - Tile row index (`0..height.div_ceil(16)`).
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic endian-independent hash for tile `(tx, ty)`.
    #[must_use]
    pub(crate) fn hash_tile_fnv1a(&self, tx: u32, ty: u32) -> u64 {
        let width_val: u32 = self.get_width();
        let height_val: u32 = self.get_height();
        let x0: usize = (tx.saturating_mul(FB_HASH_TILE_W) as usize).min(width_val as usize);
        let x1: usize = (x0.saturating_add(FB_HASH_TILE_W as usize)).min(width_val as usize);
        let y0: usize = (ty.saturating_mul(FB_HASH_TILE_H) as usize).min(height_val as usize);
        let y1: usize = (y0.saturating_add(FB_HASH_TILE_H as usize)).min(height_val as usize);
        let bytes: &[u8] = self.get_pixels().as_slice();
        let row_stride: usize = (width_val as usize).saturating_mul(4);
        let mut lanes: [u64; 8] = [
            FNV1A_OFFSET_BASIS,
            FNV1A_OFFSET_BASIS ^ 0x9E37_79B9_7F4A_7C15,
            FNV1A_OFFSET_BASIS ^ 0xBF58_476D_1CE4_E5B9,
            FNV1A_OFFSET_BASIS ^ 0x94D0_49BB_1331_11EB,
            FNV1A_OFFSET_BASIS ^ 0xD6E8_FEB8_6659_FD93,
            FNV1A_OFFSET_BASIS ^ 0xA076_1D64_78BD_642F,
            FNV1A_OFFSET_BASIS ^ 0xE703_7ED1_A0B4_28DB,
            FNV1A_OFFSET_BASIS ^ 0x8EBC_6AF0_9C88_C6E3,
        ];
        let mut tail_hash: u64 = FNV1A_OFFSET_BASIS;
        let x0_b: usize = x0.saturating_mul(4);
        let x1_b: usize = x1.saturating_mul(4);
        for pos_y in y0..y1 {
            let base: usize = pos_y.saturating_mul(row_stride);
            let start: usize = base.saturating_add(x0_b);
            let end: usize = base.saturating_add(x1_b);
            if end > bytes.len() {
                break;
            }
            let row_slice: &[u8] = &bytes[start..end];
            let (blocks64, rem): (&[[u8; 64]], &[u8]) = row_slice.as_chunks::<64>();
            for blk in blocks64.iter() {
                fold_fnv1a_64(&mut lanes, blk);
            }
            if !rem.is_empty() {
                let (words8, tail): (&[[u8; 8]], &[u8]) = rem.as_chunks::<8>();
                for word in words8.iter() {
                    tail_hash = (tail_hash ^ u64::from_le_bytes(*word)).wrapping_mul(FNV1A_PRIME);
                }
                for byte in tail.iter().copied() {
                    tail_hash = (tail_hash ^ (byte as u64)).wrapping_mul(FNV1A_PRIME);
                }
            }
        }
        let lo: u64 = lanes[0]
            ^ lanes[1].rotate_left(13)
            ^ lanes[2].rotate_left(29)
            ^ lanes[3].rotate_left(47);
        let hi: u64 = lanes[4]
            ^ lanes[5].rotate_left(17)
            ^ lanes[6].rotate_left(31)
            ^ lanes[7].rotate_left(53);
        let mut hash: u64 = lo ^ hi.rotate_left(7) ^ tail_hash.rotate_left(11);
        hash = hash.wrapping_mul(FNV1A_PRIME);
        hash
    }

    /// Combines per-tile hashes in canonical row-major order into the exact framebuffer digest.
    ///
    /// # Arguments
    ///
    /// - `u32` - Framebuffer width in pixels.
    /// - `u32` - Framebuffer height in pixels.
    /// - `&[u64]` - Row-major slice of `128x16` tile hashes.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic framebuffer hash identical to `Framebuffer::fnv1a_hash`.
    #[inline]
    #[must_use]
    pub(crate) fn fold_tile_hashes(width: u32, height: u32, tile_hashes: &[u64]) -> u64 {
        let mut acc: u64 = FNV1A_OFFSET_BASIS;
        acc = (acc ^ (width as u64)).wrapping_mul(FNV1A_PRIME);
        acc = (acc ^ (height as u64)).wrapping_mul(FNV1A_PRIME);
        for &tile_h in tile_hashes.iter() {
            acc = (acc ^ tile_h).wrapping_mul(FNV1A_PRIME);
        }
        acc
    }

    /// Computes a deterministic 64-bit tile-folded FNV-1a hash of the framebuffer pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Framebuffer to hash.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic endian-independent pixel hash.
    #[must_use]
    pub fn fnv1a_hash(&self) -> u64 {
        let width_val: u32 = self.get_width();
        let height_val: u32 = self.get_height();
        let mut acc: u64 = FNV1A_OFFSET_BASIS;
        acc = (acc ^ (width_val as u64)).wrapping_mul(FNV1A_PRIME);
        acc = (acc ^ (height_val as u64)).wrapping_mul(FNV1A_PRIME);
        if width_val == 0 || height_val == 0 || self.get_pixels().is_empty() {
            return acc;
        }
        let tiles_x: u32 = width_val.div_ceil(FB_HASH_TILE_W);
        let tiles_y: u32 = height_val.div_ceil(FB_HASH_TILE_H);
        for ty in 0..tiles_y {
            for tx in 0..tiles_x {
                let tile_h: u64 = self.hash_tile_fnv1a(tx, ty);
                acc = (acc ^ tile_h).wrapping_mul(FNV1A_PRIME);
            }
        }
        acc
    }

    /// Borrows the entire framebuffer as a single zero-copy mutable `PixelBand`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    ///
    /// # Returns
    ///
    /// - `PixelBand<'_>` - Full-surface mutable pixel band.
    pub fn as_band_mut(&mut self) -> PixelBand<'_> {
        let Self {
            width,
            height,
            pixels,
        } = self;
        PixelBand {
            width: *width,
            y_offset: 0,
            height: *height,
            pixels: pixels.as_mut_slice(),
        }
    }

    /// Splits rows `[y0, y1)` of this framebuffer into `band_count` disjoint mutable `PixelBand` slices for safe parallel rasterization.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable framebuffer.
    /// - `u32` - Inclusive starting physical Y row.
    /// - `u32` - Exclusive ending physical Y row.
    /// - `usize` - Requested number of parallel bands.
    ///
    /// # Returns
    ///
    /// - `Vec<PixelBand<'_>>` - Non-overlapping mutable horizontal bands covering `[y0, y1)`.
    pub fn split_bands_mut(&mut self, y0: u32, y1: u32, band_count: usize) -> Vec<PixelBand<'_>> {
        let Self {
            width,
            height,
            pixels,
        } = self;
        let fb_w: u32 = *width;
        let fb_h: u32 = *height;
        let start_y: u32 = y0.min(fb_h);
        let end_y: u32 = y1.clamp(start_y, fb_h);
        let total_rows: u32 = end_y - start_y;
        if total_rows == 0 || fb_w == 0 {
            return Vec::new();
        }
        let count: usize = band_count.max(1).min(total_rows as usize);
        let rows_per: usize = (total_rows as usize).div_ceil(count);
        let row_stride: usize = (fb_w as usize) * 4;
        let start_byte: usize = (start_y as usize) * row_stride;
        let end_byte: usize = (end_y as usize) * row_stride;
        let Some(slice) = pixels.get_mut(start_byte..end_byte) else {
            return Vec::new();
        };
        let mut bands: Vec<PixelBand<'_>> = Vec::with_capacity(count);
        let mut cur_y: u32 = start_y;
        for chunk in slice.chunks_mut(rows_per * row_stride) {
            let chunk_rows: u32 = (chunk.len() / row_stride) as u32;
            bands.push(PixelBand {
                width: fb_w,
                y_offset: cur_y,
                height: chunk_rows,
                pixels: chunk,
            });
            cur_y += chunk_rows;
        }
        bands
    }
}

/// Zero-copy band rasterization primitives for `PixelBand`.
impl<'a> PixelBand<'a> {
    /// Returns the full framebuffer width in physical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pixel band reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Width in physical pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        let Self { width, .. } = self;
        *width
    }

    /// Returns the inclusive top physical Y row owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pixel band reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Starting physical Y row.
    #[must_use]
    pub fn y_offset(&self) -> u32 {
        let Self { y_offset, .. } = self;
        *y_offset
    }

    /// Returns the exclusive bottom physical Y row owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pixel band reference.
    ///
    /// # Returns
    ///
    /// - `u32` - Ending physical Y row.
    #[must_use]
    pub fn y_end(&self) -> u32 {
        let Self {
            y_offset, height, ..
        } = self;
        *y_offset + *height
    }

    /// Returns the mutable byte slice for global physical row `y` if owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Global physical Y row coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<&mut [u8]>` - Mutable row byte slice (`width * 4` bytes).
    pub fn row_slice_mut(&mut self, pos_y: u32) -> Option<&mut [u8]> {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_y < *y_offset || pos_y >= *y_offset + *height {
            return None;
        }
        let local_y: usize = (pos_y - *y_offset) as usize;
        let stride: usize = (*width as usize) * 4;
        let start: usize = local_y * stride;
        pixels.get_mut(start..start + stride)
    }

    /// Returns two disjoint mutable row slices for global physical rows `y_a < y_b` owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Upper global physical Y row coordinate (`y_a < y_b`).
    /// - `u32` - Lower global physical Y row coordinate (`y_b > y_a`).
    ///
    /// # Returns
    ///
    /// - `Option<(&mut [u8], &mut [u8])>` - Pair of disjoint mutable row slices `(row_a, row_b)`.
    pub fn two_row_slices_mut(&mut self, y_a: u32, y_b: u32) -> Option<(&mut [u8], &mut [u8])> {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        let y_end: u32 = y_offset.saturating_add(*height);
        if *width == 0 || y_a >= y_b || y_a < *y_offset || y_b >= y_end {
            return None;
        }
        let stride: usize = (*width as usize) * 4;
        let start_a: usize = ((y_a - *y_offset) as usize) * stride;
        let start_b: usize = ((y_b - *y_offset) as usize) * stride;
        if start_b + stride > pixels.len() {
            return None;
        }
        let (head, tail): (&mut [u8], &mut [u8]) = pixels.split_at_mut(start_b);
        Some((&mut head[start_a..start_a + stride], &mut tail[..stride]))
    }

    /// Returns a contiguous mutable byte slice for global physical rows `[y0, y1)` along with the row byte stride.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Inclusive starting global physical Y row.
    /// - `u32` - Exclusive ending global physical Y row.
    ///
    /// # Returns
    ///
    /// - `Option<(&mut [u8], usize)>` - Contiguous byte slice covering rows `[y0, y1)` and byte stride `width * 4`.
    #[inline(always)]
    pub(crate) fn rows_slice_mut(&mut self, y0: u32, y1: u32) -> Option<(&mut [u8], usize)> {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        let y_end: u32 = y_offset.saturating_add(*height);
        if *width == 0 || y0 >= y1 || y0 < *y_offset || y1 > y_end {
            return None;
        }
        let stride: usize = (*width as usize) * 4;
        let start: usize = ((y0 - *y_offset) as usize) * stride;
        let end: usize = ((y1 - *y_offset) as usize) * stride;
        pixels
            .get_mut(start..end)
            .map(|source_val: &mut [u8]| (source_val, stride))
    }

    /// Fills a pre-clipped opaque rectangle `[x0, x1) x [y0, y1)` using 32-byte wide stores with zero per-row bounds checks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Pre-clipped inclusive start X coordinate.
    /// - `u32` - Pre-clipped exclusive end X coordinate.
    /// - `u32` - Pre-clipped inclusive start global Y coordinate.
    /// - `u32` - Pre-clipped exclusive end global Y coordinate.
    /// - `[u8; 4]` - Solid opaque RGBA8 pixel bytes.
    #[inline(always)]
    pub(crate) fn fill_rect_opaque_preclipped(
        &mut self,
        x0: u32,
        x1: u32,
        y0: u32,
        y1: u32,
        rgba: [u8; 4],
    ) {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        let fb_w: u32 = *width;
        let y_end: u32 = *y_offset + *height;
        let valid_x: bool = x0 < x1 && x1 <= fb_w;
        let valid_y: bool = y0 < y1 && y0 >= *y_offset && y1 <= y_end;
        if !valid_x || !valid_y {
            return;
        }
        let stride: usize = (fb_w as usize) * 4;
        let start: usize = ((y0 - *y_offset) as usize) * stride;
        let end: usize = ((y1 - *y_offset) as usize) * stride;
        let Some(rows_buf) = pixels.get_mut(start..end) else {
            return;
        };
        if x0 == 0 && x1 == fb_w {
            fill_rgba_span_32(rows_buf, rgba);
            return;
        }
        let bx0: usize = (x0 as usize) * 4;
        let bx1: usize = (x1 as usize) * 4;
        for row in rows_buf.chunks_exact_mut(stride) {
            fill_rgba_span_32(&mut row[bx0..bx1], rgba);
        }
    }

    /// Fills the entire band with solid `color` using 32-byte wide auto-vectorized stores.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `Color` - Clear color.
    pub fn clear(&mut self, color: Color) {
        let Self { pixels, .. } = self;
        fill_rgba_span_32(pixels, color.to_rgba_bytes());
    }

    /// Fills or Porter-Duff blends horizontal span `[x0, x1)` on global row `y`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Inclusive start X coordinate.
    /// - `u32` - Exclusive end X coordinate.
    /// - `u32` - Global physical Y coordinate.
    /// - `Color` - Foreground RGBA color.
    pub fn fill_span(&mut self, x0: u32, x1: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if sa == 0 || pos_y < *y_offset || pos_y >= *y_offset + *height || x0 >= x1 || x0 >= *width
        {
            return;
        }
        let end_x: u32 = x1.min(*width);
        let row_base: usize = ((pos_y - *y_offset) as usize) * (*width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = pixels.get_mut(start_byte..end_byte) else {
            return;
        };
        if sa == 255 {
            fill_rgba_span_32(
                span,
                [color.get_red(), color.get_green(), color.get_blue(), 255],
            );
            return;
        }
        let sr: u32 = color.get_red() as u32;
        let sg: u32 = color.get_green() as u32;
        let sb: u32 = color.get_blue() as u32;
        let sa_u32: u32 = sa as u32;
        let inv_a: u32 = 255 - sa_u32;
        for px in span.as_chunks_mut::<4>().0.iter_mut() {
            let dr: u32 = px[0] as u32;
            let dg: u32 = px[1] as u32;
            let db: u32 = px[2] as u32;
            let da: u32 = px[3] as u32;
            let vr: u32 = sr * sa_u32 + dr * inv_a + 128;
            let vg: u32 = sg * sa_u32 + dg * inv_a + 128;
            let vb: u32 = sb * sa_u32 + db * inv_a + 128;
            let va: u32 = da * inv_a + 128;
            px[0] = ((vr + (vr >> 8)) >> 8) as u8;
            px[1] = ((vg + (vg >> 8)) >> 8) as u8;
            px[2] = ((vb + (vb >> 8)) >> 8) as u8;
            px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
        }
    }

    /// Fills or LUT linear-light blends horizontal span `[x0, x1)` on global row `y`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Inclusive start X coordinate.
    /// - `u32` - Exclusive end X coordinate.
    /// - `u32` - Global physical Y coordinate.
    /// - `Color` - Foreground RGBA color.
    pub fn fill_span_linear(&mut self, x0: u32, x1: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        if sa == 255 {
            self.fill_span(x0, x1, pos_y, color);
            return;
        }
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if sa == 0 || pos_y < *y_offset || pos_y >= *y_offset + *height || x0 >= x1 || x0 >= *width
        {
            return;
        }
        let end_x: u32 = x1.min(*width);
        let row_base: usize = ((pos_y - *y_offset) as usize) * (*width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = pixels.get_mut(start_byte..end_byte) else {
            return;
        };
        fill_span_linear_slice(span, color);
    }

    /// Composites horizontal span `[x0, x1)` on global row `y` using precomputed bit-exact 256-entry linear-light channel LUTs.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Inclusive start X coordinate.
    /// - `u32` - Exclusive end X coordinate.
    /// - `u32` - Global physical Y coordinate.
    /// - `&[[u8; 256]; 4]` - Precomputed per-channel lookup tables.
    pub fn fill_span_linear_luts(&mut self, x0: u32, x1: u32, pos_y: u32, luts: &[[u8; 256]; 4]) {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_y < *y_offset || pos_y >= *y_offset + *height || x0 >= x1 || x0 >= *width {
            return;
        }
        let end_x: u32 = x1.min(*width);
        let row_base: usize = ((pos_y - *y_offset) as usize) * (*width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = pixels.get_mut(start_byte..end_byte) else {
            return;
        };
        fill_span_linear_luts_slice(span, luts);
    }

    /// Composites a constant-opacity horizontal shadow span `[x0, x1)` on global row `y` with L1 LUT linear light and IGN dithering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Inclusive start X coordinate.
    /// - `u32` - Exclusive end X coordinate.
    /// - `u32` - Global physical Y coordinate.
    /// - `Color` - Shadow tint RGB.
    /// - `f32` - Continuous shadow opacity in `[0.0, 1.0]`.
    pub fn blend_shadow_span_const_alpha(
        &mut self,
        x0: u32,
        x1: u32,
        pos_y: u32,
        color: Color,
        alpha_f: f32,
    ) {
        if alpha_f <= 0.0005 {
            return;
        }
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_y < *y_offset || pos_y >= *y_offset + *height || x0 >= x1 || x0 >= *width {
            return;
        }
        let end_x: u32 = x1.min(*width);
        let row_base: usize = ((pos_y - *y_offset) as usize) * (*width as usize);
        let start_byte: usize = (row_base + (x0 as usize)) * 4;
        let end_byte: usize = (row_base + (end_x as usize)) * 4;
        let Some(span) = pixels.get_mut(start_byte..end_byte) else {
            return;
        };
        let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
        let cr: u8 = color.get_red();
        let cg: u8 = color.get_green();
        let callback_fn: u8 = color.get_blue();
        let (chunks, _): (&mut [[u8; 4]], &mut [u8]) = span.as_chunks_mut::<4>();
        if alpha_val >= 0.9995 {
            let opaque: [u8; 4] = [cr, cg, callback_fn, 255];
            for px in chunks.iter_mut() {
                *px = opaque;
            }
            return;
        }
        let Some(first_px) = chunks.first().copied() else {
            return;
        };
        let inv_a: f32 = 1.0 - alpha_val;
        let sr_a: f32 = SRGB_TO_LIN_LUT[cr as usize] * alpha_val;
        let sg_a: f32 = SRGB_TO_LIN_LUT[cg as usize] * alpha_val;
        let sb_a: f32 = SRGB_TO_LIN_LUT[callback_fn as usize] * alpha_val;
        let sa_u32: u32 = (alpha_val * 255.0) as u32;
        let inv_a_u32: u32 = 255 - sa_u32;
        let mut phase_u32: u32 = x0
            .wrapping_mul(IGN_X_STEP_U32)
            .wrapping_add(pos_y.wrapping_mul(IGN_Y_STEP_U32));
        let mut prev_px: [u8; 4] = first_px;
        let dr0: f32 = SRGB_TO_LIN_LUT[first_px[0] as usize];
        let dg0: f32 = SRGB_TO_LIN_LUT[first_px[1] as usize];
        let db0: f32 = SRGB_TO_LIN_LUT[first_px[2] as usize];
        let ir0: usize = ((sr_a + dr0 * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig0: usize = ((sg_a + dg0 * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib0: usize = ((sb_a + db0 * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let mut q4_r: u16 = LIN_TO_SRGB_Q4_LUT[ir0];
        let mut q4_g: u16 = LIN_TO_SRGB_Q4_LUT[ig0];
        let mut q4_b: u16 = LIN_TO_SRGB_Q4_LUT[ib0];
        let va0: u32 = (first_px[3] as u32) * inv_a_u32 + 128;
        let mut out_a: u8 = (sa_u32 + ((va0 + (va0 >> 8)) >> 8)).min(255) as u8;
        let total_len: usize = chunks.len();
        let mut miss_count: u32 = 0;
        let mut split_idx: usize = total_len;
        for (idx, px) in chunks.iter_mut().enumerate() {
            if *px != prev_px {
                miss_count += 1;
                if miss_count >= 10 && total_len.saturating_sub(idx) >= 64 {
                    split_idx = idx;
                    break;
                }
                prev_px = *px;
                let dr: f32 = SRGB_TO_LIN_LUT[px[0] as usize];
                let dg: f32 = SRGB_TO_LIN_LUT[px[1] as usize];
                let db: f32 = SRGB_TO_LIN_LUT[px[2] as usize];
                let ir: usize = ((sr_a + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
                let ig: usize = ((sg_a + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
                let ib: usize = ((sb_a + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
                q4_r = LIN_TO_SRGB_Q4_LUT[ir];
                q4_g = LIN_TO_SRGB_Q4_LUT[ig];
                q4_b = LIN_TO_SRGB_Q4_LUT[ib];
                if px[3] == 255 {
                    out_a = 255;
                } else {
                    let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
                    out_a = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
                }
            }
            let dq: u16 = (((phase_u32 as u64).wrapping_mul(IGN_MUL_Q26) >> 54) & 15) as u16;
            phase_u32 = phase_u32.wrapping_add(IGN_X_STEP_U32);
            px[0] = ((q4_r + dq) >> 4) as u8;
            px[1] = ((q4_g + dq) >> 4) as u8;
            px[2] = ((q4_b + dq) >> 4) as u8;
            px[3] = out_a;
        }
        if split_idx < total_len {
            let tail: &mut [[u8; 4]] = &mut chunks[split_idx..];
            let same_rg: bool = cr == cg;
            let same_rb: bool = cr == callback_fn;
            let lut_r: [u16; 256] = build_shadow_q4_lut_channel(cr, alpha_val);
            if same_rg && same_rb {
                for px in tail.iter_mut() {
                    let dq: u16 =
                        (((phase_u32 as u64).wrapping_mul(IGN_MUL_Q26) >> 54) & 15) as u16;
                    phase_u32 = phase_u32.wrapping_add(IGN_X_STEP_U32);
                    px[0] = ((lut_r[px[0] as usize] + dq) >> 4) as u8;
                    px[1] = ((lut_r[px[1] as usize] + dq) >> 4) as u8;
                    px[2] = ((lut_r[px[2] as usize] + dq) >> 4) as u8;
                    if px[3] != 255 {
                        let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
                        px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
                    }
                }
            } else {
                let lut_g: [u16; 256] = if same_rg {
                    lut_r
                } else {
                    build_shadow_q4_lut_channel(cg, alpha_val)
                };
                let lut_b: [u16; 256] = if same_rb {
                    lut_r
                } else {
                    build_shadow_q4_lut_channel(callback_fn, alpha_val)
                };
                for px in tail.iter_mut() {
                    let dq: u16 =
                        (((phase_u32 as u64).wrapping_mul(IGN_MUL_Q26) >> 54) & 15) as u16;
                    phase_u32 = phase_u32.wrapping_add(IGN_X_STEP_U32);
                    px[0] = ((lut_r[px[0] as usize] + dq) >> 4) as u8;
                    px[1] = ((lut_g[px[1] as usize] + dq) >> 4) as u8;
                    px[2] = ((lut_b[px[2] as usize] + dq) >> 4) as u8;
                    if px[3] != 255 {
                        let va: u32 = (px[3] as u32) * inv_a_u32 + 128;
                        px[3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
                    }
                }
            }
        }
    }

    /// Blends a contiguous glyph alpha coverage row onto global row `dy` starting at `dx`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - Destination starting X coordinate.
    /// - `u32` - Global destination Y coordinate.
    /// - `&[u8]` - Glyph alpha coverage slice.
    /// - `Color` - Foreground text color.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of non-zero coverage pixels shaded.
    pub fn blend_glyph_row(&mut self, dx: u32, dy: u32, coverage: &[u8], color: Color) -> usize {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if color.get_alpha() == 0
            || dy < *y_offset
            || dy >= *y_offset + *height
            || dx >= *width
            || coverage.is_empty()
        {
            return 0;
        }
        let max_len: usize = ((*width - dx) as usize).min(coverage.len());
        let start_byte: usize =
            (((dy - *y_offset) as usize) * (*width as usize) + (dx as usize)) * 4;
        let end_byte: usize = start_byte + max_len * 4;
        let Some(dst_span) = pixels.get_mut(start_byte..end_byte) else {
            return 0;
        };
        blend_glyph_row_span(dst_span, &coverage[..max_len], color)
    }

    /// Blends `color` over global pixel `(x, y)` using fast integer Porter-Duff source-over.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    /// - `Color` - Foreground color.
    pub fn blend_pixel(&mut self, pos_x: u32, pos_y: u32, color: Color) {
        let sa: u8 = color.get_alpha();
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if sa == 0 || pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height {
            return;
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return;
        }
        if sa == 255 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let dst: Color = Color::new(
            pixels[offset],
            pixels[offset + 1],
            pixels[offset + 2],
            pixels[offset + 3],
        );
        let blended: Color = color.blend_over(dst);
        pixels[offset] = blended.get_red();
        pixels[offset + 1] = blended.get_green();
        pixels[offset + 2] = blended.get_blue();
        pixels[offset + 3] = blended.get_alpha();
    }

    /// Blends `color` over global pixel `(x, y)` using L1 LUT linear-light compositing with optional sub-LSB dithering.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    /// - `Color` - Foreground color.
    /// - `f32` - Normalized dither offset in `[-0.5, 0.5]`.
    pub fn blend_pixel_linear_dithered(
        &mut self,
        pos_x: u32,
        pos_y: u32,
        color: Color,
        dither: f32,
    ) {
        let sa: u8 = color.get_alpha();
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if sa == 0 || pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height {
            return;
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return;
        }
        if sa == 255 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let alpha_val: f32 = (sa as f32) * (1.0 / 255.0);
        let inv_a: f32 = 1.0 - alpha_val;
        let sr: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize];
        let sg: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize];
        let sb: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize];
        let dr: f32 = SRGB_TO_LIN_LUT[pixels[offset] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[pixels[offset + 1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[pixels[offset + 2] as usize];
        let ir: usize = ((sr * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((sg * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((sb * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let dq: i32 = (dither * 16.0) as i32 + 8;
        pixels[offset] = (((LIN_TO_SRGB_Q4_LUT[ir] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 1] = (((LIN_TO_SRGB_Q4_LUT[ig] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 2] = (((LIN_TO_SRGB_Q4_LUT[ib] as i32) + dq) >> 4).clamp(0, 255) as u8;
        let sa_u32: u32 = sa as u32;
        let va: u32 = (pixels[offset + 3] as u32) * (255 - sa_u32) + 128;
        pixels[offset + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }

    /// Blends a foreground RGB color with continuous floating-point opacity `alpha_f` onto global pixel `(x, y)` via L1 LUT linear light.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    /// - `Color` - Foreground RGB tint.
    /// - `f32` - Continuous opacity in `[0.0, 1.0]`.
    /// - `f32` - Normalized dither offset in `[-0.5, 0.5]`.
    pub fn blend_pixel_f32_dithered(
        &mut self,
        pos_x: u32,
        pos_y: u32,
        color: Color,
        alpha_f: f32,
        dither: f32,
    ) {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if alpha_f <= 0.0002 || pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height
        {
            return;
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return;
        }
        let alpha_val: f32 = alpha_f.clamp(0.0, 1.0);
        if alpha_val >= 0.9995 {
            pixels[offset] = color.get_red();
            pixels[offset + 1] = color.get_green();
            pixels[offset + 2] = color.get_blue();
            pixels[offset + 3] = 255;
            return;
        }
        let inv_a: f32 = 1.0 - alpha_val;
        let sr: f32 = SRGB_TO_LIN_LUT[color.get_red() as usize];
        let sg: f32 = SRGB_TO_LIN_LUT[color.get_green() as usize];
        let sb: f32 = SRGB_TO_LIN_LUT[color.get_blue() as usize];
        let dr: f32 = SRGB_TO_LIN_LUT[pixels[offset] as usize];
        let dg: f32 = SRGB_TO_LIN_LUT[pixels[offset + 1] as usize];
        let db: f32 = SRGB_TO_LIN_LUT[pixels[offset + 2] as usize];
        let ir: usize = ((sr * alpha_val + dr * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((sg * alpha_val + dg * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((sb * alpha_val + db * inv_a) * 4095.0).clamp(0.0, 4095.0) as usize;
        let dq: i32 = (dither * 16.0) as i32 + 8;
        pixels[offset] = (((LIN_TO_SRGB_Q4_LUT[ir] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 1] = (((LIN_TO_SRGB_Q4_LUT[ig] as i32) + dq) >> 4).clamp(0, 255) as u8;
        pixels[offset + 2] = (((LIN_TO_SRGB_Q4_LUT[ib] as i32) + dq) >> 4).clamp(0, 255) as u8;
        let sa_u32: u32 = (alpha_val * 255.0) as u32;
        let va: u32 = (pixels[offset + 3] as u32) * (255 - sa_u32) + 128;
        pixels[offset + 3] = (sa_u32 + ((va + (va >> 8)) >> 8)).min(255) as u8;
    }

    /// Reads the raw RGBA8 bytes at global pixel `(x, y)` if owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pixel band reference.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    ///
    /// # Returns
    ///
    /// - `[u8; 4]` - Pixel RGBA8 bytes (`[0, 0, 0, 0]` when out of bounds).
    #[must_use]
    pub fn get_pixel_rgba(&self, pos_x: u32, pos_y: u32) -> [u8; 4] {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height {
            return [0, 0, 0, 0];
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return [0, 0, 0, 0];
        }
        [
            pixels[offset],
            pixels[offset + 1],
            pixels[offset + 2],
            pixels[offset + 3],
        ]
    }

    /// Writes raw RGBA8 bytes directly to global pixel `(x, y)` when owned by this band.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    /// - `[u8; 4]` - Target RGBA8 pixel bytes.
    pub fn set_pixel_rgba(&mut self, pos_x: u32, pos_y: u32, rgba: [u8; 4]) {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height {
            return;
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return;
        }
        pixels[offset] = rgba[0];
        pixels[offset + 1] = rgba[1];
        pixels[offset + 2] = rgba[2];
        pixels[offset + 3] = rgba[3];
    }

    /// Blends the current rasterized pixel at `(x, y)` back toward `saved_rgba` using linear-light clip coverage `cov`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pixel band.
    /// - `u32` - X pixel coordinate.
    /// - `u32` - Global Y pixel coordinate.
    /// - `[u8; 4]` - Pre-command saved RGBA8 pixel bytes.
    /// - `f32` - Clip mask coverage in `[0.0, 1.0]` (`1.0` keeps current pixel, `0.0` restores `saved_rgba`).
    pub fn lerp_pixel_from_saved_linear(
        &mut self,
        pos_x: u32,
        pos_y: u32,
        saved_rgba: [u8; 4],
        cov: f32,
    ) {
        let Self {
            width,
            y_offset,
            height,
            pixels,
        } = self;
        if pos_x >= *width || pos_y < *y_offset || pos_y >= *y_offset + *height {
            return;
        }
        let offset: usize =
            (((pos_y - *y_offset) as usize) * (*width as usize) + (pos_x as usize)) * 4;
        if offset + 4 > pixels.len() {
            return;
        }
        let cur: [u8; 4] = [
            pixels[offset],
            pixels[offset + 1],
            pixels[offset + 2],
            pixels[offset + 3],
        ];
        if cur == saved_rgba {
            return;
        }
        let char_item: f32 = cov.clamp(0.0, 1.0);
        let inv_c: f32 = 1.0 - char_item;
        let nr: f32 = SRGB_TO_LIN_LUT[cur[0] as usize];
        let ng: f32 = SRGB_TO_LIN_LUT[cur[1] as usize];
        let nb: f32 = SRGB_TO_LIN_LUT[cur[2] as usize];
        let or: f32 = SRGB_TO_LIN_LUT[saved_rgba[0] as usize];
        let og: f32 = SRGB_TO_LIN_LUT[saved_rgba[1] as usize];
        let ob: f32 = SRGB_TO_LIN_LUT[saved_rgba[2] as usize];
        let ir: usize = ((nr * char_item + or * inv_c) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ig: usize = ((ng * char_item + og * inv_c) * 4095.0).clamp(0.0, 4095.0) as usize;
        let ib: usize = ((nb * char_item + ob * inv_c) * 4095.0).clamp(0.0, 4095.0) as usize;
        pixels[offset] = ((LIN_TO_SRGB_Q4_LUT[ir] + 8) >> 4).min(255) as u8;
        pixels[offset + 1] = ((LIN_TO_SRGB_Q4_LUT[ig] + 8) >> 4).min(255) as u8;
        pixels[offset + 2] = ((LIN_TO_SRGB_Q4_LUT[ib] + 8) >> 4).min(255) as u8;
        let na: f32 = (cur[3] as f32) * char_item + (saved_rgba[3] as f32) * inv_c;
        pixels[offset + 3] = na.round().clamp(0.0, 255.0) as u8;
    }
}

/// Damage accumulation helpers for `DamageRegion`.
impl DamageRegion {
    /// Marks the entire surface damaged.
    ///
    /// # Returns
    ///
    /// - `Self` - Full-surface damage region.
    #[must_use]
    pub fn full() -> Self {
        Self {
            full_damage: true,
            rect: None,
            rects: [Rect::default(); 8],
            rect_count: 0,
        }
    }

    /// Expands the damaged region to include `rect`, normalizing disjoint regions inline on the stack.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable damage region.
    /// - `Rect` - Newly damaged rectangle.
    pub fn add_rect(&mut self, rect: Rect) {
        let Self {
            full_damage,
            rect: bounds,
            rects,
            rect_count,
        } = self;
        if *full_damage {
            return;
        }
        let next_bounds: Rect = match *bounds {
            Some(existing) => existing.union(rect),
            None => rect,
        };
        *bounds = Some(next_bounds);
        if rect.get_width() <= 0.0 || rect.get_height() <= 0.0 {
            return;
        }
        let mut merged: Rect = rect;
        let mut count: usize = (*rect_count as usize).min(rects.len());
        let mut changed: bool = true;
        while changed {
            changed = false;
            let mut item_index: usize = 0;
            while item_index < count {
                let cur: Rect = rects[item_index];
                let touches: bool = merged.get_x() - 2.0 <= cur.right()
                    && cur.get_x() - 2.0 <= merged.right()
                    && merged.get_y() - 2.0 <= cur.bottom()
                    && cur.get_y() - 2.0 <= merged.bottom();
                let stacked_column: bool = !touches
                    && (merged.get_x() - cur.get_x()).abs() <= 4.0
                    && (merged.right() - cur.right()).abs() <= 4.0
                    && merged.get_y() - 14.0 <= cur.bottom()
                    && cur.get_y() - 14.0 <= merged.bottom();
                if touches || stacked_column {
                    merged = merged.union(cur);
                    count -= 1;
                    let mut inner_index: usize = item_index;
                    while inner_index < count {
                        rects[inner_index] = rects[inner_index + 1];
                        inner_index += 1;
                    }
                    rects[count] = Rect::default();
                    changed = true;
                } else {
                    item_index += 1;
                }
            }
        }
        if count < rects.len() {
            let mut insert_at: usize = count;
            while insert_at > 0 {
                let prev: Rect = rects[insert_at - 1];
                let goes_before: bool = merged.get_y() < prev.get_y()
                    || (merged.get_y() == prev.get_y() && merged.get_x() < prev.get_x());
                if goes_before {
                    rects[insert_at] = prev;
                    insert_at -= 1;
                } else {
                    break;
                }
            }
            rects[insert_at] = merged;
            *rect_count = (count + 1) as u8;
        } else {
            let mut candidates: [Rect; 9] = [Rect::default(); 9];
            candidates[..8].copy_from_slice(rects);
            candidates[8] = merged;
            let mut best_a: usize = 0;
            let mut best_b: usize = 1;
            let mut best_waste: f32 = f32::INFINITY;
            for alpha_val in 0..9usize {
                let area_a: f32 =
                    candidates[alpha_val].get_width() * candidates[alpha_val].get_height();
                for blue_val in (alpha_val + 1)..9usize {
                    let area_b: f32 =
                        candidates[blue_val].get_width() * candidates[blue_val].get_height();
                    let rect_bounds: Rect = candidates[alpha_val].union(candidates[blue_val]);
                    let waste: f32 =
                        (rect_bounds.get_width() * rect_bounds.get_height()) - area_a - area_b;
                    if waste < best_waste {
                        best_waste = waste;
                        best_a = alpha_val;
                        best_b = blue_val;
                    }
                }
            }
            candidates[best_a] = candidates[best_a].union(candidates[best_b]);
            let mut out_len: usize = 0;
            for (idx, item) in candidates.iter().copied().enumerate() {
                if idx == best_b {
                    continue;
                }
                let mut pos: usize = out_len;
                while pos > 0 {
                    let prev: Rect = rects[pos - 1];
                    let goes_before: bool = item.get_y() < prev.get_y()
                        || (item.get_y() == prev.get_y() && item.get_x() < prev.get_x());
                    if goes_before {
                        rects[pos] = prev;
                        pos -= 1;
                    } else {
                        break;
                    }
                }
                rects[pos] = item;
                out_len += 1;
            }
            *rect_count = out_len as u8;
        }
    }

    /// Returns viewport-clamped non-overlapping damage rectangles normalized into a stack array without heap allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Damage region.
    /// - `u32` - Surface physical width.
    /// - `u32` - Surface physical height.
    ///
    /// # Returns
    ///
    /// - `([Rect; 8], usize)` - Stack array of clamped disjoint damage rectangles and active count `0..=8`.
    #[must_use]
    pub(crate) fn normalized_rects(&self, width: u32, height: u32) -> ([Rect; 8], usize) {
        let Self {
            full_damage,
            rect: bounds,
            rects,
            rect_count,
        } = *self;
        let mut out: [Rect; 8] = [Rect::default(); 8];
        if width == 0 || height == 0 {
            return (out, 0);
        }
        let viewport: Rect = Rect::new(0.0, 0.0, width as f32, height as f32);
        if full_damage {
            out[0] = viewport;
            return (out, 1);
        }
        let Some(bound_rect) = bounds else {
            return (out, 0);
        };
        let active: usize = (rect_count as usize).min(out.len());
        if active == 0 {
            if let Some(clamped) = bound_rect.intersect(viewport)
                && clamped.get_width() > 0.0
                && clamped.get_height() > 0.0
            {
                out[0] = clamped;
                return (out, 1);
            }
            return (out, 0);
        }
        let mut out_len: usize = 0;
        for item in rects.iter().take(active) {
            if let Some(clamped) = item.intersect(viewport)
                && clamped.get_width() > 0.0
                && clamped.get_height() > 0.0
            {
                out[out_len] = clamped;
                out_len += 1;
            }
        }
        (out, out_len)
    }

    /// Returns the damaged bounding rectangle, or full viewport when `full_damage` is true.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Damage region.
    /// - `u32` - Surface width.
    /// - `u32` - Surface height.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Effective clip rect to rasterize, or `None` if undamaged.
    #[must_use]
    pub fn resolve(&self, width: u32, height: u32) -> Option<Rect> {
        if self.get_full_damage() {
            return Some(Rect::new(0.0, 0.0, width as f32, height as f32));
        }
        self.bounds_rect()
    }

    /// Returns the optional accumulated damage rectangle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Damage region.
    ///
    /// # Returns
    ///
    /// - `Option<Rect>` - Accumulated rectangle if any.
    #[must_use]
    pub fn bounds_rect(&self) -> Option<Rect> {
        let Self { rect, .. } = *self;
        rect
    }

    /// Optimizes multi-rect damage by merging low-waste adjacent pairs and promoting to full-viewport damage when covered area exceeds `full_fallback_ratio`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable damage region.
    /// - `u32` - Surface physical width in pixels.
    /// - `u32` - Surface physical height in pixels.
    /// - `f32` - Area coverage threshold in `(0.1..=1.0]` above which full-frame fallback triggers.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` if the damage region was promoted to `full_damage`.
    pub fn optimize_for_viewport(
        &mut self,
        width: u32,
        height: u32,
        full_fallback_ratio: f32,
    ) -> bool {
        if self.get_full_damage() {
            return true;
        }
        let total_area: f32 = (width as f32) * (height as f32);
        if total_area <= 0.0 {
            return false;
        }
        let threshold: f32 = full_fallback_ratio.clamp(0.1, 1.0);
        let (mut list, mut count): ([Rect; 8], usize) = self.normalized_rects(width, height);
        if count == 0 {
            return false;
        }
        let mut dirty_area: f32 = 0.0;
        for item in list.iter().take(count) {
            dirty_area += item.get_width().max(0.0) * item.get_height().max(0.0);
        }
        if dirty_area / total_area >= threshold {
            *self = Self::full();
            return true;
        }
        let mut merged_any: bool = true;
        while merged_any && count > 1 {
            merged_any = false;
            let mut best_pair: Option<(usize, usize, Rect, f32)> = None;
            for item_index in 0..count {
                let area_i: f32 =
                    list[item_index].get_width().max(0.0) * list[item_index].get_height().max(0.0);
                for inner_index in (item_index + 1)..count {
                    let area_j: f32 = list[inner_index].get_width().max(0.0)
                        * list[inner_index].get_height().max(0.0);
                    let rect_bounds: Rect = list[item_index].union(list[inner_index]);
                    let union_area: f32 =
                        rect_bounds.get_width().max(0.0) * rect_bounds.get_height().max(0.0);
                    let waste: f32 = (union_area - (area_i + area_j)).max(0.0);
                    let acceptable: bool = waste <= (area_i + area_j) * 0.25 || count > 4;
                    if acceptable {
                        let better: bool = match best_pair {
                            Some((_, _, _, best_w)) => waste < best_w,
                            None => true,
                        };
                        if better {
                            best_pair = Some((item_index, inner_index, rect_bounds, waste));
                        }
                    }
                }
            }
            if let Some((outer_index, col_index, tex_u, _)) = best_pair {
                list[outer_index] = tex_u;
                let mut entry_index: usize = col_index;
                while entry_index + 1 < count {
                    list[entry_index] = list[entry_index + 1];
                    entry_index += 1;
                }
                list[count - 1] = Rect::default();
                count -= 1;
                merged_any = true;
            }
        }
        let mut post_area: f32 = 0.0;
        let mut union_all: Rect = list[0];
        for item in list.iter().take(count) {
            post_area += item.get_width().max(0.0) * item.get_height().max(0.0);
            union_all = union_all.union(*item);
        }
        if post_area / total_area >= threshold {
            *self = Self::full();
            return true;
        }
        let Self {
            rect,
            rects,
            rect_count,
            ..
        } = self;
        *rect = Some(union_all);
        *rects = list;
        *rect_count = count as u8;
        false
    }

    /// Returns the number of active normalized disjoint damage rectangles.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Damage region reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Count of disjoint damage rectangles (`1` when `full_damage` is set).
    #[must_use]
    pub fn active_rect_count(&self) -> usize {
        if self.get_full_damage() {
            1
        } else {
            let Self { rect_count, .. } = *self;
            rect_count as usize
        }
    }

    /// Resets the damage region to clean.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable damage region.
    pub fn clear(&mut self) {
        let Self {
            full_damage,
            rect,
            rects,
            rect_count,
        } = self;
        *full_damage = false;
        *rect = None;
        *rects = [Rect::default(); 8];
        *rect_count = 0;
    }
}
