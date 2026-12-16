use super::*;

/// Default `1280 x 720` `1.0x` viewport metrics.
impl Default for ViewportMetrics {
    /// Returns a standard `1280 x 720` `1.0x` lossless viewport metrics snapshot.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `1280 x 720` `1.0x` viewport metrics.
    fn default() -> Self {
        Self::from_logical(1280.0, 720.0, 1.0)
    }
}

/// Construction, exact change detection, coordinate transforms, and tile planning for `ViewportMetrics`.
impl ViewportMetrics {
    /// Constructs lossless viewport metrics from exact logical dimensions and DPI scale without upper pixel clamping.
    ///
    /// # Arguments
    ///
    /// - `f64` - Logical viewport width in CSS/point coordinates.
    /// - `f64` - Logical viewport height in CSS/point coordinates.
    /// - `f32` - Active display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Authoritative lossless viewport metrics.
    #[must_use]
    pub fn from_logical(logical_width: f64, logical_height: f64, scale_factor: f32) -> Self {
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        let safe_lw: f64 = if logical_width.is_finite() && logical_width > 0.0 {
            logical_width.max(1.0)
        } else {
            1.0
        };
        let safe_lh: f64 = if logical_height.is_finite() && logical_height > 0.0 {
            logical_height.max(1.0)
        } else {
            1.0
        };
        let physical_width: u32 = compute_lossless_physical_dim(safe_lw, safe_scale);
        let physical_height: u32 = compute_lossless_physical_dim(safe_lh, safe_scale);
        Self {
            logical_width: safe_lw,
            logical_height: safe_lh,
            physical_width,
            physical_height,
            scale_factor: safe_scale,
        }
    }

    /// Constructs lossless viewport metrics from exact physical pixel dimensions and DPI scale.
    ///
    /// # Arguments
    ///
    /// - `u32` - Authoritative physical backing surface width in device pixels.
    /// - `u32` - Authoritative physical backing surface height in device pixels.
    /// - `f32` - Active display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Authoritative lossless viewport metrics preserving exact integer backing size.
    #[must_use]
    pub fn from_physical(physical_width: u32, physical_height: u32, scale_factor: f32) -> Self {
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        let safe_pw: u32 = physical_width.max(1);
        let safe_ph: u32 = physical_height.max(1);
        let scale_f64: f64 = f64::from(safe_scale);
        let logical_width: f64 = (f64::from(safe_pw) / scale_f64).max(1.0);
        let logical_height: f64 = (f64::from(safe_ph) / scale_f64).max(1.0);
        Self {
            logical_width,
            logical_height,
            physical_width: safe_pw,
            physical_height: safe_ph,
            scale_factor: safe_scale,
        }
    }

    /// Constructs lossless viewport metrics from independent exact OS/DOM logical bounds and physical pixel counts.
    ///
    /// # Arguments
    ///
    /// - `f64` - Exact logical width reported by the host (e.g. `getBoundingClientRect().width` or `NSView.bounds.size.width`).
    /// - `f64` - Exact logical height reported by the host.
    /// - `u32` - Exact physical backing width in device pixels (e.g. `devicePixelContentBoxSize` or `CAMetalLayer.drawableSize`).
    /// - `u32` - Exact physical backing height in device pixels.
    /// - `f32` - Active display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `Self` - Authoritative viewport metrics preserving both exact logical geometry and exact backing pixels.
    #[must_use]
    pub fn from_exact(
        logical_width: f64,
        logical_height: f64,
        physical_width: u32,
        physical_height: u32,
        scale_factor: f32,
    ) -> Self {
        let safe_scale: f32 = clamp_viewport_scale(scale_factor);
        let safe_pw: u32 = physical_width.max(1);
        let safe_ph: u32 = physical_height.max(1);
        let scale_f64: f64 = f64::from(safe_scale);
        let safe_lw: f64 = if logical_width.is_finite() && logical_width > 0.0 {
            logical_width.max(1.0)
        } else {
            (f64::from(safe_pw) / scale_f64).max(1.0)
        };
        let safe_lh: f64 = if logical_height.is_finite() && logical_height > 0.0 {
            logical_height.max(1.0)
        } else {
            (f64::from(safe_ph) / scale_f64).max(1.0)
        };
        Self {
            logical_width: safe_lw,
            logical_height: safe_lh,
            physical_width: safe_pw,
            physical_height: safe_ph,
            scale_factor: safe_scale,
        }
    }

