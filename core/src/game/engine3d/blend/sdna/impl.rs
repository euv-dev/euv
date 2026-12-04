use super::*;

/// Field lookup helpers for `BlendSdnaStruct`.
impl BlendSdnaStruct {
    /// Looks up a field descriptor by its clean C field name in O(1) time.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name without pointer stars or array brackets.
    ///
    /// # Returns
    ///
    /// - `Option<&BlendSdnaField>` - Matching field descriptor if defined on this struct.
    #[must_use]
    pub(crate) fn field(&self, name: &str) -> Option<&BlendSdnaField> {
        let idx: usize = *self.get_field_by_name().get(name)?;
        self.get_fields().get(idx)
    }
}

/// Complete `DNA1` SDNA schema parser and O(1) struct/field lookup routines for `BlendSdnaTable`.
impl BlendSdnaTable {
    /// Parses a complete `DNA1` SDNA payload into a `BlendSdnaTable` supporting 32/64-bit pointers and LE/BE byte order.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `DNA1` block payload starting with `SDNA`.
    /// - `bool` - `true` for little-endian, `false` for big-endian.
    /// - `u8` - Pointer width in bytes (`4` or `8`).
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Complete indexed SDNA schema table or parse error.
    pub fn parse_dna1(payload: &[u8], is_le: bool, ptr_size: u8) -> Result<Self, String> {
        if payload.len() < 12
            || payload[0..4] != BLEND_SDNA_MAGIC
            || payload[4..8] != BLEND_SDNA_NAME
        {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        let name_count: usize = read_endian_u32(payload, 8, is_le)
            .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?
            as usize;
        if name_count > SDNA_MAX_TABLE_ENTRIES {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        let mut cursor: usize = 12;
        let mut names: Vec<String> = Vec::with_capacity(name_count);
        for _ in 0..name_count {
            let start: usize = cursor;
            while cursor < payload.len() && payload[cursor] != 0 {
                cursor += 1;
            }
            if cursor >= payload.len() {
                return Err(ERR_SDNA_MALFORMED.to_string());
            }
            names.push(String::from_utf8_lossy(&payload[start..cursor]).into_owned());
            cursor += 1;
        }
        cursor = align_up_4(cursor);
        if cursor + 8 > payload.len() || payload[cursor..(cursor + 4)] != BLEND_SDNA_TYPE {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        let type_count: usize = read_endian_u32(payload, cursor + 4, is_le)
            .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?
            as usize;
        if type_count > SDNA_MAX_TABLE_ENTRIES {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        cursor += 8;
        let mut types: Vec<String> = Vec::with_capacity(type_count);
        for _ in 0..type_count {
            let start: usize = cursor;
            while cursor < payload.len() && payload[cursor] != 0 {
                cursor += 1;
            }
            if cursor >= payload.len() {
                return Err(ERR_SDNA_MALFORMED.to_string());
            }
            types.push(String::from_utf8_lossy(&payload[start..cursor]).into_owned());
            cursor += 1;
        }
        cursor = align_up_4(cursor);
        if cursor + 4 > payload.len() || payload[cursor..(cursor + 4)] != BLEND_SDNA_TLEN {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        cursor += 4;
        let mut type_lengths: Vec<u16> = Vec::with_capacity(type_count);
        for _ in 0..type_count {
            let len_val: u16 = read_endian_u16(payload, cursor, is_le)
                .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?;
            type_lengths.push(len_val);
            cursor += 2;
        }
        cursor = align_up_4(cursor);
        if cursor + 8 > payload.len() || payload[cursor..(cursor + 4)] != BLEND_SDNA_STRC {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        let struct_count: usize = read_endian_u32(payload, cursor + 4, is_le)
            .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?
            as usize;
        if struct_count > SDNA_MAX_TABLE_ENTRIES {
            return Err(ERR_SDNA_MALFORMED.to_string());
        }
        cursor += 8;
        let mut raw_structs: Vec<(usize, Vec<(usize, usize)>)> = Vec::with_capacity(struct_count);
        let mut struct_by_name: HashMap<String, usize> = HashMap::with_capacity(struct_count);
        for s_idx in 0..struct_count {
            let s_type_idx: usize = usize::from(
                read_endian_u16(payload, cursor, is_le)
                    .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?,
            );
            let field_count: usize = usize::from(
                read_endian_u16(payload, cursor + 2, is_le)
                    .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?,
            );
            cursor += 4;
            let mut raw_fields: Vec<(usize, usize)> = Vec::with_capacity(field_count);
            for _ in 0..field_count {
                let f_type_idx: usize = usize::from(
                    read_endian_u16(payload, cursor, is_le)
                        .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?,
                );
                let f_name_idx: usize = usize::from(
                    read_endian_u16(payload, cursor + 2, is_le)
                        .ok_or_else(|| ERR_SDNA_MALFORMED.to_string())?,
                );
                cursor += 4;
                raw_fields.push((f_type_idx, f_name_idx));
            }
            if let Some(s_name) = types.get(s_type_idx) {
                let _: Option<usize> = struct_by_name.insert(s_name.clone(), s_idx);
            }
            raw_structs.push((s_type_idx, raw_fields));
        }
        let ptr_usize: usize = usize::from(ptr_size);
        let mut structs: Vec<BlendSdnaStruct> = Vec::with_capacity(struct_count);
        for (s_type_idx, raw_fields) in raw_structs {
            let s_type_name: String = types.get(s_type_idx).cloned().unwrap_or_default();
            let declared_size: usize =
                usize::from(type_lengths.get(s_type_idx).copied().unwrap_or(0));
            let mut fields: Vec<BlendSdnaField> = Vec::with_capacity(raw_fields.len());
            let mut field_by_name: HashMap<String, usize> =
                HashMap::with_capacity(raw_fields.len());
            let mut field_offset: usize = 0;
            for (f_type_idx, f_name_idx) in raw_fields {
                let raw_name: String = names.get(f_name_idx).cloned().unwrap_or_default();
                let f_type_name: String = types.get(f_type_idx).cloned().unwrap_or_default();
                let base_size: usize =
                    usize::from(type_lengths.get(f_type_idx).copied().unwrap_or(0));
                let (clean_name, pointer_depth, total_elements): (String, u8, usize) =
                    parse_sdna_declarator(&raw_name);
                let is_pointer: bool = pointer_depth > 0;
                let element_size: usize = if is_pointer { ptr_usize } else { base_size };
                let byte_size: usize = element_size.saturating_mul(total_elements);
                let sdna_struct_index: Option<usize> = if is_pointer {
                    None
                } else {
                    struct_by_name.get(&f_type_name).copied()
                };
                let f_idx: usize = fields.len();
                let _: Option<usize> = field_by_name.insert(clean_name.clone(), f_idx);
                fields.push(BlendSdnaField {
                    clean_name,
                    raw_name,
                    type_name: f_type_name,
                    offset: field_offset,
                    byte_size,
                    is_pointer,
                    pointer_depth,
                    total_elements,
                    element_size,
                    sdna_struct_index,
                });
                field_offset = field_offset.saturating_add(byte_size);
            }
            let byte_size: usize = if declared_size > 0 {
                declared_size
            } else {
                field_offset
            };
            structs.push(BlendSdnaStruct {
                type_name: s_type_name,
                byte_size,
                fields,
                field_by_name,
            });
        }
        Ok(Self {
            pointer_size_bytes: ptr_size,
            is_little_endian: is_le,
            struct_count,
            names,
            types,
            type_lengths,
            structs,
            struct_by_name,
        })
    }

    /// Returns the SDNA struct definition at `sdna_index`.
    ///
    /// # Arguments
    ///
    /// - `usize` - SDNA struct index (`sdna_nr`).
    ///
    /// # Returns
    ///
    /// - `Option<&BlendSdnaStruct>` - Struct definition if in range.
    #[must_use]
    pub(crate) fn struct_by_index(&self, sdna_index: usize) -> Option<&BlendSdnaStruct> {
        self.get_structs().get(sdna_index)
    }

    /// Looks up an SDNA struct index by C struct type name in O(1) time.
    ///
    /// # Arguments
    ///
    /// - `&str` - C struct name (e.g., `"Mesh"`, `"Object"`, `"bNodeTree"`).
    ///
    /// # Returns
    ///
    /// - `Option<usize>` - Struct index inside `structs` if present.
    #[must_use]
    pub(crate) fn struct_index_by_name(&self, name: &str) -> Option<usize> {
        self.get_struct_by_name().get(name).copied()
    }
}

/// Block indexing and O(1) `old_address` pointer resolution for `BlendArchiveView`.
impl<'a> BlendArchiveView<'a> {
    /// Parses an uncompressed `.blend` buffer into a zero-copy `BlendArchiveView` with SDNA schema and O(1) address table.
    ///
    /// # Arguments
    ///
    /// - `&'a [u8]` - Uncompressed `.blend` byte slice starting with `BLENDER`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Indexed archive view or format error.
    pub(crate) fn parse(data: &'a [u8]) -> Result<Self, String> {
        let header: BlendHeader = parse_blend_header(data)?;
        let is_le: bool = header.get_is_little_endian();
        let ptr_size: u8 = header.get_pointer_size_bytes();
        let is_large_v5: bool = header.get_is_large_header_v5() && header.get_format_version() >= 1;
        let bhead_size: usize = if is_large_v5 {
            BLEND_LARGE_BHEAD_BYTES
        } else if ptr_size == 8 {
            BLEND_CLASSIC_BHEAD8_BYTES
        } else {
            BLEND_CLASSIC_BHEAD4_BYTES
        };
        let mut cursor: usize = header.get_header_size_bytes();
        let mut blocks: Vec<BlendFileBlock> = Vec::new();
        let mut address_to_block: HashMap<u64, usize> = HashMap::new();
        let mut dna_range: Option<(usize, usize)> = None;
        while cursor + bhead_size <= data.len() && blocks.len() < BLEND_MAX_BLOCK_COUNT {
            let code: [u8; 4] = [
                data[cursor],
                data[cursor + 1],
                data[cursor + 2],
                data[cursor + 3],
            ];
            let (payload_len, old_address, sdna_index, count): (usize, u64, u32, usize) =
                if is_large_v5 {
                    let sdna_nr: u32 = read_endian_u32(data, cursor + 4, is_le).unwrap_or(0);
                    let old_ptr: u64 = sdna_read_u64(data, cursor + 8, is_le).unwrap_or(0);
                    let raw_len: i64 = read_endian_i64(data, cursor + 16, is_le).unwrap_or(-1);
                    let raw_nr: i64 = read_endian_i64(data, cursor + 24, is_le).unwrap_or(0);
                    if raw_len < 0 {
                        break;
                    }
                    (raw_len as usize, old_ptr, sdna_nr, raw_nr.max(0) as usize)
                } else if ptr_size == 8 {
                    let raw_len: i32 = read_endian_u32(data, cursor + 4, is_le).unwrap_or(0) as i32;
                    let old_ptr: u64 = sdna_read_u64(data, cursor + 8, is_le).unwrap_or(0);
                    let sdna_nr: u32 = read_endian_u32(data, cursor + 16, is_le).unwrap_or(0);
                    let raw_nr: i32 = read_endian_u32(data, cursor + 20, is_le).unwrap_or(0) as i32;
                    if raw_len < 0 {
                        break;
                    }
                    (raw_len as usize, old_ptr, sdna_nr, raw_nr.max(0) as usize)
                } else {
                    let raw_len: i32 = read_endian_u32(data, cursor + 4, is_le).unwrap_or(0) as i32;
                    let old_ptr: u64 =
                        u64::from(read_endian_u32(data, cursor + 8, is_le).unwrap_or(0));
                    let sdna_nr: u32 = read_endian_u32(data, cursor + 12, is_le).unwrap_or(0);
                    let raw_nr: i32 = read_endian_u32(data, cursor + 16, is_le).unwrap_or(0) as i32;
                    if raw_len < 0 {
                        break;
                    }
                    (raw_len as usize, old_ptr, sdna_nr, raw_nr.max(0) as usize)
                };
            let payload_start: usize = cursor + bhead_size;
            let Some(payload_end) = payload_start.checked_add(payload_len) else {
                break;
            };
            if payload_end > data.len() {
                break;
            }
            let kind: BlendBlockKind = classify_blend_code(code);
            if kind == BlendBlockKind::EndOfFile {
                break;
            }
            if kind == BlendBlockKind::DnaSchema {
                dna_range = Some((payload_start, payload_end));
            }
            let block_idx: usize = blocks.len();
            if old_address != 0 {
                let _: &mut usize = address_to_block.entry(old_address).or_insert(block_idx);
            }
            blocks.push(BlendFileBlock {
                code,
                kind,
                old_address,
                sdna_index,
                count,
                payload_start,
                payload_end,
            });
            cursor = payload_end;
        }
        let sdna: BlendSdnaTable = match dna_range {
            Some((start, end)) => BlendSdnaTable::parse_dna1(&data[start..end], is_le, ptr_size)?,
            None => return Err(ERR_SDNA_MISSING.to_string()),
        };
        Ok(Self {
            data,
            header,
            sdna,
            blocks,
            address_to_block,
        })
    }

    /// Resolves a Blender `old_address` pointer to its owning file block in O(1) time.
    ///
    /// # Arguments
    ///
    /// - `u64` - Serialized `old_address` pointer.
    ///
    /// # Returns
    ///
    /// - `Option<&BlendFileBlock>` - Matching block header if present.
    #[must_use]
    pub(crate) fn block_by_address(&self, addr: u64) -> Option<&BlendFileBlock> {
        if addr == 0 {
            return None;
        }
        let idx: usize = *self.get_address_to_block().get(&addr)?;
        self.get_blocks().get(idx)
    }

    /// Returns the raw payload byte slice of `block`.
    ///
    /// # Arguments
    ///
    /// - `&BlendFileBlock` - Block descriptor from this archive.
    ///
    /// # Returns
    ///
    /// - `&'a [u8]` - Zero-copy payload slice.
    #[must_use]
    pub(crate) fn block_payload(&self, block: &BlendFileBlock) -> &'a [u8] {
        &self.get_data()[block.get_payload_start()..block.get_payload_end()]
    }

    /// Builds a typed `BlendStructView` over element `element_idx` of `block`.
    ///
    /// # Arguments
    ///
    /// - `&'a self` - Indexed archive view backing the returned struct slice.
    /// - `&BlendFileBlock` - Source file block.
    /// - `Option<&str>` - Optional fallback struct type name when `block.sdna_index == 0`.
    /// - `usize` - Element index (`0..block.count`).
    ///
    /// # Returns
    ///
    /// - `Option<BlendStructView<'a>>` - Zero-copy struct view if in bounds and struct exists in SDNA.
    #[must_use]
    pub(crate) fn block_struct_view(
        &'a self,
        block: &BlendFileBlock,
        fallback_type: Option<&str>,
        element_idx: usize,
    ) -> Option<BlendStructView<'a>> {
        let mut struct_idx: usize = block.get_sdna_index() as usize;
        if let Some(type_name) = fallback_type
            && let Some(named_idx) = self.get_sdna().struct_index_by_name(type_name)
        {
            let use_fallback: bool = struct_idx == 0
                || self
                    .get_sdna()
                    .struct_by_index(struct_idx)
                    .is_none_or(|st: &BlendSdnaStruct| st.get_type_name() == SDNA_TYPE_LINK);
            if use_fallback {
                struct_idx = named_idx;
            }
        }
        let st: &BlendSdnaStruct = self.get_sdna().struct_by_index(struct_idx)?;
        let elem_size: usize = st.get_byte_size();
        if elem_size == 0 {
            return None;
        }
        let payload: &'a [u8] = self.block_payload(block);
        let start: usize = element_idx.checked_mul(elem_size)?;
        let end: usize = start.checked_add(elem_size)?;
        if end > payload.len() {
            return None;
        }
        Some(BlendStructView {
            archive: self,
            struct_index: struct_idx,
            bytes: &payload[start..end],
        })
    }

    /// Resolves `addr` directly into a `BlendStructView` at element 0.
    ///
    /// # Arguments
    ///
    /// - `&'a self` - Indexed archive view backing the returned struct slice.
    /// - `u64` - Serialized `old_address` pointer.
    /// - `Option<&str>` - Optional fallback SDNA struct name.
    ///
    /// # Returns
    ///
    /// - `Option<BlendStructView<'a>>` - Resolved struct view if pointer is valid.
    #[must_use]
    pub(crate) fn resolve_struct_at(
        &'a self,
        addr: u64,
        fallback_type: Option<&str>,
    ) -> Option<BlendStructView<'a>> {
        let block: &BlendFileBlock = self.block_by_address(addr)?;
        self.block_struct_view(block, fallback_type, 0)
    }

    /// Reads an array of `count` endian-aware pointers from a `DATA` block located at `addr`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Serialized pointer to the pointer array block.
    /// - `usize` - Maximum number of pointers to read.
    ///
    /// # Returns
    ///
    /// - `Vec<u64>` - Decoded pointer addresses.
    #[must_use]
    pub(crate) fn read_ptr_array_at(&self, addr: u64, count: usize) -> Vec<u64> {
        let Some(block) = self.block_by_address(addr) else {
            return Vec::new();
        };
        let payload: &[u8] = self.block_payload(block);
        let ptr_size: u8 = self.get_header().get_pointer_size_bytes();
        let stride: usize = usize::from(ptr_size);
        let is_le: bool = self.get_header().get_is_little_endian();
        let avail: usize = payload.len() / stride.max(1);
        let total: usize = count.min(avail);
        let mut out: Vec<u64> = Vec::with_capacity(total);
        for idx in 0..total {
            if let Some(ptr_val) = sdna_read_ptr(payload, idx * stride, ptr_size, is_le) {
                out.push(ptr_val);
            }
        }
        out
    }

    /// Reads an array of endian-aware `f32` values from a raw `DATA` block located at `addr`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Serialized pointer to the float buffer block.
    /// - `usize` - Maximum number of floats to read (`usize::MAX` reads the entire block).
    ///
    /// # Returns
    ///
    /// - `Vec<f32>` - Decoded floating-point values.
    #[must_use]
    pub(crate) fn read_f32_array_at(&self, addr: u64, max_count: usize) -> Vec<f32> {
        let Some(block) = self.block_by_address(addr) else {
            return Vec::new();
        };
        let payload: &[u8] = self.block_payload(block);
        let is_le: bool = self.get_header().get_is_little_endian();
        let total: usize = (payload.len() / 4).min(max_count);
        let mut out: Vec<f32> = Vec::with_capacity(total);
        for idx in 0..total {
            if let Some(val) = sdna_read_f32(payload, idx * 4, is_le) {
                out.push(val);
            }
        }
        out
    }

    /// Reads an array of endian-aware `i32` values from a raw `DATA` block located at `addr`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Serialized pointer to the integer buffer block.
    /// - `usize` - Maximum number of integers to read (`usize::MAX` reads the entire block).
    ///
    /// # Returns
    ///
    /// - `Vec<i32>` - Decoded 32-bit signed integers.
    #[must_use]
    pub(crate) fn read_i32_array_at(&self, addr: u64, max_count: usize) -> Vec<i32> {
        let Some(block) = self.block_by_address(addr) else {
            return Vec::new();
        };
        let payload: &[u8] = self.block_payload(block);
        let is_le: bool = self.get_header().get_is_little_endian();
        let total: usize = (payload.len() / 4).min(max_count);
        let mut out: Vec<i32> = Vec::with_capacity(total);
        for idx in 0..total {
            if let Some(val) = sdna_read_i32(payload, idx * 4, is_le) {
                out.push(val);
            }
        }
        out
    }
}

/// Typed SDNA field readers and pointer/ListBase traversal methods for `BlendStructView`.
impl<'a> BlendStructView<'a> {
    /// Returns the SDNA struct schema describing this view.
    ///
    /// # Returns
    ///
    /// - `Option<&'a BlendSdnaStruct>` - Schema entry for this struct.
    #[must_use]
    pub(crate) fn schema(&self) -> Option<&'a BlendSdnaStruct> {
        self.get_archive()
            .get_sdna()
            .struct_by_index(self.get_struct_index())
    }

    /// Looks up a field descriptor on this struct by clean C field name.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<&'a BlendSdnaField>` - Field descriptor if present.
    #[must_use]
    pub(crate) fn field(&self, name: &str) -> Option<&'a BlendSdnaField> {
        self.schema()?.field(name)
    }

    /// Reads an integer field (`char`, `short`, `int`, `int64_t`) as `i32`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<i32>` - Decoded integer value if present.
    #[must_use]
    pub(crate) fn read_i32(&self, name: &str) -> Option<i32> {
        let field: &BlendSdnaField = self.field(name)?;
        let off: usize = field.get_offset();
        let is_le: bool = self.get_archive().get_header().get_is_little_endian();
        let bytes: &[u8] = self.get_bytes();
        match field.get_element_size() {
            1 => bytes.get(off).map(|b: &u8| i32::from(*b as i8)),
            2 => sdna_read_i16(bytes, off, is_le).map(i32::from),
            4 => sdna_read_i32(bytes, off, is_le),
            8 => read_endian_i64(bytes, off, is_le).map(|v: i64| v as i32),
            _ => None,
        }
    }

    /// Reads a floating-point field (`float` or `double`) as `f32`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Decoded floating-point value if present.
    #[must_use]
    pub(crate) fn read_f32(&self, name: &str) -> Option<f32> {
        let field: &BlendSdnaField = self.field(name)?;
        let off: usize = field.get_offset();
        let is_le: bool = self.get_archive().get_header().get_is_little_endian();
        let bytes: &[u8] = self.get_bytes();
        match field.get_element_size() {
            4 => sdna_read_f32(bytes, off, is_le),
            8 => sdna_read_f64(bytes, off, is_le).map(|v: f64| v as f32),
            _ => None,
        }
    }

    /// Reads a fixed-length array of `f32` values from an inline array field (e.g., `co[3]`, `obmat[4][4]`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<f32>>` - Decoded float array if present.
    #[must_use]
    pub(crate) fn read_f32_array(&self, name: &str) -> Option<Vec<f32>> {
        let field: &BlendSdnaField = self.field(name)?;
        let count: usize = field.get_total_elements();
        let elem_size: usize = field.get_element_size();
        if elem_size != 4 && elem_size != 8 {
            return None;
        }
        let is_le: bool = self.get_archive().get_header().get_is_little_endian();
        let bytes: &[u8] = self.get_bytes();
        let mut out: Vec<f32> = Vec::with_capacity(count);
        for idx in 0..count {
            let off: usize = field.get_offset() + idx * elem_size;
            let val: f32 = if elem_size == 4 {
                sdna_read_f32(bytes, off, is_le)?
            } else {
                sdna_read_f64(bytes, off, is_le)? as f32
            };
            out.push(val);
        }
        Some(out)
    }

    /// Reads a pointer field (`*foo` or `**foo`) as a normalized 64-bit `old_address`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<u64>` - Pointer address (`0` means NULL).
    #[must_use]
    pub(crate) fn read_ptr(&self, name: &str) -> Option<u64> {
        let field: &BlendSdnaField = self.field(name)?;
        let hdr: BlendHeader = self.get_archive().get_header();
        sdna_read_ptr(
            self.get_bytes(),
            field.get_offset(),
            hdr.get_pointer_size_bytes(),
            hdr.get_is_little_endian(),
        )
    }

    /// Reads an inline NUL-terminated string field (`char name[64]`) or follows a `*char` pointer.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Decoded UTF-8 string if present.
    #[must_use]
    pub(crate) fn read_cstr(&self, name: &str) -> Option<String> {
        let field: &BlendSdnaField = self.field(name)?;
        if field.get_is_pointer() {
            let ptr: u64 = self.read_ptr(name)?;
            let block: &BlendFileBlock = self.get_archive().block_by_address(ptr)?;
            return Some(sdna_extract_cstr(self.get_archive().block_payload(block)));
        }
        let start: usize = field.get_offset();
        let end: usize = start.saturating_add(field.get_byte_size());
        let slice: &[u8] = self.get_bytes().get(start..end)?;
        Some(sdna_extract_cstr(slice))
    }

    /// Returns a nested `BlendStructView` over an embedded struct field (e.g., `id`, `vdata`, `bonebase`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name of the embedded struct.
    ///
    /// # Returns
    ///
    /// - `Option<BlendStructView<'a>>` - Zero-copy sub-view if field is an embedded SDNA struct.
    #[must_use]
    pub(crate) fn read_embedded(&self, name: &str) -> Option<BlendStructView<'a>> {
        let field: &BlendSdnaField = self.field(name)?;
        let sub_idx: usize = field.try_get_sdna_struct_index()?;
        let start: usize = field.get_offset();
        let end: usize = start.saturating_add(field.get_byte_size());
        let sub_bytes: &'a [u8] = self.get_bytes().get(start..end)?;
        Some(BlendStructView {
            archive: self.get_archive(),
            struct_index: sub_idx,
            bytes: sub_bytes,
        })
    }

