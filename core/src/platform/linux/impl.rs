use super::*;

/// Default initialization for an unallocated `WaylandShmBufferSlot`.
impl Default for WaylandShmBufferSlot {
    /// Creates an empty Wayland shared-memory slot with no backing FD or mapping.
    ///
    /// # Returns
    ///
    /// - `Self` - Empty unallocated buffer slot.
    fn default() -> Self {
        Self {
            fd: -1,
            mapped_ptr: 0,
            mapped_len: 0,
            width: 0,
            height: 0,
            stride: 0,
            format: WL_SHM_FORMAT_XRGB8888,
            wl_pool: 0,
            wl_buffer: 0,
            busy: Box::new(AtomicBool::new(false)),
            has_full_copy: false,
            pending_dirty_rects: Vec::new(),
        }
    }
}

/// Automatically unmaps POSIX shared memory and closes its FD when a `WaylandShmBufferSlot` is dropped.
impl Drop for WaylandShmBufferSlot {
    /// Releases the slot's POSIX `mmap` mapping and file descriptor.
    fn drop(&mut self) {
        let Self {
            fd,
            mapped_ptr,
            mapped_len,
            ..
        } = self;
        linux_free_shm_file(*fd, *mapped_ptr, *mapped_len);
        *fd = -1;
        *mapped_ptr = 0;
        *mapped_len = 0;
    }
}

/// Shared-memory lifecycle and busy-tracking helpers for `WaylandShmBufferSlot`.
impl WaylandShmBufferSlot {
    /// Returns whether the compositor still holds this buffer awaiting `wl_buffer.release`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when busy.
    #[must_use]
    pub fn is_busy(&self) -> bool {
        let Self { busy, .. } = self;
        busy.load(Ordering::Acquire)
    }

    /// Marks this buffer slot as busy after `wl_surface.attach` + `wl_surface.commit`.
    pub fn mark_busy(&mut self) {
        let Self { busy, .. } = self;
        busy.store(true, Ordering::Release);
    }

    /// Clears the busy flag when `wl_buffer.release` arrives from the compositor.
    pub fn release(&mut self) {
        let Self { busy, .. } = self;
        busy.store(false, Ordering::Release);
    }

    /// Returns the pinned raw pointer to the slot's `AtomicBool` release flag for `wl_buffer_listener`.
    ///
    /// # Returns
    ///
    /// - `usize` - Stable heap pointer to `AtomicBool`.
    #[must_use]
    pub fn release_flag_ptr(&self) -> usize {
        let Self { busy, .. } = self;
        (&raw const **busy) as usize
    }

    /// Returns an immutable slice over the slot's `mmap`ped shared-memory bytes, if allocated.
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - Mapped pixel buffer slice.
    #[must_use]
    pub fn mapped_bytes(&self) -> Option<&[u8]> {
        let Self {
            mapped_ptr,
            mapped_len,
            ..
        } = self;
        if *mapped_ptr == 0 || *mapped_len == 0 {
            return None;
        }
        // SAFETY: `mapped_ptr` points to a valid `mmap`ped region of `*mapped_len` bytes owned by `self`.
        Some(unsafe { from_raw_parts(*mapped_ptr as *const u8, *mapped_len) })
    }

    /// Returns a mutable slice over the slot's `mmap`ped shared-memory bytes, if allocated.
    ///
    /// # Returns
    ///
    /// - `Option<&mut [u8]>` - Mutable mapped pixel buffer slice.
    fn mapped_bytes_mut(&mut self) -> Option<&mut [u8]> {
        let Self {
            mapped_ptr,
            mapped_len,
            ..
        } = self;
        if *mapped_ptr == 0 || *mapped_len == 0 {
            return None;
        }
        // SAFETY: `mapped_ptr` points to an exclusively borrowed `mmap`ped region of `*mapped_len` bytes.
        Some(unsafe { from_raw_parts_mut(*mapped_ptr as *mut u8, *mapped_len) })
    }

    /// Ensures this slot holds an `mmap`ped POSIX shared-memory buffer and Wayland `wl_buffer` matching `(req_width, req_height, req_format)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Required physical pixel width.
    /// - `u32` - Required physical pixel height.
    /// - `u32` - Required Wayland shm pixel format.
    /// - `&mut ValueType` - Wayland pool/buffer transport.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - `Ok(())` when mapped and ready to write.
    fn ensure_allocated<ValueType>(
        &mut self,
        req_width: u32,
        req_height: u32,
        req_format: u32,
        ops: &mut ValueType,
    ) -> Result<(), PlatformError>
    where
        ValueType: WaylandShmCommitOps,
    {
        let Self {
            fd,
            mapped_ptr,
            mapped_len,
            width,
            height,
            stride,
            format,
            wl_pool,
            wl_buffer,
            busy,
            has_full_copy,
            pending_dirty_rects,
        } = self;
        let needed_stride: u32 = req_width.saturating_mul(4);
        let needed_bytes: usize = (needed_stride as usize).saturating_mul(req_height as usize);
        if *fd >= 0
            && *mapped_ptr != 0
            && *mapped_len == needed_bytes
            && *width == req_width
            && *height == req_height
            && *format == req_format
            && *wl_buffer != 0
        {
            return Ok(());
        }
        if *wl_pool != 0 || *wl_buffer != 0 {
            ops.destroy_pool_and_buffer(*wl_pool, *wl_buffer);
            *wl_pool = 0;
            *wl_buffer = 0;
        }
        linux_free_shm_file(*fd, *mapped_ptr, *mapped_len);
        *fd = -1;
        *mapped_ptr = 0;
        *mapped_len = 0;
        *has_full_copy = false;
        pending_dirty_rects.clear();
        let (new_fd, new_ptr, new_len): (i32, usize, usize) = linux_alloc_shm_file(needed_bytes)?;
        let flag_ptr: usize = (&raw const **busy) as usize;
        let desc: WaylandShmBufferDescriptor = WaylandShmBufferDescriptor::new(
            new_fd,
            new_len as i32,
            req_width as i32,
            req_height as i32,
            needed_stride as i32,
            req_format,
            flag_ptr,
        );
        match ops.create_pool_and_buffer(desc) {
            Ok((pool, buffer)) => {
                if buffer == 0 {
                    linux_free_shm_file(new_fd, new_ptr, new_len);
                    return Err(PlatformError::SurfaceError(
                        ERR_LINUX_WL_BUFFER_CREATE.to_string(),
                    ));
                }
                *fd = new_fd;
                *mapped_ptr = new_ptr;
                *mapped_len = new_len;
                *width = req_width;
                *height = req_height;
                *stride = needed_stride;
                *format = req_format;
                *wl_pool = pool;
                *wl_buffer = buffer;
                busy.store(false, Ordering::Release);
                Ok(())
            }
            Err(err) => {
                linux_free_shm_file(new_fd, new_ptr, new_len);
                Err(err)
            }
        }
    }
}

/// Static Wayland interface pointers reference immutable read-only C ABI metadata safe to share across threads.
unsafe impl Sync for WlInterfacePtr {}

/// Static Wayland protocol descriptor tables are immutable read-only C ABI metadata safe to share across threads.
unsafe impl Sync for WlMessageRaw {}

/// Static Wayland protocol interface descriptors are immutable read-only C ABI metadata safe to share across threads.
unsafe impl Sync for WlInterfaceRaw {}

/// Default initialization for `WaylandShmSwapchain` using opaque `WL_SHM_FORMAT_XRGB8888`.
impl Default for WaylandShmSwapchain {
    /// Creates an unallocated double-buffered Wayland shm swapchain.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized swapchain.
    fn default() -> Self {
        Self::with_format(WL_SHM_FORMAT_XRGB8888)
    }
}

/// Double-buffered Wayland `wl_shm` software presentation, dirty-rect copying, and release tracking.
impl WaylandShmSwapchain {
    /// Creates a double-buffered Wayland `wl_shm` swapchain targeting `pixel_format` (`XRGB8888` or `ARGB8888`).
    ///
    /// # Arguments
    ///
    /// - `u32` - Wayland shm pixel format code.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized double-buffered swapchain.
    #[must_use]
    pub fn with_format(pixel_format: u32) -> Self {
        Self::with_ring_slots(pixel_format, WL_SHM_SLOT_COUNT)
    }

    /// Creates a multi-buffered Wayland `wl_shm` swapchain with `slot_count` (`2..=4`) ring slots for uncapped throughput.
    ///
    /// # Arguments
    ///
    /// - `u32` - Wayland shm pixel format code (`XRGB8888` or `ARGB8888`).
    /// - `usize` - Number of shared-memory buffer slots in the ring (`2..=4`).
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized multi-buffered swapchain.
    #[must_use]
    pub fn with_ring_slots(pixel_format: u32, slot_count: usize) -> Self {
        let count: usize = slot_count.clamp(WL_SHM_SLOT_COUNT, 4);
        let mut slots: Vec<WaylandShmBufferSlot> = Vec::with_capacity(count);
        for _ in 0..count {
            slots.push(WaylandShmBufferSlot::default());
        }
        Self {
            slots,
            pixel_format,
            last_committed_slot: (count - 1) as u8,
            submitted_frames: 0,
            skipped_unchanged_frames: 0,
            failed_frames: 0,
        }
    }

    /// Marks buffer slot `slot` (`0` or `1`) as released by the compositor.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slot index (`0` or `1`).
    pub fn release_slot(&mut self, slot: usize) {
        let Self { slots, .. } = self;
        if let Some(target) = slots.get_mut(slot) {
            target.release();
        }
    }

    /// Returns whether buffer slot `slot` (`0` or `1`) is currently held busy by the compositor.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slot index (`0` or `1`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the slot is busy.
    #[must_use]
    pub fn is_slot_busy(&self, slot: usize) -> bool {
        let Self { slots, .. } = self;
        slots
            .get(slot)
            .map(WaylandShmBufferSlot::is_busy)
            .unwrap_or(false)
    }

    /// Returns an immutable slice over the `mmap`ped pixel bytes of slot `slot` (`0` or `1`), if allocated.
    ///
    /// # Arguments
    ///
    /// - `usize` - Slot index (`0` or `1`).
    ///
    /// # Returns
    ///
    /// - `Option<&[u8]>` - Mapped XRGB8888/ARGB8888 shared-memory bytes.
    #[must_use]
    pub fn slot_bytes(&self, slot: usize) -> Option<&[u8]> {
        let Self { slots, .. } = self;
        slots.get(slot).and_then(WaylandShmBufferSlot::mapped_bytes)
    }

    /// Presents `framebuffer` over Wayland `wl_shm` with double-buffering, dirty-rect copying, and explicit `Submitted`/`SkippedUnchanged`/`Failed` outcomes.
    ///
    /// # Arguments
    ///
    /// - `&Framebuffer` - Source RGBA8 framebuffer.
    /// - `DamageRegion` - Frame damage region.
    /// - `&mut ValueType` - Wayland shm/surface commit transport.
    ///
    /// # Returns
    ///
    /// - `Result<LinuxPresentTelemetry, PlatformError>` - Presentation telemetry on `Submitted` or `SkippedUnchanged`, or `Err` on `Failed`.
    pub fn present_framebuffer<ValueType>(
        &mut self,
        framebuffer: &Framebuffer,
        damage: DamageRegion,
        ops: &mut ValueType,
    ) -> Result<LinuxPresentTelemetry, PlatformError>
    where
        ValueType: WaylandShmCommitOps,
    {
        let Self {
            slots,
            pixel_format,
            last_committed_slot,
            submitted_frames,
            skipped_unchanged_frames,
            failed_frames,
        } = self;
        let fb_w: u32 = framebuffer.get_width();
        let fb_h: u32 = framebuffer.get_height();
        let required_bytes: usize = (fb_w as usize)
            .saturating_mul(fb_h as usize)
            .saturating_mul(4);
        if fb_w == 0 || fb_h == 0 || framebuffer.get_pixels().len() < required_bytes {
            *failed_frames = failed_frames.saturating_add(1);
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_INVALID_FRAMEBUFFER.to_string(),
            ));
        }
        let dirty_rects: Vec<(u32, u32, u32, u32)> =
            linux_normalize_damage_rects(framebuffer, damage);
        if dirty_rects.is_empty() {
            *skipped_unchanged_frames = skipped_unchanged_frames.saturating_add(1);
            return Ok(LinuxPresentTelemetry {
                mode: LinuxPresentationMode::WaylandShmSoftware,
                outcome: LinuxPresentOutcome::SkippedUnchanged,
                cpu_mirror_active: true,
                upload_bytes: 0,
                dirty_rect_count: 0,
                committed_buffer_slot: *last_committed_slot,
                submitted_frames: *submitted_frames,
                skipped_unchanged_frames: *skipped_unchanged_frames,
                failed_frames: *failed_frames,
            });
        }
        if let Err(err) = ops.dispatch_pending() {
            *failed_frames = failed_frames.saturating_add(1);
            return Err(err);
        }
        let slot_count: usize = slots.len().max(1);
        let start_slot: usize = ((*last_committed_slot as usize) + 1) % slot_count;
        let mut chosen_opt: Option<usize> = None;
        for offset in 0..slot_count {
            let candidate: usize = (start_slot + offset) % slot_count;
            if !slots[candidate].is_busy() {
                chosen_opt = Some(candidate);
                break;
            }
        }
        let chosen_idx: usize = match chosen_opt {
            Some(idx) => idx,
            None => {
                *failed_frames = failed_frames.saturating_add(1);
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_WL_NO_FREE_BUFFER.to_string(),
                ));
            }
        };
        let slot: &mut WaylandShmBufferSlot = &mut slots[chosen_idx];
        if let Err(err) = slot.ensure_allocated(fb_w, fb_h, *pixel_format, ops) {
            *failed_frames = failed_frames.saturating_add(1);
            return Err(err);
        }
        let copy_rects: Vec<(u32, u32, u32, u32)> = if !slot.has_full_copy {
            vec![(0, 0, fb_w, fb_h)]
        } else {
            let mut merged: Vec<(u32, u32, u32, u32)> =
                Vec::with_capacity(slot.pending_dirty_rects.len() + dirty_rects.len());
            for &(px, py, pw, ph) in slot.pending_dirty_rects.iter() {
                if px < fb_w && py < fb_h {
                    let cw: u32 = pw.min(fb_w - px);
                    let ch: u32 = ph.min(fb_h - py);
                    if cw > 0 && ch > 0 {
                        merged.push((px, py, cw, ch));
                    }
                }
            }
            merged.extend_from_slice(&dirty_rects);
            merged
        };
        let stride: usize = slot.stride as usize;
        let buffer_handle: usize = slot.wl_buffer;
        let fmt: u32 = *pixel_format;
        let upload_bytes: u64 = match slot.mapped_bytes_mut() {
            Some(dst) => linux_copy_rgba_to_wayland_shm(framebuffer, dst, stride, &copy_rects, fmt),
            None => {
                *failed_frames = failed_frames.saturating_add(1);
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_WL_SHM_ALLOC.to_string(),
                ));
            }
        };
        let wl_damage: Vec<(i32, i32, i32, i32)> = dirty_rects
            .iter()
            .map(
                |&(pos_x, pos_y, width_val, height_val): &(u32, u32, u32, u32)| {
                    (
                        pos_x as i32,
                        pos_y as i32,
                        width_val as i32,
                        height_val as i32,
                    )
                },
            )
            .collect();
        if let Err(err) = ops.attach_damage_commit_flush(buffer_handle, &wl_damage) {
            slot.has_full_copy = false;
            slot.pending_dirty_rects.clear();
            *failed_frames = failed_frames.saturating_add(1);
            return Err(err);
        }
        slot.has_full_copy = true;
        slot.pending_dirty_rects.clear();
        slot.mark_busy();
        for (idx, other) in slots.iter_mut().enumerate() {
            if idx != chosen_idx && other.has_full_copy {
                other.pending_dirty_rects.extend_from_slice(&dirty_rects);
                if other.pending_dirty_rects.len() > 64 {
                    other.pending_dirty_rects.clear();
                    other.has_full_copy = false;
                }
            }
        }
        *last_committed_slot = chosen_idx as u8;
        *submitted_frames = submitted_frames.saturating_add(1);
        Ok(LinuxPresentTelemetry {
            mode: LinuxPresentationMode::WaylandShmSoftware,
            outcome: LinuxPresentOutcome::Submitted,
            cpu_mirror_active: true,
            upload_bytes,
            dirty_rect_count: wl_damage.len() as u32,
            committed_buffer_slot: chosen_idx as u8,
            submitted_frames: *submitted_frames,
            skipped_unchanged_frames: *skipped_unchanged_frames,
            failed_frames: *failed_frames,
        })
    }
}

