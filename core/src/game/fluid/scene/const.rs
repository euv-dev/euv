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

/// Maximum Direct GPU ocean fragment-shader pixel budget on compact mobile viewports (`720K` px) so 3x phones stay locked at 60 FPS.
#[cfg(any(target_os = "ios", target_os = "android", target_arch = "wasm32"))]
pub(crate) const FLUID_DIRECT_GPU_MAX_PIXELS_MOBILE: u64 = 720_000;
/// Maximum Direct GPU ocean fragment-shader pixel budget on desktop and desktop-width Web viewports (`1.6M` px) for razor-sharp waves.
#[cfg(not(any(target_os = "ios", target_os = "android")))]
pub(crate) const FLUID_DIRECT_GPU_MAX_PIXELS_DESKTOP: u64 = 1_600_000;
/// Minimum longest logical viewport edge (`900dp`) classifying a Web browser viewport as desktop-class for fluid pixel budget.
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_DESKTOP_VIEWPORT_MIN_DIM: f32 = 900.0;

/// Maximum CPU software-fallback ocean rasterization pixel budget (`640K` px) so software mode stays sharp and responsive on high-DPI screens.
pub(crate) const FLUID_SOFTWARE_FALLBACK_MAX_PIXELS: u64 = 640_000;
