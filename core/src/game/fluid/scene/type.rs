use super::*;

/// Pluggable pull provider returning the latest screen-aligned `DeviceMotionSample`.
pub type DeviceMotionProvider = Rc<dyn Fn() -> DeviceMotionSample>;