/// Native `libwayland-client.so.0` protocol marshaling for `WaylandShmCommitOps`.
impl WaylandShmCommitOps for NativeWaylandShmTransport {
    /// Allocates a `wl_shm_pool` and `wl_buffer` over `libwayland-client.so.0` and binds `WL_BUFFER_LISTENER`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable native Wayland transport.
    /// - `WaylandShmBufferDescriptor` - Shared-memory FD, geometry, format, and release flag pointer.
    ///
    /// # Returns
    ///
    /// - `Result<(usize, usize), PlatformError>` - `(wl_shm_pool*, wl_buffer*)` handles on success.
    fn create_pool_and_buffer(
        &mut self,
        desc: WaylandShmBufferDescriptor,
    ) -> Result<(usize, usize), PlatformError> {
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if self.get_display() == 0
            || self.get_surface() == 0
            || self.get_wl_shm() == 0
            || wl.proxy_marshal_flags == 0
            || wl.shm_pool_interface == 0
            || wl.buffer_interface == 0
        {
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SURFACE_MISSING.to_string(),
            ));
        }
        // SAFETY: Invokes `wl_proxy_marshal_flags` for `wl_shm.create_pool` and `wl_shm_pool.create_buffer` using exact Wayland C ABI.
        unsafe {
            let marshal_pool: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                *mut c_void,
                i32,
                i32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let pool: *mut c_void = marshal_pool(
                self.get_wl_shm() as *mut c_void,
                WL_OPCODE_SHM_CREATE_POOL,
                wl.shm_pool_interface as *const c_void,
                WL_SHM_MAX_VERSION,
                0,
                null_mut(),
                desc.get_fd(),
                desc.get_size(),
            );
            if pool.is_null() {
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_WL_BUFFER_CREATE.to_string(),
                ));
            }
            let marshal_buffer: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                *mut c_void,
                i32,
                i32,
                i32,
                i32,
                u32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let buffer: *mut c_void = marshal_buffer(
                pool,
                WL_OPCODE_SHM_POOL_CREATE_BUFFER,
                wl.buffer_interface as *const c_void,
                WL_SHM_MAX_VERSION,
                0,
                null_mut(),
                0,
                desc.get_width(),
                desc.get_height(),
                desc.get_stride(),
                desc.get_format(),
            );
            if buffer.is_null() {
                self.destroy_pool_and_buffer(pool as usize, 0);
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_WL_BUFFER_CREATE.to_string(),
                ));
            }
            if wl.proxy_add_listener != 0 && desc.get_release_flag_ptr() != 0 {
                let add_listener: unsafe extern "C" fn(
                    *mut c_void,
                    *const c_void,
                    *mut c_void,
                ) -> i32 = transmute(wl.proxy_add_listener as *const c_void);
                let _: i32 = add_listener(
                    buffer,
                    (&raw const WL_BUFFER_LISTENER).cast::<c_void>(),
                    desc.get_release_flag_ptr() as *mut c_void,
                );
            }
            Ok((pool as usize, buffer as usize))
        }
    }

    /// Calls `wl_surface_attach`, `wl_surface_damage_buffer` per dirty rect, `wl_surface_commit`, and `wl_display_flush`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable native Wayland transport.
    /// - `usize` - Live `wl_buffer*` handle.
    /// - `&[(i32, i32, i32, i32)]` - Buffer-space damage rectangles.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - `Err` on missing handles, flush failure, or `wl_display_get_error != 0`.
    fn attach_damage_commit_flush(
        &mut self,
        buffer: usize,
        damage_rects: &[(i32, i32, i32, i32)],
    ) -> Result<(), PlatformError> {
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if self.get_display() == 0
            || self.get_surface() == 0
            || buffer == 0
            || wl.proxy_marshal_flags == 0
            || wl.display_flush == 0
        {
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SURFACE_MISSING.to_string(),
            ));
        }
        let surface_ver: u32 = self.get_surface_version().max(1);
        let buffer_scale: i32 = self.get_buffer_scale().max(1);
        let damage_opcode: u32 = if surface_ver >= WL_COMPOSITOR_MAX_VERSION {
            WL_OPCODE_SURFACE_DAMAGE_BUFFER
        } else {
            WL_OPCODE_SURFACE_DAMAGE
        };
        // SAFETY: Marshals `wl_surface.set_buffer_scale`, `wl_surface.attach`, `wl_surface.damage_buffer`/`damage`, `wl_surface.commit`, and `wl_display_flush`.
        unsafe {
            let surface_ptr: *mut c_void = self.get_surface() as *mut c_void;
            if surface_ver >= WL_SURFACE_BUFFER_SCALE_MIN_VERSION {
                let marshal_scale: unsafe extern "C" fn(
                    *mut c_void,
                    u32,
                    *const c_void,
                    u32,
                    u32,
                    i32,
                ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
                let _: *mut c_void = marshal_scale(
                    surface_ptr,
                    WL_OPCODE_SURFACE_SET_BUFFER_SCALE,
                    null(),
                    surface_ver,
                    0,
                    buffer_scale,
                );
            }
            let marshal_attach: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                *mut c_void,
                i32,
                i32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let _: *mut c_void = marshal_attach(
                surface_ptr,
                WL_OPCODE_SURFACE_ATTACH,
                null(),
                surface_ver,
                0,
                buffer as *mut c_void,
                0,
                0,
            );
            let marshal_damage: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
                i32,
                i32,
                i32,
                i32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            for &(pos_x, pos_y, width_val, height_val) in damage_rects.iter() {
                let _: *mut c_void = marshal_damage(
                    surface_ptr,
                    damage_opcode,
                    null(),
                    surface_ver,
                    0,
                    pos_x,
                    pos_y,
                    width_val,
                    height_val,
                );
            }
            let marshal_commit: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            let _: *mut c_void = marshal_commit(
                surface_ptr,
                WL_OPCODE_SURFACE_COMMIT,
                null(),
                surface_ver,
                0,
            );
            let wl_flush: unsafe extern "C" fn(*mut c_void) -> i32 =
                transmute(wl.display_flush as *const c_void);
            let flushed: i32 = wl_flush(self.get_display() as *mut c_void);
            if flushed < 0 {
                return Err(PlatformError::SurfaceError(
                    ERR_LINUX_WL_DISPLAY_FLUSH.to_string(),
                ));
            }
            if wl.display_get_error != 0 {
                let get_err: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_get_error as *const c_void);
                if get_err(self.get_display() as *mut c_void) != 0 {
                    return Err(PlatformError::SurfaceError(
                        ERR_LINUX_WL_DISPLAY_FLUSH.to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Dispatches pending incoming Wayland compositor events such as `wl_buffer.release`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable native Wayland transport.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - `Err` on missing display or protocol error.
    fn dispatch_pending(&mut self) -> Result<(), PlatformError> {
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if self.get_display() == 0 || self.get_surface() == 0 || self.get_wl_shm() == 0 {
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_WL_SURFACE_MISSING.to_string(),
            ));
        }
        if wl.display_dispatch_pending != 0 {
            // SAFETY: Non-blocking dispatch of queued Wayland events on a live `wl_display*`.
            unsafe {
                let dispatch: unsafe extern "C" fn(*mut c_void) -> i32 =
                    transmute(wl.display_dispatch_pending as *const c_void);
                if dispatch(self.get_display() as *mut c_void) < 0 {
                    return Err(PlatformError::SurfaceError(
                        ERR_LINUX_WL_DISPLAY_FLUSH.to_string(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Destroys a previously allocated `wl_buffer*` and `wl_shm_pool*` pair cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable native Wayland transport.
    /// - `usize` - `wl_shm_pool*` proxy handle.
    /// - `usize` - `wl_buffer*` proxy handle.
    fn destroy_pool_and_buffer(&mut self, pool: usize, buffer: usize) {
        let wl: &LinuxWaylandSyms = linux_wayland_syms();
        if wl.proxy_marshal_flags == 0 {
            return;
        }
        // SAFETY: Sends `wl_buffer.destroy` and `wl_shm_pool.destroy` with `WL_MARSHAL_FLAG_DESTROY`.
        unsafe {
            let marshal_destroy: unsafe extern "C" fn(
                *mut c_void,
                u32,
                *const c_void,
                u32,
                u32,
            ) -> *mut c_void = transmute(wl.proxy_marshal_flags as *const c_void);
            if buffer != 0 {
                let _: *mut c_void = marshal_destroy(
                    buffer as *mut c_void,
                    WL_OPCODE_BUFFER_DESTROY,
                    null(),
                    WL_SHM_MAX_VERSION,
                    WL_MARSHAL_FLAG_DESTROY,
                );
            }
            if pool != 0 {
                let _: *mut c_void = marshal_destroy(
                    pool as *mut c_void,
                    WL_OPCODE_SHM_POOL_DESTROY,
                    null(),
                    WL_SHM_MAX_VERSION,
                    WL_MARSHAL_FLAG_DESTROY,
                );
            }
        }
    }
}

/// Wayland `wl_shm` swapchain accessors on `LinuxWindowRecord`.
impl LinuxWindowRecord {
    /// Returns (initializing on demand) the shared double-buffered `WaylandShmSwapchain` handle for this window.
    ///
    /// # Returns
    ///
    /// - `Arc<RwLock<WaylandShmSwapchain>>` - Shared Wayland shm swapchain handle.
    pub(crate) fn wayland_shm_handle(&mut self) -> Arc<RwLock<WaylandShmSwapchain>> {
        let Self { wayland_shm, .. } = self;
        Arc::clone(wayland_shm.get_or_insert_with(|| {
            Arc::new(RwLock::new(WaylandShmSwapchain::with_ring_slots(
                WL_SHM_FORMAT_XRGB8888,
                3,
            )))
        }))
    }
}

/// Releases GLES3 textures/buffers/program, EGL context/surface/display, and `wl_egl_window` on drop.
impl Drop for LinuxEglGlesSurface {
    /// Destroys all owned GLES3 and EGL handles cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable EGL/GLES3 surface being destroyed.
    fn drop(&mut self) {
        linux_egl_destroy_surface(self);
    }
}

/// Default initialization for `LinuxPlatform`.
impl Default for LinuxPlatform {
    /// Creates an empty Linux X11 / Wayland platform backend with a non-blocking wakeup pipe for `poll()`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Linux backend.
    fn default() -> Self {
        let (wake_read_fd, wake_write_fd): (i32, i32) = linux_create_wake_pipe();
        if wake_write_fd >= 0 {
            LINUX_ACTIVE_WAKE_WRITE_FD.store(wake_write_fd, Ordering::Release);
        }
        Self {
            next_id: 1,
            x11_lib: 0,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            pump_paused: false,
            wake_read_fd,
            wake_write_fd,
            active_present_mode: PresentMode::VSync,
            last_theme: detect_linux_system_theme(),
            last_system_poll: Instant::now(),
            ime_windows: HashMap::new(),
        }
    }
}

/// X11/Wayland system event injection and Wayland VSync/output callbacks for `LinuxPlatform`.
impl LinuxPlatform {
    /// Enqueues a normalized Linux `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `SystemEvent` - System event to enqueue.
    pub fn push_system_event(&mut self, event: SystemEvent) {
        self.get_mut_pending_events()
            .push(WindowEvent::System(event));
    }

    /// Applies an observed Linux desktop `ThemeMode`, updating cached window states and enqueuing `ThemeChanged` when it flips.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `ThemeMode` - Newly observed Linux desktop appearance mode.
    pub(crate) fn apply_system_theme(&mut self, cur_theme: ThemeMode) {
        let Self {
            windows,
            pending_events,
            last_theme,
            ..
        } = self;
        if cur_theme == *last_theme {
            return;
        }
        *last_theme = cur_theme;
        let mut primary_wid: Option<WindowId> = None;
        for (wid, rec) in windows.iter_mut() {
            if primary_wid.is_none() {
                primary_wid = Some(*wid);
            }
            rec.get_mut_state().set_system_theme(cur_theme);
        }
        if let Some(wid) = primary_wid {
            pending_events.push(WindowEvent::ThemeChanged(wid, cur_theme));
        } else {
            pending_events.push(WindowEvent::System(SystemEvent::ThemeChanged(cur_theme)));
        }
    }

    /// Polls live Linux desktop appearance on a throttled interval and enqueues `ThemeChanged` when it flips.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    pub(crate) fn sync_system_theme_if_due(&mut self) {
        {
            let Self {
                last_system_poll, ..
            } = self;
            if last_system_poll.elapsed() < Duration::from_millis(LINUX_SYSTEM_POLL_INTERVAL_MS) {
                return;
            }
            *last_system_poll = Instant::now();
        }
        let cur_theme: ThemeMode = detect_linux_system_theme();
        self.apply_system_theme(cur_theme);
    }

    /// Records a Wayland `wl_output.mode` refresh rate in millihertz (e.g. `240000` -> `240Hz`) for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    /// - `u32` - Output refresh rate in millihertz.
    pub fn on_wayland_output_mode(&mut self, id: WindowId, refresh_milli_hz: u32) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_output_refresh_milli_hz(refresh_milli_hz);
            let hz: f32 = ((refresh_milli_hz as f32) / 1000.0).max(MIN_REFRESH_RATE_HZ);
            rec.get_mut_state()
                .get_mut_display()
                .set_refresh_rate_hz(hz.round() as u32);
        }
    }

    /// Handles a Wayland `wl_surface::frame` done callback and schedules a redraw when active.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    pub fn on_wayland_frame_callback(&mut self, id: WindowId) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_frame_callback_pending(false);
        }
        if !self.get_pump_paused() {
            self.get_mut_pending_events()
                .push(WindowEvent::RedrawRequested(id));
        }
    }

    /// Records a Wayland `wp_presentation` feedback timestamp in nanoseconds for `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    /// - `u64` - Compositor presentation timestamp in nanoseconds.
    pub fn on_wayland_presentation_feedback(&mut self, id: WindowId, timestamp_ns: u64) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            rec.set_wayland_presentation_time_ns(timestamp_ns);
        }
    }

    /// Marks Wayland shm double-buffer slot `slot` (`0` or `1`) as released by the compositor for window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Wayland window identifier.
    /// - `usize` - Released double-buffer slot index (`0` or `1`).
    pub fn on_wayland_buffer_release(&mut self, id: WindowId, slot: usize) {
        if let Some(rec) = self.get_mut_windows().get_mut(&id) {
            let shm_arc: Arc<RwLock<WaylandShmSwapchain>> = rec.wayland_shm_handle();
            if let Ok(mut guard) = shm_arc.try_write() {
                guard.release_slot(slot);
            }
        }
    }

    /// Returns whether a CPU software framebuffer mirror is currently active on Linux window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Linux window identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when presenting via Wayland `wl_shm` or X11 software blitting; `false` when direct GPU Vulkan WSI is active.
    #[must_use]
    pub fn cpu_mirror_active(&self, id: WindowId) -> bool {
        self.get_windows()
            .get(&id)
            .map(LinuxWindowRecord::get_cpu_mirror_active)
            .unwrap_or(true)
    }

    /// Returns the most recent Linux presentation telemetry snapshot for window `id`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Linux window identifier.
    ///
    /// # Returns
    ///
    /// - `Option<LinuxPresentTelemetry>` - Latest presentation telemetry, if the window exists.
    #[must_use]
    pub fn last_present_telemetry(&self, id: WindowId) -> Option<LinuxPresentTelemetry> {
        self.get_windows()
            .get(&id)
            .map(LinuxWindowRecord::get_last_telemetry)
    }

    /// Presents `framebuffer` (or only `damage`) on Linux window `id` and returns explicit `Submitted`/`SkippedUnchanged`/`Failed` telemetry.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `DamageRegion` - Damaged pixel region updated this frame.
    ///
    /// # Returns
    ///
    /// - `Result<LinuxPresentTelemetry, PlatformError>` - Presentation telemetry on commit or skip; `Err` on failure.
    pub fn present_framebuffer_with_outcome(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        damage: DamageRegion,
    ) -> Result<LinuxPresentTelemetry, PlatformError> {
        let (res, should_map, display, window): (
            Result<LinuxPresentTelemetry, PlatformError>,
            bool,
            usize,
            u64,
        ) = {
            let rec: &mut LinuxWindowRecord = self
                .get_mut_windows()
                .get_mut(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let present_res: Result<LinuxPresentTelemetry, PlatformError> =
                linux_present_window_region(rec, framebuffer, damage);
            let should_map_x11: bool =
                !rec.get_is_wayland() && !rec.get_revealed() && rec.get_config().get_visible();
            (
                present_res,
                should_map_x11,
                rec.get_display(),
                rec.get_window(),
            )
        };
        if let Ok(telemetry) = res {
            if telemetry.get_outcome() == LinuxPresentOutcome::Submitted && should_map {
                linux_x11_map_window(display, window);
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    rec.set_revealed(true);
                }
            }
            Ok(telemetry)
        } else {
            res
        }
    }

    /// Signals the non-blocking Linux wakeup pipe so a thread blocked in `poll(display_fd, wakeup_pipe)` resumes immediately.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Linux platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the wakeup byte was written to the pipe.
    pub fn wake_event_loop(&self) -> bool {
        linux_signal_wake_pipe(self.get_wake_write_fd())
    }

    /// Presents a compiled `DirectGpuFrameBatch` directly via dynamically loaded EGL + GLES3 (`glDrawArraysInstanced`) over Wayland (`wl_egl_window`) or X11 (`Window`) with `wl_surface.frame` VSync pacing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform backend.
    /// - `WindowId` - Target Linux window handle.
    /// - `&DirectGpuFrameBatch` - Compiled 64-byte `GpuPrimitiveInstance` batch and atlas updates.
    ///
    /// # Returns
    ///
    /// - `Result<LinuxPresentTelemetry, PlatformError>` - Direct GPU telemetry (`cpu_mirror_active = false`, `upload_bytes = 0`), or `Err` so caller falls back cleanly to `wl_shm` / X11 software.
    pub fn present_direct_gpu_batch(
        &mut self,
        id: WindowId,
        batch: &DirectGpuFrameBatch,
    ) -> Result<LinuxPresentTelemetry, PlatformError> {
        let (is_wayland, display, window, should_map, existing_egl): (
            bool,
            usize,
            u64,
            bool,
            Option<Arc<RwLock<LinuxEglGlesSurface>>>,
        ) = {
            let rec: &LinuxWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let LinuxWindowRecord { egl_gles, .. } = rec;
            (
                rec.get_is_wayland(),
                rec.get_display(),
                rec.get_window(),
                !rec.get_is_wayland() && !rec.get_revealed() && rec.get_config().get_visible(),
                egl_gles.clone(),
            )
        };
        let egl_arc: Arc<RwLock<LinuxEglGlesSurface>> = match existing_egl {
            Some(surf) => surf,
            None => {
                let created: LinuxEglGlesSurface = linux_egl_create_surface(
                    is_wayland,
                    display,
                    window,
                    batch.get_viewport_width(),
                    batch.get_viewport_height(),
                )
                .ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_LINUX_EGL_UNAVAILABLE.to_string())
                })?;
                let wrapped: Arc<RwLock<LinuxEglGlesSurface>> = Arc::new(RwLock::new(created));
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let LinuxWindowRecord { egl_gles, .. } = rec;
                    *egl_gles = Some(wrapped.clone());
                }
                wrapped
            }
        };
        let wl_surface: usize = if is_wayland { window as usize } else { 0 };
        {
            let mut guard: RwLockWriteGuard<'_, LinuxEglGlesSurface> = safe_rwlock_write(&egl_arc)
                .ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                })?;
            linux_egl_present_batch(&mut guard, wl_surface, batch)?;
        }
        if should_map {
            linux_x11_map_window(display, window);
        }
        let rec: &mut LinuxWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if should_map {
            rec.set_revealed(true);
        }
        let mut telemetry: LinuxPresentTelemetry = rec.get_last_telemetry();
        telemetry.set_mode(LinuxPresentationMode::GpuDirect);
        telemetry.set_outcome(LinuxPresentOutcome::Submitted);
        telemetry.set_cpu_mirror_active(false);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_submitted_frames(telemetry.get_submitted_frames().saturating_add(1));
        rec.set_presentation_mode(LinuxPresentationMode::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(telemetry);
        Ok(telemetry)
    }

    /// Returns `true` when an EGL error code indicates surface, native window, or context loss requiring recreation.
    ///
    /// # Arguments
    ///
    /// - `u32` - Error code returned by `eglGetError`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `EGL_CONTEXT_LOST`, `EGL_BAD_SURFACE`, or `EGL_BAD_NATIVE_WINDOW`.
    #[must_use]
    pub fn is_egl_device_lost_error(err: u32) -> bool {
        linux_egl_error_is_device_lost(err)
    }

    /// Translates a direct EGL submission result into a `GpuPresentReceipt`, releasing stale `egl_gles` handles on device loss.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Linux window handle.
    /// - `Result<(LinuxPresentTelemetry, usize, usize), PlatformError>` - Direct EGL submission outcome.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Receipt signaling success, fallback, or device-lost recovery.
    pub(crate) fn map_gpu_present_result(
        &mut self,
        id: WindowId,
        res: Result<(LinuxPresentTelemetry, usize, usize), PlatformError>,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        match res {
            Ok((_, draw_calls, uploaded_instances)) => Ok(GpuPresentReceipt::new(
                true,
                draw_calls,
                uploaded_instances,
                0,
                0,
                false,
            )),
            Err(PlatformError::SurfaceError(msg)) if msg == ERR_LINUX_EGL_DEVICE_LOST => {
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let LinuxWindowRecord { egl_gles, .. } = rec;
                    *egl_gles = None;
                }
                Ok(GpuPresentReceipt::new(false, 0, 0, 0, 0, true))
            }
            Err(PlatformError::SurfaceError(_)) => Ok(GpuPresentReceipt::default()),
            Err(err) => Err(err),
        }
    }

    /// Presents a complete `GpuFrameSubmission` directly via Linux EGL/GLES3 including `DirectGpuScenePass` (`OceanFluid` + `World3d`) and dirty-subrect atlas uploads.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Linux window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU batches, optional scene pass, and incremental atlas uploads.
    ///
    /// # Returns
    ///
    /// - `Result<(LinuxPresentTelemetry, usize, usize), PlatformError>` - Direct GPU telemetry plus `(draw_calls, uploaded_instances)`.
    pub fn present_direct_gpu_submission(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<(LinuxPresentTelemetry, usize, usize), PlatformError> {
        let (is_wayland, display, window, should_map, existing_egl): (
            bool,
            usize,
            u64,
            bool,
            Option<Arc<RwLock<LinuxEglGlesSurface>>>,
        ) = {
            let rec: &LinuxWindowRecord = self
                .get_windows()
                .get(&id)
                .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
            let LinuxWindowRecord { egl_gles, .. } = rec;
            (
                rec.get_is_wayland(),
                rec.get_display(),
                rec.get_window(),
                !rec.get_is_wayland() && !rec.get_revealed() && rec.get_config().get_visible(),
                egl_gles.clone(),
            )
        };
        let egl_arc: Arc<RwLock<LinuxEglGlesSurface>> = match existing_egl {
            Some(surf) => surf,
            None => {
                let created: LinuxEglGlesSurface = linux_egl_create_surface(
                    is_wayland,
                    display,
                    window,
                    submission.get_width(),
                    submission.get_height(),
                )
                .ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_LINUX_EGL_UNAVAILABLE.to_string())
                })?;
                let wrapped: Arc<RwLock<LinuxEglGlesSurface>> = Arc::new(RwLock::new(created));
                if let Some(rec) = self.get_mut_windows().get_mut(&id) {
                    let LinuxWindowRecord { egl_gles, .. } = rec;
                    *egl_gles = Some(wrapped.clone());
                }
                wrapped
            }
        };
        let wl_surface: usize = if is_wayland { window as usize } else { 0 };
        let (draw_calls, uploaded_instances): (usize, usize) = {
            let mut guard: RwLockWriteGuard<'_, LinuxEglGlesSurface> = safe_rwlock_write(&egl_arc)
                .ok_or_else(|| {
                    PlatformError::SurfaceError(ERR_SURFACE_LOCK_CONTENDED.to_string())
                })?;
            linux_egl_present_submission(&mut guard, wl_surface, submission)?
        };
        if should_map {
            linux_x11_map_window(display, window);
        }
        let rec: &mut LinuxWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        if should_map {
            rec.set_revealed(true);
        }
        let mut telemetry: LinuxPresentTelemetry = rec.get_last_telemetry();
        telemetry.set_mode(LinuxPresentationMode::GpuDirect);
        telemetry.set_outcome(LinuxPresentOutcome::Submitted);
        telemetry.set_cpu_mirror_active(false);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_submitted_frames(telemetry.get_submitted_frames().saturating_add(1));
        rec.set_presentation_mode(LinuxPresentationMode::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(telemetry);
        Ok((telemetry, draw_calls, uploaded_instances))
    }

    /// Records a direct Vulkan WSI GPU presentation on Wayland (`VK_KHR_wayland_surface`) or X11 (`VK_KHR_xlib_surface`) with `cpu_mirror_active = false`.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target Linux window handle.
    ///
    /// # Returns
    ///
    /// - `Result<LinuxPresentTelemetry, PlatformError>` - Direct GPU telemetry (`cpu_mirror_active = false`), or `Err` when WSI is unavailable.
    pub fn present_gpu_direct_hook(
        &mut self,
        id: WindowId,
    ) -> Result<LinuxPresentTelemetry, PlatformError> {
        let rec: &mut LinuxWindowRecord = self
            .get_mut_windows()
            .get_mut(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
        let wsi_ready: bool = if rec.get_is_wayland() {
            rec.get_wayland_vulkan_wsi() && rec.get_display() != 0 && rec.get_window() != 0
        } else {
            rec.get_xlib_vulkan_wsi() && rec.get_display() != 0 && rec.get_window() != 0
        };
        let mut telemetry: LinuxPresentTelemetry = rec.get_last_telemetry();
        if !wsi_ready {
            telemetry.set_mode(LinuxPresentationMode::GpuDirect);
            telemetry.set_outcome(LinuxPresentOutcome::Failed);
            telemetry.set_upload_bytes(0);
            telemetry.set_dirty_rect_count(0);
            telemetry.set_failed_frames(telemetry.get_failed_frames().saturating_add(1));
            rec.set_last_telemetry(telemetry);
            return Err(PlatformError::SurfaceError(
                ERR_LINUX_GPU_DIRECT_UNAVAILABLE.to_string(),
            ));
        }
        telemetry.set_mode(LinuxPresentationMode::GpuDirect);
        telemetry.set_outcome(LinuxPresentOutcome::Submitted);
        telemetry.set_cpu_mirror_active(false);
        telemetry.set_upload_bytes(0);
        telemetry.set_dirty_rect_count(0);
        telemetry.set_submitted_frames(telemetry.get_submitted_frames().saturating_add(1));
        rec.set_presentation_mode(LinuxPresentationMode::GpuDirect);
        rec.set_cpu_mirror_active(false);
        rec.set_last_telemetry(telemetry);
        Ok(telemetry)
    }
}

