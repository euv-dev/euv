/// Exact local-space XYZ exhaust tip coordinates for the Lamborghini central mid-rear Aventador quad-nested exhaust outlet.
pub const LAMBORGHINI_EXHAUST_TIPS_XYZ: [[f32; 3]; 2] = [[-0.20, 0.56, 2.44], [0.20, 0.56, 2.44]];

/// Exact local-space XYZ exhaust tip coordinates for the 2025/2026 Ford Mustang S650 outboard quad dual-pair pipes.
pub const MUSTANG_S650_EXHAUST_TIPS_XYZ: [[f32; 3]; 4] = [
    [-0.64, 0.31, 2.42],
    [-0.46, 0.31, 2.42],
    [0.46, 0.31, 2.42],
    [0.64, 0.31, 2.42],
];

/// Primary body clearcoat paint material slot index.
pub(crate) const VEHICLE_SLOT_BODY: u16 = 0;
/// Reflective tinted automotive glass material slot index.
pub(crate) const VEHICLE_SLOT_GLASS: u16 = 1;
/// Vulcanized rubber tire material slot index.
pub(crate) const VEHICLE_SLOT_TIRE: u16 = 2;
/// Forged alloy rim material slot index.
pub(crate) const VEHICLE_SLOT_RIM: u16 = 3;
/// Satin carbon fiber or dark exterior trim material slot index.
pub(crate) const VEHICLE_SLOT_TRIM: u16 = 4;
/// Emissive crimson LED taillight material slot index.
pub(crate) const VEHICLE_SLOT_TAILLIGHT: u16 = 5;
/// Emissive crisp white LED headlight and DRL material slot index.
pub(crate) const VEHICLE_SLOT_HEADLIGHT: u16 = 6;
/// Matte dark aerodynamic underbody and wheel-well liner material slot index.
pub(crate) const VEHICLE_SLOT_UNDERBODY: u16 = 7;
/// Lamborghini painted brake caliper and gold trim material slot index.
pub(crate) const LAMBO_SLOT_CALIPER: u16 = 8;
/// Lamborghini brushed titanium exhaust, rotor, and V12 plenum material slot index.
pub(crate) const LAMBO_SLOT_TITANIUM: u16 = 9;
/// Lamborghini anodized crimson V12 valve cover and warm exhaust core slot index.
pub(crate) const LAMBO_SLOT_ENGINE_RED: u16 = 10;
/// Mustang S650 high-gloss piano-black rear decklid and Dark Horse roof slot index.
pub(crate) const MUSTANG_SLOT_GLOSS_BLACK: u16 = 8;
/// Mustang S650 crimson Brembo brake caliper material slot index.
pub(crate) const MUSTANG_SLOT_CALIPER: u16 = 9;
/// Mustang S650 dark-chrome exhaust and rotor steel material slot index.
pub(crate) const MUSTANG_SLOT_DARK_CHROME: u16 = 10;
/// NPC brushed chrome trim, rotor, and exhaust tip material slot index.
pub(crate) const NPC_SLOT_CHROME: u16 = 8;
/// Standalone wheel sub-material slot for vulcanized matte rubber tire.
pub(crate) const WHEEL_STANDALONE_SLOT_TIRE: u16 = 1;
/// Standalone wheel sub-material slot for forged metallic alloy spokes and rim lip.
pub(crate) const WHEEL_STANDALONE_SLOT_RIM: u16 = 2;
/// Standalone wheel sub-material slot for recessed dark inner rim barrel.
pub(crate) const WHEEL_STANDALONE_SLOT_BARREL: u16 = 3;
/// Standalone wheel sub-material slot for drilled steel brake rotor disc.
pub(crate) const WHEEL_STANDALONE_SLOT_ROTOR: u16 = 4;
/// Standalone wheel sub-material slot for high-contrast hub cap and asymmetric rotational marker.
pub(crate) const WHEEL_STANDALONE_SLOT_ACCENT: u16 = 5;
/// Angular segment count for hero supercar toroidal wheels.
pub(crate) const VEHICLE_HERO_WHEEL_SEGS: usize = 28;
/// Angular segment count for NPC toroidal wheels.
pub(crate) const VEHICLE_NPC_WHEEL_SEGS: usize = 20;
/// Angular segment count for curved fender flare arches on hero supercars.
pub(crate) const VEHICLE_HERO_ARCH_SEGS: usize = 18;
/// Angular segment count for curved fender flare arches on NPC vehicles.
pub(crate) const VEHICLE_NPC_ARCH_SEGS: usize = 14;
/// Minimum cross-product squared length accepted as a non-degenerate triangle.
pub(crate) const VEHICLE_DEGENERATE_EPS_SQ: f32 = 1.0e-12;
/// Default asset name for the sculpted Lamborghini supercar mesh.
pub(crate) const VEHICLE_DEFAULT_NAME_LAMBORGHINI: &str = "lamborghini_revuelto_v12";
/// Default asset name for the sculpted 2025/2026 Ford Mustang S650 mesh.
pub(crate) const VEHICLE_DEFAULT_NAME_MUSTANG: &str = "ford_mustang_s650_gt";
/// Default asset name for the sculpted modern NPC executive sedan mesh.
pub(crate) const VEHICLE_DEFAULT_NAME_NPC_SEDAN: &str = "npc_modern_sedan";
/// Default asset name for the sculpted modern NPC sport coupe mesh.
pub(crate) const VEHICLE_DEFAULT_NAME_NPC_COUPE: &str = "npc_modern_coupe";
/// Default asset name for the sculpted modern NPC luxury SUV mesh.
pub(crate) const VEHICLE_DEFAULT_NAME_NPC_SUV: &str = "npc_modern_suv";
/// Default asset name for the standalone Lamborghini rotating wheel mesh.
pub(crate) const VEHICLE_DEFAULT_WHEEL_LAMBORGHINI: &str = "lamborghini_y10_wheel";
/// Default asset name for the standalone Mustang S650 rotating wheel mesh.
pub(crate) const VEHICLE_DEFAULT_WHEEL_MUSTANG: &str = "mustang_s650_split5_wheel";
/// Default asset name for a standalone NPC rotating wheel mesh.
pub(crate) const VEHICLE_DEFAULT_WHEEL_NPC: &str = "npc_alloy_wheel";
