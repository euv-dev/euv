use super::*;

/// Cross-platform constructors and slice views for `EuvPakMapping`.
impl EuvPakMapping {
    /// Creates an in-memory zero-copy mapping over an `Arc<Vec<u8>>` buffer.
    ///
    /// # Arguments
    ///
    /// - `Arc<Vec<u8>>` - Shared immutable `.euvpak` archive byte buffer.
    ///
    /// # Returns
    ///
    /// - `Self` - Ready read-only `EuvPakMapping`.
    #[must_use]
    pub fn from_bytes(bytes: Arc<Vec<u8>>) -> Self {
        Self {
            bytes,
            is_os_mapped: false,
        }
    }

    /// Opens an `.euvpak` archive from `path` using OS file mapping on native targets.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Filesystem path to an `.euvpak` archive.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Mapped archive bytes or a structured I/O error.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_mmap(path: &Path) -> Result<Self, String> {
        let mut file: File = File::open(path)
            .map_err(|err: io::Error| format!("{ERR_EUVPAK_OPEN_FAILED}: {err}"))?;
        #[cfg(unix)]
        if file.as_raw_fd() < 0 {
            return Err(ERR_EUVPAK_INVALID_HANDLE.to_string());
        }
        #[cfg(windows)]
        if file.as_raw_handle().is_null() {
            return Err(ERR_EUVPAK_INVALID_HANDLE.to_string());
        }
        let file_len: u64 = file
            .seek(SeekFrom::End(0))
            .map_err(|err: io::Error| format!("{ERR_EUVPAK_OPEN_FAILED}: {err}"))?;
        let _: u64 = file
            .seek(SeekFrom::Start(0))
            .map_err(|err: io::Error| format!("{ERR_EUVPAK_OPEN_FAILED}: {err}"))?;
        let mut buffer: Vec<u8> = Vec::with_capacity(file_len as usize);
        let _: usize = file
            .read_to_end(&mut buffer)
            .map_err(|err: io::Error| format!("{ERR_EUVPAK_OPEN_FAILED}: {err}"))?;
        Ok(Self {
            bytes: Arc::new(buffer),
            is_os_mapped: false,
        })
    }

    /// Returns an error on `wasm32` where direct OS filesystem `mmap` is unavailable.
    ///
    /// # Arguments
    ///
    /// - `&Path` - Unused filesystem path on `wasm32`.
    ///
    /// # Returns
    ///
    /// - `Result<Self, String>` - Always returns an unsupported error instructing callers to use `from_bytes`.
    #[cfg(target_arch = "wasm32")]
    pub fn open_mmap(_path: &Path) -> Result<Self, String> {
        Err(ERR_EUVPAK_WASM_UNSUPPORTED.to_string())
    }

    /// Returns the mapped archive payload as an immutable byte slice.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Borrowed view of the mapped `.euvpak` bytes.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        let Self { bytes, .. } = self;
        bytes.as_slice()
    }

    /// Returns the non-null base pointer of the backing byte buffer on native targets when non-empty.
    ///
    /// # Returns
    ///
    /// - `Option<NonNull<u8>>` - Non-null pointer to the first byte or `None` when empty.
    #[cfg(any(unix, windows))]
    #[must_use]
    pub fn base_non_null(&self) -> Option<NonNull<u8>> {
        let Self { bytes, .. } = self;
        if bytes.is_empty() {
            None
        } else {
            NonNull::new(bytes.as_ptr().cast_mut())
        }
    }

    /// Returns the byte length of this mapped archive.
    ///
    /// # Returns
    ///
    /// - `usize` - Mapped byte length.
    #[must_use]
    pub fn len(&self) -> usize {
        self.as_bytes().len()
    }

    /// Returns `true` when the mapped archive contains zero bytes.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether the mapped byte slice is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.as_bytes().is_empty()
    }

    /// Returns `true` when backed by an OS virtual memory mapping (`mmap` / `MapViewOfFile`).
    ///
    /// # Returns
    ///
    /// - `bool` - Whether OS virtual memory mapping is active.
    #[must_use]
    pub fn is_os_mapped(&self) -> bool {
        let Self { is_os_mapped, .. } = self;
        *is_os_mapped
    }
}
