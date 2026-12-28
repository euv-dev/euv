use super::*;

/// Reactive sensor binding extension on `GyroLiquidGameScene`.
pub trait ReactiveFluidExt {
    /// Binds a reactive `Signal<DeviceMotionSample>` as the live motion source for this fluid simulation.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fluid scene reference.
    /// - `Signal<DeviceMotionSample>` - Reactive 6-DOF device motion signal.
    fn bind_device_motion(&self, signal: Signal<DeviceMotionSample>);
}