/// `WindowController` implementation for Linux X11 / Wayland.
impl WindowController for LinuxPlatform {
    /// Applies a `WindowCommand` onto the native X11 or Wayland window.
    ///
    /// # Arguments
    ///
    /// - `WindowCommand` - Command to apply.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Execution status.
    fn apply_command(&mut self, command: WindowCommand) -> Result<(), PlatformError> {
        match command {
            WindowCommand::SetTitle(id, title) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if !rec.get_is_wayland() {
                    linux_x11_set_title(rec.get_display(), rec.get_window(), &title);
                } else {
                    linux_wayland_set_title(rec.get_xdg_toplevel(), &title);
                }
                rec.get_mut_config().set_title(title);
                Ok(())
            }
            WindowCommand::SetSize(id, width, height) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let width_val: u32 = width.max(1);
                let height_val: u32 = height.max(1);
                let scale: f32 = clamp_viewport_scale(rec.get_state().get_scale_factor());
                let phys_w: u32 = compute_lossless_physical_dim(f64::from(width_val), scale);
                let phys_h: u32 = compute_lossless_physical_dim(f64::from(height_val), scale);
                if !rec.get_is_wayland() {
                    linux_x11_resize(rec.get_display(), rec.get_window(), phys_w, phys_h);
                }
                rec.get_mut_config().set_width(width_val);
                rec.get_mut_config().set_height(height_val);
                rec.get_mut_state().set_logical_width(width_val as f32);
                rec.get_mut_state().set_logical_height(height_val as f32);
                rec.get_mut_state().set_physical_width(phys_w);
                rec.get_mut_state().set_physical_height(phys_h);
                self.get_mut_pending_events()
                    .push(WindowEvent::Resized(id, width_val, height_val, scale));
                Ok(())
            }
            WindowCommand::Close(id) => {
                let mut rec: LinuxWindowRecord = self
                    .get_mut_windows()
                    .remove(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let ime_opt: Option<LinuxImeWindowState> = self.get_mut_ime_windows().remove(&id);
                {
                    let LinuxWindowRecord {
                        egl_gles,
                        wayland_shm,
                        ..
                    } = &mut rec;
                    *egl_gles = None;
                    *wayland_shm = None;
                }
                if rec.get_is_wayland() {
                    if let Some(mut ime) = ime_opt {
                        WaylandImeWire::from_wayland_syms(linux_wayland_syms())
                            .destroy_ime(&mut ime);
                    }
                    linux_wayland_destroy_xdg_proxies(
                        rec.get_xdg_toplevel(),
                        rec.get_xdg_surface(),
                    );
                    linux_wayland_disconnect(rec.get_display());
                } else {
                    if let Some(ime) = ime_opt {
                        LinuxImeWindowState::x11_destroy_ime(linux_x11_syms(), ime.xim, ime.xic);
                    }
                    linux_x11_destroy(rec.get_display(), rec.get_window());
                }
                if self.get_windows().is_empty()
                    && (self.get_wake_read_fd() >= 0 || self.get_wake_write_fd() >= 0)
                {
                    let prev_write_fd: i32 = self.get_wake_write_fd();
                    if prev_write_fd >= 0 {
                        let _: Result<i32, i32> = LINUX_ACTIVE_WAKE_WRITE_FD.compare_exchange(
                            prev_write_fd,
                            -1,
                            Ordering::AcqRel,
                            Ordering::Acquire,
                        );
                    }
                    linux_close_wake_pipe(self.get_wake_read_fd(), prev_write_fd);
                    self.set_wake_read_fd(-1);
                    self.set_wake_write_fd(-1);
                }
                Ok(())
            }
            WindowCommand::SetRenderMode(id, mode) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().get_mut_render().set_mode(mode);
                Ok(())
            }
            WindowCommand::RequestRedraw(id) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                self.get_mut_pending_events()
                    .push(WindowEvent::RedrawRequested(id));
                Ok(())
            }
            WindowCommand::SetFullscreen(id, mode) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_fullscreen(mode);
                rec.get_mut_state().set_fullscreen(mode);
                Ok(())
            }
            WindowCommand::SetCursor(id, cursor) => {
                let rec: &LinuxWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                if !rec.get_is_wayland() {
                    linux_x11_set_cursor(rec.get_display(), rec.get_window(), cursor);
                }
                Ok(())
            }
            WindowCommand::SetPointerLock(id, locked) => {
                let (changed, next_locked): (bool, bool) = {
                    let rec: &mut LinuxWindowRecord = self
                        .get_mut_windows()
                        .get_mut(&id)
                        .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                    let prev_locked: bool = rec.get_pointer_locked();
                    let (actual_locked, center): (bool, (i32, i32)) = if !rec.get_is_wayland() {
                        linux_x11_set_pointer_lock(
                            rec.get_display(),
                            rec.get_window(),
                            rec.get_state().get_physical_width(),
                            rec.get_state().get_physical_height(),
                            locked,
                        )
                    } else {
                        (false, (0, 0))
                    };
                    rec.set_pointer_locked(actual_locked);
                    rec.set_pointer_lock_center(center);
                    (actual_locked != prev_locked, actual_locked)
                };
                if changed {
                    self.get_mut_pending_events()
                        .push(WindowEvent::PointerLockChanged(id, next_locked));
                }
                Ok(())
            }
            WindowCommand::SetIme(id, enabled, rect) => {
                let rec: &LinuxWindowRecord = self
                    .get_windows()
                    .get(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                let (is_wl, dpy, sc): (bool, usize, f32) = (
                    rec.get_is_wayland(),
                    rec.get_display(),
                    rec.get_state().get_scale_factor(),
                );
                if let Some(ime) = self.get_mut_ime_windows().get_mut(&id) {
                    if is_wl {
                        if let Some(st) = ime.wl_ime_state.as_ref() {
                            WaylandImeWire::from_wayland_syms(linux_wayland_syms()).set_ime(
                                (dpy, ime.wl_text_input),
                                st,
                                enabled,
                                rect,
                            );
                        }
                    } else {
                        let was: bool = replace(&mut ime.x11_ime_enabled, enabled);
                        LinuxImeWindowState::x11_set_ime(
                            linux_x11_syms(),
                            (dpy, ime.xic),
                            (was, enabled),
                            rect,
                            sc,
                        );
                    }
                }
                Ok(())
            }
            WindowCommand::SetVisible(id, visible) => {
                let rec: &mut LinuxWindowRecord = self
                    .get_mut_windows()
                    .get_mut(&id)
                    .ok_or(PlatformError::WindowNotFound(id.get_value()))?;
                rec.get_mut_config().set_visible(visible);
                if visible && !rec.get_is_wayland() && rec.get_revealed() {
                    linux_x11_raise_window(rec.get_display(), rec.get_window());
                }
                Ok(())
            }
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetStatusBarStyle(id, _) => {
                if !self.get_windows().contains_key(&id) {
                    return Err(PlatformError::WindowNotFound(id.get_value()));
                }
                Ok(())
            }
        }
    }
}

