use super::*;

/// Conversion helpers for `DecodedRgbaImage`.
impl DecodedRgbaImage {
    /// Converts this decoded RGBA8 image into an `ImageBuffer`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Decoded RGBA8 image.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Ready RGBA8 image buffer.
    #[must_use]
    pub fn into_image_buffer(self) -> ImageBuffer {
        let Self {
            width,
            height,
            pixels,
            ..
        } = self;
        ImageBuffer::new(width, height, pixels)
    }
}

/// Tonemapping and pixel lookup helpers for `DecodedHdrImage`.
impl DecodedHdrImage {
    /// Converts this linear HDR RGBA32F image to 8-bit sRGB RGBA8 using simple Reinhard exposure tone mapping.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Source linear HDR image.
    /// - `f32` - Linear exposure multiplier (`1.0` for neutral exposure).
    ///
    /// # Returns
    ///
    /// - `DecodedRgbaImage` - Tone-mapped RGBA8 image.
    #[must_use]
    pub fn to_tonemapped_rgba8(&self, exposure: f32) -> DecodedRgbaImage {
        let width: u32 = self.get_width();
        let height: u32 = self.get_height();
        let src: &[f32] = self.get_pixels().as_slice();
        let pixel_count: usize = (width as usize).saturating_mul(height as usize);
        let mut rgba: Vec<u8> = Vec::with_capacity(pixel_count.saturating_mul(4));
        let gain: f32 = exposure.max(0.0);
        for pixel_idx in 0..pixel_count {
            let base: usize = pixel_idx * 4;
            let red_lin: f32 = (src[base].max(0.0) * gain).min(1e6);
            let green_lin: f32 = (src[base + 1].max(0.0) * gain).min(1e6);
            let blue_lin: f32 = (src[base + 2].max(0.0) * gain).min(1e6);
            let alpha_lin: f32 = src[base + 3].clamp(0.0, 1.0);
            let red_tm: f32 = red_lin / (1.0 + red_lin);
            let green_tm: f32 = green_lin / (1.0 + green_lin);
            let blue_tm: f32 = blue_lin / (1.0 + blue_lin);
            rgba.push((red_tm.powf(1.0 / 2.2).clamp(0.0, 1.0) * 255.0).round() as u8);
            rgba.push((green_tm.powf(1.0 / 2.2).clamp(0.0, 1.0) * 255.0).round() as u8);
            rgba.push((blue_tm.powf(1.0 / 2.2).clamp(0.0, 1.0) * 255.0).round() as u8);
            rgba.push((alpha_lin * 255.0).round() as u8);
        }
        DecodedRgbaImage {
            width,
            height,
            pixels: rgba,
            format: self.get_format(),
        }
    }
}

