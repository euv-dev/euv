use super::*;

/// User-registered custom design scheme payload pairing Light and Dark palettes and geometries.
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct CustomDesignScheme {
    /// Human-readable display name shown in theme selectors.
    pub(crate) name: String,
    /// Semantic color palette used when `ThemeMode::Light` is active.
    #[get(type(copy))]
    pub(crate) light_palette: ThemePalette,
    /// Semantic color palette used when `ThemeMode::Dark` is active.
    #[get(type(copy))]
    pub(crate) dark_palette: ThemePalette,
    /// Control geometry and typography metrics used when `ThemeMode::Light` is active.
    #[get(type(copy))]
    pub(crate) light_geometry: ThemeGeometry,
    /// Control geometry and typography metrics used when `ThemeMode::Dark` is active.
    #[get(type(copy))]
    pub(crate) dark_geometry: ThemeGeometry,
}

/// Thread-safe registry state mapping runtime custom scheme IDs to their specifications.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct CustomSchemeRegistry {
    /// Next sequential non-zero custom scheme identifier to allocate.
    #[get(type(copy))]
    pub(crate) next_id: u16,
    /// Registered custom design schemes keyed by identifier.
    pub(crate) entries: HashMap<u16, CustomDesignScheme>,
}
