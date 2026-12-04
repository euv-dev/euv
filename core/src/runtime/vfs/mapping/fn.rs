use super::*;

#[cfg(unix)]
unsafe extern "C" {
    /// Maps a read-only file descriptor range directly into the process virtual address space.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Optional preferred base virtual address (`null_mut()` for kernel choice).
    /// - `usize` - Number of bytes to map.
    /// - `i32` - Virtual memory protection flags (`PROT_READ`).
    /// - `i32` - Mapping visibility flags (`MAP_PRIVATE`).
    /// - `i32` - Open POSIX file descriptor.
    /// - `isize` - Byte offset inside the file descriptor.
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Mapped base pointer or `MAP_FAILED` (`usize::MAX as *mut c_void`).
    fn mmap(
        addr: *mut c_void,
        len: usize,
        prot: i32,
        flags: i32,
        fd: i32,
        offset: isize,
    ) -> *mut c_void;

    /// Unmaps a previously mapped virtual memory range.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Base pointer returned by `mmap`.
    /// - `usize` - Mapped byte length.
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success or `-1` on failure.
    fn munmap(addr: *mut c_void, len: usize) -> i32;

    /// Provides kernel paging advice for a mapped virtual memory range.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Page-aligned base pointer inside the mapping.
    /// - `usize` - Byte length of the advised range.
    /// - `i32` - POSIX advice hint (`MADV_WILLNEED` or `MADV_RANDOM`).
    ///
    /// # Returns
    ///
    /// - `i32` - `0` on success or `-1` on failure.
    fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32;
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    /// Creates an anonymous read-only Win32 file-mapping object backed by an open file handle.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - Open Win32 file handle.
    /// - `*mut c_void` - Optional security attributes pointer (`null_mut()`).
    /// - `u32` - Page protection flags (`PAGE_READONLY`).
    /// - `u32` - High 32 bits of maximum mapping size (`0` for whole file).
    /// - `u32` - Low 32 bits of maximum mapping size (`0` for whole file).
    /// - `*const u16` - Optional mapping object name (`null_mut()`).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - File-mapping kernel handle or null on failure.
    fn CreateFileMappingW(
        file_handle: *mut c_void,
        security_attributes: *mut c_void,
        protect: u32,
        max_size_high: u32,
        max_size_low: u32,
        name: *const u16,
    ) -> *mut c_void;

    /// Maps a read-only view of a Win32 file-mapping object into process virtual address space.
    ///
    /// # Arguments
    ///
    /// - `*mut c_void` - File-mapping kernel handle returned by `CreateFileMappingW`.
    /// - `u32` - Access mode (`FILE_MAP_READ`).
    /// - `u32` - High 32 bits of file offset (`0`).
    /// - `u32` - Low 32 bits of file offset (`0`).
    /// - `usize` - Number of bytes to map (`0` for entire file).
    ///
    /// # Returns
    ///
    /// - `*mut c_void` - Mapped view base pointer or null on failure.
    fn MapViewOfFile(
        file_mapping_object: *mut c_void,
        desired_access: u32,
        file_offset_high: u32,
        file_offset_low: u32,
        number_of_bytes_to_map: usize,
    ) -> *mut c_void;

    /// Unmaps a previously mapped Win32 file view.
    ///
    /// # Arguments
    ///
    /// - `*const c_void` - Base address returned by `MapViewOfFile`.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn UnmapViewOfFile(base_address: *const c_void) -> i32;

    /// Closes an open Win32 kernel handle.
    ///
    /// # Arguments
    ///
    /// - `isize` - Kernel handle to close.
    ///
    /// # Returns
    ///
    /// - `i32` - Non-zero on success.
    fn CloseHandle(handle: isize) -> i32;
}

/// Maps `len` read-only bytes of `raw_fd` into process virtual memory using POSIX `mmap(2)`.
///
/// # Arguments
///
/// - `i32` - Valid open POSIX file descriptor.
/// - `usize` - Non-zero byte length to map.
///
/// # Returns
///
/// - `Result<EuvPakOsMap, String>` - Safe RAII OS virtual memory map or diagnostic error.
#[cfg(unix)]
pub(crate) fn map_posix_readonly(raw_fd: i32, len: usize) -> Result<EuvPakOsMap, String> {
    let raw_ptr: *mut c_void = unsafe {
        mmap(
            null_mut(),
            len,
            POSIX_PROT_READ,
            POSIX_MAP_PRIVATE,
            raw_fd,
            0,
        )
    };
    if raw_ptr.is_null() || raw_ptr as usize == usize::MAX {
        return Err(ERR_EUVPAK_MMAP_FAILED.to_string());
    }
    let Some(ptr) = NonNull::new(raw_ptr.cast::<u8>()) else {
        return Err(ERR_EUVPAK_MMAP_FAILED.to_string());
    };
    Ok(EuvPakOsMap { ptr, len })
}