    /// Follows a pointer field to the target SDNA struct view.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean pointer field name.
    /// - `Option<&str>` - Optional fallback struct type name if target block lacks specific `sdna_nr`.
    ///
    /// # Returns
    ///
    /// - `Option<BlendStructView<'a>>` - Resolved target struct view if non-null and valid.
    #[must_use]
    pub(crate) fn follow_ptr(
        &self,
        name: &str,
        fallback_type: Option<&str>,
    ) -> Option<BlendStructView<'a>> {
        let ptr: u64 = self.read_ptr(name)?;
        if ptr == 0 {
            return None;
        }
        let field_type: Option<&str> = self
            .field(name)
            .map(|f: &BlendSdnaField| f.get_type_name().as_str())
            .filter(|ty: &&str| *ty != SDNA_TYPE_VOID);
        let hint: Option<&str> = fallback_type.or(field_type);
        self.get_archive().resolve_struct_at(ptr, hint)
    }

    /// Traverses an embedded Blender `ListBase` field (`first -> next -> ...`) with cycle detection.
    ///
    /// # Arguments
    ///
    /// - `&str` - Clean field name of the embedded `ListBase` struct.
    /// - `Option<&str>` - Optional fallback element SDNA struct name.
    ///
    /// # Returns
    ///
    /// - `Vec<BlendStructView<'a>>` - Ordered elements in the doubly-linked list.
    #[must_use]
    pub(crate) fn follow_list_base(
        &self,
        name: &str,
        item_type: Option<&str>,
    ) -> Vec<BlendStructView<'a>> {
        let Some(lb) = self.read_embedded(name) else {
            return Vec::new();
        };
        let mut current: u64 = lb.read_ptr(SDNA_FIELD_FIRST).unwrap_or(0);
        let mut visited: HashSet<u64> = HashSet::new();
        let mut items: Vec<BlendStructView<'a>> = Vec::new();
        while current != 0 && items.len() < SDNA_LISTBASE_MAX_NODES {
            if !visited.insert(current) {
                break;
            }
            let Some(view) = self.get_archive().resolve_struct_at(current, item_type) else {
                break;
            };
            let next_ptr: u64 = view
                .read_ptr(SDNA_FIELD_NEXT)
                .or_else(|| {
                    view.read_embedded(SDNA_FIELD_ID)
                        .and_then(|id_v: BlendStructView<'_>| id_v.read_ptr(SDNA_FIELD_NEXT))
                })
                .unwrap_or(0);
            items.push(view);
            current = next_ptr;
        }
        items
    }

    /// Extracts the clean Blender `ID.name` stripped of its 2-byte Blender type prefix (`OB`, `ME`, `MA`, etc.).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Clean non-empty Blender ID name.
    #[must_use]
    pub(crate) fn id_name(&self) -> Option<String> {
        let raw: String = self
            .read_embedded(SDNA_FIELD_ID)
            .and_then(|id_v: BlendStructView<'_>| id_v.read_cstr(SDNA_FIELD_NAME))
            .or_else(|| self.read_cstr(SDNA_FIELD_NAME))?;
        let trimmed: &str = if raw.len() >= 2
            && raw.as_bytes()[0].is_ascii_uppercase()
            && raw.as_bytes()[1].is_ascii_uppercase()
        {
            raw[2..].trim()
        } else {
            raw.trim()
        };
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}
