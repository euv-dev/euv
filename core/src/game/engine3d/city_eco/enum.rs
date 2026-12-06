/// Active illumination phase of a live cycling urban traffic signal.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TrafficLightPhase3D {
    /// Proceed signal illuminating the emerald-green lower lens.
    #[default]
    Green,
    /// Caution transition illuminating the amber-gold middle lens.
    Amber,
    /// Stop signal illuminating the crimson-red upper lens.
    Red,
}

/// Distinct 3D botanical tree species populating the city boulevards, riverbanks, and parks.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum TreeSpecies3D {
    /// Broad-canopy deciduous oak and maple trees.
    #[default]
    BroadleafOak,
    /// Slender dark-emerald Mediterranean Italian cypress spires.
    ItalianCypress,
    /// Arching riverside weeping willows with cascading foliage curtains.
    WeepingWillow,
    /// Ornamental spring cherry-blossom and jacaranda flowering trees.
    CherryBlossom,
    /// Layered coastal evergreen conifer pine trees.
    CoastalPine,
    /// Curved tropical coastal palm trees.
    CoastalPalm,
}

/// Category discriminator for sculpted roadside traffic and wayfinding signage.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum RoadsideSignKind3D {
    /// Octagonal crimson STOP regulatory sign.
    #[default]
    StopOctagon,
    /// High-visibility yellow diamond pedestrian crosswalk sign.
    CrosswalkDiamond,
    /// Rectangular white posted speed-limit sign.
    SpeedLimit,
    /// Green and blue street-name and park directional wayfinding sign.
    DirectionalBlade,
}

/// Interactive physical response category for destructible street furniture and crushable urban flora.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum InteractivePropKind3D {
    /// Lightweight urban trash or recycling bin that launches and tumbles on vehicle impact.
    #[default]
    TrashBin,
    /// Pressurized crimson fire hydrant that snaps free and erupts a vertical water fountain geyser.
    FireHydrant,
    /// Boulevard or promenade streetlamp pole that sparks, topples with its head, and dims its light.
    StreetLamp,
    /// Sidewalk steel bollard that shears off and tumbles with metallic sparks.
    Bollard,
    /// Wooden-slat cast-iron park bench that skids and flips aside on collision.
    ParkBench,
    /// Roadside regulatory or wayfinding signpost that bends and launches spinning.
    RoadSign,
    /// Ornamental multi-blossom urban flowerbed that flattens under tires and bursts petals.
    Flowerbed,
    /// Crushable shrub, riverside reed cluster, or park grass tuft that flattens and springs back.
    FoliageClump,
}