/// Unmaps a POSIX read-only virtual memory region owned by `EuvPakOsMap`.
///
/// # Arguments
///
/// - `NonNull<u8>` - Base virtual address of the mapped region.
/// - `usize` - Mapped byte length.
#[cfg(unix)]
pub(crate) fn unmap_posix_region(ptr: NonNull<u8>, len: usize) {
    unsafe {
        let _: i32 = munmap(ptr.as_ptr().cast::<c_void>(), len);
    }
}

/// Issues a page-aligned POSIX `madvise` hint over `[offset..offset+len]` inside `os_map`.
///
/// # Arguments
///
/// - `&EuvPakOsMap` - Active POSIX memory mapping.
/// - `usize` - Starting byte offset inside the mapping.
/// - `usize` - Byte length of the target range.
/// - `i32` - POSIX advice flag (`POSIX_MADV_WILLNEED` or `POSIX_MADV_RANDOM`).
#[cfg(unix)]
pub(crate) fn advise_posix_region(os_map: &EuvPakOsMap, offset: usize, len: usize, advice: i32) {
    let EuvPakOsMap {
        ptr,
        len: total_len,
    } = *os_map;
    if len == 0 || offset >= total_len {
        return;
    }
    let clamped_end: usize = offset.saturating_add(len).min(total_len);
    let aligned_start: usize = offset & !(POSIX_ADVISE_ALIGN_BYTES - 1);
    let advised_len: usize = clamped_end.saturating_sub(aligned_start);
    if advised_len == 0 {
        return;
    }
    unsafe {
        let target_ptr: *mut c_void = ptr.as_ptr().add(aligned_start).cast::<c_void>();
        let _: i32 = madvise(target_ptr, advised_len, advice);
    }
}

/// Maps `len` read-only bytes of `raw_handle` into process virtual memory using Win32 `MapViewOfFile`.
///
/// # Arguments
///
/// - `*mut c_void` - Open Win32 file handle.
/// - `usize` - Non-zero byte length to map.
///
/// # Returns
///
/// - `Result<EuvPakOsMap, String>` - Safe RAII OS virtual memory map or diagnostic error.
#[cfg(windows)]
pub(crate) fn map_win32_readonly(
    raw_handle: *mut c_void,
    len: usize,
) -> Result<EuvPakOsMap, String> {
    let mapping_handle: *mut c_void = unsafe {
        CreateFileMappingW(
            raw_handle,
            null_mut(),
            WIN32_PAGE_READONLY,
            0,
            0,
            null_mut(),
        )
    };
    if mapping_handle.is_null() {
        return Err(ERR_EUVPAK_MMAP_FAILED.to_string());
    }
    let view_ptr: *mut c_void =
        unsafe { MapViewOfFile(mapping_handle, WIN32_FILE_MAP_READ, 0, 0, 0) };
    let Some(ptr) = NonNull::new(view_ptr.cast::<u8>()) else {
        unsafe {
            let _: i32 = CloseHandle(mapping_handle as isize);
        }
        return Err(ERR_EUVPAK_MMAP_FAILED.to_string());
    };
    Ok(EuvPakOsMap {
        ptr,
        len,
        mapping_handle,
    })
}

/// Unmaps a Win32 read-only view and closes its file-mapping kernel object.
///
/// # Arguments
///
/// - `NonNull<u8>` - Base virtual address returned by `MapViewOfFile`.
/// - `*mut c_void` - File-mapping kernel object handle.
#[cfg(windows)]
pub(crate) fn unmap_win32_region(ptr: NonNull<u8>, mapping_handle: *mut c_void) {
    unsafe {
        let _: i32 = UnmapViewOfFile(ptr.as_ptr().cast::<c_void>());
        let _: i32 = CloseHandle(mapping_handle as isize);
    }
}