/// Bitstream reading helpers for `DeflateBitReader`.
impl<'a> DeflateBitReader<'a> {
    /// Creates a new `DeflateBitReader` positioned at the start of `data`.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Compressed RFC 1951 byte stream.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized bit reader.
    #[must_use]
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            byte_pos: 0,
            bit_buf: 0,
            bit_count: 0,
        }
    }

    /// Ensures at least `needed` bits are buffered in `bit_buf`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bit reader.
    /// - `u8` - Minimum required bit count (`<= 56`).
    pub(crate) fn fill_bits(&mut self, needed: u8) {
        let Self {
            data,
            byte_pos,
            bit_buf,
            bit_count,
        } = self;
        while *bit_count < needed && *byte_pos < data.len() {
            let next_byte: u64 = u64::from(data[*byte_pos]);
            *bit_buf |= next_byte << *bit_count;
            *byte_pos += 1;
            *bit_count += 8;
        }
    }

    /// Reads `count` LSB-first bits as a `u32`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bit reader.
    /// - `u8` - Number of bits to read (`0..=24`).
    ///
    /// # Returns
    ///
    /// - `Result<u32, String>` - Decoded bit field or truncation error.
    pub(crate) fn read_bits(&mut self, count: u8) -> Result<u32, String> {
        if count == 0 {
            return Ok(0);
        }
        self.fill_bits(count);
        let Self {
            bit_buf, bit_count, ..
        } = self;
        if *bit_count < count {
            return Err(ERR_DEFLATE_INVALID.to_string());
        }
        let mask: u64 = (1u64 << count) - 1;
        let value: u32 = (*bit_buf & mask) as u32;
        *bit_buf >>= count;
        *bit_count -= count;
        Ok(value)
    }

    /// Discards remaining partial bits in the current byte to align on a byte boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bit reader.
    pub(crate) fn align_to_byte(&mut self) {
        let Self {
            bit_buf, bit_count, ..
        } = self;
        let discard: u8 = *bit_count & 7;
        if discard > 0 {
            *bit_buf >>= discard;
            *bit_count -= discard;
        }
    }

    /// Reads one full aligned byte, consuming buffered bytes before reading from `data`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable bit reader.
    ///
    /// # Returns
    ///
    /// - `Result<u8, String>` - Next byte or truncation error.
    pub(crate) fn read_aligned_byte(&mut self) -> Result<u8, String> {
        let Self {
            data,
            byte_pos,
            bit_buf,
            bit_count,
        } = self;
        if *bit_count >= 8 {
            let value: u8 = (*bit_buf & 0xFF) as u8;
            *bit_buf >>= 8;
            *bit_count -= 8;
            return Ok(value);
        }
        if *byte_pos >= data.len() {
            return Err(ERR_DEFLATE_INVALID.to_string());
        }
        let value: u8 = data[*byte_pos];
        *byte_pos += 1;
        Ok(value)
    }

    /// Returns the effective byte index after accounting for buffered whole unread bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bit reader reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Consumed byte position inside `data`.
    #[must_use]
    pub(crate) fn consumed_bytes(&self) -> usize {
        let Self {
            byte_pos,
            bit_count,
            ..
        } = self;
        let unread_whole: usize = (*bit_count as usize) / 8;
        byte_pos.saturating_sub(unread_whole)
    }
}

/// Canonical Huffman construction and symbol decoding for `DeflateHuffmanTable`.
impl DeflateHuffmanTable {
    /// Constructs a canonical DEFLATE Huffman table from symbol code lengths.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Code length in bits for each symbol (`0` = unused, `1..=15` = active).
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Validated Huffman table or error.
    pub(crate) fn from_code_lengths(lengths: &[u8]) -> Result<Self, String> {
        let mut counts: [u16; 16] = [0u16; 16];
        let mut max_bits: u8 = 0;
        for &bit_len in lengths.iter() {
            if bit_len > 15 {
                return Err(ERR_DEFLATE_HUFFMAN.to_string());
            }
            if bit_len > 0 {
                counts[bit_len as usize] = counts[bit_len as usize].saturating_add(1);
                if bit_len > max_bits {
                    max_bits = bit_len;
                }
            }
        }
        let mut total_symbols: usize = 0;
        for &count_val in counts.iter().skip(1) {
            total_symbols += count_val as usize;
        }
        if total_symbols == 0 {
            return Ok(Self {
                counts,
                symbols: Vec::new(),
                max_bits: 0,
            });
        }
        let mut left: i32 = 1;
        for &count_val in counts.iter().skip(1) {
            left <<= 1;
            left -= i32::from(count_val);
            if left < 0 {
                return Err(ERR_DEFLATE_HUFFMAN.to_string());
            }
        }
        let mut offsets: [usize; 16] = [0usize; 16];
        let mut running: usize = 0;
        for bit_len in 1..=15usize {
            offsets[bit_len] = running;
            running += counts[bit_len] as usize;
        }
        let mut symbols: Vec<u16> = vec![0u16; total_symbols];
        for (symbol_idx, &bit_len) in lengths.iter().enumerate() {
            if bit_len > 0 {
                let slot: usize = offsets[bit_len as usize];
                symbols[slot] = symbol_idx as u16;
                offsets[bit_len as usize] += 1;
            }
        }
        Ok(Self {
            counts,
            symbols,
            max_bits,
        })
    }

