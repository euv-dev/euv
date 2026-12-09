use super::*;

/// Cached exact piecewise-linear elevation grid matching `build_carved_city_ground_mesh` triangles bit-for-bit.
pub(crate) static CITY_GROUND_SURFACE_GRID: OnceLock<CityGroundSurfaceGrid3D> = OnceLock::new();
