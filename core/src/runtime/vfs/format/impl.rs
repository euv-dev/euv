use super::*;

/// Serialization routines for `EuvPakWriter`.
impl EuvPakWriter {
    /// Creates an empty `.euvpak` archive builder.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty `EuvPakWriter` ready to collect entries and mip-tails.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a virtual asset entry to the archive and returns its 64-bit FNV-1a path hash.
    ///
    /// # Arguments
    ///
    /// - `&str` - Virtual asset path inside the archive.
    /// - `&[u8]` - Uncompressed asset payload bytes.
    /// - `EuvPakEntryKind` - Typed asset category.
    /// - `bool` - Whether LZ4 block compression is requested for this payload.
    ///
    /// # Returns
    ///
    /// - `u64` - Normalized 64-bit FNV-1a path hash for O(1) lookup.
    pub fn add_entry(
        &mut self,
        path: &str,
        bytes: &[u8],
        kind: EuvPakEntryKind,
        _compress: bool,
    ) -> u64 {
        let path_hash: u64 = hash_euvpak_path(path);
        let Self { entries, .. } = self;
        entries.push((path_hash, kind, bytes.to_vec()));
        path_hash
    }

    /// Appends a low-resolution texture mip-tail payload into the contiguous Mip-Tail Superblock.
    ///
    /// # Arguments
    ///
    /// - `&str` - Virtual asset path identifying the texture mip-tail.
    /// - `&[u8]` - Packed `16x16`/`32x32` mip-tail bytes.
    ///
    /// # Returns
    ///
    /// - `u64` - Normalized 64-bit FNV-1a path hash for O(1) lookup.
    pub fn add_mip_tail(&mut self, path: &str, bytes: &[u8]) -> u64 {
        let path_hash: u64 = hash_euvpak_path(path);
        let Self { mip_tails, .. } = self;
        mip_tails.push((path_hash, bytes.to_vec()));
        path_hash
    }

    /// Returns the total number of queued entries including mip-tails.
    ///
    /// # Returns
    ///
    /// - `usize` - Total queued archive entry count.
    #[must_use]
    pub fn entry_count(&self) -> usize {
        let Self {
            entries, mip_tails, ..
        } = self;
        entries.len().saturating_add(mip_tails.len())
    }

    /// Finalizes and serializes all queued entries into a 64-byte-aligned `.euvpak` binary buffer.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<u8>, String>` - Complete `.euvpak` binary archive bytes.
    pub fn finish_bytes(&self) -> Result<Vec<u8>, String> {
        let Self {
            entries, mip_tails, ..
        } = self;
        let total_entries: usize = entries.len().saturating_add(mip_tails.len());
        let toc_end: usize = EUVPAK_HEADER_BYTES
            .saturating_add(total_entries.saturating_mul(EUVPAK_TOC_ENTRY_BYTES));
        let mut cursor: usize = align_euvpak_offset(toc_end);
        let mut toc_records: Vec<EuvPakEntryMeta> = Vec::with_capacity(total_entries);
        let mip_tail_start: usize = cursor;
        for (path_hash, payload) in mip_tails.iter() {
            let offset: u64 = cursor as u64;
            let len_u64: u64 = payload.len() as u64;
            toc_records.push(EuvPakEntryMeta::new(
                *path_hash,
                offset,
                len_u64,
                len_u64,
                EuvPakEntryKind::TextureMipTail,
                false,
            ));
            cursor = align_euvpak_offset(cursor.saturating_add(payload.len()));
        }
        let mip_tail_len: usize = cursor.saturating_sub(mip_tail_start);
        for (path_hash, kind, payload) in entries.iter() {
            let offset: u64 = cursor as u64;
            let len_u64: u64 = payload.len() as u64;
            toc_records.push(EuvPakEntryMeta::new(
                *path_hash, offset, len_u64, len_u64, *kind, false,
            ));
            cursor = align_euvpak_offset(cursor.saturating_add(payload.len()));
        }
        let mut out: Vec<u8> = vec![0u8; cursor];
        out[0..8].copy_from_slice(&EUVPAK_MAGIC);
        out[8..12].copy_from_slice(&EUVPAK_FORMAT_VERSION.to_le_bytes());
        out[12..16].copy_from_slice(&(total_entries as u32).to_le_bytes());
        out[16..24].copy_from_slice(&(mip_tail_start as u64).to_le_bytes());
        out[24..32].copy_from_slice(&(mip_tail_len as u64).to_le_bytes());
        for (idx, meta) in toc_records.iter().enumerate() {
            let base: usize =
                EUVPAK_HEADER_BYTES.saturating_add(idx.saturating_mul(EUVPAK_TOC_ENTRY_BYTES));
            out[base..base + 8].copy_from_slice(&meta.get_path_hash().to_le_bytes());
            out[base + 8..base + 16].copy_from_slice(&meta.get_offset().to_le_bytes());
            out[base + 16..base + 24].copy_from_slice(&meta.get_compressed_size().to_le_bytes());
            out[base + 24..base + 32].copy_from_slice(&meta.get_uncompressed_size().to_le_bytes());
            out[base + 32] = meta.get_kind() as u8;
            out[base + 33] = u8::from(meta.get_is_compressed());
        }
        for (idx, (_, payload)) in mip_tails.iter().enumerate() {
            let start: usize = toc_records[idx].get_offset() as usize;
            let end: usize = start.saturating_add(payload.len());
            out[start..end].copy_from_slice(payload);
        }
        let mip_count: usize = mip_tails.len();
        for (idx, (_, _, payload)) in entries.iter().enumerate() {
            let start: usize = toc_records[mip_count + idx].get_offset() as usize;
            let end: usize = start.saturating_add(payload.len());
            out[start..end].copy_from_slice(payload);
        }
        Ok(out)
    }
}