    /// Decodes a single canonical Huffman symbol from `reader`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Huffman table reference.
    /// - `&mut DeflateBitReader<'_>` - Active DEFLATE bitstream reader.
    ///
    /// # Returns
    ///
    /// - `Result<u16, String>` - Decoded symbol value or bitstream error.
    pub(crate) fn decode(&self, reader: &mut DeflateBitReader<'_>) -> Result<u16, String> {
        let Self {
            counts,
            symbols,
            max_bits,
        } = self;
        if *max_bits == 0 {
            return Err(ERR_DEFLATE_HUFFMAN.to_string());
        }
        let mut code: i32 = 0;
        let mut first: i32 = 0;
        let mut index: usize = 0;
        for &raw_count in counts.iter().take((*max_bits as usize) + 1).skip(1) {
            let bit: i32 = reader.read_bits(1)? as i32;
            code |= bit;
            let count: i32 = i32::from(raw_count);
            if code - count < first {
                let sym_idx: usize = index + (code - first) as usize;
                return symbols
                    .get(sym_idx)
                    .copied()
                    .ok_or_else(|| ERR_DEFLATE_HUFFMAN.to_string());
            }
            index += count as usize;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(ERR_DEFLATE_HUFFMAN.to_string())
    }
}

/// Canonical MSB-first Huffman helpers for `JpegHuffmanTable`.
impl JpegHuffmanTable {
    /// Builds a JPEG Huffman decoding table from DHT `counts` and `values`.
    ///
    /// # Arguments
    ///
    /// - `[u8; 16]` - Code count for lengths `1..=16`.
    /// - `Vec<u8>` - Ordered symbol bytes.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated JPEG Huffman decoding table.
    #[must_use]
    pub(crate) fn from_dht(counts: [u8; 16], values: Vec<u8>) -> Self {
        let mut max_code: [i32; 17] = [-1i32; 17];
        let mut val_offset: [i32; 17] = [0i32; 17];
        let mut code: i32 = 0;
        let mut val_idx: i32 = 0;
        for bit_len in 1..=16usize {
            let count: i32 = i32::from(counts[bit_len - 1]);
            if count > 0 {
                val_offset[bit_len] = val_idx - code;
                val_idx += count;
                code += count;
                max_code[bit_len] = code - 1;
            }
            code <<= 1;
        }
        Self {
            max_code,
            val_offset,
            values,
            valid: true,
        }
    }

    /// Decodes a single JPEG Huffman symbol from `reader`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - JPEG Huffman table reference.
    /// - `&mut JpegBitReader<'_>` - Active JPEG entropy reader.
    ///
    /// # Returns
    ///
    /// - `Result<u8, String>` - Decoded symbol byte or bitstream error.
    pub(crate) fn decode(&self, reader: &mut JpegBitReader<'_>) -> Result<u8, String> {
        let Self {
            max_code,
            val_offset,
            values,
            valid,
            ..
        } = self;
        if !*valid {
            return Err(ERR_JPEG_INVALID.to_string());
        }
        let mut code: i32 = 0;
        for bit_len in 1..=16usize {
            let bit: i32 = reader.read_bit()? as i32;
            code = (code << 1) | bit;
            if max_code[bit_len] >= 0 && code <= max_code[bit_len] {
                let idx: i32 = code + val_offset[bit_len];
                if idx < 0 || (idx as usize) >= values.len() {
                    return Err(ERR_JPEG_INVALID.to_string());
                }
                return Ok(values[idx as usize]);
            }
        }
        Err(ERR_JPEG_INVALID.to_string())
    }
}

/// Canonical JPEG Huffman encoder table construction for `JpegHuffmanEncodeTable`.
impl JpegHuffmanEncodeTable {
    /// Builds an encoding lookup table from Annex K `bits` counts and `values`.
    ///
    /// # Arguments
    ///
    /// - `&[u8; 16]` - Code counts for bit lengths `1..=16`.
    /// - `&[u8]` - Canonical symbol sequence.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated encoding lookup table.
    #[must_use]
    pub(crate) fn from_spec(bits: &[u8; 16], values: &[u8]) -> Self {
        let mut codes: [u16; 256] = [0u16; 256];
        let mut lengths: [u8; 256] = [0u8; 256];
        let mut code: u32 = 0;
        let mut val_cursor: usize = 0;
        for bit_len in 1..=16usize {
            let count: usize = bits[bit_len - 1] as usize;
            for _ in 0..count {
                if val_cursor < values.len() {
                    let sym: usize = values[val_cursor] as usize;
                    codes[sym] = code as u16;
                    lengths[sym] = bit_len as u8;
                    val_cursor += 1;
                }
                code += 1;
            }
            code <<= 1;
        }
        Self { codes, lengths }
    }
}

/// MSB-first JPEG entropy bitstream reader methods for `JpegBitReader`.
impl<'a> JpegBitReader<'a> {
    /// Creates a new `JpegBitReader` starting at offset `start_pos` in `data`.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Full JPEG byte slice.
    /// - `usize` - Start of entropy-coded scan segment.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized JPEG entropy reader.
    #[must_use]
    pub(crate) fn new(data: &'a [u8], start_pos: usize) -> Self {
        Self {
            data,
            pos: start_pos,
            bit_buf: 0,
            bit_count: 0,
        }
    }

