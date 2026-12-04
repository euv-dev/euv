use super::*;

impl SyntheticBlendBuilder {
    pub(super) fn new(is_v5_large: bool, version_tag: [u8; 3]) -> Self {
        let mut builder: Self = Self {
            is_v5_large,
            version_tag,
            names: Vec::new(),
            types: Vec::new(),
            tlens: Vec::new(),
            structs: Vec::new(),
            struct_idx_by_name: HashMap::new(),
            blocks: Vec::new(),
            next_addr: 0x0000_0001_0000_0000,
        };
        let _: u16 = builder.intern_type("char", 1);
        let _: u16 = builder.intern_type("uchar", 1);
        let _: u16 = builder.intern_type("short", 2);
        let _: u16 = builder.intern_type("ushort", 2);
        let _: u16 = builder.intern_type("int", 4);
        let _: u16 = builder.intern_type("float", 4);
        let _: u16 = builder.intern_type("double", 8);
        let _: u16 = builder.intern_type("void", 0);
        builder
    }

    pub(super) fn alloc_addr(&mut self) -> u64 {
        let Self { next_addr, .. } = self;
        let addr: u64 = *next_addr;
        *next_addr = next_addr.saturating_add(0x1000);
        addr
    }

    pub(super) fn intern_name(&mut self, raw: &str) -> u16 {
        let Self { names, .. } = self;
        if let Some(pos) = names.iter().position(|n: &String| n == raw) {
            return pos as u16;
        }
        let idx: u16 = names.len() as u16;
        names.push(raw.to_string());
        idx
    }

    pub(super) fn intern_type(&mut self, ty: &str, byte_len: u16) -> u16 {
        let Self { types, tlens, .. } = self;
        if let Some(pos) = types.iter().position(|t: &String| t == ty) {
            if tlens[pos] == 0 && byte_len > 0 {
                tlens[pos] = byte_len;
            }
            return pos as u16;
        }
        let idx: u16 = types.len() as u16;
        types.push(ty.to_string());
        tlens.push(byte_len);
        idx
    }

    pub(super) fn register_struct(&mut self, spec: SyntheticSdnaStructSpec) -> u32 {
        let mut total_size: usize = 0;
        let mut encoded_fields: Vec<(u16, u16)> = Vec::with_capacity(spec.fields.len());
        for f in spec.fields.iter() {
            let is_ptr: bool = f.raw_name.starts_with('*');
            let mut elems: usize = 1;
            let mut rest: &str = f.raw_name;
            while let Some(open) = rest.find('[') {
                if let Some(close) = rest[(open + 1)..].find(']') {
                    let dim_str: &str = &rest[(open + 1)..(open + 1 + close)];
                    if let Ok(dim) = dim_str.parse::<usize>() {
                        elems = elems.saturating_mul(dim);
                    }
                    rest = &rest[(open + 2 + close)..];
                } else {
                    break;
                }
            }
            let type_idx: u16 = self.intern_type(f.type_name, 0);
            let name_idx: u16 = self.intern_name(f.raw_name);
            let base_sz: usize = if is_ptr {
                8
            } else {
                let Self { tlens, .. } = self;
                usize::from(tlens[usize::from(type_idx)])
            };
            total_size = total_size.saturating_add(base_sz.saturating_mul(elems));
            encoded_fields.push((type_idx, name_idx));
        }
        let s_type_idx: u16 = self.intern_type(spec.name, total_size as u16);
        let Self {
            tlens,
            structs,
            struct_idx_by_name,
            ..
        } = self;
        tlens[usize::from(s_type_idx)] = total_size as u16;
        let sdna_idx: u32 = structs.len() as u32;
        structs.push((s_type_idx, encoded_fields));
        let _: Option<u32> = struct_idx_by_name.insert(spec.name.to_string(), sdna_idx);
        sdna_idx
    }

    pub(super) fn sdna_of(&self, name: &str) -> u32 {
        let Self {
            struct_idx_by_name, ..
        } = self;
        *struct_idx_by_name.get(name).unwrap_or(&0)
    }

    pub(super) fn push_block(
        &mut self,
        code: [u8; 4],
        addr: u64,
        sdna_idx: u32,
        count: usize,
        payload: Vec<u8>,
    ) -> u64 {
        let Self { blocks, .. } = self;
        blocks.push(SyntheticBlendBlock {
            code,
            addr,
            sdna_idx,
            count,
            payload,
        });
        addr
    }

