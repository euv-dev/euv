use super::*;

/// Implements reactive device-motion signal binding on `GyroLiquidGameScene`.
impl ReactiveFluidExt for GyroLiquidGameScene {
    /// Connects `signal` to `bind_device_motion_provider` using an untracked sample reader.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable fluid scene reference.
    /// - `Signal<DeviceMotionSample>` - Reactive 6-DOF device motion signal.
    fn bind_device_motion(&self, signal: Signal<DeviceMotionSample>) {
        ReactiveBridge::ensure_installed();
        let provider: DeviceMotionProvider = Rc::new(move || signal.get_untracked());
        self.bind_device_motion_provider(provider);
    }
}
