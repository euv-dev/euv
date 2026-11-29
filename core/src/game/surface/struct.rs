use super::*;

/// Shared GPU texture/render-target handle composited directly with the EUV HUD on the same device without CPU readback.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, PartialEq)]
pub struct GpuTextureHandle {
    /// Backend-opaque GPU texture or image view identifier (`0` indicates invalid/unbound).
    #[get(type(copy))]
    pub(crate) texture_id: u64,
    /// Owning GPU logical device identifier verifying same-device compositing compatibility.
    #[get(type(copy))]
    pub(crate) device_id: u64,
    /// Monotonic resource generation rejecting stale handles after resize or device loss.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Texture width in physical pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Texture height in physical pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Pixel format of the GPU render target.
    #[get(type(copy))]
    pub(crate) format: GpuTextureFormat,
    /// Timeline semaphore or fence value signaling completion of 3D/2D GPU rendering into this texture.
    #[get(type(copy))]
    pub(crate) fence_value: u64,
    /// Whether UV `(0, 0)` corresponds to the top-left corner (`false` for bottom-left OpenGL/WebGL targets).
    #[get(type(copy))]
    pub(crate) origin_top_left: bool,
}

/// Descriptor emitted onto `GameRenderContext` binding a GPU render target into the single-present HUD compositor.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct GpuCompositeDescriptor {
    /// Destination bounds in root logical coordinates.
    #[get(type(copy))]
    pub(crate) rect: Rect,
    /// Shared same-device GPU texture handle rendered by the game engine.
    #[get(type(copy))]
    pub(crate) handle: GpuTextureHandle,
    /// Layer ordering index relative to overlaid EUV HUD elements.
    #[get(type(copy))]
    pub(crate) z_layer: i32,
    /// Whether premultiplied alpha blending is enabled when compositing over underlying UI.
    #[get(type(copy))]
    pub(crate) preserve_alpha: bool,
}

/// Stateful controller coordinating same-device GPU viewport compositing and independent world vs HUD dirty tracking.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct GpuCompositeTarget {
    /// Currently attached persistent GPU texture handle.
    #[get(type(copy))]
    pub(crate) handle: GpuTextureHandle,
    /// Active viewport destination rectangle in root logical coordinates.
    #[get(type(copy))]
    pub(crate) viewport_rect: Rect,
    /// Monotonic revision counter bumped only when 2D/3D game world content changes.
    #[get(type(copy))]
    pub(crate) world_revision: u64,
    /// Last presented game world revision.
    #[get(type(copy))]
    pub(crate) presented_world_revision: u64,
    /// Monotonic revision counter bumped only when overlaid EUV HUD content changes.
    #[get(type(copy))]
    pub(crate) hud_revision: u64,
    /// Last presented HUD revision.
    #[get(type(copy))]
    pub(crate) presented_hud_revision: u64,
    /// Highest GPU fence submitted for this target.
    #[get(type(copy))]
    pub(crate) submitted_fence: u64,
    /// Highest GPU fence confirmed complete by the device queue.
    #[get(type(copy))]
    pub(crate) completed_fence: u64,
    /// Number of frames composited directly on GPU without CPU pixel readback.
    #[get(type(copy))]
    pub(crate) zero_readback_presents: u64,
    /// Number of HUD-only composite frames that reused the existing 3D/2D world target without re-rendering the world.
    #[get(type(copy))]
    pub(crate) hud_only_reuses: u64,
}

/// Single reusable RGBA8 backing slot inside a bounded `RenderBufferPool`.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct PooledRenderBufferSlot {
    /// Persistent shared pixel buffer reused across frames without per-frame heap allocation or blit memcpy.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pixels: Option<Arc<Vec<u8>>>,
    /// Current logical frame width stored in `pixels`.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Current logical frame height stored in `pixels`.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Fence value guarding reclamation while this slot is in flight with a compositor/uploader.
    #[get(type(copy))]
    pub(crate) fence_id: u64,
    /// Whether this slot is currently leased or awaiting fence completion.
    #[get(type(copy))]
    pub(crate) in_flight: bool,
    /// Whether the pixel buffer is currently checked out inside a live `PooledFrameLease`.
    #[get(type(copy))]
    pub(crate) checked_out: bool,
    /// Generation counter incremented each time this slot is acquired.
    #[get(type(copy))]
    pub(crate) generation: u64,
}