    pub(super) fn write_bhead_into(dst: &mut Vec<u8>, large: bool, block: &SyntheticBlendBlock) {
        dst.extend_from_slice(&block.code);
        if large {
            dst.extend_from_slice(&block.sdna_idx.to_le_bytes());
            dst.extend_from_slice(&block.addr.to_le_bytes());
            dst.extend_from_slice(&(block.payload.len() as i64).to_le_bytes());
            dst.extend_from_slice(&(block.count as i64).to_le_bytes());
        } else {
            dst.extend_from_slice(&(block.payload.len() as i32).to_le_bytes());
            dst.extend_from_slice(&block.addr.to_le_bytes());
            dst.extend_from_slice(&block.sdna_idx.to_le_bytes());
            dst.extend_from_slice(&(block.count as i32).to_le_bytes());
        }
        dst.extend_from_slice(&block.payload);
    }

    pub(super) fn push_raw_bytes(&mut self, payload: Vec<u8>) -> u64 {
        let addr: u64 = self.alloc_addr();
        self.push_block(*b"DATA", addr, 0, 1, payload)
    }

    pub(super) fn push_cstr_block(&mut self, text: &str) -> u64 {
        let mut bytes: Vec<u8> = text.as_bytes().to_vec();
        bytes.push(0);
        self.push_raw_bytes(bytes)
    }

    pub(super) fn finish(&self) -> Vec<u8> {
        let Self {
            is_v5_large,
            version_tag,
            names,
            types,
            tlens,
            structs,
            blocks,
            ..
        } = self;
        let mut out: Vec<u8> = Vec::new();
        if *is_v5_large {
            out.extend_from_slice(b"BLENDER17-01v0");
            out.extend_from_slice(version_tag);
        } else {
            out.extend_from_slice(b"BLENDER-v");
            out.extend_from_slice(version_tag);
        }
        for blk in blocks.iter() {
            Self::write_bhead_into(&mut out, *is_v5_large, blk);
        }
        let mut dna: Vec<u8> = Vec::new();
        dna.extend_from_slice(b"SDNA");
        dna.extend_from_slice(b"NAME");
        dna.extend_from_slice(&(names.len() as u32).to_le_bytes());
        for n in names.iter() {
            dna.extend_from_slice(n.as_bytes());
            dna.push(0);
        }
        while !dna.len().is_multiple_of(4) {
            dna.push(0);
        }
        dna.extend_from_slice(b"TYPE");
        dna.extend_from_slice(&(types.len() as u32).to_le_bytes());
        for t in types.iter() {
            dna.extend_from_slice(t.as_bytes());
            dna.push(0);
        }
        while !dna.len().is_multiple_of(4) {
            dna.push(0);
        }
        dna.extend_from_slice(b"TLEN");
        for &len in tlens.iter() {
            dna.extend_from_slice(&len.to_le_bytes());
        }
        while !dna.len().is_multiple_of(4) {
            dna.push(0);
        }
        dna.extend_from_slice(b"STRC");
        dna.extend_from_slice(&(structs.len() as u32).to_le_bytes());
        for (s_ty, fields) in structs.iter() {
            dna.extend_from_slice(&s_ty.to_le_bytes());
            dna.extend_from_slice(&(fields.len() as u16).to_le_bytes());
            for &(ft, fn_idx) in fields.iter() {
                dna.extend_from_slice(&ft.to_le_bytes());
                dna.extend_from_slice(&fn_idx.to_le_bytes());
            }
        }
        let dna_blk: SyntheticBlendBlock = SyntheticBlendBlock {
            code: *b"DNA1",
            addr: 0,
            sdna_idx: 0,
            count: 1,
            payload: dna,
        };
        let end_blk: SyntheticBlendBlock = SyntheticBlendBlock {
            code: *b"ENDB",
            addr: 0,
            sdna_idx: 0,
            count: 0,
            payload: Vec::new(),
        };
        Self::write_bhead_into(&mut out, *is_v5_large, &dna_blk);
        Self::write_bhead_into(&mut out, *is_v5_large, &end_blk);
        out
    }
}
