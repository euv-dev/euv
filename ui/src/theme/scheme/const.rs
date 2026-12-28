/// Display name for the Shadcn design scheme.
pub const SCHEME_NAME_SHADCN: &str = "shadcn";

/// Display name for the Cupertino design scheme.
pub const SCHEME_NAME_CUPERTINO: &str = "cupertino";

/// Display name for the Material design scheme.
pub const SCHEME_NAME_MATERIAL: &str = "material";

/// Display name for the Fluent design scheme.
pub const SCHEME_NAME_FLUENT: &str = "fluent";

/// Display name for the Ant Design scheme.
pub const SCHEME_NAME_ANTDESIGN: &str = "antdesign";

/// Display name for the Bootstrap design scheme.
pub const SCHEME_NAME_BOOTSTRAP: &str = "bootstrap";

/// Display name for the DaisyUI design scheme.
pub const SCHEME_NAME_DAISYUI: &str = "daisyui";

/// Display name for the Geist design scheme.
pub const SCHEME_NAME_GEIST: &str = "geist";

/// Display name for the HeroUI design scheme.
pub const SCHEME_NAME_HEROUI: &str = "heroui";

/// Display name for the Linear design scheme.
pub const SCHEME_NAME_LINEAR: &str = "linear";

/// Display name for the Mantine design scheme.
pub const SCHEME_NAME_MANTINE: &str = "mantine";

/// Display name for the Monochrome design scheme.
pub const SCHEME_NAME_MONOCHROME: &str = "monochrome";

/// Display name for the Notion design scheme.
pub const SCHEME_NAME_NOTION: &str = "notion";

/// Display name for the Park UI design scheme.
pub const SCHEME_NAME_PARK: &str = "park";

/// Display name for the Radix design scheme.
pub const SCHEME_NAME_RADIX: &str = "radix";

/// Display name for the Stripe design scheme.
pub const SCHEME_NAME_STRIPE: &str = "stripe";

/// Display name for the Supabase design scheme.
pub const SCHEME_NAME_SUPABASE: &str = "supabase";

/// Display name for user-registered custom design schemes.
pub const SCHEME_NAME_CUSTOM: &str = "custom";

/// Serialized prefix for persisted custom design scheme identifiers (`"custom:<id>"`).
pub(crate) const SCHEME_CUSTOM_PREFIX: &str = "custom:";

/// Human-readable fallback label for custom design schemes.
pub(crate) const SCHEME_LABEL_CUSTOM: &str = "Custom";

/// Maximum custom scheme identifier guaranteed to fit `(17 + id) << 1 | mode` inside a `u16` LUT key.
pub(crate) const SCHEME_CUSTOM_MAX_ID: u16 = 32_750;