/// Observable allocation, reuse, and backpressure counters for `RenderBufferPool`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct RenderBufferPoolStats {
    /// Maximum bounded slot capacity.
    #[get(type(copy))]
    pub(crate) capacity: usize,
    /// Slots currently leased or awaiting fence retirement.
    #[get(type(copy))]
    pub(crate) in_flight_slots: usize,
    /// Free slots immediately available for zero-allocation acquisition.
    #[get(type(copy))]
    pub(crate) free_slots: usize,
    /// Total acquisitions satisfied without growing backing heap capacity.
    #[get(type(copy))]
    pub(crate) reuse_hits: u64,
    /// Total backing buffer capacity growths (expected to plateau after warm-up).
    #[get(type(copy))]
    pub(crate) backing_allocations: u64,
    /// Acquisitions rejected due to all bounded slots being in flight (backpressure).
    #[get(type(copy))]
    pub(crate) backpressure_rejections: u64,
}

/// Internal mutable state shared between `RenderBufferPool` and active `PooledFrameLease` handles.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct RenderBufferPoolState {
    /// Fixed-length ring of reusable pixel slots.
    pub(crate) slots: Vec<PooledRenderBufferSlot>,
    /// Last retired compositor/GPU fence value.
    #[get(type(copy))]
    pub(crate) completed_fence: u64,
    /// Total zero-allocation reuse hits.
    #[get(type(copy))]
    pub(crate) reuse_hits: u64,
    /// Total backing buffer capacity allocations.
    #[get(type(copy))]
    pub(crate) backing_allocations: u64,
    /// Total rejections when every bounded slot was in flight.
    #[get(type(copy))]
    pub(crate) backpressure_rejections: u64,
}

/// Zero-allocation bounded CPU RGBA8 render output buffer pool with fence-gated reclamation.
#[derive(Clone, CustomDebug, Data)]
pub struct RenderBufferPool {
    /// Shared bounded pool state coordinating slot leases and fence retirement.
    #[debug(skip)]
    #[get(pub(crate))]
    #[get_mut(pub(crate))]
    #[set(pub(crate))]
    pub(crate) state: Rc<RefCell<RenderBufferPoolState>>,
}

/// Zero-copy shared reference handle to a rendered RGBA8 frame buffer backed by `Arc<Vec<u8>>` for direct display-list submission.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct PooledFrameRef {
    /// Rendered frame width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Rendered frame height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Assigned submission fence value.
    #[get(type(copy))]
    pub(crate) fence_id: u64,
    /// Slot acquisition generation.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Reference-counted shared RGBA8 pixel bytes (`0` byte copy on clone or blit).
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pixels: Arc<Vec<u8>>,
}

/// RAII lease holding exclusive mutable access to a pooled RGBA8 buffer slot, returning it on drop or fence commit.
#[derive(CustomDebug, Data)]
pub struct PooledFrameLease {
    /// Owning pool state receiving the pixel buffer back on release or drop.
    #[debug(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) state: Rc<RefCell<RenderBufferPoolState>>,
    /// Bound slot index inside `RenderBufferPoolState::slots`.
    #[get(type(copy))]
    pub(crate) slot_index: usize,
    /// Rendered frame width in pixels.
    #[get(type(copy))]
    pub(crate) width: u32,
    /// Rendered frame height in pixels.
    #[get(type(copy))]
    pub(crate) height: u32,
    /// Assigned submission fence value.
    #[get(type(copy))]
    pub(crate) fence_id: u64,
    /// Slot acquisition generation.
    #[get(type(copy))]
    pub(crate) generation: u64,
    /// Checked-out shared pixel storage buffer swapped back into the pool slot upon release.
    #[get(skip)]
    #[get_mut(skip)]
    #[set(skip)]
    pub(crate) pixels: Option<Arc<Vec<u8>>>,
    /// Whether this lease has already been returned to the pool.
    #[get(type(copy))]
    pub(crate) released: bool,
}