    /// Returns `true` when physical pixel dimensions, bit-exact scale factor, or logical geometry changed beyond `VIEWPORT_LOGICAL_EPSILON`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Candidate updated viewport metrics.
    /// - `Self` - Previously committed viewport metrics.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any physical, scale, or sub-pixel logical change requires relayout/redraw.
    #[must_use]
    pub fn has_changed(&self, previous: Self) -> bool {
        self.get_physical_width() != previous.get_physical_width()
            || self.get_physical_height() != previous.get_physical_height()
            || self.get_scale_factor().to_bits() != previous.get_scale_factor().to_bits()
            || (self.get_logical_width() - previous.get_logical_width()).abs()
                > VIEWPORT_LOGICAL_EPSILON
            || (self.get_logical_height() - previous.get_logical_height()).abs()
                > VIEWPORT_LOGICAL_EPSILON
    }

    /// Returns the exact horizontal physical-to-logical pixel ratio (`physical_width / logical_width`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    ///
    /// # Returns
    ///
    /// - `f64` - Exact horizontal pixel density ratio.
    #[must_use]
    pub fn effective_scale_x(&self) -> f64 {
        f64::from(self.get_physical_width()) / self.get_logical_width().max(1.0)
    }

    /// Returns the exact vertical physical-to-logical pixel ratio (`physical_height / logical_height`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    ///
    /// # Returns
    ///
    /// - `f64` - Exact vertical pixel density ratio.
    #[must_use]
    pub fn effective_scale_y(&self) -> f64 {
        f64::from(self.get_physical_height()) / self.get_logical_height().max(1.0)
    }

    /// Converts these viewport metrics into a `Size` in logical pixels for layout and UI queries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    ///
    /// # Returns
    ///
    /// - `Size` - Logical `(width, height)` size.
    #[must_use]
    pub fn logical_size(&self) -> Size {
        Size::new(
            self.get_logical_width() as f32,
            self.get_logical_height() as f32,
        )
    }

    /// Returns total physical pixel count (`physical_width * physical_height`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Total physical surface area in device pixels.
    #[must_use]
    pub fn physical_pixel_area(&self) -> u64 {
        u64::from(self.get_physical_width()).saturating_mul(u64::from(self.get_physical_height()))
    }

    /// Maps a logical coordinate `(logical_x, logical_y)` into exact global physical device pixel coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    /// - `f64` - Logical X coordinate.
    /// - `f64` - Logical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - Exact physical `(x, y)` coordinate in device pixels.
    #[must_use]
    pub fn logical_to_physical(&self, logical_x: f64, logical_y: f64) -> (f64, f64) {
        (
            logical_x * self.effective_scale_x(),
            logical_y * self.effective_scale_y(),
        )
    }

    /// Maps a global physical device pixel coordinate `(physical_x, physical_y)` back into exact logical coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    /// - `f64` - Physical X coordinate in device pixels.
    /// - `f64` - Physical Y coordinate in device pixels.
    ///
    /// # Returns
    ///
    /// - `(f64, f64)` - Exact logical `(x, y)` coordinate.
    #[must_use]
    pub fn physical_to_logical(&self, physical_x: f64, physical_y: f64) -> (f64, f64) {
        (
            physical_x / self.effective_scale_x(),
            physical_y / self.effective_scale_y(),
        )
    }

    /// Builds a lossless `TiledSurfacePlan` obeying `limits` with zero DPR reduction.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Viewport metrics reference.
    /// - `SurfaceTileLimit` - Hardware single-surface dimension and pixel-area ceiling.
    ///
    /// # Returns
    ///
    /// - `TiledSurfacePlan` - Single-surface or multi-tile 1:1 physical plan.
    #[must_use]
    pub fn plan_tiled_surface(&self, limits: SurfaceTileLimit) -> TiledSurfacePlan {
        TiledSurfacePlan::build(*self, limits)
    }
}

/// Default conservative WebGL2/GPU single-surface tile limits (`4096` max dim, `16.7 MP` max area).
impl Default for SurfaceTileLimit {
    /// Returns conservative single-surface limits (`4096` max texture dim, `16_777_216` max pixel area).
    ///
    /// # Returns
    ///
    /// - `Self` - Default hardware tile limits.
    fn default() -> Self {
        Self::new(DEFAULT_MAX_TEXTURE_DIM, DEFAULT_MAX_SURFACE_AREA)
    }
}

