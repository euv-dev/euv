/// Default tile edge length in pixels for CPU dirty-rect tile rasterization.
pub const DEFAULT_TILE_SIZE: u32 = 64;

/// Default frame-rate cap in frames per second (`0` = uncapped, matching native display refresh rate up to 240Hz/360Hz/480Hz+).
pub const DEFAULT_MAX_FPS: u32 = 0;

/// Default maximum in-flight frames queued to the GPU swapchain (`1` for minimum input-to-photon latency).
pub const DEFAULT_MAX_FRAMES_IN_FLIGHT: u32 = 1;

/// Pipelined maximum in-flight frames queued to the GPU swapchain (`2` for double-buffered CPU/GPU overlap).
pub const PIPELINED_MAX_FRAMES_IN_FLIGHT: u32 = 2;

/// Maximum permitted in-flight frames queued to the GPU swapchain.
pub const MAX_ALLOWED_FRAMES_IN_FLIGHT: u32 = 3;
