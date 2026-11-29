/// Number of bounded RGBA8 slots pre-allocated in the scene's zero-copy `RenderBufferPool`.
pub(crate) const FLUID_SCENE_POOL_SLOTS: usize = 3;

/// Keyboard roll rotation speed in `rad/s` when holding Left/Right or A/D keys.
pub(crate) const FLUID_KEY_ROLL_SPEED_RAD_S: f32 = 1.95;

/// Keyboard pitch tilt speed in `rad/s` when holding Up/Down or W/S keys.
pub(crate) const FLUID_KEY_PITCH_SPEED_RAD_S: f32 = 1.50;

/// Horizontal shake impulse magnitude in `m/s²` triggered by Space key.
pub(crate) const FLUID_KEY_SHAKE_X_MPS2: f32 = 22.0;

/// Vertical shake impulse magnitude in `m/s²` triggered by Space key.
pub(crate) const FLUID_KEY_SHAKE_Y_MPS2: f32 = -14.0;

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