/// Construction and capacity checks for `SurfaceTileLimit`.
impl SurfaceTileLimit {
    /// Creates a new `SurfaceTileLimit` clamped above `MIN_SURFACE_TILE_DIM`.
    ///
    /// # Arguments
    ///
    /// - `u32` - Maximum supported texture or drawing-buffer single-axis dimension in pixels.
    /// - `u64` - Maximum supported single-surface pixel area (`width * height`).
    ///
    /// # Returns
    ///
    /// - `Self` - Validated hardware surface limit descriptor.
    #[must_use]
    pub fn new(max_texture_dim: u32, max_surface_area: u64) -> Self {
        let safe_dim: u32 = max_texture_dim.max(MIN_SURFACE_TILE_DIM);
        let min_area: u64 =
            u64::from(MIN_SURFACE_TILE_DIM).saturating_mul(u64::from(MIN_SURFACE_TILE_DIM));
        let safe_area: u64 = max_surface_area.max(min_area);
        Self {
            max_texture_dim: safe_dim,
            max_surface_area: safe_area,
        }
    }

    /// Returns `true` when `(physical_width, physical_height)` fits in one native surface without tiling.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hardware surface limit descriptor.
    /// - `u32` - Physical surface width in device pixels.
    /// - `u32` - Physical surface height in device pixels.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a single backing surface can hold all physical pixels 1:1.
    #[must_use]
    pub fn fits_single_surface(&self, physical_width: u32, physical_height: u32) -> bool {
        let area: u64 = u64::from(physical_width).saturating_mul(u64::from(physical_height));
        physical_width <= self.get_max_texture_dim()
            && physical_height <= self.get_max_texture_dim()
            && area <= self.get_max_surface_area()
    }
}

/// Exact tile partitioning, coverage validation, and 1:1 pointer hit-testing for `TiledSurfacePlan`.
impl TiledSurfacePlan {
    /// Partitions `viewport` into the minimum number of 1:1 physical tiles strictly obeying `limits` without dropping DPI.
    ///
    /// # Arguments
    ///
    /// - `ViewportMetrics` - Authoritative lossless viewport metrics.
    /// - `SurfaceTileLimit` - Hardware single-surface dimension and pixel-area ceiling.
    ///
    /// # Returns
    ///
    /// - `Self` - Complete non-overlapping 1:1 physical tile plan covering 100% of `viewport`.
    #[must_use]
    pub fn build(viewport: ViewportMetrics, limits: SurfaceTileLimit) -> Self {
        let phys_w: u32 = viewport.get_physical_width();
        let phys_h: u32 = viewport.get_physical_height();
        let logical_w: f64 = viewport.get_logical_width();
        let logical_h: f64 = viewport.get_logical_height();
        if limits.fits_single_surface(phys_w, phys_h) {
            let single_tile: SurfaceTileRect = SurfaceTileRect {
                tile_col: 0,
                tile_row: 0,
                physical_x: 0,
                physical_y: 0,
                physical_width: phys_w,
                physical_height: phys_h,
                logical_x: 0.0,
                logical_y: 0.0,
                logical_width: logical_w,
                logical_height: logical_h,
            };
            return Self {
                viewport,
                limits,
                columns: 1,
                rows: 1,
                tiled: false,
                tiles: vec![single_tile],
            };
        }
        let (tile_step_w, tile_step_h): (u32, u32) =
            compute_effective_tile_dims(phys_w, phys_h, limits);
        let columns: u32 = phys_w.div_ceil(tile_step_w).max(1);
        let rows: u32 = phys_h.div_ceil(tile_step_h).max(1);
        let scale_x: f64 = viewport.effective_scale_x();
        let scale_y: f64 = viewport.effective_scale_y();
        let tile_count: usize = (columns as usize).saturating_mul(rows as usize);
        let mut tiles: Vec<SurfaceTileRect> = Vec::with_capacity(tile_count);
        for row_idx in 0..rows {
            let phys_y: u32 = row_idx.saturating_mul(tile_step_h);
            let tile_phys_h: u32 = tile_step_h.min(phys_h.saturating_sub(phys_y));
            let log_y: f64 = f64::from(phys_y) / scale_y;
            let log_y_end: f64 = if row_idx + 1 == rows {
                logical_h
            } else {
                f64::from(phys_y.saturating_add(tile_phys_h)) / scale_y
            };
            let tile_log_h: f64 = (log_y_end - log_y).max(0.0);
            for col_idx in 0..columns {
                let phys_x: u32 = col_idx.saturating_mul(tile_step_w);
                let tile_phys_w: u32 = tile_step_w.min(phys_w.saturating_sub(phys_x));
                let log_x: f64 = f64::from(phys_x) / scale_x;
                let log_x_end: f64 = if col_idx + 1 == columns {
                    logical_w
                } else {
                    f64::from(phys_x.saturating_add(tile_phys_w)) / scale_x
                };
                let tile_log_w: f64 = (log_x_end - log_x).max(0.0);
                tiles.push(SurfaceTileRect {
                    tile_col: col_idx,
                    tile_row: row_idx,
                    physical_x: phys_x,
                    physical_y: phys_y,
                    physical_width: tile_phys_w,
                    physical_height: tile_phys_h,
                    logical_x: log_x,
                    logical_y: log_y,
                    logical_width: tile_log_w,
                    logical_height: tile_log_h,
                });
            }
        }
        Self {
            viewport,
            limits,
            columns,
            rows,
            tiled: true,
            tiles,
        }
    }

