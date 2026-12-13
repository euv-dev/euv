mod algorithms;
mod audio;
mod audio_output;
mod camera;
mod clock;
mod deferred;
mod ecs;
mod engine3d;
mod fluid;
mod fluid_kit;
mod input;
mod pacing;
mod particles;
mod physics;
mod snapshot;
mod surface;
mod tilemap;
mod viewport;

#[cfg(any(test, windows, target_os = "android", target_os = "linux"))]
#[cfg(not(target_arch = "wasm32"))]
mod audio_device;

pub use {
    algorithms::*, audio::*, audio_output::*, camera::*, clock::*, deferred::*, ecs::*,
    engine3d::*, fluid::*, fluid_kit::*, input::*, pacing::*, particles::*, physics::*,
    snapshot::*, surface::*, tilemap::*, viewport::*,
};

#[cfg(any(test, windows, target_os = "android", target_os = "linux"))]
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use audio_device::*;

use super::*;
