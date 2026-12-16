use super::*;

/// Brand logo image and vector painting helpers on `EuvBrandLogo`.
impl EuvBrandLogo {
    /// Returns a cached shared reference to the default `euv` brand logo `ImageBuffer`.
    ///
    /// # Returns
    ///
    /// - `&'static ImageBuffer` - Decoded brand logo image reference.
    #[must_use]
    pub fn image_ref() -> &'static ImageBuffer {
        euv_brand_logo_image_ref()
    }

    /// Returns a cloned copy of the default `euv` brand logo `ImageBuffer`.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - Decoded brand logo image.
    #[must_use]
    pub fn image() -> ImageBuffer {
        euv_brand_logo_image()
    }

    /// Returns a scale-matched `ImageBuffer` of the `euv` brand logo for `logical_size` and `scale_factor`.
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical edge size in points.
    /// - `f32` - Target display DPI scale factor.
    ///
    /// # Returns
    ///
    /// - `ImageBuffer` - HiDPI-scaled brand logo image.
    #[must_use]
    pub fn image_for_scale(logical_size: f32, scale_factor: f32) -> ImageBuffer {
        euv_brand_logo_image_for_scale(logical_size, scale_factor)
    }

    /// Draws the `euv` brand logo vector mark into `dl` within `bounds`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Destination bounding rectangle.
    /// - `&mut DisplayList` - Target display list.
    pub fn draw(bounds: Rect, dl: &mut DisplayList) {
        draw_euv_brand_logo(bounds, dl);
    }
}