/// `PlatformBackend` implementation for native Linux.
impl PlatformBackend for LinuxPlatform {
    /// Returns `PlatformKind::Linux`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformKind` - `PlatformKind::Linux`.
    fn kind(&self) -> PlatformKind {
        PlatformKind::Linux
    }

    /// Returns Linux desktop capabilities.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformCapabilities` - Linux capability flags.
    fn capabilities(&self) -> PlatformCapabilities {
        PlatformCapabilities::for_platform(PlatformKind::Linux)
    }

    /// Opens an X11 or Wayland window via dynamic `dlopen`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `&WindowConfig` - Declarative window config.
    ///
    /// # Returns
    ///
    /// - `Result<WindowState, PlatformError>` - Initial window state.
    fn create_window(&mut self, config: &WindowConfig) -> Result<WindowState, PlatformError> {
        let native: LinuxNativeWindowHandle = linux_create_native_window(config)?;
        if !native.get_is_wayland() {
            self.set_x11_lib(native.get_lib());
        }
        let id: WindowId = WindowId::new(self.get_next_id());
        self.set_next_id(self.get_next_id().wrapping_add(1));
        let mut state: WindowState =
            WindowState::from_config(id, config, native.get_scale_factor());
        let hz: f32 = if native.get_is_wayland() {
            linux_display_refresh_rate_hz(null_mut(), 0)
        } else {
            linux_display_refresh_rate_hz(
                native.get_display() as *mut c_void,
                native.get_window() as usize,
            )
        };
        state
            .get_mut_display()
            .set_refresh_rate_hz(hz.round() as u32);
        let initial_mode: LinuxPresentationMode = if native.get_is_wayland() {
            if native.get_wayland_vulkan_wsi()
                && config.get_render().get_mode() != RenderMode::Software
            {
                LinuxPresentationMode::GpuDirect
            } else {
                LinuxPresentationMode::WaylandShmSoftware
            }
        } else if native.get_xlib_vulkan_wsi()
            && config.get_render().get_mode() != RenderMode::Software
        {
            LinuxPresentationMode::GpuDirect
        } else {
            LinuxPresentationMode::X11Software
        };
        let initial_cpu_mirror: bool = initial_mode != LinuxPresentationMode::GpuDirect;
        self.get_mut_windows().insert(
            id,
            LinuxWindowRecord {
                config: config.clone(),
                state,
                is_wayland: native.get_is_wayland(),
                display: native.get_display(),
                window: native.get_window(),
                gc: native.get_gc(),
                visual: native.get_visual(),
                depth: native.get_depth(),
                wm_delete_atom: native.get_wm_delete_atom(),
                revealed: native.get_is_wayland(),
                mit_shm_available: native.get_mit_shm_available(),
                wayland_vulkan_wsi: native.get_wayland_vulkan_wsi(),
                xlib_vulkan_wsi: native.get_xlib_vulkan_wsi(),
                wl_compositor: native.get_wl_compositor(),
                wl_shm: native.get_wl_shm(),
                wl_surface_version: native.get_wl_surface_version(),
                wayland_output_refresh_milli_hz: 0,
                wayland_presentation_time_ns: 0,
                wayland_frame_callback_pending: false,
                presentation_mode: initial_mode,
                cpu_mirror_active: initial_cpu_mirror,
                last_telemetry: LinuxPresentTelemetry {
                    mode: initial_mode,
                    outcome: LinuxPresentOutcome::SkippedUnchanged,
                    cpu_mirror_active: initial_cpu_mirror,
                    upload_bytes: 0,
                    dirty_rect_count: 0,
                    committed_buffer_slot: 0,
                    submitted_frames: 0,
                    skipped_unchanged_frames: 0,
                    failed_frames: 0,
                },
                wayland_shm: if native.get_is_wayland() {
                    Some(Arc::new(RwLock::new(WaylandShmSwapchain::with_ring_slots(
                        WL_SHM_FORMAT_XRGB8888,
                        3,
                    ))))
                } else {
                    None
                },
                egl_gles: None,
                xdg_wm_base: native.get_xdg_wm_base(),
                xdg_surface: native.get_xdg_surface(),
                xdg_toplevel: native.get_xdg_toplevel(),
                xdg_state: if native.get_xdg_state_raw() != 0 {
                    // SAFETY: `xdg_state_raw` was created once via `Arc::into_raw` inside `linux_wayland_bind_globals`.
                    Some(unsafe {
                        Arc::from_raw(native.get_xdg_state_raw() as *const WaylandXdgState)
                    })
                } else {
                    None
                },
                pointer_locked: false,
                pointer_lock_center: (0, 0),
            },
        );
        if let Some(ime) = LinuxImeWindowState::from_native(&native) {
            let _: Option<LinuxImeWindowState> = self.get_mut_ime_windows().insert(id, ime);
        }
        Ok(state)
    }

    /// Queries live `WindowState` for `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `Option<WindowState>` - Window state if open.
    fn window_state(&self, id: WindowId) -> Option<WindowState> {
        self.get_windows()
            .get(&id)
            .map(LinuxWindowRecord::get_state)
    }

    /// Returns `RawWindowHandle::Xlib` or `RawWindowHandle::Wayland` for Vulkan/EGL surface binding.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    /// - `WindowId` - Window handle.
    ///
    /// # Returns
    ///
    /// - `RawWindowHandle` - Native Linux display/window handle.
    fn raw_window_handle(&self, id: WindowId) -> RawWindowHandle {
        match self.get_windows().get(&id) {
            Some(rec) => {
                if rec.get_is_wayland() {
                    RawWindowHandle::Wayland {
                        surface: rec.get_window() as usize,
                        display: rec.get_display(),
                    }
                } else {
                    RawWindowHandle::Xlib {
                        window: rec.get_window(),
                        display: rec.get_display(),
                    }
                }
            }
            None => RawWindowHandle::Headless,
        }
    }

    /// Pumps pending X11 events and drains queued Linux events.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Pending events.
    fn poll_events(&mut self) -> Vec<WindowEvent> {
        self.sync_system_theme_if_due();
        let Self {
            windows,
            pending_events,
            ime_windows,
            ..
        } = self;
        linux_x11_pump_events(windows, ime_windows, pending_events);
        drain_events_preserving_capacity(pending_events)
    }

