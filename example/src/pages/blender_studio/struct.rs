use super::*;

/// Real-time streaming, GPU upload belt, mip residency, and meshlet/LOD telemetry snapshot displayed in the `/blender` Stress Lab HUD.
#[derive(Clone, Copy, Data, Debug, Default, PartialEq)]
pub struct BlenderStudioTelemetry {
    /// Smoothed live frames-per-second readout.
    #[get(type(copy))]
    pub(crate) fps: f32,
    /// Median (p50) frame step duration in milliseconds.
    #[get(type(copy))]
    pub(crate) p50_ms: f32,
    /// 95th-percentile (p95) frame step duration in milliseconds.
    #[get(type(copy))]
    pub(crate) p95_ms: f32,
    /// 99th-percentile (p99) frame step duration in milliseconds.
    #[get(type(copy))]
    pub(crate) p99_ms: f32,
    /// GPU upload belt bytes staged during the latest frame in megabytes (`<= 4.0`).
    #[get(type(copy))]
    pub(crate) upload_mb_per_frame: f32,
    /// GPU upload belt CPU time spent during the latest frame in milliseconds (`<= 1.5`).
    #[get(type(copy))]
    pub(crate) upload_ms_per_frame: f32,
    /// Whether both upload belt caps (`<= 4.0 MB` and `<= 1.5 ms`) and VRAM budget (`<= 100%`) are satisfied.
    #[get(type(copy))]
    pub(crate) budget_compliant: bool,
    /// Current resident decoded asset RAM usage in bytes.
    #[get(type(copy))]
    pub(crate) ram_used_bytes: usize,
    /// Configured decoded asset RAM ceiling in bytes.
    #[get(type(copy))]
    pub(crate) ram_budget_bytes: usize,
    /// Current resident GPU texture & mesh VRAM usage in bytes.
    #[get(type(copy))]
    pub(crate) vram_used_bytes: usize,
    /// Configured GPU VRAM ceiling in bytes.
    #[get(type(copy))]
    pub(crate) vram_budget_bytes: usize,
    /// Count of textures currently resident at `MipTail`.
    #[get(type(copy))]
    pub(crate) textures_mip_tail: u32,
    /// Count of textures currently resident at `MidMip`.
    #[get(type(copy))]
    pub(crate) textures_mid_mip: u32,
    /// Count of textures currently resident at `FullRes`.
    #[get(type(copy))]
    pub(crate) textures_full_res: u32,
    /// Cumulative cold texture evictions demoted safely back to `MipTail`.
    #[get(type(copy))]
    pub(crate) evictions_to_mip_tail: u64,
    /// Total meshlets evaluated for frustum and normal-cone culling this frame.
    #[get(type(copy))]
    pub(crate) meshlets_tested: u32,
    /// Total meshlets rejected by frustum or backface normal-cone culling this frame.
    #[get(type(copy))]
    pub(crate) meshlets_culled: u32,
    /// Visible instance distribution across `[LOD0, LOD1, LOD2, LOD3]`.
    #[get(type(copy))]
    pub(crate) lod_counts: [u32; 4],
    /// Total hardware instanced GPU draw calls emitted this frame.
    #[get(type(copy))]
    pub(crate) draw_calls: u32,
    /// Active in-flight decode/stream jobs.
    #[get(type(copy))]
    pub(crate) active_jobs: u32,
    /// Cumulative duplicate requests coalesced onto in-flight entries.
    #[get(type(copy))]
    pub(crate) coalesced_hits: u64,
    /// Cumulative rear-frustum or superseded jobs cancelled cleanly.
    #[get(type(copy))]
    pub(crate) cancelled_jobs: u64,
    /// Cumulative loose-file OS syscalls avoided via `.euvpak` VFS lookups.
    #[get(type(copy))]
    pub(crate) vfs_syscalls_saved: u64,
    /// Total packed entries inside the mounted `.euvpak` stress archive.
    #[get(type(copy))]
    pub(crate) pak_entry_count: usize,
    /// Total serialized byte size of the mounted `.euvpak` stress archive.
    #[get(type(copy))]
    pub(crate) pak_byte_len: usize,
    /// Total streaming bursts triggered in this session.
    #[get(type(copy))]
    pub(crate) burst_runs: u32,
    /// Remaining queued streaming items still draining across budgeted frames.
    #[get(type(copy))]
    pub(crate) burst_pending: u32,
}

