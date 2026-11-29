/// Input driving mode selecting hardware sensors vs interactive virtual tilt/rotation controls.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum FluidSensorMode {
    /// Automatically uses real hardware gyroscope/accelerometer when active, falling back to virtual tilt.
    #[default]
    Auto,
    /// Strictly consumes live hardware `DeviceMotionSample` sensor data.
    LiveHardware,
    /// Uses desktop/simulator virtual tilt, rotation, and shake impulses while ignoring hardware sensors.
    VirtualTilt,
}

/// Visual and physical classification of interactive buoyant bodies floating inside the liquid tank.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum BuoyantBodyKind {
    /// Lightweight translucent coral-amber floating sphere (`ρ = 450 kg/m³`, ~45% submerged).
    #[default]
    FloatingOrb,
    /// Crystalline translucent ice cube (`ρ = 917 kg/m³`, ~91.7% submerged).
    IceCube,
}
