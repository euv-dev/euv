use super::*;

/// Validation and footprint helpers for `GpuTextureHandle`.
impl GpuTextureHandle {
    /// Constructs a persistent GPU texture handle bound to `(texture_id, device_id)` with exact `(width, height)` dimensions and `format`.
    ///
    /// # Arguments
    ///
    /// - `u64` - Backend-opaque GPU texture identifier.
    /// - `u64` - Owning GPU logical device identifier.
    /// - `u64` - Surface generation counter.
    /// - `(u32, u32)` - Texture `(width, height)` in physical pixels.
    /// - `GpuTextureFormat` - GPU texture pixel format.
    /// - `u64` - Synchronization fence value.
    /// - `bool` - Whether the texture uses top-left origin orientation.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed GPU texture handle.
    #[must_use]
    pub const fn new(
        texture_id: u64,
        device_id: u64,
        generation: u64,
        dimensions: (u32, u32),
        format: GpuTextureFormat,
        fence_value: u64,
        origin_top_left: bool,
    ) -> Self {
        Self {
            texture_id,
            device_id,
            generation,
            width: dimensions.0,
            height: dimensions.1,
            format,
            fence_value,
            origin_top_left,
        }
    }

    /// Returns `true` when this handle refers to a non-zero GPU texture with non-zero dimensions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Texture handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Validity flag.
    #[must_use]
    pub const fn is_valid(&self) -> bool {
        let Self {
            texture_id,
            device_id,
            width,
            height,
            ..
        } = *self;
        texture_id != 0 && device_id != 0 && width > 0 && height > 0
    }

    /// Returns `true` when this handle belongs to `device_id` and can be composited without cross-device copies.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Texture handle reference.
    /// - `u64` - Expected logical GPU device identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when valid and matching `device_id`.
    #[must_use]
    pub const fn matches_device(&self, expected_device: u64) -> bool {
        let Self { device_id, .. } = *self;
        self.is_valid() && device_id == expected_device
    }

    /// Returns bytes per pixel for this handle's `GpuTextureFormat`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Texture handle reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Byte width per pixel (`4` or `8`).
    #[must_use]
    pub const fn bytes_per_pixel(&self) -> usize {
        let Self { format, .. } = *self;
        match format {
            GpuTextureFormat::Rgba16Float => 8,
            GpuTextureFormat::Rgba8Unorm
            | GpuTextureFormat::Rgba8UnormSrgb
            | GpuTextureFormat::Bgra8Unorm
            | GpuTextureFormat::Rgb10A2Unorm => 4,
        }
    }

    /// Returns estimated GPU texture footprint in bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Texture handle reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Estimated GPU memory footprint in bytes.
    #[must_use]
    pub const fn estimated_bytes(&self) -> usize {
        let Self { width, height, .. } = *self;
        (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(self.bytes_per_pixel())
    }
}

/// GPU compositing and isolated world/HUD dirty coordination for `GpuCompositeTarget`.
impl GpuCompositeTarget {
    /// Attaches a persistent GPU render target handle and logical viewport rectangle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable composite target.
    /// - `GpuTextureHandle` - Same-device GPU render target handle.
    /// - `Rect` - Viewport destination rectangle in root logical coordinates.
    pub fn attach_handle(&mut self, handle: GpuTextureHandle, viewport_rect: Rect) {
        self.set_handle(handle);
        self.set_viewport_rect(viewport_rect);
        self.mark_world_dirty();
    }

    /// Marks the 2D/3D game world render target dirty without forcing unrelated HUD invalidations.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable composite target.
    pub fn mark_world_dirty(&mut self) {
        let next: u64 = self.get_world_revision().wrapping_add(1);
        self.set_world_revision(next);
    }

    /// Marks only the overlaid EUV HUD dirty without forcing a full 3D/2D world re-render.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable composite target.
    pub fn mark_hud_dirty(&mut self) {
        let next: u64 = self.get_hud_revision().wrapping_add(1);
        self.set_hud_revision(next);
    }

    /// Returns `true` when the game world target needs a fresh render pass before compositing.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Composite target reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `world_revision != presented_world_revision`.
    #[must_use]
    pub fn needs_world_render(&self) -> bool {
        self.get_world_revision() != self.get_presented_world_revision()
    }

    /// Returns `true` when only the HUD overlay changed since the last present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Composite target reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when HUD is dirty while the world target is already up to date.
    #[must_use]
    pub fn is_hud_only_dirty(&self) -> bool {
        !self.needs_world_render() && self.get_hud_revision() != self.get_presented_hud_revision()
    }