/// Page-scoped reactive UI signals controlling Jianlai actions, render modes, shader debug passes, IK, cloth, Freestyle outlines, and live rig telemetry.
#[derive(Clone, Copy, Debug, Getter)]
pub struct JianlaiStudioUiSignals {
    /// Currently active NLA action index (`0..5`).
    #[get(type(copy))]
    pub(crate) action_idx: Signal<usize>,
    /// Currently active Blender render mode index (`0..6`).
    #[get(type(copy))]
    pub(crate) render_mode_idx: Signal<usize>,
    /// Currently active shader debug channel index (`0..4`).
    #[get(type(copy))]
    pub(crate) debug_channel_idx: Signal<usize>,
    /// Live Sword-Tip IK solver enabled flag.
    #[get(type(copy))]
    pub(crate) ik_enabled: Signal<bool>,
    /// Live Verlet cloth and hair ribbon physics enabled flag.
    #[get(type(copy))]
    pub(crate) cloth_enabled: Signal<bool>,
    /// Live 3D 27-bone octahedral armature skeleton overlay toggle.
    #[get(type(copy))]
    pub(crate) show_bones: Signal<bool>,
    /// Live Freestyle inverted-hull calligraphy ink outline toggle.
    #[get(type(copy))]
    pub(crate) freestyle_enabled: Signal<bool>,
    /// Latest live Jianlai rig, physics, VFX, and geometry metrics snapshot.
    #[get(type(copy))]
    pub(crate) rig_metrics: Signal<JianlaiRigMetrics>,
}

