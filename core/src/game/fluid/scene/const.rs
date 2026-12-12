/// Number of bounded RGBA8 slots pre-allocated in the scene's zero-copy `RenderBufferPool`.
pub(crate) const FLUID_SCENE_POOL_SLOTS: usize = 3;

/// Keyboard roll rotation speed in `rad/s` when holding Left/Right or A/D keys.
pub(crate) const FLUID_KEY_ROLL_SPEED_RAD_S: f32 = 1.95;

/// Keyboard pitch tilt speed in `rad/s` when holding Up/Down or W/S keys.
pub(crate) const FLUID_KEY_PITCH_SPEED_RAD_S: f32 = 1.50;

/// Printable character key rolling the container counter-clockwise.
pub(crate) const FLUID_KEY_CHAR_LEFT: char = 'a';

/// Printable character key rolling the container clockwise.
pub(crate) const FLUID_KEY_CHAR_RIGHT: char = 'd';

/// Printable character key pitching the container upward.
pub(crate) const FLUID_KEY_CHAR_UP: char = 'w';

/// Printable character key pitching the container downward.
pub(crate) const FLUID_KEY_CHAR_DOWN: char = 's';

/// Printable character key resetting the liquid simulation.
pub(crate) const FLUID_KEY_CHAR_RESET: char = 'r';

/// Maximum Direct GPU ocean fragment-shader pixel budget on mobile/Web (`720K` px) so 3x Retina displays stay locked at 60 FPS.
#[cfg(any(target_os = "ios", target_os = "android", target_arch = "wasm32"))]
pub(crate) const FLUID_DIRECT_GPU_MAX_PIXELS: u64 = 720_000;
/// Maximum Direct GPU ocean fragment-shader pixel budget on desktop (`1.6M` px) balancing crisp waves with 60+ FPS headroom.
#[cfg(not(any(target_os = "ios", target_os = "android", target_arch = "wasm32")))]
pub(crate) const FLUID_DIRECT_GPU_MAX_PIXELS: u64 = 1_600_000;

/// Maximum CPU software-fallback ocean rasterization pixel budget (`480K` px) so software mode stays responsive on high-DPI screens.
pub(crate) const FLUID_SOFTWARE_FALLBACK_MAX_PIXELS: u64 = 480_000;
