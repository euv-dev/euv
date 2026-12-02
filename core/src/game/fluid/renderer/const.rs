use super::*;

/// Maximum internal optical framebuffer dimension (pixels) delivering crisp HiDPI rendering while keeping frame time bounded.
pub const FLUID_RENDER_MAX_DIM: u32 = 960;

/// Minimum internal optical framebuffer dimension in pixels.
pub const FLUID_RENDER_MIN_DIM: u32 = 160;

/// Maximum internal optical pixel budget on native multi-threaded targets (`960 x 540`).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const FLUID_RENDER_MAX_PIXELS: f32 = 960.0 * 540.0;

/// Maximum internal optical pixel budget on single-threaded WebAssembly (`800 x 480`).
#[cfg(target_arch = "wasm32")]
pub(crate) const FLUID_RENDER_MAX_PIXELS: f32 = 800.0 * 480.0;

/// Maximum internal scalar field grid width for continuous liquid isosurface reconstruction.
pub(crate) const FLUID_FIELD_MAX_W: usize = 216;

/// Maximum internal scalar field grid height for continuous liquid isosurface reconstruction.
pub(crate) const FLUID_FIELD_MAX_H: usize = 168;

/// Minimum internal scalar field grid dimension.
pub(crate) const FLUID_FIELD_MIN_DIM: usize = 64;

/// Lower scalar isosurface edge for sub-pixel anti-aliased free surface boundary.
pub(crate) const FLUID_ISO_LOW: f32 = 0.48;

/// Exact scalar isosurface midpoint locating the physical air-water interface.
pub(crate) const FLUID_ISO_MID: f32 = 0.56;

/// Upper scalar isosurface edge for crisp crystal-glass liquid boundary.
pub(crate) const FLUID_ISO_HIGH: f32 = 0.62;

/// Normalized interior cavity left UV boundary inside the thick borosilicate aquarium side wall.
pub(crate) const AQUARIUM_INNER_U0: f32 = 0.042;

/// Normalized interior cavity right UV boundary inside the thick borosilicate aquarium side wall.
pub(crate) const AQUARIUM_INNER_U1: f32 = 0.958;

/// Normalized interior cavity top UV boundary below the polished rimless aquarium lip.
pub(crate) const AQUARIUM_INNER_V0: f32 = 0.044;

/// Normalized interior cavity bottom UV boundary above the heavy optical glass aquarium base plate.
pub(crate) const AQUARIUM_INNER_V1: f32 = 0.924;

/// Physical front-to-back optical tank thickness in meters (`8.5 cm`) driving view-ray transmission.
pub(crate) const AQUARIUM_OPTICAL_DEPTH_M: f32 = 0.085;

/// Foreshortened 3D top water surface perspective band height in meters (`5.2 mm`).
pub(crate) const AQUARIUM_TOP_SHEET_BAND_M: f32 = 0.0052;

/// Razor-sharp front-glass capillary meniscus highlight thickness in meters (`1.1 mm`).
pub(crate) const AQUARIUM_MENISCUS_BAND_M: f32 = 0.0011;

/// Inverse water refractive index `1.0 / 1.333` for Snell's Law refraction.
pub(crate) const WATER_INV_IOR: f32 = 1.0 / WATER_REFRACTIVE_INDEX;

/// Schlick Fresnel base normal-incidence reflectance for air-water (`((1.333 - 1) / (1.333 + 1))^2 ≈ 0.0204`).
pub(crate) const WATER_FRESNEL_F0: f32 = 0.0204;

/// Beer-Lambert optical absorption coefficient for red channel in `m⁻¹` (strong red absorption in pure crystal water).
pub(crate) const BEER_LAMBERT_SIGMA_R: f32 = 8.6;

/// Beer-Lambert optical absorption coefficient for green channel in `m⁻¹` (luminous turquoise transmission window).
pub(crate) const BEER_LAMBERT_SIGMA_G: f32 = 1.12;

/// Beer-Lambert optical absorption coefficient for blue channel in `m⁻¹` (deep crystal-azure transmission).
pub(crate) const BEER_LAMBERT_SIGMA_B: f32 = 0.32;

/// Parallel worker band height in output scanlines for native multi-threaded optical shading.
pub(crate) const FLUID_RENDER_BAND_ROWS: usize = 16;