    /// Selects `ViewportPresentPath::GpuDirectComposite` when a valid same-device handle is attached, else `CpuPooledFallback`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Composite target reference.
    /// - `u64` - Active compositor GPU device identifier.
    ///
    /// # Returns
    ///
    /// - `ViewportPresentPath` - Active presentation transport.
    #[must_use]
    pub fn resolve_present_path(&self, compositor_device_id: u64) -> ViewportPresentPath {
        if self.get_handle().matches_device(compositor_device_id) {
            ViewportPresentPath::GpuDirectComposite
        } else {
            ViewportPresentPath::CpuPooledFallback
        }
    }

    /// Records a single-present GPU composite submission advancing fence and revision telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable composite target.
    /// - `u64` - Submission fence value associated with this present pass.
    ///
    /// # Returns
    ///
    /// - `Option<GpuCompositeDescriptor>` - Descriptor for the compositor when the GPU handle is valid.
    pub fn record_composite_present(&mut self, fence_value: u64) -> Option<GpuCompositeDescriptor> {
        let mut handle: GpuTextureHandle = self.get_handle();
        if !handle.is_valid() {
            return None;
        }
        let hud_only: bool = self.is_hud_only_dirty();
        handle.set_fence_value(fence_value);
        self.set_handle(handle);
        self.set_submitted_fence(fence_value);
        let world_rev: u64 = self.get_world_revision();
        let hud_rev: u64 = self.get_hud_revision();
        self.set_presented_world_revision(world_rev);
        self.set_presented_hud_revision(hud_rev);
        let next_presents: u64 = self.get_zero_readback_presents().saturating_add(1);
        self.set_zero_readback_presents(next_presents);
        if hud_only {
            let next_reuse: u64 = self.get_hud_only_reuses().saturating_add(1);
            self.set_hud_only_reuses(next_reuse);
        }
        Some(GpuCompositeDescriptor::new(
            self.get_viewport_rect(),
            handle,
            0,
            true,
        ))
    }

    /// Retires completed GPU fences up to `fence_value`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable composite target.
    /// - `u64` - Latest completed GPU queue fence value.
    pub fn retire_fence(&mut self, fence_value: u64) {
        if fence_value > self.get_completed_fence() {
            self.set_completed_fence(fence_value);
        }
    }
}

/// Default triple-buffered `RenderBufferPool`.
impl Default for RenderBufferPool {
    /// Creates a bounded triple-buffered CPU render output pool (`3` slots).
    ///
    /// # Returns
    ///
    /// - `Self` - Default render buffer pool.
    fn default() -> Self {
        Self::with_capacity(RENDER_POOL_DEFAULT_SLOTS)
    }
}

/// Bounded zero-allocation buffer pooling and fence-gated release for `RenderBufferPool`.
impl RenderBufferPool {
    /// Creates a bounded `RenderBufferPool` holding `slot_count` reusable slots (clamped to `1..=8`).
    ///
    /// # Arguments
    ///
    /// - `usize` - Requested bounded slot count.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized render buffer pool.
    #[must_use]
    pub fn with_capacity(slot_count: usize) -> Self {
        let clamped: usize = slot_count.clamp(RENDER_POOL_MIN_SLOTS, RENDER_POOL_MAX_SLOTS);
        let mut slots: Vec<PooledRenderBufferSlot> = Vec::with_capacity(clamped);
        for _ in 0..clamped {
            slots.push(PooledRenderBufferSlot::default());
        }
        Self {
            state: Rc::new(RefCell::new(RenderBufferPoolState {
                slots,
                completed_fence: 0,
                reuse_hits: 0,
                backing_allocations: 0,
                backpressure_rejections: 0,
            })),
        }
    }

