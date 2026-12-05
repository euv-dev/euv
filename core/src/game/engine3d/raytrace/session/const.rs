/// Default progressive rendering tile width and height in pixels.
pub const RT_DEFAULT_TILE_SIZE: u32 = 16;

/// Default interactive ray-tracing viewport width in pixels.
pub const RT_DEFAULT_VIEWPORT_WIDTH: u32 = 320;

/// Default interactive ray-tracing viewport height in pixels.
pub const RT_DEFAULT_VIEWPORT_HEIGHT: u32 = 180;

/// Default linear HDR exposure multiplier before display tone mapping.
pub const RT_DEFAULT_EXPOSURE: f32 = 1.0;

/// Default deterministic RNG base seed for reproducible rendering.
pub const RT_DEFAULT_SEED: u32 = 0x5EED_CAFE;
