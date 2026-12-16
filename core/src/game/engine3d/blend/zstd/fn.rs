use super::*;

/// Reads a little-endian `u32` at `offset` from `bytes`.
///
/// # Arguments
///
/// - `&[u8]` - Input byte slice.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Result<u32, String>` - Decoded 32-bit unsigned integer or truncation error.
fn zstd_read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, String> {
    if offset.saturating_add(4) > bytes.len() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    Ok(u32::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ]))
}

/// Reads `count` forward LSB-first bits from `data` starting at global bit position `bit_pos`.
///
/// # Arguments
///
/// - `&[u8]` - Source byte buffer.
/// - `usize` - Starting bit index from bit 0 of byte 0.
/// - `usize` - Number of bits to read (`0..=24`).
///
/// # Returns
///
/// - `Result<u32, String>` - Read integer value or truncation error.
fn zstd_read_fwd_bits(data: &[u8], bit_pos: usize, count: usize) -> Result<u32, String> {
    if count == 0 {
        return Ok(0);
    }
    let end_byte: usize = (bit_pos + count).div_ceil(8);
    if end_byte > data.len() {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let mut acc: u32 = 0;
    for idx in 0..count {
        let pos: usize = bit_pos + idx;
        let bit: u32 = u32::from((data[pos >> 3] >> (pos & 7)) & 1);
        acc |= bit << idx;
    }
    Ok(acc)
}

/// Parses an RFC 8878 Zstandard frame header immediately following the 4-byte frame magic.
///
/// # Arguments
///
/// - `&[u8]` - Slice starting at the `Frame_Header_Descriptor` byte.
///
/// # Returns
///
/// - `Result<ZstdFrameHeader, String>` - Parsed header metadata or error.
fn parse_zstd_frame_header(bytes: &[u8]) -> Result<ZstdFrameHeader, String> {
    if bytes.is_empty() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    let fhd: u8 = bytes[0];
    if (fhd & 0x08) != 0 {
        return Err(ERR_BLEND_ZSTD_HEADER.to_string());
    }
    let dict_id_flag: u8 = fhd & 0x03;
    let has_checksum: bool = (fhd & 0x04) != 0;
    let single_segment: bool = (fhd & 0x20) != 0;
    let fcs_flag: u8 = (fhd >> 6) & 0x03;
    let mut cursor: usize = 1;
    let mut window_size: usize = 0;
    if !single_segment {
        if cursor >= bytes.len() {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        let wd: u8 = bytes[cursor];
        cursor += 1;
        let exponent: u32 = u32::from(wd >> 3);
        let mantissa: u64 = u64::from(wd & 0x07);
        let window_log: u32 = 10 + exponent;
        if window_log > 31 {
            return Err(ERR_BLEND_ZSTD_HEADER.to_string());
        }
        let window_base: u64 = 1u64 << window_log;
        let window_add: u64 = (window_base >> 3).saturating_mul(mantissa);
        let computed: u64 = window_base.saturating_add(window_add);
        window_size = (computed as usize).min(ZSTD_MAX_WINDOW_SIZE);
    }
    let dict_bytes: usize = match dict_id_flag {
        0 => 0,
        1 => 1,
        2 => 2,
        _ => 4,
    };
    if dict_bytes > 0 {
        return Err(ERR_BLEND_ZSTD_HEADER.to_string());
    }
    let frame_content_size: Option<u64> = match (fcs_flag, single_segment) {
        (0, false) => None,
        (0, true) => {
            if cursor >= bytes.len() {
                return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
            }
            let val: u64 = u64::from(bytes[cursor]);
            cursor += 1;
            Some(val)
        }
        (1, _) => {
            if cursor + 2 > bytes.len() {
                return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
            }
            let val: u64 = u64::from(u16::from_le_bytes([bytes[cursor], bytes[cursor + 1]])) + 256;
            cursor += 2;
            Some(val)
        }
        (2, _) => {
            let val: u64 = u64::from(zstd_read_u32_le(bytes, cursor)?);
            cursor += 4;
            Some(val)
        }
        _ => {
            if cursor + 8 > bytes.len() {
                return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
            }
            let val: u64 = u64::from_le_bytes([
                bytes[cursor],
                bytes[cursor + 1],
                bytes[cursor + 2],
                bytes[cursor + 3],
                bytes[cursor + 4],
                bytes[cursor + 5],
                bytes[cursor + 6],
                bytes[cursor + 7],
            ]);
            cursor += 8;
            Some(val)
        }
    };
    if single_segment {
        let declared: u64 = frame_content_size.unwrap_or(0);
        if declared > ZSTD_MAX_OUTPUT_SIZE as u64 {
            return Err(ERR_BLEND_ZSTD_SIZE.to_string());
        }
        window_size = (declared as usize).min(ZSTD_MAX_WINDOW_SIZE);
    }
    Ok(ZstdFrameHeader {
        window_size,
        frame_content_size,
        has_checksum,
        header_bytes: cursor,
    })
}

/// Decodes a custom RFC 8878 FSE normalized distribution header (`NCount`) and returns the table and byte length consumed.
///
/// # Arguments
///
/// - `&[u8]` - Input slice starting at the FSE distribution header.
/// - `usize` - Maximum valid symbol index allowed for this table.
/// - `u8` - Maximum permitted accuracy log.
///
/// # Returns
///
/// - `Result<(ZstdFseTable, usize), String>` - Decoded FSE table and number of bytes consumed.
fn decode_zstd_fse_table(
    data: &[u8],
    max_symbol: usize,
    max_log: u8,
) -> Result<(ZstdFseTable, usize), String> {
    if data.is_empty() {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let accuracy_log: u8 = (data[0] & 0x0f) + 5;
    if accuracy_log > max_log {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let mut bit_pos: usize = 4;
    let mut remaining: i32 = (1i32 << u32::from(accuracy_log)) + 1;
    let mut threshold: i32 = 1i32 << u32::from(accuracy_log);
    let mut bit_count: usize = usize::from(accuracy_log) + 1;
    let mut probs: Vec<i16> = vec![0i16; max_symbol + 1];
    let mut symbol: usize = 0;
    let mut previous_zero: bool = false;
    while remaining > 1 && symbol <= max_symbol {
        if previous_zero {
            let mut repeat: usize = 0;
            loop {
                let flag: u32 = zstd_read_fwd_bits(data, bit_pos, 2)?;
                bit_pos += 2;
                repeat += flag as usize;
                if flag != 3 {
                    break;
                }
            }
            symbol = symbol.saturating_add(repeat);
            if symbol > max_symbol {
                return Err(ERR_BLEND_ZSTD_FSE.to_string());
            }
        }
        let max_val: i32 = (2 * threshold - 1) - remaining;
        let small: i32 = zstd_read_fwd_bits(data, bit_pos, bit_count - 1)? as i32;
        let val: i32 = if small < max_val {
            bit_pos += bit_count - 1;
            small
        } else {
            let large: i32 = zstd_read_fwd_bits(data, bit_pos, bit_count)? as i32;
            bit_pos += bit_count;
            if large >= threshold {
                large - max_val
            } else {
                large
            }
        };
        let prob: i32 = val - 1;
        let consumed_weight: i32 = if prob == -1 { 1 } else { prob };
        if consumed_weight > remaining {
            return Err(ERR_BLEND_ZSTD_FSE.to_string());
        }
        remaining -= consumed_weight;
        probs[symbol] = prob as i16;
        previous_zero = prob == 0;
        symbol += 1;
        while remaining < threshold && bit_count > 1 {
            bit_count -= 1;
            threshold >>= 1;
        }
    }
    if remaining != 1 {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    probs.truncate(symbol);
    let bytes_used: usize = bit_pos.div_ceil(8);
    if bytes_used > data.len() {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let table: ZstdFseTable = ZstdFseTable::from_distribution(&probs, accuracy_log)?;
    Ok((table, bytes_used))
}

/// Builds a canonical Zstandard Huffman table from decoded symbol weights (`weights[0..count]`).
///
/// # Arguments
///
/// - `&[u8]` - Decoded weights for symbols `0..N-1` (the final symbol weight is inferred per RFC 8878 §4.2.2).
///
/// # Returns
///
/// - `Result<ZstdHuffmanTable, String>` - Flat lookup Huffman decoding table or error.
fn build_zstd_huffman_table(weights_in: &[u8]) -> Result<ZstdHuffmanTable, String> {
    if weights_in.is_empty() || weights_in.len() >= ZSTD_HUFFMAN_MAX_SYMBOLS {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let mut weight_sum: u32 = 0;
    for &w in weights_in.iter() {
        if w > ZSTD_HUFFMAN_MAX_BITS {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        if w > 0 {
            weight_sum = weight_sum.saturating_add(1u32 << u32::from(w - 1));
        }
    }
    if weight_sum == 0 {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let max_bits: u8 = (32u32.saturating_sub(weight_sum.leading_zeros())) as u8;
    if max_bits == 0 || max_bits > ZSTD_HUFFMAN_MAX_BITS {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let total_weight: u32 = 1u32 << u32::from(max_bits);
    let left_over: u32 = total_weight.saturating_sub(weight_sum);
    if left_over == 0 || !left_over.is_power_of_two() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let last_weight: u8 = (left_over.trailing_zeros() as u8) + 1;
    if last_weight > ZSTD_HUFFMAN_MAX_BITS {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let mut weights: Vec<u8> = Vec::with_capacity(weights_in.len() + 1);
    weights.extend_from_slice(weights_in);
    weights.push(last_weight);
    let mut rank_count: [usize; 13] = [0usize; 13];
    for &w in weights.iter() {
        if w > 0 {
            rank_count[usize::from(w)] += 1;
        }
    }
    let table_size: usize = 1usize << usize::from(max_bits);
    let mut rank_idx: [usize; 13] = [0usize; 13];
    let mut cursor: usize = 0;
    for w in 1..=usize::from(max_bits) {
        rank_idx[w] = cursor;
        cursor += rank_count[w] << (w - 1);
    }
    if cursor != table_size {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let mut entries: Vec<ZstdHuffmanEntry> = vec![ZstdHuffmanEntry::default(); table_size];
    for (sym, &w) in weights.iter().enumerate() {
        if w == 0 {
            continue;
        }
        let w_usize: usize = usize::from(w);
        let span: usize = 1usize << (w_usize - 1);
        let num_bits: u8 = max_bits + 1 - w;
        let start: usize = rank_idx[w_usize];
        let entry: ZstdHuffmanEntry = ZstdHuffmanEntry::new(sym as u8, num_bits);
        for slot in entries[start..(start + span)].iter_mut() {
            *slot = entry;
        }
        rank_idx[w_usize] = start + span;
    }
    Ok(ZstdHuffmanTable { max_bits, entries })
}

/// Decodes a Zstandard Huffman tree description (FSE-compressed or direct 4-bit weights).
///
/// # Arguments
///
/// - `&[u8]` - Slice starting at the Huffman tree header byte.
///
/// # Returns
///
/// - `Result<(ZstdHuffmanTable, usize), String>` - Decoded Huffman table and consumed byte count.
fn decode_zstd_huffman_tree(data: &[u8]) -> Result<(ZstdHuffmanTable, usize), String> {
    if data.is_empty() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let header_byte: u8 = data[0];
    if header_byte >= 128 {
        let num_weights: usize = usize::from(header_byte - 127);
        let payload_bytes: usize = num_weights.div_ceil(2);
        if 1 + payload_bytes > data.len() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        let mut weights: Vec<u8> = Vec::with_capacity(num_weights);
        for idx in 0..num_weights {
            let b: u8 = data[1 + (idx >> 1)];
            let w: u8 = if (idx & 1) == 0 { b >> 4 } else { b & 0x0f };
            weights.push(w);
        }
        let table: ZstdHuffmanTable = build_zstd_huffman_table(&weights)?;
        return Ok((table, 1 + payload_bytes));
    }
    let compressed_size: usize = usize::from(header_byte);
    if compressed_size < 2 || 1 + compressed_size > data.len() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let section: &[u8] = &data[1..(1 + compressed_size)];
    let (fse_table, fse_header_len): (ZstdFseTable, usize) =
        decode_zstd_fse_table(section, 12, ZSTD_FSE_MAX_LOG_HUFFMAN)?;
    if fse_header_len >= section.len() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let mut reader: ZstdReverseBitReader<'_> =
        ZstdReverseBitReader::new(&section[fse_header_len..])?;
    let log: u8 = fse_table.get_accuracy_log();
    let entries: &[ZstdFseEntry] = fse_table.get_entries();
    let mut state1: usize = reader.read_bits(log) as usize;
    let mut state2: usize = reader.read_bits(log) as usize;
    if reader.is_overflow() || state1 >= entries.len() || state2 >= entries.len() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let mut weights: Vec<u8> = Vec::with_capacity(255);
    loop {
        if weights.len() >= 255 {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        let e1: ZstdFseEntry = entries[state1];
        weights.push(e1.get_symbol());
        let b1: u32 = reader.read_bits(e1.get_num_bits());
        if reader.is_overflow() {
            if weights.len() >= 255 {
                return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
            }
            weights.push(entries[state2].get_symbol());
            break;
        }
        state1 = usize::from(e1.get_baseline()) + (b1 as usize);
        if state1 >= entries.len() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        if weights.len() >= 255 {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        let e2: ZstdFseEntry = entries[state2];
        weights.push(e2.get_symbol());
        let b2: u32 = reader.read_bits(e2.get_num_bits());
        if reader.is_overflow() {
            if weights.len() >= 255 {
                return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
            }
            weights.push(entries[state1].get_symbol());
            break;
        }
        state2 = usize::from(e2.get_baseline()) + (b2 as usize);
        if state2 >= entries.len() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
    }
    let table: ZstdHuffmanTable = build_zstd_huffman_table(&weights)?;
    Ok((table, 1 + compressed_size))
}

/// Decodes a single reverse Huffman literal stream into `dst`, validating exact length when `expected_len` is `Some`.
///
/// # Arguments
///
/// - `&ZstdHuffmanTable` - Active canonical Huffman decoding table.
/// - `&[u8]` - Compressed single stream bytes.
/// - `&mut Vec<u8>` - Destination literal buffer.
/// - `Option<usize>` - Optional exact expected output count for this stream.
///
/// # Returns
///
/// - `Result<(), String>` - Success or Huffman decoding error.
fn decode_zstd_huffman_stream(
    table: &ZstdHuffmanTable,
    stream: &[u8],
    dst: &mut Vec<u8>,
    expected_len: Option<usize>,
) -> Result<(), String> {
    let mut reader: ZstdReverseBitReader<'_> = ZstdReverseBitReader::new(stream)?;
    let max_bits: u8 = table.get_max_bits();
    let entries: &[ZstdHuffmanEntry] = table.get_entries();
    let start_len: usize = dst.len();
    while reader.bits_remaining() > 0 {
        let code: usize = reader.peek_bits(max_bits) as usize;
        let entry: ZstdHuffmanEntry = entries[code];
        let nb: u8 = entry.get_num_bits();
        if nb == 0 || usize::from(nb) > reader.bits_remaining() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        reader.consume_bits(nb);
        dst.push(entry.get_symbol());
        if let Some(limit) = expected_len
            && dst.len() - start_len > limit
        {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
    }
    if let Some(limit) = expected_len
        && dst.len() - start_len != limit
    {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    Ok(())
}

/// Decodes the RFC 8878 literals section of a compressed block, returning literal bytes and consumed section bytes.
///
/// # Arguments
///
/// - `&[u8]` - Slice starting at the `Literals_Section_Header`.
/// - `&mut ZstdFrameState` - Frame state holding reusable Huffman tree.
///
/// # Returns
///
/// - `Result<(Vec<u8>, usize), String>` - Decoded literal bytes and total bytes consumed from the block.
fn decode_zstd_literals_section(
    block: &[u8],
    state: &mut ZstdFrameState,
) -> Result<(Vec<u8>, usize), String> {
    if block.is_empty() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    let b0: u8 = block[0];
    let lit_type: u8 = b0 & 0x03;
    let size_format: u8 = (b0 >> 2) & 0x03;
    if lit_type == 0 || lit_type == 1 {
        let (regen_size, header_len): (usize, usize) = match size_format {
            0 | 2 => (usize::from(b0 >> 3), 1),
            1 => {
                if block.len() < 2 {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                (usize::from(b0 >> 4) | (usize::from(block[1]) << 4), 2)
            }
            _ => {
                if block.len() < 3 {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                (
                    usize::from(b0 >> 4)
                        | (usize::from(block[1]) << 4)
                        | (usize::from(block[2]) << 12),
                    3,
                )
            }
        };
        if regen_size > ZSTD_MAX_BLOCK_SIZE {
            return Err(ERR_BLEND_ZSTD_BLOCK.to_string());
        }
        if lit_type == 0 {
            let end: usize = header_len + regen_size;
            if end > block.len() {
                return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
            }
            return Ok((block[header_len..end].to_vec(), end));
        }
        if header_len >= block.len() {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        return Ok((vec![block[header_len]; regen_size], header_len + 1));
    }
    let (single_stream, regen_size, comp_size, header_len): (bool, usize, usize, usize) =
        match size_format {
            0 | 1 => {
                if block.len() < 3 {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                let raw_lo: u32 = u32::from(b0) | (u32::from(block[1]) << 8);
                let raw: u32 = raw_lo | (u32::from(block[2]) << 16);
                let regen: usize = ((raw >> 4) & 0x03ff) as usize;
                let comp: usize = ((raw >> 14) & 0x03ff) as usize;
                (size_format == 0, regen, comp, 3)
            }
            2 => {
                if block.len() < 4 {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                let raw: u32 = u32::from_le_bytes([b0, block[1], block[2], block[3]]);
                let regen: usize = ((raw >> 4) & 0x3fff) as usize;
                let comp: usize = ((raw >> 18) & 0x3fff) as usize;
                (false, regen, comp, 4)
            }
            _ => {
                if block.len() < 5 {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                let raw_lo: u64 = u64::from(u32::from_le_bytes([b0, block[1], block[2], block[3]]));
                let raw: u64 = raw_lo | (u64::from(block[4]) << 32);
                let regen: usize = ((raw >> 4) & 0x0003_ffff) as usize;
                let comp: usize = ((raw >> 22) & 0x0003_ffff) as usize;
                (false, regen, comp, 5)
            }
        };
    if regen_size > ZSTD_MAX_BLOCK_SIZE || header_len + comp_size > block.len() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let payload: &[u8] = &block[header_len..(header_len + comp_size)];
    let stream_start: usize = if lit_type == 2 {
        let (huf_table, tree_len): (ZstdHuffmanTable, usize) = decode_zstd_huffman_tree(payload)?;
        let _: &mut ZstdFrameState = state.set_huffman(Some(huf_table));
        tree_len
    } else {
        if state.try_get_huffman().is_none() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        0
    };
    let huf_table: &ZstdHuffmanTable = state
        .try_get_huffman()
        .as_ref()
        .ok_or_else(|| ERR_BLEND_ZSTD_HUFFMAN.to_string())?;
    if stream_start >= payload.len() {
        return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
    }
    let streams_slice: &[u8] = &payload[stream_start..];
    let mut literals: Vec<u8> = Vec::with_capacity(regen_size);
    if single_stream {
        decode_zstd_huffman_stream(huf_table, streams_slice, &mut literals, Some(regen_size))?;
    } else {
        if streams_slice.len() < 6 {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        let s1: usize = usize::from(u16::from_le_bytes([streams_slice[0], streams_slice[1]]));
        let s2: usize = usize::from(u16::from_le_bytes([streams_slice[2], streams_slice[3]]));
        let s3: usize = usize::from(u16::from_le_bytes([streams_slice[4], streams_slice[5]]));
        let o1: usize = 6;
        let o2: usize = o1 + s1;
        let o3: usize = o2 + s2;
        let o4: usize = o3 + s3;
        if o4 >= streams_slice.len() {
            return Err(ERR_BLEND_ZSTD_HUFFMAN.to_string());
        }
        let chunk_len: usize = regen_size.div_ceil(4);
        let rem_len: usize = regen_size.saturating_sub(chunk_len * 3);
        decode_zstd_huffman_stream(
            huf_table,
            &streams_slice[o1..o2],
            &mut literals,
            Some(chunk_len),
        )?;
        decode_zstd_huffman_stream(
            huf_table,
            &streams_slice[o2..o3],
            &mut literals,
            Some(chunk_len),
        )?;
        decode_zstd_huffman_stream(
            huf_table,
            &streams_slice[o3..o4],
            &mut literals,
            Some(chunk_len),
        )?;
        decode_zstd_huffman_stream(
            huf_table,
            &streams_slice[o4..],
            &mut literals,
            Some(rem_len),
        )?;
    }
    Ok((literals, header_len + comp_size))
}

/// Resolves one FSE table (LL, OF, or ML) according to its 2-bit symbol compression mode.
///
/// # Arguments
///
/// - `ZstdFseMode` - Selected compression mode.
/// - `&[u8]` - Remaining sequence header bytes.
/// - `&[i16]` - Predefined RFC 8878 distribution fallback.
/// - `u8` - Predefined RFC 8878 accuracy log.
/// - `usize` - Maximum valid symbol value.
/// - `u8` - Maximum permitted custom accuracy log.
/// - `Option<ZstdFseTable>` - Previous block's table for `Repeat` mode.
///
/// # Returns
///
/// - `Result<(ZstdFseTable, usize), String>` - Resolved FSE table and header bytes consumed.
fn resolve_zstd_seq_table(
    mode: ZstdFseMode,
    data: &[u8],
    predef_dist: &[i16],
    predef_log: u8,
    max_symbol: usize,
    max_log: u8,
    previous: Option<ZstdFseTable>,
) -> Result<(ZstdFseTable, usize), String> {
    match mode {
        ZstdFseMode::Predefined => {
            let table: ZstdFseTable = ZstdFseTable::from_distribution(predef_dist, predef_log)?;
            Ok((table, 0))
        }
        ZstdFseMode::Rle => {
            let sym: u8 = *data
                .first()
                .ok_or_else(|| ERR_BLEND_ZSTD_TRUNCATED.to_string())?;
            if usize::from(sym) > max_symbol {
                return Err(ERR_BLEND_ZSTD_FSE.to_string());
            }
            Ok((ZstdFseTable::from_rle(sym), 1))
        }
        ZstdFseMode::FseCompressed => decode_zstd_fse_table(data, max_symbol, max_log),
        ZstdFseMode::Repeat => {
            let prev: ZstdFseTable = previous.ok_or_else(|| ERR_BLEND_ZSTD_FSE.to_string())?;
            Ok((prev, 0))
        }
    }
}

/// Decodes a 2-bit RFC 8878 symbol compression mode tag into `ZstdFseMode`.
///
/// # Arguments
///
/// - `u8` - 2-bit mode code (`0..=3`).
///
/// # Returns
///
/// - `ZstdFseMode` - Corresponding FSE mode variant.
#[must_use]
fn decode_zstd_fse_mode(bits: u8) -> ZstdFseMode {
    match bits & 0x03 {
        0 => ZstdFseMode::Predefined,
        1 => ZstdFseMode::Rle,
        2 => ZstdFseMode::FseCompressed,
        _ => ZstdFseMode::Repeat,
    }
}

/// Decodes and executes an RFC 8878 compressed block's sequences section, appending output bytes to `out`.
///
/// # Arguments
///
/// - `&[u8]` - Slice starting at the `Sequences_Section_Header`.
/// - `&[u8]` - Decoded literals slice for this block.
/// - `usize` - Starting output offset of the current Zstd frame (for window/offset bounds).
/// - `&mut ZstdFrameState` - Mutable per-frame state holding repeat offsets and reusable tables.
/// - `&mut Vec<u8>` - Destination decompressed output buffer.
///
/// # Returns
///
/// - `Result<(), String>` - Success or sequence/FSE decoding error.
fn decode_zstd_sequences_section(
    seq_data: &[u8],
    literals: &[u8],
    frame_out_start: usize,
    state: &mut ZstdFrameState,
    out: &mut Vec<u8>,
) -> Result<(), String> {
    if seq_data.is_empty() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    let byte0: u8 = seq_data[0];
    let (num_sequences, mut cursor): (usize, usize) = if byte0 == 0 {
        (0, 1)
    } else if byte0 < 128 {
        (usize::from(byte0), 1)
    } else if byte0 < 255 {
        if seq_data.len() < 2 {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        (
            ((usize::from(byte0) - 128) << 8) + usize::from(seq_data[1]),
            2,
        )
    } else {
        if seq_data.len() < 3 {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        (
            usize::from(seq_data[1]) + (usize::from(seq_data[2]) << 8) + 0x7f00,
            3,
        )
    };
    if num_sequences == 0 {
        if out.len().saturating_add(literals.len()) > ZSTD_MAX_OUTPUT_SIZE {
            return Err(ERR_BLEND_ZSTD_SIZE.to_string());
        }
        out.extend_from_slice(literals);
        return Ok(());
    }
    if cursor >= seq_data.len() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    let mode_byte: u8 = seq_data[cursor];
    cursor += 1;
    if (mode_byte & 0x03) != 0 {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let ll_mode: ZstdFseMode = decode_zstd_fse_mode(mode_byte >> 6);
    let of_mode: ZstdFseMode = decode_zstd_fse_mode(mode_byte >> 4);
    let ml_mode: ZstdFseMode = decode_zstd_fse_mode(mode_byte >> 2);
    let (ll_table, ll_used): (ZstdFseTable, usize) = resolve_zstd_seq_table(
        ll_mode,
        &seq_data[cursor..],
        &ZSTD_PREDEF_LL_DIST,
        ZSTD_PREDEF_LL_LOG,
        35,
        ZSTD_FSE_MAX_LOG_LL,
        state.try_get_ll_table().clone(),
    )?;
    cursor += ll_used;
    let (of_table, of_used): (ZstdFseTable, usize) = resolve_zstd_seq_table(
        of_mode,
        &seq_data[cursor..],
        &ZSTD_PREDEF_OF_DIST,
        ZSTD_PREDEF_OF_LOG,
        31,
        ZSTD_FSE_MAX_LOG_OF,
        state.try_get_of_table().clone(),
    )?;
    cursor += of_used;
    let (ml_table, ml_used): (ZstdFseTable, usize) = resolve_zstd_seq_table(
        ml_mode,
        &seq_data[cursor..],
        &ZSTD_PREDEF_ML_DIST,
        ZSTD_PREDEF_ML_LOG,
        52,
        ZSTD_FSE_MAX_LOG_ML,
        state.try_get_ml_table().clone(),
    )?;
    cursor += ml_used;
    let _: &mut ZstdFrameState = state
        .set_ll_table(Some(ll_table.clone()))
        .set_of_table(Some(of_table.clone()))
        .set_ml_table(Some(ml_table.clone()));
    if cursor >= seq_data.len() {
        return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
    }
    let mut reader: ZstdReverseBitReader<'_> = ZstdReverseBitReader::new(&seq_data[cursor..])?;
    let mut ll_state: usize = reader.read_bits(ll_table.get_accuracy_log()) as usize;
    let mut of_state: usize = reader.read_bits(of_table.get_accuracy_log()) as usize;
    let mut ml_state: usize = reader.read_bits(ml_table.get_accuracy_log()) as usize;
    let ll_entries: &[ZstdFseEntry] = ll_table.get_entries();
    let of_entries: &[ZstdFseEntry] = of_table.get_entries();
    let ml_entries: &[ZstdFseEntry] = ml_table.get_entries();
    if reader.is_overflow()
        || ll_state >= ll_entries.len()
        || of_state >= of_entries.len()
        || ml_state >= ml_entries.len()
    {
        return Err(ERR_BLEND_ZSTD_FSE.to_string());
    }
    let mut repeat: [usize; 3] = state.get_repeat_offsets();
    let mut lit_cursor: usize = 0;
    for seq_idx in 0..num_sequences {
        let ll_entry: ZstdFseEntry = ll_entries[ll_state];
        let of_entry: ZstdFseEntry = of_entries[of_state];
        let ml_entry: ZstdFseEntry = ml_entries[ml_state];
        let ll_code: usize = usize::from(ll_entry.get_symbol());
        let of_code: u8 = of_entry.get_symbol();
        let ml_code: usize = usize::from(ml_entry.get_symbol());
        if ll_code >= ZSTD_LL_BASELINES.len() || ml_code >= ZSTD_ML_BASELINES.len() || of_code > 31
        {
            return Err(ERR_BLEND_ZSTD_SEQUENCE.to_string());
        }
        let of_extra: u32 = reader.read_bits(of_code);
        let ml_extra: u32 = reader.read_bits(ZSTD_ML_EXTRA_BITS[ml_code]);
        let ll_extra: u32 = reader.read_bits(ZSTD_LL_EXTRA_BITS[ll_code]);
        let offset_val: usize = (1usize << usize::from(of_code)) + (of_extra as usize);
        let match_len: usize = (ZSTD_ML_BASELINES[ml_code] as usize) + (ml_extra as usize);
        let lit_len: usize = (ZSTD_LL_BASELINES[ll_code] as usize) + (ll_extra as usize);
        if seq_idx + 1 < num_sequences {
            let ll_bits: u32 = reader.read_bits(ll_entry.get_num_bits());
            let ml_bits: u32 = reader.read_bits(ml_entry.get_num_bits());
            let of_bits: u32 = reader.read_bits(of_entry.get_num_bits());
            ll_state = usize::from(ll_entry.get_baseline()) + (ll_bits as usize);
            ml_state = usize::from(ml_entry.get_baseline()) + (ml_bits as usize);
            of_state = usize::from(of_entry.get_baseline()) + (of_bits as usize);
            if ll_state >= ll_entries.len()
                || ml_state >= ml_entries.len()
                || of_state >= of_entries.len()
            {
                return Err(ERR_BLEND_ZSTD_FSE.to_string());
            }
        }
        if reader.is_overflow() {
            return Err(ERR_BLEND_ZSTD_FSE.to_string());
        }
        let actual_offset: usize = if offset_val > 3 {
            let off: usize = offset_val - 3;
            repeat[2] = repeat[1];
            repeat[1] = repeat[0];
            repeat[0] = off;
            off
        } else {
            let rep_idx: usize = if lit_len == 0 {
                offset_val
            } else {
                offset_val - 1
            };
            match rep_idx {
                0 => repeat[0],
                1 => {
                    repeat.swap(1, 0);
                    repeat[0]
                }
                2 => {
                    let off: usize = repeat[2];
                    repeat[2] = repeat[1];
                    repeat[1] = repeat[0];
                    repeat[0] = off;
                    off
                }
                _ => {
                    let off: usize = repeat[0].wrapping_sub(1);
                    if off == 0 {
                        return Err(ERR_BLEND_ZSTD_SEQUENCE.to_string());
                    }
                    repeat[2] = repeat[1];
                    repeat[1] = repeat[0];
                    repeat[0] = off;
                    off
                }
            }
        };
        if lit_cursor.saturating_add(lit_len) > literals.len() {
            return Err(ERR_BLEND_ZSTD_SEQUENCE.to_string());
        }
        if out.len().saturating_add(lit_len).saturating_add(match_len) > ZSTD_MAX_OUTPUT_SIZE {
            return Err(ERR_BLEND_ZSTD_SIZE.to_string());
        }
        out.extend_from_slice(&literals[lit_cursor..(lit_cursor + lit_len)]);
        lit_cursor += lit_len;
        let frame_produced: usize = out.len().saturating_sub(frame_out_start);
        if actual_offset == 0 || actual_offset > frame_produced {
            return Err(ERR_BLEND_ZSTD_SEQUENCE.to_string());
        }
        let copy_start: usize = out.len() - actual_offset;
        if actual_offset >= match_len {
            out.extend_from_within(copy_start..(copy_start + match_len));
        } else {
            out.reserve(match_len);
            for idx in 0..match_len {
                let byte_val: u8 = out[copy_start + idx];
                out.push(byte_val);
            }
        }
    }
    let _: &mut ZstdFrameState = state.set_repeat_offsets(repeat);
    let rem_lits: &[u8] = &literals[lit_cursor..];
    if out.len().saturating_add(rem_lits.len()) > ZSTD_MAX_OUTPUT_SIZE {
        return Err(ERR_BLEND_ZSTD_SIZE.to_string());
    }
    out.extend_from_slice(rem_lits);
    Ok(())
}

/// Decompresses a single RFC 8878 Zstandard frame starting immediately after its 4-byte magic.
///
/// # Arguments
///
/// - `&[u8]` - Slice starting at the frame header descriptor byte.
/// - `&mut Vec<u8>` - Destination buffer receiving appended decompressed bytes.
///
/// # Returns
///
/// - `Result<usize, String>` - Total bytes consumed after the 4-byte magic, or decoding error.
fn decompress_single_zstd_frame(bytes: &[u8], out: &mut Vec<u8>) -> Result<usize, String> {
    let header: ZstdFrameHeader = parse_zstd_frame_header(bytes)?;
    let mut cursor: usize = header.get_header_bytes();
    let frame_out_start: usize = out.len();
    if let Some(fcs) = header.try_get_frame_content_size()
        && fcs <= (ZSTD_MAX_OUTPUT_SIZE as u64)
    {
        out.reserve((fcs as usize).min(4 * 1024 * 1024));
    }
    let mut state: ZstdFrameState = ZstdFrameState::new_frame();
    loop {
        if cursor + 3 > bytes.len() {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        let bh: u32 = u32::from(bytes[cursor])
            | (u32::from(bytes[cursor + 1]) << 8)
            | (u32::from(bytes[cursor + 2]) << 16);
        cursor += 3;
        let last_block: bool = (bh & 1) != 0;
        let block_type: ZstdBlockType = match (bh >> 1) & 0x03 {
            0 => ZstdBlockType::Raw,
            1 => ZstdBlockType::Rle,
            2 => ZstdBlockType::Compressed,
            _ => return Err(ERR_BLEND_ZSTD_BLOCK.to_string()),
        };
        let block_size: usize = (bh >> 3) as usize;
        if block_size > ZSTD_MAX_BLOCK_SIZE {
            return Err(ERR_BLEND_ZSTD_BLOCK.to_string());
        }
        match block_type {
            ZstdBlockType::Raw => {
                if cursor + block_size > bytes.len() {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                if out.len().saturating_add(block_size) > ZSTD_MAX_OUTPUT_SIZE {
                    return Err(ERR_BLEND_ZSTD_SIZE.to_string());
                }
                out.extend_from_slice(&bytes[cursor..(cursor + block_size)]);
                cursor += block_size;
            }
            ZstdBlockType::Rle => {
                if cursor >= bytes.len() {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                let fill_byte: u8 = bytes[cursor];
                cursor += 1;
                if out.len().saturating_add(block_size) > ZSTD_MAX_OUTPUT_SIZE {
                    return Err(ERR_BLEND_ZSTD_SIZE.to_string());
                }
                out.resize(out.len() + block_size, fill_byte);
            }
            ZstdBlockType::Compressed => {
                if cursor + block_size > bytes.len() {
                    return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
                }
                let block_slice: &[u8] = &bytes[cursor..(cursor + block_size)];
                cursor += block_size;
                let (literals, lit_consumed): (Vec<u8>, usize) =
                    decode_zstd_literals_section(block_slice, &mut state)?;
                decode_zstd_sequences_section(
                    &block_slice[lit_consumed..],
                    &literals,
                    frame_out_start,
                    &mut state,
                    out,
                )?;
            }
        }
        if last_block {
            break;
        }
    }
    if header.get_has_checksum() {
        if cursor + 4 > bytes.len() {
            return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
        }
        cursor += 4;
    }
    if let Some(expected_len) = header.try_get_frame_content_size() {
        let produced: u64 = (out.len().saturating_sub(frame_out_start)) as u64;
        if produced != expected_len {
            return Err(ERR_BLEND_ZSTD_SIZE.to_string());
        }
    }
    Ok(cursor)
}

/// Decompresses a Zstandard-compressed byte stream (single-frame or Blender 3.0-5.x multi-frame seekable archive with skippable frames).
///
/// # Arguments
///
/// - `&[u8]` - Raw Zstandard byte stream starting with `0x28 0xB5 0x2F 0xFD` or a skippable frame magic.
///
/// # Returns
///
/// - `Result<Vec<u8>, String>` - Decompressed raw payload bytes or a structured decoding error.
pub(crate) fn decompress_zstd_frame(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.is_empty() {
        return Ok(Vec::new());
    }
    if bytes.len() < 4 {
        return Err(ERR_BLEND_ZSTD_BAD_MAGIC.to_string());
    }
    let mut out: Vec<u8> = Vec::new();
    let mut cursor: usize = 0;
    let mut decoded_any_zstd_frame: bool = false;
    while cursor < bytes.len() {
        let magic: u32 = zstd_read_u32_le(bytes, cursor)?;
        cursor += 4;
        if magic == ZSTD_FRAME_MAGIC_LE {
            let consumed: usize = decompress_single_zstd_frame(&bytes[cursor..], &mut out)?;
            cursor += consumed;
            decoded_any_zstd_frame = true;
        } else if (ZSTD_SKIPPABLE_MAGIC_MIN..=ZSTD_SKIPPABLE_MAGIC_MAX).contains(&magic) {
            let skip_len: usize = zstd_read_u32_le(bytes, cursor)? as usize;
            cursor += 4;
            if cursor.saturating_add(skip_len) > bytes.len() {
                return Err(ERR_BLEND_ZSTD_TRUNCATED.to_string());
            }
            cursor += skip_len;
        } else {
            return Err(ERR_BLEND_ZSTD_BAD_MAGIC.to_string());
        }
    }
    if !decoded_any_zstd_frame {
        return Err(ERR_BLEND_ZSTD_BAD_MAGIC.to_string());
    }
    Ok(out)
}