    /// Blocks via POSIX `poll(display_fd, wakeup_pipe)` with zero CPU usage until a Wayland/X11 event or wakeup signal arrives.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        let wake_fd: i32 = self.get_wake_read_fd();
        let Self {
            windows,
            pending_events,
            ime_windows,
            ..
        } = self;
        if pending_events.is_empty() && !windows.is_empty() {
            linux_x11_wait_events(windows, ime_windows, pending_events, wake_fd);
        }
        self.sync_system_theme_if_due();
        let Self { pending_events, .. } = self;
        take(pending_events)
    }

    /// Blocks on Wayland/X11 and wakeup pipe until an event arrives or `timeout_ms` elapses.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `u32` - Maximum wait duration in milliseconds.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake (empty on timeout).
    fn wait_for_events_timeout(&mut self, timeout_ms: u32) -> Vec<WindowEvent> {
        let wake_fd: i32 = self.get_wake_read_fd();
        let Self {
            windows,
            pending_events,
            ime_windows,
            ..
        } = self;
        if pending_events.is_empty() && !windows.is_empty() {
            let clamped_ms: i32 = timeout_ms.min(i32::MAX as u32) as i32;
            linux_x11_wait_events_timeout(
                windows,
                ime_windows,
                pending_events,
                wake_fd,
                clamped_ms,
            );
        }
        self.sync_system_theme_if_due();
        let Self { pending_events, .. } = self;
        take(pending_events)
    }

    /// Updates Linux background frame-pump pause state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `bool` - `true` when paused in background; `false` when active.
    fn set_frame_pump_paused(&mut self, paused: bool) {
        self.set_pump_paused(paused);
    }

    /// Returns whether the Linux frame pump is currently paused for background freeze.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when paused in background.
    fn is_frame_pump_paused(&self) -> bool {
        self.get_pump_paused()
    }

    /// Presents `framebuffer` to the active Linux window surface via X11 `XCreateImage` + `XPutImage`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
    ) -> Result<(), PlatformError> {
        self.present_framebuffer_region(id, framebuffer, DamageRegion::full())
    }

    /// Presents `framebuffer` (or only `damage`) onto the active Linux X11 or Wayland window and maps X11 windows after Frame 1.
    ///
    /// # Arguments
    ///
    /// - `WindowId` - Target window handle.
    /// - `&Framebuffer` - Rendered RGBA8 framebuffer.
    /// - `DamageRegion` - Damaged pixel region updated this frame.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Presentation status.
    fn present_framebuffer_region(
        &mut self,
        id: WindowId,
        framebuffer: &Framebuffer,
        damage: DamageRegion,
    ) -> Result<(), PlatformError> {
        let _: LinuxPresentTelemetry =
            self.present_framebuffer_with_outcome(id, framebuffer, damage)?;
        Ok(())
    }

    /// Presents `submission` directly to the Linux Wayland/X11 EGL/GLES3 surface without CPU RGBA mirroring.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Window handle.
    /// - `&GpuFrameSubmission` - Direct-GPU primitive batches and atlas payloads.
    ///
    /// # Returns
    ///
    /// - `Result<GpuPresentReceipt, PlatformError>` - Direct GPU presentation receipt or unsupported fallback signal.
    fn present_gpu_frame(
        &mut self,
        id: WindowId,
        submission: &GpuFrameSubmission,
    ) -> Result<GpuPresentReceipt, PlatformError> {
        let has_display: bool = self
            .get_windows()
            .get(&id)
            .ok_or(PlatformError::WindowNotFound(id.get_value()))?
            .get_display()
            != 0;
        if submission.get_width() == 0 || submission.get_height() == 0 {
            return Ok(GpuPresentReceipt::new(true, 0, 0, 0, 0, false));
        }
        if !has_display {
            return Ok(GpuPresentReceipt::default());
        }
        let res: Result<(LinuxPresentTelemetry, usize, usize), PlatformError> =
            self.present_direct_gpu_submission(id, submission);
        self.map_gpu_present_result(id, res)
    }

    /// Reads cached clipboard text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Clipboard contents.
    fn read_clipboard(&self) -> Option<String> {
        read_system_clipboard().or_else(|| {
            let Self {
                clipboard_cache, ..
            } = self;
            clipboard_cache.clone()
        })
    }

    /// Writes `text` to clipboard cache.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable platform.
    /// - `&str` - Clipboard text.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Write status.
    fn write_clipboard(&mut self, text: &str) -> Result<(), PlatformError> {
        self.set_clipboard_cache(Some(text.to_string()));
        let _: bool = write_system_clipboard(text);
        Ok(())
    }

    /// Synchronizes the compiled accessibility tree JSON snapshot to the Linux AT-SPI2 native bridge.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yTree` - Latest accessibility snapshot.
    /// - `&A11yTreeDiff` - Incremental accessibility diff.
    fn sync_accessibility(&mut self, _id: WindowId, tree: &A11yTree, _diff: &A11yTreeDiff) {
        let payload: String = tree.to_bridge_json(PlatformKind::Linux);
        let _: bool = dispatch_native_action(NATIVE_ACTION_A11Y_TREE, "", &payload);
    }

    /// Dispatches a live AT-SPI2 / Orca accessibility announcement on Linux.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Target window handle.
    /// - `&A11yAnnouncement` - Spoken announcement payload.
    fn announce_accessibility(&mut self, _id: WindowId, announcement: &A11yAnnouncement) {
        let _: bool = dispatch_native_action(
            NATIVE_ACTION_A11Y_ANNOUNCE,
            announcement.get_politeness().as_str(),
            announcement.get_message(),
        );
    }

    /// Queries Linux desktop accessibility preferences from environment and GTK/AT-SPI2 hints.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `A11yPreferences` - Active Linux desktop accessibility preferences.
    fn accessibility_preferences(&self) -> A11yPreferences {
        A11yPreferences::from_current_desktop_env()
    }

    /// Returns active Linux desktop light/dark appearance via fast non-blocking environment and GTK config hints.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `ThemeMode` - Active appearance mode.
    fn system_theme(&self) -> ThemeMode {
        detect_linux_system_theme()
    }

    /// Returns the atomic disk JSON preference storage handle (`$XDG_CONFIG_HOME/euv/prefs.json`, `~/.config/euv/prefs.json`, or `EUV_PREFS_PATH`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PlatformStorageHandle` - Persistent disk JSON storage handle.
    fn persistent_storage(&self) -> PlatformStorageHandle {
        PlatformStorageHandle::disk_json()
    }

    /// Queries the native Linux display refresh rate via XRandR or `EUV_REFRESH_RATE_HZ`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `f32` - Active display refresh rate in Hertz.
    fn display_refresh_rate_hz(&self) -> f32 {
        if let Some(wl_milli_hz) = self
            .get_windows()
            .values()
            .find(|rec: &&LinuxWindowRecord| {
                rec.get_is_wayland() && rec.get_wayland_output_refresh_milli_hz() >= 24_000
            })
            .map(LinuxWindowRecord::get_wayland_output_refresh_milli_hz)
        {
            return ((wl_milli_hz as f32) / 1000.0).max(MIN_REFRESH_RATE_HZ);
        }
        let (display, window): (*mut c_void, usize) = self
            .get_windows()
            .values()
            .find(|rec: &&LinuxWindowRecord| !rec.get_is_wayland())
            .map(|rec: &LinuxWindowRecord| {
                (rec.get_display() as *mut c_void, rec.get_window() as usize)
            })
            .unwrap_or((null_mut(), 0));
        linux_display_refresh_rate_hz(display, window)
    }

    /// Configures Linux EGL swap interval across all open windows (`0` for `Immediate`/`Mailbox` uncapped, `1` for `VSync`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `PresentMode` - Requested presentation synchronization policy.
    fn set_present_mode(&mut self, mode: PresentMode) {
        self.set_active_present_mode(mode);
        let interval: i32 = i32::from(mode == PresentMode::VSync);
        for rec in self.get_mut_windows().values_mut() {
            let LinuxWindowRecord { egl_gles, .. } = rec;
            if let Some(surf_arc) = egl_gles.as_ref()
                && let Ok(mut surf) = surf_arc.try_write()
            {
                surf.set_vsync_enabled(interval != 0);
                linux_egl_set_swap_interval(&surf, interval);
            }
        }
    }

    /// Returns the active Linux presentation synchronization mode.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Platform reference.
    ///
    /// # Returns
    ///
    /// - `PresentMode` - Active Linux presentation synchronization policy.
    fn present_mode(&self) -> PresentMode {
        self.get_active_present_mode()
    }

    /// Synchronizes the native X11 window backing color for `id` so resize/reveal edges never flash black or white.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Target window handle.
    /// - `Color` - Effective opaque theme or root background color.
    fn set_window_background_color(&mut self, id: WindowId, color: Color) {
        let Some(rec) = self.get_windows().get(&id) else {
            return;
        };
        if !rec.get_is_wayland() {
            linux_x11_set_window_background(
                rec.get_display(),
                rec.get_window(),
                color,
                rec.get_depth(),
                !rec.get_revealed(),
            );
        }
    }

    /// Synchronizes focused input text and UTF-16 selection range into Wayland `zwp_text_input_v3.set_surrounding_text`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `WindowId` - Target window handle.
    /// - `&str` - Active focused input UTF-8 text.
    /// - `usize` - Selection start offset in UTF-16 code units.
    /// - `usize` - Selection length in UTF-16 code units.
    fn sync_ime_context(&mut self, id: WindowId, text: &str, s0: usize, slen: usize) {
        if let Some(rec) = self
            .get_windows()
            .get(&id)
            .filter(|r: &&LinuxWindowRecord| r.get_is_wayland())
            && let Some(ime) = self.get_ime_windows().get(&id)
            && let Some(st) = ime.wl_ime_state.as_ref()
        {
            WaylandImeWire::from_wayland_syms(linux_wayland_syms()).sync_surrounding(
                (rec.get_display(), ime.wl_text_input),
                st,
                text,
                (s0, slen),
            );
        }
    }
}

/// `PlatformStorage` implementation backed by Linux atomic JSON preference storage.
impl PlatformStorage for LinuxPlatform {
    /// Reads a key from persistent Linux JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Linux platform reference.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Stored value when present.
    fn storage_get(&self, key: &str) -> Option<String> {
        self.persistent_storage().get(key)
    }

    /// Persists a key-value pair into Linux JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `&str` - Storage key.
    /// - `&str` - UTF-8 value.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Persistence status.
    fn storage_set(&mut self, key: &str, value: &str) -> Result<(), PlatformError> {
        self.persistent_storage().set(key, value)
    }

    /// Removes `key` from Linux JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    /// - `&str` - Storage key.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Removal status.
    fn storage_remove(&mut self, key: &str) -> Result<(), PlatformError> {
        self.persistent_storage().remove(key)
    }

    /// Clears all keys from Linux JSON preference storage.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Linux platform.
    ///
    /// # Returns
    ///
    /// - `Result<(), PlatformError>` - Clear status.
    fn storage_clear(&mut self) -> Result<(), PlatformError> {
        self.persistent_storage().clear()
    }
}

/// Deterministic teardown closing all remaining Linux windows and wake-pipe descriptors when dropped.
impl Drop for LinuxPlatform {
    /// Closes every open Linux X11/Wayland window and closes the wake pipe if still open.
    fn drop(&mut self) {
        let ids: Vec<WindowId> = self.get_windows().keys().copied().collect();
        for id in ids.into_iter() {
            let _: Result<(), PlatformError> = self.apply_command(WindowCommand::Close(id));
        }
        if self.get_wake_read_fd() >= 0 || self.get_wake_write_fd() >= 0 {
            let prev_write_fd: i32 = self.get_wake_write_fd();
            if prev_write_fd >= 0 {
                let _: Result<i32, i32> = LINUX_ACTIVE_WAKE_WRITE_FD.compare_exchange(
                    prev_write_fd,
                    -1,
                    Ordering::AcqRel,
                    Ordering::Acquire,
                );
            }
            linux_close_wake_pipe(self.get_wake_read_fd(), prev_write_fd);
            self.set_wake_read_fd(-1);
            self.set_wake_write_fd(-1);
        }
    }
}

/// Wire helpers driving Wayland `wl_seat`, `wl_keyboard`, and `zwp_text_input_v3` marshaling.
impl WaylandImeWire {
    /// Extracts the six Wayland IME wire pointers from the cached `LinuxWaylandSyms` table.
    ///
    /// # Arguments
    ///
    /// - `&LinuxWaylandSyms` - Process-wide resolved Wayland symbol table.
    ///
    /// # Returns
    ///
    /// - `Self` - Compact Wayland IME wire table.
    #[must_use]
    pub(crate) fn from_wayland_syms(wl: &LinuxWaylandSyms) -> Self {
        Self {
            proxy_marshal_flags: wl.proxy_marshal_flags,
            proxy_add_listener: wl.proxy_add_listener,
            proxy_destroy: wl.proxy_destroy,
            display_flush: wl.display_flush,
            seat_interface: wl.seat_interface,
            keyboard_interface: wl.keyboard_interface,
        }
    }

    /// Returns the preferred `wl_seat_interface` pointer, falling back to the static descriptor.
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Non-null `wl_seat` interface descriptor pointer.
    #[must_use]
    pub(crate) fn seat_interface_ptr(&self) -> *const c_void {
        let Self { seat_interface, .. } = self;
        if *seat_interface != 0 {
            *seat_interface as *const c_void
        } else {
            (&raw const WL_SEAT_INTERFACE).cast()
        }
    }

    /// Returns the preferred `wl_keyboard_interface` pointer, falling back to the static descriptor.
    ///
    /// # Returns
    ///
    /// - `*const c_void` - Non-null `wl_keyboard` interface descriptor pointer.
    #[must_use]
    pub(crate) fn keyboard_interface_ptr(&self) -> *const c_void {
        let Self {
            keyboard_interface, ..
        } = self;
        if *keyboard_interface != 0 {
            *keyboard_interface as *const c_void
        } else {
            (&raw const WL_KEYBOARD_INTERFACE).cast()
        }
    }