/// Lazily materialized runtime backing both Tab 1 (Jianlai Ink-Wash 3D Studio) and Tab 2 (256-Sword Streaming Stress Lab) on `/blender`.
#[derive(Data)]
pub struct BlenderStudioRuntime {
    /// Interactive `World3D` displayed by Tab 1 (`Jianlai Ink-Wash Studio`) inside `EuvViewport3D`.
    pub(crate) studio_world: Rc<RefCell<World3D>>,
    /// 256-entity sculpted celestial sword-vortex `World3D` displayed by Tab 2 (`Sword-Vortex Stress Lab`) inside `EuvViewport3D`.
    pub(crate) stress_world: Rc<RefCell<World3D>>,
    /// Shared frame-budgeted GPU upload staging belt enforcing `<= 4 MiB` and `<= 1.5 ms` caps.
    pub(crate) upload_belt: Rc<RefCell<GpuUploadBelt>>,
    /// Lock-free telemetry cell populated whenever `EuvViewport3D` submits a hardware `GpuPbrScenePass`.
    pub(crate) last_pbr_stats: Rc<Cell<GpuPbrCullStats>>,
    /// Active reusable Jianlai Ink-Wash 3D rigging, NLA, IK, cloth, VFX, and render-mode controller.
    #[get(skip)]
    pub(crate) jianlai_controller: Option<JianlaiSceneController>,
    /// Page-scoped reactive signals updated live whenever the Jianlai controller ticks.
    #[get(type(copy))]
    pub(crate) jianlai_ui: Option<JianlaiStudioUiSignals>,
    /// Cached pure-Rust `.blend` SDNA capability summary extracted from `BLENDER_FIXTURE_BLEND_BYTES`.
    pub(crate) blend_sdna_summary: String,
    /// Mounted zero-copy `.euvpak` archive packing 1,024 procedural PBR textures (with mip-tails) + 256 rigged LOD0..3 meshes.
    #[get(skip)]
    pub(crate) pak_archive: Option<Arc<EuvPakArchive>>,
    /// Precomputed 64-bit FNV-1a hashes for all 1,024 textures inside `pak_archive`.
    pub(crate) pak_texture_hashes: Vec<u64>,
    /// Precomputed 64-bit FNV-1a hashes for all 256 meshes inside `pak_archive`.
    pub(crate) pak_mesh_hashes: Vec<u64>,
    /// Serialized byte size of `pak_archive`.
    #[get(type(copy))]
    pub(crate) pak_byte_len: usize,
    /// Asynchronous VFS streaming coordinator managing priority queues, coalescing, cancellation, and spatial prefetch.
    #[get(skip)]
    pub(crate) coordinator: Option<AssetStreamCoordinator>,
    /// Per-texture active mip residency tier (`0=Unloaded, 1=MipTail, 2=MidMip, 3=FullRes`) across all 1,024 textures.
    pub(crate) texture_tiers: Vec<u8>,
    /// Number of rigged meshes currently resident in the stress lab residency pool (`0..=256`).
    #[get(type(copy))]
    pub(crate) resident_meshes: usize,
    /// Cumulative evictions demoting cold textures back to `MipTail` under VRAM ceiling pressure.
    #[get(type(copy))]
    pub(crate) local_evictions: u64,
    /// Cursor stepping through queued burst items across budgeted frames (`<= 4 MB/frame`).
    #[get(type(copy))]
    pub(crate) burst_cursor: usize,
    /// Whether a 1,024-texture + 256-mesh burst stream is actively draining.
    #[get(type(copy))]
    pub(crate) burst_active: bool,
    /// Total bursts triggered during this session.
    #[get(type(copy))]
    pub(crate) burst_runs: u32,
    /// Active camera fly-through orbit angle in radians.
    #[get(type(copy))]
    pub(crate) fly_phase_rad: f32,
    /// Rolling 32-frame duration ring in milliseconds for `p50 / p95 / p99` calculation.
    #[get(type(copy))]
    pub(crate) frame_ms_ring: [f32; 32],
    /// Write cursor into `frame_ms_ring`.
    #[get(type(copy))]
    pub(crate) frame_ms_cursor: usize,
    /// Number of valid samples stored in `frame_ms_ring` (`0..=32`).
    #[get(type(copy))]
    pub(crate) frame_ms_count: usize,
    /// Currently loaded Tab 1 preset index (`0..=2`).
    #[get(type(copy))]
    pub(crate) active_preset: usize,
    /// Currently configured Tab 2 VRAM budget mode index (`0..=2`).
    #[get(type(copy))]
    pub(crate) active_vram_mode: usize,
    /// Human-readable provenance summary describing `.blend`, `.glb`, and `.euv3d` v2 fixture loads.
    pub(crate) provenance_summary: String,
    /// Latest computed telemetry snapshot.
    #[get(type(copy))]
    pub(crate) telemetry: BlenderStudioTelemetry,
}

/// Shared viewport world, upload staging belt, and GPU PBR stats handles exposed lazily for `/blender` tabs.
#[derive(Clone, Getter)]
pub struct BlenderViewportHandles {
    /// Tab 1 interactive studio `World3D`.
    pub(crate) studio_world: Rc<RefCell<World3D>>,
    /// Tab 2 massive-asset 256-mesh stress `World3D`.
    pub(crate) stress_world: Rc<RefCell<World3D>>,
    /// Shared frame-budgeted GPU staging upload belt.
    pub(crate) upload_belt: Rc<RefCell<GpuUploadBelt>>,
    /// Lock-free cell updated whenever hardware PBR submission runs.
    pub(crate) last_pbr_stats: Rc<Cell<GpuPbrCullStats>>,
}

/// Zero-boot-cost lazy `GameScene` wrapper deferring `BlenderStudioRuntime` creation until `/blender` is visited.
#[derive(Clone, Getter)]
pub struct LazyBlenderStudioScene {
    /// Shared lazily allocated studio and stress-lab runtime (`None` at boot until `/blender` is mounted).
    pub(crate) runtime_cell: Rc<RefCell<Option<BlenderStudioRuntime>>>,
    /// Shared lazy cell holding `/blender` reactive UI signals.
    pub(crate) signals_cell: Rc<Cell<Option<BlenderStudioSignals>>>,
    /// Throttle tick counter keeping HUD signal updates smooth without redundant layout churn.
    pub(crate) telemetry_throttle_tick: Rc<Cell<u8>>,
}