/// Mounting and O(1) zero-copy lookup routines for `EuvPakArchive`.
impl EuvPakArchive {
    /// Mounts an `.euvpak` archive from disk using OS memory mapping on native targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Filesystem path to an `.euvpak` archive file.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Mounted zero-copy archive or diagnostic error.
    pub fn open_mmap(path: &Path) -> Result<Self, String> {
        let mapping: EuvPakMapping = EuvPakMapping::open_mmap(path)?;
        Self::from_mapping(mapping)
    }

    /// Mounts an `.euvpak` archive from a shared in-memory `Arc<Vec<u8>>` buffer with zero copies.
    ///
    /// # Arguments
    ///
    /// - `Arc<Vec<u8>>` - Shared immutable `.euvpak` archive bytes.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Mounted zero-copy archive or diagnostic error.
    pub fn from_bytes(bytes: Arc<Vec<u8>>) -> Result<Self, String> {
        let mapping: EuvPakMapping = EuvPakMapping::from_bytes(bytes);
        Self::from_mapping(mapping)
    }

    /// Validates header and TOC indices over a backing `EuvPakMapping`.
    ///
    /// # Arguments
    ///
    /// - `EuvPakMapping` - Backing read-only archive byte mapping.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Parsed archive handle or structural validation error.
    pub(crate) fn from_mapping(mapping: EuvPakMapping) -> Result<Self, String> {
        let data: &[u8] = mapping.as_bytes();
        if data.len() < EUVPAK_HEADER_BYTES || data[0..8] != EUVPAK_MAGIC {
            return Err(ERR_EUVPAK_INVALID_ARCHIVE.to_string());
        }
        let version: u32 = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        if version != EUVPAK_FORMAT_VERSION {
            return Err(ERR_EUVPAK_INVALID_ARCHIVE.to_string());
        }
        let entry_count: usize =
            u32::from_le_bytes([data[12], data[13], data[14], data[15]]) as usize;
        let mip_start: usize = u64::from_le_bytes([
            data[16], data[17], data[18], data[19], data[20], data[21], data[22], data[23],
        ]) as usize;
        let mip_len: usize = u64::from_le_bytes([
            data[24], data[25], data[26], data[27], data[28], data[29], data[30], data[31],
        ]) as usize;
        let toc_bytes: usize = entry_count
            .checked_mul(EUVPAK_TOC_ENTRY_BYTES)
            .ok_or_else(|| ERR_EUVPAK_INVALID_ARCHIVE.to_string())?;
        let toc_end: usize = EUVPAK_HEADER_BYTES
            .checked_add(toc_bytes)
            .ok_or_else(|| ERR_EUVPAK_INVALID_ARCHIVE.to_string())?;
        if toc_end > data.len() || mip_start.saturating_add(mip_len) > data.len() {
            return Err(ERR_EUVPAK_INVALID_ARCHIVE.to_string());
        }
        let mut entries: HashMap<u64, EuvPakEntryMeta> = HashMap::with_capacity(entry_count);
        for idx in 0..entry_count {
            let base: usize =
                EUVPAK_HEADER_BYTES.saturating_add(idx.saturating_mul(EUVPAK_TOC_ENTRY_BYTES));
            let path_hash: u64 = u64::from_le_bytes([
                data[base],
                data[base + 1],
                data[base + 2],
                data[base + 3],
                data[base + 4],
                data[base + 5],
                data[base + 6],
                data[base + 7],
            ]);
            let offset: u64 = u64::from_le_bytes([
                data[base + 8],
                data[base + 9],
                data[base + 10],
                data[base + 11],
                data[base + 12],
                data[base + 13],
                data[base + 14],
                data[base + 15],
            ]);
            let compressed_size: u64 = u64::from_le_bytes([
                data[base + 16],
                data[base + 17],
                data[base + 18],
                data[base + 19],
                data[base + 20],
                data[base + 21],
                data[base + 22],
                data[base + 23],
            ]);
            let uncompressed_size: u64 = u64::from_le_bytes([
                data[base + 24],
                data[base + 25],
                data[base + 26],
                data[base + 27],
                data[base + 28],
                data[base + 29],
                data[base + 30],
                data[base + 31],
            ]);
            let kind: EuvPakEntryKind = decode_euvpak_entry_kind(data[base + 32]);
            let is_compressed: bool = (data[base + 33] & 1) != 0;
            let end: usize = (offset as usize)
                .checked_add(compressed_size as usize)
                .ok_or_else(|| ERR_EUVPAK_INVALID_ARCHIVE.to_string())?;
            if end > data.len() {
                return Err(ERR_EUVPAK_INVALID_ARCHIVE.to_string());
            }
            let _: Option<EuvPakEntryMeta> = entries.insert(
                path_hash,
                EuvPakEntryMeta::new(
                    path_hash,
                    offset,
                    compressed_size,
                    uncompressed_size,
                    kind,
                    is_compressed,
                ),
            );
        }
        Ok(Self {
            mapping,
            entries,
            mip_tail_range: (mip_start, mip_len),
        })
    }