    /// Marshals a zero-argument Wayland request (`enable`, `disable`, `commit`, `destroy`, `release`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Target Wayland proxy pointer (`0` ignored).
    /// - `u32` - Request opcode.
    /// - `u32` - Interface version.
    /// - `u32` - Marshal flags (`0` or `WL_MARSHAL_FLAG_DESTROY`).
    unsafe fn m0(&self, p: usize, op: u32, ver: u32, fl: u32) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        if p != 0 && *proxy_marshal_flags != 0 {
            // SAFETY: Caller passes a valid Wayland proxy and zero-argument protocol opcode.
            unsafe {
                let f: WlMarshal0Fn = transmute(*proxy_marshal_flags as *const c_void);
                let _: WlPtr = f(p as WlPtr, op, null(), ver, fl);
            }
        }
    }

    /// Marshals `zwp_text_input_v3.set_surrounding_text(text, cursor, anchor)` onto `ti`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Live `zwp_text_input_v3*` proxy handle.
    /// - `&str` - Windowed UTF-8 surrounding text.
    /// - `usize` - Cursor UTF-8 byte offset.
    /// - `usize` - Selection anchor UTF-8 byte offset.
    unsafe fn surr(&self, ti: usize, s: &str, cur: usize, anc: usize) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        if let Ok(cs) = CString::new(s) {
            let op: u32 = ZWP_TEXT_INPUT_V3_OPCODE_SET_SURROUNDING_TEXT;
            // SAFETY: Caller guarantees live `zwp_text_input_v3` proxy and non-zero `proxy_marshal_flags`.
            unsafe {
                let f: WlMarshalSurrFn = transmute(*proxy_marshal_flags as *const c_void);
                let _: WlPtr = f(
                    ti as WlPtr,
                    op,
                    null(),
                    1,
                    0,
                    cs.as_ptr(),
                    cur as i32,
                    anc as i32,
                );
            }
        }
    }

    /// Attaches a static Wayland listener table to `proxy` when available.
    ///
    /// # Arguments
    ///
    /// - `WlPtr` - Target Wayland proxy.
    /// - `*const c_void` - Static listener function-pointer struct.
    /// - `WlPtr` - Pinned listener userdata.
    unsafe fn listen(&self, p: WlPtr, l: *const c_void, d: WlPtr) {
        let Self {
            proxy_add_listener, ..
        } = self;
        if !p.is_null() && *proxy_add_listener != 0 {
            // SAFETY: Caller guarantees valid live `p`, static `l`, and pinned `d`.
            unsafe {
                let f: WlAddListenerFn = transmute(*proxy_add_listener as *const c_void);
                let _: i32 = f(p, l, d);
            }
        }
    }

    /// Flushes buffered outgoing Wayland requests on `dpy` when available.
    ///
    /// # Arguments
    ///
    /// - `usize` - Active `wl_display*` handle (`0` skips flush).
    unsafe fn flush(&self, dpy: usize) {
        let Self { display_flush, .. } = self;
        if dpy != 0 && *display_flush != 0 {
            // SAFETY: Caller guarantees `dpy` is a live `wl_display*`.
            unsafe {
                let f: IntPtrFn = transmute(*display_flush as *const c_void);
                let _: i32 = f(dpy as WlPtr);
            }
        }
    }

    /// Releases a version-gated Wayland proxy (`wl_keyboard` / `wl_seat`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Bound proxy pointer (`0` ignored).
    /// - `u32` - Protocol `release` opcode.
    /// - `u32` - Negotiated interface version.
    /// - `u32` - Minimum version supporting `release`.
    unsafe fn rel(&self, p: usize, op: u32, ver: u32, min_v: u32) {
        let Self {
            proxy_marshal_flags,
            proxy_destroy,
            ..
        } = self;
        if p == 0 {
            return;
        }
        // SAFETY: Releases `p` using protocol-valid destructor for `ver`.
        unsafe {
            if ver >= min_v && *proxy_marshal_flags != 0 {
                self.m0(p, op, ver, WL_MARSHAL_FLAG_DESTROY);
            } else if *proxy_destroy != 0 {
                let f: VoidPtrFn = transmute(*proxy_destroy as *const c_void);
                f(p as WlPtr);
            }
        }
    }

    /// Handles `wl_seat.capabilities`, binding or releasing `wl_keyboard`.
    ///
    /// # Arguments
    ///
    /// - `WlPtr` - Pointer to pinned `RwLock<WaylandImeState>`.
    /// - `WlPtr` - Active `wl_seat*` proxy.
    /// - `u32` - Bitmask of advertised seat capabilities.
    pub(crate) unsafe fn seat_caps(&self, d: WlPtr, s: WlPtr, c: u32) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        if s.is_null() {
            return;
        }
        // SAFETY: `d` points to pinned `RwLock<WaylandImeState>` and `s` is non-null.
        unsafe {
            wl_ime_with_state(d, |g: &mut WaylandImeState| {
                let has: bool = (c & WL_SEAT_CAPABILITY_KEYBOARD) != 0;
                if has && g.wl_keyboard == 0 && *proxy_marshal_flags != 0 {
                    let f: WlMarshalNewObjFn = transmute(*proxy_marshal_flags as *const c_void);
                    let ifc: *const c_void = self.keyboard_interface_ptr();
                    let v: u32 = g.wl_seat_version.max(1);
                    let k: WlPtr = f(s, WL_SEAT_OPCODE_GET_KEYBOARD, ifc, v, 0, null_mut());
                    if !k.is_null() {
                        g.wl_keyboard = k as usize;
                        self.listen(k, (&raw const WL_KEYBOARD_LISTENER).cast(), d);
                    }
                } else if !has && g.wl_keyboard != 0 {
                    let old: usize = take(&mut g.wl_keyboard);
                    g.keyboard_focused = false;
                    let (op, mv): (u32, u32) =
                        (WL_KEYBOARD_OPCODE_RELEASE, WL_KEYBOARD_RELEASE_MIN_VERSION);
                    self.rel(old, op, g.wl_seat_version, mv);
                }
            });
        }
    }

    /// Attaches `WL_SEAT_LISTENER` and optional `zwp_text_input_v3` proxy/listener.
    ///
    /// # Arguments
    ///
    /// - `usize` - Bound `wl_seat*` proxy handle (`0` skips setup).
    /// - `u32` - Negotiated `wl_seat` protocol version.
    /// - `usize` - Optional bound `zwp_text_input_manager_v3*` proxy handle.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - `(zwp_text_input_v3*, wl_ime_state_raw)` handles.
    pub(crate) fn setup_ime_raw(&self, seat: usize, ver: u32, mgr: usize) -> (usize, usize) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        if seat == 0 {
            return (0, 0);
        }
        let st: WaylandImeState = WaylandImeState::new_for_seat(seat, ver);
        let ptr: WlPtr = Arc::into_raw(Arc::new(RwLock::new(st))).cast_mut().cast();
        let mut ti_addr: usize = 0;
        // SAFETY: Attaches static `wl_seat` and optional `zwp_text_input_v3` listeners backed by `ptr`.
        unsafe {
            self.listen(seat as WlPtr, (&raw const WL_SEAT_LISTENER).cast(), ptr);
            if mgr != 0 && *proxy_marshal_flags != 0 {
                let f: WlMarshalNewObj1Fn = transmute(*proxy_marshal_flags as *const c_void);
                let op: u32 = ZWP_TEXT_INPUT_MANAGER_V3_OPCODE_GET_TEXT_INPUT;
                let ifc: *const c_void = (&raw const ZWP_TEXT_INPUT_V3_INTERFACE).cast();
                let ti: WlPtr = f(mgr as WlPtr, op, ifc, 1, 0, null_mut(), seat as WlPtr);
                if !ti.is_null() {
                    ti_addr = ti as usize;
                    self.listen(ti, (&raw const ZWP_TEXT_INPUT_V3_LISTENER).cast(), ptr);
                }
            }
        }
        (ti_addr, ptr as usize)
    }

    /// Destroys Wayland IME proxies in strict child-before-parent order.
    ///
    /// # Arguments
    ///
    /// - `&mut LinuxImeWindowState` - Window IME handle bundle cleared in place.
    pub(crate) fn destroy_ime(&self, ime: &mut LinuxImeWindowState) {
        let mut kbd: usize = 0;
        if let Some(a) = ime.wl_ime_state.as_ref()
            && let Some(mut g) = safe_rwlock_write(a)
        {
            kbd = take(&mut g.wl_keyboard);
        }
        let (v, df): (u32, u32) = (ime.wl_seat_version, WL_MARSHAL_FLAG_DESTROY);
        let (op_ti, op_mgr): (u32, u32) = (
            ZWP_TEXT_INPUT_V3_OPCODE_DESTROY,
            ZWP_TEXT_INPUT_MANAGER_V3_OPCODE_DESTROY,
        );
        let (k_op, k_mv): (u32, u32) =
            (WL_KEYBOARD_OPCODE_RELEASE, WL_KEYBOARD_RELEASE_MIN_VERSION);
        let (s_op, s_mv): (u32, u32) = (WL_SEAT_OPCODE_RELEASE, WL_SEAT_RELEASE_MIN_VERSION);
        // SAFETY: Destroys valid child IME proxies before parent seat proxy and listener drop.
        unsafe {
            self.m0(ime.wl_text_input, op_ti, 1, df);
            self.m0(ime.wl_text_input_mgr, op_mgr, 1, df);
            self.rel(kbd, k_op, v, k_mv);
            self.rel(ime.wl_seat, s_op, v, s_mv);
        }
        (
            ime.wl_text_input,
            ime.wl_text_input_mgr,
            ime.wl_seat,
            ime.wl_ime_state,
        ) = (0, 0, 0, None);
    }

    /// Sends Wayland `zwp_text_input_v3` `enable`/`disable`, `set_cursor_rectangle`, and `commit`.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize)` - `(wl_display*, zwp_text_input_v3*)` handles.
    /// - `&RwLock<WaylandImeState>` - Shared Wayland IME state machine.
    /// - `bool` - Whether IME is enabled (`true`) or disabled (`false`).
    /// - `Rect` - Logical compositor anchor rectangle.
    pub(crate) fn set_ime(
        &self,
        h: (usize, usize),
        st: &RwLock<WaylandImeState>,
        en: bool,
        r: Rect,
    ) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        let Some(mut g) = safe_rwlock_write(st) else {
            return;
        };
        (g.enabled, g.last_cursor_rect, g.needs_recommit) = (en, r, false);
        if h.1 == 0 || *proxy_marshal_flags == 0 {
            return;
        }
        // SAFETY: Marshals standard `zwp_text_input_v3` v1 requests on live proxy.
        unsafe {
            if en {
                self.m0(h.1, ZWP_TEXT_INPUT_V3_OPCODE_ENABLE, 1, 0);
                let (rx, ry, rw, rh): (i32, i32, i32, i32) =
                    WaylandImeState::logical_cursor_rect(r);
                let f: WlMarshalRectFn = transmute(*proxy_marshal_flags as *const c_void);
                let op: u32 = ZWP_TEXT_INPUT_V3_OPCODE_SET_CURSOR_RECTANGLE;
                let _: WlPtr = f(h.1 as WlPtr, op, null(), 1, 0, rx, ry, rw, rh);
                if !g.surrounding_text.is_empty() {
                    let (cb, ab): (usize, usize) =
                        (g.surrounding_cursor_byte, g.surrounding_anchor_byte);
                    self.surr(h.1, &g.surrounding_text, cb, ab);
                }
            } else {
                self.m0(h.1, ZWP_TEXT_INPUT_V3_OPCODE_DISABLE, 1, 0);
            }
            self.m0(h.1, ZWP_TEXT_INPUT_V3_OPCODE_COMMIT, 1, 0);
            g.commit_serial = g.commit_serial.wrapping_add(1);
            self.flush(h.0);
        }
    }

    /// Synchronizes UTF-16 surrounding text and marshals `set_surrounding_text` + `commit`.
    ///
    /// # Arguments
    ///
    /// - `(usize, usize)` - `(wl_display*, zwp_text_input_v3*)` handles.
    /// - `&RwLock<WaylandImeState>` - Shared Wayland IME state machine.
    /// - `&str` - Focused input UTF-8 text.
    /// - `(usize, usize)` - `(sel_utf16_start, sel_utf16_len)`.
    pub(crate) fn sync_surrounding(
        &self,
        h: (usize, usize),
        st: &RwLock<WaylandImeState>,
        t: &str,
        sel: (usize, usize),
    ) {
        let Self {
            proxy_marshal_flags,
            ..
        } = self;
        let (s, c, a): (String, usize, usize) =
            WaylandImeState::encode_surrounding_utf16(t, sel.0, sel.1);
        let Some(mut g) = safe_rwlock_write(st) else {
            return;
        };
        (
            g.surrounding_text,
            g.surrounding_cursor_byte,
            g.surrounding_anchor_byte,
        ) = (s, c, a);
        if !g.enabled || h.1 == 0 || *proxy_marshal_flags == 0 {
            return;
        }
        // SAFETY: Marshals `set_surrounding_text`, `set_text_change_cause`, and `commit` on live proxy.
        unsafe {
            self.surr(h.1, &g.surrounding_text, c, a);
            let f: WlMarshalU32Fn = transmute(*proxy_marshal_flags as *const c_void);
            let op: u32 = ZWP_TEXT_INPUT_V3_OPCODE_SET_TEXT_CHANGE_CAUSE;
            let _: WlPtr = f(h.1 as WlPtr, op, null(), 1, 0, WL_IME_CHANGE_CAUSE_OTHER);
            self.m0(h.1, ZWP_TEXT_INPUT_V3_OPCODE_COMMIT, 1, 0);
            g.commit_serial = g.commit_serial.wrapping_add(1);
            self.flush(h.0);
        }
    }

    /// Drains committed Wayland `zwp_text_input_v3` events into `out` and re-commits on deferred enter.
    ///
    /// # Arguments
    ///
    /// - `&HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
    /// - `&mut HashMap<WindowId, LinuxImeWindowState>` - Per-window IME state map.
    /// - `&mut Vec<WindowEvent>` - Sink receiving `WindowEvent::Ime` and synthetic `WindowEvent::KeyDown`.
    pub(crate) fn drain_events(
        &self,
        wins: &HashMap<WindowId, LinuxWindowRecord>,
        imes: &mut HashMap<WindowId, LinuxImeWindowState>,
        out: &mut Vec<WindowEvent>,
    ) {
        for (&wid, ime) in imes.iter_mut() {
            let Some(rec) = wins
                .get(&wid)
                .filter(|r: &&LinuxWindowRecord| r.get_is_wayland())
            else {
                continue;
            };
            let Some(st) = ime.wl_ime_state.as_ref().cloned() else {
                continue;
            };
            let (mut evs, mut rc): (Vec<WaylandImeEmittedEvent>, Option<Rect>) = (Vec::new(), None);
            if let Some(mut g) = safe_rwlock_write(&st) {
                evs = g.drain_events();
                if g.needs_recommit && g.enabled {
                    (g.needs_recommit, rc) = (false, Some(g.last_cursor_rect));
                }
            }
            for ev in evs.into_iter() {
                let wev: WindowEvent = match ev {
                    WaylandImeEmittedEvent::Ime(ie) => WindowEvent::Ime(wid, ie),
                    WaylandImeEmittedEvent::KeyDown(c) => {
                        WindowEvent::KeyDown(wid, KeyEvent::new(c, Modifiers::default(), false))
                    }
                };
                out.push(wev);
            }
            if let Some(r) = rc {
                self.set_ime((rec.get_display(), ime.wl_text_input), &st, true, r);
            }
        }
    }
}

/// Double-buffered `zwp_text_input_v3` protocol state machine and logical coordinate helpers.
impl WaylandImeState {
    /// Creates a fresh `WaylandImeState` bound to `wl_seat` at `wl_seat_version`.
    ///
    /// # Arguments
    ///
    /// - `usize` - Bound `wl_seat*` proxy handle.
    /// - `u32` - Negotiated `wl_seat` protocol version.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Wayland IME state.
    #[must_use]
    pub fn new_for_seat(wl_seat: usize, wl_seat_version: u32) -> Self {
        Self {
            wl_seat,
            wl_seat_version,
            ..Self::default()
        }
    }

