/// Built-in procedural tree species presets driven by specialized 3D L-system grammars.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TreeSpecies {
    /// Conical evergreen pine with radial needle branch whorls.
    Pine,
    /// Broad deciduous oak with spreading asymmetric branches and domed canopy clusters.
    #[default]
    Oak,
    /// Tropical palm with segmented curved trunk and arched crown fronds.
    Palm,
    /// Weeping willow with arching limbs and gravity-drooped hanging leaf curtains.
    WeepingWillow,
}