    /// Pre-allocates backing storage for all slots for a `(width, height)` RGBA8 framebuffer so steady-state renders allocate zero bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `u32` - Framebuffer width in pixels.
    /// - `u32` - Framebuffer height in pixels.
    pub fn preallocate(&self, width: u32, height: u32) {
        let needed: usize = (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(4);
        if needed == 0 {
            return;
        }
        if let Ok(mut guard) = self.get_state().try_borrow_mut() {
            let mut grew: u64 = 0;
            for slot in guard.get_mut_slots().iter_mut() {
                if !slot.get_in_flight() && slot.get_pixels().capacity() < needed {
                    let is_shared: bool = slot
                        .pixels
                        .as_ref()
                        .is_some_and(|arc: &Arc<Vec<u8>>| Arc::strong_count(arc) > 1);
                    if is_shared {
                        slot.pixels = Some(Arc::new(Vec::with_capacity(needed)));
                    } else {
                        let pixels: &mut Vec<u8> = slot.get_mut_pixels();
                        let cur_len: usize = pixels.len();
                        pixels.reserve_exact(needed.saturating_sub(cur_len));
                    }
                    grew += 1;
                }
            }
            let next_allocs: u64 = guard.get_backing_allocations().saturating_add(grew);
            guard.set_backing_allocations(next_allocs);
        }
    }

    /// Acquires a free buffer slot sized for `(width, height)` RGBA8 output tagged with `fence_id`.
    ///
    /// Returns `None` when all bounded slots are still in flight (enforcing strict memory backpressure).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `u32` - Target framebuffer width in pixels.
    /// - `u32` - Target framebuffer height in pixels.
    /// - `u64` - Fence value guarding reclamation of this frame.
    ///
    /// # Returns
    ///
    /// - `Option<PooledFrameLease>` - Exclusive RAII buffer lease, or `None` under backpressure.
    #[must_use]
    pub fn acquire(&self, width: u32, height: u32, fence_id: u64) -> Option<PooledFrameLease> {
        let needed: usize = (width as usize)
            .saturating_mul(height as usize)
            .saturating_mul(4);
        let mut guard: RefMut<'_, RenderBufferPoolState> =
            self.get_state().try_borrow_mut().ok()?;
        let free_idx_opt: Option<usize> = guard
            .get_slots()
            .iter()
            .position(|slot: &PooledRenderBufferSlot| {
                !slot.get_in_flight()
                    && slot
                        .pixels
                        .as_ref()
                        .is_none_or(|arc: &Arc<Vec<u8>>| Arc::strong_count(arc) == 1)
            })
            .or_else(|| {
                guard
                    .get_slots()
                    .iter()
                    .position(|slot: &PooledRenderBufferSlot| !slot.get_in_flight())
            });
        let Some(slot_index) = free_idx_opt else {
            let rej: u64 = guard.get_backpressure_rejections().saturating_add(1);
            guard.set_backpressure_rejections(rej);
            return None;
        };
        let mut pixels_arc: Arc<Vec<u8>> = {
            let slot: &mut PooledRenderBufferSlot = &mut guard.get_mut_slots()[slot_index];
            slot.set_in_flight(true);
            slot.set_checked_out(true);
            slot.set_width(width);
            slot.set_height(height);
            slot.set_fence_id(fence_id);
            let next_gen: u64 = slot.get_generation().wrapping_add(1);
            slot.set_generation(next_gen);
            slot.pixels.take().unwrap_or_else(|| Arc::new(Vec::new()))
        };
        let generation: u64 = guard.get_slots()[slot_index].get_generation();
        let exclusive: bool = Arc::get_mut(&mut pixels_arc).is_some();
        let pixels: &mut Vec<u8> = if exclusive {
            Arc::make_mut(&mut pixels_arc)
        } else {
            pixels_arc = Arc::new(Vec::new());
            Arc::make_mut(&mut pixels_arc)
        };
        if pixels.capacity() < needed {
            pixels.reserve_exact(needed - pixels.len());
            let allocs: u64 = guard.get_backing_allocations().saturating_add(1);
            guard.set_backing_allocations(allocs);
        } else {
            let hits: u64 = guard.get_reuse_hits().saturating_add(1);
            guard.set_reuse_hits(hits);
        }
        pixels.clear();
        drop(guard);
        Some(PooledFrameLease {
            state: Rc::clone(self.get_state()),
            slot_index,
            width,
            height,
            fence_id,
            generation,
            pixels: Some(pixels_arc),
            released: false,
        })
    }

    /// Retires all in-flight slots whose `fence_id <= completed_fence`, making them available for zero-allocation reuse.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    /// - `u64` - Highest fence confirmed complete by the compositor or uploader.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of slots retired back to the free set.
    pub fn retire_fence(&self, completed_fence: u64) -> usize {
        let Ok(mut guard) = self.get_state().try_borrow_mut() else {
            return 0;
        };
        if completed_fence > guard.get_completed_fence() {
            guard.set_completed_fence(completed_fence);
        }
        let mut freed: usize = 0;
        for slot in guard.get_mut_slots().iter_mut() {
            if slot.get_in_flight()
                && !slot.get_checked_out()
                && slot.get_fence_id() <= completed_fence
            {
                slot.set_in_flight(false);
                freed += 1;
            }
        }
        freed
    }

    /// Returns a snapshot of current pool capacity, in-flight slots, reuse hits, and backpressure rejections.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool reference.
    ///
    /// # Returns
    ///
    /// - `RenderBufferPoolStats` - Current pool telemetry snapshot.
    #[must_use]
    pub fn stats(&self) -> RenderBufferPoolStats {
        let Ok(guard) = self.get_state().try_borrow() else {
            return RenderBufferPoolStats::default();
        };
        let capacity: usize = guard.get_slots().len();
        let in_flight: usize = guard
            .get_slots()
            .iter()
            .filter(|source_val: &&PooledRenderBufferSlot| source_val.get_in_flight())
            .count();
        RenderBufferPoolStats::new(
            capacity,
            in_flight,
            capacity.saturating_sub(in_flight),
            guard.get_reuse_hits(),
            guard.get_backing_allocations(),
            guard.get_backpressure_rejections(),
        )
    }
}

/// Shared pixel-buffer accessors for `PooledRenderBufferSlot`.
impl PooledRenderBufferSlot {
    /// Returns a read-only reference to this slot's pixel storage vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Pool slot reference.
    ///
    /// # Returns
    ///
    /// - `&Vec<u8>` - Pixel storage vector.
    #[must_use]
    pub fn get_pixels(&self) -> &Vec<u8> {
        let Self { pixels, .. } = self;
        pixels.as_deref().unwrap_or(&EMPTY_POOLED_PIXELS)
    }