    /// Reads the next stuffed entropy byte, collapsing `0xFF 0x00` to `0xFF` and halting cleanly on markers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit reader.
    ///
    /// # Returns
    ///
    /// - `Result<u8, String>` - Next entropy data byte.
    fn next_entropy_byte(&mut self) -> Result<u8, String> {
        let Self { data, pos, .. } = self;
        if *pos >= data.len() {
            return Ok(0);
        }
        let byte_val: u8 = data[*pos];
        *pos += 1;
        if byte_val == 0xFF {
            if *pos < data.len() {
                let next_val: u8 = data[*pos];
                if next_val == 0x00 {
                    *pos += 1;
                    return Ok(0xFF);
                }
                *pos -= 1;
                return Ok(0);
            }
            return Ok(0);
        }
        Ok(byte_val)
    }

    /// Reads a single MSB-first bit from the entropy stream.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit reader.
    ///
    /// # Returns
    ///
    /// - `Result<u32, String>` - Next bit (`0` or `1`).
    pub(crate) fn read_bit(&mut self) -> Result<u32, String> {
        let Self {
            bit_buf, bit_count, ..
        } = self;
        if *bit_count == 0 {
            let next_byte: u8 = self.next_entropy_byte()?;
            let Self {
                bit_buf: buf_ref,
                bit_count: cnt_ref,
                ..
            } = self;
            *buf_ref = u32::from(next_byte) << 24;
            *cnt_ref = 8;
            let bit: u32 = (*buf_ref >> 31) & 1;
            *buf_ref <<= 1;
            *cnt_ref -= 1;
            return Ok(bit);
        }
        let bit: u32 = (*bit_buf >> 31) & 1;
        *bit_buf <<= 1;
        *bit_count -= 1;
        Ok(bit)
    }

    /// Reads `count` MSB-first bits as an unsigned integer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit reader.
    /// - `u8` - Number of bits to read (`0..=16`).
    ///
    /// # Returns
    ///
    /// - `Result<u32, String>` - Decoded bit field.
    pub(crate) fn read_bits(&mut self, count: u8) -> Result<u32, String> {
        let mut value: u32 = 0;
        for _ in 0..count {
            let bit: u32 = self.read_bit()?;
            value = (value << 1) | bit;
        }
        Ok(value)
    }

    /// Reads a signed JPEG magnitude-coded value of `bits` length.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit reader.
    /// - `u8` - Category bit count (`0..=15`).
    ///
    /// # Returns
    ///
    /// - `Result<i32, String>` - Sign-extended coefficient value.
    pub(crate) fn receive_extend(&mut self, bits: u8) -> Result<i32, String> {
        if bits == 0 {
            return Ok(0);
        }
        let raw: i32 = self.read_bits(bits)? as i32;
        let threshold: i32 = 1 << (bits - 1);
        if raw < threshold {
            Ok(raw + ((-1i32) << bits) + 1)
        } else {
            Ok(raw)
        }
    }

