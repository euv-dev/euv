/// High-level biome elevation, shaping, and vertex-color palette preset for `HeightfieldTerrain`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TerrainBiome {
    /// Dramatic snow-capped alpine ridges, rocky cliffs, and grassy alpine meadows.
    #[default]
    Alpine,
    /// Layered desert mesas carved by Worley cellular canyons and ochre sandstone cliffs.
    Canyon,
    /// Coastal island chain with sandy beaches, lush inland hills, and submerged shelves.
    Archipelago,
    /// Stepped highland plateaus with crisp geological terraces and mossy ledges.
    TerracedHighlands,
}