    /// Verifies that every generated tile obeys `limits` and that the disjoint union of all tiles covers 100% of `viewport` physical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tiled surface plan reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when tile geometry is gapless, non-overlapping, and strictly within hardware ceilings.
    #[must_use]
    pub fn covers_entire_viewport(&self) -> bool {
        let expected_count: usize =
            (self.get_columns() as usize).saturating_mul(self.get_rows() as usize);
        let tiles: &[SurfaceTileRect] = self.get_tiles().as_slice();
        if tiles.len() != expected_count || expected_count == 0 {
            return false;
        }
        let vp: ViewportMetrics = self.get_viewport();
        let limits: SurfaceTileLimit = self.get_limits();
        let cols: usize = self.get_columns() as usize;
        let rows: usize = self.get_rows() as usize;
        let mut covered_area: u64 = 0;
        for row_idx in 0..rows {
            let mut expected_x: u32 = 0;
            let row_first: SurfaceTileRect = tiles[row_idx * cols];
            let row_h: u32 = row_first.get_physical_height();
            let expected_y: u32 = if row_idx == 0 {
                0
            } else {
                let prev_row: SurfaceTileRect = tiles[(row_idx - 1) * cols];
                prev_row
                    .get_physical_y()
                    .saturating_add(prev_row.get_physical_height())
            };
            for col_idx in 0..cols {
                let tile: SurfaceTileRect = tiles[row_idx * cols + col_idx];
                if tile.get_physical_x() != expected_x
                    || tile.get_physical_y() != expected_y
                    || tile.get_physical_height() != row_h
                    || tile.get_physical_width() == 0
                    || tile.get_physical_height() == 0
                    || !limits
                        .fits_single_surface(tile.get_physical_width(), tile.get_physical_height())
                {
                    return false;
                }
                expected_x = expected_x.saturating_add(tile.get_physical_width());
                covered_area = covered_area.saturating_add(
                    u64::from(tile.get_physical_width())
                        .saturating_mul(u64::from(tile.get_physical_height())),
                );
            }
            if expected_x != vp.get_physical_width() {
                return false;
            }
        }
        let last_tile: SurfaceTileRect = tiles[tiles.len() - 1];
        let total_h: u32 = last_tile
            .get_physical_y()
            .saturating_add(last_tile.get_physical_height());
        total_h == vp.get_physical_height() && covered_area == vp.physical_pixel_area()
    }