    /// Returns an exclusive mutable reference to this slot's pixel storage vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pool slot reference.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<u8>` - Mutable pixel storage vector.
    pub fn get_mut_pixels(&mut self) -> &mut Vec<u8> {
        let Self { pixels, .. } = self;
        let arc: &mut Arc<Vec<u8>> = pixels.get_or_insert_with(|| Arc::new(Vec::new()));
        Arc::make_mut(arc)
    }

    /// Replaces this slot's pixel storage vector with `next`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable pool slot reference.
    /// - `Vec<u8>` - Replacement pixel storage vector.
    pub fn set_pixels(&mut self, next: Vec<u8>) {
        let Self { pixels, .. } = self;
        *pixels = Some(Arc::new(next));
    }
}

/// Zero-copy pixel accessors for `PooledFrameRef`.
impl PooledFrameRef {
    /// Returns a read-only slice of the shared RGBA8 pixel buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared frame reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Shared RGBA8 byte slice.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        let Self { pixels, .. } = self;
        pixels.as_slice()
    }

    /// Clones an O(1) reference-counted handle to the underlying RGBA8 pixel vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared frame reference.
    ///
    /// # Returns
    ///
    /// - `Arc<Vec<u8>>` - Reference-counted RGBA8 pixel buffer.
    #[must_use]
    pub fn shared_pixels(&self) -> Arc<Vec<u8>> {
        let Self { pixels, .. } = self;
        Arc::clone(pixels)
    }

    /// Checks whether two `PooledFrameRef` handles share the exact same heap pixel allocation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Left frame reference.
    /// - `&Self` - Right frame reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when both references point to the same underlying allocation.
    #[must_use]
    pub fn ptr_eq(&self, other: &Self) -> bool {
        let Self {
            pixels: alpha_val, ..
        } = self;
        let Self {
            pixels: blue_val, ..
        } = other;
        Arc::ptr_eq(alpha_val, blue_val)
    }
}

/// Buffer access, fence-gated submission, and explicit release for `PooledFrameLease`.
impl PooledFrameLease {
    /// Creates an O(1) zero-copy `PooledFrameRef` sharing this lease's RGBA8 pixel allocation without memcpy.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame lease reference.
    ///
    /// # Returns
    ///
    /// - `PooledFrameRef` - Zero-copy shared frame reference.
    #[must_use]
    pub fn to_frame_ref(&self) -> PooledFrameRef {
        PooledFrameRef {
            width: self.get_width(),
            height: self.get_height(),
            fence_id: self.get_fence_id(),
            generation: self.get_generation(),
            pixels: self.shared_pixels(),
        }
    }
    /// Returns a read-only reference to the leased RGBA8 pixel vector.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame lease reference.
    ///
    /// # Returns
    ///
    /// - `&Vec<u8>` - Leased RGBA8 byte vector.
    #[must_use]
    pub fn get_pixels(&self) -> &Vec<u8> {
        let Self { pixels, .. } = self;
        pixels.as_deref().unwrap_or(&EMPTY_POOLED_PIXELS)
    }