    /// Resets the bit buffer and skips an optional JPEG restart marker (`0xFF 0xD0..=0xD7`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit reader.
    pub(crate) fn consume_restart_marker(&mut self) {
        let Self {
            data,
            pos,
            bit_buf,
            bit_count,
        } = self;
        *bit_buf = 0;
        *bit_count = 0;
        while *pos < data.len() && data[*pos] == 0xFF {
            if *pos + 1 < data.len() && (0xD0..=0xD7).contains(&data[*pos + 1]) {
                *pos += 2;
                break;
            }
            if *pos + 1 < data.len() && data[*pos + 1] == 0xFF {
                *pos += 1;
            } else {
                break;
            }
        }
    }
}

/// MSB-first JPEG entropy writer helpers for `JpegBitWriter`.
impl JpegBitWriter {
    /// Writes the lowest `bit_len` bits of `bits` in MSB-first order with `0xFF 0x00` stuffing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit writer.
    /// - `u32` - Source bit pattern.
    /// - `u8` - Number of bits to write (`0..=16`).
    pub(crate) fn write_bits(&mut self, bits: u32, bit_len: u8) {
        if bit_len == 0 {
            return;
        }
        let Self {
            out,
            bit_buf,
            bit_count,
        } = self;
        let mask: u32 = (1u32 << bit_len) - 1;
        *bit_buf = (*bit_buf << bit_len) | (bits & mask);
        *bit_count += bit_len;
        while *bit_count >= 8 {
            *bit_count -= 8;
            let byte_val: u8 = ((*bit_buf >> *bit_count) & 0xFF) as u8;
            out.push(byte_val);
            if byte_val == 0xFF {
                out.push(0x00);
            }
        }
    }

    /// Pads any trailing partial byte with 1-bits and flushes it to `out`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable JPEG bit writer.
    pub(crate) fn flush_ones(&mut self) {
        let Self { bit_count, .. } = self;
        let rem: u8 = *bit_count;
        if rem > 0 {
            let pad: u8 = 8 - rem;
            self.write_bits((1u32 << pad) - 1, pad);
        }
    }
}

/// Static associated API wrappers on `DecodedRgbaImage`.
impl DecodedRgbaImage {
    /// Decodes a standard or URL-safe Base64 ASCII string into raw bytes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Base64-encoded ASCII text (whitespace ignored).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Decoded byte vector or validation error.
    pub fn decode_base64(input: &str) -> Result<Vec<u8>, String> {
        decode_base64(input)
    }

    /// Computes the IEEE 802.3 CRC-32 checksum used by PNG chunks and gzip trailers.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Input byte slice.
    ///
    /// # Returns
    ///
    /// - `u32` - Computed CRC-32 digest.
    #[must_use]
    pub fn compute_crc32(data: &[u8]) -> u32 {
        compute_crc32(data)
    }

    /// Builds a 256-entry IEC 61966-2-1 sRGB-to-linear lookup table for gamma-correct image resampling.
    ///
    /// # Returns
    ///
    /// - `[f64; 256]` - Linear-light intensity table for all 8-bit sRGB channel values.
    #[must_use]
    pub fn build_srgb_to_linear_lut() -> [f64; 256] {
        build_srgb_to_linear_lut()
    }

    /// Encodes a linear-light channel value in `[0.0, 1.0]` back into an 8-bit IEC 61966-2-1 sRGB byte.
    ///
    /// # Arguments
    ///
    /// - `f64` - Linear-light intensity value.
    ///
    /// # Returns
    ///
    /// - `u8` - Quantized sRGB channel byte in `0..=255`.
    #[must_use]
    pub fn linear_f64_to_srgb_u8(linear: f64) -> u8 {
        linear_f64_to_srgb_u8(linear)
    }

