/// Sculpted curved 3D vehicle archetype supported by the automotive mesh synthesizer.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum SculptedVehicleKind {
    /// Authentic mid-engine Lamborghini V12 wedge supercar (Revuelto / Aventador SVJ DNA).
    #[default]
    LamborghiniRevuelto,
    /// Authentic 2025/2026 Ford Mustang S650 Dark Horse / GT fastback muscle supercar.
    MustangS650,
    /// Smooth curved modern four-door executive NPC traffic sedan.
    NpcSedan,
    /// Smooth curved modern grand-tourer NPC sport coupe.
    NpcCoupe,
    /// Smooth curved modern luxury crossover NPC SUV.
    NpcSuv,
}

/// Sculpted wheel spoke pattern rendered inside a concave forged alloy rim barrel.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(crate) enum WheelSpokePattern {
    /// Ten-tip five-pair Y-spoke Lamborghini forged wheel design.
    #[default]
    LamborghiniY10,
    /// Split five-twin-spoke 2025/2026 Ford Mustang S650 Dark Horse forged wheel design.
    MustangSplit5,
    /// Clean multi-spoke alloy wheel design for the modern NPC traffic fleet.
    ModernMultiSpoke,
}