    /// Converts a logical anchor `Rect` into Wayland compositor logical integers `(x, y, w.max(1), h.max(1))`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical anchor rectangle from `WindowCommand::SetIme`.
    ///
    /// # Returns
    ///
    /// - `(i32, i32, i32, i32)` - Logical `(x, y, width, height)` for `set_cursor_rectangle`.
    #[must_use]
    pub fn logical_cursor_rect(r: Rect) -> (i32, i32, i32, i32) {
        let lim: f32 = WL_IME_COORD_LIMIT;
        let f: fn(f32, f32, f32) -> i32 = |v: f32, lo: f32, d: f32| -> i32 {
            (if v.is_finite() { v } else { d })
                .round()
                .clamp(lo, WL_IME_COORD_LIMIT) as i32
        };
        (
            f(r.get_x(), -lim, 0.0),
            f(r.get_y(), -lim, 0.0),
            f(r.get_width(), 1.0, 1.0).max(1),
            f(r.get_height(), 1.0, 1.0).max(1),
        )
    }

    /// Converts UTF-16 selection offsets into a Wayland-safe (`<= 4000` bytes, NUL-free) UTF-8 surrounding window.
    ///
    /// # Arguments
    ///
    /// - `&str` - Focused input UTF-8 text.
    /// - `usize` - Selection start in UTF-16 code units.
    /// - `usize` - Selection length in UTF-16 code units.
    ///
    /// # Returns
    ///
    /// - `(String, usize, usize)` - `(windowed_utf8, cursor_byte, anchor_byte)`.
    #[must_use]
    pub fn encode_surrounding_utf16(text: &str, s0: usize, slen: usize) -> (String, usize, usize) {
        let cleaned: Cow<'_, str> = if text.as_bytes().contains(&0) {
            Cow::Owned(text.replace('\0', ""))
        } else {
            Cow::Borrowed(text)
        };
        let src: &str = cleaned.as_ref();
        let (end_u16, mut u16_i, mut b0, mut b1): (usize, usize, usize, usize) =
            (s0.saturating_add(slen), 0, src.len(), src.len());
        let (mut got0, mut got1): (bool, bool) = (false, false);
        for (bi, ch) in src.char_indices() {
            if !got0 && u16_i >= s0 {
                (b0, got0) = (bi, true);
            }
            if !got1 && u16_i >= end_u16 {
                (b1, got1) = (bi, true);
            }
            u16_i = u16_i.saturating_add(ch.len_utf16());
        }
        let max_b: usize = WL_IME_MAX_SURROUNDING_BYTES;
        if src.len() <= max_b {
            return (src.to_string(), b1, b0);
        }
        let mut ws: usize = b0.saturating_sub(max_b / 2);
        while ws < src.len() && !src.is_char_boundary(ws) {
            ws += 1;
        }
        let mut we: usize = ws.saturating_add(max_b).min(src.len());
        while we > ws && !src.is_char_boundary(we) {
            we -= 1;
        }
        let sl: &str = &src[ws..we];
        (
            sl.to_string(),
            b1.saturating_sub(ws).min(sl.len()),
            b0.saturating_sub(ws).min(sl.len()),
        )
    }

    /// Handles `zwp_text_input_v3.enter`, marking surface active and flagging re-commit when enabled.
    pub fn on_enter(&mut self) {
        let Self {
            entered,
            enabled,
            needs_recommit,
            queued_events,
            ..
        } = self;
        *entered = true;
        if *enabled {
            *needs_recommit = true;
            queued_events.push(WaylandImeEmittedEvent::Ime(ImeEvent::Enabled));
        }
    }

    /// Handles `zwp_text_input_v3.leave`, clearing pending state and dismissing any active pre-edit.
    pub fn on_leave(&mut self) {
        let Self {
            entered,
            enabled,
            preedit_active,
            needs_recommit,
            pending,
            queued_events,
            ..
        } = self;
        (*entered, *needs_recommit, *pending) = (false, false, WaylandImePendingState::default());
        if replace(preedit_active, false) {
            queued_events.push(WaylandImeEmittedEvent::Ime(ImeEvent::Preedit(
                String::new(),
                None,
            )));
        }
        if *enabled {
            queued_events.push(WaylandImeEmittedEvent::Ime(ImeEvent::Disabled));
        }
    }

    /// Buffers an incoming `zwp_text_input_v3.preedit_string` payload until `done(serial)`.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Nullable UTF-8 pre-edit string.
    /// - `i32` - Cursor start UTF-8 byte offset (`-1` hides cursor).
    /// - `i32` - Cursor end UTF-8 byte offset (`-1` hides cursor).
    pub fn on_preedit_string(&mut self, text: Option<String>, cb: i32, ce: i32) {
        let Self { pending, .. } = self;
        (
            pending.preedit_text,
            pending.preedit_cursor_begin,
            pending.preedit_cursor_end,
            pending.has_preedit,
        ) = (text, cb, ce, true);
    }

    /// Buffers an incoming `zwp_text_input_v3.commit_string` payload until `done(serial)`.
    ///
    /// # Arguments
    ///
    /// - `Option<String>` - Nullable UTF-8 committed string.
    pub fn on_commit_string(&mut self, text: Option<String>) {
        let Self { pending, .. } = self;
        pending.commit_text = text;
    }

    /// Buffers an incoming `zwp_text_input_v3.delete_surrounding_text` byte range until `done(serial)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - UTF-8 bytes before cursor to delete.
    /// - `u32` - UTF-8 bytes after cursor to delete.
    pub fn on_delete_surrounding_text(&mut self, before: u32, after: u32) {
        let Self { pending, .. } = self;
        (pending.delete_before_bytes, pending.delete_after_bytes) = (before, after);
    }

    /// Atomically applies buffered IME events on `zwp_text_input_v3.done(serial)`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Compositor serial echoed in `done`.
    pub fn on_done(&mut self, serial: u32) {
        let Self {
            preedit_active,
            commit_serial,
            surrounding_text,
            surrounding_cursor_byte,
            surrounding_anchor_byte,
            pending,
            queued_events,
            ..
        } = self;
        let b: WaylandImePendingState = take(pending);
        if serial != *commit_serial {
            return;
        }
        let fl: fn(&str, usize) -> usize = |s: &str, i: usize| -> usize {
            let mut p: usize = i.min(s.len());
            while p > 0 && !s.is_char_boundary(p) {
                p -= 1;
            }
            p
        };
        let has_del: bool = b.delete_before_bytes > 0 || b.delete_after_bytes > 0;
        let cm: Option<String> = b.commit_text.filter(|t: &String| !t.is_empty());
        let clear_ev: fn() -> WaylandImeEmittedEvent = || -> WaylandImeEmittedEvent {
            WaylandImeEmittedEvent::Ime(ImeEvent::Preedit(String::new(), None))
        };
        if (has_del || cm.is_some()) && replace(preedit_active, false) {
            queued_events.push(clear_ev());
        }
        if has_del {
            let lim: usize = WL_IME_MAX_DELETE_STEPS;
            let (db, da): (usize, usize) = if !surrounding_text.is_empty()
                && *surrounding_cursor_byte <= surrounding_text.len()
            {
                let c: usize = fl(surrounding_text, *surrounding_cursor_byte);
                let s0: usize = fl(
                    surrounding_text,
                    c.saturating_sub(b.delete_before_bytes as usize),
                );
                let mut e0: usize = c
                    .saturating_add(b.delete_after_bytes as usize)
                    .min(surrounding_text.len());
                while e0 < surrounding_text.len() && !surrounding_text.is_char_boundary(e0) {
                    e0 += 1;
                }
                let (n0, n1): (usize, usize) = (
                    surrounding_text[s0..c].chars().count().min(lim),
                    surrounding_text[c..e0].chars().count().min(lim),
                );
                surrounding_text.replace_range(s0..e0, "");
                (*surrounding_cursor_byte, *surrounding_anchor_byte) = (s0, s0);
                (n0, n1)
            } else {
                (
                    (b.delete_before_bytes as usize).min(lim),
                    (b.delete_after_bytes as usize).min(lim),
                )
            };
            for _ in 0..db {
                queued_events.push(WaylandImeEmittedEvent::KeyDown(KeyCode::Backspace));
            }
            for _ in 0..da {
                queued_events.push(WaylandImeEmittedEvent::KeyDown(KeyCode::Delete));
            }
        }
        if let Some(txt) = cm {
            queued_events.push(WaylandImeEmittedEvent::Ime(ImeEvent::Commit(txt)));
        }
        if let Some(pe) = b
            .has_preedit
            .then_some(b.preedit_text)
            .flatten()
            .filter(|t: &String| !t.is_empty())
        {
            let cur: Option<(usize, usize)> =
                (b.preedit_cursor_begin >= 0 && b.preedit_cursor_end >= 0).then(|| {
                    let (c0, c1): (usize, usize) = (
                        fl(&pe, b.preedit_cursor_begin as usize),
                        fl(&pe, b.preedit_cursor_end as usize),
                    );
                    (c0.min(c1), c0.max(c1))
                });
            queued_events.push(WaylandImeEmittedEvent::Ime(ImeEvent::Preedit(pe, cur)));
            *preedit_active = true;
        } else if replace(preedit_active, false) {
            queued_events.push(clear_ev());
        }
    }

    /// Drains all committed `WaylandImeEmittedEvent` items queued by prior callbacks.
    ///
    /// # Returns
    ///
    /// - `Vec<WaylandImeEmittedEvent>` - Drained IME and synthetic editing key events.
    pub fn drain_events(&mut self) -> Vec<WaylandImeEmittedEvent> {
        let Self { queued_events, .. } = self;
        take(queued_events)
    }

    /// Returns static Wayland seat, keyboard, and text-input C listener vtables for headless unit verification.
    ///
    /// # Returns
    ///
    /// - `WlImeListeners` - Static listener vtable triple.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn listeners() -> WlImeListeners {
        (
            &WL_SEAT_LISTENER,
            &WL_KEYBOARD_LISTENER,
            &ZWP_TEXT_INPUT_V3_LISTENER,
        )
    }

    /// Dispatches a mock `wl_registry.global` announcement through `linux_wl_registry_global_with_syms`.
    ///
    /// # Arguments
    ///
    /// - `&WaylandImeWire` - Wayland wire function-pointer table.
    /// - `&str` - Global interface name (`""` exercises null guards).
    /// - `u32` - Global numeric name.
    /// - `u32` - Advertised interface version.
    ///
    /// # Returns
    ///
    /// - `(usize, u32, usize)` - `(bound_seat, bound_seat_version, bound_text_input_mgr)`.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn dispatch_registry_global(
        w: &WaylandImeWire,
        iface: &str,
        name: u32,
        ver: u32,
    ) -> (usize, u32, usize) {
        let wl: LinuxWaylandSyms = LinuxWaylandSyms {
            proxy_marshal_flags: w.proxy_marshal_flags,
            seat_interface: w.seat_interface,
            keyboard_interface: w.keyboard_interface,
            ..LinuxWaylandSyms::default()
        };
        let (mut st, mut reg): (WlRegistryBindState, usize) =
            (WlRegistryBindState::default(), 0x1234);
        // SAFETY: Stack pointers and C string remain valid across this synchronous mock call.
        unsafe {
            if iface.is_empty() {
                linux_wl_registry_global_with_syms(null_mut(), null_mut(), 0, null(), 0, &wl);
            } else if let Ok(cs) = CString::new(iface) {
                let (dp, rp): (WlPtr, WlPtr) = ((&raw mut st).cast(), (&raw mut reg).cast());
                linux_wl_registry_global_with_syms(dp, rp, name, cs.as_ptr(), ver, &wl);
                linux_wl_registry_global_remove(null_mut(), null_mut(), name);
            }
        }
        (st.seat, st.seat_version, st.text_input_manager)
    }
}

/// Construction and X11 XIM lifecycle helpers for per-window Linux IME state.
impl LinuxImeWindowState {
    /// Builds a per-window IME record from a newly created `LinuxNativeWindowHandle` when IME handles exist.
    ///
    /// # Arguments
    ///
    /// - `&LinuxNativeWindowHandle` - Newly created X11 or Wayland window handle.
    ///
    /// # Returns
    ///
    /// - `Option<Self>` - Populated IME state, or `None` when no IME handles were acquired.
    pub(crate) fn from_native(n: &LinuxNativeWindowHandle) -> Option<Self> {
        if n.get_is_wayland() {
            let raw: usize = n.get_wl_ime_state_raw();
            // SAFETY: `raw` was created once via `Arc::into_raw` inside `setup_ime_raw`.
            let st: Option<Arc<RwLock<WaylandImeState>>> =
                (raw != 0).then(|| unsafe { Arc::from_raw(raw as *const RwLock<WaylandImeState>) });
            let (s, v, m, ti): (usize, u32, usize, usize) = (
                n.get_wl_seat(),
                n.get_wl_seat_version(),
                n.get_wl_text_input_mgr(),
                n.get_wl_text_input(),
            );
            (s != 0 || m != 0 || ti != 0 || st.is_some())
                .then(|| Self::new_wayland(s, v, m, ti, st))
        } else {
            (n.get_xim() != 0 || n.get_xic() != 0).then(|| Self::new_x11(n.get_xim(), n.get_xic()))
        }
    }

    /// Creates an X11 XIM window IME record holding opened `(XIM, XIC)` handles.
    ///
    /// # Arguments
    ///
    /// - `usize` - Opened `XIM` handle.
    /// - `usize` - Created `XIC` handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized X11 IME state.
    #[must_use]
    pub fn new_x11(xim: usize, xic: usize) -> Self {
        Self {
            xim,
            xic,
            ..Self::default()
        }
    }

    /// Creates a Wayland IME window record holding seat/text-input proxies and shared state.
    ///
    /// # Arguments
    ///
    /// - `usize` - Bound `wl_seat*` proxy handle.
    /// - `u32` - Negotiated `wl_seat` protocol version.
    /// - `usize` - Bound `zwp_text_input_manager_v3*` proxy handle.
    /// - `usize` - Created `zwp_text_input_v3*` proxy handle.
    /// - `Option<Arc<RwLock<WaylandImeState>>>` - Shared Wayland IME state machine.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized Wayland IME state.
    #[must_use]
    pub fn new_wayland(
        s: usize,
        v: u32,
        m: usize,
        ti: usize,
        st: Option<Arc<RwLock<WaylandImeState>>>,
    ) -> Self {
        Self {
            wl_seat: s,
            wl_seat_version: v,
            wl_text_input_mgr: m,
            wl_text_input: ti,
            wl_ime_state: st,
            ..Self::default()
        }
    }