    /// Returns an exclusive mutable reference to the leased RGBA8 pixel vector (zero-alloc when uniquely owned).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame lease.
    ///
    /// # Returns
    ///
    /// - `&mut Vec<u8>` - Mutable RGBA8 byte vector.
    pub fn get_mut_pixels(&mut self) -> &mut Vec<u8> {
        let Self { pixels, .. } = self;
        let arc: &mut Arc<Vec<u8>> = pixels.get_or_insert_with(|| Arc::new(Vec::new()));
        Arc::make_mut(arc)
    }

    /// Clones an O(1) shared handle to the rendered pixel bytes for zero-copy display-list submission.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame lease reference.
    ///
    /// # Returns
    ///
    /// - `Arc<Vec<u8>>` - Shared reference-counted RGBA8 pixel buffer.
    #[must_use]
    pub fn shared_pixels(&self) -> Arc<Vec<u8>> {
        let Self { pixels, .. } = self;
        pixels
            .as_ref()
            .map_or_else(|| Arc::new(Vec::new()), Arc::clone)
    }

    /// Returns a read-only slice of the rendered RGBA8 pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame lease reference.
    ///
    /// # Returns
    ///
    /// - `&[u8]` - Rendered RGBA8 byte slice.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        let Self { pixels, .. } = self;
        pixels.as_deref().map_or(&[], Vec::as_slice)
    }

    /// Updates recorded pixel dimensions after a renderer writes into `get_mut_pixels()`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame lease.
    /// - `u32` - Actual rendered width in pixels.
    /// - `u32` - Actual rendered height in pixels.
    pub fn set_dimensions(&mut self, width: u32, height: u32) {
        self.set_width(width);
        self.set_height(height);
    }

    /// Copies the rendered pixels into a standalone `ImageBuffer` for legacy upload callers.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Frame lease reference.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Copied RGBA8 image buffer.
    #[must_use]
    pub fn to_image_buffer_copy(&self) -> ImageBuffer {
        ImageBuffer::new(
            self.get_width(),
            self.get_height(),
            self.as_slice().to_vec(),
        )
    }

    /// Returns the pixel buffer to its pool slot while keeping the slot marked `in_flight` until `RenderBufferPool::retire_fence(fence_id)` completes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Consumed frame lease.
    pub fn submit_in_flight(mut self) {
        self.return_to_pool(true);
    }

    /// Returns the pixel buffer to its pool slot and immediately marks the slot free for reuse.
    ///
    /// # Arguments
    ///
    /// - `Self` - Consumed frame lease.
    pub fn release_now(mut self) {
        self.return_to_pool(false);
    }

    /// Internal helper returning backing memory to the pool slot with either fence-gated or immediate release.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame lease.
    /// - `bool` - When `true`, keeps the slot in flight until its fence retires.
    fn return_to_pool(&mut self, keep_in_flight: bool) {
        if self.get_released() {
            return;
        }
        self.set_released(true);
        let slot_index: usize = self.get_slot_index();
        let width: u32 = self.get_width();
        let height: u32 = self.get_height();
        let fence_id: u64 = self.get_fence_id();
        let generation: u64 = self.get_generation();
        let pixels: Option<Arc<Vec<u8>>> = {
            let Self { pixels, .. } = self;
            pixels.take()
        };
        let Self { state, .. } = self;
        if let Ok(mut guard) = state.try_borrow_mut() {
            let completed: u64 = guard.get_completed_fence();
            if let Some(slot) = guard.get_mut_slots().get_mut(slot_index)
                && slot.get_generation() == generation
            {
                if let Some(returned) = pixels {
                    slot.pixels = Some(returned);
                }
                slot.set_width(width);
                slot.set_height(height);
                slot.set_fence_id(fence_id);
                slot.set_checked_out(false);
                let still_pending: bool = keep_in_flight && fence_id > completed;
                slot.set_in_flight(still_pending);
            }
        }
    }
}

/// Guaranteed buffer reclamation back into `RenderBufferPool` when a lease drops.
impl Drop for PooledFrameLease {
    /// Returns the leased buffer to its owning slot on drop without leaking pool capacity.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable frame lease being dropped.
    fn drop(&mut self) {
        self.return_to_pool(false);
    }
}