    /// Resolves a logical pointer coordinate `(logical_x, logical_y)` to its owning surface tile and tile-local physical coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tiled surface plan reference.
    /// - `f64` - Pointer X coordinate in logical viewport space.
    /// - `f64` - Pointer Y coordinate in logical viewport space.
    ///
    /// # Returns
    ///
    /// - `Option<TileHitResult>` - Owning tile and physical coordinates, or `None` when outside viewport bounds.
    #[must_use]
    pub fn hit_test_logical(&self, logical_x: f64, logical_y: f64) -> Option<TileHitResult> {
        let vp: ViewportMetrics = self.get_viewport();
        if !logical_x.is_finite()
            || !logical_y.is_finite()
            || logical_x < 0.0
            || logical_y < 0.0
            || logical_x > vp.get_logical_width()
            || logical_y > vp.get_logical_height()
        {
            return None;
        }
        let (global_px, global_py): (f64, f64) = vp.logical_to_physical(logical_x, logical_y);
        let max_px: f64 = f64::from(vp.get_physical_width());
        let max_py: f64 = f64::from(vp.get_physical_height());
        let clamped_px: f64 = global_px.clamp(0.0, max_px);
        let clamped_py: f64 = global_py.clamp(0.0, max_py);
        let cols: usize = self.get_columns() as usize;
        let rows: usize = self.get_rows() as usize;
        let tiles: &[SurfaceTileRect] = self.get_tiles().as_slice();
        let mut hit_col: usize = cols.saturating_sub(1);
        for (col_idx, &tile) in tiles.iter().enumerate().take(cols) {
            let end_x: f64 = f64::from(
                tile.get_physical_x()
                    .saturating_add(tile.get_physical_width()),
            );
            if clamped_px < end_x || col_idx + 1 == cols {
                hit_col = col_idx;
                break;
            }
        }
        let mut hit_row: usize = rows.saturating_sub(1);
        for row_idx in 0..rows {
            let tile: SurfaceTileRect = tiles[row_idx * cols];
            let end_y: f64 = f64::from(
                tile.get_physical_y()
                    .saturating_add(tile.get_physical_height()),
            );
            if clamped_py < end_y || row_idx + 1 == rows {
                hit_row = row_idx;
                break;
            }
        }
        let tile_index: usize = hit_row * cols + hit_col;
        let tile: SurfaceTileRect = *tiles.get(tile_index)?;
        Some(TileHitResult {
            tile_index,
            tile_col: tile.get_tile_col(),
            tile_row: tile.get_tile_row(),
            local_physical_x: clamped_px - f64::from(tile.get_physical_x()),
            local_physical_y: clamped_py - f64::from(tile.get_physical_y()),
            global_physical_x: clamped_px,
            global_physical_y: clamped_py,
        })
    }

    /// Converts a tile-local physical pixel coordinate back into exact global logical viewport coordinates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tiled surface plan reference.
    /// - `usize` - Row-major index into `tiles`.
    /// - `f64` - Tile-local physical X coordinate.
    /// - `f64` - Tile-local physical Y coordinate.
    ///
    /// # Returns
    ///
    /// - `Option<(f64, f64)>` - Global logical `(x, y)` coordinates, or `None` when `tile_index` is invalid.
    #[must_use]
    pub fn tile_local_to_logical(
        &self,
        tile_index: usize,
        local_physical_x: f64,
        local_physical_y: f64,
    ) -> Option<(f64, f64)> {
        let tile: SurfaceTileRect = *self.get_tiles().get(tile_index)?;
        let global_px: f64 = f64::from(tile.get_physical_x()) + local_physical_x;
        let global_py: f64 = f64::from(tile.get_physical_y()) + local_physical_y;
        Some(
            self.get_viewport()
                .physical_to_logical(global_px, global_py),
        )
    }
}

/// Static associated API wrappers on `ViewportMetrics`.
impl ViewportMetrics {
    /// Clamps a raw display DPI scale multiplier into `[VIEWPORT_SCALE_MIN, VIEWPORT_SCALE_MAX]`, defaulting non-finite or non-positive values to `1.0`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Raw display scale factor reported by the OS or browser.
    ///
    /// # Returns
    ///
    /// - `f32` - Validated scale factor in `[0.25, 16.0]`.
    #[must_use]
    pub fn clamp_scale(raw_scale: f32) -> f32 {
        clamp_viewport_scale(raw_scale)
    }

    /// Computes an exact uncapped physical pixel extent from a logical dimension and DPI scale factor.
    ///
    /// # Arguments
    ///
    /// - `f64` - Logical extent in CSS or point coordinates.
    /// - `f32` - Display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `u32` - Lossless physical pixel extent (`>= 1`).
    #[must_use]
    pub fn compute_lossless_physical_dim(logical_extent: f64, scale_factor: f32) -> u32 {
        compute_lossless_physical_dim(logical_extent, scale_factor)
    }
}