    /// Resizes an RGBA8 pixel buffer using separable 2-pass linear-light premultiplied Lanczos-3 resampling.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Source RGBA8 pixel bytes (`src_w * src_h * 4`).
    /// - `u32` - Source image width in pixels.
    /// - `u32` - Source image height in pixels.
    /// - `u32` - Target image width in pixels.
    /// - `u32` - Target image height in pixels.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Resampled RGBA8 pixel buffer (`dst_w * dst_h * 4`).
    #[must_use]
    pub fn resize_rgba_lanczos3(
        src_pixels: &[u8],
        src_w: u32,
        src_h: u32,
        dst_w: u32,
        dst_h: u32,
    ) -> Vec<u8> {
        resize_rgba_lanczos3(src_pixels, src_w, src_h, dst_w, dst_h)
    }

    /// Decodes a complete PNG byte stream (IHDR/PLTE/tRNS/IDAT/IEND, filters 0..4, 1/2/4/8/16-bit, Adam7) into RGBA8.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.png` file bytes.
    ///
    /// # Returns
    ///
    /// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse/decompression error.
    pub fn decode_png_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
        decode_png_rgba(bytes)
    }

    /// Encodes an RGBA8 image into a spec-compliant PNG byte vector using uncompressed zlib blocks.
    ///
    /// # Arguments
    ///
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Encoded PNG bytes or validation error.
    pub fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
        encode_png_rgba(width, height, rgba)
    }

    /// Decodes a Baseline Sequential JPEG (`SOF0`) byte stream into packed RGBA8 pixels.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.jpg` / `.jpeg` file bytes.
    ///
    /// # Returns
    ///
    /// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse error.
    pub fn decode_jpeg_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
        decode_jpeg_rgba(bytes)
    }

    /// Encodes an RGBA8 image into a spec-compliant 4:4:4 Baseline Sequential JPEG (`SOF0`) byte vector.
    ///
    /// # Arguments
    ///
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
    /// - `u8` - Quality level (`1..=100`, e.g. `90`).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Encoded JPEG bytes or validation error.
    pub fn encode_jpeg_rgba(
        width: u32,
        height: u32,
        rgba: &[u8],
        quality: u8,
    ) -> Result<Vec<u8>, String> {
        encode_jpeg_rgba(width, height, rgba, quality)
    }

    /// Decodes a Google WebP Lossless (`RIFF`/`WEBP`/`VP8L`) byte stream into packed RGBA8 pixels.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.webp` file bytes.
    ///
    /// # Returns
    ///
    /// - `Result<DecodedRgbaImage, String>` - Decoded RGBA8 image or parse error.
    pub fn decode_webp_rgba(bytes: &[u8]) -> Result<DecodedRgbaImage, String> {
        decode_webp_rgba(bytes)
    }

    /// Encodes an RGBA8 image into a spec-compliant Google WebP Lossless (`RIFF`/`WEBP`/`VP8L`) byte vector.
    ///
    /// # Arguments
    ///
    /// - `u32` - Image width in pixels.
    /// - `u32` - Image height in pixels.
    /// - `&[u8]` - Packed RGBA8 pixels (`width * height * 4` bytes).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Encoded WebP file bytes or validation error.
    pub fn encode_webp_lossless_rgba(
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<Vec<u8>, String> {
        encode_webp_lossless_rgba(width, height, rgba)
    }
}

/// Extended static associated API wrappers on `DecodedRgbaImage`.
impl DecodedRgbaImage {
    /// Decompresses a raw RFC 1951 DEFLATE byte stream.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw DEFLATE bitstream.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Decompressed bytes or error.
    pub fn inflate_deflate_raw(input: &[u8]) -> Result<Vec<u8>, String> {
        inflate_deflate_raw(input)
    }

    /// Converts a single-precision `f32` into an IEEE 754 binary16 half-float bit pattern.
    ///
    /// # Arguments
    ///
    /// - `f32` - Source single-precision value.
    ///
    /// # Returns
    ///
    /// - `u16` - Rounded 16-bit half-float bit pattern.
    #[must_use]
    pub fn f32_to_f16_bits(value: f32) -> u16 {
        f32_to_f16_bits(value)
    }
}