/// Zero-readback shared GPU 3D+HUD presentation chain coordination for `GpuSharedSurface`.
impl GpuSharedSurface {
    /// Creates a `GpuSharedSurface` binding `handle` to `viewport_rect` and `hud_overlay_rect` with `zero_cpu_readback = true` when valid.
    ///
    /// # Arguments
    ///
    /// - `GpuTextureHandle` - Same-device 3D GPU render target texture handle.
    /// - `Rect` - 3D viewport destination bounds in logical coordinates.
    /// - `Rect` - HUD overlay destination bounds in logical coordinates.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured shared GPU presentation surface.
    #[must_use]
    pub fn new_shared(
        handle: GpuTextureHandle,
        viewport_rect: Rect,
        hud_overlay_rect: Rect,
    ) -> Self {
        let valid: bool = handle.is_valid();
        Self {
            handle,
            viewport_rect,
            hud_overlay_rect,
            zero_cpu_readback: valid,
            duplicate_upload_avoided: valid,
            world_revision: if valid { 1 } else { 0 },
            hud_revision: if valid { 1 } else { 0 },
            presented_world_revision: 0,
            presented_hud_revision: 0,
            fence_value: handle.get_fence_value(),
            cpu_readback_bytes: 0,
            full_frame_uploads: 0,
            shared_gpu_composites: 0,
            hud_only_reuses: 0,
        }
    }

    /// Returns `true` when the shared surface holds a valid GPU texture matching `compositor_device_id` with zero CPU readback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared surface reference.
    /// - `u64` - Active compositor logical GPU device identifier.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when direct same-device GPU compositing is ready.
    #[must_use]
    pub fn is_shared_gpu_ready(&self, compositor_device_id: u64) -> bool {
        self.get_zero_cpu_readback() && self.get_handle().matches_device(compositor_device_id)
    }

    /// Marks the 3D scene world texture updated for the next shared GPU composite.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable shared surface.
    pub fn mark_world_updated(&mut self) {
        self.set_world_revision(self.get_world_revision().wrapping_add(1));
    }

    /// Marks only the HUD overlay updated so the compositor can reuse the existing 3D texture without re-rendering 3D.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable shared surface.
    pub fn mark_hud_updated(&mut self) {
        self.set_hud_revision(self.get_hud_revision().wrapping_add(1));
    }

    /// Composes the 3D viewport texture and HUD overlay on the shared GPU present chain with zero CPU readback and zero duplicate full-frame upload.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable shared surface.
    /// - `u64` - Active compositor logical GPU device identifier.
    /// - `&mut GameRenderContext<'_>` - Active viewport render context receiving the direct GPU texture composite descriptor.
    ///
    /// # Returns
    ///
    /// - `SharedGpuCompositeReceipt` - Honest receipt detailing zero-readback status, world reuse, and fence progression.
    pub fn compose_frame(
        &mut self,
        compositor_device_id: u64,
        render_ctx: &mut GameRenderContext<'_>,
    ) -> SharedGpuCompositeReceipt {
        let mut handle: GpuTextureHandle = self.get_handle();
        let same_device: bool = handle.matches_device(compositor_device_id);
        let world_dirty: bool = self.get_world_revision() != self.get_presented_world_revision();
        let hud_dirty: bool = self.get_hud_revision() != self.get_presented_hud_revision();
        if !same_device {
            self.set_zero_cpu_readback(false);
            self.set_duplicate_upload_avoided(false);
            return SharedGpuCompositeReceipt::new(
                handle,
                false,
                world_dirty,
                hud_dirty,
                0,
                handle.estimated_bytes() as u64,
                self.get_fence_value(),
            );
        }
        let next_fence: u64 = self.get_fence_value().saturating_add(1);
        handle.set_fence_value(next_fence);
        self.set_handle(handle);
        let bound: bool = render_ctx.composite_gpu_texture(self.get_viewport_rect(), handle);
        self.set_zero_cpu_readback(bound);
        self.set_duplicate_upload_avoided(bound);
        self.set_fence_value(next_fence);
        if bound {
            self.set_shared_gpu_composites(self.get_shared_gpu_composites().saturating_add(1));
            if !world_dirty && hud_dirty {
                self.set_hud_only_reuses(self.get_hud_only_reuses().saturating_add(1));
            }
            self.set_presented_world_revision(self.get_world_revision());
            self.set_presented_hud_revision(self.get_hud_revision());
        }
        SharedGpuCompositeReceipt::new(
            handle,
            bound,
            world_dirty,
            hud_dirty || bound,
            0,
            0,
            next_fence,
        )
    }
}