/// Per-frame composite receipt emitted by `GpuSharedSurface::compose_frame` verifying zero CPU readback and upload avoidance.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct SharedGpuCompositeReceipt {
    /// Bound same-device GPU texture handle composited onto the shared chain.
    #[get(type(copy))]
    pub(crate) handle: GpuTextureHandle,
    /// True when 3D viewport and HUD overlay composed strictly on GPU with zero CPU pixel readback.
    #[get(type(copy))]
    pub(crate) zero_cpu_readback: bool,
    /// True when the 3D scene world target updated for this presentation frame.
    #[get(type(copy))]
    pub(crate) world_rerendered: bool,
    /// True when HUD overlay metadata composed over the shared 3D surface.
    #[get(type(copy))]
    pub(crate) hud_composited: bool,
    /// CPU pixel readback byte count on this frame (`0` on the shared GPU chain).
    #[get(type(copy))]
    pub(crate) cpu_readback_bytes: u64,
    /// Full-frame CPU-to-GPU upload bytes on this frame (`0` on the shared GPU chain).
    #[get(type(copy))]
    pub(crate) upload_bytes: u64,
    /// Monotonic GPU synchronization fence value for this composite submission.
    #[get(type(copy))]
    pub(crate) fence_value: u64,
}

/// Shared GPU presentation chain binding a 3D render target texture and HUD overlay on one device with `zero_cpu_readback = true`.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct GpuSharedSurface {
    /// Same-device GPU render target texture handle owned by the 3D renderer.
    #[get(type(copy))]
    pub(crate) handle: GpuTextureHandle,
    /// Destination 3D viewport bounds in logical coordinates.
    #[get(type(copy))]
    pub(crate) viewport_rect: Rect,
    /// Overlaid EUV HUD composition bounds in logical coordinates.
    #[get(type(copy))]
    pub(crate) hud_overlay_rect: Rect,
    /// True when direct same-device GPU compositing is active with zero CPU readback.
    #[get(type(copy))]
    pub(crate) zero_cpu_readback: bool,
    /// True when duplicate full-frame CPU-to-GPU uploads are avoided on the shared chain.
    #[get(type(copy))]
    pub(crate) duplicate_upload_avoided: bool,
    /// Monotonic 3D world content revision counter.
    #[get(type(copy))]
    pub(crate) world_revision: u64,
    /// Monotonic HUD overlay revision counter.
    #[get(type(copy))]
    pub(crate) hud_revision: u64,
    /// Last presented 3D world revision counter.
    #[get(type(copy))]
    pub(crate) presented_world_revision: u64,
    /// Last presented HUD overlay revision counter.
    #[get(type(copy))]
    pub(crate) presented_hud_revision: u64,
    /// Latest synchronization fence submitted for shared GPU presentation.
    #[get(type(copy))]
    pub(crate) fence_value: u64,
    /// Cumulative CPU readback bytes incurred (`0` throughout shared GPU compositing).
    #[get(type(copy))]
    pub(crate) cpu_readback_bytes: u64,
    /// Cumulative full-frame duplicate upload count (`0` throughout shared GPU compositing).
    #[get(type(copy))]
    pub(crate) full_frame_uploads: u64,
    /// Cumulative single-present shared GPU composites completed.
    #[get(type(copy))]
    pub(crate) shared_gpu_composites: u64,
    /// Cumulative HUD-only frames that reused the existing 3D GPU texture without re-rendering 3D.
    #[get(type(copy))]
    pub(crate) hud_only_reuses: u64,
}