    /// Scales a logical caret `Rect` into an X11 `XPoint` for `XNSpotLocation`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Logical caret anchor rectangle.
    /// - `f32` - Active window DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `X11Point` - Clamped physical X11 spot location.
    #[must_use]
    pub fn x11_scale_spot_location(rect: Rect, scale: f32) -> X11Point {
        let sc: f32 = clamp_viewport_scale(scale);
        let c: fn(f32, f32) -> i16 = |v: f32, s: f32| -> i16 {
            (if v.is_finite() { v } else { 0.0 } * s)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16
        };
        let h: f32 = if rect.get_height().is_finite() {
            rect.get_height().max(0.0)
        } else {
            0.0
        };
        X11Point {
            x: c(rect.get_x(), sc),
            y: c(rect.get_y() + h, sc),
        }
    }

    /// Opens an X11 `XIM` and creates an `XIC` preferring OverTheSpot with Root fallback.
    ///
    /// # Arguments
    ///
    /// - `&LinuxX11Syms` - Dynamic or mock `libX11.so.6` table.
    /// - `usize` - Active X11 `Display*`.
    /// - `u64` - Target X11 `Window`.
    /// - `bool` - Whether to call `setlocale(LC_CTYPE, "")`.
    ///
    /// # Returns
    ///
    /// - `(usize, usize)` - Opened `(XIM, XIC)` handles.
    #[must_use]
    pub(crate) fn x11_open_im_ic(
        s: &LinuxX11Syms,
        dpy: usize,
        win: u64,
        loc: bool,
    ) -> (usize, usize) {
        if dpy == 0 || win == 0 || s.open_im == 0 || s.create_ic == 0 {
            return (0, 0);
        }
        if loc {
            linux_x11_init_locale();
        }
        // SAFETY: Invokes resolved Xlib XIM functions with null-terminated attribute names.
        unsafe {
            if s.set_locale_modifiers != 0 {
                let f: X11SetModsFn = transmute(s.set_locale_modifiers as *const c_void);
                let _: *mut c_char = f(LINUX_C_EMPTY.as_ptr().cast());
            }
            let open_im: X11OpenImFn = transmute(s.open_im as *const c_void);
            let xim: WlPtr = open_im(dpy as WlPtr, null_mut(), null_mut(), null_mut());
            if xim.is_null() {
                return (0, 0);
            }
            let cic: X11CreateIcFn = transmute(s.create_ic as *const c_void);
            let mut spot: X11Point = X11Point { x: 0, y: 0 };
            let nest: WlPtr = x11_va_spot(s, &mut spot);
            let ks: WlStr = XIM_XN_INPUT_STYLE.as_ptr().cast();
            let kc: WlStr = XIM_XN_CLIENT_WINDOW.as_ptr().cast();
            let kf: WlStr = XIM_XN_FOCUS_WINDOW.as_ptr().cast();
            let end: *const c_void = null();
            let mut xic: WlPtr = if !nest.is_null() {
                let kp: WlStr = XIM_XN_PREEDIT_ATTRIBUTES.as_ptr().cast();
                let ic: WlPtr = cic(
                    xim,
                    ks,
                    XIM_STYLE_OVER_THE_SPOT,
                    kc,
                    win,
                    kf,
                    win,
                    kp,
                    nest,
                    end,
                );
                x11_free_ptr(s, nest);
                ic
            } else {
                null_mut()
            };
            for st in [XIM_STYLE_OVER_THE_SPOT, XIM_STYLE_ROOT] {
                if xic.is_null() {
                    xic = cic(xim, ks, st, kc, win, kf, win, end);
                }
            }
            if xic.is_null() {
                Self::x11_destroy_ime(s, xim as usize, 0);
                return (0, 0);
            }
            (xim as usize, xic as usize)
        }
    }

    /// Updates X11 `XIC` focus and `XNSpotLocation` using `syms`.
    ///
    /// # Arguments
    ///
    /// - `&LinuxX11Syms` - Dynamic or mock `libX11.so.6` table.
    /// - `(usize, usize)` - `(display, xic)`.
    /// - `(bool, bool)` - `(was_enabled, enabled)`.
    /// - `Rect` - Logical caret anchor rectangle.
    /// - `f32` - Active window DPI scale factor.
    pub(crate) fn x11_set_ime(
        s: &LinuxX11Syms,
        h: (usize, usize),
        fl: (bool, bool),
        r: Rect,
        sc: f32,
    ) {
        if h.1 == 0 {
            return;
        }
        let ic: WlPtr = h.1 as WlPtr;
        // SAFETY: Invokes Xlib XIC focus, pre-edit spot update, reset, and flush with verified ABI.
        unsafe {
            if fl.1 {
                if s.set_ic_focus != 0 {
                    let f: VoidPtrFn = transmute(s.set_ic_focus as *const c_void);
                    f(ic);
                }
                if s.set_ic_values != 0 {
                    let mut spot: X11Point = Self::x11_scale_spot_location(r, sc);
                    let nest: WlPtr = x11_va_spot(s, &mut spot);
                    if !nest.is_null() {
                        let f: X11SetIcValsFn = transmute(s.set_ic_values as *const c_void);
                        let kp: WlStr = XIM_XN_PREEDIT_ATTRIBUTES.as_ptr().cast();
                        let _: *mut c_char = f(ic, kp, nest, null::<c_void>());
                        x11_free_ptr(s, nest);
                    }
                }
            } else {
                if fl.0 && s.utf8_reset_ic != 0 {
                    let f: X11ResetIcFn = transmute(s.utf8_reset_ic as *const c_void);
                    x11_free_ptr(s, f(ic).cast());
                }
                if s.unset_ic_focus != 0 {
                    let f: VoidPtrFn = transmute(s.unset_ic_focus as *const c_void);
                    f(ic);
                }
            }
            if h.0 != 0 && s.flush != 0 {
                let f: IntPtrFn = transmute(s.flush as *const c_void);
                let _: i32 = f(h.0 as WlPtr);
            }
        }
    }

    /// Destroys an X11 `XIC` and closes its parent `XIM` in strict teardown order.
    ///
    /// # Arguments
    ///
    /// - `&LinuxX11Syms` - Dynamic or mock `libX11.so.6` table.
    /// - `usize` - Opened `XIM` handle.
    /// - `usize` - Created `XIC` handle.
    pub(crate) fn x11_destroy_ime(s: &LinuxX11Syms, xim: usize, xic: usize) {
        // SAFETY: Destroys `XIC` before closing its parent `XIM`.
        unsafe {
            if xic != 0 && s.destroy_ic != 0 {
                let f: VoidPtrFn = transmute(s.destroy_ic as *const c_void);
                f(xic as WlPtr);
            }
            if xim != 0 && s.close_im != 0 {
                let f: IntPtrFn = transmute(s.close_im as *const c_void);
                let _: i32 = f(xim as WlPtr);
            }
        }
    }

    /// Synthesizes a raw X11 event (`KeyPress`/`KeyRelease`/`FocusIn`/`FocusOut`) and dispatches it.
    ///
    /// # Arguments
    ///
    /// - `&LinuxX11Syms` - Dynamic or mock `libX11.so.6` table.
    /// - `(i32, u64, u32, u32)` - `(event_type, x11_window, modifier_state, keycode_detail)`.
    /// - `&mut HashMap<WindowId, LinuxWindowRecord>` - Active Linux windows map.
    /// - `&mut HashMap<WindowId, Self>` - Per-window Linux IME map.
    /// - `&mut Vec<WindowEvent>` - Event sink receiving translated events.
    #[cfg(test)]
    pub(crate) fn x11_dispatch_raw(
        s: &LinuxX11Syms,
        ev: (i32, u64, u32, u32),
        wins: &mut HashMap<WindowId, LinuxWindowRecord>,
        imes: &mut HashMap<WindowId, Self>,
        out: &mut Vec<WindowEvent>,
    ) {
        let mut raw: X11EventRaw = X11EventRaw { pad: [0; 24] };
        // SAFETY: `X11KeyOrButtonEvent` fits within `X11EventRaw` union padding with matching alignment.
        unsafe {
            let slot: &mut X11KeyOrButtonEvent = &mut *(&raw mut raw).cast();
            (slot.event_type, slot.window, slot.state, slot.detail) = ev;
            linux_x11_process_raw_event_with_syms(s, &mut raw, wins, imes, out);
        }
    }
}

/// Thin Xlib FFI transport bridging `XdndHost` directly onto dynamically loaded `libX11.so.6` symbols.
impl<'a> XdndHost for LinuxX11XdndHost<'a> {
    /// Checks whether `source_win`'s `XdndTypeList` property contains `target_atom`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Xlib XDND host adapter.
    /// - `u64` - Drag source X11 `Window` XID.
    /// - `u64` - Interned `XdndTypeList` property atom.
    /// - `u64` - Desired MIME type atom (`text/uri-list`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `target_atom` is listed by `source_win`.
    fn type_list_contains(
        &mut self,
        source_win: u64,
        type_list_atom: u64,
        target_atom: u64,
    ) -> bool {
        let Self { syms, display } = self;
        linux_x11_read_property_bytes(
            syms,
            *display,
            source_win,
            type_list_atom,
            false,
            X11_ATOM_TYPE,
            32,
        )
        .is_some_and(|raw: Vec<u8>| XdndState::type_list_bytes_contains(&raw, target_atom))
    }

    /// Translates root-window physical `(root_x, root_y)` coordinates into logical client `Point` for `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Xlib XDND host adapter.
    /// - `u64` - Target X11 `Window` XID.
    /// - `i32` - Root-window X coordinate in physical pixels.
    /// - `i32` - Root-window Y coordinate in physical pixels.
    /// - `f32` - Window HiDPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Point` - Logical window-local coordinate.
    fn translate_root_to_window(
        &mut self,
        target_win: u64,
        root_x: i32,
        root_y: i32,
        scale: f32,
    ) -> Point {
        let Self { syms, display } = self;
        let safe_scale: f32 = XdndState::sanitize_scale(scale);
        let (mut dst_x, mut dst_y, mut child): (i32, i32, u64) = (root_x, root_y, 0);
        if !display.is_null()
            && target_win != 0
            && syms.default_screen != 0
            && syms.root_window != 0
            && syms.translate_coordinates != 0
        {
            // SAFETY: Standard Xlib coordinate translation from default root window into `target_win`.
            unsafe {
                let x_screen: IntPtrFn = transmute(syms.default_screen as *const c_void);
                let x_root: X11RootWinFn = transmute(syms.root_window as *const c_void);
                let x_tr: X11TranslateCoordsFn =
                    transmute(syms.translate_coordinates as *const c_void);
                let root: u64 = x_root(*display, x_screen(*display));
                let _: i32 = x_tr(
                    *display,
                    root,
                    target_win,
                    root_x,
                    root_y,
                    &raw mut dst_x,
                    &raw mut dst_y,
                    &raw mut child,
                );
            }
        }
        Point::new((dst_x as f32) / safe_scale, (dst_y as f32) / safe_scale)
    }

    /// Sends a 32-bit X11 `ClientMessage` (such as `XdndStatus` or `XdndFinished`) to `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Xlib XDND host adapter.
    /// - `u64` - Destination X11 `Window` XID.
    /// - `u64` - `ClientMessage` atom type.
    /// - `[u64; 5]` - Five 32-bit format data words (`data.l`).
    fn send_client_message(&mut self, target_win: u64, message_type: u64, data: [u64; 5]) {
        let Self { syms, display } = self;
        if display.is_null() || target_win == 0 || message_type == 0 || syms.send_event == 0 {
            return;
        }
        let mut raw_ev: X11EventRaw = X11EventRaw { pad: [0; 24] };
        // SAFETY: `X11ClientMessageEvent` fits within the 192-byte `X11EventRaw` union buffer passed to `XSendEvent`.
        unsafe {
            let slot: &mut X11ClientMessageEvent =
                &mut *(&raw mut raw_ev).cast::<X11ClientMessageEvent>();
            (slot.event_type, slot.send_event, slot.display) = (X11_CLIENT_MESSAGE, 1, *display);
            (slot.window, slot.message_type, slot.format, slot.data) =
                (target_win, message_type, 32, data);
            let x_send: X11SendEventFn = transmute(syms.send_event as *const c_void);
            let _: i32 = x_send(*display, target_win, 0, 0, &raw mut raw_ev);
        }
        linux_x11_flush_if_present(syms, *display);
    }

    /// Requests `XdndSelection` conversion into `atoms.drop_property` for `target_win`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Xlib XDND host adapter.
    /// - `XdndAtoms` - Interned XDND protocol atoms.
    /// - `u64` - Requesting X11 `Window` XID.
    /// - `u64` - X11 server timestamp from `XdndPosition` or `XdndDrop`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `XConvertSelection` was invoked.
    fn request_selection(&mut self, atoms: XdndAtoms, target_win: u64, timestamp: u64) -> bool {
        let Self { syms, display } = self;
        if display.is_null()
            || syms.convert_selection == 0
            || atoms.selection == 0
            || atoms.text_uri_list == 0
            || atoms.drop_property == 0
        {
            return false;
        }
        // SAFETY: `display` is live and `syms.convert_selection` resolves to Xlib `XConvertSelection`.
        unsafe {
            let x_convert: X11ConvertSelFn = transmute(syms.convert_selection as *const c_void);
            let _: i32 = x_convert(
                *display,
                atoms.selection,
                atoms.text_uri_list,
                atoms.drop_property,
                target_win,
                timestamp,
            );
        }
        linux_x11_flush_if_present(syms, *display);
        true
    }

    /// Reads and deletes converted `text/uri-list` selection data stored in `property` on `requestor`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable Xlib XDND host adapter.
    /// - `u64` - Requesting X11 `Window` XID.
    /// - `u64` - Property atom receiving converted selection bytes (`0` when conversion failed).
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Raw UTF-8/lossy `text/uri-list` payload, or `None` when unavailable.
    fn read_selection_uri_list(&mut self, requestor: u64, property: u64) -> Option<String> {
        let Self { syms, display } = self;
        linux_x11_read_property_bytes(
            syms,
            *display,
            requestor,
            property,
            true,
            X11_ANY_PROPERTY_TYPE,
            8,
        )
        .map(|raw: Vec<u8>| XdndState::decode_uri_list_bytes(&raw))
    }
}
