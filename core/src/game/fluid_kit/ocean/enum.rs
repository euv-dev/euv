/// Curated sea-state presets driving multi-cascade JONSWAP + Gerstner wave synthesis and optical water profiles.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum OceanPreset {
    /// Sheltered tropical lagoon with gentle small-amplitude chop and high turquoise clarity.
    CalmLagoon,
    /// Rolling coastal ocean swell with emerald subsurface translucency and shore whitecaps.
    #[default]
    CoastalSwell,
    /// Deep pelagic open ocean with long-period swells, cross-chop, and rich cobalt absorption.
    OpenOcean,
    /// High-wind Beaufort gale with steep multi-directional waves and heavy Jacobian crest whitecaps.
    StormyGale,
}
