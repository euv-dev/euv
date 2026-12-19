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
        Self {
            next_id: 1,
            x11_lib: 0,
            windows: HashMap::new(),
            pending_events: Vec::new(),
            clipboard_cache: None,
            pump_paused: false,
            wake_read_fd,
            wake_write_fd,
            active_present_mode: PresentMode::Immediate,
            last_theme: detect_linux_system_theme(),
            last_system_poll: Instant::now(),
        }
    }
}

/// X11/Wayland system event injection and Wayland VSync/output callbacks for `LinuxPlatform`.
impl LinuxPlatform {
    /// Enqueues a normalized Linux `SystemEvent` to be drained on the next `poll_events()` tick.
    ///
    /// # Arguments
    ///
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
                    linux_wayland_destroy_xdg_proxies(
                        rec.get_xdg_toplevel(),
                        rec.get_xdg_surface(),
                    );
                    linux_wayland_disconnect(rec.get_display());
                } else {
                    linux_x11_destroy(rec.get_display(), rec.get_window());
                }
                if self.get_windows().is_empty()
                    && (self.get_wake_read_fd() >= 0 || self.get_wake_write_fd() >= 0)
                {
                    linux_close_wake_pipe(self.get_wake_read_fd(), self.get_wake_write_fd());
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
            WindowCommand::SetPosition(id, _, _)
            | WindowCommand::ToggleMaximize(id)
            | WindowCommand::SetResizable(id, _)
            | WindowCommand::SetDecorations(id, _)
            | WindowCommand::SetAlwaysOnTop(id, _)
            | WindowCommand::SetVisible(id, _)
            | WindowCommand::SetIme(id, _, _)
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
            },
        );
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
            ..
        } = self;
        linux_x11_pump_events(windows, pending_events);
        drain_events_preserving_capacity(pending_events)
    }

    /// Blocks via POSIX `poll(display_fd, wakeup_pipe)` with zero CPU usage until a Wayland/X11 event or wakeup signal arrives.
    ///
    /// # Returns
    ///
    /// - `Vec<WindowEvent>` - Events received upon wake.
    fn wait_for_events(&mut self) -> Vec<WindowEvent> {
        let wake_fd: i32 = self.get_wake_read_fd();
        let Self {
            windows,
            pending_events,
            ..
        } = self;
        if pending_events.is_empty() && !windows.is_empty() {
            linux_x11_wait_events(windows, pending_events, wake_fd);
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
            ..
        } = self;
        if pending_events.is_empty() && !windows.is_empty() {
            let clamped_ms: i32 = timeout_ms.min(i32::MAX as u32) as i32;
            linux_x11_wait_events_timeout(windows, pending_events, wake_fd, clamped_ms);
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
                && let Ok(surf) = surf_arc.try_write()
            {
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
            linux_close_wake_pipe(self.get_wake_read_fd(), self.get_wake_write_fd());
            self.set_wake_read_fd(-1);
            self.set_wake_write_fd(-1);
        }
    }
}