    /// Resolves an entry by its 64-bit FNV-1a path hash in O(1) with zero payload copies.
    ///
    /// # Arguments
    ///
    /// - `u64` - Normalized 64-bit FNV-1a virtual path hash.
    ///
    /// # Returns
    ///
    /// - `Option<EuvPakSlice<'_>>` - Borrowed zero-copy payload view when present.
    #[must_use]
    pub fn lookup_hash(&self, path_hash: u64) -> Option<EuvPakSlice<'_>> {
        let Self {
            mapping, entries, ..
        } = self;
        let meta: EuvPakEntryMeta = entries.get(&path_hash).copied()?;
        let start: usize = meta.get_offset() as usize;
        let end: usize = start.saturating_add(meta.get_compressed_size() as usize);
        let bytes: &[u8] = mapping.as_bytes().get(start..end)?;
        Some(EuvPakSlice {
            path_hash,
            kind: meta.get_kind(),
            uncompressed_size: meta.get_uncompressed_size(),
            is_compressed: meta.get_is_compressed(),
            bytes,
        })
    }

    /// Resolves an entry by virtual asset path string in O(1) with zero payload copies.
    ///
    /// # Arguments
    ///
    /// - `&str` - Virtual asset path inside the archive.
    ///
    /// # Returns
    ///
    /// - `Option<EuvPakSlice<'_>>` - Borrowed zero-copy payload view when present.
    #[must_use]
    pub fn lookup_path(&self, path: &str) -> Option<EuvPakSlice<'_>> {
        self.lookup_hash(hash_euvpak_path(path))
    }

    /// Returns the total number of indexed entries inside this archive.
    ///
    /// # Returns
    ///
    /// - `usize` - Archive entry count.
    #[must_use]
    pub fn entry_count(&self) -> usize {
        let Self { entries, .. } = self;
        entries.len()
    }

    /// Returns the contiguous Mip-Tail Superblock byte slice for instant Frame-1 mip-tail residency.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Contiguous superblock byte slice (empty when no mip-tails were packed).
    #[must_use]
    pub fn mip_tail_superblock(&self) -> &[u8] {
        let Self {
            mapping,
            mip_tail_range,
            ..
        } = self;
        let (start, len): (usize, usize) = *mip_tail_range;
        mapping
            .as_bytes()
            .get(start..start.saturating_add(len))
            .unwrap_or(&[])
    }

    /// Returns `true` when the underlying archive storage uses an OS virtual memory mapping.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether OS `mmap` / `MapViewOfFile` is active.
    #[must_use]
    pub fn is_os_mapped(&self) -> bool {
        let Self { mapping, .. } = self;
        mapping.is_os_mapped()
    }
}
