use super::*;

/// Interior mutable state of `GyroLiquidGameScene` uniting SI PBF physics, double-buffered snapshots, optical rendering, and live sensor binding.
#[derive(CustomDebug, Data)]
pub(crate) struct GyroLiquidSceneState {
    /// Core SI Position-Based Fluids solver.
    pub(crate) solver: LiquidFluidSolver,
    /// Double-buffered zero-allocation simulation snapshot store for smooth 240/360/480Hz+ interpolation.
    pub(crate) snapshots: DoubleBufferedSnapshot<FluidSimSnapshot>,
    /// Photorealistic optical liquid RGBA8 renderer.
    pub(crate) renderer: LiquidOpticalRenderer,
    /// Bounded zero-allocation RGBA8 output frame pool.
    #[debug(skip)]
    pub(crate) frame_pool: RenderBufferPool,
    /// Monotonic submission fence counter for `RenderBufferPool`.
    #[get(type(copy))]
    pub(crate) frame_fence: u64,
    /// Active sensor mode (`Auto`, `LiveHardware`, or `VirtualTilt`).
    #[get(type(copy))]
    pub(crate) sensor_mode: FluidSensorMode,
    /// Optional explicit reactive `Signal<DeviceMotionSample>` bound from `Context` / `use_device_motion()`.
    #[get(type(copy))]
    pub(crate) device_motion_signal: Option<Signal<DeviceMotionSample>>,
    /// Most recently injected explicit `DeviceMotionSample` (for direct programmatic / test sensor injection).
    #[get(type(copy))]
    pub(crate) manual_motion_sample: Option<DeviceMotionSample>,
    /// Whether live hardware motion data drove the previous simulation tick.
    #[get(type(copy))]
    pub(crate) sensor_active: bool,
    /// Last measured viewport rectangle in root logical coordinates for pointer stirring and aspect adaptation.
    #[get(type(copy))]
    pub(crate) last_viewport_bounds: Rect,
    /// Last measured simulation step duration in milliseconds.
    #[get(type(copy))]
    pub(crate) last_sim_ms: f32,
    /// Last measured optical render duration in milliseconds.
    #[get(type(copy))]
    pub(crate) last_render_ms: f32,
    /// Cached read-only live telemetry snapshot.
    #[get(type(copy))]
    pub(crate) stats: GyroLiquidStats,
    /// Optional explicit user-configured optical resolution scale (`1.0` default = lossless 1:1 physical pixels).
    #[get(type(copy))]
    pub(crate) resolution_scale: f32,
    /// Monotonic simulation revision bumped whenever liquid physics or vessel state changes.
    #[get(type(copy))]
    pub(crate) sim_revision: u64,
    /// Zero-copy cached optical water frame reused on route re-entry and HUD-only repaints when `sim_revision`, dimensions, and `alpha` are unchanged.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) cached_frame: Option<PooledFrameRef>,
    /// Simulation revision matching `cached_frame`.
    #[get(type(copy))]
    pub(crate) cached_sim_rev: u64,
    /// Quantized interpolation alpha matching `cached_frame`.
    #[get(type(copy))]
    pub(crate) cached_alpha_milli: i32,
    /// Physical optical dimensions `(width, height)` matching `cached_frame`.
    #[get(type(copy))]
    pub(crate) cached_dims: (u32, u32),
}

/// Shareable high-fidelity gyroscope liquid water `GameScene` ready for `GameEngineHost`, arbitrary dynamic resize, and edge-to-edge fullscreen.
///
/// Cloning `GyroLiquidGameScene` shares the same underlying solver/renderer handle so UI controls can tilt, shake, stir, change viscosity/fill, toggle buoyant bodies, and read live `GyroLiquidStats` seamlessly while `GameEngineHost` drives fixed-step physics and zero-copy pooled rendering.
#[derive(Clone, CustomDebug, Getter)]
pub struct GyroLiquidGameScene {
    /// Shared interior-mutable liquid scene state.
    #[debug(skip)]
    #[get(pub(crate))]
    pub(crate) inner: Rc<RefCell<GyroLiquidSceneState>>,
}
